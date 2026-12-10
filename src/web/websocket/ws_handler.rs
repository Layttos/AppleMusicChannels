use axum::{extract::{State, WebSocketUpgrade, ws::{Message, WebSocket}}, response::IntoResponse};

use serde_json::json;
use tokio::sync::mpsc;

use crate::web::{state::AppState, websocket::{protocol::{self, Request}, requests, session::{self, Session}}};

pub async fn connect(State(state): State<AppState>, ws: WebSocketUpgrade) -> impl IntoResponse {
    ws.on_upgrade(move |socket| {
        handle_socket(socket, state)
    })
}

//super::{protocol::Request, session::Session, request}

async fn handle_socket(mut socket: WebSocket, state: AppState) {  
    let (tx, mut rx) = mpsc::channel::<Message>(64);

    let mut session = Session::new(tx);

    println!("User connected");

    loop{
        tokio::select! {
            incoming = socket.recv() => {
                match incoming {
                    Some(Ok(Message::Text(text))) => {

                        let response = match
                            serde_json::from_str::<Request>(
                                text.as_str()
                            )
                        {
                            Ok(request) => {
                                match requests::handle(
                                    request,
                                    &mut session,
                                    &state,
                                ).await {
                                    Ok(response) => response,

                                    Err(error) => json!({
                                        "event": "error",
                                        "message": error
                                    }),
                                }
                            }

                            Err(error) => json!({
                                "event": "error",
                                "message": error.to_string()
                            }),
                        };

                        if socket.send(Message::Text(
                            response.to_string().into()
                        )).await.is_err() {
                            break;
                        }
                    }

                    Some(Ok(Message::Close(_))) => break,

                    Some(Ok(_)) => {},

                    _ => break,
                }
            }

            outgoing = rx.recv() => {
                match outgoing {
                    Some(message) => {
                        if socket.send(message).await.is_err() {
                            break;
                        }
                    }

                    None => break,
                }
            }
        }
    }


    println!("User disconnected");

}