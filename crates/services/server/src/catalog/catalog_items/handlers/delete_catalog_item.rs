use crate::auth::AuthContext;
use crate::catalog::soft_delete::{self, SharedResource};
use crate::state::AppState;
use axum::extract::{Path, State};
use catalog::catalog_items::catalog_item_id::CatalogItemId;

#[tracing::instrument(name = "delete_catalog_item", skip(app_state, auth))]
pub async fn handle(
    Path(catalog_item_id): Path<CatalogItemId>,
    State(app_state): State<AppState>,
    auth: AuthContext,
) -> Result<axum::http::StatusCode, Box<crate::web::problem::ProblemDetail>> {
    soft_delete::delete(&app_state, &auth, SharedResource::CatalogItem, catalog_item_id.value()).await
}
