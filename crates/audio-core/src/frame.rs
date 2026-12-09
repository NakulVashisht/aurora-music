/// Compact binary audio frame sent from the DSP thread to the frontend at 60 Hz.
/// Packed layout — no JSON, no heap allocations in the hot path.
#[derive(Debug, Clone, Copy)]
pub struct AudioFrame {
    pub rms: f32,
    pub peak: f32,
    pub bass: f32,          // 20–150 Hz
    pub low_mid: f32,       // 150–500 Hz
    pub mid: f32,           // 500–2000 Hz
    pub high: f32,          // 2000–8000 Hz
    pub air: f32,           // 8000–16000 Hz
    pub spectral_centroid: f32,
    pub bpm_estimate: f32,
    pub beat_confidence: u8,
    pub beat: u8,
    pub bands: [u8; 32],    // 32 log-spaced frequency bands
    pub frame_sent_at_ns: u64, // monotonic timestamp (Section 8.3)
}

impl AudioFrame {
    pub fn silent() -> Self {
        Self {
            rms: 0.0,
            peak: 0.0,
            bass: 0.0,
            low_mid: 0.0,
            mid: 0.0,
            high: 0.0,
            air: 0.0,
            spectral_centroid: 0.0,
            bpm_estimate: 0.0,
            beat_confidence: 0,
            beat: 0,
            bands: [0; 32],
            frame_sent_at_ns: 0,
        }
    }

    /// Fixed-size binary payload: 9×f32(36) + 2×u8(2) + 32×u8(32) + 1×u64(8) = 78 bytes.
    pub const WIRE_SIZE: usize = 78;

    /// Serialize into a fixed buffer (no heap allocation).
    pub fn pack(&self, buf: &mut [u8; Self::WIRE_SIZE]) {
        let mut pos = 0;
        macro_rules! write_f32 {
            ($v:expr) => {
                buf[pos..pos + 4].copy_from_slice(&$v.to_le_bytes());
                pos += 4;
            };
        }
        write_f32!(self.rms);
        write_f32!(self.peak);
        write_f32!(self.bass);
        write_f32!(self.low_mid);
        write_f32!(self.mid);
        write_f32!(self.high);
        write_f32!(self.air);
        write_f32!(self.spectral_centroid);
        write_f32!(self.bpm_estimate);
        buf[pos] = self.beat_confidence;
        pos += 1;
        buf[pos] = self.beat;
        pos += 1;
        buf[pos..pos + 32].copy_from_slice(&self.bands);
        pos += 32;
        buf[pos..pos + 8].copy_from_slice(&self.frame_sent_at_ns.to_le_bytes());
    }

    /// Deserialize from a fixed buffer.
    pub fn unpack(buf: &[u8; Self::WIRE_SIZE]) -> Self {
        let rms = f32::from_le_bytes(buf[0..4].try_into().unwrap());
        let peak = f32::from_le_bytes(buf[4..8].try_into().unwrap());
        let bass = f32::from_le_bytes(buf[8..12].try_into().unwrap());
        let low_mid = f32::from_le_bytes(buf[12..16].try_into().unwrap());
        let mid = f32::from_le_bytes(buf[16..20].try_into().unwrap());
        let high = f32::from_le_bytes(buf[20..24].try_into().unwrap());
        let air = f32::from_le_bytes(buf[24..28].try_into().unwrap());
        let spectral_centroid = f32::from_le_bytes(buf[28..32].try_into().unwrap());
        let bpm_estimate = f32::from_le_bytes(buf[32..36].try_into().unwrap());
        Self {
            rms,
            peak,
            bass,
            low_mid,
            mid,
            high,
            air,
            spectral_centroid,
            bpm_estimate,
            beat_confidence: buf[36],
            beat: buf[37],
            bands: {
                let mut b = [0u8; 32];
                b.copy_from_slice(&buf[38..70]);
                b
            },
            frame_sent_at_ns: {
                u64::from_le_bytes(buf[70..78].try_into().unwrap())
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pack_unpack_roundtrip() {
        let f = AudioFrame {
            rms: 0.123,
            peak: 0.999,
            bass: 0.1,
            low_mid: 0.2,
            mid: 0.3,
            high: 0.4,
            air: 0.5,
            spectral_centroid: 1234.5,
            bpm_estimate: 128.0,
            beat_confidence: 200,
            beat: 1,
            bands: std::array::from_fn(|i| i as u8 * 8),
            frame_sent_at_ns: 123_456_789_012,
        };
        let mut buf = [0u8; AudioFrame::WIRE_SIZE];
        f.pack(&mut buf);
        let g = AudioFrame::unpack(&buf);
        assert_eq!(g.rms, f.rms);
        assert_eq!(g.peak, f.peak);
        assert_eq!(g.bands, f.bands);
        assert_eq!(g.bpm_estimate, f.bpm_estimate);
        assert_eq!(g.beat_confidence, f.beat_confidence);
        assert_eq!(g.beat, f.beat);
        assert_eq!(g.frame_sent_at_ns, f.frame_sent_at_ns);
    }
}
