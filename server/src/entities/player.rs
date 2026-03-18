use sea_orm::entity::prelude::*;
use serde::Serialize;

#[sea_orm::model]
#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize)]
#[sea_orm(table_name = "players")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i64,
    pub first_name: String,
    pub last_name: String,
    pub number: i64,
    #[sea_orm(has_many, via = "parent_to_player")]
    pub parents: HasMany<super::parent::Entity>,
}

impl ActiveModelBehavior for ActiveModel {}
