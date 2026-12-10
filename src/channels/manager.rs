use std::collections::HashMap;

use crate::channels::models::Channel;

#[derive(Default)]
pub struct ChannelManager {
    pub channels: HashMap<u64, Channel>,
    pub next: u64,
}