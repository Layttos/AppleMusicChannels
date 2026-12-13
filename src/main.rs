use crate::{web::state::AppState};

mod web;
mod channels;

#[tokio::main]
async fn main() {
    let state = AppState::default();
    web::server::start(2620, state).await.unwrap();
}
