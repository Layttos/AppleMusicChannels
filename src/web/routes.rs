use axum::{Router, routing::{get}};

use crate::web::{channels, state::AppState, websocket::ws_handler};

pub fn router(state: AppState) -> Router {
    Router::new()
    .route("/", get(index))
    .route("/ws", get(ws_handler::connect))
    .nest("/channels", channels::routes::router())
    .with_state(state)
}

async fn index() -> &'static str {
    "Ready for connection"
}