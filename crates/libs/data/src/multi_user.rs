use serde_json::{Map, Value};
use sqlx::{AssertSqlSafe, PgPool, Row};
use thiserror::Error;
use uuid::Uuid;

#[derive(Debug, Error)]
pub enum RepositoryError {
    #[error("resource not found")]
    NotFound,
    #[error("invalid resource payload: {0}")]
    Invalid(&'static str),
    #[error("database operation failed")]
    Database(#[from] sqlx::Error),
}

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum ResourceKind {
    MaintenanceCard,
    MaintenanceEvent,
    OwnedRollingStock,
    TrackProduct,
    TrackInventory,
    TrackInventoryItem,
    TrackPurchase,
    Prototype,
    FormationCategory,
    TrainFormation,
    FormationElement,
    Wishlist,
    WishlistItem,
    Decoder,
    DigitalRollingStock,
    CouplerType,
    Seller,
}

#[derive(Clone, Copy)]
struct Column {
    name: &'static str,
    sql_type: &'static str,
    required: bool,
    default: Option<&'static str>,
}

const fn required(name: &'static str, sql_type: &'static str) -> Column {
    Column {
        name,
        sql_type,
        required: true,
        default: None,
    }
}

const fn optional(name: &'static str, sql_type: &'static str) -> Column {
    Column {
        name,
        sql_type,
        required: false,
        default: None,
    }
}

const fn with_default(name: &'static str, sql_type: &'static str, default: &'static str) -> Column {
    Column {
        name,
        sql_type,
        required: false,
        default: Some(default),
    }
}

impl ResourceKind {
    pub fn name(self) -> &'static str {
        match self {
            Self::MaintenanceCard => "maintenance card",
            Self::MaintenanceEvent => "maintenance event",
            Self::OwnedRollingStock => "owned rolling stock",
            Self::TrackProduct => "track product",
            Self::TrackInventory => "track inventory",
            Self::TrackInventoryItem => "track inventory item",
            Self::TrackPurchase => "track purchase",
            Self::Prototype => "prototype",
            Self::FormationCategory => "formation category",
            Self::TrainFormation => "train formation",
            Self::FormationElement => "formation element",
            Self::Wishlist => "wishlist",
            Self::WishlistItem => "wishlist item",
            Self::Decoder => "decoder",
            Self::DigitalRollingStock => "digital rolling stock",
            Self::CouplerType => "coupler type",
            Self::Seller => "seller",
        }
    }

    fn table(self) -> &'static str {
        match self {
            Self::MaintenanceCard => "maintenance_cards",
            Self::MaintenanceEvent => "maintenance_events",
            Self::OwnedRollingStock => "owned_rolling_stocks",
            Self::TrackProduct => "track_products",
            Self::TrackInventory => "track_inventories",
            Self::TrackInventoryItem => "track_inventory_items",
            Self::TrackPurchase => "track_purchases",
            Self::Prototype => "prototypes",
            Self::FormationCategory => "formation_categories",
            Self::TrainFormation => "train_formations",
            Self::FormationElement => "formation_elements",
            Self::Wishlist => "wishlists",
            Self::WishlistItem => "wishlist_items",
            Self::Decoder => "decoders",
            Self::DigitalRollingStock => "digital_rolling_stocks",
            Self::CouplerType => "coupler_types",
            Self::Seller => "sellers",
        }
    }

    pub fn is_owned(self) -> bool {
        matches!(
            self,
            Self::MaintenanceCard
                | Self::MaintenanceEvent
                | Self::OwnedRollingStock
                | Self::TrackInventory
                | Self::TrackInventoryItem
                | Self::TrackPurchase
                | Self::FormationCategory
                | Self::TrainFormation
                | Self::FormationElement
                | Self::Wishlist
                | Self::WishlistItem
                | Self::DigitalRollingStock
        )
    }

    pub fn has_uuid_key(self) -> bool {
        !matches!(self, Self::TrackProduct | Self::Decoder | Self::CouplerType)
    }

    fn soft_delete(self) -> bool {
        !self.is_owned()
    }

