mod network;
mod ui;
mod app;

use std::collections::HashMap;
use std::fs;
use std::io;
use std::mem::transmute;
use serde::{Deserialize, Serialize};

//Root wrapper required for all Netplan config files
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct NetplanConfig {
    pub network: NetworkConfig,
}

//main network block containing the version and interface types.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct NetworkConfig {
    pub version: u8,
    //maps interface names to their specific settings
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ethernets: Option<HashMap<String, InterfaceConfig>>,
}

//configuration rules for a single network interface
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct InterfaceConfig {
    //can diable dhcp so no confliction when establishing static ip
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dhcp4: Option<bool>,
    //list of IPs. Netplan requires it to be in CIDR notation to pass validation
    #[serde(skip_serializing_if = "Vec::is_empty", default)]
    pub addresses: Vec<String>,
    //defines network routes. netplan has a routes list to use as gateway
    #[serde(skip_serializing_if = "Option::is_none")]
    pub routes: Option<Vec<RouteConfig>>,
    //DNS config for interface
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nameservers: Option<NameserverConfig>,
}
//a single routing rules for netplan Routes
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct RouteConfig {
    //destination
    pub to: String,
    //next hop (gateway)
    pub via: String,
}

//list of dns servers
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct NameserverConfig {
    pub addresses: Vec<String>,
}

use std::process::Command;
use ratatui::{DefaultTerminal, Frame};
use crate::app::run;
use crate::network::list_interfaces;
use crate::ui::render;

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

//Function to generate and apply a static IP using netplan
//builds a netplan yaml config for a static ipv4 and injec
/*
parameters:
    interface: &str
        of the users choosing from the list gotten from net
    ip_cidr: &str
        cidr notation of the subnet mask the user enters
    gateway: &str
        gateway entered by the user
    dns_server: &str
        also entered by the user for their network
*/
pub fn build_netplan_yaml(interface: &str, dhcp: bool, ip_cidr: &str, gateway: &str, dns_servers: &str) -> Result<String, String> {
    //need to get the list of interfaces into a hashmap
    let mut interfaces = HashMap::new();

    //if dhcp is enabled, do not allow the user to enter a static IP
    let interface_config = if dhcp {
        InterfaceConfig{
            //dhcp will be true
            dhcp4: Some(true),
            //allow dhcp to get IPs, therefore just need an empty vector
            addresses: Vec::new(),
            //the route is also generated from DHCP
            routes: None,
            //dhcp handles this as well
            nameservers: None,
        }
    }
    else {
        //can have multiple dns servers. will be comma separated, so need to parse
        let dns_list: Vec<String> = dns_servers.split(',').map(|val| val.trim().to_string()).filter(|val| !val.is_empty()).collect();

        //include a route as long as a gateway was specified
        let routes = if gateway.trim().is_empty(){
            //routes is empty if left blank
            None
        }
        else {
            Some(vec![RouteConfig{
                to: "default".to_string(),
                via: gateway.trim().to_string(),
            }])
        };

        //need to populate nameservers if at least 1 DNS is entered
        let nameservers = if dns_list.is_empty(){
            //return nothing if empty
            None
        }
        else {
            Some(NameserverConfig{
                addresses: dns_list,
            })
        };

        //only have IP address if the ip/cidr is not empty
        let addresses = if ip_cidr.trim().is_empty(){
            Vec::new()
        }
        else {
            vec![ip_cidr.trim().to_string()]
        };

        //return the resulting interface configuration once the user has entered all data
        InterfaceConfig {
            dhcp4: Some(false),
            addresses,
            routes,
            nameservers,
        }
    };

    interfaces.insert(interface.to_string(), interface_config);

    let config = NetplanConfig {
        network: NetworkConfig{
            version: 2,
            ethernets: Some(interfaces),
        },
    };

    //serializing to YAML string to preview the file and save it
    serde_yaml::to_string(&config).map_err(|e| e.to_string())
}

//apply the netplan config to system
//write the yaml to /etc/netplan/99-tui-static.yaml with correct permissions
//runs sudo netplan try command
pub fn apply_yaml_config(yaml: &str) -> Result<String, String> {
    //need a temporary path to avoid any denied permission error before sudo install is called
    let tmp_path = "/tmp/99-tui-static.yaml";
    //need folder path for netplan yaml file
    let target = "/etc/netplan/99-tui-static.yaml";

    //stage in temp path first
    fs::write(tmp_path, yaml).map_err(|err| format!("Failed to write to temp file: {err}"))?;

    //copy the temp file to the netplan directory with the permissions of sudo required by netplan
    let output = Command::new("sudo")
        .args(["install", "-m", "600", tmp_path, target])
        .output()
        .map_err(|e| format!("Failed to run sudo {e}"))?;

    //remove the tmp folder by default once done with it. No need for it to stay upon attempts
    let _ = fs::remove_file(tmp_path);

    //throw an error if the command errors out
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).to_string());
    }

    //test the netplan configuration using the netplay try command and return result
    test_netplan_config()
}

fn main() -> io::Result<()> {

    let terminal = ratatui::init();
    let app_result = run(terminal);

    ratatui::restore();

    app_result

    //Test to make sure the list_interfaces function works as intended
    /*let vec_of_ints = list_interfaces();

    for x in vec_of_ints {
        println!("{}", x);
    }*/
}