[Back to Index](00-INDEX.md) | [Next Document →](#)

# Rust Implementation Plan

---


### 9.1 Existing API Structure

**Current endpoints** (from openapi/openapi.yaml):
- GET /manufacturers
- GET /manufacturers/{id}
- GET /railways
- GET /railways/{id}
- GET /scales
- GET /scales/{id}
- GET /catalog
- GET /catalog/{id}
- GET /rolling-stocks (tentative)

**Current conventions:**
- Base path: `/` (no /api prefix)
- Pagination: Query parameters (page, size) if implemented
- Error responses: RFC 7807 Problem Details format
- No authentication required (single-user)

### 9.2 Target API Structure

**New structure with multi-user support:**

```
/api/v1/

  SHARED CATALOG (Global, read-only for users, admin-modifiable):
  - GET /manufacturers
  - GET /manufacturers/{manufacturerId}
  - GET /railway-companies
  - GET /railway-companies/{railwayCompanyId}
  - GET /scales
  - GET /scales/{scaleId}
  - GET /railway-models
  - GET /railway-models/{manufacturerId}/{productCode}
  - GET /rolling-stocks
  - GET /rolling-stocks/{rollingStockId}
  - GET /decoders
  - GET /decoders/{manufacturerId}/{productCode}
  - GET /coupler-types
  - GET /coupler-types/{manufacturerId}/{slug}
  - GET /track-products
  - GET /track-products/{manufacturerId}/{productCode}

  USER-OWNED RESOURCES (Require authentication, owned by user):
  
  Collections & Inventory:
  - GET /users/{userId}/collections
  - POST /users/{userId}/collections
  - GET /users/{userId}/collections/{collectionId}
  - PATCH /users/{userId}/collections/{collectionId}
  - DELETE /users/{userId}/collections/{collectionId}
  - GET /users/{userId}/collections/{collectionId}/items
  - POST /users/{userId}/collections/{collectionId}/items
  - GET /users/{userId}/collections/{collectionId}/items/{itemId}
  - PATCH /users/{userId}/collections/{collectionId}/items/{itemId}
  - DELETE /users/{userId}/collections/{collectionId}/items/{itemId}
  
  Owned Rolling Stocks:
  - GET /users/{userId}/owned-rolling-stocks
  - GET /users/{userId}/owned-rolling-stocks/{ownedRollingStockId}
  - PATCH /users/{userId}/owned-rolling-stocks/{ownedRollingStockId}
  
  Sellers:
  - GET /users/{userId}/sellers
  - POST /users/{userId}/sellers
  - GET /users/{userId}/sellers/{sellerId}
  - PATCH /users/{userId}/sellers/{sellerId}
  - DELETE /users/{userId}/sellers/{sellerId}
  
  Maintenance:
  - GET /users/{userId}/maintenance-cards
  - GET /users/{userId}/maintenance-cards/{cardId}
  - GET /users/{userId}/maintenance-cards/{cardId}/events
  - POST /users/{userId}/maintenance-cards/{cardId}/events
  - PATCH /users/{userId}/maintenance-cards/{cardId}/events/{eventId}
  - DELETE /users/{userId}/maintenance-cards/{cardId}/events/{eventId}
  
  Track Inventory:
  - GET /users/{userId}/track-inventory
  - POST /users/{userId}/track-inventory
  - GET /users/{userId}/track-inventory/{trackInventoryId}
  - PATCH /users/{userId}/track-inventory/{trackInventoryId}
  - DELETE /users/{userId}/track-inventory/{trackInventoryId}
  - GET /users/{userId}/track-inventory/{trackInventoryId}/items
  - POST /users/{userId}/track-inventory/{trackInventoryId}/items
  - DELETE /users/{userId}/track-inventory/{trackInventoryId}/items/{itemId}
  - GET /users/{userId}/track-inventory/{trackInventoryId}/purchases
  - POST /users/{userId}/track-inventory/{trackInventoryId}/purchases
  - DELETE /users/{userId}/track-inventory/{trackInventoryId}/purchases/{purchaseId}
  
  Train Formations:
  - GET /users/{userId}/train-formations
  - POST /users/{userId}/train-formations
  - GET /users/{userId}/train-formations/{formationId}
  - PATCH /users/{userId}/train-formations/{formationId}
  - DELETE /users/{userId}/train-formations/{formationId}
  - GET /users/{userId}/train-formations/{formationId}/elements
  - POST /users/{userId}/train-formations/{formationId}/elements
  - PATCH /users/{userId}/train-formations/{formationId}/elements/{elementId}
  - DELETE /users/{userId}/train-formations/{formationId}/elements/{elementId}
  
  Wishlists:
  - GET /users/{userId}/wishlists
  - POST /users/{userId}/wishlists
  - GET /users/{userId}/wishlists/{wishlistId}
  - PATCH /users/{userId}/wishlists/{wishlistId}
  - DELETE /users/{userId}/wishlists/{wishlistId}
  - GET /users/{userId}/wishlists/{wishlistId}/items
  - POST /users/{userId}/wishlists/{wishlistId}/items
  - PATCH /users/{userId}/wishlists/{wishlistId}/items/{itemId}
  - DELETE /users/{userId}/wishlists/{wishlistId}/items/{itemId}
  
  Digital Rolling Stocks:
  - GET /users/{userId}/digital-rolling-stocks
  - POST /users/{userId}/digital-rolling-stocks
  - GET /users/{userId}/digital-rolling-stocks/{drsId}
  - PATCH /users/{userId}/digital-rolling-stocks/{drsId}
  - DELETE /users/{userId}/digital-rolling-stocks/{drsId}
  
  Prototypes & Formations (May be shared; clarify ownership):
  - GET /users/{userId}/prototypes
  - POST /users/{userId}/prototypes
  - GET /users/{userId}/prototypes/{prototypeId}
  - PATCH /users/{userId}/prototypes/{prototypeId}
  - DELETE /users/{userId}/prototypes/{prototypeId}
  - GET /users/{userId}/formation-categories
  - POST /users/{userId}/formation-categories
  - GET /users/{userId}/formation-categories/{categoryId}
  - PATCH /users/{userId}/formation-categories/{categoryId}
  - DELETE /users/{userId}/formation-categories/{categoryId}
  
  User Management:
  - POST /auth/login
  - POST /auth/logout
  - POST /auth/refresh-token
  - GET /users/me (or /users/current)
  - GET /users/{userId}
  - PATCH /users/{userId}
  
  Import/Export:
  - POST /users/{userId}/import (Import Rusty Shed manifest)
  - GET /users/{userId}/export (Export user data as manifest)
```

### 9.3 Ownership Enforcement in Routes

**Pattern for user-owned resources:**

```rust
// Axum handler example
async fn get_collection_items(
    Path((user_id, collection_id)): Path<(UserId, CollectionId)>,
    AuthContext { user }: AuthContext,  // Extracted from JWT
    State(db): State<PgPool>,
) -> Result<Json<Vec<CollectionItemResponse>>> {
    // CRITICAL: Verify that the user_id in path matches authenticated user
    if user.id != user_id {
        return Err(Error::Unauthorized(
            "Cannot access another user's data".to_string()
        ));
    }
    
    // Repository method includes user_id in WHERE clause
    let items = db.list_collection_items(&user_id, &collection_id).await?;
    Ok(Json(items.into_iter().map(|item| item.into()).collect()))
}
```

---


---

[Back to Index](00-INDEX.md)
