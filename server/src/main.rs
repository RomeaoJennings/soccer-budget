use std::fs;

use anyhow::Context;
use argon2::password_hash::{rand_core::OsRng, SaltString};
use argon2::{Argon2, PasswordHasher};
use axum::{routing::get, Router};
use sea_orm::{ConnectionTrait, Database, DatabaseConnection};
use tokio::net::TcpListener;
use tower_http::trace::TraceLayer;
use tracing::{debug, info};

use crate::{
    instrumentation::setup_instrumentation,
    routes::{
        auth::auth_routes, budget::budget_routes, parent::parent_routes,
        player::player_routes, team::team_routes,
    },
};

mod auth;
mod entities;
mod handlers;
mod instrumentation;
mod routes;

#[cfg(test)]
mod test_utils;

#[derive(Debug, Clone)]
struct AppState {
    db: DatabaseConnection,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    setup_instrumentation();

    let app = Router::new()
        .merge(player_routes())
        .merge(parent_routes())
        .merge(auth_routes())
        .merge(team_routes())
        .merge(budget_routes())
        .route("/health", get(|| async { "Healthy" }))
        .layer(TraceLayer::new_for_http())
        .with_state(setup_state().await?);

    let listener = TcpListener::bind("0.0.0.0:3000")
        .await
        .context("Unable to bind to port 3000")?;

    info!("Starting service on port 3000");
    axum::serve(listener, app)
        .await
        .context("Unable to start server")?;

    Ok(())
}

async fn setup_state() -> anyhow::Result<AppState> {
    let state = AppState {
        db: Database::connect("sqlite::memory:")
            .await
            .context("Unable to connect to database")?,
    };
    bootstrap_db(&state.db).await?;
    seed_passwords(&state.db).await?;
    Ok(state)
}

async fn seed_passwords(db: &DatabaseConnection) -> anyhow::Result<()> {
    let salt = SaltString::generate(&mut OsRng);
    let hash = Argon2::default()
        .hash_password(b"password123", &salt)
        .map_err(|e| anyhow::anyhow!("Failed to hash seed password: {e}"))?
        .to_string();
    db.execute_unprepared(&format!("UPDATE parents SET password_hash = '{hash}'"))
        .await
        .context("Unable to seed passwords")?;
    debug!("Seed passwords hashed");
    Ok(())
}

async fn bootstrap_db(db: &DatabaseConnection) -> anyhow::Result<()> {
    debug!("Bootstrapping DB");
    let sql = fs::read_to_string("./server/config/sql/bootstrap.sql")
        .context("Unable to read bootstrap sql file")?;
    db.execute_unprepared(&sql)
        .await
        .context("Unable to execute bootstrap sql")?;
    Ok(())
}
