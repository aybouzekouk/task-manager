//! XDG desktop-entry metadata: application identities, icons, and autostart
//! (startup apps) management.

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use super::StartupApp;

#[derive(Clone, Debug)]
pub struct DesktopEntry {
    pub id: String,
    pub name: String,
    pub generic_name: String,
    pub comment: String,
    pub exec: String,
    pub exe_bin: String,
    pub icon: String,
    pub categories: String,
    pub terminal: bool,
    pub no_display: bool,
    pub hidden: bool,
    pub startup_enabled: Option<bool>,
    pub path: PathBuf,
    pub user_file: bool,
}

#[derive(Clone, Debug)]
pub struct DesktopApp {
    pub entry: DesktopEntry,
}

impl DesktopApp {
    pub fn name(&self) -> &str {
        &self.entry.name
    }
    pub fn comment(&self) -> &str {
        &self.entry.comment
    }
    pub fn icon(&self) -> &str {
        &self.entry.icon
    }

    /// Whether this entry looks like a GUI application (Task Manager's "Apps").
    pub fn is_gui(&self) -> bool {
        if self.entry.terminal || self.entry.no_display || self.entry.hidden {
            return false;
        }
        let cats = self.entry.categories.to_ascii_lowercase();
        const GUI_CATS: &[&str] = &[
            "audiovideo",
            "development",
            "education",
            "game",
            "graphics",
            "network",
            "office",
            "science",
            "settings",
            "system",
            "utility",
        ];
        if cats.is_empty() {
            // No category metadata: treat entries with an icon as GUI apps.
            return !self.entry.icon.is_empty() || self.entry.name != self.entry.exe_bin;
        }
        GUI_CATS.iter().any(|c| cats.contains(c))
    }
}

pub struct DesktopDb {
    pub apps: Vec<DesktopApp>,
    by_id: HashMap<String, usize>,
    by_exe: HashMap<String, usize>,
}

fn home_dir() -> PathBuf {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/tmp"))
}

fn data_home() -> PathBuf {
    std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| home_dir().join(".local/share"))
}

fn config_home() -> PathBuf {
    std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| home_dir().join(".config"))
}

/// Parse a freedesktop desktop entry's `[Desktop Entry]` group.
pub fn parse_desktop_entry(path: &Path) -> Option<DesktopEntry> {
    let text = fs::read_to_string(path).ok()?;
    let id = path.file_stem()?.to_string_lossy().to_string();

    let mut in_main = false;
    let mut name = String::new();
    let mut generic_name = String::new();
    let mut comment = String::new();
    let mut exec = String::new();
    let mut icon = String::new();
    let mut categories = String::new();
    let mut entry_type = String::new();
    let mut terminal = false;
    let mut no_display = false;
    let mut hidden = false;
    let mut startup_enabled: Option<bool> = None;

    for raw in text.lines() {
        let line = raw.trim();
        if line.starts_with('[') {
            if in_main {
                break;
            }
            in_main = line == "[Desktop Entry]";
            continue;
        }
        if !in_main || line.starts_with('#') {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let key = key.trim();
        let value = value.trim();
        match key {
            "Name" => name = unescape(value),
            "GenericName" => generic_name = unescape(value),
            "Comment" => comment = unescape(value),
            "Exec" => exec = unescape(value),
            "Icon" => icon = value.to_string(),
            "Categories" => categories = value.to_string(),
            "Type" => entry_type = value.to_string(),
            "Terminal" => terminal = value.eq_ignore_ascii_case("true"),
            "NoDisplay" => no_display = value.eq_ignore_ascii_case("true"),
            "Hidden" => hidden = value.eq_ignore_ascii_case("true"),
            "X-GNOME-Autostart-enabled" => {
                startup_enabled = Some(!value.eq_ignore_ascii_case("false"))
            }
            _ => {}
        }
    }
    if entry_type != "Application" || name.is_empty() {
        return None;
    }
    let exe_bin = exec_binary(&exec);
    Some(DesktopEntry {
        id,
        name,
        generic_name,
        comment,
        exec,
        exe_bin,
        icon,
        categories,
        terminal,
        no_display,
        hidden,
        startup_enabled,
        path: path.to_path_buf(),
        user_file: path.starts_with(config_home()),
    })
}

fn unescape(v: &str) -> String {
    let mut out = String::with_capacity(v.len());
    let mut chars = v.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.next() {
                Some('s') => out.push(' '),
                Some('n') => out.push('\n'),
                Some('t') => out.push('\t'),
                Some('\\') => out.push('\\'),
                Some(other) => out.push(other),
                None => {}
            }
        } else {
            out.push(c);
        }
    }
    out
}

