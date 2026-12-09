//! Pair Play smoke test: run the server, then `cargo run -p pairplay-server --example pair_smoke`.
//! Verifies room create, join, sync relay and member-left broadcast over real WebSockets.

use futures_util::{SinkExt, StreamExt};
use tokio_tungstenite::connect_async;
use tokio_tungstenite::tungstenite::Error as WsError;
use tokio_tungstenite::tungstenite::Message as WsMessage;

use pairplay_proto::{decode, encode, ClientMsg, ServerMsg};

const URL: &str = "ws://127.0.0.1:8790/ws";

async fn read_msg<S>(sock: &mut S) -> ServerMsg
where
    S: futures_util::Stream<Item = Result<WsMessage, WsError>> + Unpin,
{
    loop {
        match sock.next().await {
            Some(Ok(WsMessage::Binary(bytes))) => {
                return decode(&bytes).expect("decode server msg")
            }
            Some(Ok(_)) => continue,
            Some(Err(e)) => panic!("socket error: {e}"),
            None => panic!("socket closed unexpectedly"),
        }
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let (mut host, _) = connect_async(URL).await?;
    host.send(WsMessage::Binary(encode(&ClientMsg::Create { name: "host".into() }))).await?;

    let ServerMsg::Welcome { code, members } = read_msg(&mut host).await else {
        panic!("expected Welcome");
    };
    assert!(members.is_empty());
    println!("room created: {code}");

    let (mut guest, _) = connect_async(URL).await?;
    guest
        .send(WsMessage::Binary(encode(&ClientMsg::Join {
            code: code.clone(),
            name: "guest".into(),
        })))
        .await?;

    let welcome = read_msg(&mut guest).await;
    match welcome {
        ServerMsg::Welcome { members, .. } => assert_eq!(members, vec!["host".to_string()]),
        other => panic!("expected Welcome, got {other:?}"),
    }
    println!("guest joined {code}");

    match read_msg(&mut host).await {
        ServerMsg::MemberJoined { name } => assert_eq!(name, "guest"),
        other => panic!("expected MemberJoined, got {other:?}"),
    }

    guest
        .send(WsMessage::Binary(encode(&ClientMsg::Sync {
            id: 7,
            bpm: 128.4,
            rms: 0.37,
            ts_ms: 1_234,
        })))
        .await?;

    match read_msg(&mut host).await {
        ServerMsg::Sync { from, id, bpm, rms, ts_ms } => {
            assert_eq!((from.as_str(), id, bpm, rms, ts_ms), ("guest", 7, 128.4, 0.37, 1_234));
            println!("sync relayed OK");
        }
        other => panic!("expected Sync, got {other:?}"),
    }

    guest.close(None).await?;
    match read_msg(&mut host).await {
        ServerMsg::MemberLeft { name } => assert_eq!(name, "guest"),
        other => panic!("expected MemberLeft, got {other:?}"),
    }
    println!("member-left broadcast OK");

    host.close(None).await?;
    Ok(())
}