    fn key_columns(self) -> &'static [&'static str] {
        match self {
            Self::TrackProduct | Self::Decoder => &["manufacturer_id", "product_code"],
            Self::CouplerType => &["manufacturer_id", "slug"],
            _ => &["id"],
        }
    }

    fn columns(self) -> Vec<Column> {
        match self {
            Self::MaintenanceCard => vec![
                optional("collection_item_id", "uuid"),
                optional("owned_rolling_stock_id", "uuid"),
            ],
            Self::MaintenanceEvent => vec![
                required("maintenance_card_id", "uuid"),
                required("event_type", "text"),
                required("performed_date", "date"),
                optional("performed_by", "text"),
                optional("notes", "text"),
                optional("cost_amount", "bigint"),
                optional("cost_currency", "text"),
            ],
            Self::OwnedRollingStock => vec![
                required("collection_item_id", "uuid"),
                optional("rolling_stock_id", "uuid"),
                optional("notes", "text"),
                optional("dcc_address", "smallint"),
                optional("installed_decoder_id", "text"),
                optional("current_coupler_id", "text"),
            ],
            Self::TrackProduct => vec![
                required("manufacturer_id", "text"),
                required("product_code", "text"),
                required("name", "jsonb"),
                optional("description", "jsonb"),
                optional("details", "jsonb"),
                optional("image", "text"),
                optional("track_type", "text"),
                optional("length", "numeric"),
                optional("radius", "numeric"),
            ],
            Self::TrackInventory => vec![required("name", "text"), optional("description", "text")],
            Self::TrackInventoryItem => vec![
                required("track_inventory_id", "uuid"),
                optional("manufacturer_id", "text"),
                optional("product_code", "text"),
                with_default("quantity", "integer", "1"),
            ],
            Self::TrackPurchase => vec![
                required("track_inventory_id", "uuid"),
                required("purchase_date", "date"),
                optional("seller_id", "uuid"),
                optional("price_amount", "bigint"),
                optional("price_currency", "text"),
            ],
            Self::Prototype => vec![required("name", "jsonb"), optional("description", "jsonb")],
            Self::FormationCategory => vec![required("name", "text"), with_default("is_public", "boolean", "false")],
            Self::TrainFormation => vec![
                optional("formation_category_id", "uuid"),
                required("name", "text"),
                optional("description", "text"),
            ],
            Self::FormationElement => vec![
                required("train_formation_id", "uuid"),
                optional("prototype_id", "uuid"),
                optional("owned_rolling_stock_id", "uuid"),
                required("position_order", "integer"),
                optional("traction_override", "integer"),
            ],
            Self::Wishlist => vec![required("name", "text"), optional("description", "text")],
            Self::WishlistItem => vec![
                required("wishlist_id", "uuid"),
                optional("railway_model_id", "text"),
                with_default("status", "text", "'WANTED'"),
                with_default("priority", "text", "'NORMAL'"),
                optional("notes", "text"),
            ],
            Self::Decoder => vec![
                required("manufacturer_id", "text"),
                required("product_code", "text"),
                required("name", "text"),
                optional("protocol", "text"),
                optional("interface", "text"),
            ],
            Self::DigitalRollingStock => vec![
                optional("owned_rolling_stock_id", "uuid"),
                optional("decoder_manufacturer_id", "text"),
                optional("decoder_product_code", "text"),
                optional("dcc_address", "smallint"),
            ],
            Self::CouplerType => vec![
                required("manufacturer_id", "text"),
                required("slug", "text"),
                required("name", "text"),
            ],
            Self::Seller => vec![
                required("name", "text"),
                required("slug", "text"),
                optional("email", "text"),
                optional("website", "text"),
                with_default("is_active", "boolean", "true"),
            ],
        }
    }

    fn parent(self) -> Option<(&'static str, &'static str)> {
        match self {
            Self::MaintenanceEvent => Some(("maintenance_cards", "maintenance_card_id")),
            Self::TrackInventoryItem | Self::TrackPurchase => Some(("track_inventories", "track_inventory_id")),
            Self::FormationElement => Some(("train_formations", "train_formation_id")),
            Self::WishlistItem => Some(("wishlists", "wishlist_id")),
            _ => None,
        }
    }
}

#[derive(Debug, Clone)]
pub struct MultiUserRepository {
    pool: PgPool,
}

