//! Linux now-playing via the `playerctl` CLI (MPRIS) — no new Rust dependencies.
//! Not verifiable from this Windows machine; requires `playerctl` on PATH.

use std::process::Command;

use crate::{NowPlayingSource, TrackInfo};

pub struct Playerctl;

impl Playerctl {
    pub fn new() -> Self {
        Self
    }
}

impl NowPlayingSource for Playerctl {
    fn snapshot(&mut self) -> Option<TrackInfo> {
        let metadata = Command::new("playerctl")
            .args(["metadata", "-f", "{{artist}}\t{{title}}\t{{album}}"])
            .output()
            .ok()?;
        if !metadata.status.success() {
            return None;
        }
        let meta = String::from_utf8_lossy(&metadata.stdout).trim().to_string();
        let mut cols = meta.split('\t');
        let artist = cols.next()?.to_string();
        let title = cols.next()?.to_string();
        let album = cols.next().unwrap_or("").to_string();
        if title.is_empty() {
            return None;
        }

        let status = Command::new("playerctl")
            .arg("status")
            .output()
            .ok()?
            .stdout;
        let playing = String::from_utf8_lossy(&status).trim() == "Playing";

        // Position as HH:MM:SS or H:MM:SS.
        let pos = Command::new("playerctl")
            .args(["position", "-f", "{{position}}"])
            .output()
            .ok()
            .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
            .unwrap_or_default();
        let position_ms = pos
            .split(':')
            .map(|p| p.parse::<i64>().unwrap_or(0))
            .fold(0i64, |acc, part| acc * 60 + part)
            * 1000;

        Some(TrackInfo {
            title,
            artist,
            album,
            playing,
            position_ms,
        })
    }
}