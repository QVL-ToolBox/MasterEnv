use std::net::TcpListener;
use std::process::Command;

use crate::types::{MasterEnvFile, PortInfo};

pub fn check_ports(masterenv: &MasterEnvFile) -> Vec<PortInfo> {
    let mut port_infos = Vec::new();

    for section in &masterenv.sections {
        for (key, value) in &section.variables {
            if !looks_like_port_key(key) {
                continue;
            }
            if let Ok(port) = value.parse::<u16>() {
                let occupied = is_port_occupied(port);
                port_infos.push(PortInfo {
                    port,
                    variable_key: key.clone(),
                    repo_name: section.repo_name.clone(),
                    occupied,
                });
            }
        }
    }

    port_infos
}

fn looks_like_port_key(key: &str) -> bool {
    let lower = key.to_lowercase();
    lower.contains("port")
}

pub fn is_port_occupied(port: u16) -> bool {
    TcpListener::bind(("127.0.0.1", port)).is_err()
}

pub fn get_system_occupied_ports() -> Vec<u16> {
    let output = get_netstat_output();
    parse_ports_from_output(&output)
}

#[cfg(target_os = "windows")]
fn get_netstat_output() -> String {
    Command::new("netstat")
        .args(["-ano", "-p", "TCP"])
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).to_string())
        .unwrap_or_default()
}

#[cfg(target_os = "linux")]
fn get_netstat_output() -> String {
    Command::new("ss")
        .args(["-tlnp"])
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).to_string())
        .unwrap_or_default()
}

#[cfg(target_os = "macos")]
fn get_netstat_output() -> String {
    Command::new("lsof")
        .args(["-iTCP", "-sTCP:LISTEN", "-nP"])
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).to_string())
        .unwrap_or_default()
}

#[cfg(not(any(target_os = "windows", target_os = "linux", target_os = "macos")))]
fn get_netstat_output() -> String {
    String::new()
}

fn parse_ports_from_output(output: &str) -> Vec<u16> {
    let mut ports = std::collections::HashSet::new();

    for line in output.lines() {
        let parts: Vec<&str> = line.split_whitespace().collect();
        for part in &parts {
            if let Some(port) = extract_port_from_address(part) {
                ports.insert(port);
            }
        }
    }

    let mut sorted: Vec<u16> = ports.into_iter().collect();
    sorted.sort();
    sorted
}

fn extract_port_from_address(addr: &str) -> Option<u16> {
    let colon_pos = addr.rfind(':')?;
    let port_str = &addr[colon_pos + 1..];
    port_str.parse::<u16>().ok()
}
