# SolidJS Notes (Section 8.4 — Svelte→SolidJS Translation)

The ui-ux-pro-max catalog has no native SolidJS entry. All "Svelte" guidance was
translated to SolidJS idioms during plan creation. This file documents those
translations so future contributors understand the choices.

## Reactivity

| Svelte | SolidJS | Notes |
|--------|---------|-------|
| `$: derived = a * 2` | `const derived = () => a() * 2` | Derivation is a function; read it everywhere via `derived()` |
| `let count = 0` + `count++` | `const [count, setCount] = createSignal(0)` + `setCount(c => c+1)` | Signals are getters + setters |
| `onMount(() => ...)` | `onMount(() => ...)` | Identical API |
| `beforeUpdate` | `createEffect(() => { ... })` | Effects run after DOM commit |
| Store context (`setContext`/`getContext`) | `createContext`/`useContext` | `createContext<Store>()` returns accessor |

## Control Flow

| Svelte | SolidJS |
|--------|---------|
| `{#if active}` | `<Show when={active()}>` |
| `{#each items as item}` | `<For each={items()}>{(item) => ...}</For>` |
| `{#await promise}` | `<Suspense>` + resource signals |
| `svelte:component this={Comp}` | `<Dynamic component={Comp()} />` |

## Lifecycle / Effects

- Svelte's `$:` reactive statements → SolidJS `createEffect()` or `createMemo()`.
- Svelte's `onMount` + `onDestroy` → `onMount` + `onCleanup` (call `onCleanup` inside `createEffect` or component body).
- No Svelte-like `$store` auto-subscribe; SolidJS stores are plain signals or `createStore` for nested state.

## DOM Refs

| Svelte | SolidJS |
|--------|---------|
| `<div bind:this={el}>` | `<div ref={el}>` (binds the DOM node) |

## Component Props

| Svelte | SolidJS |
|--------|---------|
| `export let foo` (destructured) | `props.foo` (read via `mergeProps` for defaults) |
| Snippets/children | `<props.children />` or `<Slot />` |
| `{#render snippet}` | `<Dynamic component={snippet()} />` |

## Animations

| Svelte | SolidJS |
|--------|---------|
| `svelte/transition` (`:transition:fade`) | Web Animations API: `el.animate(keyframes, options)` or CSS `@keyframes` |
| `svelte/animate` (`animate:flip`) | Manual FLIP via WAAPI or CSS view-transition |
| GSAP | Banned — WAAPI only |

## Why No Heavy Libraries

Aurora bans GSAP, Framer Motion, Lottie, Pixi, three.js. Rationale:
- WebGL2 shader handles all orb animation natively.
- CSS + WAAPI covers every UI motion pattern needed.
- Tauri's WebView2 already runs at 60Hz compositor — no render-loop library required.
- Keeping the bundle small aligns with Aurora's <50MB memory budget.

## SolidJS Gotchas for This Team

1. JSX must use `class` (not `className`), matching SolidJS conventions.
2. Props are accessed via `props.x` — NOT destructured at top level (breaks reactivity).
3. `<For each={arr()}>` must use a function accessor, not a static array, for reactivity.
4. `createMemo()` caches computations; use it in place of Svelte's derived `$:` to avoid redundant recomputes.