impl MultiUserRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn list(
        &self,
        kind: ResourceKind,
        owner_id: Option<Uuid>,
        offset: i64,
        limit: i64,
    ) -> Result<Vec<Value>, RepositoryError> {
        let mut predicate = if kind.soft_delete() {
            "t.deleted_at IS NULL".to_string()
        } else {
            "TRUE".to_string()
        };
        if let Some(owner_id) = owner_id {
            if kind == ResourceKind::FormationCategory {
                predicate.push_str(" AND (t.owner_id = $1 OR t.is_public = TRUE)");
            } else {
                predicate.push_str(" AND t.owner_id = $1");
            }
            let sql = format!(
                "SELECT to_jsonb(t) AS payload FROM public.{} t WHERE {} ORDER BY t.created_at DESC LIMIT $2 OFFSET $3",
                kind.table(),
                predicate
            );
            let rows = sqlx::query(AssertSqlSafe(sql))
                .bind(owner_id)
                .bind(limit.clamp(1, 100))
                .bind(offset.max(0))
                .fetch_all(&self.pool)
                .await?;
            return rows.into_iter().map(Self::row_json).collect();
        }
        let sql = format!(
            "SELECT to_jsonb(t) AS payload FROM public.{} t WHERE {} LIMIT $1 OFFSET $2",
            kind.table(),
            predicate
        );
        let rows = sqlx::query(AssertSqlSafe(sql))
            .bind(limit.clamp(1, 100))
            .bind(offset.max(0))
            .fetch_all(&self.pool)
            .await?;
        rows.into_iter().map(Self::row_json).collect()
    }

    pub async fn list_children(
        &self,
        kind: ResourceKind,
        owner_id: Uuid,
        parent_id: Uuid,
        offset: i64,
        limit: i64,
    ) -> Result<Vec<Value>, RepositoryError> {
        let (_, column) = kind.parent().ok_or(RepositoryError::NotFound)?;
        let sql = format!(
            "SELECT to_jsonb(t) AS payload FROM public.{} t WHERE t.owner_id = $1 AND t.{} = $2 ORDER BY t.created_at DESC LIMIT $3 OFFSET $4",
            kind.table(),
            column
        );
        let rows = sqlx::query(AssertSqlSafe(sql))
            .bind(owner_id)
            .bind(parent_id)
            .bind(limit.clamp(1, 100))
            .bind(offset.max(0))
            .fetch_all(&self.pool)
            .await?;
        rows.into_iter().map(Self::row_json).collect()
    }

    pub async fn get(
        &self,
        kind: ResourceKind,
        owner_id: Option<Uuid>,
        keys: &[String],
    ) -> Result<Value, RepositoryError> {
        let (predicate, binds) = key_predicate(kind, owner_id, keys, 0, kind == ResourceKind::FormationCategory)?;
        let sql = format!(
            "SELECT to_jsonb(t) AS payload FROM public.{} t WHERE {}{}",
            kind.table(),
            predicate,
            if kind.soft_delete() {
                " AND t.deleted_at IS NULL"
            } else {
                ""
            }
        );
        let mut query = sqlx::query(AssertSqlSafe(sql));
        for bind in binds {
            query = match bind {
                KeyValue::Uuid(value) => query.bind(value),
                KeyValue::Text(value) => query.bind(value),
            };
        }
        let row = query
            .fetch_optional(&self.pool)
            .await?
            .ok_or(RepositoryError::NotFound)?;
        Self::row_json(row)
    }

    pub async fn create(
        &self,
        kind: ResourceKind,
        owner_id: Option<Uuid>,
        payload: Value,
    ) -> Result<Value, RepositoryError> {
        let payload = normalize_payload(payload)?;
        validate_payload(kind, &payload)?;
        if kind.is_owned() != owner_id.is_some() {
            return Err(RepositoryError::Invalid("resource ownership is invalid"));
        }
        if let Some((table, column)) = kind.parent() {
            let parent_id = payload
                .get(column)
                .and_then(Value::as_str)
                .and_then(|value| Uuid::parse_str(value).ok())
                .ok_or(RepositoryError::Invalid("invalid parent identifier"))?;
            verify_parent(&self.pool, table, parent_id, owner_id.unwrap()).await?;
        }

        let mut columns = Vec::new();
        let mut values = Vec::new();
        if kind.is_owned() {
            columns.push("owner_id".to_string());
            values.push("$1".to_string());
        }
        if kind.has_uuid_key() {
            columns.push("id".to_string());
            values.push("gen_random_uuid()".to_string());
        }
        for column in kind.columns() {
            columns.push(column.name.to_string());
            let cast = format!(
                "CASE WHEN $1::jsonb ? '{0}' THEN ($1::jsonb->>'{0}')::{1} ELSE NULL END",
                column.name, column.sql_type
            );
            values.push(match column.default {
                Some(default) => format!("COALESCE({}, {})", cast, default),
                None => cast,
            });
        }
        let json_bind = if kind.is_owned() { "$2" } else { "$1" };
        let values = values
            .join(", ")
            .replace("$1::jsonb", format!("{json_bind}::jsonb").as_str());
        let sql = format!(
            "INSERT INTO public.{} ({}) VALUES ({}) RETURNING to_jsonb({}) AS payload",
            kind.table(),
            columns.join(", "),
            values,
            kind.table()
        );
        let mut query = sqlx::query(AssertSqlSafe(sql));
        if let Some(owner_id) = owner_id {
            query = query.bind(owner_id);
        }
        query = query.bind(payload);
        let row = query.fetch_one(&self.pool).await?;
        Self::row_json(row)
    }

    pub async fn update(
        &self,
        kind: ResourceKind,
        owner_id: Option<Uuid>,
        keys: &[String],
        payload: Value,
    ) -> Result<Value, RepositoryError> {
        let payload = normalize_payload(payload)?;
        let assignments = kind
            .columns()
            .iter()
            .map(|column| {
                format!(
                    "{} = CASE WHEN $1::jsonb ? '{}' THEN ($1::jsonb->>'{}')::{} ELSE {} END",
                    column.name, column.name, column.name, column.sql_type, column.name
                )
            })
            .chain(std::iter::once("last_modified_at = CURRENT_TIMESTAMP".to_string()))
            .chain(std::iter::once("version = version + 1".to_string()))
            .collect::<Vec<_>>()
            .join(", ");
        let (mut predicate, binds) = key_predicate(kind, owner_id, keys, 1, false)?;
        if kind.soft_delete() {
            predicate.push_str(" AND t.deleted_at IS NULL");
        }
        let sql = format!(
            "UPDATE public.{} t SET {} WHERE {} RETURNING to_jsonb(t) AS payload",
            kind.table(),
            assignments,
            predicate
        );
        let mut query = sqlx::query(AssertSqlSafe(sql)).bind(payload);
        for bind in binds {
            query = match bind {
                KeyValue::Uuid(value) => query.bind(value),
                KeyValue::Text(value) => query.bind(value),
            };
        }
        let row = query
            .fetch_optional(&self.pool)
            .await?
            .ok_or(RepositoryError::NotFound)?;
        Self::row_json(row)
    }

    pub async fn delete(
        &self,
        kind: ResourceKind,
        owner_id: Option<Uuid>,
        keys: &[String],
    ) -> Result<(), RepositoryError> {
        let (predicate, binds) = key_predicate(kind, owner_id, keys, 0, false)?;
        let sql = if kind.soft_delete() {
            format!(
                "UPDATE public.{} t SET deleted_at = COALESCE(deleted_at, CURRENT_TIMESTAMP), last_modified_at = CURRENT_TIMESTAMP, version = version + 1 WHERE {} AND t.deleted_at IS NULL",
                kind.table(),
                predicate
            )
        } else {
            format!("DELETE FROM public.{} t WHERE {}", kind.table(), predicate)
        };
        let mut query = sqlx::query(AssertSqlSafe(sql));
        for bind in binds {
            query = match bind {
                KeyValue::Uuid(value) => query.bind(value),
                KeyValue::Text(value) => query.bind(value),
            };
        }
        let result = query.execute(&self.pool).await?;
        if result.rows_affected() == 0 {
            return Err(RepositoryError::NotFound);
        }
        Ok(())
    }

    fn row_json(row: sqlx::postgres::PgRow) -> Result<Value, RepositoryError> {
        let payload: Value = row.try_get("payload")?;
        Ok(camel_case_payload(payload))
    }
}

