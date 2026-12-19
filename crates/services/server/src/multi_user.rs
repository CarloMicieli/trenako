use crate::auth::{AuthContext, verify_user_path};
use crate::state::AppState;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::{Json, Router};
use data::multi_user::{MultiUserRepository, RepositoryError, ResourceKind};
use serde::Deserialize;
use serde_json::Value;
use uuid::Uuid;

#[derive(Debug, Deserialize)]
struct Pagination {
    #[serde(default)]
    offset: i64,
    #[serde(default = "default_limit")]
    limit: i64,
}

impl Default for Pagination {
    fn default() -> Self {
        Self {
            offset: 0,
            limit: default_limit(),
        }
    }
}

const fn default_limit() -> i64 {
    20
}

#[derive(Debug)]
enum ApiError {
    BadRequest(&'static str),
    NotFound,
    Forbidden,
    Database,
}

impl From<RepositoryError> for ApiError {
    fn from(error: RepositoryError) -> Self {
        match error {
            RepositoryError::NotFound => Self::NotFound,
            RepositoryError::Invalid(message) => Self::BadRequest(message),
            RepositoryError::Database(_) => Self::Database,
        }
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, detail) = match self {
            Self::BadRequest(detail) => (StatusCode::BAD_REQUEST, detail),
            Self::NotFound => (StatusCode::NOT_FOUND, "Resource not found"),
            Self::Forbidden => (StatusCode::FORBIDDEN, "Administrator or resource owner required"),
            Self::Database => (StatusCode::INTERNAL_SERVER_ERROR, "Database operation failed"),
        };
        (
            status,
            Json(serde_json::json!({
                "type": "about:blank",
                "title": detail,
                "status": status.as_u16()
            })),
        )
            .into_response()
    }
}

fn repository(state: &AppState) -> MultiUserRepository {
    MultiUserRepository::new(state.pg_pool.as_ref().clone())
}

fn require_admin(auth: &AuthContext) -> Result<(), ApiError> {
    if !auth.is_admin {
        return Err(ApiError::Forbidden);
    }
    Ok(())
}

fn require_owner(auth: &AuthContext, user_id: Uuid) -> Result<(), ApiError> {
    verify_user_path(auth, user_id).map_err(|_| ApiError::Forbidden)
}

async fn list_owned(
    state: AppState,
    auth: AuthContext,
    user_id: Uuid,
    kind: ResourceKind,
    pagination: Pagination,
) -> Result<Json<Vec<Value>>, ApiError> {
    require_owner(&auth, user_id)?;
    Ok(Json(
        repository(&state)
            .list(kind, Some(user_id), pagination.offset, pagination.limit)
            .await?,
    ))
}

async fn create_owned(
    state: AppState,
    auth: AuthContext,
    user_id: Uuid,
    kind: ResourceKind,
    payload: Value,
) -> Result<(StatusCode, Json<Value>), ApiError> {
    require_owner(&auth, user_id)?;
    Ok((
        StatusCode::CREATED,
        Json(repository(&state).create(kind, Some(user_id), payload).await?),
    ))
}

async fn get_owned(
    state: AppState,
    auth: AuthContext,
    user_id: Uuid,
    kind: ResourceKind,
    id: Uuid,
) -> Result<Json<Value>, ApiError> {
    require_owner(&auth, user_id)?;
    Ok(Json(
        repository(&state).get(kind, Some(user_id), &[id.to_string()]).await?,
    ))
}

async fn update_owned(
    state: AppState,
    auth: AuthContext,
    user_id: Uuid,
    kind: ResourceKind,
    id: Uuid,
    payload: Value,
) -> Result<Json<Value>, ApiError> {
    require_owner(&auth, user_id)?;
    Ok(Json(
        repository(&state)
            .update(kind, Some(user_id), &[id.to_string()], payload)
            .await?,
    ))
}

