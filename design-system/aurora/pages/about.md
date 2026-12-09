# About View

Overrides MASTER.md for the About panel inside the main window.

## Layout
- Single-column centered card, max-width 480px.
- Aurora logo (static orb render — uses the active palette's core + glow gradient).
- Version string: JetBrains Mono `--text-sm`.
- Stack credits: "Built with Tauri 2 · SolidJS · Tailwind CSS v4 · rustfft · cpal".

## Content Sections
- Short description: 2-3 sentences, `--text-base`, `--color-text-muted`.
- License: MIT. Link to LICENSE file.
- Acknowledgements: Lucide icons, Outfit font (OFL), JetBrains Mono (OFL).

## Links
- GitHub repo, Discord, Website — each as a row with Lucide icon + text. Hover: accent color, 150ms transition.

## Motion
- Minimal: fade-in on mount, 300ms. No stagger needed (single card).
