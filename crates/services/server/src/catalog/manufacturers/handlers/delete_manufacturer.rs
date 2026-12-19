use crate::auth::AuthContext;
use crate::catalog::soft_delete::{self, SharedResource};
use crate::state::AppState;
use axum::extract::{Path, State};
use catalog::manufacturers::manufacturer_id::ManufacturerId;

#[tracing::instrument(name = "delete_manufacturer", skip(app_state, auth))]
pub async fn handle(
    Path(manufacturer_id): Path<ManufacturerId>,
    State(app_state): State<AppState>,
    auth: AuthContext,
) -> Result<axum::http::StatusCode, Box<crate::web::problem::ProblemDetail>> {
    soft_delete::delete(
        &app_state,
        &auth,
        SharedResource::Manufacturer,
        &manufacturer_id.to_string(),
    )
    .await
}
