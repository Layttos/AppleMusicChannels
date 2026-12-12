use axum::extract::ws::Message;
use tokio::sync::mpsc::Sender;

use crate::channels::models::Participant;

pub struct Session {
    pub user_id: Option<String>,
    pub username: Option<String>,
    pub channel_id: Option<u64>,
    pub connection: Sender<Message>,
}

impl Session {
    
    pub fn new(connection: Sender<Message>) -> Self {
        Self {
            user_id: None,
            username: None,
            channel_id: None,
            connection,
        }
    }

    pub fn participant(&self) -> Option<Participant> {
        Some(Participant {
            user_id: self.user_id.clone()?,
            username: self.username.clone()?,
            connection: Some(self.connection.clone()),
        })
    }

    pub fn say(&self, message: Message) {
        self.connection.try_send(message.clone());
    }

}