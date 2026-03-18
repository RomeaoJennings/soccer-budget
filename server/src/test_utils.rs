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
