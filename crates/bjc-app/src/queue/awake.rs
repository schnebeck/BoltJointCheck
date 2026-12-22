// BoltJointCheck - crates/bjc-app/src/queue/awake.rs
// Keeps the computer from falling asleep while the queue calculates.
//
// Producer: Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// Generator: Claude Opus 5.6
//
// SPDX-FileCopyrightText: (C) 2026 Thorsten Schnebeck <thorsten.schnebeck@gmx.net>
// SPDX-License-Identifier: GPL-3.0-or-later

//! On Linux the program `systemd-inhibit` holds the lock as long as its
//! command runs. The command waits for the end of its input, so the lock
//! ends with this program too, whatever ends it. On Windows the request
//! belongs to the thread that makes it.

#[cfg(target_os = "linux")]
mod system {
    use std::process::{Child, Command, Stdio};
    use std::time::Duration;

    /// Time after which a refused lock has ended.
    const ANSWER: Duration = Duration::from_millis(500);

    pub struct Awake(Child);

    impl Awake {
        pub fn hold() -> Option<Awake> {
            let mut child = Command::new("systemd-inhibit")
                .args(["--what=sleep:idle", "--who=BoltJointCheck"])
                .args(["--why=Calculation in progress", "cat"])
                .stdin(Stdio::piped())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .ok()?;
            std::thread::sleep(ANSWER);
            match child.try_wait() {
                Ok(None) => Some(Awake(child)),
                _ => None,
            }
        }
    }

    impl Drop for Awake {
        fn drop(&mut self) {
            drop(self.0.stdin.take());
            let _ = self.0.wait();
        }
    }
}

#[cfg(windows)]
mod system {
    const CONTINUOUS: u32 = 0x8000_0000;
    const SYSTEM_REQUIRED: u32 = 0x0000_0001;

    #[link(name = "kernel32")]
    extern "system" {
        fn SetThreadExecutionState(flags: u32) -> u32;
    }

    fn request(flags: u32) -> bool {
        // SAFETY: the function takes a number and touches no memory of ours.
        unsafe { SetThreadExecutionState(flags) != 0 }
    }

    pub struct Awake;

    impl Awake {
        pub fn hold() -> Option<Awake> {
            request(CONTINUOUS | SYSTEM_REQUIRED).then_some(Awake)
        }
    }

    impl Drop for Awake {
        fn drop(&mut self) {
            request(CONTINUOUS);
        }
    }
}

#[cfg(not(any(target_os = "linux", windows)))]
mod system {
    pub struct Awake;

    impl Awake {
        pub fn hold() -> Option<Awake> {
            None
        }
    }
}

pub use system::Awake;
