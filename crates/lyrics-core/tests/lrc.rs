use lyrics_core::{parse_lrc, parse_timestamp};

#[test]
fn timestamps_parse_all_common_shapes() {
    assert_eq!(parse_timestamp("00:12.50"), Some(12_500));
    assert_eq!(parse_timestamp("01:02,300"), Some(62_300));
    assert_eq!(parse_timestamp("03:05"), Some(185_000));
    assert_eq!(parse_timestamp("9.5"), Some(9_500));
}

#[test]
fn classic_lrc_parses_and_sorts() {
    let src = "[ti:Test]\n[ar:Someone]\n[00:30.00] second line\n[00:10.00] first line\n[00:10.50] first line again\n";
    let doc = parse_lrc(src);
    assert_eq!(doc.lines.len(), 3);
    assert_eq!(doc.lines[0].start_ms, 10_000);
    assert_eq!(doc.lines[0].text, "first line");
    assert_eq!(doc.lines[2].start_ms, 30_000);
}

#[test]
fn cursor_finds_active_line() {
    let doc = parse_lrc("[00:10.00] a\n[00:20.00] b\n[00:30.00] c\n");
    assert_eq!(doc.active_index(5_000), None);
    assert_eq!(doc.active_index(10_000), Some(0));
    assert_eq!(doc.active_index(25_999), Some(1));
    assert_eq!(doc.active_index(999_000), Some(2));
}

#[test]
fn enhanced_lrc_word_timing() {
    // Two supported enhanced shapes.
    let spaced = parse_lrc("[00:19.000 00:19.500]<Hello>[00:19.500 00:20.100]<world>\n");
    let line = &spaced.lines[0];
    assert_eq!(line.words.len(), 2);
    assert_eq!(line.words[0].end_ms, 19_500);
    assert_eq!(line.words[1].end_ms, 20_100);
    assert_eq!(line.text, "Helloworld");

    let chained = parse_lrc("[00:19.000]<Hello>[00:19.500]<world>\n");
    let line = &chained.lines[0];
    assert_eq!(line.words.len(), 2);
    // Without a declared end, the next word's start is used.
    assert_eq!(line.words[0].end_ms, 19_500);
}
