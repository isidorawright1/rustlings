use std::{error, io};
use ratatui::{crossterm::terminal, DefaultTerminal};
use crossterm::event::{self, Event, KeyCode};
use crate::{build_netplan_yaml, test_netplan_config};
use crate::network::list_interfaces;
use crate::ui::{render};

#[derive(PartialEq, Eq)]
pub enum Focus {
    InterfaceList,
    FieldEditor,
}
pub struct AppState {
    pub interfaces: Vec<String>,
    pub selected_idx: usize,
    pub focus: Focus,
    pub dhcp: bool,
    pub static_ip: String,
    pub gateway: String,
    pub nameservers: String,
    pub config_idx: usize,
    //status validation message
    pub status_msg: String,
}

impl AppState {
    //constructor
    pub fn new() -> Self {
        Self {
            interfaces: list_interfaces(),
            selected_idx: 0,
            focus: Focus::InterfaceList,
            dhcp: true,
            static_ip: String::new(),
            gateway: String::new(),
            nameservers: String::new(),
            config_idx: 0,
            status_msg: String::from("[Tab] Switch Panels | [Enter] Apply (try)")
        }
    }

    //need to return the interface name the user chooses
    //I will default to eth0 if nothing else
    pub fn selected_interface(&self) -> &str {
        self.interfaces.get(self.selected_idx).map(|s| s.as_str()).unwrap_or("eth0")
    }

    //generated the yaml preview for the bottom pane
    pub fn preview_of_yaml(&self) -> String {
        build_netplan_yaml(self.selected_interface(), self.dhcp, &self.static_ip, &self.gateway, &self.nameservers).unwrap_or_else(|e| e.to_string())
    }
}

pub fn run(mut terminal: DefaultTerminal) -> io::Result<()> {
    //get the application state
    let mut state = AppState::new();

    loop{
        //rendering -- uses the render function in the ui file
        terminal.draw(|frame| render(frame, &state))?;
        //input handling -- key presses
        if let Event::Key(key) = event::read()? {
            //matching key.code
            match key.code {
                //pressing q means quitting the terminal
                event::KeyCode::Char('q') => {return  Ok(());}
                //need a keystroke to navigate between UI sections
                //use the focus to switch between them
                KeyCode::Tab | KeyCode::BackTab => {
                    //swap between the interface list and editor depending on the state
                    state.focus = match state.focus {
                        Focus::InterfaceList => Focus::FieldEditor,
                        Focus::FieldEditor => Focus::InterfaceList,
                    }
                }
                //interface list (left panel)
                KeyCode::Up if state.focus == Focus::InterfaceList => {
                    if !state.interfaces.is_empty() {
                        state.selected_idx = state.selected_idx.checked_sub(1).unwrap_or(state.interfaces.len() - 1);
                    }
                }
                KeyCode::Down if state.focus == Focus::InterfaceList => {
                    if !state.interfaces.is_empty() {
                        state.selected_idx = (state.selected_idx + 1) % state.interfaces.len();
                    }
                }

                //field editor (right panel)
                //space bar toggles DHCP
                KeyCode::Char(' ') if state.focus == Focus::FieldEditor => {
                    state.dhcp = !state.dhcp;
                }

                // Up/Down cycles between the 3 text inputs:
                // 0 = Static IP/CIDR, 1 = Gateway (routes), 2 = DNS (nameservers)
                KeyCode::Up if state.focus == Focus::FieldEditor && !state.dhcp => {
                    state.config_idx = if state.config_idx == 0 {
                        2
                    } else {
                        state.config_idx - 1
                    };
                }
                KeyCode::Down if state.focus == Focus::FieldEditor && !state.dhcp => {
                    state.config_idx = (state.config_idx + 1) % 3;
                }

                //need to append characters to the chosen configuration index
                KeyCode::Char(c) if state.focus == Focus::FieldEditor && !state.dhcp => {
                    match state.config_idx {
                        0 => state.static_ip.push(c),
                        1 => state.gateway.push(c),
                        2 => state.nameservers.push(c),
                        _ => {}
                    }
                }

                //need to also remove characters in the case that the backspace is used
                KeyCode::Backspace if state.focus == Focus::FieldEditor && !state.dhcp => {
                    match state.config_idx {
                        0 => {
                            state.static_ip.pop();
                        }
                        1 => {
                            state.gateway.pop();
                        }
                        2 => {
                            state.nameservers.pop();
                        }
                        _ => {}
                    }
                }

                //apply the configuration is Enter is pressed
                KeyCode::Enter => {
                    match test_netplan_config() {
                        Ok(msg) => state.status_msg = msg,
                        Err(e) => state.status_msg = format!("Netplan apply failed: {e}"),
                    }
                }

                //default
                _ => {}
            }
        }
    }
}
