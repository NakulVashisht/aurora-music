export type PaletteName = "aurora" | "ember" | "ocean" | "mono" | "neon";

export interface Settings {
  palette: PaletteName;
  /** Pair Play WebSocket endpoint. */
  serverUrl: string;
  /** Band sensitivity trims (0.2 .. 2.0). */
  bassTrim: number;
  midTrim: number;
  highTrim: number;
}

const KEY = "aurora:settings";

export const DEFAULT_SETTINGS: Settings = {
  palette: "aurora",
  serverUrl: "ws://127.0.0.1:8790/ws",
  bassTrim: 1.0,
  midTrim: 1.0,
  highTrim: 1.0,
};

/** shortcut: localStorage persistence (shared by both windows in the same WebView2
 * profile). Upgrade to tauri-plugin-store if settings ever need Rust-side access. */
export function loadSettings(): Settings {
  try {
    const raw = localStorage.getItem(KEY);
    if (!raw) return { ...DEFAULT_SETTINGS };
    return { ...DEFAULT_SETTINGS, ...(JSON.parse(raw) as Partial<Settings>) };
  } catch {
    return { ...DEFAULT_SETTINGS };
  }
}

export function saveSettings(patch: Partial<Settings>): Settings {
  const next = { ...loadSettings(), ...patch };
  localStorage.setItem(KEY, JSON.stringify(next));
  return next;
}