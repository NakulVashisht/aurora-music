# Aurora Design System

> **Override logic:** Check `design-system/aurora/pages/[page-name].md` first.
> If it exists, its rules **override** this file. Otherwise, follow rules below.

**Project:** Aurora — Desktop Music Companion
**Stack:** Tauri 2 · SolidJS · Tailwind v4 · WebGL2
**Style:** Liquid Glass / Dark Immersive (catalog Dark-OLED base, upgraded)
**Mood:** calm, ethereal, nocturnal, premium, tactile
**Dials:** Variance 5/10 · Motion 7/10 · Density 3/10

> **Catalog override:** ui-ux-pro-max returned Inter. We override to **Outfit** (variable 100-900) + **JetBrains Mono**. Outfit is more geometric/ethereal, matches the orb. JetBrains Mono for all numerics. Self-hosted woff2, no Google CDN.

---

## 1 · Tokens

Source of truth. Imported into Tailwind v4 `@theme` in `apps/desktop/src/styles/theme.css` and consumed by Rust palette struct and `orb-palettes.glsl.ts`.

### Color (base UI)

| Role | Hex | CSS Variable |
|------|-----|--------------|
| Background (deep) | `#070714` | `--color-bg-deep` |
| Background | `#0F0F23` | `--color-bg` |
| Surface | `#1B1B30` | `--color-surface` |
| Surface Raised | `#27273B` | `--color-surface-raised` |
| Border | `#312E81` | `--color-border` |
| Text | `#F8FAFC` | `--color-text` |
| Text Muted | `#94A3B8` | `--color-text-muted` |
| Primary | `#1E1B4B` | `--color-primary` |
| Primary Contrast | `#FFFFFF` | `--color-primary-contrast` |
| Secondary | `#4338CA` | `--color-secondary` |
| Accent / CTA | `#22C55E` | `--color-accent` |
| Accent Contrast | `#0F172A` | `--color-accent-contrast` |
| Destructive | `#EF4444` | `--color-destructive` |

### Typography

| Token | Font | Usage |
|-------|------|-------|
| `--font-display` | Outfit (variable 100-900) | Headings, lyric lines |
| `--font-body` | Outfit (400/500) | Body copy, labels |
| `--font-mono` | JetBrains Mono | Timestamps, BPM, latency, code |

Scale: 2XS 0.625rem · XS 0.75 · SM 0.875 · BASE 1 · LG 1.125 · XL 1.25 · 2XL 1.5 · 3XL 1.875 · 4XL 2.25 · 5XL 3 · HERO 4.5rem
Line-height: 1.2 (2XS-SM) · 1.4 (BASE-2XL) · 1.15 (3XL-HERO). Tracking: -0.025em (3XL+).

### Spacing / Radius / Glass / Motion

See `apps/desktop/src/styles/theme.css` for all token values. Spacing 4/8/16/24/32/48/64px. Radius 6/12/20/28/full. Glow 20/32/48px. Blur 16/24px. Easings out-smooth `cubic-bezier(0.16,1,0.3,1)` + in-out-smooth `cubic-bezier(0.65,0,0.35,1)`. Durations 150/250/400/6000/10000ms. All motion respects `prefers-reduced-motion`.

---

## 2 · Orb Theme Palettes (5 proposals — Awaiting approval)

No GLSL until user approves via `design-system/palette-preview.html`.

| Palette | Deep BG | Mid Shadow | Core | Glow | Sparkle |
|---------|---------|------------|------|------|---------|
| **Aurora** | `#070B1A` | `#0F1B3D` | `#1E88E5` | `#00E5FF` | `#B388FF` |
| **Ember** | `#1A0A02` | `#3D1B0F` | `#E65100` | `#FF6D00` | `#FFD740` |
| **Ocean** | `#041420` | `#0C2D48` | `#1565C0` | `#2979FF` | `#80D8FF` |
| **Mono** | `#0A0A0A` | `#1F1F1F` | `#555555` | `#AAAAAA` | `#FFFFFF` |
| **Neon** | `#0D0221` | `#2A0A3D` | `#D500F9` | `#FF1493` | `#00E676` |

## 3 · Layout & Component Rules

- **Shell:** 960x640 main (min 720x480), dark. Left 64px icon rail.
- **Orb:** Separate transparent frameless always-on-top window, 340x340.
- **Cards:** bg surface, radius lg, glow-soft on hover.
- **Buttons:** Primary=accent+dark text. Secondary=transparent+border. Destructive=red. 12px radius.
- **Modals:** glass overlay rgba(0,0,0,.6) + blur(24px), card surface.

## 4 · Style & Effects

Keywords: dark, midnight blue, glass morphism, glow, aurora, OLED, premium, nocturnal, ethereal.
Effects: subtle glow, glass blur, animated gradients (10s loop), beat-synced orb pulse, staggered WAAPI entrance.

## 5 · Motion

| Animation | Duration | Easing | API |
|-----------|----------|--------|-----|
| Orb idle breathing | 6s | sine | GLSL |
| Orb audio-reactive | per-frame | linear | GLSL uniforms |
| Stagger entrance | 300-450ms | out-smooth | WAAPI |
| Window open/close | 250ms | ease-out | CSS |
| Hover | 150ms | ease | CSS |
| Modal open | 250ms | ease-out | WAAPI |
| Gradient sweep | 10s loop | linear | CSS @keyframes |

Forbidden: bouncing, 3D tilt, parallax scroll, GSAP/Framer Motion.

## 6 · Iconography — Lucide (24x24, 1.5px, MIT). Inlined SVG. No icon fonts/emojis.

## 7 · Accessibility

- Body `#F8FAFC` on `#070714` = 17.4:1. Muted = 5.3:1.
- Focus-visible: 2px primary ring. `prefers-reduced-motion`: 0.01ms override.
- Aria labels on icon-only buttons.

## 8 · Anti-Patterns

No light mode · No emojis as icons · No layout-shifting hover · No contrast < 4.5:1 · No 0ms transitions · No heavy blur behind text · No decorative anim unrelated to audio · No GSAP/Framer Motion.

## 9 · Pre-Delivery Checklist

Lucide SVG only · cursor-pointer everywhere · 150-300ms hover · contrast >= 4.5:1 · focus rings · prefers-reduced-motion · self-hosted woff2 · all colors from @theme tokens · min window 720x480

## 10 · Catalog Search Log (12 queries)

1. Style "premium dark immersive music audio reactive" → Dark OLED + Liquid Glass
2. Color "dark immersive audio neon glow" → Primary #1E1B4B, Accent #22C55E
3. Typography "dark premium tech music" → Inter → **overridden to Outfit + JetBrains Mono**
4. UX "immersive music companion" → Feature-Rich Showcase
5. Stack "Svelte desktop animation" → No SolidJS entry; see SOLIDJS_NOTES.md
6. Landing "SaaS hero animation" → Animated gradient hero (borrowed for empty state)
7. Modal "glass modal dark" → Glass overlay + blur(24px) WAAPI 250ms
8. Motion "stagger list entrance" → 0.06s/item WAAPI out-smooth
9. Nav "icon rail sidebar" → 64px icon rail + collapsible panel
10. Orb Color "neon gradient visualization" → 5-palette proposal (pending approval)
11. Iconography "lucide outline audio" → Lucide SVG
12. A11y "dark contrast WCAG" → 17.4:1 body, 5.3:1 muted, focus rings
