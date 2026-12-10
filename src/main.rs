use crate::{channels::models::{Channel, Participant}, web::state::AppState};

mod web;
mod channels;

#[tokio::main]
async fn main() {

    let state = AppState::default();

    /*state.channel_manager.write().await.channels.insert(1, Channel {
        host_id: "12345".to_string(),
        is_paused: false,
        track_url: "None".to_string(),
        name: "Le Ciao Kombucha".to_string(),
        participants: vec![
            Participant {
                user_id: "654321".to_string(),
                username: "Squeezizi".to_string(),
                connection: None
            },
        ],
    });

    state.channel_manager.write().await.channels.insert(2, Channel {
        host_id: "123456".to_string(),
        is_paused: true,
        track_url: "None".to_string(),
        name: "Le Ciao Energy".to_string(),
        participants: vec![
            Participant {
                user_id: "6543210".to_string(),
                username: "Squeezisrael".to_string(),
                connection: None
            },
        ],
    });*/

    web::server::start(2620, state).await.unwrap();
}