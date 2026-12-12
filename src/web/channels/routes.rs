use axum::{
    Json, Router,
    extract::{Path, State},
    http::StatusCode,
    routing::get,
};
use serde_json::{Map, Value, json};

use crate::web::state::AppState;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/list", get(list))
        .route("/host/{host_id}", get(by_host))
}

async fn list(State(state): State<AppState>) -> Json<Value> {
    let manager = state.channel_manager.read().await;

    let channels: Map<_, _> = manager
        .channels
        .iter()
        .map(|(id, channel)| (id.to_string(), channel.snapshot()))
        .collect();
    Json(json!({ "channels": channels }))
}

async fn by_host(
    State(state): State<AppState>,
    Path(host_id): Path<String>,
) -> Result<Json<Value>, StatusCode> {
    let manager = state.channel_manager.read().await;
    let (id, channel) = manager.by_host(&host_id).ok_or(StatusCode::NOT_FOUND)?;
    Ok(Json(
        json!({ "channel_id": id, "channel": channel.snapshot() }),
    ))
}
