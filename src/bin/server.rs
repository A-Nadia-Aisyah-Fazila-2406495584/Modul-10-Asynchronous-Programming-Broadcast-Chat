use futures_util::sink::SinkExt;
use futures_util::stream::StreamExt;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::error::Error;
use std::net::SocketAddr;
use std::sync::Arc;
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::{broadcast, Mutex};
use tokio_websockets::{Message, ServerBuilder, WebSocketStream};

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
enum MsgTypes {
    Users,
    Register,
    Message,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct WebSocketMessage {
    message_type: MsgTypes,
    data_array: Option<Vec<String>>,
    data: Option<String>,
}

#[derive(Serialize, Deserialize)]
struct MessageData {
    from: String,
    message: String,
}

type UserMap = Arc<Mutex<HashMap<SocketAddr, String>>>;

fn build_users_msg(user_list: Vec<String>) -> String {
    let msg = WebSocketMessage {
        message_type: MsgTypes::Users,
        data_array: Some(user_list),
        data: None,
    };
    serde_json::to_string(&msg).unwrap()
}

async fn handle_connection(
    addr: SocketAddr,
    mut ws_stream: WebSocketStream<TcpStream>,
    bcast_tx: broadcast::Sender<String>,
    users: UserMap,
) -> Result<(), Box<dyn Error + Send + Sync>> {
    let mut bcast_rx = bcast_tx.subscribe();
    let mut username = String::new();

    loop {
        tokio::select! {
            incoming = ws_stream.next() => {
                match incoming {
                    Some(Ok(msg)) => {
                        if let Some(text) = msg.as_text() {
                            match serde_json::from_str::<WebSocketMessage>(text) {
                                Ok(ws_msg) => {
                                    match ws_msg.message_type {

                                        MsgTypes::Register => {
                                            if let Some(name) = ws_msg.data {
                                                username = name.clone();

                                                let user_list = {
                                                    let mut map = users.lock().await;
                                                    map.insert(addr, name);
                                                    map.values().cloned().collect::<Vec<_>>()
                                                };

                                                println!("Registered: {username} from {addr}");
                                                bcast_tx.send(build_users_msg(user_list))?;
                                            }
                                        }

                                        MsgTypes::Message => {
                                            if let Some(content) = ws_msg.data {
                                                let msg_data = MessageData {
                                                    from: username.clone(),
                                                    message: content,
                                                };
                                                let chat_msg = WebSocketMessage {
                                                    message_type: MsgTypes::Message,
                                                    data: Some(serde_json::to_string(&msg_data)?),
                                                    data_array: None,
                                                };
                                                println!("Message from {username}: {:?}", chat_msg.data);
                                                bcast_tx.send(serde_json::to_string(&chat_msg)?)?;
                                            }
                                        }

                                        _ => {}
                                    }
                                }
                                Err(e) => {
                                    eprintln!("Failed to parse JSON from {addr}: {e}");
                                }
                            }
                        }
                    }
                    Some(Err(err)) => return Err(err.into()),
                    None => break,
                }
            }

            msg = bcast_rx.recv() => {
                match msg {
                    Ok(text) => ws_stream.send(Message::text(text)).await?,
                    Err(_) => break,
                }
            }
        }
    }

    println!("{username} ({addr}) disconnected");
    let user_list = {
        let mut map = users.lock().await;
        map.remove(&addr);
        map.values().cloned().collect::<Vec<_>>()
    };
    let _ = bcast_tx.send(build_users_msg(user_list));

    Ok(())
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error + Send + Sync>> {
    let (bcast_tx, _) = broadcast::channel(32);
    let users: UserMap = Arc::new(Mutex::new(HashMap::new()));

    let listener = TcpListener::bind("127.0.0.1:8080").await?;
    println!("Rust WebSocket server listening on port 8080");

    loop {
        let (socket, addr) = listener.accept().await?;
        println!("New connection from {addr}");

        let bcast_tx = bcast_tx.clone();
        let users = users.clone();

        tokio::spawn(async move {
            let (_req, ws_stream) = ServerBuilder::new().accept(socket).await?;
            handle_connection(addr, ws_stream, bcast_tx, users).await
        });
    }
}