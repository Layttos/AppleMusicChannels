use std::time::{SystemTime, UNIX_EPOCH};
use serde_json::{Value, json};
use tokio::sync::mpsc::Sender;
use axum::extract::ws::Message;
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct Channel {
    pub host_id: String,
    pub name: String,
    pub track_url: String,
    pub is_paused: bool,
    pub position_sec: f64,
    pub updated_at_ms: u64,
    pub participants: Vec<Participant>
}

#[derive(Debug, Clone, Serialize)]
pub struct Participant {
    pub user_id: String,
    pub username: String,

    #[serde(skip)]
    pub connection: /*Sender<Message>*/ Option<Sender<Message>>

}

pub fn now_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_millis() as u64
}

#[warn(unused)]
impl Channel {
    pub fn broadcast(&self, message: Message) {
        for participant in &self.participants {
            if let Some(connection) = &participant.connection {
                if let Err(error) = connection.try_send(message.clone()) {
                    eprintln!("Error while trying to broadcast a message: {error}");
                }
            }
        }
    }

    pub fn add_participant(&mut self, participant: Participant) {
        let mut err = 0;
        for pparticipant in &self.participants {
            if participant.user_id == pparticipant.user_id {
                err = -1;
                break;
            }
        }

        if err != 0 {
            eprintln!("An error occured while attemping to add a user in the channel hosted by {}", self.host_id);
        } else {
            self.participants.push(participant);
        }
    }

    pub fn set_host_id(&mut self, host_id: String) {
        for participant in &self.participants {
            if participant.user_id == host_id {
                self.host_id = host_id;
                break;
            }
        }

        self.broadcast(Message::Text(json!({
            "event": "switch_host",
            "value": self.host_id,
            "channel": self
        }).to_string().into()));

    }

    pub fn get_participant_count(&self) -> usize {
        self.participants.len()
    }

    pub fn get_name(&self) -> &str {
        &self.name
    }

    pub fn set_name(&mut self, new_name: String) {
        self.name = new_name;
    }

    fn position_at(&self, now: u64) -> f64 {
        if self.is_paused {
            return self.position_sec;
        }
        self.position_sec + now.saturating_sub(self.updated_at_ms) as f64 / 1000.0
    }

    pub fn snapshot(&self) -> Value {
        let now = now_ms();
        let mut channel = json!(self);
        channel["position_sec"] = json!(self.position_at(now));
        channel["updated_at_ms"] = json!(now);
        channel
    }

    fn broadcast_playback(&self, event: &str, value: Value) {
        self.broadcast(Message::Text(json!({
            "event": event,
            "value": value,
            "position_sec": self.position_sec,
            "updated_at_ms": self.updated_at_ms,
            "channel": self
        }).to_string().into()));
    }

    pub fn set_pause(&mut self, paused: bool, position_sec: Option<f64>) {
        let now = now_ms();
        self.position_sec = position_sec.unwrap_or_else(|| self.position_at(now));
        self.updated_at_ms = now;
        self.is_paused = paused;
        self.broadcast_playback("set_paused", json!(paused));
    }

    pub fn set_track(&mut self, track: String, position_sec: f64) {
        self.track_url = track;
        self.position_sec = position_sec;
        self.updated_at_ms = now_ms();
        self.broadcast_playback("set_track", json!(self.track_url));
    }

    pub fn set_position(&mut self, position_sec: f64) {
        self.position_sec = position_sec;
        self.updated_at_ms = now_ms();
        self.broadcast_playback("sync", json!(position_sec));
    }

}

impl Participant {

    #[warn(unused)]
    pub fn whisper(&self, message: Message) {
        if let Some(connection) = &self.connection {
            if let Err(_) = connection.try_send(message.clone()) {
                eprintln!("An error occured while trying to whisper to a participant.");
            }
        }
    }

}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn late_join_and_seek_use_the_playback_clock() {
        let mut channel = Channel {
            host_id: "host".into(),
            name: "test".into(),
            track_url: "track".into(),
            is_paused: false,
            position_sec: 120.0,
            updated_at_ms: 1_000,
            participants: vec![],
        };

        assert_eq!(channel.position_at(13_000), 132.0);
        channel.set_pause(true, Some(132.0));
        assert_eq!(channel.position_at(channel.updated_at_ms + 12_000), 132.0);
        channel.set_position(65.5);
        assert_eq!(channel.snapshot()["position_sec"], 65.5);
        channel.set_pause(false, None);
        assert_eq!(channel.position_at(channel.updated_at_ms + 2_500), 68.0);
    }
}
