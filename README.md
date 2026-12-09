# Aurora Music

Lightweight Tauri 2 + SolidJS desktop music companion. Audio-reactive floating orb, animated lyrics, synced Pair Play rooms.

## Stack

| Layer | Technology |
|-------|-----------|
| Shell | Tauri 2 (Rust) |
| Frontend | SolidJS + Vite |
| Styling | Tailwind CSS v4 |
| Orb rendering | WebGL2 (hand-written GLSL) |
| Audio capture | cpal (WASAPI loopback) |
| DSP | rustfft 2048-point |
| Lyrics | LRCLIB API + LRC parser |
| Pair Play | axum WebSocket + MessagePack |

## Prerequisites

- **Rust** stable (1.80+)
- **Node** 22+ with **pnpm** 10+
- **WebView2** (Windows) — bundled with Edge ≥ 109
- **Tauri CLI** — `cargo install tauri-cli --locked`

## Quick Start

```bash
pnpm install
cargo tauri dev          # hot-reload dev
cargo tauri build        # production bundle
```

## Architecture

```mermaid
graph TB
    subgraph Rust Backend
        CPAL[cpal WASAPI loopback] --> RING[ringbuf SPSC]
        RING --> FFT[rustfft 2048 + Hann]
        FFT --> BANDS[Band extraction]
        FFT --> BEAT[Spectral-flux beat detection]
        BANDS --> ENV[Attack/Release envelopes]
        ENV --> FRAME[AudioFrame 80 bytes]
        BEAT --> FRAME
        FRAME --> CHANNEL[Tauri Channel 60Hz]
        NP[nowplaying crate] --> CHANNEL
        LRC[lyrics-core crate] --> CHANNEL
    end

    subgraph Frontend SolidJS
        CHANNEL --> ORB[WebGL2 Orb Shader]
        CHANNEL --> LYRICS[Lyrics View]
        CHANNEL --> HUD[Latency HUD]
        LYRICS --> WAAPI[Web Animations API]
    end

    subgraph Pair Play M5
        WS[axum WebSocket server] --> PROTO[MessagePack protocol]
        PROTO --> ROOM[DashMap rooms]
        ROOM --> CHANNEL
    end
```

## Directory Layout

```
aurora-music/
├── apps/desktop/
│   ├── src-tauri/          # Tauri 2 Rust app crate
│   │   ├── src/
│   │   │   ├── main.rs
│   │   │   ├── tray.rs
│   │   │   └── windows.rs
│   │   ├── tauri.conf.json
│   │   └── Cargo.toml
│   ├── src/                # SolidJS frontend
│   │   ├── main.tsx        # Window-label router
│   │   ├── App.tsx         # Main window
│   │   ├── orb.tsx         # Orb overlay
│   │   └── styles/
│   │       ├── theme.css   # Tailwind @theme tokens
│   │       └── orb-palettes.glsl.ts
│   ├── package.json
│   ├── vite.config.ts
│   └── tsconfig.json
├── crates/
│   ├── audio-core/         # DSP pipeline
│   ├── lyrics-core/        # LRC parsing (M3)
│   ├── nowplaying/         # SMTC/MPRIS (M3)
│   ├── pairplay-proto/     # Shared protocol (M5)
│   └── pairplay-server/    # WebSocket rooms (M5)
├── design-system/aurora/     # Design tokens + page overrides
├── .github/workflows/      # 3-OS CI matrix
└── Cargo.toml              # Workspace root
```

## Milestones

| # | Name | Scope |
|---|------|-------|
| **M0** | Scaffold | Workspace, Tauri windows, tray, design system, CI |
| **M1** | Audio Pipeline | cpal capture, FFT, bands, beat detect, AudioFrame |
| **M2** | Orb Rendering | WebGL2 shader, audio-reactive uniforms, palette approval gate |
| **M3** | Lyrics + NowPlaying | SMTC/MPRIS, LRCLIB client, animated lyrics |
| **M4** | Cross-OS | macOS CoreAudio, Linux PipeWire capture |
| **M5** | Pair Play | WebSocket rooms, MessagePack sync, latency HUD |

## Design System

- Tokens: `design-system/aurora/MASTER.md`
- Per-page overrides: `design-system/aurora/pages/*.md`
- SolidJS translation notes: `design-system/aurora/SOLIDJS_NOTES.md`
- **Orb palette preview (approval gate):** `design-system/aurora/palette-preview.html`

## License

MIT
