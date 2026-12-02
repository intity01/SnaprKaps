//! Starting and stopping SnaprKaps, and reading its memory use.

use std::os::windows::io::AsRawHandle;
use std::path::{Path, PathBuf};
use std::process::{Child, Command};

use windows::Win32::Foundation::HANDLE;
use windows::Win32::System::ProcessStatus::{K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS};
use windows::Win32::UI::WindowsAndMessaging::{FindWindowW, PostMessageW, WM_CLOSE};
use windows_core::w;

/// SnaprKaps.exe next to this benchmark binary (both live in target/<profile>/).
pub fn default_app() -> Option<PathBuf> {
    let p = std::env::current_exe()
        .ok()?
        .with_file_name("SnaprKaps.exe");
    p.is_file().then_some(p)
}

pub fn already_running() -> bool {
    // SAFETY: read-only lookup.
    unsafe { FindWindowW(w!("SnaprKaps.main"), None) }.is_ok()
}

pub struct Snapr {
    child: Child,
}

impl Snapr {
    /// Starts `app` with its trace file and, if given, its own settings file.
    pub fn launch(app: &Path, trace: &Path, settings: Option<&Path>) -> std::io::Result<Self> {
        let mut cmd = Command::new(app);
        cmd.arg("--trace").arg(trace);
        if let Some(s) = settings {
            cmd.arg("--settings").arg(s);
        }
        let child = cmd.spawn()?;
        Ok(Self { child })
    }

    /// (working set, private commit) in MB. SnaprKaps trims its working set after each capture, so
    /// the private commit is reported too: it is what the process really holds.
    pub fn memory_mb(&self) -> Option<(f64, f64)> {
        let mut pmc = PROCESS_MEMORY_COUNTERS {
            cb: size_of::<PROCESS_MEMORY_COUNTERS>() as u32,
            ..Default::default()
        };
        let h = HANDLE(self.child.as_raw_handle());
        // SAFETY: `h` is the live process handle owned by `self.child`; `pmc` is sized.
        let ok = unsafe { K32GetProcessMemoryInfo(h, &mut pmc, pmc.cb) }.as_bool();
        const MB: f64 = 1024.0 * 1024.0;
        ok.then(|| {
            (
                pmc.WorkingSetSize as f64 / MB,
                pmc.PagefileUsage as f64 / MB,
            )
        })
    }

    pub fn id(&self) -> u32 {
        self.child.id()
    }

    pub fn is_alive(&mut self) -> bool {
        matches!(self.child.try_wait(), Ok(None))
    }
}

impl Drop for Snapr {
    /// Asks SnaprKaps to quit cleanly (removes its tray icon), then makes sure it is gone.
    fn drop(&mut self) {
        // SAFETY: posting WM_CLOSE to SnaprKaps's own main window.
        unsafe {
            if let Ok(h) = FindWindowW(w!("SnaprKaps.main"), None) {
                let _ = PostMessageW(Some(h), WM_CLOSE, Default::default(), Default::default());
            }
        }
        for _ in 0..50 {
            if !self.is_alive() {
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        // Wait until it is gone: the next run's SnaprKaps would find the single-instance mutex
        // and the hotkey still held, and exit at startup.
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
