import { createSignal } from "solid-js";

export default function App() {
  return (
    <main class="flex min-h-screen items-center justify-center bg-bg-deep p-6">
      <div class="max-w-md text-center">
        <h1 class="font-display text-4xl font-semibold tracking-tight text-text">
          Aura
        </h1>
        <p class="mt-3 text-text-muted">
          Your desktop music companion. Open the system tray to show the orb
          or start listening.
        </p>
      </div>
    </main>
  );
}
