#[allow(dead_code)]
mod common;

use common::database::start_postgres;
use common::seeding::{seed_catalog_items, seed_manufacturers, seed_railways, seed_scales};
use data::multi_user::{MultiUserRepository, RepositoryError, ResourceKind};
use reqwest::StatusCode;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

fn id(value: &Value) -> String {
    value["id"].as_str().expect("resource id").to_string()
}

async fn user(pool: &PgPool) -> Uuid {
    let user_id = Uuid::new_v4();
    sqlx::query("INSERT INTO users (id, username, email, password_hash) VALUES ($1, $2, $3, 'hash')")
        .bind(user_id)
        .bind(format!("user-{user_id}"))
        .bind(format!("{user_id}@example.test"))
        .execute(pool)
        .await
        .unwrap();
    user_id
}

#[tokio::test]
async fn migrated_resources_support_repository_crud_and_ownership() {
    let (container, port) = start_postgres().await;
    let database = common::database::Database::new(port);
    database.run_database_migrations().await;
    let pool = database.pg_pool();

    seed_manufacturers(&pool).await;
    seed_railways(&pool).await;
    seed_scales(&pool).await;
    seed_catalog_items(&pool).await;
    let owner_id = user(&pool).await;
    let repository = MultiUserRepository::new(pool.clone());

    let seller = repository
        .create(
            ResourceKind::Seller,
            None,
            json!({"name": "Local Shop", "slug": "local-shop"}),
        )
        .await
        .unwrap();
    let seller_id = id(&seller);
    let updated = repository
        .update(
            ResourceKind::Seller,
            None,
            std::slice::from_ref(&seller_id),
            json!({"name": "Renamed Shop"}),
        )
        .await
        .unwrap();
    assert_eq!(updated["name"], "Renamed Shop");
    repository
        .delete(ResourceKind::Seller, None, std::slice::from_ref(&seller_id))
        .await
        .unwrap();
    assert!(matches!(
        repository
            .get(ResourceKind::Seller, None, std::slice::from_ref(&seller_id))
            .await,
        Err(RepositoryError::NotFound)
    ));

    for (kind, payload, keys) in [
        (
            ResourceKind::TrackProduct,
            json!({"manufacturerId": "acme", "productCode": "R1", "name": {"en": "Straight"}}),
            vec!["acme".to_string(), "R1".to_string()],
        ),
        (
            ResourceKind::Decoder,
            json!({"manufacturerId": "acme", "productCode": "D1", "name": "Decoder"}),
            vec!["acme".to_string(), "D1".to_string()],
        ),
        (
            ResourceKind::CouplerType,
            json!({"manufacturerId": "acme", "slug": "nem", "name": "NEM"}),
            vec!["acme".to_string(), "nem".to_string()],
        ),
    ] {
        repository.create(kind, None, payload).await.unwrap();
        repository.get(kind, None, &keys).await.unwrap();
        repository.delete(kind, None, &keys).await.unwrap();
    }

    let prototype = repository
        .create(
            ResourceKind::Prototype,
            None,
            json!({"name": {"en": "Electric locomotive"}}),
        )
        .await
        .unwrap();
    let prototype_id = id(&prototype);

    let inventory = repository
        .create(
            ResourceKind::TrackInventory,
            Some(owner_id),
            json!({"name": "Main layout"}),
        )
        .await
        .unwrap();
    let inventory_id = id(&inventory);
    let track_item = repository
        .create(
            ResourceKind::TrackInventoryItem,
            Some(owner_id),
            json!({"trackInventoryId": inventory_id, "quantity": 4}),
        )
        .await
        .unwrap();
    let track_item_id = id(&track_item);
    repository
        .update(
            ResourceKind::TrackInventoryItem,
            Some(owner_id),
            &[track_item_id],
            json!({"quantity": 8}),
        )
        .await
        .unwrap();
    repository
        .create(
            ResourceKind::TrackPurchase,
            Some(owner_id),
            json!({"trackInventoryId": inventory_id, "purchaseDate": "2026-01-10"}),
        )
        .await
        .unwrap();

    let category = repository
        .create(
            ResourceKind::FormationCategory,
            Some(owner_id),
            json!({"name": "Freight", "isPublic": true}),
        )
        .await
        .unwrap();
    let formation = repository
        .create(
            ResourceKind::TrainFormation,
            Some(owner_id),
            json!({"name": "Night freight", "formationCategoryId": category["id"]}),
        )
        .await
        .unwrap();
    let formation_id = id(&formation);
    repository
        .create(
            ResourceKind::FormationElement,
            Some(owner_id),
            json!({
                "trainFormationId": formation_id,
                "prototypeId": prototype_id,
                "positionOrder": 0,
                "tractionOverride": 1
            }),
        )
        .await
        .unwrap();

    let collection_id = Uuid::new_v4();
    sqlx::query("INSERT INTO collections (id, owner_id, name) VALUES ($1, $2, 'Collection')")
        .bind(collection_id)
        .bind(owner_id)
        .execute(&pool)
        .await
        .unwrap();
    let collection_item_id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO collection_items (id, owner_id, collection_id, railway_model_id) VALUES ($1, $2, $3, 'acme-60011')",
    )
    .bind(collection_item_id)
    .bind(owner_id)
    .bind(collection_id)
    .execute(&pool)
    .await
    .unwrap();
    let owned = repository
        .create(
            ResourceKind::OwnedRollingStock,
            Some(owner_id),
            json!({"collectionItemId": collection_item_id, "dccAddress": 42}),
        )
        .await
        .unwrap();
    let owned_id = id(&owned);
    let card = repository
        .create(
            ResourceKind::MaintenanceCard,
            Some(owner_id),
            json!({"ownedRollingStockId": owned_id}),
        )
        .await
        .unwrap();
    let card_id = id(&card);
    repository
        .create(
            ResourceKind::MaintenanceEvent,
            Some(owner_id),
            json!({
                "maintenanceCardId": card_id,
                "eventType": "CLEANING",
                "performedDate": "2026-12-18",
                "costAmount": 1250,
                "costCurrency": "EUR"
            }),
        )
        .await
        .unwrap();
    repository
        .create(
            ResourceKind::DigitalRollingStock,
            Some(owner_id),
            json!({"ownedRollingStockId": owned_id, "dccAddress": 42}),
        )
        .await
        .unwrap();

    let wishlist = repository
        .create(
            ResourceKind::Wishlist,
            Some(owner_id),
            json!({"name": "Future purchases"}),
        )
        .await
        .unwrap();
    repository
        .create(
            ResourceKind::WishlistItem,
            Some(owner_id),
            json!({
                "wishlistId": wishlist["id"],
                "railwayModelId": "acme-60011",
                "status": "WANTED",
                "priority": "HIGH"
            }),
        )
        .await
        .unwrap();

    let other_owner = user(&pool).await;
    assert!(matches!(
        repository
            .get(ResourceKind::TrackInventory, Some(other_owner), &[inventory_id])
            .await,
        Err(RepositoryError::NotFound)
    ));

    drop(container);
}

