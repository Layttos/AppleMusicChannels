use tokio::net::TcpListener;

use crate::web::{routes, state::AppState};

pub async fn start(port: u16, state: AppState) -> std::io::Result<()> {
    let listener = TcpListener::bind(
        ("0.0.0.0", port)
    ).await?;

    let app = routes::router(state);

    println!("Server listening on port {}", port);

    axum::serve(listener, app).await

}