//! Memory stats, process listing and the RAM boost (working-set trim).
//!
//! Everything in here walks the whole process table, which is far too slow
//! for the UI thread — call it from a worker.

use sysinfo::{ProcessesToUpdate, System};

#[derive(Debug, Clone)]
pub struct ProcInfo {
    pub pid: u32,
    pub name: String,
    pub memory_bytes: u64,
    pub cpu_percent: f32,
}

#[derive(Debug, Clone)]
pub struct MemoryStats {
    pub total_bytes: u64,
    pub used_bytes: u64,
    pub cpu_percent: f32,
    pub uptime_secs: u64,
    pub processes: Vec<ProcInfo>,
}

/// Collect a fresh snapshot of the machine's memory usage.
/// Call this from a worker thread — walking every process is not cheap.
pub fn collect(sys: &mut System) -> MemoryStats {
    sys.refresh_memory();
    sys.refresh_cpu_usage();
    sys.refresh_processes(ProcessesToUpdate::All, true);

    let mut processes: Vec<ProcInfo> = sys
        .processes()
        .iter()
        .map(|(pid, p)| ProcInfo {
            pid: pid.as_u32(),
            name: p.name().to_string_lossy().into_owned(),
            memory_bytes: p.memory(),
            cpu_percent: p.cpu_usage(),
        })
        .collect();
    processes.sort_by(|a, b| b.memory_bytes.cmp(&a.memory_bytes));
    processes.truncate(40);

    MemoryStats {
        total_bytes: sys.total_memory(),
        used_bytes: sys.used_memory(),
        cpu_percent: sys.global_cpu_usage(),
        uptime_secs: System::uptime().unwrap_or(0),
        processes,
    }
}

/// Names Windows either forbids terminating or that would take the desktop with them.
const BLOCKED: &[&str] = &[
    "system", "idle", "registry", "memory compression", "smss.exe", "csrss.exe",
    "wininit.exe", "winlogon.exe", "services.exe", "lsass.exe", "lsaiso.exe",
    "svchost.exe", "dwm.exe", "fontdrvhost.exe", "explorer.exe", "vulture.exe",
    "sihost.exe", "ctfmon.exe",
];

fn is_blocked(name: &str) -> bool {
    let lower = name.to_lowercase();
    BLOCKED.iter().any(|b| lower == *b)
}

/// Trim the working set of every accessible, non-critical process.
/// Pages get released back to the OS and reloaded on demand — classic "RAM boost".
/// Returns how many processes were actually trimmed.
pub fn boost(sys: &System) -> usize {
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::System::ProcessStatus::EmptyWorkingSet;
    use windows::Win32::System::Threading::{OpenProcess, PROCESS_QUERY_INFORMATION, PROCESS_SET_QUOTA};

    let self_pid = std::process::id();
    let mut trimmed = 0usize;

    for (pid, process) in sys.processes() {
        let pid_u32 = pid.as_u32();
        if pid_u32 <= 4 || pid_u32 == self_pid {
            continue;
        }
        if is_blocked(&process.name().to_string_lossy()) {
            continue;
        }
        unsafe {
            if let Ok(handle) = OpenProcess(PROCESS_SET_QUOTA | PROCESS_QUERY_INFORMATION, false, pid_u32) {
                if EmptyWorkingSet(handle).is_ok() {
                    trimmed += 1;
                }
                let _ = CloseHandle(handle);
            }
        }
    }
    trimmed
}

/// Terminate a process by pid. Refuses to touch critical Windows processes.
///
/// This talks to Windows directly rather than going through `sysinfo`, so it
/// works even when the UI thread has no process table of its own.
pub fn kill(target: &ProcInfo) -> Result<(), String> {
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::System::Threading::{OpenProcess, TerminateProcess, PROCESS_TERMINATE};

    if is_blocked(&target.name) {
        return Err(format!(
            "Windows protects '{}' — ending it could crash the machine.",
            target.name
        ));
    }
    if target.pid == std::process::id() {
        return Err("That's Vulture itself — it declines to be killed.".to_string());
    }

    unsafe {
        let handle = OpenProcess(PROCESS_TERMINATE, false, target.pid)
            .map_err(|e| format!("Windows refused to open '{}' ({e}).", target.name))?;
        let result = TerminateProcess(handle, 1);
        let _ = CloseHandle(handle);
        result.map_err(|e| format!("Windows refused to end '{}' ({e}).", target.name))
    }
}
