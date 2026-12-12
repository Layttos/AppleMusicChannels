use axum::{extract::{State, WebSocketUpgrade, ws::{Message, WebSocket}}, response::IntoResponse};

use serde_json::{Value, json};
use tokio::{sync::mpsc, time::{self, Duration, MissedTickBehavior}};

use crate::web::{state::AppState, websocket::{protocol::Request, requests, session::Session}};

pub async fn connect(State(state): State<AppState>, ws: WebSocketUpgrade) -> impl IntoResponse {
    ws.on_upgrade(move |socket| {
        handle_socket(socket, state)
    })
}

//super::{protocol::Request, session::Session, request}

async fn handle_socket(mut socket: WebSocket, state: AppState) {  
    let (tx, mut rx) = mpsc::channel::<Message>(64);

    let mut session = Session::new(tx);

    let mut heartbeat = time::interval(Duration::from_secs(20));
    heartbeat.set_missed_tick_behavior(MissedTickBehavior::Delay);
    let mut awaiting_pong = false;

    println!("User connected");

    loop{
        tokio::select! {
            _ = heartbeat.tick() => {
                if awaiting_pong || socket.send(Message::Ping(Default::default())).await.is_err() {
                    break;
                }
                awaiting_pong = true;
            }

            incoming = socket.recv() => {
                match incoming {
                    Some(Ok(Message::Text(text))) => {

                        /*let response = match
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
                        };*/

                        let response: Option<Value> = match serde_json::from_str::<Request>(text.as_str()) {
                            Ok(request) => match requests::handle(request, &mut session, &state).await {
                                Ok(r) => r,
                                Err(error) => Some(json!({
                                    "event": "error",
                                    "message": error
                                })),
                            },
                            Err(error) => Some(json!({
                                "event": "error",
                                "message": error.to_string()
                            })),
                        };

                        if let Some(response) = response {
                            if socket.send(Message::Text(response.to_string().into())).await.is_err() {
                                break;
                            }
                        }
                    }

                    Some(Ok(Message::Pong(_))) => awaiting_pong = false,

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


    if let (Some(channel_id), Some(user_id)) = (session.channel_id, session.user_id.as_deref()) {
        state.channel_manager.write().await.leave(channel_id, user_id);
    }
    println!("User disconnected");

}