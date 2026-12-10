export type PaletteName =
  | "aurora"
  | "espresso"
  | "dark-blue"
  | "wine-ash"
  | "turquoise"
  | "ember"
  | "ocean"
  | "mono"
  | "neon";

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

/** Metadata for theme display in the UI. */
export const PALETTES: Record<
  PaletteName,
  { name: string; description: string; colors: string[] }
> = {
  aurora: {
    name: "Aurora",
    description: "The signature ethereal midnight glow.",
    colors: ["#070B1A", "#1E88E5", "#00E5FF"],
  },
  espresso: {
    name: "Warm Espresso",
    description: "Cozy, dark amber and toasted wood tones.",
    colors: ["#1A120E", "#6B4A2E", "#D5C4AE"],
  },
  "dark-blue": {
    name: "Dark Mode Blue",
    description: "Sharp, technical system for developers.",
    colors: ["#090D14", "#3B82F6", "#EAF2FF"],
  },
  "wine-ash": {
    name: "Wine Ash",
    description: "Sophisticated, moody, and refined luxury.",
    colors: ["#1A1418", "#32292F", "#D48B9F"],
  },
  turquoise: {
    name: "Turquoise",
    description: "Refreshing energy and calm clarity.",
    colors: ["#0B1917", "#142B28", "#99E1D9"],
  },
  ember: {
    name: "Ember",
    description: "Deep orange glow of dying coals.",
    colors: ["#1A0A02", "#E65100", "#FFD740"],
  },
  ocean: {
    name: "Ocean",
    description: "Deep sea blues and bioluminescence.",
    colors: ["#041420", "#1565C0", "#80D8FF"],
  },
  mono: {
    name: "Mono",
    description: "Pure, distilled grayscale immersion.",
    colors: ["#0A0A0A", "#555555", "#FFFFFF"],
  },
  neon: {
    name: "Neon",
    description: "Vibrant cyber-glitch aesthetics.",
    colors: ["#0D0221", "#D500F9", "#00E676"],
  },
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