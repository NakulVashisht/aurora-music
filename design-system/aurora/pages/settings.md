# Settings View

Overrides MASTER.md for the Settings panel inside the main window.

## Layout
- Two-column grid: left = section labels, right = controls. Max width 640px, centered.
- Sections: Audio, Orb, Lyrics, Pair Play, System.
- Each section separated by `--spacing-6` (48px) with a `--text-xl` heading.

## Controls
- Toggle switches: 40x22px pill, bg `#27273B` when off, `--color-accent` when on. Thumb = white circle. Transition 150ms.
- Sliders: track 4px `#27273B`, fill `--color-accent`, thumb 16px circle. JetBrains Mono value label below.
- Dropdowns: surface bg, 12px radius, Lucide `chevron-down` 16px.
- Select (palette picker): 5 color-preview swatch buttons (32x32px circles). Active = 2px ring + glow-soft.

## Audio Settings
- Sample rate display: JetBrains Mono `--text-sm` (read-only).
- FFT size selector: 1024 / 2048 / 4096.
- Band sensitivity: 3 sliders (Bass, Mid, High) with percentage labels.

## System Settings
- Autostart toggle.
- Global shortcut display: JetBrains Mono, showing current binding (e.g., `Ctrl+Shift+A`).
- Theme mode: "Dark" only (no light mode). Show as disabled option with note "Aurora is dark-only".

## Save Behavior
- Settings persist via Tauri store plugin on change (no "Save" button).
- Visual feedback: 200ms subtle accent-color border pulse on the changed control.
