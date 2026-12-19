use crate::auth::AuthContext;
use crate::state::AppState;
use crate::web::problem::ProblemDetail;
use axum::http::StatusCode;
use uuid::Uuid;

pub enum SharedResource {
    Manufacturer,
    Railway,
    Scale,
    CatalogItem,
    RollingStock,
}

pub async fn delete(
    state: &AppState,
    auth: &AuthContext,
    resource: SharedResource,
    id: &str,
) -> Result<StatusCode, Box<ProblemDetail>> {
    if !auth.is_admin {
        return Err(Box::new(ProblemDetail {
            problem_type: url::Url::parse("https://httpstatuses.com/403").unwrap(),
            title: "Forbidden".to_string(),
            detail: "Administrator required".to_string(),
            status: StatusCode::FORBIDDEN.as_u16(),
            instance: common::trn::Trn::instance(&Uuid::new_v4()),
        }));
    }

    let query = match resource {
        SharedResource::Manufacturer => sqlx::query(
            "UPDATE manufacturers SET deleted_at = COALESCE(deleted_at, CURRENT_TIMESTAMP), last_modified_at = CURRENT_TIMESTAMP, version = version + 1 WHERE manufacturer_id = $1 AND deleted_at IS NULL",
        ),
        SharedResource::Railway => sqlx::query(
            "UPDATE railways SET deleted_at = COALESCE(deleted_at, CURRENT_TIMESTAMP), last_modified_at = CURRENT_TIMESTAMP, version = version + 1 WHERE railway_id = $1 AND deleted_at IS NULL",
        ),
        SharedResource::Scale => sqlx::query(
            "UPDATE scales SET deleted_at = COALESCE(deleted_at, CURRENT_TIMESTAMP), last_modified_at = CURRENT_TIMESTAMP, version = version + 1 WHERE scale_id = $1 AND deleted_at IS NULL",
        ),
        SharedResource::CatalogItem => sqlx::query(
            "UPDATE catalog_items SET deleted_at = COALESCE(deleted_at, CURRENT_TIMESTAMP), last_modified_at = CURRENT_TIMESTAMP, version = version + 1 WHERE catalog_item_id = $1 AND deleted_at IS NULL",
        ),
        SharedResource::RollingStock => {
            let rolling_stock_id = Uuid::parse_str(id).map_err(|_| {
                Box::new(ProblemDetail::bad_request(
                    Uuid::new_v4(),
                    "Invalid rolling stock identifier",
                ))
            })?;
            let result = sqlx::query(
                "UPDATE rolling_stocks SET deleted_at = COALESCE(deleted_at, CURRENT_TIMESTAMP), last_modified_at = CURRENT_TIMESTAMP, version = version + 1 WHERE rolling_stock_id = $1 AND deleted_at IS NULL",
            )
            .bind(rolling_stock_id)
            .execute(state.pg_pool.as_ref())
            .await
            .map_err(|error| Box::new(ProblemDetail::error(Uuid::new_v4(), &error.to_string())))?;
            return affected(result.rows_affected());
        }
    };

    let result = query
        .bind(id)
        .execute(state.pg_pool.as_ref())
        .await
        .map_err(|error| Box::new(ProblemDetail::error(Uuid::new_v4(), &error.to_string())))?;
    affected(result.rows_affected())
}

fn affected(rows: u64) -> Result<StatusCode, Box<ProblemDetail>> {
    if rows == 0 {
        Err(Box::new(ProblemDetail::not_found(
            Uuid::new_v4(),
            "Shared catalog resource not found",
        )))
    } else {
        Ok(StatusCode::NO_CONTENT)
    }
}
