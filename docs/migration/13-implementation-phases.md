[Back to Index](00-INDEX.md) | [Next Document →](#)

# Implementation Phases and Dependencies

---


### 14.1 Unit Tests

**Domain model tests** (in each module):

```rust
// crates/libs/catalog/src/collection_items/tests.rs
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_collection_item_validation() {
        let item = CollectionItem {
            model_condition: Some("INVALID".to_string()),
            ..Default::default()
        };
        let result = item.validate();
        assert!(result.is_err());
        assert!(result.unwrap_err().field_errors().contains_key("model_condition"));
    }

    #[test]
    fn test_purchase_condition_enum_parsing() {
        assert_eq!(
            serde_json::from_str::<PurchaseCondition>(r#""new""#).unwrap(),
            PurchaseCondition::New
        );
        assert_eq!(
            serde_json::from_str::<PurchaseCondition>(r#""pre-owned""#).unwrap(),
            PurchaseCondition::PreOwned
        );
    }

    #[test]
    fn test_maintenance_event_ordering() {
        let card = MaintenanceCard {
            events: vec![
                MaintenanceEvent { performed_date: "2024-01-15".into(), ..Default::default() },
                MaintenanceEvent { performed_date: "2024-01-10".into(), ..Default::default() },
            ],
            ..Default::default()
        };
        // Events should be sortable by date
        let sorted: Vec<_> = card.events.iter().sorted_by(|a, b| {
            a.performed_date.cmp(&b.performed_date)
        }).collect();
        assert_eq!(sorted[0].performed_date, "2024-01-10");
    }

    #[test]
    fn test_dcc_address_validation() {
        assert!(validate_dcc_address(1).is_ok());
        assert!(validate_dcc_address(10239).is_ok());
        assert!(validate_dcc_address(0).is_err());
        assert!(validate_dcc_address(10240).is_err());
    }

    #[test]
    fn test_trn_serialization() {
        let item = CollectionItem { id: uuid::Uuid::new_v4(), ..Default::default() };
        let json = serde_json::to_value(&item).unwrap();
        assert_eq!(json["id"], format!("trn:collection-item:{}", item.id));
    }

    #[test]
    fn test_money_serialization() {
        let money = Money { amount: 1950, currency: "EUR".to_string() };
        let json = serde_json::to_value(&money).unwrap();
        assert_eq!(json["amount"], 1950);
        assert_eq!(json["currency"], "EUR");
    }
}
```

### 14.2 Integration Tests

**Repository tests** (against real PostgreSQL):

```rust
// crates/libs/data/tests/collection_items_integration.rs
#[tokio::test]
async fn test_create_and_retrieve_collection_item() {
    let pool = setup_test_database().await;
    let user = create_test_user(&pool, "test@example.com").await;
    let collection = create_test_collection(&pool, &user.id, "My Collection").await;
    let railway_model = create_test_railway_model(&pool, "marklin", "39010").await;

    let item = CollectionItemRepository::create_collection_item(
        &pool,
        &user.id,
        &collection.id,
        CreateCollectionItemRequest {
            railway_model_id: "marklin:39010".into(),
            added_date: "2024-01-15".into(),
            ..Default::default()
        },
    )
    .await
    .unwrap();

    let retrieved = CollectionItemRepository::get_collection_item(
        &pool,
        &user.id,
        &item.id,
    )
    .await
    .unwrap();

    assert_eq!(retrieved.id, item.id);
    assert_eq!(retrieved.owner_id, user.id);
}

#[tokio::test]
async fn test_cross_user_isolation() {
    let pool = setup_test_database().await;
    let user1 = create_test_user(&pool, "user1@example.com").await;
    let user2 = create_test_user(&pool, "user2@example.com").await;
    
    let collection1 = create_test_collection(&pool, &user1.id, "Collection 1").await;
    let item1 = create_test_collection_item(&pool, &user1.id, &collection1.id).await;

    // User2 should NOT be able to access user1's item
    let result = CollectionItemRepository::get_collection_item(
        &pool,
        &user2.id,
        &item1.id,
    )
    .await;

    assert!(result.is_err());
}

#[tokio::test]
async fn test_foreign_key_referential_integrity() {
    let pool = setup_test_database().await;
    let user = create_test_user(&pool, "test@example.com").await;
    let collection = create_test_collection(&pool, &user.id, "My Collection").await;

    // Try to create collection_item with non-existent railway_model_id
    let result = CollectionItemRepository::create_collection_item(
        &pool,
        &user.id,
        &collection.id,
        CreateCollectionItemRequest {
            railway_model_id: "non_existent:0".into(),
            ..Default::default()
        },
    )
    .await;

    assert!(result.is_err());
    // Should fail with foreign key constraint error
}

#[tokio::test]
async fn test_owned_rolling_stock_inherited_ownership() {
    let pool = setup_test_database().await;
    let user = create_test_user(&pool, "test@example.com").await;
    let collection = create_test_collection(&pool, &user.id, "My Collection").await;
    let item = create_test_collection_item(&pool, &user.id, &collection.id).await;

    let owned_stock = OwnedRollingStockRepository::create_owned_rolling_stock(
        &pool,
        &user.id,
        &item.id,
        CreateOwnedRollingStockRequest {
            dcc_address: Some(42),
            ..Default::default()
        },
    )
    .await
    .unwrap();

    assert_eq!(owned_stock.owner_id, user.id);
}
```

### 14.3 API Tests (OpenAPI Compliance)

```rust
// crates/services/server/tests/api_integration.rs
#[tokio::test]
async fn test_get_manufacturers_no_auth() {
    let client = setup_test_client().await;
    let response = client.get("/api/v1/manufacturers").send().await.unwrap();
    
    assert_eq!(response.status(), StatusCode::OK);
    let body: Vec<ManufacturerResponse> = response.json().await.unwrap();
    assert!(!body.is_empty());
}

#[tokio::test]
async fn test_create_collection_requires_auth() {
    let client = setup_test_client().await;
    let response = client
        .post("/api/v1/users/00000000-0000-0000-0000-000000000000/collections")
        .json(&json!({"name": "My Collection"}))
        .send()
        .await
        .unwrap();
    
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn test_create_collection_with_auth() {
    let client = setup_test_client().await;
    let user = create_test_user(&client, "test@example.com").await;
    let token = login(&client, "test@example.com", "password").await;

    let response = client
        .post(format!("/api/v1/users/{}/collections", user.id))
        .bearer_auth(&token)
        .json(&json!({"name": "My Collection"}))
        .send()
        .await
        .unwrap();
    
    assert_eq!(response.status(), StatusCode::CREATED);
    let body: CollectionResponse = response.json().await.unwrap();
    assert_eq!(body.name, "My Collection");
    assert_eq!(body.owner_id, user.id);
}

#[tokio::test]
async fn test_cannot_access_other_users_collection() {
    let client = setup_test_client().await;
    let user1 = create_test_user(&client, "user1@example.com").await;
    let user2 = create_test_user(&client, "user2@example.com").await;
    
    let token1 = login(&client, "user1@example.com", "password").await;
    let token2 = login(&client, "user2@example.com", "password").await;

    let collection = create_collection(&client, &user1.id, &token1, "My Collection").await;

    // User2 tries to access user1's collection
    let response = client
        .get(format!("/api/v1/users/{}/collections/{}", user1.id, collection.id))
        .bearer_auth(&token2)
        .send()
        .await
        .unwrap();
    
    assert_eq!(response.status(), StatusCode::FORBIDDEN);
}
```

### 14.4 Import/Export Tests

```rust
// crates/services/server/tests/import_export.rs
#[tokio::test]
async fn test_import_valid_manifest() {
    let client = setup_test_client().await;
    let user = create_test_user(&client, "test@example.com").await;
    let token = login(&client, "test@example.com", "password").await;

    let manifest = load_test_manifest("valid_manifest.json");

    let response = client
        .post(format!("/api/v1/users/{}/import", user.id))
        .bearer_auth(&token)
        .json(&manifest)
        .send()
        .await
        .unwrap();
    
    assert_eq!(response.status(), StatusCode::OK);
    let result: ImportResult = response.json().await.unwrap();
    assert_eq!(result.entities_imported, 42);
}

#[tokio::test]
async fn test_import_invalid_manifest_schema() {
    let client = setup_test_client().await;
    let user = create_test_user(&client, "test@example.com").await;
    let token = login(&client, "test@example.com", "password").await;

    let manifest = json!({
        "data": {
            "collectionItems": [{
                "id": "not-a-uuid",  // Invalid
                "purchaseCondition": "INVALID_VALUE"  // Invalid enum
            }]
        }
    });

    let response = client
        .post(format!("/api/v1/users/{}/import", user.id))
        .bearer_auth(&token)
        .json(&manifest)
        .send()
        .await
        .unwrap();
    
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    let error: ErrorResponse = response.json().await.unwrap();
    assert!(error.detail.contains("validation failed"));
}

#[tokio::test]
async fn test_export_includes_all_user_data() {
    let client = setup_test_client().await;
    let user = create_test_user(&client, "test@example.com").await;
    let token = login(&client, "test@example.com", "password").await;

    // Create some user data
    let collection = create_collection(&client, &user.id, &token, "My Collection").await;
    let item = create_collection_item(&client, &user.id, &token, &collection.id).await;

    let response = client
        .get(format!("/api/v1/users/{}/export", user.id))
        .bearer_auth(&token)
        .send()
        .await
        .unwrap();
    
    assert_eq!(response.status(), StatusCode::OK);
    let manifest: ExportManifest = response.json().await.unwrap();
    assert!(manifest.data.collections.iter().any(|c| c.id == collection.id));
    assert!(manifest.data.collection_items.iter().any(|i| i.id == item.id));
}

#[tokio::test]
async fn test_import_export_roundtrip() {
    let client = setup_test_client().await;
    let user1 = create_test_user(&client, "user1@example.com").await;
    let token1 = login(&client, "user1@example.com", "password").await;

    // Create data for user1
    setup_comprehensive_user_data(&client, &user1.id, &token1).await;

    // Export user1's data
    let export = client
        .get(format!("/api/v1/users/{}/export", user1.id))
        .bearer_auth(&token1)
        .send()
        .await
        .unwrap()
        .json::<ExportManifest>()
        .await
        .unwrap();

    // Create new user2 and import user1's data
    let user2 = create_test_user(&client, "user2@example.com").await;
    let token2 = login(&client, "user2@example.com", "password").await;

    let import_response = client
        .post(format!("/api/v1/users/{}/import", user2.id))
        .bearer_auth(&token2)
        .json(&export)
        .send()
        .await
        .unwrap();

    assert_eq!(import_response.status(), StatusCode::OK);

    // Verify user2 now has the same data structure as user1
    // (but with different owner_id)
    let user2_export = client
        .get(format!("/api/v1/users/{}/export", user2.id))
        .bearer_auth(&token2)
        .send()
        .await
        .unwrap()
        .json::<ExportManifest>()
        .await
        .unwrap();

    assert_eq!(export.data.collections.len(), user2_export.data.collections.len());
    assert_eq!(export.data.collection_items.len(), user2_export.data.collection_items.len());
}
```


---

[Back to Index](00-INDEX.md)
