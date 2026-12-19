use crate::auth::AuthContext;
use crate::catalog::soft_delete::{self, SharedResource};
use crate::state::AppState;
use axum::extract::{Path, State};
use catalog::catalog_items::catalog_item_id::CatalogItemId;
use catalog::catalog_items::rolling_stock_id::RollingStockId;

#[tracing::instrument(name = "delete_rolling_stock", skip(app_state, auth))]
pub async fn handle(
    Path((_catalog_item_id, rolling_stock_id)): Path<(CatalogItemId, RollingStockId)>,
    State(app_state): State<AppState>,
    auth: AuthContext,
) -> Result<axum::http::StatusCode, Box<crate::web::problem::ProblemDetail>> {
    soft_delete::delete(
        &app_state,
        &auth,
        SharedResource::RollingStock,
        &rolling_stock_id.to_string(),
    )
    .await
}
