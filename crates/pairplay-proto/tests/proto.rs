use pairplay_proto::{decode, encode, gen_code, ClientMsg, ServerMsg, CODE_LEN, SAFE_ALPHABET};

#[test]
fn client_server_messages_roundtrip() {
    let cases: Vec<ClientMsg> = vec![
        ClientMsg::Create { name: "ada".into() },
        ClientMsg::Join { code: "AB23CD".into(), name: "grace".into() },
        ClientMsg::Sync { id: 42, bpm: 128.5, rms: 0.21, ts_ms: 1_700_000_000 },
    ];
    for msg in cases {
        let bytes = encode(&msg);
        assert_eq!(decode::<ClientMsg>(&bytes).unwrap(), msg);
    }

    let srv =
        ServerMsg::Welcome { code: "ZZ22AB".into(), members: vec!["ada".into(), "grace".into()] };
    assert_eq!(decode::<ServerMsg>(&encode(&srv)).unwrap(), srv);
    let sync = ServerMsg::Sync { from: "ada".into(), id: 7, bpm: 90.0, rms: 0.05, ts_ms: 1 };
    assert_eq!(decode::<ServerMsg>(&encode(&sync)).unwrap(), sync);
}

#[test]
fn room_codes_are_safe_length() {
    for _ in 0..64 {
        let code = gen_code();
        assert_eq!(code.len(), CODE_LEN);
        assert!(code.chars().all(|c| SAFE_ALPHABET.contains(c)));
        // Ambiguous glyphs must never appear.
        assert!(
            !code.contains('O')
                && !code.contains('0')
                && !code.contains('I')
                && !code.contains('1')
        );
    }
}
