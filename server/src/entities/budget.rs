use sea_orm::entity::prelude::*;
use serde::Serialize;

#[sea_orm::model]
#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize)]
#[sea_orm(table_name = "budgets")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i64,
    pub team_id: i64,
    pub name: String,
    #[sea_orm(belongs_to, from = "team_id", to = "id")]
    pub team: Option<super::team::Entity>,
    #[sea_orm(has_many)]
    pub line_items: HasMany<super::budget_line_item::Entity>,
    #[sea_orm(has_many, via = "budget_to_player")]
    pub players: HasMany<super::player::Entity>,
}

impl ActiveModelBehavior for ActiveModel {}
