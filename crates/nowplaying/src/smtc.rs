//! Windows System Media Transport Controls (SMTC) — works for Spotify, Chrome/Edge,
//! Music app, foobar2000, etc.

use windows::core::HSTRING;
use windows::Media::Control::{
    GlobalSystemMediaTransportControlsSessionManager as SessionManager,
    GlobalSystemMediaTransportControlsSessionPlaybackStatus as PlaybackStatus,
};
use windows::Win32::System::Com::{CoInitializeEx, COINIT_APARTMENTTHREADED};

use crate::{NowPlayingSource, TrackInfo};

pub struct Smtc {
    com_ready: bool,
}

impl Smtc {
    pub fn new() -> Self {
        Self { com_ready: false }
    }
}

impl Default for Smtc {
    fn default() -> Self {
        Self::new()
    }
}

fn text(h: &HSTRING) -> String {
    h.to_string()
}

impl NowPlayingSource for Smtc {
    fn snapshot(&mut self) -> Option<TrackInfo> {
        if !self.com_ready {
            // S_OK / S_FALSE / RPC_E_CHANGED_MODE are all fine for our purposes.
            unsafe {
                let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
            }
            self.com_ready = true;
        }

        let manager = SessionManager::RequestAsync().ok()?.get().ok()?;
        let session = manager.GetCurrentSession().ok()?;

        let props = session.TryGetMediaPropertiesAsync().ok()?.get().ok()?;
        let title = text(&props.Title().ok()?);
        if title.is_empty() {
            return None;
        }
        let artist = props.Artist().map(|a| text(&a)).unwrap_or_default();
        let album = props.AlbumTitle().map(|a| text(&a)).unwrap_or_default();

        let playing = session
            .GetPlaybackInfo()
            .ok()?
            .PlaybackStatus()
            .ok()?
            == PlaybackStatus::Playing;

        let position_ms = session
            .GetTimelineProperties()
            .ok()?
            .Position()
            .ok()
            // TimeSpan.Duration is 100 ns units.
            .map(|ts| (ts.Duration.max(0) / 10_000) as i64)
            .unwrap_or(0);

        Some(TrackInfo {
            title,
            artist,
            album,
            playing,
            position_ms,
        })
    }
}