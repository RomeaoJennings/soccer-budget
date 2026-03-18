use std::fs;

use argon2::password_hash::{rand_core::OsRng, SaltString};
use argon2::{Argon2, PasswordHasher};
use rstest::fixture;
use sea_orm::{ConnectionTrait, Database, DatabaseConnection, Schema};

use crate::entities::{
    budget, budget_line_item, budget_to_player, parent, parent_to_player, player, team,
    team_to_player, team_to_treasurer,
};

#[fixture]
pub async fn db() -> DatabaseConnection {
    let db = Database::connect("sqlite::memory:").await.unwrap();
    create_schema(&db).await;
    db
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
    ] {
        db.execute_unprepared(&backend.build(&stmt).to_string())
            .await
            .unwrap();
    }
}

pub async fn seed_data(db: &DatabaseConnection) {
    let sql = fs::read_to_string("./server/config/sql/seed.sql").unwrap();
    db.execute_unprepared(&sql).await.unwrap();

    let salt = SaltString::generate(&mut OsRng);
    let hash = Argon2::default()
        .hash_password(b"password123", &salt)
        .unwrap()
        .to_string();
    db.execute_unprepared(&format!("UPDATE parents SET password_hash = '{hash}'"))
        .await
        .unwrap();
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
