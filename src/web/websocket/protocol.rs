use serde::Deserialize;

#[derive(Debug, Deserialize)]
#[serde(tag = "event", rename_all = "snake_case")]
pub enum Request {
    Identify {
        user_id: String,
        username: String,
    },
    
    CreateChannel {
        name: String,
        track_url: String,
    },

    JoinChannel {
        channel_id: u64,
    },

    LeaveChannel,

    SetTrack {
        track_url: String,
    },

    SetPaused {
        is_paused: bool
    },


}