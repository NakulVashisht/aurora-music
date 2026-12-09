use crate::config::{ATTACK_TAU, RELEASE_TAU};

/// One-pole IIR envelope with separate attack/release time constants.
#[derive(Default, Clone)]
pub struct Envelope {
    v: f32,
}

impl Envelope {
    #[inline]
    pub fn smooth(&mut self, x: f32, dt: f32) -> f32 {
        let tau = if x > self.v { ATTACK_TAU } else { RELEASE_TAU };
        let a = 1.0 - (-dt / tau).exp();
        self.v += (x - self.v) * a;
        self.v
    }
}

/// Fixed-length bank of envelopes (one per band).
pub struct EnvelopeBank {
    envs: Vec<Envelope>,
    out: Vec<f32>,
}

impl EnvelopeBank {
    pub fn new(len: usize) -> Self {
        Self {
            envs: vec![Envelope::default(); len],
            out: vec![0.0; len],
        }
    }

    pub fn apply(&mut self, input: &[f32], dt: f32) -> &[f32] {
        for (i, &x) in input.iter().enumerate() {
            self.out[i] = self.envs[i].smooth(x, dt);
        }
        &self.out
    }
}
