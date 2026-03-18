use sea_orm::entity::prelude::*;

#[sea_orm::model]
#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Eq)]
#[sea_orm(table_name = "parents_players")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub parent_id: i64,
    #[sea_orm(primary_key, auto_increment = false)]
    pub player_id: i64,
    #[sea_orm(belongs_to, from = "parent_id", to = "id")]
    pub parent: Option<super::parent::Entity>,
    #[sea_orm(belongs_to, from = "player_id", to = "id")]
    pub player: Option<super::player::Entity>,
}

impl ActiveModelBehavior for ActiveModel {}
