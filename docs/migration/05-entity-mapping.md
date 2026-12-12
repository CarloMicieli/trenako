[Back to Index](00-INDEX.md) | [Next Document →](#)

# Domain Entity Mapping

---


### 5.1 User Entity Definition

**New Entity**: `User` (Rusty Shed user account)

```rust
// File: crates/libs/catalog/src/users/user.rs (NEW)
#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct User {
    pub user_id: UserId,                    // UUID
    pub username: String,                   // Unique
    pub email: EmailAddress,                // Unique, validated
    pub password_hash: String,              // Argon2 hashed
    pub display_name: Option<String>,
    pub role: UserRole,                     // ADMIN | USER | VIEWER
    pub status: UserStatus,                 // ACTIVE | INACTIVE | SUSPENDED
    pub created_at: DateTime<Utc>,
    pub last_modified_at: Option<DateTime<Utc>>,
    pub version: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum UserRole {
    Admin,
    User,
    Viewer,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum UserStatus {
    Active,
    Inactive,
    Suspended,
}
```

**Database Table** (new):
```sql
CREATE TABLE public.users (
    user_id UUID PRIMARY KEY,
    username VARCHAR(255) UNIQUE NOT NULL,
    email VARCHAR(255) UNIQUE NOT NULL,
    password_hash VARCHAR(255) NOT NULL,
    display_name VARCHAR(255),
    role VARCHAR(50) NOT NULL DEFAULT 'USER',
    status VARCHAR(50) NOT NULL DEFAULT 'ACTIVE',
    created_at TIMESTAMPTZ NOT NULL,
    last_modified_at TIMESTAMPTZ,
    version INTEGER NOT NULL DEFAULT 1,
    CONSTRAINT chk_username_length CHECK (LENGTH(username) >= 3),
    CONSTRAINT chk_email_format CHECK (email ~ '^[^@]+@[^@]+\.[^@]+$')
);
CREATE UNIQUE INDEX idx_users_username ON public.users(username);
CREATE UNIQUE INDEX idx_users_email ON public.users(email);
```

### 5.2 Entity Ownership Classification

| Entity | Category | Ownership | User Isolation | Notes |
|--------|----------|-----------|-----------------|-------|
| **User** | System | Self | Full | Accounts |
| **Manufacturer** | Shared/Global | None | No | Catalog reference data |
| **RailwayCompany** | Shared/Global | None | No | Catalog reference data |
| **Railway** | Shared/Global | None | No | (Legacy, same as RailwayCompany) |
| **Scale** | Shared/Global | None | No | Catalog reference data |
| **RailwayModel** | Shared/Global | None | No | Product catalog (CatalogItem → RailwayModel rename) |
| **CatalogItem** | Shared/Global | None | No | (Legacy, same as RailwayModel) |
| **RollingStock** | Shared/Global | None | No | Catalog rolling stock specs |
| **Collection** | User-Owned | user_id | Full | User's collection grouping |
| **CollectionItem** | User-Owned | user_id (via Collection) | Full | Specific model in user's collection |
| **OwnedRollingStock** | User-Owned | user_id (via CollectionItem) | Full | Physical model with specific details |
| **Seller** | Mixed | user_id OR NULL | Conditional | Private (user_id) OR Shared (NULL) sellers |
| **MaintenanceCard** | User-Owned | user_id (via CollectionItem) | Full | Maintenance history |
| **MaintenanceEvent** | User-Owned | user_id (via MaintenanceCard) | Full | Individual maintenance record |
| **Prototype** | Mixed | user_id OR NULL | Conditional | Custom (user_id) OR Catalog (NULL) prototypes |
| **FormationCategory** | Mixed | user_id OR NULL | Conditional | Custom (isCustom=true, user_id) OR Shared (isCustom=false) |
| **TrainFormation** | User-Owned | user_id | Full | User's train compositions |
| **FormationElement** | User-Owned | user_id (via TrainFormation) | Full | Member of formation |
| **TrackProduct** | Shared/Global | None | No | Catalog track reference data |
| **TrackInventory** | User-Owned | user_id | Full | User's track collection |
| **TrackInventoryItem** | User-Owned | user_id (via TrackInventory) | Full | Quantity tracking |
| **TrackPurchase** | User-Owned | user_id (via TrackInventory) | Full | Purchase history |
| **Wishlist** | User-Owned | user_id | Full | User's shopping list |
| **WishlistItem** | User-Owned | user_id (via Wishlist) | Full | Individual wish |
| **Decoder** | Shared/Global | None | No | Catalog decoder reference data |
| **DigitalRollingStock** | User-Owned | user_id | Full | DCC roster entry |
| **CouplerType** | Shared/Global | None | No | Built-in coupler type reference |

### 5.3 Ownership Enforcement Strategy

#### 5.3.1 User Context Propagation

**Extract User from JWT** (new middleware):
```rust
// File: crates/services/server/src/auth/mod.rs (NEW)
pub struct AuthContext {
    pub user_id: UserId,
    pub user: User,
    pub roles: Vec<UserRole>,
}

// Axum extractor
#[async_trait]
impl<S> FromRequestParts<S> for AuthContext
where
    S: Send + Sync,
{
    type Rejection = AuthError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        // Extract Bearer token from Authorization header
        // Validate JWT signature and expiration
        // Load User from database
        // Return AuthContext
    }
}
```

**Handler Integration**:
```rust
// File: crates/services/server/src/users/collections/handlers/list_collections.rs
#[tracing::instrument(name = "list_collections", skip(app_state))]
pub async fn handle(
    State(app_state): State<AppState>,
    Path(user_id): Path<UserId>,
    auth: AuthContext,  // <-- NEW: Extractor provides authenticated user
    Query(params): Query<ListParams>,
) -> Result<Json<CollectionsList>, Box<ProblemDetail>> {
    // Verify user_id in path matches auth.user_id
    // Enforce: auth.user_id == user_id ALWAYS
    // Query only collections for auth.user_id
    // ...
}
```

**Ownership Verification Pattern** (applied throughout):
```rust
pub fn verify_ownership(resource_owner_id: UserId, auth_user_id: UserId) -> Result<(), AuthError> {
    if resource_owner_id != auth_user_id {
        return Err(AuthError::Forbidden("User does not own this resource".to_string()));
    }
    Ok(())
}
```

#### 5.3.2 Repository Layer Ownership

**Collection Repository** (example):
```rust
// File: crates/libs/data/src/collections/repository.rs (NEW)
#[async_trait]
pub trait CollectionsRepository {
    // ALL methods include user_id parameter for isolation
    async fn list_for_user(&self, user_id: &UserId, offset: i32, limit: i32) -> Result<Vec<Collection>>;
    async fn get_for_user(&self, user_id: &UserId, collection_id: &CollectionId) -> Result<Option<Collection>>;
    async fn save_for_user(&self, user_id: &UserId, collection: &Collection) -> Result<Collection>;
    async fn update_for_user(&self, user_id: &UserId, collection: &Collection) -> Result<Collection>;
    async fn delete_for_user(&self, user_id: &UserId, collection_id: &CollectionId) -> Result<()>;
}

// PostgreSQL implementation
impl CollectionsRepository for PgCollectionsRepository {
    async fn list_for_user(&self, user_id: &UserId, offset: i32, limit: i32) -> Result<Vec<Collection>> {
        // SQL QUERY:
        // SELECT * FROM collections 
        // WHERE owner_id = $1 
        // LIMIT $2 OFFSET $3
        // 
        // Key: WHERE clause enforces user ownership at SQL level
    }
}
```

#### 5.3.3 Foreign Key & Database Constraints

**Composite Foreign Key Pattern**:
```sql
-- Example: CollectionItem must belong to same user as parent Collection
CREATE TABLE public.collection_items (
    collection_item_id UUID PRIMARY KEY,
    owner_id UUID NOT NULL,
    collection_id UUID NOT NULL,
    railway_model_id VARCHAR(255) NOT NULL,
    added_date DATE NOT NULL,
    -- ... other fields
    FOREIGN KEY (owner_id) REFERENCES public.users(user_id) ON DELETE CASCADE,
    FOREIGN KEY (collection_id) REFERENCES public.collections(collection_id) ON DELETE CASCADE,
    FOREIGN KEY (railway_model_id) REFERENCES public.railway_models(railway_model_id) ON DELETE RESTRICT,
    CONSTRAINT chk_collection_item_ownership 
        CHECK (EXISTS(
            SELECT 1 FROM public.collections c 
            WHERE c.collection_id = collection_items.collection_id 
            AND c.owner_id = collection_items.owner_id
        ))
);
```

#### 5.3.4 Cross-User Reference Prevention

**Validation Rules**:
1. User cannot reference another user's private resources
2. User CAN reference shared catalog resources (manufacturers, railways, etc.)
3. User CAN reference shared seller/prototype data if `isPublic=true` or `isCustom=false`
4. All queries automatically filter by authenticated user_id

**Example: Creating OwnedRollingStock**:
```rust
// File: crates/libs/catalog/src/owned_rolling_stocks/commands/new_owned_rolling_stock.rs
pub async fn create_owned_rolling_stock(
    user_id: UserId,  // From auth context
    collection_item_id: CollectionItemId,
    request: OwnedRollingStockRequest,
    repositories: &Repositories,
) -> Result<OwnedRollingStock, Error> {
    // Step 1: Verify CollectionItem belongs to user
    let collection_item = repositories.collection_items
        .get_for_user(&user_id, &collection_item_id)
        .await?
        .ok_or(Error::NotFound)?;
    
    // Step 2: Verify RollingStock exists (shared catalog - no ownership check)
    let rolling_stock = repositories.rolling_stocks
        .get_by_id(&request.rolling_stock_id)
        .await?
        .ok_or(Error::NotFound)?;
    
    // Step 3: Create owned rolling stock (inherits user_id from parent)
    let owned_rs = OwnedRollingStock {
        id: OwnedRollingStockId::new(),
        owner_id: user_id,
        collection_item_id,
        rolling_stock_id: Some(rolling_stock.id),
        // ... other fields
    };
    
    repositories.owned_rolling_stocks.save(&owned_rs).await
}
```

### 5.4 Shared Catalog Data Strategy

**Shared Entities** (no ownership, globally readable):
- Manufacturer
- RailwayCompany
- Scale
- RailwayModel
- RollingStock
- TrackProduct
- Decoder
- CouplerType (built-in types)

**Admin-Only Modifications**:
- Creating/updating/deleting manufacturers, railways, scales requires ADMIN role
- API endpoints check `auth.role == UserRole::Admin`
- Database constraints NOT enforce this (application-level responsibility)

**Private Reference Catalogs** (owned but shareable):
- Seller (private unless marked public)
- Prototype (custom if isCustom=true)
- FormationCategory (custom if isCustom=true)

**Sharing Strategy** (future phase):
- Add `is_public: bool` column to Seller, Prototype, FormationCategory
- If is_public=true, any user can reference it
- If is_public=false, only owner can reference it
- Default: is_public=false for privacy

---


---

[Back to Index](00-INDEX.md)
