use axum::{Router, http::Method, routing::get};
use tower_http::cors::{Any, CorsLayer};

use crate::web::{channels, state::AppState, websocket::ws_handler};

pub fn router(state: AppState) -> Router {
    Router::new()
        .route("/", get(index))
        .nest("/channels", channels::routes::router())
        .layer(
            CorsLayer::new()
                .allow_origin(Any)
                .allow_methods([Method::GET, Method::HEAD])
                .allow_headers(Any),
        )
        .route("/ws", get(ws_handler::connect))
        .with_state(state)
}

async fn index() -> &'static str {
    "Ready for connection"
}