#[tokio::test]
async fn owned_resource_routes_require_authentication() {
    let (container, postgres_port) = start_postgres().await;
    let service = common::spawn_app(postgres_port).await;
    service.run_database_migrations().await;
    let response = reqwest::Client::new()
        .post(service.endpoint("/api/v1/users/00000000-0000-0000-0000-000000000000/maintenance-cards"))
        .json(&json!({"ownedRollingStockId": Uuid::new_v4()}))
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    drop(container);
}

#[tokio::test]
async fn legacy_shared_catalog_delete_is_admin_only_and_soft() {
    let (container, postgres_port) = start_postgres().await;
    let service = common::spawn_app(postgres_port).await;
    service.run_database_migrations().await;
    seed_manufacturers(&service.database.pg_pool()).await;
    let client = reqwest::Client::new();
    client
        .post(service.endpoint("/auth/register"))
        .json(&json!({
            "username": "catalog-admin",
            "email": "admin@example.test",
            "password": "password123"
        }))
        .send()
        .await
        .unwrap();
    sqlx::query("UPDATE users SET role = 'ADMIN', is_admin = TRUE WHERE email = 'admin@example.test'")
        .execute(&service.database.pg_pool())
        .await
        .unwrap();
    let token = client
        .post(service.endpoint("/auth/login"))
        .json(&json!({"email": "admin@example.test", "password": "password123"}))
        .send()
        .await
        .unwrap()
        .json::<Value>()
        .await
        .unwrap()["accessToken"]
        .as_str()
        .unwrap()
        .to_string();

    let response = client
        .delete(service.endpoint("/api/manufacturers/acme"))
        .bearer_auth(token)
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::NO_CONTENT);
    assert_eq!(
        client
            .get(service.endpoint("/api/manufacturers/acme"))
            .send()
            .await
            .unwrap()
            .status(),
        StatusCode::NOT_FOUND
    );
    let deleted_at: Option<chrono::DateTime<chrono::Utc>> =
        sqlx::query_scalar("SELECT deleted_at FROM manufacturers WHERE manufacturer_id = 'acme'")
            .fetch_one(&service.database.pg_pool())
            .await
            .unwrap();
    assert!(deleted_at.is_some());
    drop(container);
}
