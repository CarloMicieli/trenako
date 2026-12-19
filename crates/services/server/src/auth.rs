use crate::state::AppState;
use axum::{
    Json, Router,
    extract::{FromRef, FromRequestParts, Path, State},
    http::{StatusCode, header::AUTHORIZATION, request::Parts},
    response::{IntoResponse, Response},
    routing::{delete, get, patch, post},
};
use bcrypt::verify;
use chrono::{Duration, Utc};
use jsonwebtoken::{Algorithm, DecodingKey, EncodingKey, Header, Validation, decode, encode};
use serde::{Deserialize, Serialize};
use sqlx::Row;
use users::{UserId, UserRole};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Claims {
    pub sub: String,
    pub email: String,
    pub role: String,
    pub is_admin: bool,
    pub iat: i64,
    pub exp: i64,
    pub token_type: String,
}

#[derive(Debug, Deserialize)]
pub struct LoginRequest {
    email: String,
    password: String,
}

#[derive(Debug, Deserialize)]
pub struct RegisterRequest {
    username: String,
    email: String,
    password: String,
    #[serde(rename = "firstName")]
    first_name: Option<String>,
    #[serde(rename = "lastName")]
    last_name: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct RefreshRequest {
    #[serde(rename = "refreshToken")]
    refresh_token: String,
}

#[derive(Debug, Serialize)]
pub struct AuthTokenResponse {
    #[serde(rename = "accessToken")]
    access_token: String,
    #[serde(rename = "refreshToken")]
    refresh_token: Option<String>,
    #[serde(rename = "tokenType")]
    token_type: &'static str,
    #[serde(rename = "expiresIn")]
    expires_in: i64,
}

#[derive(Debug, Clone)]
pub struct AuthContext {
    pub user_id: UserId,
    pub email: String,
    pub role: UserRole,
    pub is_admin: bool,
}

#[derive(Debug)]
pub enum AuthError {
    Unauthorized(&'static str),
    Forbidden,
}

impl IntoResponse for AuthError {
    fn into_response(self) -> Response {
        let (status, message) = match self {
            Self::Unauthorized(message) => (StatusCode::UNAUTHORIZED, message),
            Self::Forbidden => (StatusCode::FORBIDDEN, "User does not own this resource"),
        };
        (
            status,
            Json(serde_json::json!({
                "type": "about:blank",
                "title": message,
                "status": status.as_u16()
            })),
        )
            .into_response()
    }
}

fn encode_token(
    state: &AppState,
    user_id: Uuid,
    email: &str,
    role: &str,
    is_admin: bool,
    ttl_seconds: i64,
    token_type: &str,
) -> Result<String, jsonwebtoken::errors::Error> {
    let now = Utc::now();
    let claims = Claims {
        sub: user_id.to_string(),
        email: email.to_string(),
        role: role.to_string(),
        is_admin,
        iat: now.timestamp(),
        exp: (now + Duration::seconds(ttl_seconds)).timestamp(),
        token_type: token_type.to_string(),
    };
    encode(
        &Header::new(Algorithm::HS256),
        &claims,
        &EncodingKey::from_secret(state.jwt_secret.as_bytes()),
    )
}

async fn register(
    State(state): State<AppState>,
    Json(request): Json<RegisterRequest>,
) -> Result<(StatusCode, Json<serde_json::Value>), AuthError> {
    if request.username.trim().len() < 3 {
        return Err(AuthError::Unauthorized("Username must contain at least 3 characters"));
    }
    if request.password.len() < 8 {
        return Err(AuthError::Unauthorized("Password must contain at least 8 characters"));
    }

    let password_hash = bcrypt::hash(&request.password, bcrypt::DEFAULT_COST)
        .map_err(|_| AuthError::Unauthorized("Could not hash password"))?;

    let row = sqlx::query(
        r#"INSERT INTO public.users
           (username, email, password_hash, first_name, last_name)
           VALUES ($1, $2, $3, $4, $5)
           RETURNING id, username, email, role, status, is_admin"#,
    )
    .bind(request.username.trim())
    .bind(request.email.trim().to_lowercase())
    .bind(password_hash)
    .bind(request.first_name)
    .bind(request.last_name)
    .fetch_one(state.pg_pool.as_ref())
    .await
    .map_err(|_| AuthError::Unauthorized("Could not register user"))?;

    Ok((
        StatusCode::CREATED,
        Json(serde_json::json!({
            "id": row.try_get::<Uuid, _>("id").unwrap_or_default(),
            "username": row.try_get::<String, _>("username").unwrap_or_default(),
            "email": row.try_get::<String, _>("email").unwrap_or_default(),
            "role": row.try_get::<String, _>("role").unwrap_or_else(|_| "USER".to_string()),
            "status": row.try_get::<String, _>("status").unwrap_or_else(|_| "ACTIVE".to_string()),
            "isAdmin": row.try_get::<bool, _>("is_admin").unwrap_or(false)
        })),
    ))
}

async fn login(
    State(state): State<AppState>,
    Json(request): Json<LoginRequest>,
) -> Result<Json<AuthTokenResponse>, AuthError> {
    let row = sqlx::query(
        r#"SELECT id, email, password_hash, role, is_admin
           FROM public.users
           WHERE email = $1 AND is_active = TRUE AND status = 'ACTIVE'"#,
    )
    .bind(request.email.to_lowercase())
    .fetch_optional(state.pg_pool.as_ref())
    .await
    .map_err(|_| AuthError::Unauthorized("Authentication failed"))?
    .ok_or(AuthError::Unauthorized("Invalid credentials"))?;

    let password_hash: String = row
        .try_get("password_hash")
        .map_err(|_| AuthError::Unauthorized("Invalid credentials"))?;
    if !verify(&request.password, &password_hash).unwrap_or(false) {
        return Err(AuthError::Unauthorized("Invalid credentials"));
    }

    let user_id: Uuid = row
        .try_get("id")
        .map_err(|_| AuthError::Unauthorized("Invalid credentials"))?;
    let email: String = row
        .try_get("email")
        .map_err(|_| AuthError::Unauthorized("Invalid credentials"))?;
    let role: String = row
        .try_get("role")
        .map_err(|_| AuthError::Unauthorized("Invalid credentials"))?;
    let is_admin: bool = row
        .try_get("is_admin")
        .map_err(|_| AuthError::Unauthorized("Invalid credentials"))?;

    let access_token = encode_token(
        &state,
        user_id,
        &email,
        &role,
        is_admin,
        state.jwt_access_ttl_seconds,
        "access",
    )
    .map_err(|_| AuthError::Unauthorized("Could not create access token"))?;
    let refresh_token = encode_token(
        &state,
        user_id,
        &email,
        &role,
        is_admin,
        state.jwt_refresh_ttl_seconds,
        "refresh",
    )
    .map_err(|_| AuthError::Unauthorized("Could not create refresh token"))?;

    Ok(Json(AuthTokenResponse {
        access_token,
        refresh_token: Some(refresh_token),
        token_type: "Bearer",
        expires_in: state.jwt_access_ttl_seconds,
    }))
}

async fn refresh(
    State(state): State<AppState>,
    Json(request): Json<RefreshRequest>,
) -> Result<Json<AuthTokenResponse>, AuthError> {
    let mut validation = Validation::new(Algorithm::HS256);
    validation.validate_exp = true;
    let data = decode::<Claims>(
        &request.refresh_token,
        &DecodingKey::from_secret(state.jwt_secret.as_bytes()),
        &validation,
    )
    .map_err(|_| AuthError::Unauthorized("Invalid refresh token"))?;

    if data.claims.token_type != "refresh" {
        return Err(AuthError::Unauthorized("Invalid refresh token"));
    }
    let user_id = Uuid::parse_str(&data.claims.sub).map_err(|_| AuthError::Unauthorized("Invalid refresh token"))?;
    let access_token = encode_token(
        &state,
        user_id,
        &data.claims.email,
        &data.claims.role,
        data.claims.is_admin,
        state.jwt_access_ttl_seconds,
        "access",
    )
    .map_err(|_| AuthError::Unauthorized("Could not create access token"))?;

    Ok(Json(AuthTokenResponse {
        access_token,
        refresh_token: None,
        token_type: "Bearer",
        expires_in: state.jwt_access_ttl_seconds,
    }))
}

async fn logout() -> StatusCode {
    StatusCode::NO_CONTENT
}

async fn me(auth: AuthContext) -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "id": auth.user_id,
        "email": auth.email,
        "role": auth.role,
        "isAdmin": auth.is_admin
    }))
}

