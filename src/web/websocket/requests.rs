use axum::extract::ws::Message;
use serde_json::{Value, json};

use crate::channels::{manager::ChannelManager, models::Channel};
use crate::web::{state::AppState, websocket::{protocol::Request, session::Session}};

fn join(
    manager: &mut ChannelManager,
    session: &mut Session,
    channel_id: u64,
) -> Result<Option<Value>, &'static str> {
    if session.channel_id.is_some() {
        return Err("Already in a channel");
    }

    let participant = session.participant().ok_or("User not identified")?;
    let channel = manager.join(channel_id, participant)?;
    session.channel_id = Some(channel_id);
    channel.broadcast(Message::Text(json!({
        "event": "user_join",
        "channel_id": channel_id,
        "user_id": session.user_id,
        "username": session.username,
        "channel": channel.snapshot()
    }).to_string().into()));
    Ok(None)
}

fn hosted_channel<'a>(
    manager: &'a mut ChannelManager,
    session: &Session,
) -> Result<&'a mut Channel, &'static str> {
    let user_id = session.user_id.as_deref().ok_or("Not identified")?;
    let channel_id = session.channel_id.ok_or("Not in a channel")?;
    let channel = manager.channels.get_mut(&channel_id).ok_or("Channel not found")?;
    if channel.host_id != user_id {
        return Err("This is a host feature");
    }
    Ok(channel)
}

pub async fn handle(
    request: Request,
    session: &mut Session,
    state: &AppState,
) -> Result<Option<Value>, &'static str> {

    if let Some(id) = session.channel_id {

        let manager = state.channel_manager.read().await;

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

            Ok(Some(json!({
                "event": "user_connected"
            })))

        }

        Request::CreateChannel { name, track_url, position_sec } => {
            if session.channel_id.is_some() {
                return Err("User is already in a channel");
            }

            let participant = session.participant().ok_or("User not identified")?;
            let mut manager = state.channel_manager.write().await;

            let id = manager.create(name, track_url, position_sec.0, participant)?;
            session.channel_id = Some(id);

            Ok(Some(json!({
                "event": "channel_created",
                "channel_id": id,
                "channel": manager.channels[&id]
            })))

        }

        Request::JoinChannel { channel_id } => {
            let mut manager = state.channel_manager.write().await;
            join(&mut manager, session, channel_id)
        }

        Request::JoinByHost { host_id } => {
            let mut manager = state.channel_manager.write().await;
            let (channel_id, _) = manager.by_host(&host_id).ok_or("Channel not found")?;
            join(&mut manager, session, channel_id)
        }

        Request::LeaveChannel => {
            let user_id = session.user_id.as_deref().ok_or("Not identified")?;
            let channel_id = session.channel_id.take().ok_or("Not in a channel")?;
            let mut manager = state.channel_manager.write().await;
            
            let p = manager.channels.get_mut(&channel_id).ok_or("Channel not found")?.clone();
            manager.leave(channel_id, user_id);

            Ok(Some(json!({
                "event": "user_leave",
                "channel_id": channel_id,
                "channel": &p,
            })))

        }

        Request::SetPaused { is_paused, position_sec } => {
            let mut manager = state.channel_manager.write().await;
            hosted_channel(&mut manager, session)?.set_pause(is_paused, position_sec.map(|p| p.0));
            Ok(None)
        }

        Request::SetTrack { track_url, position_sec } => {
            let mut manager = state.channel_manager.write().await;
            hosted_channel(&mut manager, session)?.set_track(track_url, position_sec.0);
            hosted_channel(&mut manager, session)?.set_pause(false, None);
            Ok(None)
        }

        Request::SetPosition { position_sec } => {
            let mut manager = state.channel_manager.write().await;
            hosted_channel(&mut manager, session)?.set_position(position_sec.0);
            Ok(None)
        }

        Request::Sync => {
            let id = session.channel_id.ok_or("Not in a channel")?;
            let manager = state.channel_manager.read().await;
            let channel = manager.channels.get(&id).ok_or("Channel not found")?.snapshot();
            Ok(Some(json!({
                "event": "sync",
                "value": channel["position_sec"],
                "position_sec": channel["position_sec"],
                "updated_at_ms": channel["updated_at_ms"],
                "channel": channel
            })))
        }
    }
}
