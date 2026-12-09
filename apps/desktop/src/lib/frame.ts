import { Channel, invoke } from "@tauri-apps/api/core";

/** Wire size must match AudioFrame::WIRE_SIZE in crates/audio-core/src/frame.rs. */
export const WIRE_SIZE = 78;

export interface AudioFrame {
  rms: number;
  peak: number;
  bass: number;
  lowMid: number;
  mid: number;
  high: number;
  air: number;
  centroid: number;
  bpm: number;
  beatConfidence: number;
  beat: boolean;
  bands: Uint8Array;
  sentAtNs: number;
}

export interface AudioStatus {
  running: boolean;
  sample_rate: number;
  subscribers: number;
}

/** Decode the 78-byte little-endian frame produced by Rust `AudioFrame::pack`. */
export function unpackFrame(buf: ArrayBuffer): AudioFrame {
  const d = new DataView(buf);
  const bands = new Uint8Array(32);
  for (let i = 0; i < 32; i++) bands[i] = d.getUint8(38 + i);
  return {
    rms: d.getFloat32(0, true),
    peak: d.getFloat32(4, true),
    bass: d.getFloat32(8, true),
    lowMid: d.getFloat32(12, true),
    mid: d.getFloat32(16, true),
    high: d.getFloat32(20, true),
    air: d.getFloat32(24, true),
    centroid: d.getFloat32(28, true),
    bpm: d.getFloat32(32, true),
    beatConfidence: d.getUint8(36),
    beat: d.getUint8(37) === 1,
    bands,
    sentAtNs: Number(d.getBigUint64(70, true)),
  };
}

/** Subscribe this window to the 60 Hz frame stream; starts the pipeline if needed. */
export async function subscribeAudio(
  onFrame: (f: AudioFrame) => void,
): Promise<AudioStatus> {
  const channel = new Channel<ArrayBuffer>();
  channel.onmessage = (buf) => {
    if (buf.byteLength === WIRE_SIZE) onFrame(unpackFrame(buf));
  };
  return invoke<AudioStatus>("subscribe_audio", { onFrame: channel });
}

export function audioStatus(): Promise<AudioStatus> {
  return invoke<AudioStatus>("audio_status");
}

export function stopAudio(): Promise<AudioStatus> {
  return invoke<AudioStatus>("stop_audio");
}