//! Live probe: prints whatever the OS media session reports right now.
//! Run: `cargo run -p nowplaying --example current_track` while music plays.

fn main() {
    let mut source = nowplaying::default_source();
    let mut last: Option<nowplaying::TrackInfo> = None;
    for _ in 0..10 {
        let snap = source.snapshot();
        if snap != last {
            match &snap {
                Some(t) => {
                    println!("{} ms  {} - {}  [{}]", t.position_ms, t.artist, t.title, t.album)
                }
                None => println!("(no active media session)"),
            }
            last = snap;
        }
        std::thread::sleep(std::time::Duration::from_millis(600));
    }
    println!("probe done: {} snapshot(s) seen", last.is_some());
}
