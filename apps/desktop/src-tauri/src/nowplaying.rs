use std::time::Duration;

use tauri::{AppHandle, Emitter};

/// Poll the OS media session and push snapshots to the frontend.
/// 600 ms cadence: cheap, and it doubles as the lyric timeline clock.
pub fn spawn(app: AppHandle) {
    std::thread::spawn(move || {
        let mut source = nowplaying::default_source();
        loop {
            let snap = source.snapshot();
            let _ = app.emit("aurora://nowplaying", &snap);
            std::thread::sleep(Duration::from_millis(600));
        }
    });
}
