# Lyrics View

Overrides MASTER.md for the lyrics panel inside the main window.

## Layout
- Full-width panel below the now-playing bar.
- Scrollable line container, max 6 lines visible at a time, centered.
- Timestamp column (left, JetBrains Mono, `--text-2xs`, muted).
- Lyric line (center, Outfit, `--text-xl` for active line, `--text-base` for context lines).

## Active Line Highlighting
- Current line: `--color-text` full opacity, `--text-xl`, weight 600.
- Adjacent lines: `--color-text-muted` at 40% opacity, `--text-base`, weight 400.
- Transition between lines: 200ms ease-out-smooth scale(1.0→1.02) + opacity.

## Word-Level Karaoke (Enhanced LRC)
- When word-level timing is available: individual words highlight sequentially.
- Highlight color: `--orb-glow` (from the active orb palette).
- Un-highlighted words: `--color-text-muted`.

## Empty / Loading States
- No lyrics found: centered message `--text-sm` muted, Lucide `music-2` icon 24px.
- Fetching: subtle shimmer skeleton (3 bars, 200ms stagger).

## Motion
- Line scroll: smooth scroll with 150ms debounce.
- `prefers-reduced-motion`: no scale animation on line change; instant swap only.
