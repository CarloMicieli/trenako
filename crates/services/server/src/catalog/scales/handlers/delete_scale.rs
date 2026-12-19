use crate::auth::AuthContext;
use crate::catalog::soft_delete::{self, SharedResource};
use crate::state::AppState;
use axum::extract::{Path, State};
use catalog::scales::scale_id::ScaleId;

#[tracing::instrument(name = "delete_scale", skip(app_state, auth))]
pub async fn handle(
    Path(scale_id): Path<ScaleId>,
    State(app_state): State<AppState>,
    auth: AuthContext,
) -> Result<axum::http::StatusCode, Box<crate::web::problem::ProblemDetail>> {
    soft_delete::delete(&app_state, &auth, SharedResource::Scale, &scale_id.to_string()).await
}
