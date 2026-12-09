# Main Window

Overrides MASTER.md for the main application window (`label: "main"`).

## Layout
- 960x640 default, min 720x480.
- Left icon rail (64px) with 5 Lucide icons: Home, Lyrics, Pair Play, Settings, About.
- Content area fills the rest. Rail collapses on narrow windows.
- No horizontal scrollbar.

## Background
- `--color-bg-deep` (#070714).
- Subtle animated gradient overlay (10s loop, 3-color from primary → secondary → bg) at 4% opacity.

## Navigation
- Icon rail: 64px width, surface bg, active icon has primary-contrast color + subtle glow.
- Active state persisted across sessions via window-state plugin.

## Empty State
- Centered card with animated gradient hero text.
- Copy: "Open the system tray to show the orb or start listening."
- Uses `--text-3xl` heading + `--text-base` body, JetBrains Mono for any hints.

## Component Overrides
- Cards use `--color-surface` bg, `--radius-lg` (20px), no border.
- Inputs: `--color-bg` bg, `--color-border` border, 12px radius, focus ring 2px primary.
- Modals: glass overlay `rgba(0,0,0,.6)` + `backdrop-filter: blur(24px)`, card `#1B1B30`.