async fn delete_owned(
    state: AppState,
    auth: AuthContext,
    user_id: Uuid,
    kind: ResourceKind,
    id: Uuid,
) -> Result<StatusCode, ApiError> {
    require_owner(&auth, user_id)?;
    repository(&state)
        .delete(kind, Some(user_id), &[id.to_string()])
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

fn inject_parent(payload: Value, name: &'static str, id: Uuid) -> Value {
    let mut payload = payload;
    if let Value::Object(object) = &mut payload {
        object.insert(name.to_string(), Value::String(id.to_string()));
    }
    payload
}

async fn verify_child_parent(
    state: &AppState,
    auth: &AuthContext,
    user_id: Uuid,
    kind: ResourceKind,
    id: Uuid,
    parent_name: &str,
    parent_id: Uuid,
) -> Result<(), ApiError> {
    require_owner(auth, user_id)?;
    let value = repository(state).get(kind, Some(user_id), &[id.to_string()]).await?;
    let expected_parent = parent_id.to_string();
    if value.get(parent_name).and_then(Value::as_str) != Some(expected_parent.as_str()) {
        return Err(ApiError::NotFound);
    }
    Ok(())
}

macro_rules! owned_crud {
    ($list:ident, $create:ident, $get:ident, $update:ident, $delete:ident, $kind:expr) => {
        async fn $list(
            State(state): State<AppState>,
            auth: AuthContext,
            Path(user_id): Path<Uuid>,
            Query(pagination): Query<Pagination>,
        ) -> Result<Json<Vec<Value>>, ApiError> {
            list_owned(state, auth, user_id, $kind, pagination).await
        }

        async fn $create(
            State(state): State<AppState>,
            auth: AuthContext,
            Path(user_id): Path<Uuid>,
            Json(payload): Json<Value>,
        ) -> Result<(StatusCode, Json<Value>), ApiError> {
            create_owned(state, auth, user_id, $kind, payload).await
        }

        async fn $get(
            State(state): State<AppState>,
            auth: AuthContext,
            Path((user_id, id)): Path<(Uuid, Uuid)>,
        ) -> Result<Json<Value>, ApiError> {
            get_owned(state, auth, user_id, $kind, id).await
        }

        async fn $update(
            State(state): State<AppState>,
            auth: AuthContext,
            Path((user_id, id)): Path<(Uuid, Uuid)>,
            Json(payload): Json<Value>,
        ) -> Result<Json<Value>, ApiError> {
            update_owned(state, auth, user_id, $kind, id, payload).await
        }

        async fn $delete(
            State(state): State<AppState>,
            auth: AuthContext,
            Path((user_id, id)): Path<(Uuid, Uuid)>,
        ) -> Result<StatusCode, ApiError> {
            delete_owned(state, auth, user_id, $kind, id).await
        }
    };
}

owned_crud!(
    list_maintenance_cards,
    create_maintenance_card,
    get_maintenance_card,
    update_maintenance_card,
    delete_maintenance_card,
    ResourceKind::MaintenanceCard
);
owned_crud!(
    list_owned_rolling_stocks,
    create_owned_rolling_stock,
    get_owned_rolling_stock,
    update_owned_rolling_stock,
    delete_owned_rolling_stock,
    ResourceKind::OwnedRollingStock
);
owned_crud!(
    list_track_inventories,
    create_track_inventory,
    get_track_inventory,
    update_track_inventory,
    delete_track_inventory,
    ResourceKind::TrackInventory
);
owned_crud!(
    list_train_formations,
    create_train_formation,
    get_train_formation,
    update_train_formation,
    delete_train_formation,
    ResourceKind::TrainFormation
);
owned_crud!(
    list_wishlists,
    create_wishlist,
    get_wishlist,
    update_wishlist,
    delete_wishlist,
    ResourceKind::Wishlist
);
owned_crud!(
    list_digital_rolling_stocks,
    create_digital_rolling_stock,
    get_digital_rolling_stock,
    update_digital_rolling_stock,
    delete_digital_rolling_stock,
    ResourceKind::DigitalRollingStock
);
owned_crud!(
    list_formation_categories,
    create_formation_category,
    get_formation_category,
    update_formation_category,
    delete_formation_category,
    ResourceKind::FormationCategory
);

macro_rules! owned_child_crud {
    ($list:ident, $create:ident, $get:ident, $update:ident, $delete:ident, $kind:expr, $parent:literal) => {
        async fn $list(
            State(state): State<AppState>,
            auth: AuthContext,
            Path((user_id, parent_id)): Path<(Uuid, Uuid)>,
            Query(pagination): Query<Pagination>,
        ) -> Result<Json<Vec<Value>>, ApiError> {
            require_owner(&auth, user_id)?;
            Ok(Json(
                repository(&state)
                    .list_children($kind, user_id, parent_id, pagination.offset, pagination.limit)
                    .await?,
            ))
        }

        async fn $create(
            State(state): State<AppState>,
            auth: AuthContext,
            Path((user_id, parent_id)): Path<(Uuid, Uuid)>,
            Json(payload): Json<Value>,
        ) -> Result<(StatusCode, Json<Value>), ApiError> {
            create_owned(
                state,
                auth,
                user_id,
                $kind,
                inject_parent(payload, $parent, parent_id),
            )
            .await
        }

        async fn $get(
            State(state): State<AppState>,
            auth: AuthContext,
            Path((user_id, parent_id, id)): Path<(Uuid, Uuid, Uuid)>,
        ) -> Result<Json<Value>, ApiError> {
            verify_child_parent(&state, &auth, user_id, $kind, id, $parent, parent_id).await?;
            get_owned(state, auth, user_id, $kind, id).await
        }

        async fn $update(
            State(state): State<AppState>,
            auth: AuthContext,
            Path((user_id, parent_id, id)): Path<(Uuid, Uuid, Uuid)>,
            Json(payload): Json<Value>,
        ) -> Result<Json<Value>, ApiError> {
            verify_child_parent(&state, &auth, user_id, $kind, id, $parent, parent_id).await?;
            update_owned(
                state,
                auth,
                user_id,
                $kind,
                id,
                inject_parent(payload, $parent, parent_id),
            )
            .await
        }

        async fn $delete(
            State(state): State<AppState>,
            auth: AuthContext,
            Path((user_id, parent_id, id)): Path<(Uuid, Uuid, Uuid)>,
        ) -> Result<StatusCode, ApiError> {
            verify_child_parent(&state, &auth, user_id, $kind, id, $parent, parent_id).await?;
            delete_owned(state, auth, user_id, $kind, id).await
        }
    };
}

owned_child_crud!(
    list_maintenance_events,
    create_maintenance_event,
    get_maintenance_event,
    update_maintenance_event,
    delete_maintenance_event,
    ResourceKind::MaintenanceEvent,
    "maintenanceCardId"
);
owned_child_crud!(
    list_track_items,
    create_track_item,
    get_track_item,
    update_track_item,
    delete_track_item,
    ResourceKind::TrackInventoryItem,
    "trackInventoryId"
);
owned_child_crud!(
    list_track_purchases,
    create_track_purchase,
    get_track_purchase,
    update_track_purchase,
    delete_track_purchase,
    ResourceKind::TrackPurchase,
    "trackInventoryId"
);
owned_child_crud!(
    list_formation_elements,
    create_formation_element,
    get_formation_element,
    update_formation_element,
    delete_formation_element,
    ResourceKind::FormationElement,
    "trainFormationId"
);
owned_child_crud!(
    list_wishlist_items,
    create_wishlist_item,
    get_wishlist_item,
    update_wishlist_item,
    delete_wishlist_item,
    ResourceKind::WishlistItem,
    "wishlistId"
);

async fn list_shared(
    state: AppState,
    kind: ResourceKind,
    pagination: Pagination,
) -> Result<Json<Vec<Value>>, ApiError> {
    Ok(Json(
        repository(&state)
            .list(kind, None, pagination.offset, pagination.limit)
            .await?,
    ))
}

async fn get_shared(state: AppState, kind: ResourceKind, keys: &[String]) -> Result<Json<Value>, ApiError> {
    Ok(Json(repository(&state).get(kind, None, keys).await?))
}

async fn create_shared(
    state: AppState,
    auth: AuthContext,
    kind: ResourceKind,
    payload: Value,
) -> Result<(StatusCode, Json<Value>), ApiError> {
    require_admin(&auth)?;
    Ok((
        StatusCode::CREATED,
        Json(repository(&state).create(kind, None, payload).await?),
    ))
}

async fn update_shared(
    state: AppState,
    auth: AuthContext,
    kind: ResourceKind,
    keys: &[String],
    payload: Value,
) -> Result<Json<Value>, ApiError> {
    require_admin(&auth)?;
    Ok(Json(repository(&state).update(kind, None, keys, payload).await?))
}

async fn delete_shared(
    state: AppState,
    auth: AuthContext,
    kind: ResourceKind,
    keys: &[String],
) -> Result<StatusCode, ApiError> {
    require_admin(&auth)?;
    repository(&state).delete(kind, None, keys).await?;
    Ok(StatusCode::NO_CONTENT)
}

macro_rules! uuid_shared_crud {
    ($list:ident, $create:ident, $get:ident, $update:ident, $delete:ident, $kind:expr) => {
        async fn $list(
            State(state): State<AppState>,
            Query(pagination): Query<Pagination>,
        ) -> Result<Json<Vec<Value>>, ApiError> {
            list_shared(state, $kind, pagination).await
        }
        async fn $create(
            State(state): State<AppState>,
            auth: AuthContext,
            Json(payload): Json<Value>,
        ) -> Result<(StatusCode, Json<Value>), ApiError> {
            create_shared(state, auth, $kind, payload).await
        }
        async fn $get(State(state): State<AppState>, Path(id): Path<Uuid>) -> Result<Json<Value>, ApiError> {
            get_shared(state, $kind, &[id.to_string()]).await
        }
        async fn $update(
            State(state): State<AppState>,
            auth: AuthContext,
            Path(id): Path<Uuid>,
            Json(payload): Json<Value>,
        ) -> Result<Json<Value>, ApiError> {
            update_shared(state, auth, $kind, &[id.to_string()], payload).await
        }
        async fn $delete(
            State(state): State<AppState>,
            auth: AuthContext,
            Path(id): Path<Uuid>,
        ) -> Result<StatusCode, ApiError> {
            delete_shared(state, auth, $kind, &[id.to_string()]).await
        }
    };
}

uuid_shared_crud!(
    list_sellers,
    create_seller,
    get_seller,
    update_seller,
    delete_seller,
    ResourceKind::Seller
);
uuid_shared_crud!(
    list_prototypes,
    create_prototype,
    get_prototype,
    update_prototype,
    delete_prototype,
    ResourceKind::Prototype
);

macro_rules! composite_shared_crud {
    ($list:ident, $create:ident, $get:ident, $update:ident, $delete:ident, $kind:expr) => {
        async fn $list(
            State(state): State<AppState>,
            Query(pagination): Query<Pagination>,
        ) -> Result<Json<Vec<Value>>, ApiError> {
            list_shared(state, $kind, pagination).await
        }
        async fn $create(
            State(state): State<AppState>,
            auth: AuthContext,
            Json(payload): Json<Value>,
        ) -> Result<(StatusCode, Json<Value>), ApiError> {
            create_shared(state, auth, $kind, payload).await
        }
        async fn $get(
            State(state): State<AppState>,
            Path((first, second)): Path<(String, String)>,
        ) -> Result<Json<Value>, ApiError> {
            get_shared(state, $kind, &[first, second]).await
        }
        async fn $update(
            State(state): State<AppState>,
            auth: AuthContext,
            Path((first, second)): Path<(String, String)>,
            Json(payload): Json<Value>,
        ) -> Result<Json<Value>, ApiError> {
            update_shared(state, auth, $kind, &[first, second], payload).await
        }
        async fn $delete(
            State(state): State<AppState>,
            auth: AuthContext,
            Path((first, second)): Path<(String, String)>,
        ) -> Result<StatusCode, ApiError> {
            delete_shared(state, auth, $kind, &[first, second]).await
        }
    };
}

composite_shared_crud!(
    list_track_products,
    create_track_product,
    get_track_product,
    update_track_product,
    delete_track_product,
    ResourceKind::TrackProduct
);
composite_shared_crud!(
    list_decoders,
    create_decoder,
    get_decoder,
    update_decoder,
    delete_decoder,
    ResourceKind::Decoder
);
composite_shared_crud!(
    list_couplers,
    create_coupler,
    get_coupler,
    update_coupler,
    delete_coupler,
    ResourceKind::CouplerType
);

pub fn multi_user_router() -> Router<AppState> {
    Router::new()
        .route(
            "/api/v1/users/{userId}/maintenance-cards",
            get(list_maintenance_cards).post(create_maintenance_card),
        )
        .route(
            "/api/v1/users/{userId}/maintenance-cards/{cardId}",
            get(get_maintenance_card)
                .patch(update_maintenance_card)
                .delete(delete_maintenance_card),
        )
        .route(
            "/api/v1/users/{userId}/maintenance-cards/{cardId}/events",
            get(list_maintenance_events).post(create_maintenance_event),
        )
        .route(
            "/api/v1/users/{userId}/maintenance-cards/{cardId}/events/{eventId}",
            get(get_maintenance_event)
                .patch(update_maintenance_event)
                .delete(delete_maintenance_event),
        )
        .route(
            "/api/v1/users/{userId}/owned-rolling-stocks",
            get(list_owned_rolling_stocks).post(create_owned_rolling_stock),
        )
        .route(
            "/api/v1/users/{userId}/owned-rolling-stocks/{ownedRollingStockId}",
            get(get_owned_rolling_stock)
                .patch(update_owned_rolling_stock)
                .delete(delete_owned_rolling_stock),
        )
        .route(
            "/api/v1/users/{userId}/track-inventory",
            get(list_track_inventories).post(create_track_inventory),
        )
        .route(
            "/api/v1/users/{userId}/track-inventory/{trackInventoryId}",
            get(get_track_inventory)
                .patch(update_track_inventory)
                .delete(delete_track_inventory),
        )
        .route(
            "/api/v1/users/{userId}/track-inventory/{trackInventoryId}/items",
            get(list_track_items).post(create_track_item),
        )
        .route(
            "/api/v1/users/{userId}/track-inventory/{trackInventoryId}/items/{itemId}",
            get(get_track_item).patch(update_track_item).delete(delete_track_item),
        )
        .route(
            "/api/v1/users/{userId}/track-inventory/{trackInventoryId}/purchases",
            get(list_track_purchases).post(create_track_purchase),
        )
        .route(
            "/api/v1/users/{userId}/track-inventory/{trackInventoryId}/purchases/{purchaseId}",
            get(get_track_purchase)
                .patch(update_track_purchase)
                .delete(delete_track_purchase),
        )
        .route(
            "/api/v1/users/{userId}/formation-categories",
            get(list_formation_categories).post(create_formation_category),
        )
        .route(
            "/api/v1/users/{userId}/formation-categories/{categoryId}",
            get(get_formation_category)
                .patch(update_formation_category)
                .delete(delete_formation_category),
        )
        .route(
            "/api/v1/users/{userId}/train-formations",
            get(list_train_formations).post(create_train_formation),
        )
        .route(
            "/api/v1/users/{userId}/train-formations/{formationId}",
            get(get_train_formation)
                .patch(update_train_formation)
                .delete(delete_train_formation),
        )
        .route(
            "/api/v1/users/{userId}/train-formations/{formationId}/elements",
            get(list_formation_elements).post(create_formation_element),
        )
        .route(
            "/api/v1/users/{userId}/train-formations/{formationId}/elements/{elementId}",
            get(get_formation_element)
                .patch(update_formation_element)
                .delete(delete_formation_element),
        )
        .route(
            "/api/v1/users/{userId}/wishlists",
            get(list_wishlists).post(create_wishlist),
        )
        .route(
            "/api/v1/users/{userId}/wishlists/{wishlistId}",
            get(get_wishlist).patch(update_wishlist).delete(delete_wishlist),
        )
        .route(
            "/api/v1/users/{userId}/wishlists/{wishlistId}/items",
            get(list_wishlist_items).post(create_wishlist_item),
        )
        .route(
            "/api/v1/users/{userId}/wishlists/{wishlistId}/items/{itemId}",
            get(get_wishlist_item)
                .patch(update_wishlist_item)
                .delete(delete_wishlist_item),
        )
        .route(
            "/api/v1/users/{userId}/digital-rolling-stocks",
            get(list_digital_rolling_stocks).post(create_digital_rolling_stock),
        )
        .route(
            "/api/v1/users/{userId}/digital-rolling-stocks/{digitalRollingStockId}",
            get(get_digital_rolling_stock)
                .patch(update_digital_rolling_stock)
                .delete(delete_digital_rolling_stock),
        )
        .route(
            "/api/v1/track-products",
            get(list_track_products).post(create_track_product),
        )
        .route(
            "/api/v1/track-products/{manufacturerId}/{productCode}",
            get(get_track_product)
                .patch(update_track_product)
                .delete(delete_track_product),
        )
        .route("/api/v1/prototypes", get(list_prototypes).post(create_prototype))
        .route(
            "/api/v1/prototypes/{prototypeId}",
            get(get_prototype).patch(update_prototype).delete(delete_prototype),
        )
        .route("/api/v1/decoders", get(list_decoders).post(create_decoder))
        .route(
            "/api/v1/decoders/{manufacturerId}/{productCode}",
            get(get_decoder).patch(update_decoder).delete(delete_decoder),
        )
        .route("/api/v1/coupler-types", get(list_couplers).post(create_coupler))
        .route(
            "/api/v1/coupler-types/{manufacturerId}/{slug}",
            get(get_coupler).patch(update_coupler).delete(delete_coupler),
        )
        .route("/api/v1/sellers", get(list_sellers).post(create_seller))
        .route(
            "/api/v1/sellers/{sellerId}",
            get(get_seller).patch(update_seller).delete(delete_seller),
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pagination_is_bounded_by_repository() {
        assert_eq!(Pagination::default().limit, 20);
    }

    #[test]
    fn parent_identifier_overrides_untrusted_payload() {
        let id = Uuid::new_v4();
        let payload = inject_parent(serde_json::json!({"wishlistId": Uuid::new_v4()}), "wishlistId", id);
        assert_eq!(payload["wishlistId"], id.to_string());
    }
}
