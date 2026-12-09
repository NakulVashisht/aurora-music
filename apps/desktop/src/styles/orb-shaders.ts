// Hand-written GLSL for the orb (Milestone 2). Colors arrive as uniforms from
// orb-palettes.glsl.ts, which mirrors design-system/aurora/MASTER.md §2.

export const ORB_VERT = `#version 300 es
in vec2 aPos;
void main() { gl_Position = vec4(aPos, 0.0, 1.0); }
`;

export const ORB_FRAG = `#version 300 es
precision highp float;

uniform vec2  uRes;
uniform float uTime;
uniform float uRms;
uniform float uPeak;
uniform float uBass;
uniform float uMid;
uniform float uHigh;
uniform float uBeat;
uniform float uBands[32];
uniform vec3  cDeep;
uniform vec3  cMid;
uniform vec3  cCore;
uniform vec3  cGlow;
uniform vec3  cSparkle;

out vec4 outColor;

void main() {
  vec2 p = (gl_FragCoord.xy - 0.5 * uRes) / uRes.y;
  float r = length(p);
  float ang = atan(p.y, p.x);

  // Idle breathing (6 s sine) + audio energy.
  float breath = 0.03 * sin(6.2831853 * uTime / 6.0);
  float R = 0.30 * (1.0 + breath + 0.10 * uRms + 0.14 * uBeat);
  // Bass-driven three-lobe wobble.
  float wob = 0.015 * sin(3.0 * ang + uTime * 0.9) * (0.4 + 0.6 * uBass);
  float orbR = R + wob;

  float t = clamp(r / orbR, 0.0, 1.0);
  vec3 col = mix(cCore, cMid, smoothstep(0.15, 0.80, t));
  col = mix(col, cDeep, smoothstep(0.75, 1.00, t));
  col += cGlow * smoothstep(0.35, 0.00, r) * (0.20 + 0.50 * uPeak);

  // 32 band rings: bass inner, air outer.
  float ring = 0.0;
  for (int i = 0; i < 32; i++) {
    float br = orbR * (0.25 + 0.75 * float(i) / 31.0);
    ring += uBands[i] * smoothstep(0.020, 0.000, abs(r - br));
  }
  col += mix(cGlow, cSparkle, t) * ring * 0.9;

  // Beat flash ring, CPU-side 120 ms decay.
  col += cSparkle * uBeat * smoothstep(orbR + 0.06, orbR - 0.02, r) * 0.6;

  // Outer halo.
  col += cGlow * smoothstep(orbR + 0.22, orbR, r) * (0.15 + 0.5 * uRms + 0.4 * uBeat);

  float alpha = smoothstep(orbR + 0.20, orbR - 0.05, r);
  outColor = vec4(col * alpha, alpha); // premultiplied for the transparent window
}
`;