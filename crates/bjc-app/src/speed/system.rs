// BoltJointCheck - crates/bjc-app/src/speed/system.rs
// Description of the machine for the report of the speed test.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.5
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! The facts come from the files of the system on Linux and from
//! PowerShell on Windows; `nvidia-smi` adds NVIDIA cards where a driver
//! installed it. Each tool runs with a time limit, and a missing tool
//! leaves its lines out.

use std::io::Read;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// Longest wait for one tool.
const TOOL_SECONDS: u64 = 20;

/// Lines that describe the machine, each `label: value`.
pub fn describe() -> Vec<String> {
    let mut lines = vec![
        format!("os: {} {}", std::env::consts::OS, std::env::consts::ARCH),
        format!(
            "cores: {} physical, {} logical",
            num_cpus::get_physical(),
            num_cpus::get()
        ),
    ];
    lines.extend(platform());
    let nvidia = tool(
        "nvidia-smi",
        &[
            "--query-gpu=name,driver_version,memory.total",
            "--format=csv,noheader",
        ],
    );
    lines.extend(
        nvidia
            .lines()
            .map(|line| format!("nvidia-smi: {}", line.trim())),
    );
    for name in ["CUDA_PATH", "CUDA_HOME", "HIP_PATH", "ROCM_PATH"] {
        if let Some(value) = std::env::var_os(name) {
            lines.push(format!("{name}: {}", value.to_string_lossy()));
        }
    }
    lines
}

#[cfg(target_os = "linux")]
fn platform() -> Vec<String> {
    let read = |path: &str| std::fs::read_to_string(path).unwrap_or_default();
    let field = |text: &str, key: &str| {
        text.lines()
            .find(|line| line.starts_with(key))
            .and_then(|line| line.split_once([':', '=']))
            .map(|(_, value)| value.trim().trim_matches('"').to_string())
            .unwrap_or_default()
    };
    let mut lines = vec![
        format!("system: {}", field(&read("/etc/os-release"), "PRETTY_NAME")),
        format!("processor: {}", field(&read("/proc/cpuinfo"), "model name")),
        format!("memory: {}", field(&read("/proc/meminfo"), "MemTotal")),
    ];
    let cards = tool("lspci", &[]);
    let shown = cards
        .lines()
        .filter(|line| line.contains("VGA") || line.contains("3D") || line.contains("Display"));
    lines.extend(shown.map(|line| format!("graphics: {line}")));
    lines
}

#[cfg(windows)]
fn platform() -> Vec<String> {
    let script = "$o = Get-CimInstance Win32_OperatingSystem; \
        'system: ' + $o.Caption + ' ' + $o.Version; \
        Get-CimInstance Win32_Processor | ForEach-Object { 'processor: ' + $_.Name }; \
        $c = Get-CimInstance Win32_ComputerSystem; \
        'memory: ' + [math]::Round($c.TotalPhysicalMemory / 1GB, 1) + ' GB'; \
        Get-CimInstance Win32_VideoController | ForEach-Object { \
        'graphics: ' + $_.Name + ', driver ' + $_.DriverVersion + ', ' + \
        [math]::Round($_.AdapterRAM / 1MB) + ' MB (reported)' }";
    let text = tool(
        "powershell",
        &["-NoProfile", "-NonInteractive", "-Command", script],
    );
    text.lines().map(|line| line.trim().to_string()).collect()
}

#[cfg(not(any(target_os = "linux", windows)))]
fn platform() -> Vec<String> {
    Vec::new()
}

/// The main memory in GiB from the line `memory: ...` of [`describe`],
/// given in kB on Linux and in GB on Windows; none when unknown.
pub fn memory_gib(lines: &[String]) -> Option<f64> {
    let value = lines
        .iter()
        .find_map(|line| line.strip_prefix("memory: "))?;
    let mut words = value.split_whitespace();
    let number: f64 = words.next()?.replace(',', ".").parse().ok()?;
    match words.next()? {
        "kB" => Some(number / (1024.0 * 1024.0)),
        "GB" => Some(number),
        _ => None,
    }
}

/// Standard output of `program` with `arguments`; empty when the program
/// is missing, fails or outlasts the time limit.
pub fn tool(program: &str, arguments: &[&str]) -> String {
    let mut command = Command::new(program);
    command
        .args(arguments)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    quiet(&mut command);
    let Ok(mut child) = command.spawn() else {
        return String::new();
    };
    let mut output = child.stdout.take();
    let reader = std::thread::spawn(move || {
        let mut text = String::new();
        if let Some(output) = output.as_mut() {
            let _ = output.take(1 << 20).read_to_string(&mut text);
        }
        text
    });
    let deadline = Instant::now() + Duration::from_secs(TOOL_SECONDS);
    loop {
        match child.try_wait() {
            Ok(Some(status)) if status.success() => return reader.join().unwrap_or_default(),
            Ok(Some(_)) | Err(_) => return String::new(),
            Ok(None) if Instant::now() > deadline => {
                let _ = child.kill();
                let _ = child.wait();
                return String::new();
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(50)),
        }
    }
}

/// Keeps a console program from opening a window on Windows.
pub fn quiet(command: &mut Command) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    #[cfg(not(windows))]
    let _ = command;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn description_names_the_cores() {
        assert!(describe().iter().any(|line| line.starts_with("cores: ")));
    }

    #[test]
    fn memory_reads_both_systems() {
        let linux = memory_gib(&["memory: 33554432 kB".into()]).unwrap();
        assert!((linux - 32.0).abs() < 1e-9);
        assert_eq!(memory_gib(&["memory: 15,9 GB".into()]), Some(15.9));
        assert_eq!(memory_gib(&[]), None);
    }

    #[test]
    fn missing_tool_gives_nothing() {
        assert!(tool("boltjointcheck-no-such-tool", &[]).is_empty());
    }
}
