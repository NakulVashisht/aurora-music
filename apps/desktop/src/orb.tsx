import { onCleanup } from "solid-js";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { subscribeAudio } from "./lib/frame";
import { loadSettings } from "./lib/settings";
import { ORB_PALETTES } from "./styles/orb-palettes.glsl";
import { ORB_FRAG, ORB_VERT } from "./styles/orb-shaders";
import NowPlayingCaption from "./lyrics-caption";

export default function OrbOverlay() {
  const win = getCurrentWindow();
  const reduced = window.matchMedia("(prefers-reduced-motion: reduce)").matches;
  const palette = ORB_PALETTES[loadSettings().palette] ?? ORB_PALETTES.aurora;
  const size = Math.round(200 * Math.min(window.devicePixelRatio || 1, 2));

  let canvas: HTMLCanvasElement | undefined;
  let gl: WebGL2RenderingContext | undefined;
  let raf = 0;

  // Mutated by the IPC channel, read by the render loop: keeping 60 Hz updates
  // out of the reactive graph entirely is the point of this component design.
  const live = {
    rms: 0,
    peak: 0,
    bass: 0,
    mid: 0,
    high: 0,
    bands: new Float32Array(32),
    beatGlow: 0,
  };

  function shader(type: number, src: string): WebGLShader | null {
    const c = gl!;
    const sh = c.createShader(type);
    if (!sh) return null;
    c.shaderSource(sh, src);
    c.compileShader(sh);
    if (!c.getShaderParameter(sh, c.COMPILE_STATUS)) {
      console.error("orb shader:", c.getShaderInfoLog(sh));
      return null;
    }
    return sh;
  }

  function start() {
    if (raf || !canvas) return;
    const c = canvas.getContext("webgl2", {
      alpha: true,
      premultipliedAlpha: true,
      antialias: false,
      depth: false,
      stencil: false,
    });
    if (!c) return;
    gl = c;

    const vs = shader(c.VERTEX_SHADER, ORB_VERT);
    const fs = shader(c.FRAGMENT_SHADER, ORB_FRAG);
    if (!vs || !fs) return;
    const prog = c.createProgram();
    if (!prog) return;
    c.attachShader(prog, vs);
    c.attachShader(prog, fs);
    c.linkProgram(prog);
    if (!c.getProgramParameter(prog, c.LINK_STATUS)) {
      console.error("orb program:", c.getProgramInfoLog(prog));
      return;
    }

    const vao = c.createVertexArray();
    c.bindVertexArray(vao);
    const vbo = c.createBuffer();
    c.bindBuffer(c.ARRAY_BUFFER, vbo);
    // One oversized triangle covering the viewport.
    c.bufferData(c.ARRAY_BUFFER, new Float32Array([-1, -1, 3, -1, -1, 3]), c.STATIC_DRAW);
    const aPos = c.getAttribLocation(prog, "aPos");
    c.enableVertexAttribArray(aPos);
    c.vertexAttribPointer(aPos, 2, c.FLOAT, false, 0, 0);
    c.clearColor(0, 0, 0, 0);

    const cache = new Map<string, WebGLUniformLocation | null>();
    const U = (n: string) => {
      if (!cache.has(n)) cache.set(n, c.getUniformLocation(prog, n));
      return cache.get(n)!;
    };

    const paint = (time: number) => {
      c.viewport(0, 0, canvas!.width, canvas!.height);
      c.clear(c.COLOR_BUFFER_BIT);
      c.useProgram(prog);
      c.uniform2f(U("uRes"), canvas!.width, canvas!.height);
      c.uniform1f(U("uTime"), time);
      c.uniform1f(U("uRms"), live.rms);
      c.uniform1f(U("uPeak"), live.peak);
      c.uniform1f(U("uBass"), live.bass);
      c.uniform1f(U("uMid"), live.mid);
      c.uniform1f(U("uHigh"), live.high);
      c.uniform1f(U("uBeat"), live.beatGlow);
      c.uniform1fv(U("uBands[0]"), live.bands);
      c.uniform3fv(U("cDeep"), palette.deepBg);
      c.uniform3fv(U("cMid"), palette.midShadow);
      c.uniform3fv(U("cCore"), palette.core);
      c.uniform3fv(U("cGlow"), palette.glow);
      c.uniform3fv(U("cSparkle"), palette.sparkle);
      c.drawArrays(c.TRIANGLES, 0, 3);
    };

    const t0 = performance.now();
    let prev = t0;
    if (reduced) {
      paint(0); // static mid-state, no animation
      return;
    }
    const loop = () => {
      const now = performance.now();
      const dt = Math.min(0.1, (now - prev) / 1000);
      prev = now;
      live.beatGlow = Math.max(0, live.beatGlow * Math.exp(-dt / 0.12));
      paint((now - t0) / 1000);
      raf = requestAnimationFrame(loop);
    };
    raf = requestAnimationFrame(loop);
  }

  // Capture starts with the orb window; the engine prunes dead channels.
  void subscribeAudio((f) => {
    live.rms = f.rms;
    live.peak = f.peak;
    live.bass = f.bass;
    live.mid = f.mid;
    live.high = f.high;
    for (let i = 0; i < 32; i++) live.bands[i] = f.bands[i] / 255;
    if (f.beat) live.beatGlow = 1;
  }).catch((e) => console.error("audio subscribe failed:", e));

  // Pause while hidden; release GL completely on unmount.
  // shortcut: context is kept (not lost) while hidden — tiny for a 400px canvas.
  void win.listen("tauri://hide", () => {
    cancelAnimationFrame(raf);
    raf = 0;
  });
  void win.listen("tauri://show", () => start());

  onCleanup(() => {
    cancelAnimationFrame(raf);
    gl?.getExtension("WEBGL_lose_context")?.loseContext();
    gl = undefined;
  });

  return (
    <div
      class="relative flex h-screen w-screen items-center justify-center bg-transparent"
      style={{ transition: "opacity 250ms var(--ease-out-smooth)" }}
    >
      {/* 48 px invisible drag strip (orb.md). */}
      <div
        class="absolute inset-x-0 top-0 h-12"
        aria-hidden="true"
        onMouseDown={() => void win.startDragging()}
      />
      <canvas
        ref={(el) => {
          canvas = el;
          start();
        }}
        width={size}
        height={size}
        class="rounded-full"
        style={{ width: "200px", height: "200px", background: "transparent" }}
        aria-hidden="true"
      />
      <NowPlayingCaption />
    </div>
  );
}
