//! Process control on Linux: signals, priorities, efficiency mode, CPU
//! affinity, launching new tasks and systemd service control.

use std::process::{Command, Stdio};
use std::time::Duration;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PriorityClass {
    Realtime,
    High,
    AboveNormal,
    Normal,
    BelowNormal,
    Low,
}

impl PriorityClass {
    pub const ALL: [PriorityClass; 6] = [
        PriorityClass::Realtime,
        PriorityClass::High,
        PriorityClass::AboveNormal,
        PriorityClass::Normal,
        PriorityClass::BelowNormal,
        PriorityClass::Low,
    ];

    pub fn label(self) -> &'static str {
        match self {
            PriorityClass::Realtime => "Realtime",
            PriorityClass::High => "High",
            PriorityClass::AboveNormal => "Above normal",
            PriorityClass::Normal => "Normal",
            PriorityClass::BelowNormal => "Below normal",
            PriorityClass::Low => "Low",
        }
    }

    pub fn from_nice(nice: i32) -> PriorityClass {
        match nice {
            i32::MIN..=-15 => PriorityClass::Realtime,
            -14..=-3 => PriorityClass::High,
            -2..=-1 => PriorityClass::AboveNormal,
            0 => PriorityClass::Normal,
            1..=9 => PriorityClass::BelowNormal,
            _ => PriorityClass::Low,
        }
    }
}

fn errno_message() -> String {
    let err = std::io::Error::last_os_error();
    match err.raw_os_error() {
        Some(libc::EPERM) | Some(libc::EACCES) => "Access is denied.".to_string(),
        Some(libc::ESRCH) => "The process has already exited.".to_string(),
        Some(libc::EINVAL) => "The request is not valid for this process.".to_string(),
        _ => err.to_string(),
    }
}

/// Friendly `Process name (PID)` for notifications.
pub fn describe(pid: u32, name: &str) -> String {
    if name.is_empty() {
        format!("PID {pid}")
    } else {
        format!("{name} (PID {pid})")
    }
}

fn protected(pid: u32, own_pid: u32) -> Result<(), String> {
    if pid <= 1 || pid == own_pid {
        return Err("Access is denied.".to_string());
    }
    Ok(())
}

/// End a task. Sends SIGTERM and escalates to SIGKILL after a short grace
/// period if the process is still alive.
pub fn end_task(pid: u32, name: &str) -> Result<String, String> {
    protected(pid, std::process::id())?;
    // SAFETY: kill(2) with a plain pid and signal number.
    let rc = unsafe { libc::kill(pid as libc::pid_t, libc::SIGTERM) };
    if rc != 0 {
        return Err(errno_message());
    }
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(1500));
        // SAFETY: signal 0 only probes for existence.
        let alive = unsafe { libc::kill(pid as libc::pid_t, 0) } == 0;
        if alive {
            // SAFETY: SIGKILL as a last resort for a process we already own.
            unsafe {
                libc::kill(pid as libc::pid_t, libc::SIGKILL);
            }
        }
    });
    Ok(format!("Ended task {}", describe(pid, name)))
}

/// Forcefully terminate immediately (used for "End task tree" second stage).
pub fn kill_task(pid: u32, name: &str) -> Result<String, String> {
    protected(pid, std::process::id())?;
    // SAFETY: kill(2) with a plain pid and signal number.
    let rc = unsafe { libc::kill(pid as libc::pid_t, libc::SIGKILL) };
    if rc != 0 {
        return Err(errno_message());
    }
    Ok(format!("Ended task {}", describe(pid, name)))
}

pub fn end_tasks(pids: &[(u32, String)]) -> (usize, Vec<String>) {
    let mut ok = 0;
    let mut errors = Vec::new();
    for (pid, name) in pids {
        match end_task(*pid, name) {
            Ok(_) => ok += 1,
            Err(e) => errors.push(format!("{}: {e}", describe(*pid, name))),
        }
    }
    (ok, errors)
}

pub fn suspend_task(pid: u32, name: &str) -> Result<String, String> {
    protected(pid, std::process::id())?;
    // SAFETY: kill(2) with SIGSTOP.
    let rc = unsafe { libc::kill(pid as libc::pid_t, libc::SIGSTOP) };
    if rc != 0 {
        return Err(errno_message());
    }
    Ok(format!("Suspended {}", describe(pid, name)))
}

pub fn resume_task(pid: u32, name: &str) -> Result<String, String> {
    protected(pid, std::process::id())?;
    // SAFETY: kill(2) with SIGCONT.
    let rc = unsafe { libc::kill(pid as libc::pid_t, libc::SIGCONT) };
    if rc != 0 {
        return Err(errno_message());
    }
    Ok(format!("Resumed {}", describe(pid, name)))
}

pub fn set_priority(pid: u32, name: &str, class: PriorityClass) -> Result<String, String> {
    protected(pid, std::process::id())?;
    if class == PriorityClass::Realtime {
        // SAFETY: sched_param is a plain C struct; sched_setscheduler is called with a valid pid.
        let rc = unsafe {
            let param = libc::sched_param { sched_priority: 1 };
            libc::sched_setscheduler(pid as libc::pid_t, libc::SCHED_FIFO, &param)
        };
        if rc != 0 {
            return Err(errno_message());
        }
        return Ok(format!(
            "Set priority of {} to Realtime",
            describe(pid, name)
        ));
    }
    let nice = match class {
        PriorityClass::Realtime => 0,
        PriorityClass::High => -5,
        PriorityClass::AboveNormal => -2,
        PriorityClass::Normal => 0,
        PriorityClass::BelowNormal => 5,
        PriorityClass::Low => 10,
    };
    // SAFETY: setpriority(2) with PRIO_PROCESS.
    let rc = unsafe { libc::setpriority(libc::PRIO_PROCESS, pid as libc::id_t, nice) };
    if rc != 0 {
        return Err(errno_message());
    }
    Ok(format!(
        "Set priority of {} to {}",
        describe(pid, name),
        class.label()
    ))
}

