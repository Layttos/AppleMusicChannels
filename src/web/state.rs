use std::sync::Arc;
use tokio::sync::RwLock;
use crate::channels::manager::ChannelManager;

#[derive(Clone, Default)]
pub struct AppState {
    pub channel_manager: Arc<RwLock<ChannelManager>>,
}