impl<S> FromRequestParts<S> for AuthContext
where
    S: Send + Sync,
    AppState: FromRef<S>,
{
    type Rejection = AuthError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        use axum::extract::FromRef;

        let app_state = AppState::from_ref(state);
        let authorization = parts
            .headers
            .get(AUTHORIZATION)
            .and_then(|value| value.to_str().ok())
            .ok_or(AuthError::Unauthorized("Missing bearer token"))?;
        let token = authorization
            .strip_prefix("Bearer ")
            .ok_or(AuthError::Unauthorized("Missing bearer token"))?;
        let mut validation = Validation::new(Algorithm::HS256);
        validation.validate_exp = true;
        let data = decode::<Claims>(
            token,
            &DecodingKey::from_secret(app_state.jwt_secret.as_bytes()),
            &validation,
        )
        .map_err(|_| AuthError::Unauthorized("Invalid access token"))?;
        if data.claims.token_type != "access" {
            return Err(AuthError::Unauthorized("Invalid access token"));
        }
        let user_id = Uuid::parse_str(&data.claims.sub).map_err(|_| AuthError::Unauthorized("Invalid access token"))?;
        let role = match data.claims.role.as_str() {
            "ADMIN" => UserRole::Admin,
            "VIEWER" => UserRole::Viewer,
            _ => UserRole::User,
        };
        Ok(Self {
            user_id: UserId::from_uuid(user_id),
            email: data.claims.email,
            role,
            is_admin: data.claims.is_admin,
        })
    }
}

