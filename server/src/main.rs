use std::sync::Arc;

use axum::{routing::get, Router};
use sea_orm::{Database, DatabaseConnection};
use tokio::net::TcpListener;

struct AppState {
    db: DatabaseConnection,
}

#[tokio::main]
async fn main() {
    let state = AppState {
        db: Database::connect("sqlite::memory:").await.unwrap(),
    };

    let app = Router::new()
        .with_state(Arc::new(state))
        .route("/health", get(|| async { "Healthy" }));

    let listener = TcpListener::bind("0.0.0.0:3000").await.unwrap();

    axum::serve(listener, app).await.unwrap();
}
