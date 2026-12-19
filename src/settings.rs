//! Persisted user preferences (`~/.config/task-manager/settings.json`).

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// "system" | "light" | "dark"
    pub theme: String,
    /// Sampling cadence in milliseconds: 500 = High, 1000 = Normal,
    /// 4000 = Low, 0 = Paused.
    pub speed_ms: u64,
    /// Page shown at startup.
    pub start_page: String,
    pub always_on_top: bool,
    /// Collapsed navigation rail ("Fewer details").
    pub compact_nav: bool,
    pub confirm_end_task: bool,
    pub window_width: f32,
    pub window_height: f32,
    /// Processes table column order (column keys, left to right).
    pub proc_column_order: Vec<String>,
    /// Processes table column widths in pixels, keyed by column key.
    pub proc_column_widths: HashMap<String, f32>,
    /// Processes table columns hidden from view (column keys).
    pub proc_hidden_columns: Vec<String>,
    /// Details table column order (column keys, left to right).
    pub detail_column_order: Vec<String>,
    /// Details table column widths in pixels, keyed by column key.
    pub detail_column_widths: HashMap<String, f32>,
    /// Details table columns hidden from view (column keys).
    pub detail_hidden_columns: Vec<String>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            theme: "system".into(),
            speed_ms: 1000,
            start_page: "processes".into(),
            always_on_top: false,
            compact_nav: false,
            confirm_end_task: false,
            window_width: 1280.0,
            window_height: 860.0,
            proc_column_order: crate::columns::default_proc_order(),
            proc_column_widths: crate::columns::default_proc_widths(),
            proc_hidden_columns: crate::columns::default_proc_hidden(),
            detail_column_order: crate::columns::default_detail_order(),
            detail_column_widths: crate::columns::default_detail_widths(),
            detail_hidden_columns: crate::columns::default_detail_hidden(),
        }
    }
}

impl Settings {
    pub fn path() -> PathBuf {
        let base = std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| {
                std::env::var_os("HOME")
                    .map(PathBuf::from)
                    .unwrap_or_else(|| PathBuf::from("/tmp"))
                    .join(".config")
            });
        base.join("task-manager").join("settings.json")
    }

    pub fn load() -> Self {
        std::fs::read_to_string(Self::path())
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }

    pub fn save(&self) {
        let path = Self::path();
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        if let Ok(json) = serde_json::to_string_pretty(self) {
            let _ = std::fs::write(path, json);
        }
    }

    pub fn speed_label(&self) -> &'static str {
        match self.speed_ms {
            0 => "Paused",
            1..=750 => "High",
            751..=2000 => "Normal",
            _ => "Low",
        }
    }
}

/// Real-time update speed choices shown in Settings.
pub const SPEED_CHOICES: [(&str, u64); 4] = [
    ("High (0.5 s)", 500),
    ("Normal (1 s)", 1000),
    ("Low (4 s)", 4000),
    ("Paused", 0),
];
