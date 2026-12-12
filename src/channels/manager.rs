use std::collections::HashMap;

use crate::channels::models::Channel;

#[derive(Default)]
pub struct ChannelManager {
    pub channels: HashMap<u64, Channel>,
    pub next: u64,
}

impl ChannelManager {
    pub fn by_host(&self, host_id: &str) -> Option<(u64, &Channel)> {
        self.channels
            .iter()
            .find(|(_, channel)| channel.host_id == host_id)
            .map(|(&id, channel)| (id, channel))
    }
}
