//! macOS now-playing via AppleScript (no new dependencies). Requires Automation
//! permission for the controlling app. Not verifiable from this Windows machine.

use std::process::Command;

use crate::{NowPlayingSource, TrackInfo};

pub struct AppleScript;

impl AppleScript {
    pub fn new() -> Self {
        Self
    }
}

impl NowPlayingSource for AppleScript {
    fn snapshot(&mut self) -> Option<TrackInfo> {
        let script = r#'
            tell application "System Events"
                set p to first application process whose background only is false
                if p is not available then return ""
                set n to name of p
                if n is not "Music" and n is not "Spotify" then return ""
                tell application n
                    if player state is playing then
                        return n & "|" & (name of current track) & "|" & (artist of current track) & "|1|" & (player position as integer)
                    else
                        return n & "|" & (name of current track) & "|" & (artist of current track) & "|0|" & (player position as integer)
                    end if
                end tell
            end tell
        '#;
        let out = Command::new("osascript").arg("-e").arg(script).output().ok()?;
        if !out.status.success() {
            return None;
        }
        let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
        let mut parts = s.split('|');
        let (app, title, artist, playing, pos) = (
            parts.next()?,
            parts.next()?,
            parts.next()?,
            parts.next()?,
            parts.next()?,
        );
        if app.is_empty() || title.is_empty() {
            return None;
        }
        Some(TrackInfo {
            title: title.to_string(),
            artist: artist.to_string(),
            album: String::new(),
            playing: playing == "1",
            position_ms: pos.parse::<i64>().unwrap_or(0) * 1000,
        })
    }
}