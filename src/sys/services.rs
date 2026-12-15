//! systemd service inventory for the Services page.

use std::collections::HashMap;
use std::process::Command;

use super::{ServiceInfo, Snapshot};

#[derive(Default)]
pub struct ServiceCache {
    services: Vec<ServiceInfo>,
}

impl ServiceCache {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn apply(&self, snap: &mut Snapshot) {
        snap.services = self.services.clone();
    }

    pub fn refresh(&mut self, snap: &mut Snapshot) {
        let mut list = collect_services();
        if list.is_empty() {
            // systemd not available (container/chroot): keep whatever the process
            // table can tell us about kernel-ish services.
            list = Vec::new();
        }
        self.services = list;
        snap.services = self.services.clone();
    }
}

#[derive(Default, Clone)]
struct ShowInfo {
    main_pid: u32,
    unit_file_state: String,
    slice: String,
    user: String,
    active_state: String,
    sub_state: String,
    load_state: String,
    description: String,
    fragment_path: String,
}

pub fn collect_services() -> Vec<ServiceInfo> {
    let mut by_unit: HashMap<String, ServiceInfo> = HashMap::new();

    let list_out = Command::new("systemctl")
        .args([
            "list-units",
            "--type=service",
            "--all",
            "--plain",
            "--no-legend",
            "--no-pager",
        ])
        .output();
    if let Ok(out) = list_out {
        let text = String::from_utf8_lossy(&out.stdout);
        for line in text.lines() {
            let mut toks: Vec<&str> = line.split_whitespace().collect();
            if toks.is_empty() {
                continue;
            }
            if toks[0] == "●" || toks[0].starts_with('●') {
                if toks[0].len() > 3 {
                    toks[0] = &toks[0][3..];
                } else {
                    toks.remove(0);
                }
            }
            if toks.len() < 4 {
                continue;
            }
            let unit = toks[0];
            let load = toks[1];
            let active = toks[2];
            let sub = toks[3];
            let desc = if toks.len() > 4 {
                toks[4..].join(" ")
            } else {
                String::new()
            };
            if load == "not-found" || unit.contains("@.service") {
                continue;
            }
            by_unit.insert(
                unit.to_string(),
                ServiceInfo {
                    name: unit.to_string(),
                    description: desc,
                    pid: 0,
                    state: active.to_string(),
                    sub_state: sub.to_string(),
                    status: if active == "active" && sub == "running" {
                        "Running".into()
                    } else {
                        "Stopped".into()
                    },
                    startup_type: "Manual".into(),
                    group: "system".into(),
                    logon_as: "LocalSystem".into(),
                },
            );
        }
    }

    let show_out = Command::new("systemctl")
        .args([
            "show",
            "*.service",
            "-p",
            "Id",
            "-p",
            "MainPID",
            "-p",
            "UnitFileState",
            "-p",
            "Slice",
            "-p",
            "User",
            "-p",
            "ActiveState",
            "-p",
            "SubState",
            "-p",
            "LoadState",
            "-p",
            "Description",
            "-p",
            "FragmentPath",
            "--no-pager",
        ])
        .output();
    if let Ok(out) = show_out {
        let text = String::from_utf8_lossy(&out.stdout);
        for block in text.split("\n\n") {
            let mut info = ShowInfo::default();
            let mut id = String::new();
            for line in block.lines() {
                let Some((k, v)) = line.split_once('=') else {
                    continue;
                };
                match k {
                    "Id" => id = v.to_string(),
                    "MainPID" => info.main_pid = v.parse().unwrap_or(0),
                    "UnitFileState" => info.unit_file_state = v.to_string(),
                    "Slice" => info.slice = v.to_string(),
                    "User" => info.user = v.to_string(),
                    "ActiveState" => info.active_state = v.to_string(),
                    "SubState" => info.sub_state = v.to_string(),
                    "LoadState" => info.load_state = v.to_string(),
                    "Description" => info.description = v.to_string(),
                    "FragmentPath" => info.fragment_path = v.to_string(),
                    _ => {}
                }
            }
            if id.is_empty() {
                continue;
            }
            let startup_type = map_startup_type(&info.unit_file_state);
            let entry = by_unit.entry(id.clone()).or_insert_with(|| ServiceInfo {
                name: id.clone(),
                description: info.description.clone(),
                pid: 0,
                state: info.active_state.clone(),
                sub_state: info.sub_state.clone(),
                status: if info.active_state == "active" && info.sub_state == "running" {
                    "Running".into()
                } else {
                    "Stopped".into()
                },
                startup_type: startup_type.clone(),
                group: "system".into(),
                logon_as: "LocalSystem".into(),
            });
            entry.pid = info.main_pid;
            entry.startup_type = startup_type;
            if !info.slice.is_empty() {
                entry.group = info.slice.trim_end_matches(".slice").to_string();
            }
            entry.logon_as = if info.user.is_empty() || info.user == "root" {
                "LocalSystem".into()
            } else {
                info.user.clone()
            };
            if entry.description.is_empty() && !info.description.is_empty() {
                entry.description = info.description.clone();
            }
            // `show` is authoritative for the current state.
            if !info.active_state.is_empty() {
                entry.state = info.active_state.clone();
                entry.sub_state = info.sub_state.clone();
                entry.status = if info.active_state == "active" && info.sub_state == "running" {
                    "Running".into()
                } else {
                    "Stopped".into()
                };
            }
        }
    }

    let mut services: Vec<ServiceInfo> = by_unit.into_values().collect();
    services.sort_by(|a, b| {
        b.status
            .cmp(&a.status)
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });
    services
}

fn map_startup_type(unit_file_state: &str) -> String {
    match unit_file_state {
        "enabled" | "enabled-runtime" | "linked" | "linked-runtime" | "alias" => {
            "Automatic".to_string()
        }
        "disabled" | "disabled-runtime" | "masked" | "masked-runtime" => "Disabled".to_string(),
        "static" | "indirect" | "generated" | "transient" | "" => "Manual".to_string(),
        other => format!("Manual ({other})"),
    }
}
