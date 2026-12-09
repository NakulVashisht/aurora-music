# Orb Window

Overrides MASTER.md for the orb overlay window (`label: "orb"`).

## Layout
- 340x340 transparent frameless always-on-top window.
- Full-viewport canvas fills the window; no chrome, no border, no title bar.
- Drag region: a 48px invisible strip at the top enables window dragging via `-webkit-app-region: drag`.
- Click-through enabled when window is not being dragged (`--decorations: false`).

## Background
- The HTML background is fully transparent (`rgba(0,0,0,0)`).
- Only the WebGL2 canvas draws content; all other DOM is invisible.

## Motion
- Idle: orb breathes at `--duration-orb-idle` (6s, sine curve, scale 1.0→1.06).
- Audio-reactive: driven by AudioFrame uniforms at 60Hz. Beat detection triggers a glow-peak (`--glow-strong`) over 120ms decay.
- Window show/hide: 250ms CSS opacity transition on `body`.

## Accessibility
- Orb window has no focusable elements (canvas is decorative).
- `prefers-reduced-motion`: orb renders at static mid-state, no breathing, no pulse.
- Aria: `aria-hidden="true"` on the canvas element (information is redundant — user perceives it visually).

## Performance
- Canvas is 200x200 CSS px at devicePixelRatio (up to 400x400 physical px on HiDPI).
- No DOM reflows — only GLSL uniform updates per frame.
- Window hidden → GL context released (`onCleanup`).
