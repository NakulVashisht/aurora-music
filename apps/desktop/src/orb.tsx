import { createSignal, onCleanup } from "solid-js";
import { getCurrentWindow } from "@tauri-apps/api/window";

export default function OrbOverlay() {
  const win = getCurrentWindow();

  // WebGL2 canvas placeholder — Milestone 2 initializes the shader.
  let canvas: HTMLCanvasElement | undefined;

  onCleanup(() => {
    // Release WebGL context when window is hidden (memory rule).
  });

  return (
    <div class="flex h-screen w-screen items-center justify-center bg-transparent">
      <canvas
        ref={canvas}
        width={200}
        height={200}
        class="rounded-full"
        style={{ background: "transparent" }}
      />
    </div>
  );
}
