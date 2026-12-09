use std::path::PathBuf;

/// Raw-LRC file cache keyed by sanitized "artist - title".
pub struct LyricsCache {
    dir: PathBuf,
}

impl LyricsCache {
    pub fn new(dir: PathBuf) -> Self {
        let _ = std::fs::create_dir_all(&dir);
        Self { dir }
    }

    fn key(&self, artist: &str, title: &str) -> PathBuf {
        let clean = |s: &str| {
            s.chars()
                .map(|c| if c.is_alphanumeric() { c } else { '_' })
                .collect::<String>()
        };
        self.dir.join(format!("{} - {}.lrc", clean(artist), clean(title)))
    }

    pub fn get(&self, artist: &str, title: &str) -> Option<String> {
        std::fs::read_to_string(self.key(artist, title)).ok()
    }

    pub fn put(&self, artist: &str, title: &str, lrc: &str) {
        let _ = std::fs::write(self.key(artist, title), lrc);
    }
}