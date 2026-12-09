pub mod cache;
pub mod lrclib;

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LyricWord {
    pub start_ms: u64,
    pub end_ms: u64,
    pub text: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LyricLine {
    pub start_ms: u64,
    pub text: String,
    pub words: Vec<LyricWord>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LyricsDoc {
    pub lines: Vec<LyricLine>,
}

impl LyricsDoc {
    /// Index of the line active at `pos_ms` (last line that started at or before it).
    pub fn active_index(&self, pos_ms: u64) -> Option<usize> {
        if self.lines.is_empty() || pos_ms < self.lines[0].start_ms {
            return None;
        }
        match self.lines.binary_search_by_key(&pos_ms, |l| l.start_ms) {
            Ok(i) => Some(i),
            Err(0) => None,
            Err(i) => Some(i - 1),
        }
    }
}

/// "mm:ss", "mm:ss.xx", "mm:ss,xxx", "ss.xxx" -> milliseconds.
pub fn parse_timestamp(s: &str) -> Option<u64> {
    let (m, rest) = match s.split_once(':') {
        Some((m, r)) => (m.parse::<u64>().ok()?, r),
        None => (0, s),
    };
    let (sec, frac) = match rest.split_once(['.', ',']) {
        Some((a, b)) => (a.parse::<u64>().ok()?, b),
        None => (rest.parse::<u64>().ok()?, ""),
    };
    let ms = match frac.parse::<u64>() {
        Ok(v) if frac.len() == 1 => v * 100,
        Ok(v) if frac.len() == 2 => v * 10,
        Ok(v) => v % 1000,
        Err(_) => 0,
    };
    Some((m * 60 + sec) * 1000 + ms)
}

/// Parse classic LRC and enhanced (karaoke) LRC:
///   classic:  [00:12.50][01:30.00] line text
///   enhanced: [00:19.000 00:19.500]<word>[00:19.500 00:20.100]<word>
///             [00:19.000]<word>[00:19.500]<word>  (end = next word's start)
pub fn parse_lrc(src: &str) -> LyricsDoc {
    let mut lines: Vec<LyricLine> = Vec::new();
    for raw in src.lines() {
        let raw = raw.trim_end();
        if raw.is_empty() {
            continue;
        }
        if ["[ar:", "[ti:", "[al:", "[by:", "[offset:", "[re:", "[id:"]
            .iter()
            .any(|m| raw.starts_with(m))
        {
            continue;
        }
        if let Some(l) = parse_enhanced(raw) {
            lines.push(l);
        } else if let Some(l) = parse_plain(raw) {
            lines.push(l);
        }
    }
    lines.sort_by_key(|l| l.start_ms);
    LyricsDoc { lines }
}

fn parse_plain(line: &str) -> Option<LyricLine> {
    let mut starts: Vec<u64> = Vec::new();
    let mut rest = line;
    while rest.starts_with('[') {
        let close = rest.find(']')?;
        let inner = &rest[1..close];
        if !inner.contains(':') && !inner.chars().all(|c| c.is_ascii_digit()) {
            break; // mid-line metadata tag
        }
        starts.push(parse_timestamp(inner)?);
        rest = &rest[close + 1..];
    }
    if starts.is_empty() {
        return None;
    }
    Some(LyricLine {
        start_ms: *starts.iter().min()?,
        text: rest.trim().to_string(),
        words: Vec::new(),
    })
}

fn parse_enhanced(line: &str) -> Option<LyricLine> {
    if !line.contains("]<") {
        return None;
    }
    // items: (start_ms, explicitly declared end_ms, word)
    let mut items: Vec<(u64, Option<u64>, String)> = Vec::new();
    let mut rest = line;
    while let Some(open) = rest.find('[') {
        let close = match rest[open..].find(']') {
            Some(c) => open + c,
            None => break,
        };
        let mut times = rest[open + 1..close].split(' ').filter_map(parse_timestamp);
        let start = match times.next() {
            Some(t) => t,
            None => break,
        };
        let declared_end = times.next();
        rest = &rest[close + 1..];
        let word = match rest.strip_prefix('<') {
            Some(tail) => {
                let end = match tail.find('>') {
                    Some(i) => i,
                    None => break,
                };
                let w = tail[..end].to_string();
                rest = &tail[end + 1..];
                w
            }
            None => continue,
        };
        items.push((start, declared_end, word));
    }
    if items.len() < 2 {
        return None;
    }
    let words: Vec<LyricWord> = items
        .iter()
        .enumerate()
        .map(|(i, (s, d, w))| LyricWord {
            start_ms: *s,
            // "[start end]" carries its own end; "[start]" borrows the next start.
            end_ms: d.unwrap_or_else(|| items.get(i + 1).map(|(n, _, _)| *n).unwrap_or(*s)),
            text: w.clone(),
        })
        .collect();
    Some(LyricLine {
        start_ms: items[0].0,
        text: words.iter().map(|w| w.text.as_str()).collect::<Vec<_>>().join(""),
        words,
    })
}
