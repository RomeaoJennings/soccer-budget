use std::fs;

use anyhow::Context;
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
    Ok(state)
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

#[cfg(test)]
mod tests {
    use rstest::rstest;
    use sea_orm::DatabaseConnection;

    use crate::test_utils::db;

    #[rstest]
    #[tokio::test]
    async fn schema_loads(#[future] db: DatabaseConnection) {
        let _db = db.await;
    }
}
