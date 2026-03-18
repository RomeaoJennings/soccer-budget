use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[sea_orm::model]
#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "teams")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i64,
    pub name: String,
    #[sea_orm(has_many, via = "team_to_player")]
    #[serde(skip)]
    pub players: HasMany<super::player::Entity>,
    #[sea_orm(has_many, via = "team_to_treasurer")]
    #[serde(skip)]
    pub treasurers: HasMany<super::parent::Entity>,
}

impl ActiveModelBehavior for ActiveModel {}
