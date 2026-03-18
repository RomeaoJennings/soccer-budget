use std::fs;

use argon2::password_hash::{rand_core::OsRng, SaltString};
use argon2::{Argon2, PasswordHasher};
use axum_test::TestServer;
use rstest::fixture;
use sea_orm::{ConnectionTrait, Database, DatabaseConnection, Schema};

use crate::entities::{
    budget, budget_line_item, budget_to_player, invite_token, parent, parent_to_player, player,
    team, team_to_player, team_to_treasurer,
};
use crate::routes::create_router;
use crate::AppState;

#[fixture]
pub async fn db() -> DatabaseConnection {
    let db = Database::connect("sqlite::memory:").await.unwrap();
    create_schema(&db).await;
    seed_data(&db).await;
    db
}

#[fixture]
pub async fn app_state(#[future] db: DatabaseConnection) -> AppState {
    AppState { db: db.await }
}

#[fixture]
pub async fn router(#[future] app_state: AppState) -> axum::Router {
    create_router(app_state.await)
}

#[fixture]
pub async fn server(#[future] router: axum::Router) -> TestServer {
    TestServer::new(router.await).unwrap()
}

pub async fn create_schema(db: &DatabaseConnection) {
    let backend = db.get_database_backend();
    let schema = Schema::new(backend);
    for stmt in [
        schema.create_table_from_entity(player::Entity),
        schema.create_table_from_entity(parent::Entity),
        schema.create_table_from_entity(team::Entity),
        schema.create_table_from_entity(parent_to_player::Entity),
        schema.create_table_from_entity(team_to_player::Entity),
        schema.create_table_from_entity(team_to_treasurer::Entity),
        schema.create_table_from_entity(budget::Entity),
        schema.create_table_from_entity(budget_line_item::Entity),
        schema.create_table_from_entity(budget_to_player::Entity),
        schema.create_table_from_entity(invite_token::Entity),
    ] {
        db.execute_unprepared(&backend.build(&stmt).to_string())
            .await
            .unwrap();
    }
}

pub async fn seed_data(db: &DatabaseConnection) {
    let hash = tokio::task::spawn_blocking(|| hash_password("password123"))
        .await
        .unwrap();
    let sql = fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/config/sql/seed.sql"))
        .unwrap()
        .replace("{password_hash}", &hash);
    db.execute_unprepared(&sql).await.unwrap();
}

fn hash_password(password: &str) -> String {
    let salt = SaltString::generate(&mut OsRng);
    Argon2::new(
        argon2::Algorithm::Argon2id,
        argon2::Version::V0x13,
        argon2::Params::new(1024, 1, 1, None).unwrap(),
    )
    .hash_password(password.as_bytes(), &salt)
        .unwrap()
        .to_string()
}

pub async fn login(server: &TestServer, email: &str) -> String {
    let resp = server
        .post("/api/auth/login")
        .json(&serde_json::json!({"email": email, "password": "password123"}))
        .await;
    resp.json::<serde_json::Value>()["token"]
        .as_str()
        .unwrap()
        .to_string()
}

#[cfg(test)]
mod tests {
    use rstest::rstest;
    use sea_orm::DatabaseConnection;

    use super::db;

    #[rstest]
    #[tokio::test]
    async fn schema_loads(#[future] db: DatabaseConnection) {
        let _db = db.await;
    }
}
