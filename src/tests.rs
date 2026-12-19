//! Unit and backend integration tests.

use crate::app::parse_cpu_list;
use crate::sys::{self, ProcGroup};
use crate::util::*;

#[test]
fn formats_byte_sizes() {
    assert_eq!(format_bytes(512), "512 B");
    assert_eq!(format_bytes(2048), "2 KB");
    assert_eq!(format_bytes(5 * 1024 * 1024), "5.0 MB");
    assert_eq!(format_bytes(3 * 1024 * 1024 * 1024), "3.0 GB");
    assert_eq!(format_memory(0), "0 MB");
    assert_eq!(format_memory(120 * 1024 * 1024), "120.0 MB");
    assert_eq!(format_memory(2 * 1024 * 1024 * 1024), "2.0 GB");
}

#[test]
fn formats_rates_and_percentages() {
    assert_eq!(format_net_rate(0.0), "0 Mbps");
    assert_eq!(format_rate(1024.0 * 1024.0), "1.0 MB/s");
    assert_eq!(format_net_rate(125_000.0), "1.0 Mbps"); // 1 Mbit/s
    assert_eq!(format_pct(0.0), "0%");
    assert_eq!(format_pct(12.4), "12%");
    assert_eq!(format_pct(0.42), "0.4%");
}

#[test]
fn formats_uptime_and_counts() {
    assert_eq!(format_uptime(0), "0:00:00:00");
    assert_eq!(format_uptime(90_061), "1:01:01:01");
    assert_eq!(format_cpu_time(65.0), "1:05");
    assert_eq!(format_cpu_time(3_725.0), "1:02:05");
    assert_eq!(format_count(1_234_567u64), "1,234,567");
    assert_eq!(format_count(999u64), "999");
}

#[test]
fn parses_cpu_lists() {
    assert_eq!(parse_cpu_list("0", 8), Ok(vec![0]));
    assert_eq!(parse_cpu_list("0, 1, 2-4", 8), Ok(vec![0, 1, 2, 3, 4]));
    assert_eq!(parse_cpu_list("3,2,2,1-2", 4), Ok(vec![1, 2, 3]));
    assert_eq!(parse_cpu_list("", 4), Ok(vec![]));
    assert!(parse_cpu_list("8", 8).is_err());
    assert!(parse_cpu_list("5-3", 8).is_err());
    assert!(parse_cpu_list("abc", 8).is_err());
}

#[test]
fn parses_desktop_exec_lines() {
    assert_eq!(
        sys::desktop::exec_binary("nautilus --new-window %U"),
        "nautilus"
    );
    assert_eq!(
        sys::desktop::exec_binary("env FOO=1 /usr/bin/code --unity-launch"),
        "code"
    );
    assert_eq!(
        sys::desktop::exec_binary("flatpak run org.mozilla.firefox %u"),
        "org.mozilla.firefox"
    );
    assert_eq!(
        sys::desktop::exec_binary("\"/opt/My App/run\" --flag"),
        "run"
    );
    assert_eq!(sys::desktop::exec_binary(""), "");
}

#[test]
fn desktop_database_resolves_known_icons() {
    // Every dial entry must at least produce a stable, non-panicking lookup.
    let db = sys::desktop::DesktopDb::load();
    for app in &db.apps {
        assert!(!app.entry.id.is_empty());
        assert!(!app.name().is_empty());
    }
    let _ = db.lookup_id("org.gnome.Nautilus");
    let _ = db.lookup_exe("/usr/bin/nautilus");
    let _ = db.lookup_id("this-app-does-not-exist");
}

