//! Pair Play room server: axum WebSocket + MessagePack + DashMap rooms.
//!
//! Run: cargo run -p pairplay-server        (default 127.0.0.1:8790)
//!      AURA_PAIRPLAY_ADDR=0.0.0.0:8790 cargo run -p pairplay-server

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::extract::State;
use axum::response::IntoResponse;
use axum::routing::get;
use axum::{serve, Router};
// axum 0.7's WebSocket only implements Stream + Sink; splitting needs futures-util.
use futures_util::{SinkExt, StreamExt};
use dashmap::DashMap;
use tokio::sync::mpsc::UnboundedSender;

use pairplay_proto::{decode, encode, gen_code, ClientMsg, ServerMsg};

static NEXT_SOCKET_ID: AtomicUsize = AtomicUsize::new(1);

/// code -> [(member name, socket id)] and socket id -> outbound channel.
#[derive(Default)]
struct Shared {
    rooms: DashMap<String, Vec<(String, usize)>>,
    sockets: DashMap<usize, UnboundedSender<Message>>,
}

fn broadcast(shared: &Shared, code: &str, except: usize, msg: &ServerMsg) {
    if let Some(members) = shared.rooms.get(code) {
        let payload = encode(msg);
        for (_, sid) in members.iter() {
            if *sid != except {
                if let Some(tx) = shared.sockets.get(sid) {
                    let _ = tx.send(Message::Binary(payload.clone()));
                }
            }
        }
    }
}

fn unique_code(shared: &Shared) -> String {
    loop {
        let code = gen_code();
        if !shared.rooms.contains_key(&code) {
            return code;
        }
    }
}

async fn handle_socket(socket: WebSocket, shared: Arc<Shared>) {
    let (mut sink, mut stream) = socket.split();
    let id = NEXT_SOCKET_ID.fetch_add(1, Ordering::Relaxed);
    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel::<Message>();
    shared.sockets.insert(id, tx.clone());

    let send_task = tokio::spawn(async move {
        while let Some(msg) = rx.recv().await {
            if sink.send(msg).await.is_err() {
                break;
            }
        }
    });

    let mut room: Option<String> = None;
    let mut name = String::new();

    while let Some(received) = stream.next().await {
        let bytes = match received {
            Ok(Message::Binary(b)) => b,
            Ok(Message::Close(_)) | Err(_) => break,
            _ => continue,
        };
        let Ok(client) = decode::<ClientMsg>(&bytes) else {
            continue;
        };
        match client {
            ClientMsg::Create { name: new_name } if room.is_none() => {
                let code = unique_code(&shared);
                shared.rooms.entry(code.clone()).or_default().push((new_name.clone(), id));
                name = new_name;
                room = Some(code.clone());
                let _ = tx.send(Message::Binary(encode(&ServerMsg::Welcome {
                    code,
                    members: Vec::new(),
                })));
            }
            ClientMsg::Join { code, name: new_name } if room.is_none() => {
                let code = code.to_uppercase();
                if let Some(mut members) = shared.rooms.get_mut(&code) {
                    let existing: Vec<String> = members.iter().map(|(n, _)| n.clone()).collect();
                    members.push((new_name.clone(), id));
                    drop(members);
                    name = new_name;
                    room = Some(code.clone());
                    let _ = tx.send(Message::Binary(encode(&ServerMsg::Welcome {
                        code: code.clone(),
                        members: existing,
                    })));
                    broadcast(&shared, &code, id, &ServerMsg::MemberJoined { name: name.clone() });
                } else {
                    let _ = tx.send(Message::Binary(encode(&ServerMsg::Error {
                        message: "room not found".into(),
                    })));
                }
            }
            ClientMsg::Sync {
                id: sync_id,
                bpm,
                rms,
                ts_ms,
            } => {
                if let Some(code) = &room {
                    broadcast(
                        &shared,
                        code,
                        id,
                        &ServerMsg::Sync {
                            from: name.clone(),
                            id: sync_id,
                            bpm,
                            rms,
                            ts_ms,
                        },
                    );
                }
            }
            _ => {}
        }
    }

    if let Some(code) = &room {
        let left = name.clone();
        if let Some(mut members) = shared.rooms.get_mut(code) {
            members.retain(|(_, sid)| *sid != id);
        }
        broadcast(&shared, code, id, &ServerMsg::MemberLeft { name: left });
        shared.rooms.remove_if(code, |_, members| members.is_empty());
    }
    shared.sockets.remove(&id);
    send_task.abort();
}

async fn ws_handler(ws: WebSocketUpgrade, State(shared): State<Arc<Shared>>) -> impl IntoResponse {
    ws.on_upgrade(move |socket| handle_socket(socket, shared))
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt::init();
    let addr = std::env::var("AURA_PAIRPLAY_ADDR").unwrap_or_else(|_| "127.0.0.1:8790".into());
    let shared = Arc::new(Shared::default());
    let app = Router::new()
        .route("/", get(|| async { "aura pairplay-server" }))
        .route("/ws", get(ws_handler))
        .with_state(shared);
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    tracing::info!(%addr, "pairplay-server listening");
    serve(listener, app).await?;
    Ok(())
}
