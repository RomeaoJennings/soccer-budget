use sea_orm::entity::prelude::*;
use serde::Serialize;

#[sea_orm::model]
#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize)]
#[sea_orm(table_name = "budget_line_items")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i64,
    pub budget_id: i64,
    pub description: String,
    pub cost_cents: i64,
    #[sea_orm(belongs_to, from = "budget_id", to = "id")]
    pub budget: Option<super::budget::Entity>,
}

impl ActiveModelBehavior for ActiveModel {}
