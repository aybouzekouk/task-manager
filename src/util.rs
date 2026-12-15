//! Small pure formatting helpers shared by every page.

pub fn format_bytes(bytes: u64) -> String {
    const KIB: f64 = 1024.0;
    let b = bytes as f64;
    if b >= KIB * KIB * KIB {
        format!("{:.1} GB", b / (KIB * KIB * KIB))
    } else if b >= KIB * KIB {
        format!("{:.1} MB", b / (KIB * KIB))
    } else if b >= KIB {
        format!("{:.0} KB", b / KIB)
    } else {
        format!("{b:.0} B")
    }
}

/// Memory is always shown in MB or GB, like Task Manager's process list.
pub fn format_memory(bytes: u64) -> String {
    const MIB: f64 = 1024.0 * 1024.0;
    let b = bytes as f64;
    if b >= 1024.0 * MIB {
        format!("{:.1} GB", b / (1024.0 * MIB))
    } else if b >= MIB {
        format!("{:.1} MB", b / MIB)
    } else if b > 0.0 {
        format!("{:.1} MB", (b / MIB).max(0.1))
    } else {
        "0 MB".to_string()
    }
}

pub fn format_rate(bytes_per_sec: f64) -> String {
    const KIB: f64 = 1024.0;
    let b = bytes_per_sec.max(0.0);
    if b >= KIB * KIB * KIB {
        format!("{:.1} GB/s", b / (KIB * KIB * KIB))
    } else if b >= KIB * KIB {
        format!("{:.1} MB/s", b / (KIB * KIB))
    } else if b >= KIB {
        format!("{:.1} KB/s", b / KIB)
    } else {
        format!("{b:.0} B/s")
    }
}

/// Network throughput the way Task Manager shows it, in Mbps.
pub fn format_net_rate(bytes_per_sec: f64) -> String {
    let mbps = bytes_per_sec.max(0.0) * 8.0 / 1_000_000.0;
    if mbps >= 100.0 {
        format!("{mbps:.0} Mbps")
    } else if mbps >= 1.0 {
        format!("{mbps:.1} Mbps")
    } else if mbps >= 0.01 {
        format!("{mbps:.2} Mbps")
    } else {
        "0 Mbps".to_string()
    }
}

pub fn format_pct(v: f32) -> String {
    if !v.is_finite() || v <= 0.0 {
        "0%".to_string()
    } else if v < 1.0 {
        format!("{v:.1}%")
    } else if v < 10.0 {
        format!("{v:.1}%")
    } else {
        format!("{:.0}%", v.round())
    }
}

pub fn format_ghz(mhz: f64) -> String {
    format!("{:.2} GHz", mhz / 1000.0)
}

/// `days:hours:minutes:seconds` — the D:HH:MM:SS format Task Manager uses.
pub fn format_uptime(secs: u64) -> String {
    let d = secs / 86_400;
    let h = (secs % 86_400) / 3600;
    let m = (secs % 3600) / 60;
    let s = secs % 60;
    format!("{d}:{h:02}:{m:02}:{s:02}")
}

/// `hours:minutes:seconds` for CPU time columns.
pub fn format_cpu_time(secs: f64) -> String {
    let total = secs.max(0.0).round() as u64;
    let h = total / 3600;
    let m = (total % 3600) / 60;
    let s = total % 60;
    if h > 0 {
        format!("{h}:{m:02}:{s:02}")
    } else {
        format!("{m}:{s:02}")
    }
}

pub fn format_count(n: impl Into<u64>) -> String {
    let s = n.into().to_string();
    let bytes = s.as_bytes();
    let mut out = String::with_capacity(s.len() + s.len() / 3);
    for (i, c) in bytes.iter().enumerate() {
        if i > 0 && (bytes.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(*c as char);
    }
    out
}

pub fn format_freq_khz(khz: u64) -> String {
    if khz >= 1_000_000 {
        format!("{:.2} GHz", khz as f64 / 1_000_000.0)
    } else {
        format!("{:.0} MHz", khz as f64 / 1000.0)
    }
}

/// Convert a unix timestamp (seconds) into a local `HH:MM:SS` string using
/// `date`-free arithmetic with the system's local timezone offset.
pub fn format_local_time(unix_secs: u64) -> String {
    // Compute the local offset once from libc's tm for "now".
    let offset = local_utc_offset_secs() as i64;
    let t = (unix_secs as i64 + offset).rem_euclid(86_400);
    format!("{:02}:{:02}:{:02}", t / 3600, (t % 3600) / 60, t % 60)
}

pub fn format_local_datetime(unix_secs: u64) -> String {
    let offset = local_utc_offset_secs() as i64;
    let local = unix_secs as i64 + offset;
    let days = local.div_euclid(86_400);
    let t = local.rem_euclid(86_400);
    let (y, m, d) = civil_from_days(days);
    format!(
        "{y:04}-{m:02}-{d:02} {:02}:{:02}",
        t / 3600,
        (t % 3600) / 60
    )
}

fn local_utc_offset_secs() -> i64 {
    // SAFETY: libc::localtime_r and libc::time are thread-safe with valid pointers.
    unsafe {
        let now = libc::time(std::ptr::null_mut());
        let mut tm: libc::tm = std::mem::zeroed();
        if libc::localtime_r(&now, &mut tm).is_null() {
            return 0;
        }
        tm.tm_gmtoff as i64
    }
}

fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}
