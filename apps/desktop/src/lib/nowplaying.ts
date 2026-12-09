import { listen } from "@tauri-apps/api/event";

/** Mirrors TrackInfo in crates/nowplaying/src/lib.rs (serde field names). */
export interface TrackInfo {
  title: string;
  artist: string;
  album: string;
  playing: boolean;
  position_ms: number;
}

/** Subscribe to the 600 ms OS media-session snapshots pushed by `nowplaying::spawn`. */
export function onNowPlaying(cb: (t: TrackInfo | null) => void) {
  return listen<TrackInfo | null>("aurora://nowplaying", (e) => cb(e.payload));
}