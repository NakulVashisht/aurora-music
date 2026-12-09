use serde::{Deserialize, Serialize};

/// Room codes avoid ambiguous glyphs (no O/0/I/1).
pub const SAFE_ALPHABET: &str = "ABCDEFGHJKLMNPQRSTUVWXYZ23456789";
pub const CODE_LEN: usize = 6;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum ClientMsg {
    Create { name: String },
    Join { code: String, name: String },
    /// `id` lets the receiver match the echo for RTT measurement.
    Sync { id: u64, bpm: f32, rms: f32, ts_ms: u64 },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum ServerMsg {
    Welcome {
        code: String,
        members: Vec<String>,
    },
    MemberJoined {
        name: String,
    },
    MemberLeft {
        name: String,
    },
    Sync {
        from: String,
        id: u64,
        bpm: f32,
        rms: f32,
        ts_ms: u64,
    },
    Error {
        message: String,
    },
}

pub fn encode<T: Serialize>(msg: &T) -> Vec<u8> {
    rmp_serde::to_vec(msg).expect("pairplay message must serialize")
}

pub fn decode<T: for<'de> Deserialize<'de>>(bytes: &[u8]) -> Result<T, rmp_serde::decode::Error> {
    rmp_serde::from_slice(bytes)
}

/// 6-character room code from an LCG seeded by the clock (room codes are not secrets).
pub fn gen_code() -> String {
    let mut seed = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0x9E37_79B9_7F4A_7C15);
    (0..CODE_LEN)
        .map(|_| {
            seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            SAFE_ALPHABET
                .chars()
                .nth(((seed >> 33) as usize) % SAFE_ALPHABET.len())
                .unwrap()
        })
        .collect()
}
