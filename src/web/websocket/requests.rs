use std::sync::mpsc::channel;

use axum::extract::ws::Message;
use serde_json::{Value, json};

use crate::web::{state::AppState, websocket::{protocol::Request, session::Session}};

pub async fn handle(
    request: Request,
    session: &mut Session,
    state: &AppState,
) -> Result<Value, &'static str> {

    if let Some(id) = session.channel_id {

        let manager = state.channel_manager.read().await

        if !manager.channels.contains_key(&id) {
            session.channel_id = None;
        }

    }

    match request {
        Request::Identify { user_id, username } => {
            if session.user_id.is_some() {
                return Err("User already identified");
            }

            session.user_id = Some(user_id);
            session.username = Some(username);

            Ok(json!({
                "event": "user_connected"
            }))

        }

        Request::CreateChannel { name, track_url } => {
            if session.channel_id.is_some() {
                return Err("User is already in a channel");
            }

            let participant = session.participant().ok_or("User not identified")?;
            let mut manager = state.channel_manager.write().await

            let id = manager.create(name, track_url, participant);
            session.channel_id = Some(id);

            Ok(json!({
                "event": "channel_created",
                "channel_id": id
            }))

        }

        Request::JoinChannel { channel_id } => {
            if session.channel_id.is_some() {
                return Err("Already in a channel");
            }

            let participant = session.participant().ok_or("User not identified")?;
            let mut manager = state.channel_manager.write().await;

            if !manager.channels.contains_key(&channel_id) {
                return Err("Channel does not exist");
            }

            manager.join(channel_id, participant);
            session.channel_id = Some(channel_id);

            let mut channel = manager.channels.get(&channel_id).ok_or("Channel not found")?;
            
            channel.broadcast(Message::Text(json!({
                "event": "user_join",
                "channel_id": channel_id,
                "user_id": &session.channel_id,
                "username": &session.username,
            }).to_string().into()));

            Ok(json!({
                "event": "user_join",
                "channel_id": channel_id,
                "channel": channel
            }))

        }

        Request::LeaveChannel => {
            if !session.channel_id.is_some() {
                return Err("Not in a channel");
            }

            let participant = session.participant().ok_or("Not identified");
            
            let mut manager = state.channel_manager.write().await;
            let channel_id = session.channel_id;
            let channel = manager.channels.get(&channel_id.unwrap());
            
            manager.leave(channel_id.unwrap(), &session.user_id.unwrap().to_string());


            Ok(json!({
                "event": "user_leave",
                "channel_id": channel_id,
                "channel": channel
            }))

        }

        Request::SetPaused { is_paused } => {
            if !session.channel_id.is_some() {
                return Err("Not in a channel");
            }

            let mut manager = state.channel_manager.write().await;
            let channel_id = session.channel_id;
            let channel = manager.channels.get(&channel_id.unwrap()).ok_or("Channel not found")?;

            channel.set_pause(is_paused);

            Ok(json!({
                "event": "set_paused",
                "value": is_paused,
                "channel": channel
            }))


        }

        

    }

}