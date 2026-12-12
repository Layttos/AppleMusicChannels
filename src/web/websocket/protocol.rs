use serde::Deserialize;

#[derive(Debug, Default, Deserialize)]
#[serde(try_from = "f64")]
pub struct PositionSec(pub f64);

impl TryFrom<f64> for PositionSec {
    type Error = &'static str;

    fn try_from(seconds: f64) -> Result<Self, Self::Error> {
        if seconds.is_finite() && seconds >= 0.0 {
            Ok(Self(seconds))
        } else {
            Err("position_sec must be a finite, non-negative number")
        }
    }
}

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
        #[serde(default)]
        position_sec: PositionSec,
    },

    JoinChannel {
        channel_id: u64,
    },

    JoinByHost {
        host_id: String,
    },

    LeaveChannel,

    SetPosition {
        position_sec: PositionSec,
    },
    Sync,

    SetTrack {
        track_url: String,
        #[serde(default)]
        position_sec: PositionSec,
    },

    SetPaused {
        is_paused: bool,
        position_sec: Option<PositionSec>,
    },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seek_requires_a_nonnegative_position() {
        for input in [
            r#"{"event":"set_position"}"#,
            r#"{"event":"set_position","position_sec":-0.1}"#,
        ] {
            assert!(serde_json::from_str::<Request>(input).is_err());
        }
    }
}
