use serde::Serialize;

/// Current track as reported by the OS media session.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct TrackInfo {
    pub title: String,
    pub artist: String,
    pub album: String,
    pub playing: bool,
    pub position_ms: i64,
}

pub trait NowPlayingSource: Send {
    /// Latest snapshot, or None when nothing is playing/known.
    fn snapshot(&mut self) -> Option<TrackInfo>;
}

#[cfg(target_os = "macos")]
pub mod applescript;
#[cfg(target_os = "linux")]
pub mod playerctl;
#[cfg(target_os = "windows")]
pub mod smtc;

/// Platform default source.
pub fn default_source() -> Box<dyn NowPlayingSource> {
    #[cfg(target_os = "windows")]
    return Box::new(smtc::Smtc::new());
    #[cfg(target_os = "macos")]
    return Box::new(applescript::AppleScript::new());
    #[cfg(target_os = "linux")]
    return Box::new(playerctl::Playerctl::new());
    #[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
    return Box::new(NullSource);
}

#[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
struct NullSource;

#[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
impl NowPlayingSource for NullSource {
    fn snapshot(&mut self) -> Option<TrackInfo> {
        None
    }
}