enum KeyValue {
    Uuid(Uuid),
    Text(String),
}

fn key_predicate(
    kind: ResourceKind,
    owner_id: Option<Uuid>,
    keys: &[String],
    bind_start: usize,
    include_public: bool,
) -> Result<(String, Vec<KeyValue>), RepositoryError> {
    if keys.len() != kind.key_columns().len() {
        return Err(RepositoryError::Invalid("invalid resource identifier"));
    }
    let mut predicates = Vec::new();
    let mut binds = Vec::new();
    let mut bind_index = bind_start;
    if let Some(owner_id) = owner_id {
        bind_index += 1;
        if include_public {
            predicates.push(format!("(t.owner_id = ${bind_index} OR t.is_public = TRUE)"));
        } else {
            predicates.push(format!("t.owner_id = ${bind_index}"));
        }
        binds.push(KeyValue::Uuid(owner_id));
    }
    for (column, key) in kind.key_columns().iter().zip(keys) {
        bind_index += 1;
        predicates.push(format!("t.{} = ${}", column, bind_index));
        if kind.has_uuid_key() {
            binds.push(KeyValue::Uuid(
                Uuid::parse_str(key).map_err(|_| RepositoryError::Invalid("invalid UUID identifier"))?,
            ));
        } else {
            binds.push(KeyValue::Text(key.clone()));
        }
    }
    Ok((predicates.join(" AND "), binds))
}

