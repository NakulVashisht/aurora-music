use lyrics_core::{cache::LyricsCache, lrclib::Lrclib, LyricsDoc};
use tauri::{AppHandle, Manager};

/// Look up synced lyrics: disk cache first, then LRCLIB (exact, then search).
#[tauri::command]
pub async fn fetch_lyrics(
    app: AppHandle,
    artist: String,
    title: String,
    // SMTC does not expose track length; LRCLIB falls back to its search endpoint.
    duration: Option<u64>,
) -> Result<Option<LyricsDoc>, String> {
    let dir = app
        .path()
        .app_data_dir()
        .map_err(|e| e.to_string())?
        .join("lyrics-cache");
    let cache = LyricsCache::new(dir);

    if let Some(raw) = cache.get(&artist, &title) {
        return Ok(Some(lyrics_core::parse_lrc(&raw)));
    }

    let raw = Lrclib::new()
        .fetch(&artist, &title, duration.unwrap_or(0))
        .await
        .map_err(|e| e.to_string())?;
    let Some(raw) = raw else {
        return Ok(None);
    };
    cache.put(&artist, &title, &raw);
    Ok(Some(lyrics_core::parse_lrc(&raw)))
}