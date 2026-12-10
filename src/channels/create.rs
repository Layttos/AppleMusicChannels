use crate::channels::{manager::ChannelManager, models::{Channel, Participant}};

impl ChannelManager {

    pub fn create(&mut self, name: String, track_url: String, host: Participant) -> u64 {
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
            participants: vec![host],
        };

        self.channels.insert(id, channel);

        return id;

    }

}