/// Best-effort executable basename from a desktop `Exec=` line.
pub fn exec_binary(exec: &str) -> String {
    let mut tokens = split_exec(exec).into_iter();
    while let Some(tok) = tokens.next() {
        if tok.is_empty() || tok.contains('=') && !tok.starts_with('/') {
            continue; // env assignment
        }
        let base = Path::new(&tok)
            .file_name()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_default();
        match base.as_str() {
            "env" => continue,
            "flatpak" => {
                // flatpak run org.example.App
                let mut prev = String::new();
                for t in tokens.by_ref() {
                    if prev == "run" {
                        return t;
                    }
                    prev = t;
                }
                return String::new();
            }
            "sh" | "bash" | "python" | "python3" => return base,
            _ => return base,
        }
    }
    String::new()
}

fn split_exec(exec: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut quote: Option<char> = None;
    for c in exec.chars() {
        match (quote, c) {
            (Some(q), c) if c == q => quote = None,
            (Some(_), c) => cur.push(c),
            (None, '"') | (None, '\'') => quote = Some(c),
            (None, c) if c.is_whitespace() => {
                if !cur.is_empty() {
                    out.push(std::mem::take(&mut cur));
                }
            }
            (None, c) => cur.push(c),
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

fn desktop_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    dirs.push(config_home().join("applications")); // user overrides first
    dirs.push(data_home().join("applications"));
    dirs.push(data_home().join("flatpak/exports/share/applications"));
    dirs.push(PathBuf::from("/var/lib/flatpak/exports/share/applications"));
    dirs.push(PathBuf::from("/var/lib/snapd/desktop/applications"));
    dirs.push(PathBuf::from("/usr/local/share/applications"));
    dirs.push(PathBuf::from("/usr/share/applications"));
    dirs.push(PathBuf::from("/var/lib/snapd/desktop/applications"));
    dirs
}

impl DesktopDb {
    pub fn load() -> Self {
        let mut seen: HashMap<String, ()> = HashMap::new();
        let mut apps = Vec::new();
        for dir in desktop_dirs() {
            let Ok(rd) = fs::read_dir(&dir) else { continue };
            let mut files: Vec<PathBuf> = rd
                .filter_map(|e| e.ok().map(|e| e.path()))
                .filter(|p| p.extension().map(|e| e == "desktop").unwrap_or(false))
                .collect();
            files.sort();
            for path in files {
                let Some(entry) = parse_desktop_entry(&path) else {
                    continue;
                };
                let key = entry.id.to_lowercase();
                if seen.contains_key(&key) {
                    continue;
                }
                seen.insert(key, ());
                apps.push(DesktopApp { entry });
            }
        }

        let mut db = DesktopDb {
            apps,
            by_id: HashMap::new(),
            by_exe: HashMap::new(),
        };
        db.rebuild_index();
        db
    }

    fn rebuild_index(&mut self) {
        self.by_id.clear();
        self.by_exe.clear();
        // First pass: GUI apps get priority for aliases and exe names.
        for pass in [true, false] {
            for (i, app) in self.apps.iter().enumerate() {
                let gui = app.is_gui();
                if gui != pass {
                    continue;
                }
                let id = app.entry.id.to_lowercase();
                self.by_id.entry(id.clone()).or_insert(i);
                if let Some(last) = id.rsplit('.').next() {
                    if last != id {
                        self.by_id.entry(last.to_string()).or_insert(i);
                    }
                }
                // Snap desktop ids look like `firefox_firefox`.
                if let Some((a, b)) = id.split_once('_') {
                    self.by_id.entry(a.to_string()).or_insert(i);
                    self.by_id.entry(b.to_string()).or_insert(i);
                    self.by_id.entry(format!("{a}.{b}")).or_insert(i);
                }
                if let Some(stripped) = id.strip_prefix("org.gnome.") {
                    self.by_id.entry(stripped.to_string()).or_insert(i);
                }
                if gui && !app.entry.exe_bin.is_empty() {
                    self.by_exe
                        .entry(app.entry.exe_bin.to_lowercase())
                        .or_insert(i);
                }
            }
        }
    }

    /// Resolve a desktop id or a loose app key (systemd scope / snap name).
    pub fn lookup_id(&self, key: &str) -> Option<&DesktopApp> {
        let k = key.trim().to_lowercase();
        if k.is_empty() {
            return None;
        }
        if let Some(&i) = self.by_id.get(&k) {
            return Some(&self.apps[i]);
        }
        for prefix in ["app-", "gnome-", "org.gnome.", "snap:", "flatpak:"] {
            if let Some(rest) = k.strip_prefix(prefix) {
                if let Some(&i) = self.by_id.get(rest) {
                    return Some(&self.apps[i]);
                }
            }
        }
        None
    }

    pub fn lookup_exe(&self, exe: &str) -> Option<&DesktopApp> {
        let base = Path::new(exe).file_name()?.to_string_lossy().to_lowercase();
        let base = base.strip_suffix(".bin").unwrap_or(&base);
        self.by_exe.get(base).map(|&i| &self.apps[i])
    }
}

/// Turn a desktop id or exec name into a human friendly label.
pub fn pretty_app_name(key: &str) -> String {
    let lower = key.to_lowercase();
    let special = [
        ("firefox", "Firefox"),
        ("chromium", "Chromium"),
        ("chrome", "Google Chrome"),
        ("nautilus", "Files"),
        ("gnome-terminal", "Terminal"),
        ("terminal", "Terminal"),
        ("code", "Visual Studio Code"),
        ("codium", "VSCodium"),
        ("zed", "Zed"),
        ("gnome-control-center", "Settings"),
        ("settings", "Settings"),
        ("gnome-calculator", "Calculator"),
        ("gnome-software", "Software"),
        ("snap-store", "App Center"),
        ("gnome-system-monitor", "System Monitor"),
        ("gnome-clocks", "Clocks"),
        ("gnome-calendar", "Calendar"),
        ("gnome-weather", "Weather"),
        ("gnome-maps", "Maps"),
        ("vlc", "VLC media player"),
        ("spotify", "Spotify"),
        ("discord", "Discord"),
        ("slack", "Slack"),
        ("steam", "Steam"),
        ("gimp", "GIMP"),
        ("inkscape", "Inkscape"),
        ("blender", "Blender"),
        ("libreoffice", "LibreOffice"),
        ("evince", "Document Viewer"),
        ("eog", "Image Viewer"),
        ("totem", "Videos"),
        ("rhythmbox", "Rhythmbox"),
        ("thunderbird", "Thunderbird"),
        ("gnome-text-editor", "Text Editor"),
        ("gedit", "Text Editor"),
        ("gnome-disks", "Disks"),
        ("missioncenter", "Mission Center"),
    ];
    for (needle, name) in special {
        if lower == needle || lower.ends_with(&format!(".{needle}")) || lower.starts_with(needle) {
            return name.to_string();
        }
    }
    let last = lower.rsplit('.').next().unwrap_or(&lower);
    last.split(['-', '_'])
        .filter(|s| !s.is_empty() && !matches!(*s, "bin" | "gtk"))
        .map(|s| {
            let mut c = s.chars();
            match c.next() {
                Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn autostart_dirs() -> Vec<PathBuf> {
    let mut dirs = vec![
        config_home().join("autostart"), // user entries win over system ones
        PathBuf::from("/etc/xdg/autostart"),
    ];
    if let Some(dirs_env) = std::env::var_os("XDG_CONFIG_DIRS") {
        for d in std::env::split_paths(&dirs_env) {
            dirs.push(d.join("autostart"));
        }
    }
    dirs
}

pub fn collect_startup_apps() -> Vec<StartupApp> {
    let mut seen: HashMap<String, StartupEntry> = HashMap::new();
    for dir in autostart_dirs() {
        let Ok(rd) = fs::read_dir(&dir) else { continue };
        let mut files: Vec<PathBuf> = rd
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| p.extension().map(|e| e == "desktop").unwrap_or(false))
            .collect();
        files.sort();
        for path in files {
            let Some(entry) = parse_desktop_entry(&path) else {
                continue;
            };
            let key = entry.id.to_lowercase();
            let user_level = path.starts_with(config_home());
            match seen.get_mut(&key) {
                Some(existing) => {
                    // A user-level file overrides the system one. A user file that
                    // only carries Hidden=true disables the system entry.
                    if user_level {
                        existing.user_file = Some(entry);
                    }
                }
                None => {
                    seen.insert(
                        key.clone(),
                        StartupEntry {
                            id: entry.id.clone(),
                            system_file: if user_level {
                                None
                            } else {
                                Some(entry.clone())
                            },
                            user_file: if user_level { Some(entry) } else { None },
                        },
                    );
                }
            }
        }
    }

    let mut apps = Vec::new();
    for (_, e) in seen {
        let effective = e.user_file.clone().or_else(|| e.system_file.clone());
        let Some(eff) = effective else { continue };
        let enabled = match &e.user_file {
            Some(u) => !u.hidden && u.startup_enabled != Some(false),
            None => !eff.hidden && eff.startup_enabled != Some(false),
        };
        // NoDisplay only hides an entry from application menus; desktop
        // sessions still honour it for autostart, so keep it here.
        if e.user_file.is_none() && eff.hidden {
            continue; // hidden system entry: not a startup app
        }
        if e.system_file.is_none() && eff.no_display {
            continue;
        }
        let source_path = e
            .system_file
            .as_ref()
            .map(|s| s.path.clone())
            .unwrap_or_else(|| eff.path.clone());
        let command = eff.exec.split_whitespace().next().unwrap_or("").to_string();
        let command = Path::new(&command)
            .file_name()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or(command);
        apps.push(StartupApp {
            id: e.id.clone(),
            name: eff.name.clone(),
            publisher: publisher_for(&e.id, &eff.exe_bin),
            command,
            path: source_path.to_string_lossy().to_string(),
            source: e
                .system_file
                .as_ref()
                .map(|_| "System".to_string())
                .unwrap_or_else(|| "User".to_string()),
            enabled,
            impact: startup_impact(&e.id, &eff.name).to_string(),
            startup_type: "Autostart (XDG)".to_string(),
            icon_hint: format!("{} {}", eff.icon, e.id).to_lowercase(),
            system_entry: e.system_file.is_some(),
        });
    }
    apps.sort_by(|a, b| {
        b.enabled
            .cmp(&a.enabled)
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });
    apps
}

struct StartupEntry {
    id: String,
    system_file: Option<DesktopEntry>,
    user_file: Option<DesktopEntry>,
}

fn publisher_for(id: &str, exe: &str) -> String {
    let lower = id.to_lowercase();
    if lower.contains("gnome")
        || lower.contains("gtk")
        || lower.contains("gsettings")
        || lower.contains("at-spi")
        || lower.contains("geoclue")
        || lower.contains("evolution")
    {
        "GNOME".into()
    } else if lower.contains("update-notifier") || lower.contains("apport") {
        "Ubuntu".into()
    } else if lower.contains("orca") {
        "GNOME".into()
    } else if lower.contains("cliphist") {
        "Third-party".into()
    } else if lower.contains("im-launch") || lower.contains("im-config") {
        "System".into()
    } else if lower.contains("ubuntu") {
        "Ubuntu".into()
    } else if lower.contains("deja") {
        "GNOME".into()
    } else if lower.contains("snap") {
        "Snap".into()
    } else if lower.contains("evolution") {
        "GNOME".into()
    } else if lower.contains("nvidia") {
        "NVIDIA".into()
    } else if lower.contains("insync") || lower.contains("dropbox") {
        "Third-party".into()
    } else if exe.is_empty() {
        "System".into()
    } else {
        let first = id.split('.').next().unwrap_or("System");
        let mut c = first.chars();
        match c.next() {
            Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
            None => "System".into(),
        }
    }
}

/// Heuristic startup impact. Linux has no `StartupApproved` database, so the
/// classification uses known-heavy daemons plus the entry's autostart delay.
fn startup_impact(id: &str, name: &str) -> &'static str {
    let s = format!("{id} {name}").to_lowercase();
    const HIGH: &[&str] = &[
        "deja",
        "evolution",
        "geoclue",
        "update",
        "index",
        "tracker",
        "steam",
        "docker",
        "slack",
        "discord",
        "dropbox",
        "insync",
    ];
    const MEDIUM: &[&str] = &[
        "daemon", "monitor", "backup", "sync", "agent", "applet", "assist", "welcome", "notify",
        "cloud", "share",
    ];
    if HIGH.iter().any(|k| s.contains(k)) {
        "High"
    } else if MEDIUM.iter().any(|k| s.contains(k)) {
        "Medium"
    } else {
        "Low"
    }
}

/// Enable or disable an XDG autostart entry by writing (or updating) a
/// user-level override in `~/.config/autostart`.
///
/// * Disabling writes the original entry plus `Hidden=true` /
///   `X-GNOME-Autostart-enabled=false` to the user directory.
/// * Enabling removes `Hidden=true` from the user file in place, and drops a
///   minimal user override when the real entry lives in `/etc/xdg/autostart`.
pub fn set_startup_enabled(app: &StartupApp, enabled: bool) -> Result<(), String> {
    let dir = config_home().join("autostart");
    let user_path = dir.join(format!("{}.desktop", app.id));
    if enabled {
        if !user_path.exists() {
            return Ok(());
        }
        let text = fs::read_to_string(&user_path).map_err(|e| e.to_string())?;
        let has_user_body = text.lines().any(|l| {
            let t = l.trim();
            !t.is_empty() && !t.starts_with('[') && !t.starts_with('#') && !t.starts_with("Hidden=")
        });
        if app.system_entry && !has_user_body {
            // A minimal override that only hid the system entry: drop it.
            fs::remove_file(&user_path).map_err(|e| e.to_string())?;
            return Ok(());
        }
        let mut out = String::new();
        for line in text.lines() {
            let key = line.split('=').next().unwrap_or("").trim();
            if key == "Hidden" {
                continue;
            }
            if key == "X-GNOME-Autostart-enabled" {
                out.push_str("X-GNOME-Autostart-enabled=true\n");
            } else {
                out.push_str(line);
                out.push('\n');
            }
        }
        fs::write(&user_path, out).map_err(|e| e.to_string())?;
        return Ok(());
    }

    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let original = fs::read_to_string(&app.path)
        .or_else(|_| fs::read_to_string(&user_path))
        .unwrap_or_default();
    let mut out = String::new();
    let mut replaced = false;
    for line in original.lines() {
        let key = line.split('=').next().unwrap_or("").trim();
        if key == "Hidden" {
            out.push_str("Hidden=true\n");
            replaced = true;
        } else if key == "X-GNOME-Autostart-enabled" {
            out.push_str("X-GNOME-Autostart-enabled=false\n");
        } else {
            out.push_str(line);
            out.push('\n');
        }
    }
    if !replaced {
        out.push_str("Hidden=true\n");
    }
    fs::write(&user_path, out).map_err(|e| e.to_string())?;
    Ok(())
}
