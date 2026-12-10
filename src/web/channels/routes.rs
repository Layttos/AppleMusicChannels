use axum::{Json, Router, extract::State, routing::get};
use serde_json::{Value, json};

use crate::web::state::{AppState};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/list", get(list))
}

async fn list(State(state): State<AppState>) -> Json<Value> {
    let manager = state.channel_manager.read().await;

    Json(json!({
        "channels": &manager.channels,
    }))

}