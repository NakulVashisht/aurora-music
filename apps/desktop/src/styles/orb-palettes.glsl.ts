// Auto-generated orb palette values — shared between CSS tokens and GLSL uniforms.
// Source of truth: design-system/aurora/MASTER.md § Orb Theme Palettes
// Regenerate this file whenever palette hex values change.

export interface OrbPalette {
  deepBg: [number, number, number];
  midShadow: [number, number, number];
  core: [number, number, number];
  glow: [number, number, number];
  sparkle: [number, number, number];
}

function hex(h: string): [number, number, number] {
  const r = parseInt(h.slice(1, 3), 16) / 255;
  const g = parseInt(h.slice(3, 5), 16) / 255;
  const b = parseInt(h.slice(5, 7), 16) / 255;
  return [r, g, b];
}

export const ORB_PALETTES: Record<string, OrbPalette> = {
  aurora: {
    deepBg: hex("#070B1A"),
    midShadow: hex("#0F1B3D"),
    core: hex("#1E88E5"),
    glow: hex("#00E5FF"),
    sparkle: hex("#B388FF"),
  },
  ember: {
    deepBg: hex("#1A0A02"),
    midShadow: hex("#3D1B0F"),
    core: hex("#E65100"),
    glow: hex("#FF6D00"),
    sparkle: hex("#FFD740"),
  },
  ocean: {
    deepBg: hex("#041420"),
    midShadow: hex("#0C2D48"),
    core: hex("#1565C0"),
    glow: hex("#2979FF"),
    sparkle: hex("#80D8FF"),
  },
  mono: {
    deepBg: hex("#0A0A0A"),
    midShadow: hex("#1F1F1F"),
    core: hex("#555555"),
    glow: hex("#AAAAAA"),
    sparkle: hex("#FFFFFF"),
  },
  neon: {
    deepBg: hex("#0D0221"),
    midShadow: hex("#2A0A3D"),
    core: hex("#D500F9"),
    glow: hex("#FF1493"),
    sparkle: hex("#00E676"),
  },
};
