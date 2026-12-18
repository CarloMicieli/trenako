[Back to Index](00-INDEX.md) | [Next Document →](#)

# Authentication and Authorization Plan

---


### 10.1 Existing Architecture Review

**Existing module structure** (crates/libs/catalog/src/):
```
catalog/
  ├── manufacturers/
  │   ├── mod.rs
  │   ├── manufacturer.rs
  │   ├── manufacturer_id.rs
  │   └── errors.rs
  ├── railways/
  ├── scales/
  ├── catalog_items/
  ├── rolling_stocks/
  ├── errors.rs
  └── lib.rs
```

**Existing patterns:**
- Newtype wrappers for IDs (e.g., `pub struct ManufacturerId(String);`)
- Serialization via serde with custom serializers/deserializers
- Validation via `validator` crate with derive macros
- Errors via `thiserror`

### 10.2 New Module Organization

**Proposed structure after migration:**

```
crates/libs/
  catalog/
    src/
      manufacturers/
        mod.rs, manufacturer.rs, manufacturer_id.rs, errors.rs
      
      railway_companies/  (renamed from railways)
        mod.rs, railway_company.rs, railway_company_id.rs, errors.rs
      
      scales/
        mod.rs, scale.rs, scale_id.rs, errors.rs
      
      railway_models/  (renamed from catalog_items)
        mod.rs, railway_model.rs, railway_model_id.rs, errors.rs
      
      rolling_stocks/
        mod.rs, rolling_stock.rs, rolling_stock_id.rs, errors.rs
      
      collections/  (NEW)
        mod.rs, collection.rs, collection_id.rs, errors.rs
      
      collection_items/  (NEW)
        mod.rs, collection_item.rs, collection_item_id.rs, purchase.rs, errors.rs
      
      owned_rolling_stocks/  (NEW)
        mod.rs, owned_rolling_stock.rs, owned_rolling_stock_id.rs, errors.rs
      
      sellers/  (NEW)
        mod.rs, seller.rs, seller_id.rs, errors.rs
      
      maintenance_cards/  (NEW)
        mod.rs, maintenance_card.rs, maintenance_card_id.rs, errors.rs
      
      maintenance_events/  (NEW)
        mod.rs, maintenance_event.rs, maintenance_event_id.rs, errors.rs
      
      track_products/  (NEW)
        mod.rs, track_product.rs, track_product_id.rs, errors.rs
      
      track_inventory/  (NEW)
        mod.rs, track_inventory.rs, track_inventory_id.rs, errors.rs
      
      track_inventory_items/  (NEW)
        mod.rs, track_inventory_item.rs, errors.rs
      
      track_purchases/  (NEW)
        mod.rs, track_purchase.rs, track_purchase_id.rs, errors.rs
      
      prototypes/  (NEW)
        mod.rs, prototype.rs, prototype_id.rs, errors.rs
      
      formation_categories/  (NEW)
        mod.rs, formation_category.rs, formation_category_id.rs, errors.rs
      
      train_formations/  (NEW)
        mod.rs, train_formation.rs, train_formation_id.rs, errors.rs
      
      formation_elements/  (NEW)
        mod.rs, formation_element.rs, formation_element_id.rs, errors.rs
      
      wishlists/  (NEW)
        mod.rs, wishlist.rs, wishlist_id.rs, errors.rs
      
      wishlist_items/  (NEW)
        mod.rs, wishlist_item.rs, wishlist_item_id.rs, errors.rs
      
      decoders/  (NEW)
        mod.rs, decoder.rs, decoder_id.rs, errors.rs
      
      digital_rolling_stocks/  (NEW)
        mod.rs, digital_rolling_stock.rs, digital_rolling_stock_id.rs, errors.rs
      
      coupler_types/  (NEW)
        mod.rs, coupler_type.rs, coupler_type_id.rs, errors.rs
      
      trn/  (NEW)
        mod.rs, parsers.rs
      
      lib.rs
  
  common/
    src/
      metadata.rs  (ADAPT - add user tracking fields)
      money.rs  (ADAPT - ensure correct structure)
      address.rs  (REUSE)
      localized_text.rs  (REUSE)
      lib.rs
  
  users/  (NEW)
    src/
      user.rs
      user_id.rs
      errors.rs
      lib.rs
  
  data/
    src/
      manufacturers/
      railway_companies/
      collections/
      collection_items/
      owned_rolling_stocks/
      sellers/
      maintenance/
      track_inventory/
      train_formations/
      wishlists/
      digital_rolling_stocks/
      decoders/
      -- ... repository modules for all entities
      lib.rs

crates/services/
  server/
    src/
      app.rs  (ADAPT - add user routes, middleware)
      auth/  (NEW)
        mod.rs
        middleware.rs
        extractors.rs
      
      handlers/
        api/
          catalog/  (ADAPT - rename from catalog)
            manufacturers.rs
            railway_companies.rs
            scales.rs
            railway_models.rs
            rolling_stocks.rs
            decoders.rs
            coupler_types.rs
            track_products.rs
          
          users/  (NEW)
            mod.rs
            collections.rs
            collection_items.rs
            owned_rolling_stocks.rs
            sellers.rs
            maintenance.rs
            track_inventory.rs
            train_formations.rs
            wishlists.rs
            digital_rolling_stocks.rs
            prototypes.rs
            formation_categories.rs
          
          auth/  (NEW)
            mod.rs
            login.rs
            logout.rs
            refresh.rs
        
        health.rs  (REUSE)
      
      dto/  (NEW / EXPAND)
        requests/
        responses/
        conversions.rs
      
      errors.rs  (ADAPT)
      middleware/  (ADAPT)
      lib.rs
```

### 10.3 Key Types to Create/Adapt

**New struct: User**
```rust
// crates/libs/users/src/user.rs
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    pub id: UserId,
    pub username: String,
    pub email: String,
    pub password_hash: String,  // bcrypt hash, never serialized
    pub first_name: Option<String>,
    pub last_name: Option<String>,
    pub country_code: Option<String>,
    pub language_preference: String,  // "en", "de", "it", "fr", "es"
    pub is_active: bool,
    pub metadata: Metadata,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct UserId(Uuid);
```

**New struct: AuthContext (for route handlers)**
```rust
// crates/services/server/src/auth/extractors.rs
pub struct AuthContext {
    pub user: User,
}

#[async_trait]
impl<S> FromRequestParts<S> for AuthContext
where
    S: Send + Sync,
{
    type Rejection = Error;

    async fn from_request_parts(
        parts: &mut RequestParts<S>,
        state: &S,
    ) -> Result<Self, Self::Rejection> {
        // Extract JWT from Authorization header
        // Validate signature
        // Load User from database
        // Return AuthContext { user }
    }
}
```

**Adapt: Metadata**
```rust
// crates/libs/common/src/metadata.rs
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Metadata {
    pub created_at: DateTime<Utc>,
    pub last_modified_at: DateTime<Utc>,
    pub version: i32,
    pub created_by_user_id: Option<UserId>,  // NEW
    pub last_modified_by_user_id: Option<UserId>,  // NEW
}
```

## 11. Authentication and Authorization Plan

### 11.1 JWT-Based Authentication

**Proposed implementation:**
- Use `jsonwebtoken` crate for JWT handling
- Issue JWT token on login with user_id claim
- Validate JWT signature and extract user_id
- Load User from database using user_id from token
- Attach User to Axum request via `AuthContext` extractor

**JWT token structure:**
```json
{
  "sub": "user_id_uuid_here",
  "email": "user@example.com",
  "username": "username",
  "iat": 1234567890,
  "exp": 1234571490
}
```

**Token management:**
- Access token TTL: 1 hour
- Refresh token TTL: 7 days
- Endpoints: POST /auth/login, POST /auth/refresh-token, POST /auth/logout

### 11.2 Authorization Model

**Rules:**
1. **Shared catalog** (Manufacturer, RailwayCompany, Scale, RailwayModel, RollingStock, Decoder, TrackProduct, CouplerType):
   - Readable by all (authenticated or public)
   - Writable by admin only (not in scope for this phase)

2. **User-owned resources** (Collection, CollectionItem, OwnedRollingStock, Seller, MaintenanceCard, TrackInventory, TrainFormation, Wishlist, DigitalRollingStock):
   - Readable/writable by owner only
   - Ownership check: Extract user_id from JWT, compare with resource owner_id
   - If mismatch, return 403 Forbidden

3. **Conditional resources** (Prototype, FormationCategory):
   - If is_public=true: Readable by all
   - If is_public=false: Readable/writable by owner only

### 11.3 Ownership Check Implementation

**Repository pattern for ownership enforcement:**

```rust
// crates/libs/data/src/collection_items/repository.rs
#[async_trait]
pub trait CollectionItemRepository {
    // BEFORE: get_collection_item(id: CollectionItemId)
    // AFTER: Include user_id parameter
    async fn get_collection_item(
        &self,
        user_id: &UserId,
        collection_item_id: &CollectionItemId,
    ) -> Result<CollectionItem>;
    
    async fn list_collection_items(
        &self,
        user_id: &UserId,
        collection_id: &CollectionId,
    ) -> Result<Vec<CollectionItem>>;
    
    async fn create_collection_item(
        &self,
        user_id: &UserId,
        collection_id: &CollectionId,
        item: CreateCollectionItemRequest,
    ) -> Result<CollectionItem>;
    
    // SQL queries include WHERE owner_id = $X AND ...
}
```

**SQL query pattern:**
```sql
SELECT * FROM collection_items
WHERE owner_id = $1 AND collection_id = $2 AND id = $3;
```

---


---

[Back to Index](00-INDEX.md)