pub fn verify_user_path(auth: &AuthContext, user_id: Uuid) -> Result<(), AuthError> {
    if auth.user_id.uuid() != user_id {
        return Err(AuthError::Forbidden);
    }
    Ok(())
}

#[derive(Debug, Deserialize)]
pub struct CreateCollectionRequest {
    name: String,
    description: Option<String>,
    #[serde(rename = "isDefault")]
    is_default: Option<bool>,
    #[serde(rename = "isPublic")]
    is_public: Option<bool>,
}

#[derive(Debug, Serialize)]
pub struct CollectionResponse {
    id: Uuid,
    name: String,
    description: Option<String>,
    #[serde(rename = "isDefault")]
    is_default: bool,
    #[serde(rename = "isPublic")]
    is_public: bool,
}

async fn list_collections(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(user_id): Path<Uuid>,
) -> Result<Json<Vec<CollectionResponse>>, AuthError> {
    verify_user_path(&auth, user_id)?;
    let rows = sqlx::query(
        r#"SELECT id, name, description, is_default, is_public
           FROM public.collections
           WHERE owner_id = $1
           ORDER BY created_at DESC"#,
    )
    .bind(user_id)
    .fetch_all(state.pg_pool.as_ref())
    .await
    .map_err(|_| AuthError::Unauthorized("Could not load collections"))?;

    let collections = rows
        .into_iter()
        .map(|row| CollectionResponse {
            id: row.try_get("id").unwrap_or_default(),
            name: row.try_get("name").unwrap_or_default(),
            description: row.try_get("description").ok(),
            is_default: row.try_get("is_default").unwrap_or(false),
            is_public: row.try_get("is_public").unwrap_or(false),
        })
        .collect();
    Ok(Json(collections))
}

