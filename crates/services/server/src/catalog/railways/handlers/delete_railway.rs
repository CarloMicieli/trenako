use crate::auth::AuthContext;
use crate::catalog::soft_delete::{self, SharedResource};
use crate::state::AppState;
use axum::extract::{Path, State};
use catalog::railways::railway_id::RailwayId;

#[tracing::instrument(name = "delete_railway", skip(app_state, auth))]
pub async fn handle(
    Path(railway_id): Path<RailwayId>,
    State(app_state): State<AppState>,
    auth: AuthContext,
) -> Result<axum::http::StatusCode, Box<crate::web::problem::ProblemDetail>> {
    soft_delete::delete(&app_state, &auth, SharedResource::Railway, &railway_id.to_string()).await
}
