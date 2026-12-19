use common::unit_of_work::postgres::PgDatabase;
use configuration::Settings;
use sqlx::PgPool;
use std::sync::Arc;

#[derive(Debug, Clone)]
pub struct AppState {
    pub pg_pool: Arc<PgPool>,
    pub jwt_secret: Arc<str>,
    pub jwt_access_ttl_seconds: i64,
    pub jwt_refresh_ttl_seconds: i64,
}

impl AppState {
    pub fn from_settings(settings: &Settings) -> Self {
        let pg_pool = Arc::new(settings.database.get_connection_pool());
        let jwt_secret =
            std::env::var("JWT_SECRET").unwrap_or_else(|_| "trenako-development-secret-change-me".to_string());
        let jwt_access_ttl_seconds = std::env::var("JWT_ACCESS_TTL_SECONDS")
            .ok()
            .and_then(|value| value.parse().ok())
            .unwrap_or(3600);
        let jwt_refresh_ttl_seconds = std::env::var("JWT_REFRESH_TTL_SECONDS")
            .ok()
            .and_then(|value| value.parse().ok())
            .unwrap_or(604800);
        AppState {
            pg_pool,
            jwt_secret: Arc::from(jwt_secret),
            jwt_access_ttl_seconds,
            jwt_refresh_ttl_seconds,
        }
    }

    pub fn get_database(&self) -> PgDatabase<'_> {
        PgDatabase::new(&self.pg_pool)
    }
}
