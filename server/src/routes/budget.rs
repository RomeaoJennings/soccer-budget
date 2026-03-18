use axum::{
    middleware,
    routing::{get, post},
    Router,
};

use crate::{
    auth::auth_middleware,
    handlers::budget::{create_budget, list_team_budgets},
    AppState,
};

pub fn budget_routes() -> Router<AppState> {
    Router::new()
        .route("/api/teams/{team_id}/budgets", post(create_budget))
        .route("/api/teams/{team_id}/budgets", get(list_team_budgets))
        .layer(middleware::from_fn(auth_middleware))
}
