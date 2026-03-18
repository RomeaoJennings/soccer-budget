use sea_orm::entity::prelude::*;

#[sea_orm::model]
#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel)]
#[sea_orm(table_name = "budgets_players")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub budget_id: i64,
    #[sea_orm(primary_key, auto_increment = false)]
    pub player_id: i64,
    #[sea_orm(belongs_to, from = "budget_id", to = "id")]
    pub budget: Option<super::budget::Entity>,
    #[sea_orm(belongs_to, from = "player_id", to = "id")]
    pub player: Option<super::player::Entity>,
}

impl ActiveModelBehavior for ActiveModel {}
