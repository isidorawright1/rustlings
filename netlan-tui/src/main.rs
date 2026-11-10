mod network;

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct NetplanConfig {
    pub network: NetworkConfig,
}
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct NetworkConfig {
    pub version: u8,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ethernets: Option<HashMap<String, InterfaceConfig>>,
}
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct InterfaceConfig {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dhcp4: Option<bool>,
    #[serde(skip_serializing_if = "Vec::is_empty", default)]
    pub addresses: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub routes: Option<Vec<RouteConfig>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nameservers: Option<NameserverConfig>,
}
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct RouteConfig {
    pub to: String,
    pub via: String,
}
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct NameserverConfig {
    pub addresses: Vec<String>,
}

use ratatui::{
    backend::CrosstermBackend,
    widgets::{Block, Borders, List, ListItem, Paragraph},
    Terminal,
};
use crossterm::event::{self, Event, KeyCode};
use std::io;
enum Focus {
    InterfaceList,
    FieldEditor,
}
struct AppState {
    interfaces: Vec<String>,
    selected_idx: usize,
    focus: Focus,
    dhcp: bool,
    static_ip: String,
}

use std::process::Command;
fn test_netplan_config() -> Result<String, String> {
    let output = Command::new("sudo")
        .args(["netplan", "try", "--timeout", "30"])
        .output()
        .map_err(|e| e.to_string())?;
    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).to_string())
    } else {
        Err(String::from_utf8_lossy(&output.stderr).to_string())
    }
}