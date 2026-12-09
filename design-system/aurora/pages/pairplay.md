# Pair Play View

Overrides MASTER.md for the Pair Play panel inside the main window.

## Layout
- Room panel: create/join code input + member list.
- Create mode: prominent 6-digit code (JetBrains Mono `--text-2xl`, tracking 0.1em).
- Join mode: single input field (JetBrains Mono), accent-colored submit button.
- Member list: vertical stack, each row = avatar (Lucide user icon) + display name + status dot.

## Connection Status
- Connected: green dot (#22C55E) + `--text-xs` "Live".
- Connecting: amber dot (#FFA500) + pulsing 1s loop.
- Disconnected: red dot (#EF4444) + `--text-xs` "Offline".

## Room Code
- Code displayed in a card with surface bg, 28px radius, glow-soft.
- Copy button: Lucide `copy` icon, 18px, hover glow.
- Code is 6 uppercase alphanumeric characters — no ambiguity chars (O→0, I→1 removed).

## Sync Indicators
- Latency badge: JetBrains Mono `--text-2xs`, muted, shows ms from AudioFrame.
- BPM sync: shows both user's BPM estimates side-by-side; diverge >5 BPM = amber warning.

## Motion
- Member join/leave: stagger 0.06s/item entrance via WAAPI.
- Code reveal: 250ms scale-up + fade.