async fn create_collection(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(user_id): Path<Uuid>,
    Json(request): Json<CreateCollectionRequest>,
) -> Result<(StatusCode, Json<CollectionResponse>), AuthError> {
    verify_user_path(&auth, user_id)?;
    if request.name.trim().is_empty() {
        return Err(AuthError::Unauthorized("Collection name is required"));
    }
    let row = sqlx::query(
        r#"INSERT INTO public.collections
           (owner_id, name, description, is_default, is_public)
           VALUES ($1, $2, $3, $4, $5)
           RETURNING id, name, description, is_default, is_public"#,
    )
    .bind(user_id)
    .bind(request.name.trim())
    .bind(request.description)
    .bind(request.is_default.unwrap_or(false))
    .bind(request.is_public.unwrap_or(false))
    .fetch_one(state.pg_pool.as_ref())
    .await
    .map_err(|_| AuthError::Unauthorized("Could not create collection"))?;

    Ok((
        StatusCode::CREATED,
        Json(CollectionResponse {
            id: row
                .try_get("id")
                .map_err(|_| AuthError::Unauthorized("Could not create collection"))?,
            name: row
                .try_get("name")
                .map_err(|_| AuthError::Unauthorized("Could not create collection"))?,
            description: row.try_get("description").ok(),
            is_default: row
                .try_get("is_default")
                .map_err(|_| AuthError::Unauthorized("Could not create collection"))?,
            is_public: row
                .try_get("is_public")
                .map_err(|_| AuthError::Unauthorized("Could not create collection"))?,
        }),
    ))
}

async fn get_collection(
    State(state): State<AppState>,
    auth: AuthContext,
    Path((user_id, collection_id)): Path<(Uuid, Uuid)>,
) -> Result<Json<CollectionResponse>, AuthError> {
    verify_user_path(&auth, user_id)?;
    let row = sqlx::query(
        r#"SELECT id, name, description, is_default, is_public
           FROM public.collections
           WHERE owner_id = $1 AND id = $2"#,
    )
    .bind(user_id)
    .bind(collection_id)
    .fetch_optional(state.pg_pool.as_ref())
    .await
    .map_err(|_| AuthError::Unauthorized("Could not load collection"))?
    .ok_or(AuthError::Unauthorized("Collection not found"))?;

    Ok(Json(CollectionResponse {
        id: row
            .try_get("id")
            .map_err(|_| AuthError::Unauthorized("Could not load collection"))?,
        name: row
            .try_get("name")
            .map_err(|_| AuthError::Unauthorized("Could not load collection"))?,
        description: row.try_get("description").ok(),
        is_default: row.try_get("is_default").unwrap_or(false),
        is_public: row.try_get("is_public").unwrap_or(false),
    }))
}

async fn update_collection(
    State(state): State<AppState>,
    auth: AuthContext,
    Path((user_id, collection_id)): Path<(Uuid, Uuid)>,
    Json(request): Json<CreateCollectionRequest>,
) -> Result<Json<CollectionResponse>, AuthError> {
    verify_user_path(&auth, user_id)?;
    if request.name.trim().is_empty() {
        return Err(AuthError::Unauthorized("Collection name is required"));
    }
    let row = sqlx::query(
        r#"UPDATE public.collections
           SET name = $3,
               description = $4,
               is_default = $5,
               is_public = $6,
               last_modified_at = CURRENT_TIMESTAMP,
               version = version + 1
           WHERE owner_id = $1 AND id = $2
           RETURNING id, name, description, is_default, is_public"#,
    )
    .bind(user_id)
    .bind(collection_id)
    .bind(request.name.trim())
    .bind(request.description)
    .bind(request.is_default.unwrap_or(false))
    .bind(request.is_public.unwrap_or(false))
    .fetch_optional(state.pg_pool.as_ref())
    .await
    .map_err(|_| AuthError::Unauthorized("Could not update collection"))?
    .ok_or(AuthError::Unauthorized("Collection not found"))?;

    Ok(Json(CollectionResponse {
        id: row
            .try_get("id")
            .map_err(|_| AuthError::Unauthorized("Could not update collection"))?,
        name: row
            .try_get("name")
            .map_err(|_| AuthError::Unauthorized("Could not update collection"))?,
        description: row.try_get("description").ok(),
        is_default: row.try_get("is_default").unwrap_or(false),
        is_public: row.try_get("is_public").unwrap_or(false),
    }))
}