fn validate_payload(kind: ResourceKind, payload: &Value) -> Result<(), RepositoryError> {
    let object = payload
        .as_object()
        .ok_or(RepositoryError::Invalid("body must be an object"))?;
    for column in kind.columns() {
        if column.required && !object.contains_key(column.name) {
            return Err(RepositoryError::Invalid("missing required field"));
        }
    }
    if kind == ResourceKind::MaintenanceCard
        && !object.contains_key("collection_item_id")
        && !object.contains_key("owned_rolling_stock_id")
    {
        return Err(RepositoryError::Invalid(
            "a collection item or owned rolling stock is required",
        ));
    }
    if let Some(value) = object.get("dcc_address").and_then(Value::as_i64)
        && !(1..=10_239).contains(&value)
    {
        return Err(RepositoryError::Invalid("DCC address is out of range"));
    }
    if let Some(value) = object.get("traction_override").and_then(Value::as_i64)
        && !(-1..=1).contains(&value)
    {
        return Err(RepositoryError::Invalid("traction override must be -1, 0, or 1"));
    }
    Ok(())
}

async fn verify_parent(pool: &PgPool, table: &str, id: Uuid, owner_id: Uuid) -> Result<(), RepositoryError> {
    let sql = format!(
        "SELECT EXISTS(SELECT 1 FROM public.{} WHERE id = $1 AND owner_id = $2)",
        table
    );
    let exists: bool = sqlx::query_scalar(AssertSqlSafe(sql))
        .bind(id)
        .bind(owner_id)
        .fetch_one(pool)
        .await?;
    if !exists {
        return Err(RepositoryError::NotFound);
    }
    Ok(())
}

fn normalize_payload(payload: Value) -> Result<Value, RepositoryError> {
    let object = payload
        .as_object()
        .ok_or(RepositoryError::Invalid("body must be an object"))?;
    let map = object
        .iter()
        .map(|(key, value)| (to_snake_case(key), value.clone()))
        .collect::<Map<String, Value>>();
    Ok(Value::Object(map))
}

fn camel_case_payload(payload: Value) -> Value {
    match payload {
        Value::Object(object) => Value::Object(
            object
                .into_iter()
                .map(|(key, value)| (to_camel_case(&key), camel_case_payload(value)))
                .collect(),
        ),
        Value::Array(values) => Value::Array(values.into_iter().map(camel_case_payload).collect()),
        value => value,
    }
}

fn to_snake_case(value: &str) -> String {
    let mut result = String::new();
    for (index, character) in value.chars().enumerate() {
        if character.is_uppercase() {
            if index > 0 {
                result.push('_');
            }
            result.push(character.to_ascii_lowercase());
        } else {
            result.push(character);
        }
    }
    result
}

fn to_camel_case(value: &str) -> String {
    let mut result = String::new();
    let mut uppercase = false;
    for character in value.chars() {
        if character == '_' {
            uppercase = true;
        } else if uppercase {
            result.push(character.to_ascii_uppercase());
            uppercase = false;
        } else {
            result.push(character);
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_between_api_and_database_keys() {
        assert_eq!(to_snake_case("ownedRollingStockId"), "owned_rolling_stock_id");
        assert_eq!(to_camel_case("owned_rolling_stock_id"), "ownedRollingStockId");
    }

    #[test]
    fn validates_maintenance_card_reference() {
        assert!(validate_payload(ResourceKind::MaintenanceCard, &serde_json::json!({})).is_err());
        assert!(
            validate_payload(
                ResourceKind::MaintenanceCard,
                &serde_json::json!({"ownedRollingStockId": Uuid::new_v4()})
            )
            .is_err()
        );
        assert!(
            validate_payload(
                ResourceKind::MaintenanceCard,
                &serde_json::json!({"owned_rolling_stock_id": Uuid::new_v4()})
            )
            .is_ok()
        );
    }

    #[test]
    fn validates_dcc_range() {
        assert!(
            validate_payload(
                ResourceKind::OwnedRollingStock,
                &serde_json::json!({"collection_item_id": Uuid::new_v4(), "dcc_address": 10240})
            )
            .is_err()
        );
    }
}
