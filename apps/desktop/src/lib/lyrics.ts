import { invoke } from "@tauri-apps/api/core";

/** Mirrors LyricsDoc / LyricLine / LyricWord in crates/lyrics-core. */
export interface LyricWord {
  start_ms: number;
  end_ms: number;
  text: string;
}

export interface LyricLine {
  start_ms: number;
  text: string;
  words: LyricWord[];
}

export interface LyricsDoc {
  lines: LyricLine[];
}

export function fetchLyrics(
  artist: string,
  title: string,
  durationSecs?: number,
): Promise<LyricsDoc | null> {
  return invoke<LyricsDoc | null>("fetch_lyrics", {
    artist,
    title,
    duration: durationSecs ?? null,
  });
}

/** Same cursor as `LyricsDoc::active_index`: last line that started at or before pos. */
export function activeIndex(doc: LyricsDoc, posMs: number): number | null {
  const lines = doc.lines;
  if (lines.length === 0 || posMs < lines[0].start_ms) return null;
  let lo = 0;
  let hi = lines.length;
  while (lo < hi) {
    const mid = (lo + hi) >> 1;
    if (lines[mid].start_ms <= posMs) lo = mid + 1;
    else hi = mid;
  }
  return lo - 1;
}