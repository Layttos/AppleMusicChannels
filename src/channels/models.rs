use serde_json::json;
use tokio::sync::mpsc::Sender;
use axum::extract::ws::Message;
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct Channel {
    pub host_id: String,
    pub name: String,
    pub track_url: String,
    pub is_paused: bool,
    pub participants: Vec<Participant>
}

#[derive(Debug, Clone, Serialize)]
pub struct Participant {
    pub user_id: String,
    pub username: String,

    #[serde(skip)]
    pub connection: /*Sender<Message>*/ Option<Sender<Message>>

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

    pub fn set_pause(&mut self, paused: bool) -> bool {
        self.is_paused = paused;
        self.broadcast(Message::Text(json!({
            "event": "set_paused",
            "value": paused,
            "channel": self
        }).to_string().into()));
        return self.is_paused
    }

    pub fn set_track(&mut self, track: String) -> bool {
        self.track_url = track;
        self.broadcast(Message::Text(json!({
            "event": "set_track",
            "value": self.track_url,
            "channel": self
        }).to_string().into()));
        return self.is_paused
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
