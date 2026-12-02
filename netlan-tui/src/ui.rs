use ratatui::{backend::CrosstermBackend, widgets::{Block, Borders, List, ListItem, Paragraph}, DefaultTerminal, Frame, Terminal};
use std::{error, io};
use std::fmt::format;
use std::os::linux::raw::stat;
use crossterm::event;
use crossterm::event::Event;
//to get the operating system and version, need os library
//use std::env::consts::OS;
//want detailed sysinfo instead
use sysinfo::System;

use crate::app::{AppState, Focus};

use ratatui::layout::{Constraint, Layout};
use ratatui::prelude::Direction;
use ratatui::style::{Color, Modifier, Style, Styled};
use ratatui::widgets::{Padding, Wrap};
use serde_yaml::Value::String;

//render -- need nested layouts
pub fn render(frame: &mut Frame, app_state: &AppState) {
    //need to split the screen in half so that there are 2 blocks: on top and one on bottom
    let outer_layout = Layout::default()
        .direction(Direction::Vertical)
        //there will be 4 constraints. one bottom and one top, both same size (small) and 2 middle same size but bigger than the top and bottom fields
        //Want to do percentages because this will scale with the terminal
        .constraints(vec![
            Constraint::Percentage(10),
            Constraint::Percentage(40),
            Constraint::Percentage(40),
            Constraint::Percentage(10),
        ])
        .split(frame.area());

    //need to split the top bigger section into 2 sections: one left and one right
    //this will have 2 constraints and not necessarily the same size
    let inner_layout = Layout::default()
        .direction(Direction::Horizontal)
        .constraints(vec![
            Constraint::Percentage(25),
            Constraint::Percentage(75),
        ])
        .split(outer_layout[1]); //this splits the second constraint (which is the bigger upper box) into 2 sections

    //render the frame with the widgets
    //detailed OS info will be the name and the version
    let os_name = System::name().unwrap_or_else(|_| "Unknown".to_string()); //display unknown if errored out
    let os_version = System::os_version().unwrap_or_default();
    //need to get the text for the operating system to display in tui
    let os_text = format!("netlan-tui - {} {} Network Manager", os_name, os_version);
    frame.render_widget(Paragraph::new(os_text).block(Block::default().borders(Borders::ALL)), outer_layout[0]);
    //right aligning the quit text in the title block as shown in the template example
    frame.render_widget(Paragraph::new("[q]: Quit").right_aligned().block(Block::default().borders(Borders::ALL).padding(Padding::right(2))), outer_layout[0]);
    //frame.render_widget(Paragraph::new("Interfaces").block(Block::default().borders(Borders::ALL)), inner_layout[0]);
    //frame.render_widget(Paragraph::new("Configuration").block(Block::default().borders(Borders::ALL)), inner_layout[1]);
    //frame.render_widget(Paragraph::new("Netplan Preview").block(Block::default().borders(Borders::ALL)), outer_layout[2]);
    //frame.render_widget(Paragraph::new("Status").block(Block::default().borders(Borders::ALL)), outer_layout[3]);

    //interface list population in tui panel
    let interface_items: Vec<ListItem> = if app_state.interfaces.is_empty() {
        vec![ListItem::new("No interfaces found")]
    }
    else {
        app_state.interfaces.iter().enumerate()
            .map(|(i,interface)| {
                let is_selected = i == app_state.selected_idx as usize;
                //draw the indicator for the selected object
                let indicator = if is_selected {"X"} else {" "};
                let style = if is_selected {
                    Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)
                }
                else {
                    Style::default()
                };
                ListItem::new(format!("{indicator}{interface}")).style(style)
            })
            .collect()
    };
    //indicate the interface panel when in it
    let intf_border = if app_state.focus == Focus::InterfaceList {
        Style::default().fg(Color::Yellow)
    } else {
        Style::default()
    };

    let intf_list = List::new(interface_items).block(Block::default().title("Interfaces").borders(Borders::ALL).border_style(intf_border));
    frame.render_widget(intf_list, inner_layout[0]);

    //field editor panel for dhcp and assigning static ip
    let editor_border = if app_state.focus == Focus::FieldEditor {
        Style::default().fg(Color::Yellow)
    } else {
        Style::default()
    };

    let editor_block = Block::default()
        //need to list the interface selected in the editor title
        .title(format!(" Configuration: {} ", app_state.selected_interface()))
        .borders(Borders::ALL)
        .border_style(editor_border);
    frame.render_widget(editor_block, inner_layout[1]);

    // Subdivide Field Editor configuration panel into 4 rows: DHCP, Static IP, Gateway, and DNS
    let config_rows = Layout::default()
        .direction(Direction::Vertical)
        .margin(1)
        .constraints([
            Constraint::Length(3), // DHCP Toggle (Spacebar)
            Constraint::Length(3), // field_idx == 0: Static IP / CIDR
            Constraint::Length(3), // field_idx == 1: Default Gateway (routes)
            Constraint::Length(3), // field_idx == 2: DNS Nameservers
        ])
        .split(inner_layout[1]);


    // Highlight the currently selected text field (0, 1, or 2) for the static assignment to indicate where user is
    let input_style = |idx: usize| -> Style {
        if app_state.dhcp {
            Style::default().fg(Color::DarkGray)
        }
        else if app_state.focus == Focus::FieldEditor && app_state.config_idx == idx {
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD)
        }
        else {
            Style::default().fg(Color::White)
        }
    };

    // Row 0: DHCP Toggle toggled via space bar when in configuration panel
    let dhcp_text = if app_state.dhcp {
        "[X] DHCP Enabled"
    } else {
        "[ ] DHCP Disabled"
    };

    let dhcp_widget = Paragraph::new(dhcp_text)
        .style(if app_state.focus == Focus::FieldEditor {
            Style::default().fg(Color::Cyan)
        }
        else {
            Style::default()
        })
        .block(Block::default().borders(Borders::ALL).title(" Mode "));
    frame.render_widget(dhcp_widget, config_rows[0]);

    // Row 1 where field_idx == 0 is Static IP / CIDR
    let ip_widget = Paragraph::new(app_state.static_ip.as_str())
        .style(input_style(0))
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title("IPv4 Address: "),
        );
    frame.render_widget(ip_widget, config_rows[1]);

    // Row 2 field_idx == 1 is Gateway/route
    let gateway_widget = Paragraph::new(app_state.gateway.as_str())
        .style(input_style(1))
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title("Gateway: "),
        );
    frame.render_widget(gateway_widget, config_rows[2]);

    // Row 3 field_idx == 2 is Nameservers
    let dns_widget = Paragraph::new(app_state.nameservers.as_str())
        .style(input_style(2))
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title(" DNS Nameservers: "),
        );
    frame.render_widget(dns_widget, config_rows[3]);

    //live netplan yaml preview pane
    let preview_widget = Paragraph::new(app_state.preview_of_yaml())
        .style(Style::default().fg(Color::Green))
        .wrap(Wrap { trim: false })
        .block(
            Block::default()
                .title("Netplan Preview (/etc/netplan//99-netplan-tui.yaml)")
                .borders(Borders::ALL),
        );
    frame.render_widget(preview_widget, outer_layout[2]);

    //status and legend for keys
    let status_widget = Paragraph::new(app_state.status_msg.as_str())
        .block(Block::default().borders(Borders::ALL).title("Status"));
    frame.render_widget(status_widget, outer_layout[3]);
}

