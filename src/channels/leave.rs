use axum::extract::ws::Message;
use serde_json::json;

use crate::channels::manager::ChannelManager;

impl ChannelManager {
    pub fn leave(&mut self, channel_id: u64, user_id: &str) {

        let Some(channel) = self.channels.get_mut(&channel_id) else {
            return;
        };

        channel.participants.retain(|p| {
            p.user_id != user_id
        });

        if channel.host_id == user_id {
            channel.broadcast(Message::Text(
                json!({
                    "event": "channel_closed",
                    "channel_id": channel_id
                }).to_string().into()
            ));

            self.channels.remove(&channel_id);
            return;
        }

        channel.broadcast(Message::Text(
            json!({
                "event": "participant_leave",
                "channel_id": channel_id,
                "user_id": user_id,
            }).to_string().into()
        ));

    }
}