async fn delete_collection(
    State(state): State<AppState>,
    auth: AuthContext,
    Path((user_id, collection_id)): Path<(Uuid, Uuid)>,
) -> Result<StatusCode, AuthError> {
    verify_user_path(&auth, user_id)?;
    let result = sqlx::query("DELETE FROM public.collections WHERE owner_id = $1 AND id = $2")
        .bind(user_id)
        .bind(collection_id)
        .execute(state.pg_pool.as_ref())
        .await
        .map_err(|_| AuthError::Unauthorized("Could not delete collection"))?;
    if result.rows_affected() == 0 {
        return Err(AuthError::Unauthorized("Collection not found"));
    }
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Debug, Deserialize)]
pub struct CollectionItemRequest {
    #[serde(rename = "railwayModelId")]
    railway_model_id: String,
    #[serde(rename = "addedDate")]
    added_date: Option<chrono::NaiveDate>,
    notes: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct CollectionItemResponse {
    id: Uuid,
    #[serde(rename = "railwayModelId")]
    railway_model_id: String,
    #[serde(rename = "addedDate")]
    added_date: chrono::NaiveDate,
    notes: Option<String>,
}

async fn list_collection_items(
    State(state): State<AppState>,
    auth: AuthContext,
    Path((user_id, collection_id)): Path<(Uuid, Uuid)>,
) -> Result<Json<Vec<CollectionItemResponse>>, AuthError> {
    verify_user_path(&auth, user_id)?;
    let rows = sqlx::query(
        r#"SELECT ci.id, ci.railway_model_id, ci.added_date, ci.notes
           FROM public.collection_items ci
           JOIN public.collections c ON c.id = ci.collection_id
           WHERE ci.owner_id = $1 AND ci.collection_id = $2 AND c.owner_id = $1
           ORDER BY ci.added_date DESC, ci.created_at DESC"#,
    )
    .bind(user_id)
    .bind(collection_id)
    .fetch_all(state.pg_pool.as_ref())
    .await
    .map_err(|_| AuthError::Unauthorized("Could not load collection items"))?;
    Ok(Json(
        rows.into_iter()
            .map(|row| CollectionItemResponse {
                id: row.try_get("id").unwrap_or_default(),
                railway_model_id: row.try_get("railway_model_id").unwrap_or_default(),
                added_date: row
                    .try_get("added_date")
                    .unwrap_or_else(|_| chrono::Utc::now().date_naive()),
                notes: row.try_get("notes").ok(),
            })
            .collect(),
    ))
}

async fn create_collection_item(
    State(state): State<AppState>,
    auth: AuthContext,
    Path((user_id, collection_id)): Path<(Uuid, Uuid)>,
    Json(request): Json<CollectionItemRequest>,
) -> Result<(StatusCode, Json<CollectionItemResponse>), AuthError> {
    verify_user_path(&auth, user_id)?;
    let row = sqlx::query(
        r#"INSERT INTO public.collection_items
           (owner_id, collection_id, railway_model_id, added_date, notes)
           SELECT $1, c.id, $3, COALESCE($4::date, CURRENT_DATE), $5
           FROM public.collections c
           WHERE c.id = $2 AND c.owner_id = $1
           RETURNING id, railway_model_id, added_date, notes"#,
    )
    .bind(user_id)
    .bind(collection_id)
    .bind(request.railway_model_id)
    .bind(request.added_date)
    .bind(request.notes)
    .fetch_optional(state.pg_pool.as_ref())
    .await
    .map_err(|_| AuthError::Unauthorized("Could not create collection item"))?
    .ok_or(AuthError::Unauthorized("Collection not found"))?;
    Ok((
        StatusCode::CREATED,
        Json(CollectionItemResponse {
            id: row
                .try_get("id")
                .map_err(|_| AuthError::Unauthorized("Could not create collection item"))?,
            railway_model_id: row
                .try_get("railway_model_id")
                .map_err(|_| AuthError::Unauthorized("Could not create collection item"))?,
            added_date: row
                .try_get("added_date")
                .map_err(|_| AuthError::Unauthorized("Could not create collection item"))?,
            notes: row.try_get("notes").ok(),
        }),
    ))
}

async fn delete_collection_item(
    State(state): State<AppState>,
    auth: AuthContext,
    Path((user_id, item_id)): Path<(Uuid, Uuid)>,
) -> Result<StatusCode, AuthError> {
    verify_user_path(&auth, user_id)?;
    let result = sqlx::query("DELETE FROM public.collection_items WHERE owner_id = $1 AND id = $2")
        .bind(user_id)
        .bind(item_id)
        .execute(state.pg_pool.as_ref())
        .await
        .map_err(|_| AuthError::Unauthorized("Could not delete collection item"))?;
    if result.rows_affected() == 0 {
        return Err(AuthError::Unauthorized("Collection item not found"));
    }
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Debug, Deserialize)]
pub struct ProposalRequest {
    #[serde(rename = "manufacturerId")]
    manufacturer_id: String,
    #[serde(rename = "productCode")]
    product_code: String,
    #[serde(rename = "railwayId")]
    railway_id: String,
    category: String,
    name: serde_json::Value,
    details: Option<serde_json::Value>,
    image: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct ProposalReviewRequest {
    status: String,
    #[serde(rename = "reviewFeedback")]
    review_feedback: Option<String>,
}

async fn create_proposal(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(user_id): Path<Uuid>,
    Json(request): Json<ProposalRequest>,
) -> Result<(StatusCode, Json<serde_json::Value>), AuthError> {
    verify_user_path(&auth, user_id)?;
    let row = sqlx::query(
        r#"INSERT INTO public.railway_model_proposals
           (proposer_id, manufacturer_id, product_code, railway_id, category, name, details, image)
           VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
           RETURNING id, status, created_at"#,
    )
    .bind(user_id)
    .bind(request.manufacturer_id)
    .bind(request.product_code)
    .bind(request.railway_id)
    .bind(request.category)
    .bind(request.name)
    .bind(request.details)
    .bind(request.image)
    .fetch_one(state.pg_pool.as_ref())
    .await
    .map_err(|_| AuthError::Unauthorized("Could not create proposal"))?;

    Ok((
        StatusCode::CREATED,
        Json(serde_json::json!({
            "id": row.try_get::<Uuid, _>("id").unwrap_or_default(),
            "status": row.try_get::<String, _>("status").unwrap_or_else(|_| "PENDING".to_string())
        })),
    ))
}

async fn list_user_proposals(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(user_id): Path<Uuid>,
) -> Result<Json<Vec<serde_json::Value>>, AuthError> {
    verify_user_path(&auth, user_id)?;
    let rows = sqlx::query(
        r#"SELECT id, status, review_feedback, created_at
           FROM public.railway_model_proposals
           WHERE proposer_id = $1 AND deleted_at IS NULL
           ORDER BY created_at DESC"#,
    )
    .bind(user_id)
    .fetch_all(state.pg_pool.as_ref())
    .await
    .map_err(|_| AuthError::Unauthorized("Could not load proposals"))?;

    Ok(Json(
        rows.into_iter()
            .map(|row| {
                serde_json::json!({
                    "id": row.try_get::<Uuid, _>("id").unwrap_or_default(),
                    "status": row.try_get::<String, _>("status").unwrap_or_else(|_| "PENDING".to_string()),
                    "reviewFeedback": row.try_get::<Option<String>, _>("review_feedback").ok().flatten()
                })
            })
            .collect(),
    ))
}

async fn list_pending_proposals(
    State(state): State<AppState>,
    auth: AuthContext,
) -> Result<Json<Vec<serde_json::Value>>, AuthError> {
    if !auth.is_admin {
        return Err(AuthError::Forbidden);
    }
    let rows = sqlx::query(
        r#"SELECT id, proposer_id, manufacturer_id, product_code, railway_id,
                  category, name, details, status, created_at
           FROM public.railway_model_proposals
           WHERE status = 'PENDING' AND deleted_at IS NULL
           ORDER BY created_at ASC"#,
    )
    .fetch_all(state.pg_pool.as_ref())
    .await
    .map_err(|_| AuthError::Unauthorized("Could not load proposals"))?;
    Ok(Json(
        rows.into_iter()
            .map(|row| {
                serde_json::json!({
                    "id": row.try_get::<Uuid, _>("id").unwrap_or_default(),
                    "proposerId": row.try_get::<Uuid, _>("proposer_id").unwrap_or_default(),
                    "manufacturerId": row.try_get::<String, _>("manufacturer_id").unwrap_or_default(),
                    "productCode": row.try_get::<String, _>("product_code").unwrap_or_default(),
                    "railwayId": row.try_get::<String, _>("railway_id").unwrap_or_default(),
                    "category": row.try_get::<String, _>("category").unwrap_or_default(),
                    "name": row.try_get::<serde_json::Value, _>("name").unwrap_or(serde_json::json!({}))
                })
            })
            .collect(),
    ))
}

async fn review_proposal(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(proposal_id): Path<Uuid>,
    Json(request): Json<ProposalReviewRequest>,
) -> Result<Json<serde_json::Value>, AuthError> {
    if !auth.is_admin {
        return Err(AuthError::Forbidden);
    }
    let status = request.status.to_uppercase();
    if status != "APPROVED" && status != "REJECTED" {
        return Err(AuthError::Unauthorized("Status must be APPROVED or REJECTED"));
    }

    let mut transaction = state
        .pg_pool
        .begin()
        .await
        .map_err(|_| AuthError::Unauthorized("Could not review proposal"))?;

    let proposal = sqlx::query(
        r#"UPDATE public.railway_model_proposals
           SET status = $2, reviewer_id = $3, review_feedback = $4,
               last_modified_at = CURRENT_TIMESTAMP, version = version + 1
           WHERE id = $1 AND status = 'PENDING'
           RETURNING manufacturer_id, product_code, railway_id, category, name, details, image"#,
    )
    .bind(proposal_id)
    .bind(status.clone())
    .bind(auth.user_id.uuid())
    .bind(request.review_feedback)
    .fetch_optional(&mut *transaction)
    .await
    .map_err(|_| AuthError::Unauthorized("Could not review proposal"))?
    .ok_or(AuthError::Unauthorized("Proposal not found or already reviewed"))?;

    if status == "APPROVED" {
        let item_number: String = proposal
            .try_get("product_code")
            .map_err(|_| AuthError::Unauthorized("Invalid proposal"))?;
        let manufacturer_id: String = proposal
            .try_get("manufacturer_id")
            .map_err(|_| AuthError::Unauthorized("Invalid proposal"))?;
        let category: String = proposal
            .try_get("category")
            .map_err(|_| AuthError::Unauthorized("Invalid proposal"))?;
        sqlx::query(
            r#"INSERT INTO public.catalog_items
               (catalog_item_id, manufacturer_id, item_number, scale_id, category,
                power_method, epoch, availability_status)
               VALUES ($1, $2, $3, 'h0', $4, 'DC', 'IV', 'AVAILABLE')
               ON CONFLICT (catalog_item_id) DO NOTHING"#,
        )
        .bind(format!("{manufacturer_id}_{item_number}_h0"))
        .bind(manufacturer_id)
        .bind(item_number)
        .bind(category)
        .execute(&mut *transaction)
        .await
        .map_err(|_| AuthError::Unauthorized("Could not create railway model"))?;
    }

    transaction
        .commit()
        .await
        .map_err(|_| AuthError::Unauthorized("Could not review proposal"))?;
    Ok(Json(serde_json::json!({
        "id": proposal_id,
        "status": status
    })))
}

async fn list_favorite_sellers(
    State(state): State<AppState>,
    auth: AuthContext,
    Path(user_id): Path<Uuid>,
) -> Result<Json<Vec<serde_json::Value>>, AuthError> {
    verify_user_path(&auth, user_id)?;
    let rows = sqlx::query(
        r#"SELECT s.id, s.name, s.slug, s.email, s.website
           FROM public.sellers s
           JOIN public.user_favorite_sellers f ON f.seller_id = s.id
           WHERE f.user_id = $1 AND s.deleted_at IS NULL
           ORDER BY s.name"#,
    )
    .bind(user_id)
    .fetch_all(state.pg_pool.as_ref())
    .await
    .map_err(|_| AuthError::Unauthorized("Could not load favorite sellers"))?;
    Ok(Json(
        rows.into_iter()
            .map(|row| {
                serde_json::json!({
                    "id": row.try_get::<Uuid, _>("id").unwrap_or_default(),
                    "name": row.try_get::<String, _>("name").unwrap_or_default(),
                    "slug": row.try_get::<String, _>("slug").unwrap_or_default(),
                    "email": row.try_get::<Option<String>, _>("email").ok().flatten(),
                    "website": row.try_get::<Option<String>, _>("website").ok().flatten()
                })
            })
            .collect(),
    ))
}

async fn add_favorite_seller(
    State(state): State<AppState>,
    auth: AuthContext,
    Path((user_id, seller_id)): Path<(Uuid, Uuid)>,
) -> Result<StatusCode, AuthError> {
    verify_user_path(&auth, user_id)?;
    let result = sqlx::query(
        r#"INSERT INTO public.user_favorite_sellers (user_id, seller_id)
           SELECT $1, id FROM public.sellers WHERE id = $2 AND deleted_at IS NULL
           ON CONFLICT (user_id, seller_id) DO NOTHING"#,
    )
    .bind(user_id)
    .bind(seller_id)
    .execute(state.pg_pool.as_ref())
    .await
    .map_err(|_| AuthError::Unauthorized("Could not favorite seller"))?;
    if result.rows_affected() == 0 {
        return Err(AuthError::Unauthorized("Seller not found"));
    }
    Ok(StatusCode::NO_CONTENT)
}

async fn remove_favorite_seller(
    State(state): State<AppState>,
    auth: AuthContext,
    Path((user_id, seller_id)): Path<(Uuid, Uuid)>,
) -> Result<StatusCode, AuthError> {
    verify_user_path(&auth, user_id)?;
    sqlx::query("DELETE FROM public.user_favorite_sellers WHERE user_id = $1 AND seller_id = $2")
        .bind(user_id)
        .bind(seller_id)
        .execute(state.pg_pool.as_ref())
        .await
        .map_err(|_| AuthError::Unauthorized("Could not unfavorite seller"))?;
    Ok(StatusCode::NO_CONTENT)
}

pub fn auth_router() -> Router<AppState> {
    Router::new()
        .route("/auth/register", post(register))
        .route("/auth/login", post(login))
        .route("/auth/refresh", post(refresh))
        .route("/auth/logout", post(logout))
        .route("/api/v1/users/me", get(me))
        .route(
            "/api/v1/users/{userId}/collections",
            get(list_collections).post(create_collection),
        )
        .route(
            "/api/v1/users/{userId}/collections/{collectionId}",
            get(get_collection).patch(update_collection).delete(delete_collection),
        )
        .route(
            "/api/v1/users/{userId}/collections/{collectionId}/items",
            get(list_collection_items).post(create_collection_item),
        )
        .route(
            "/api/v1/users/{userId}/collection-items/{itemId}",
            delete(delete_collection_item),
        )
        .route(
            "/api/v1/users/{userId}/railway-model-proposals",
            get(list_user_proposals).post(create_proposal),
        )
        .route("/api/v1/admin/railway-model-proposals", get(list_pending_proposals))
        .route(
            "/api/v1/admin/railway-model-proposals/{proposalId}",
            patch(review_proposal),
        )
        .route("/api/v1/users/{userId}/favorite-sellers", get(list_favorite_sellers))
        .route(
            "/api/v1/users/{userId}/favorite-sellers/{sellerId}",
            post(add_favorite_seller).delete(remove_favorite_seller),
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn auth_context(user_id: Uuid, is_admin: bool) -> AuthContext {
        AuthContext {
            user_id: UserId::from_uuid(user_id),
            email: "test@example.com".to_string(),
            role: if is_admin { UserRole::Admin } else { UserRole::User },
            is_admin,
        }
    }

    #[test]
    fn ownership_check_accepts_matching_user() {
        let user_id = Uuid::new_v4();
        assert!(verify_user_path(&auth_context(user_id, false), user_id).is_ok());
    }

    #[test]
    fn ownership_check_rejects_another_user() {
        let authenticated = Uuid::new_v4();
        let requested = Uuid::new_v4();
        assert!(matches!(
            verify_user_path(&auth_context(authenticated, false), requested),
            Err(AuthError::Forbidden)
        ));
    }
}
