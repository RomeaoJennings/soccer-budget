use std::fs;

use anyhow::Context;
use sea_orm::{ConnectionTrait, Database, DatabaseConnection};
use tokio::net::TcpListener;
use tracing::{debug, info};

use crate::{instrumentation::setup_instrumentation, routes::create_router};

mod auth;
mod entities;
mod handlers;
mod instrumentation;
mod log_err;
mod password;
mod routes;

#[cfg(test)]
mod test_utils;

#[derive(Debug, Clone)]
pub(crate) struct AppState {
    pub(crate) db: DatabaseConnection,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    setup_instrumentation();

    let app_state = setup_state().await?;
    let app = create_router(app_state);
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
