use crate::channels::{
    manager::ChannelManager,
    models::{Channel, Participant, now_ms},
};

impl ChannelManager {
    pub fn create(
        &mut self,
        name: String,
        track_url: String,
        position_sec: f64,
        host: Participant,
    ) -> Result<u64, &'static str> {
        if self.by_host(&host.user_id).is_some() {
            return Err("Host already has an active channel");
        }

        // changer l'id jusqu'à en trouver un bon
        while self.channels.contains_key(&self.next) {
            self.next += 1;
        }

        let id = self.next;
        self.next += 1;

        let channel = Channel {
            host_id: host.user_id.clone(),
            name,
            track_url,
            is_paused: false,
            position_sec,
            updated_at_ms: now_ms(),
            participants: vec![host],
        };

        self.channels.insert(id, channel);

        Ok(id)
    }
}