#[test]
fn sampler_produces_consistent_snapshot() {
    let sampler = sys::Sampler::start(400);
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(3);
    while sampler.snapshot().generation < 3 && std::time::Instant::now() < deadline {
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    let snap = sampler.snapshot();
    assert!(
        snap.generation >= 3,
        "sampler produced {} samples",
        snap.generation
    );

    // Host
    assert!(snap.host.logical >= 1);
    assert!(snap.host.mem_total > 0);
    assert_eq!(snap.cpu.logical, snap.host.logical);

    // CPU
    assert_eq!(snap.cpu.per_core.len(), snap.cpu.logical);
    assert!(snap.cpu.usage >= 0.0 && snap.cpu.usage <= 100.0);
    assert!(snap.cpu.per_core.iter().all(|c| *c >= 0.0 && *c <= 100.0));
    assert!(snap.cpu.speed_mhz > 0.0, "cpu speed should be readable");

    // Memory
    assert!(snap.mem.total > 0);
    assert!(snap.mem.used <= snap.mem.total);
    assert!(snap.mem.used + snap.mem.available <= snap.mem.total + 1024 * 1024);
    assert!(snap.mem.used_pct >= 0.0 && snap.mem.used_pct <= 100.0);
    assert!(snap.mem.commit_limit >= snap.mem.committed);

    // Processes
    assert!(snap.processes.len() > 10);
    assert!(snap.process(1).is_some(), "init/systemd should be visible");
    assert!(
        snap.process(std::process::id()).is_some(),
        "our own process should be visible"
    );
    assert!(snap.processes.iter().all(|p| p.cpu_pct >= 0.0));
    assert!(snap.processes.iter().all(|p| p.threads >= 1));
    assert!(snap.processes.iter().any(|p| p.group == ProcGroup::System));
    assert!(
        snap.processes
            .iter()
            .any(|p| p.group == ProcGroup::Background)
    );

    // Process CPU is normalised to the whole machine, so the sum tracks total CPU.
    let sum_cpu: f32 = snap.processes.iter().map(|p| p.cpu_pct).sum();
    assert!(sum_cpu > 0.0, "some process should have used CPU");
    let tolerance = 12.0 + snap.cpu.usage * 0.35;
    assert!(
        (sum_cpu - snap.cpu.usage).abs() <= tolerance,
        "sum of process CPU {sum_cpu:.2} vs total {:.2}",
        snap.cpu.usage
    );

    // Apps aggregate their processes.
    for (key, g) in &snap.groups {
        assert!(g.pids.len() >= 1, "group {key} must own processes");
        assert!(g.memory > 0);
        for pid in &g.pids {
            let p = snap.process(*pid).expect("group pid must exist");
            assert_eq!(p.app_key.as_deref(), Some(key.as_str()));
        }
    }

    // History is being recorded.
    assert!(snap.history.cpu.len() >= 1);
    assert!(snap.history.cpu.len() <= sys::HISTORY_LEN);
    assert_eq!(snap.history.cpu_cores.len(), snap.host.logical);

    // Disk / GPU / network adapters are discovered with sane values.
    for d in &snap.disks {
        assert!(d.capacity > 0);
        assert!(d.active_pct >= 0.0 && d.active_pct <= 100.0);
    }
    for g in &snap.gpus {
        assert!(!g.name.is_empty());
        assert!(g.usage_pct >= 0.0 && g.usage_pct <= 100.0);
        assert!(g.engines.iter().all(|(n, _)| !n.starts_with("capacity")));
    }
    for n in &snap.nets {
        assert!(n.usage_pct >= 0.0 && n.usage_pct <= 100.0);
    }

    // Service + startup inventory (best effort: systemd may be absent in containers).
    if std::path::Path::new("/run/systemd/system").exists() {
        assert!(
            !snap.services.is_empty(),
            "systemd is running, services should be listed"
        );
        assert!(snap.services.iter().any(|s| s.status == "Running"));
        assert!(snap.services.iter().all(|s| s.name.ends_with(".service")));
    }
}

#[test]
fn process_actions_are_guarded() {
    // PID 1 and our own process must never be endable through the API.
    assert!(sys::actions::end_task(1, "systemd").is_err());
    assert!(sys::actions::end_task(std::process::id(), "self").is_err());
    assert!(sys::actions::kill_task(1, "systemd").is_err());
    assert!(sys::actions::set_affinity(1, "systemd", &[]).is_err());
    assert!(sys::actions::run_new_task("   ", None).is_err());
    // Affinity of our own process round-trips.
    let cpus = sys::actions::get_affinity(std::process::id()).expect("affinity readable");
    assert!(!cpus.is_empty());
}

#[test]
fn ends_a_real_child_process() {
    let mut child = std::process::Command::new("sleep")
        .arg("30")
        .spawn()
        .expect("spawn sleep");
    let pid = child.id();
    let msg = sys::actions::set_priority(pid, "sleep", sys::actions::PriorityClass::BelowNormal)
        .expect("renice child");
    assert!(msg.contains("Below normal"));
    let msg = sys::actions::set_efficiency(pid, "sleep", true).expect("efficiency mode");
    assert!(msg.contains("enabled"));
    let msg = sys::actions::end_task(pid, "sleep").expect("end task");
    assert!(msg.contains("Ended task"));
    let status = child.wait().expect("reap child");
    assert!(!status.success());
}

#[test]
fn parses_nvidia_smi_gpu_output() {
    use crate::sys::procfs::{normalize_pci_bus, parse_nvidia_gpus};

    assert_eq!(normalize_pci_bus("00000000:01:00.0"), "0000:01:00.0");
    assert_eq!(normalize_pci_bus("0000:01:00.0"), "0000:01:00.0");

    let text = "NVIDIA GeForce RTX 3090, 595.99.02, 00000000:01:00.0, 33, 11, 2, 1, 43, 1025, 24576, 37.19, 350.00, 225, 405\n";
    let gpus = parse_nvidia_gpus(text, true);
    assert_eq!(gpus.len(), 1);
    let g = &gpus[0];
    assert_eq!(g.name, "NVIDIA GeForce RTX 3090");
    assert_eq!(g.driver_version, "595.99.02");
    assert_eq!(g.pci, "0000:01:00.0");
    assert_eq!(g.util_gpu, 33.0);
    assert_eq!(g.util_mem, 11.0);
    assert_eq!(g.util_enc, 2.0);
    assert_eq!(g.util_dec, 1.0);
    assert_eq!(g.temp_c, Some(43.0));
    assert_eq!(g.mem_used, 1025 * 1024 * 1024);
    assert_eq!(g.mem_total, 24576 * 1024 * 1024);
    assert_eq!(g.power_draw_w, Some(37.19));
    assert_eq!(g.power_limit_w, Some(350.0));
    assert_eq!(g.clock_core_mhz, Some(225));
    assert_eq!(g.clock_mem_mhz, Some(405));

    // Basic 7-column fallback query.
    let basic = "NVIDIA GeForce RTX 3060, 550.54.14, 00000000:01:00.0, 5, 400, 12288, 38\n";
    let gpus = parse_nvidia_gpus(basic, false);
    let g = &gpus[0];
    assert_eq!(g.util_gpu, 5.0);
    assert_eq!(g.mem_used, 400 * 1024 * 1024);
    assert_eq!(g.mem_total, 12288 * 1024 * 1024);
    assert_eq!(g.temp_c, Some(38.0));
    assert_eq!(g.power_draw_w, None);

    // Unsupported fields come back as [N/A] / [Not Supported] / N/A.
    let partial = "NVIDIA GeForce RTX 3060, 550.54.14, 00000000:01:00.0, 5, [N/A], [Not Supported], N/A, [N/A], 400, 12288, [N/A], [N/A], N/A, N/A\n";
    let gpus = parse_nvidia_gpus(partial, true);
    assert_eq!(gpus.len(), 1);
    assert_eq!(gpus[0].util_mem, 0.0);
    assert_eq!(gpus[0].temp_c, None);
    assert_eq!(gpus[0].power_draw_w, None);
    assert_eq!(gpus[0].clock_core_mhz, None);
    assert_eq!(gpus[0].mem_used, 400 * 1024 * 1024);
}

#[test]
fn parses_nvidia_smi_process_output() {
    use crate::sys::procfs::{parse_nvidia_compute_apps, parse_nvidia_pmon};

    let mut procs = std::collections::HashMap::new();
    parse_nvidia_compute_apps("7124, 83\n25905, 39\n999, N/A\nbad, 12\n", &mut procs);
    assert_eq!(procs[&7124].mem, 83 * 1024 * 1024);
    assert_eq!(procs[&25905].mem, 39 * 1024 * 1024);
    assert!(!procs.contains_key(&999));

    let pmon = "# gpu pid type sm mem enc dec jpg ofa command\n    0    3067     G     29     12      -      -      -      -    gnome-shell\n    0    7124   C+G      -      -      -      -      -      -    blender\n";
    parse_nvidia_pmon(pmon, &mut procs);
    assert_eq!(procs[&3067].gpu_pct, 29.0);
    assert_eq!(procs[&3067].engine, "3D");
    assert_eq!(procs[&7124].gpu_pct, 0.0);
    assert_eq!(procs[&7124].engine, "");
    assert_eq!(procs[&7124].mem, 83 * 1024 * 1024);

    let extra = "0 4000 G 1 5 2 60 - - ffmpeg\n0 5000 C 7 - - - - - trainer\n";
    let mut pros = std::collections::HashMap::new();
    parse_nvidia_pmon(extra, &mut pros);
    assert_eq!(pros[&4000].engine, "Video Decode");
    assert_eq!(pros[&4000].gpu_pct, 1.0);
    assert_eq!(pros[&5000].engine, "Compute");
}

#[test]
fn column_layout_normalizes_order_and_clamps_widths() {
    use crate::columns::{ColumnLayout, ProcColumn};
    use std::collections::HashMap;

    let order = vec![
        "gpu".to_string(),
        "bogus".to_string(),
        "gpu".to_string(),
        "cpu".to_string(),
    ];
    let mut widths = HashMap::new();
    widths.insert("name".to_string(), 5.0); // below the Name minimum
    widths.insert("cpu".to_string(), 1.0e9); // above MAX_COL_WIDTH
    widths.insert("memory".to_string(), f32::NAN); // garbage -> default
    widths.insert("unknown".to_string(), 123.0);
    let hidden = vec!["gpu_engine".to_string(), "bogus".to_string()];
    let layout = ColumnLayout::<ProcColumn>::from_settings(&order, &widths, &hidden);

    // Unknown/duplicate keys are dropped; missing columns are appended in
    // their default order.
    assert_eq!(
        layout.order_keys(),
        vec![
            "gpu",
            "cpu",
            "name",
            "status",
            "memory",
            "disk",
            "network",
            "gpu_engine"
        ]
    );
    // GPU engine is opt-in, so it starts hidden.
    assert_eq!(layout.items().len(), 7);
    assert!(!layout.is_visible(ProcColumn::GpuEngine));
    assert_eq!(layout.width_f32(ProcColumn::Name), 140.0);
    assert_eq!(layout.width_f32(ProcColumn::Cpu), 1400.0);
    assert_eq!(layout.width_f32(ProcColumn::Memory), 106.0);
    assert_eq!(layout.width_f32(ProcColumn::Disk), 94.0);
}

#[test]
fn column_layout_reorders_headers_and_resets() {
    use crate::columns::{Column as _, ColumnLayout, ProcColumn};

    let mut layout = ColumnLayout::<ProcColumn>::default_layout();
    // Gap 2 is the boundary between Status and CPU.
    let cpu_x = layout.gap_offset(2);
    assert_eq!(cpu_x, 500.0 + 68.0);

    // Pointer in the left half of CPU: Memory (currently after CPU) would
    // drop before CPU.
    let gap = layout.reorder_gap(cpu_x + 10.0, "memory");
    assert_eq!(gap, Some(2));
    assert!(layout.move_to_gap("memory", gap.unwrap()));
    assert_eq!(
        &layout.order()[..4],
        &[
            ProcColumn::Name,
            ProcColumn::Status,
            ProcColumn::Memory,
            ProcColumn::Cpu
        ]
    );

    // Dropping a column within its own left or right half is a no-op.
    let memory_x = layout.gap_offset(2);
    assert_eq!(layout.reorder_gap(memory_x + 5.0, "memory"), None);
    assert_eq!(layout.reorder_gap(memory_x + 90.0, "memory"), None);
    // Unknown column or unknown key cannot be moved.
    assert_eq!(layout.reorder_gap(memory_x, "bogus"), None);
    assert!(!layout.move_to_gap("bogus", 0));
    // Dropping to the trailing gap moves a column to the end of the visible
    // columns.
    let end_gap = layout.items().len();
    assert!(layout.move_to_gap("name", end_gap));
    assert_eq!(
        layout.items().last().map(|(c, _)| *c),
        Some(ProcColumn::Name)
    );
    assert!(!layout.is_visible(ProcColumn::GpuEngine));

    // Width edits clamp and report whether the value changed.
    assert!(layout.set_width_by_key("name", 10.0));
    assert_eq!(layout.width_f32(ProcColumn::Name), 140.0);
    assert!(!layout.set_width_by_key("name", 10.1));
    assert!(!layout.set_width_by_key("bogus", 100.0));
    assert!(layout.set_width_by_key("cpu", 80.04));
    assert_eq!(layout.width_map()["cpu"], 80.0);

    // Reset one column, then everything.
    assert!(layout.reset_width_by_key("cpu"));
    assert_eq!(layout.width_f32(ProcColumn::Cpu), 78.0);
    assert!(!layout.reset_width_by_key("cpu"));
    layout.reset();
    assert_eq!(layout.order(), ProcColumn::ALL);
    assert_eq!(layout.total_width(), 1008.0);
}

#[test]
fn detail_column_layout_defaults_and_reorder() {
    use crate::columns::{ColumnLayout, DetailColumn};

    let mut layout = ColumnLayout::<DetailColumn>::default_layout();
    assert_eq!(
        layout.order_keys(),
        vec![
            "name",
            "pid",
            "status",
            "user",
            "cpu",
            "memory",
            "description",
            "handles",
            "threads",
            "priority"
        ]
    );
    assert_eq!(layout.total_width(), 1008.0);

    let cpu_x = layout.gap_offset(4);
    let gap = layout.reorder_gap(cpu_x + 4.0, "memory");
    assert_eq!(gap, Some(4));
    assert!(layout.move_to_gap("memory", 4));
    assert_eq!(layout.order()[4], DetailColumn::Memory);
    assert_eq!(layout.order()[5], DetailColumn::Cpu);
}

#[test]
fn column_visibility_hides_shows_and_keeps_one_visible() {
    use crate::columns::{Column as _, ColumnLayout, ProcColumn};

    let mut layout = ColumnLayout::<ProcColumn>::default_layout();
    assert!(!layout.is_visible(ProcColumn::GpuEngine));
    assert_eq!(layout.hidden_keys(), vec!["gpu_engine"]);
    assert_eq!(layout.total_width(), 1008.0);

    // Showing the optional GPU engine column adds its width.
    assert!(layout.set_visible_by_key("gpu_engine", true));
    assert!(layout.is_visible(ProcColumn::GpuEngine));
    assert_eq!(layout.total_width(), 1008.0 + 108.0);
    assert_eq!(layout.items().len(), 8);
    assert!(!layout.set_visible_by_key("bogus", false));

    // Hiding CPU removes its width and skips it when reordering.
    assert!(layout.set_visible_by_key("cpu", false));
    assert!(!layout.is_visible(ProcColumn::Cpu));
    assert_eq!(layout.hidden_keys(), vec!["cpu"]);
    assert_eq!(layout.total_width(), 1008.0 + 108.0 - 78.0);
    let status_x = layout.gap_offset(2);
    assert_eq!(status_x, 500.0 + 68.0);

    // Move Memory to the first gap: CPU stays hidden in its old spot.
    assert!(layout.move_to_gap("memory", 0));
    let visible: Vec<_> = layout.items().into_iter().map(|(c, _)| c).collect();
    assert_eq!(visible[0], ProcColumn::Memory);
    assert!(!layout.is_visible(ProcColumn::Cpu));
    // Showing CPU again puts it back in its stored position, after Status.
    assert!(layout.set_visible_by_key("cpu", true));
    let keys = layout.order_keys();
    assert_eq!(&keys[..4], &["memory", "name", "status", "cpu"]);

    // The last visible column cannot be hidden.
    let mut only = ColumnLayout::<ProcColumn>::default_layout();
    for col in ProcColumn::ALL {
        only.set_visible(*col, false);
    }
    let remaining: Vec<_> = only.items().into_iter().map(|(c, _)| c).collect();
    assert_eq!(remaining.len(), 1);
    assert!(!only.set_visible(remaining[0], false));

    layout.reset();
    assert_eq!(layout.hidden_keys(), vec!["gpu_engine"]);
    assert_eq!(layout.total_width(), 1008.0);
}

#[test]
fn settings_roundtrip_and_legacy_defaults_for_columns() {
    use crate::columns::{ColumnLayout, ProcColumn};
    use crate::settings::Settings;

    let mut layout = ColumnLayout::<ProcColumn>::default_layout();
    assert!(layout.move_to_gap("memory", 2));
    assert!(layout.set_width_by_key("cpu", 123.46));
    assert!(layout.set_visible_by_key("gpu_engine", true));
    assert!(layout.set_visible_by_key("disk", false));

    let mut settings = Settings::default();
    settings.proc_column_order = layout.order_keys();
    settings.proc_column_widths = layout.width_map();
    settings.proc_hidden_columns = layout.hidden_keys();
    let json = serde_json::to_string(&settings).unwrap();
    let back: Settings = serde_json::from_str(&json).unwrap();
    assert_eq!(back.proc_column_order, layout.order_keys());
    assert_eq!(back.proc_column_widths["cpu"], 123.5);
    assert_eq!(back.proc_column_widths["name"], 500.0);
    assert_eq!(back.proc_hidden_columns, vec!["disk"]);
    assert_eq!(back.detail_hidden_columns, Vec::<String>::new());
    assert_eq!(
        back.detail_column_order,
        crate::columns::default_detail_order()
    );
    assert_eq!(
        back.detail_column_widths,
        crate::columns::default_detail_widths()
    );

    // Settings written before column customization existed still load.
    let legacy = r#"{
        "theme": "dark",
        "speed_ms": 500,
        "start_page": "details",
        "always_on_top": false,
        "compact_nav": false,
        "confirm_end_task": false,
        "window_width": 1280.0,
        "window_height": 860.0
    }"#;
    let parsed: Settings = serde_json::from_str(legacy).unwrap();
    assert_eq!(
        parsed.proc_column_order,
        crate::columns::default_proc_order()
    );
    assert_eq!(
        parsed.proc_column_widths,
        crate::columns::default_proc_widths()
    );
    assert_eq!(
        parsed.proc_hidden_columns,
        crate::columns::default_proc_hidden()
    );
    assert_eq!(parsed.proc_hidden_columns, vec!["gpu_engine"]);
    assert_eq!(
        parsed.detail_column_order,
        crate::columns::default_detail_order()
    );
    assert_eq!(
        parsed.detail_column_widths,
        crate::columns::default_detail_widths()
    );
    assert_eq!(parsed.theme, "dark");

    // A partial column map falls back to defaults for the missing keys.
    let partial = r#"{"proc_column_order": ["cpu", "name"], "proc_column_widths": {"cpu": 90.0}}"#;
    let parsed: Settings = serde_json::from_str(partial).unwrap();
    assert_eq!(parsed.proc_column_order, vec!["cpu", "name"]);
    let layout = ColumnLayout::<ProcColumn>::from_settings(
        &parsed.proc_column_order,
        &parsed.proc_column_widths,
        &parsed.proc_hidden_columns,
    );
    assert_eq!(layout.width_f32(ProcColumn::Cpu), 90.0);
    assert_eq!(layout.width_f32(ProcColumn::Name), 500.0);
    assert_eq!(layout.order()[0], ProcColumn::Cpu);
    assert_eq!(layout.order()[1], ProcColumn::Name);
}