/// Efficiency mode lowers the process to the idle scheduling class and
/// minimum priority, like Windows' EcoQoS.
pub fn set_efficiency(pid: u32, name: &str, enabled: bool) -> Result<String, String> {
    protected(pid, std::process::id())?;
    let nice = if enabled { 19 } else { 0 };
    // SAFETY: setpriority(2) with PRIO_PROCESS.
    let rc = unsafe { libc::setpriority(libc::PRIO_PROCESS, pid as libc::id_t, nice) };
    if rc != 0 {
        return Err(errno_message());
    }
    if enabled {
        Ok(format!(
            "Efficiency mode enabled for {}",
            describe(pid, name)
        ))
    } else {
        Ok(format!(
            "Efficiency mode disabled for {}",
            describe(pid, name)
        ))
    }
}

/// Read the CPU affinity mask for a process as a list of logical CPU indices.
pub fn get_affinity(pid: u32) -> Result<Vec<usize>, String> {
    let ncpu = unsafe { libc::sysconf(libc::_SC_NPROCESSORS_CONF) }.max(1) as usize;
    let mut set: libc::cpu_set_t = unsafe { std::mem::zeroed() };
    // SAFETY: cpu_set_t is zeroed and large enough for the system CPU count.
    let rc = unsafe {
        libc::sched_getaffinity(
            pid as libc::pid_t,
            std::mem::size_of::<libc::cpu_set_t>(),
            &mut set,
        )
    };
    if rc != 0 {
        return Err(errno_message());
    }
    let mut out = Vec::new();
    for cpu in 0..ncpu {
        // SAFETY: CPU_ISSET on an initialized cpu_set_t.
        if unsafe { libc::CPU_ISSET(cpu, &set) } {
            out.push(cpu);
        }
    }
    Ok(out)
}

pub fn set_affinity(pid: u32, name: &str, cpus: &[usize]) -> Result<String, String> {
    protected(pid, std::process::id())?;
    if cpus.is_empty() {
        return Err("Select at least one processor.".to_string());
    }
    let mut set: libc::cpu_set_t = unsafe { std::mem::zeroed() };
    for &cpu in cpus {
        if cpu < libc::CPU_SETSIZE as usize {
            // SAFETY: cpu index validated against CPU_SETSIZE.
            unsafe { libc::CPU_SET(cpu, &mut set) };
        }
    }
    // SAFETY: valid cpu_set_t for the calling thread.
    let rc = unsafe {
        libc::sched_setaffinity(
            pid as libc::pid_t,
            std::mem::size_of::<libc::cpu_set_t>(),
            &set,
        )
    };
    if rc != 0 {
        return Err(errno_message());
    }
    Ok(format!(
        "Set affinity of {} to {} processor(s)",
        describe(pid, name),
        cpus.len()
    ))
}

/// Launch a new task through the user's shell, detached from Task Manager.
pub fn run_new_task(command: &str, cwd: Option<&str>) -> Result<String, String> {
    let command = command.trim();
    if command.is_empty() {
        return Err("Enter a command to run.".to_string());
    }
    let mut cmd = Command::new("/bin/sh");
    cmd.arg("-c").arg(command);
    if let Some(dir) = cwd {
        if !dir.trim().is_empty() {
            cmd.current_dir(dir.trim());
        }
    }
    cmd.stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    // SAFETY: setsid() is async-signal-safe and detaches the child into a new session.
    unsafe {
        use std::os::unix::process::CommandExt;
        cmd.pre_exec(|| {
            libc::setsid();
            Ok(())
        });
    }
    match cmd.spawn() {
        Ok(child) => Ok(format!("Started new task (PID {})", child.id())),
        Err(e) => Err(format!("Could not start task: {e}")),
    }
}

pub fn open_url(url: &str) -> Result<(), String> {
    Command::new("xdg-open")
        .arg(url)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("Could not open browser: {e}"))
}

/// Control a systemd service. Uses polkit (`pkexec`) when not running as root
/// so the desktop shows a normal authentication dialog.
pub fn service_action(unit: &str, action: &str) -> Result<String, String> {
    let is_root = unsafe { libc::geteuid() } == 0;
    let mut cmd = if is_root {
        let mut c = Command::new("systemctl");
        c.arg(action).arg(unit);
        c
    } else if which("pkexec").is_some() {
        let mut c = Command::new("pkexec");
        c.arg("systemctl").arg(action).arg(unit);
        c
    } else {
        let mut c = Command::new("systemctl");
        c.arg(action).arg(unit);
        c
    };
    let out = cmd
        .stdin(Stdio::null())
        .output()
        .map_err(|e| format!("Failed to run systemctl: {e}"))?;
    if out.status.success() {
        Ok(format!(
            "Service {unit} {}",
            match action {
                "start" => "started",
                "stop" => "stopped",
                "restart" => "restarted",
                other => other,
            }
        ))
    } else {
        let stderr = String::from_utf8_lossy(&out.stderr);
        let line = stderr
            .lines()
            .find(|l| !l.trim().is_empty())
            .map(|l| l.trim().to_string())
            .unwrap_or_else(|| "Access is denied.".to_string());
        let line = line.replace("Error: ", "").replace(
            "Interactive authentication required.",
            "Access is denied (authentication cancelled).",
        );
        Err(line)
    }
}

fn which(program: &str) -> Option<std::path::PathBuf> {
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path)
        .map(|d| d.join(program))
        .find(|p| p.is_file())
}
