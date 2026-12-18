# Trenako Multi-User Manifest Schema Migration Plan

> **📌 NOTE**: This document has been split into 16 focused documents for easier review.  
> **👉 [See the split documents here](00-INDEX.md)** or start with [README.md](README.md)
> 
> This monolithic version is preserved for reference and offline reading.

## 1. Executive Summary

This document describes the comprehensive migration plan for Trenako to support the Rusty Shed Import Manifest schema (`manifest_schema.json v1.0`), transforming it from a single-user application to a multi-user, multi-tenant system while aligning its domain model, database schema, REST API, and OpenAPI specification with the target schema.

### Key Findings

- **Current State**: Trenako is a single-user application focused on catalog management (manufacturers, railways, scales, catalog items, rolling stocks)
- **Target State**: Multi-user application supporting complete railway model collection management with collections, wishlists, maintenance tracking, track inventory, train formations, and digital decoder management
- **Scope**: 20+ new entities, 15+ modified entities, 7+ database migration modifications, complete OpenAPI redesign, multi-user ownership and isolation throughout

### Critical Architectural Changes

1. **User System**: Introduce users, authentication, and authorization (Phase 2)
2. **Ownership Model**: All user-generated content becomes user-owned; catalog data remains shared
3. **TRN Identifiers**: Adopt TRN (Traceable Resource Number) naming convention across all APIs
4. **Database Evolution**: Extend existing tables with user ownership; create new user-owned entity tables
5. **API Restructuring**: Transition from single-user to multi-user REST endpoints with ownership enforcement

---

## 2. Repository Architecture Assessment

### 2.1 Existing Architecture Overview

**Repository Location**: `/workspaces/trenako/copilot-worktrees/trenako/scaling-doodle`

**Rust Version**: 1.100.0 (Edition 2024)  
**Key Framework**: Axum 0.8.9  
**Database**: PostgreSQL with sqlx 0.9.1  
**Package Manager**: Cargo with workspace

### 2.2 Crate Structure

```
crates/
├── libs/
│   ├── catalog/        # Domain models (manufacturers, railways, scales, catalog_items)
│   ├── common/         # Shared types (Address, LocalizedText, Metadata, Contacts)
│   ├── configuration/  # Settings and configuration loading
│   └── data/           # Repository layer with SQLx queries
├── services/
│   └── server/         # Axum HTTP API server
└── tools/
    └── cli/            # CLI tools and import/export
```

### 2.3 Existing Database Schema

**Tables** (5 total):
- `manufacturers` - Catalog entries
- `railways` - Railway companies
- `scales` - Model scales
- `catalog_items` - Products
- `rolling_stocks` - Individual rolling stock variants

**Enums**: 20+ PostgreSQL enums defined (manufacturer_kind, railway_status, power_method, etc.)

**Current Constraints**:
- NO user/owner columns
- NO multi-tenancy support
- Optimistic locking via `version` field
- Timestamps for audit trail (created_at, last_modified_at)
- NO user context in audit trail

### 2.4 Existing Architectural Patterns

**Domain-Driven Design**:
- Domain models in `crates/libs/catalog/src/{entity}/`
- Commands for mutations in `{entity}/commands/`
- Queries for reads in `{entity}/queries/`
- Strong typing with custom structs for identifiers

**Repository Pattern**:
- In-memory traits for testability
- PostgreSQL implementations with SQLx
- Compile-time query verification via `sqlx::query!` macro

**Error Handling**:
- RFC 7807 ProblemDetail responses
- Custom error types with `thiserror`
- `ToProblemDetail` trait for conversion

**API Design**:
- REST with HATEOAS support
- Pagination via offset/limit
- Input validation with `validator` crate
- Multilingual support (de, en, fr, it)

### 2.5 Missing Components

- **User System**: No User entity, authentication, or authorization
- **User-Owned Resources**: No collection items, wishlists, maintenance tracking
- **Multi-Tenancy**: No tenant/user isolation
- **Authentication Middleware**: No JWT, OAuth, or session handling
- **User Context Propagation**: No mechanism to pass authenticated user through layers

---

## 3. Existing OpenAPI Assessment

### 3.1 Current OpenAPI Structure

**File**: `openapi/openapi.yaml` (OpenAPI 3.0.9)

**Current Endpoints**:
- `/api/manufacturers` - CRUD for manufacturers (5 endpoints)
- `/api/railways` - CRUD for railways (5 endpoints)
- `/api/scales` - CRUD for scales (5 endpoints)
- `/api/catalog-items` - CRUD for catalog items (5 endpoints)
- `/api/catalog-items/{catalogItemId}/rolling-stocks` - Nested rolling stocks (3 endpoints)
- `/health-check` - Application health

**Total Endpoints**: ~20

### 3.2 Current Authentication & Security

**Status**: None configured
- No securitySchemes defined
- No auth requirements on endpoints
- No authentication middleware implemented

### 3.3 Current Response Patterns

**Success Responses**:
- 200 OK with entity JSON
- 201 Created with Location header
- 204 No Content for deletions

**Error Responses**:
- ProblemDetail (RFC 7807) format
- Standard status codes (400, 404, 409, 422, 500)
- Consistent error schema

**Pagination**:
- offset/limit query parameters
- Wrapped in list responses (e.g., ManufacturersList)

### 3.4 Current Naming Conventions

- Path resources: kebab-case (`/catalog-items`)
- Query parameters: camelCase (offset, limit)
- JSON fields: camelCase
- Path parameters: camelCase in brackets

### 3.5 Existing DTOs & Serialization

**Request DTOs**:
- ManufacturerRequest
- RailwayRequest
- ScaleRequest
- CatalogItemRequest
- RollingStockRequest

**Response DTOs**:
- Manufacturer (entity model)
- Railway (entity model)
- Scale (entity model)
- CatalogItem (entity model)
- RollingStock (entity model)
- Lists wrapped in {Entity}List schema

---

## 4. Target OpenAPI Design

### 4.1 New Authentication & Security

**Security Scheme** (to add to OpenAPI):
```yaml
components:
  securitySchemes:
    bearerAuth:
      type: http
      scheme: bearer
      bearerFormat: JWT
      description: "Bearer token with JWT"
  
security:
  - bearerAuth: []
```

**Authentication Endpoints** (new):
- POST `/api/auth/register` - User registration
- POST `/api/auth/login` - User login
- POST `/api/auth/refresh` - Refresh JWT token
- POST `/api/auth/logout` - Logout

### 4.2 Resource Namespace Changes

**Current → Target**:
- `/api/manufacturers` → `/api/catalog/manufacturers` (shared/catalog scope)
- `/api/railways` → `/api/catalog/railways` (shared/catalog scope)
- `/api/scales` → `/api/catalog/scales` (shared/catalog scope)
- `/api/catalog-items` → `/api/catalog/railway-models` (renamed, shared)
- (New) `/api/users/{userId}/collections` - User collections
- (New) `/api/users/{userId}/collection-items` - Collection items (user-owned)
- (New) `/api/users/{userId}/owned-rolling-stocks` - Physical inventory
- (New) `/api/users/{userId}/wishlist` - Wishlists
- (New) `/api/users/{userId}/maintenance-cards` - Maintenance tracking
- (New) `/api/users/{userId}/track-inventory` - Track management
- (New) `/api/users/{userId}/train-formations` - Train formations
- (New) `/api/catalog/sellers` - Shared seller catalog
- (New) `/api/catalog/decoders` - Shared decoder catalog
- (New) `/api/catalog/couplers` - Shared coupler catalog
- (New) `/api/users/{userId}/digital-rolling-stocks` - DCC roster

### 4.3 Resource Representation Changes

#### Manufacturers
- **Current**: Free-form identifier (e.g., "marklin")
- **Target**: TRN format "trn:manufacturer:marklin"
- **Status**: Add "MERGED" to enum (currently "ACTIVE", "OUT_OF_BUSINESS")
- **Response**: Include both internal ID and TRN in response

#### RailwayCompanies  
- **Current**: None (embedded in rolling stocks)
- **Target**: First-class resource with TRN "trn:railway-company:{slug}"
- **New Fields**: operatingSince (date), operatingUntil (date)
- **New Enum**: status with ACTIVE, INACTIVE, MERGED

#### RailwayModels (renamed from CatalogItems)
- **Current Identifier**: "{manufacturer}_{product_code}_{scale}"
- **Target TRN**: "trn:railway-model:{manufacturer}:{product-code}"
- **New Field**: image (filename)
- **Category**: Rename "category" field values
- **Availability**: Rename to availability_status with new CANCELLED value

#### CollectionItem (user-owned)
- **New Entity** in target
- **TRN Format**: "trn:collection-item:{uuid}"
- **Fields**:
  - railwayModelId: Reference to RailwayModel
  - addedDate, removedDate: Dates
  - purchaseCondition: NEW, PRE_OWNED
  - modelCondition: Condition enum
  - boxCondition: Box condition enum
  - purchase: Nested Purchase object
- **Ownership**: Belongs to authenticated user

#### Purchase (nested in CollectionItem)
- **Type**: "purchased", "sold", "preOrdered"
- **Conditional Fields**:
  - purchased: purchaseDate, price, sellerId
  - sold: purchaseDate, saleDate, salePrice
  - preOrdered: sellerId, depositAmount, expectedDelivery

#### Seller (user-managed reference catalog)
- **TRN Format**: "trn:seller:{slug}"
- **Shared vs Private**: Can be shared or private (new design decision)
- **Fields**: name, type, email, phone, website, address

#### OwnedRollingStock (new)
- **TRN Format**: "trn:owned-rolling-stock:{uuid}"
- **User-Owned**: Specific physical model in collection
- **Links**: 
  - collectionItemId: Reference to CollectionItem
  - rollingStockId: Reference to RollingStock
- **DCC Info**: dccAddress, installedDecoderId, currentCouplerId

#### MaintenanceCard (new)
- **TRN Format**: "trn:maintenance-card:{uuid}"
- **User-Owned**: Tracks maintenance for OwnedRollingStock
- **Links**: collectionItemId (or ownedRollingStockId in newer exports)
- **Events**: Array of MaintenanceEvent objects

#### MaintenanceEvent (nested)
- **TRN Format**: "trn:maintenance-event:{uuid}"
- **Fields**: date, type (cleaning/lubrication/repair/modification/inspection), description, cost

#### TrackProduct (catalog)
- **TRN Format**: "trn:track:{manufacturer}:{product-code}"
- **Shared Catalog**: Global reference data
- **Fields**: trackType, trackCode, withRoadbed, length/radius

#### TrackInventory (user-owned)
- **TRN Format**: "trn:track-inventory:{slug-or-uuid}"
- **User-Owned**: User's track management
- **Contains**: items (array of TrackInventoryItem), purchases (array of TrackPurchase)

#### Prototype & FormationCategory
- **Status**: May be shared or custom (isCustom flag)
- **Ownership Decision**: Custom prototypes/formations are user-owned
- **Global Prototypes**: Shared reference catalog initially empty

#### TrainFormation & FormationElement  
- **User-Owned**: User's train compositions
- **FormationElement**: 
  - prototypeId: Link to Prototype
  - ownedRollingStockId: Link to OwnedRollingStock
  - positionOrder: 0-based ordering
  - tractionOverride: -1, 0, 1

#### Wishlist & WishlistItem
- **User-Owned**: User's purchase wish list
- **Status**: WANTED, ON_ORDER, PURCHASED, IGNORED
- **Priority**: LOW, NORMAL, HIGH

#### Decoder (catalog)
- **Shared Catalog**: Global decoder definitions
- **TRN Format**: "trn:decoder:{manufacturer}:{slug}"
- **Fields**: decoderType, protocol, interface

#### DigitalRollingStock (new)
- **User-Owned**: DCC command station roster entry
- **TRN Format**: User-specific identifier
- **Links**: ownedRollingStockId (informational), decoderId (optional)

#### CouplerType (catalog)
- **Shared Catalog**: Built-in coupler types
- **TRN Format**: "trn:coupler:{manufacturer}:{slug}"
- **Fixed Data**: Not user-manageable (reference-only)

### 4.4 OpenAPI Operation Changes

#### Authentication Pattern
```
All user-owned resource endpoints require:
- Authorization: Bearer <JWT>
- Path parameter: userId (extracted from token and validated)
```

#### Collection Endpoints Pattern (Example for Collections)
```
GET  /api/users/{userId}/collections               # List collections
POST /api/users/{userId}/collections               # Create collection
GET  /api/users/{userId}/collections/{collectionId} # Get one
PUT  /api/users/{userId}/collections/{collectionId} # Update
DEL  /api/users/{userId}/collections/{collectionId} # Delete
```

#### Nested Resource Pattern (Example for Collection Items)
```
GET  /api/users/{userId}/collections/{collectionId}/items       # List
POST /api/users/{userId}/collections/{collectionId}/items       # Add
PUT  /api/users/{userId}/collection-items/{itemId}              # Update (direct)
DEL  /api/users/{userId}/collection-items/{itemId}              # Delete (direct)
```

#### Shared Catalog Pattern (Example for Manufacturers)
```
GET  /api/catalog/manufacturers              # List (no auth)
GET  /api/catalog/manufacturers/{manufacturerId}  # Get (no auth)
POST /api/catalog/manufacturers              # Create (admin-only)
PUT  /api/catalog/manufacturers/{manufacturerId}  # Update (admin-only)
DEL  /api/catalog/manufacturers/{manufacturerId}  # Delete (admin-only)
```

### 4.5 Pagination & Filtering

**Catalog Endpoints**:
- Pagination: offset, limit (existing pattern continues)
- Filtering: Optional query parameters for fields
- Sorting: Optional sort parameter

**User-Owned Endpoints**:
- Pagination: offset, limit per user
- Filtering: By status, date ranges, related entities
- Sorting: By createdAt, name, etc.

### 4.6 Error Responses - New Auth Errors

```yaml
401 Unauthorized:
  description: "Authentication required"
  content:
    application/problem+json:
      schema:
        $ref: '#/components/schemas/ProblemDetail'
      example:
        type: "about:blank"
        status: 401
        title: "Unauthorized"
        detail: "Bearer token is missing or invalid"

403 Forbidden:
  description: "User lacks permission"
  content:
    application/problem+json:
      schema:
        $ref: '#/components/schemas/ProblemDetail'
      example:
        type: "about:blank"
        status: 403
        title: "Forbidden"
        detail: "User does not have permission to access this resource"
```

---

## 5. Multi-User Architecture and Ownership Matrix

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

## 6. Complete Domain Entity Mapping

### 6.1 Entity Mapping Table

| Target Entity | Existing Trenako Concept | Action | Migration Path | Required Changes |
|---|---|---|---|---|
| **User** | None | **CREATE** | Implement from scratch | New entity, authentication system |
| **Manufacturer** | `Manufacturer` (catalog/manufacturers/) | **ADAPT** | Extend with TRN | Add TRN generation, rename identifiers, keep data |
| **RailwayCompany** | None (embedded in rolling stocks) | **CREATE** | Extract from implicit data | New first-class entity with TRN |
| **Railway** | `Railway` (catalog/railways/) | **ADAPT+RENAME** | Merge with RailwayCompany | Same as Railway, add additional fields, TRN |
| **Scale** | `Scale` (catalog/scales/) | **ADAPT** | Extend with minor changes | Keep data, add TRN, minor enum updates |
| **RailwayModel** | `CatalogItem` (catalog/catalog_items/) | **RENAME+ADAPT** | Rename, extend fields | Rename table/entity, add image field, change TRN format |
| **RollingStock** | `RollingStock` (embedded in catalog_items) | **ADAPT** | Minimal changes | Add ID/TRN, extract if needed |
| **Collection** | None | **CREATE** | Implement user collections | New user-owned entity |
| **CollectionItem** | None | **CREATE** | Implement as user-owned model | New user-owned entity, link to Collection |
| **OwnedRollingStock** | None | **CREATE** | Physical inventory tracking | New user-owned entity, link to CollectionItem |
| **Seller** | None | **CREATE** | Implement seller management | New entity (shared or private) |
| **MaintenanceCard** | None | **CREATE** | Implement maintenance tracking | New user-owned entity, link to CollectionItem |
| **MaintenanceEvent** | None | **CREATE** | Maintenance history | New nested entity in MaintenanceCard |
| **TrackProduct** | None | **CREATE** | Track catalog | New shared catalog entity |
| **TrackInventory** | None | **CREATE** | Track inventory management | New user-owned entity |
| **TrackInventoryItem** | None | **CREATE** | Track quantity tracking | New nested entity in TrackInventory |
| **TrackPurchase** | None | **CREATE** | Track purchase history | New user-owned entity |
| **Prototype** | None | **CREATE** | Train formation prototypes | New mixed-ownership entity |
| **FormationCategory** | None | **CREATE** | Formation categorization | New mixed-ownership entity |
| **TrainFormation** | None | **CREATE** | User train compositions | New user-owned entity |
| **FormationElement** | None | **CREATE** | Formation composition | New nested entity in TrainFormation |
| **Wishlist** | None | **CREATE** | User shopping lists | New user-owned entity |
| **WishlistItem** | None | **CREATE** | Wishlist items | New nested entity in Wishlist |
| **Decoder** | None | **CREATE** | DCC decoder catalog | New shared catalog entity |
| **DigitalRollingStock** | None | **CREATE** | DCC command roster | New user-owned entity |
| **CouplerType** | None | **CREATE** | Coupler type reference | New shared fixed reference data |
| **Purchase** | None | **CREATE** | Nested purchase info | New struct, embedded in CollectionItem |
| **Money** | `rust_decimal::Decimal` (existing) | **ADAPT** | Use existing monetary type | Create Money struct wrapping Decimal + currency |
| **LocalizedText** | `LocalizedText` (common/localized_text.rs) | **REUSE** | Extend if needed | May need 5th language or different languages |
| **Address** | `Address` (common/address.rs) | **REUSE** | Use as-is | No changes needed |
| **FeatureFlag** | `FeatureFlag` enum (existing) | **REUSE** | Rename values if needed | Current: YES/NO/NOT_AVAILABLE → target: YES/NO/NOT_APPLICABLE |
| **Coupler** (embedded in rolling stock) | `FeatureFlagWithSocketType` | **ADAPT** | Extract coupling details | New dedicated coupler tracking |

### 6.2 Key Mapping Details

#### Manufacturer → Manufacturer
```rust
// CURRENT: crates/libs/catalog/src/manufacturers/manufacturer.rs
pub struct Manufacturer {
    pub id: ManufacturerId,  // e.g., "marklin"
    pub name: String,
    // ... 20+ fields
}

// TARGET: Same structure, add:
// - TRN format in API: "trn:manufacturer:marklin"
// - Add status enum value: "MERGED" (currently: "ACTIVE", "OUT_OF_BUSINESS")
// - Database: Add computed TRN column or generate in API layer
```

#### Railway → RailwayCompany
```rust
// CURRENT: crates/libs/catalog/src/railways/railway.rs
pub struct Railway {
    pub id: RailwayId,  // e.g., "db"
    pub name: String,
    pub country: String,  // ISO 3166-1 alpha-3
    // ... many fields
}

// TARGET: Rename Railway.id domain model to RailwayCompany
// DATABASE: Rename table railways → railway_companies (or extend with new columns)
// API: Use TRN format "trn:railway-company:{slug}"
// FIELDS TO ADD: operatingSince (date), operatingUntil (date)
// STATUS: Extend enum to include "MERGED"
```

#### CatalogItem → RailwayModel
```rust
// CURRENT: crates/libs/catalog/src/catalog_items/catalog_item.rs
pub struct CatalogItem {
    pub id: CatalogItemId,  // e.g., "marklin_39010_h0"
    pub manufacturer_id: ManufacturerId,
    pub item_number: String,
    pub scale_id: ScaleId,
    pub category: CatalogItemCategory,
    // ... fields
}

// TARGET: Rename to RailwayModel
// DATABASE: Rename table catalog_items → railway_models
// ID FORMAT: TRN "trn:railway-model:{manufacturer}:{product-code}"
//     CURRENT: "marklin_39010_h0" (3-part)
//     TARGET:  "marklin_39010" (2-part, scale moved elsewhere)
// FIELDS TO ADD: image (filename), details (LocalizedText)
// FIELD REMOVAL: scale_id moved to RollingStock, NOT at model level
//     (A model can have multiple scales via multiple RollingStocks)
// CATEGORY VALUES: Same enum, but rename for consistency
```

#### RollingStock (unchanged but extended)
```rust
// CURRENT: Embedded in catalog_items table or separate table
pub struct RollingStock {
    pub id: RollingStockId,  // UUID
    pub catalog_item_id: CatalogItemId,
    pub railway_id: RailwayId,
    // ... 30+ technical fields
}

// TARGET: Same, but:
// - Add TRN: "trn:rolling-stock:{uuid}"
// - Ensure all technical fields present (compare with schema)
// - Add ID if missing
// - DATABASE: Existing rolling_stocks table is correct structure
```

#### CollectionItem (new user-owned)
```rust
// NEW: crates/libs/catalog/src/collection_items/collection_item.rs
pub struct CollectionItem {
    pub id: CollectionItemId,  // TRN: "trn:collection-item:{uuid}"
    pub owner_id: UserId,
    pub railway_model_id: RailwayModelId,
    pub added_date: NaiveDate,
    pub removed_date: Option<NaiveDate>,
    pub purchase_condition: PurchaseCondition,  // NEW, PRE_OWNED
    pub model_condition: ModelCondition,         // MINT, NEAR_MINT, etc.
    pub box_condition: BoxCondition,             // ORIGINAL_MINT, NO_BOX, etc.
    pub notes: Option<String>,
    pub image: Option<String>,
    pub purchase: Option<Purchase>,
    pub metadata: Metadata,
}

pub struct Purchase {
    pub purchase_type: PurchaseType,  // purchased, sold, preOrdered
    pub purchase_date: Option<NaiveDate>,
    pub price: Option<Money>,
    pub seller_id: Option<SellerId>,
    pub sale_date: Option<NaiveDate>,
    pub sale_price: Option<Money>,
    pub deposit_amount: Option<Money>,
    pub expected_delivery: Option<NaiveDate>,
}

pub enum PurchaseType {
    Purchased,
    Sold,
    PreOrdered,
}

// DATABASE: New table collection_items
CREATE TABLE public.collection_items (
    collection_item_id UUID PRIMARY KEY,
    owner_id UUID NOT NULL,
    railway_model_id VARCHAR(255) NOT NULL,
    added_date DATE NOT NULL,
    removed_date DATE,
    purchase_condition VARCHAR(50),
    model_condition VARCHAR(50),
    box_condition VARCHAR(50),
    notes TEXT,
    image VARCHAR(255),
    purchase_type VARCHAR(50),
    purchase_date DATE,
    purchase_price_amount INT,
    purchase_price_currency CHAR(3),
    seller_id VARCHAR(255),
    sale_date DATE,
    sale_price_amount INT,
    sale_price_currency CHAR(3),
    -- ... audit fields
);
```

#### OwnedRollingStock (new user-owned)
```rust
// NEW: crates/libs/catalog/src/owned_rolling_stocks/owned_rolling_stock.rs
pub struct OwnedRollingStock {
    pub id: OwnedRollingStockId,  // TRN: "trn:owned-rolling-stock:{uuid}"
    pub owner_id: UserId,
    pub collection_item_id: CollectionItemId,
    pub rolling_stock_id: Option<RollingStockId>,  // May be unknown
    pub notes: Option<String>,
    pub dcc_address: Option<u16>,  // 1-10239
    pub installed_decoder_id: Option<DecoderId>,
    pub current_coupler_id: Option<CouplerTypeId>,
    pub metadata: Metadata,
}

// DATABASE: New table owned_rolling_stocks
// RELATIONSHIPS:
// - Foreign key to collection_items (owner_id inherited for validation)
// - Foreign key to rolling_stocks (optional)
// - Foreign key to decoders (optional)
// - Foreign key to coupler_types (optional)
```

---

## 7. Identifier and TRN Strategy

### 7.1 Current Trenako Identifier Strategy

**Analysis of existing implementation:**

1. **ManufacturerId** (crates/libs/catalog/src/manufacturers/manufacturer_id.rs)
   - Type: String newtype
   - Value: Slug like "marklin", "roco", "minitrix"
   - Database: VARCHAR(255) PRIMARY KEY
   - Public API: Exposed directly (e.g., GET /manufacturers/marklin)

2. **RailwayId** (crates/libs/catalog/src/railways/railway_id.rs)
   - Type: String newtype
   - Value: ISO country + code, e.g., "db", "db_ag"
   - Database: VARCHAR(255) PRIMARY KEY
   - Public API: Exposed directly (e.g., GET /railways/db)

3. **ScaleId** (crates/libs/catalog/src/scales/scale_id.rs)
   - Type: String newtype
   - Value: Scale identifier like "h0", "o", "n"
   - Database: VARCHAR(255) PRIMARY KEY
   - Public API: Exposed directly (e.g., GET /scales/h0)

4. **CatalogItemId** (crates/libs/catalog/src/catalog_items/catalog_item_id.rs)
   - Type: String newtype
   - Value: Composite slug like "marklin_39010_h0"
   - Components: manufacturer_id + item_number + scale_id
   - Database: VARCHAR(255) PRIMARY KEY
   - Public API: Exposed directly (e.g., GET /catalog/marklin_39010_h0)

5. **RollingStockId** (crates/libs/catalog/src/rolling_stocks/rolling_stock_id.rs)
   - Type: UUID
   - Database: UUID
   - Public API: May not be directly exposed (embedded in catalog item)

**Serialization pattern** (crates/libs/common/src/serialization.rs):
- String IDs (slugs) serialize as simple strings
- UUID IDs serialize as hyphenated UUIDs
- Deserialization validates format for each type

### 7.2 Target TRN Strategy

The target schema defines TRN identifiers in the format:
```
trn:resource-type:identifier-parts
```

Target TRN formats extracted from JSON schema:
- Manufacturer: `trn:manufacturer:{slug}`
- RailwayCompany: `trn:railway-company:{slug}`
- Scale: `trn:scale:{identifier}`
- RailwayModel: `trn:railway-model:{manufacturer}:{product-code}` (note: scale NOT included)
- RollingStock: `trn:rolling-stock:{uuid}`
- CollectionItem: `trn:collection-item:{uuid}`
- OwnedRollingStock: `trn:owned-rolling-stock:{uuid}`
- Seller: `trn:seller:{slug}`
- MaintenanceCard: `trn:maintenance-card:{uuid}`
- MaintenanceEvent: `trn:maintenance-event:{uuid}`
- TrackProduct: `trn:track:{manufacturer}:{product-code}`
- TrackInventory: `trn:track-inventory:{slug}` (or UUID)
- TrackPurchase: `trn:track-purchase:{uuid}`
- Prototype: `trn:prototype:{uuid}`
- FormationCategory: `trn:formation-category:{uuid}`
- TrainFormation: `trn:train-formation:{uuid}`
- FormationElement: `trn:formation-element:{uuid}`
- Wishlist: `trn:wishlist:{uuid}`
- WishlistItem: `trn:wishlist-item:{uuid}`
- Decoder: `trn:decoder:{manufacturer}:{product-code}`
- DigitalRollingStock: `trn:digital-rolling-stock:{uuid}`
- CouplerType: `trn:coupler:{manufacturer}:{slug}`

### 7.3 Migration Path for Identifiers

**Key design decisions:**

1. **Slug-based IDs retain existing format**
   - Manufacturer, RailwayCompany, Scale: Keep string slugs
   - TRN exposed in API layer only (not in database primary key)
   - Database continues using VARCHAR(255) PRIMARY KEY for catalog entities
   - Serialization adds "trn:" prefix when exposing via REST API

2. **Composite IDs simplified for RailwayModel**
   - CURRENT: "marklin_39010_h0" (3 parts: manufacturer + item_number + scale)
   - TARGET: "marklin_39010" (2 parts: manufacturer + item_number, scale moved to RollingStock)
   - RATIONALE: A model can exist in multiple scales via multiple RollingStock records
   - DATABASE: Modify catalog_items table:
     - Rename to `railway_models`
     - Change ID from composite to 2-part (manufacturer + item_number)
     - Remove scale_id from primary key
     - Add scale_id to rolling_stocks table (foreign key)

3. **UUID-based IDs for user-owned entities**
   - CollectionItem, OwnedRollingStock, MaintenanceCard, etc.: Use UUID
   - Generated via uuid::Uuid::new_v4() in Rust
   - Database: UUID PRIMARY KEY
   - TRN: Computed field or generated in serialization layer

4. **Slug generation for new entities**
   - Seller: User-provided slug (validated unique per user)
   - FormationCategory: User-provided slug (validated unique per user OR globally if shared)
   - TrackInventory: User-provided slug or derived from TrackProduct name + UUID suffix
   - Database: Composite unique key (user_id, slug) for private; global for public

### 7.4 TRN Implementation Strategy

**Code location:** Create new module `crates/libs/catalog/src/trn.rs`

```rust
/// Trait for types that can generate a TRN identifier
pub trait Trn {
    fn trn(&self) -> String;
}

/// Format and parse TRN identifiers
pub mod parsers {
    pub fn parse_manufacturer_trn(trn: &str) -> Result<String, TrnError> {
        // Extract slug from "trn:manufacturer:marklin"
    }
    
    pub fn parse_railway_model_trn(trn: &str) -> Result<(String, String), TrnError> {
        // Extract (manufacturer, product_code) from "trn:railway-model:marklin:39010"
    }
    
    pub fn parse_uuid_trn(trn: &str) -> Result<Uuid, TrnError> {
        // Extract UUID from "trn:collection-item:{uuid}"
    }
}

impl Trn for Manufacturer {
    fn trn(&self) -> String {
        format!("trn:manufacturer:{}", self.id)
    }
}

impl Trn for RailwayModel {
    fn trn(&self) -> String {
        format!("trn:railway-model:{}:{}", self.manufacturer_id, self.product_code)
    }
}

impl Trn for CollectionItem {
    fn trn(&self) -> String {
        format!("trn:collection-item:{}", self.id)
    }
}
```

**Serialization pattern:**

In API DTOs, use computed field or custom serializer:
```rust
#[derive(Serialize, Deserialize)]
pub struct ManufacturerResponse {
    #[serde(rename = "id")]
    pub trn: String,  // Auto-computed from Manufacturer::trn()
    pub name: String,
    // ...
}

// Or via custom serializer:
#[derive(Serialize)]
pub struct CollectionItemResponse {
    #[serde(serialize_with = "serialize_trn")]
    pub id: CollectionItemId,
    // ...
}

fn serialize_trn<S>(id: &CollectionItemId, serializer: S) -> Result<S::Ok, S::Error>
where
    S: serde::Serializer,
{
    let trn = format!("trn:collection-item:{}", id);
    serializer.serialize_str(&trn)
}
```

### 7.5 Foreign Key Reference Strategy

**Problem:** Foreign keys in one table must reference the correct format.

**Solution:** Store internal identifiers, TRNs are derived/computed.

Example: CollectionItem references RailwayModel
```sql
CREATE TABLE collection_items (
    id UUID PRIMARY KEY,
    -- Store the 2-part composite ID as VARCHAR
    railway_model_id VARCHAR(255) NOT NULL,
    FOREIGN KEY (railway_model_id) REFERENCES railway_models(id)
);
```

When serializing CollectionItem in API response:
```json
{
  "id": "trn:collection-item:12345678-1234-1234-1234-123456789abc",
  "railwayModel": {
    "id": "trn:railway-model:marklin:39010",
    "name": "...",
    "details": { "text": "...", "language": "en" }
  }
}
```

### 7.6 Uniqueness and Validation Strategy

**Uniqueness rules:**

1. **Slug-based IDs (global uniqueness):**
   - Manufacturer, RailwayCompany, Scale: Slug must be globally unique
   - Database: PRIMARY KEY (slug) or UNIQUE(slug)
   - Application: Validate on create, return 409 Conflict if exists

2. **User-scoped slugs (per-user uniqueness):**
   - Seller: Unique per user (seller_id = user_provided_slug)
   - FormationCategory (if private): Unique per user
   - Prototype (if private): Unique per user
   - Database: UNIQUE(owner_id, slug)
   - Application: Validate on create, return 409 Conflict if exists

3. **UUIDs (global uniqueness by design):**
   - CollectionItem, OwnedRollingStock, MaintenanceCard, etc.: UUID PRIMARY KEY
   - Generated as v4 UUIDs
   - Database: PRIMARY KEY (uuid)
   - Collision probability: Negligible (1 in 5.3 × 10^36)

4. **Composite IDs (manufacturer + product-code):**
   - RailwayModel: (manufacturer_id, product_code) PRIMARY KEY
   - TrackProduct: (manufacturer_id, product_code) PRIMARY KEY
   - Decoder: (manufacturer_id, product_code) PRIMARY KEY
   - CouplerType: (manufacturer_id, slug) PRIMARY KEY
   - Database: PRIMARY KEY(manufacturer_id, product_code)
   - Application: Validate uniqueness per manufacturer

---

## 8. Database Migration Plan

### 8.1 Existing Database Schema

**Current tables** (from migrations/202212*.up.sql, migrations/202301*.up.sql):

```sql
CREATE TABLE manufacturers (
    id VARCHAR(255) PRIMARY KEY,
    name VARCHAR(255) NOT NULL,
    country VARCHAR(3) NOT NULL,  -- ISO 3166-1 alpha-3
    website VARCHAR(255),
    -- ... 20+ fields
    created_at TIMESTAMP NOT NULL,
    last_modified_at TIMESTAMP NOT NULL,
    version INT NOT NULL
);

CREATE TABLE railways (
    id VARCHAR(255) PRIMARY KEY,
    name VARCHAR(255) NOT NULL,
    country VARCHAR(3) NOT NULL,
    gauge_mm NUMERIC(5, 2),
    -- ... fields
    created_at TIMESTAMP NOT NULL,
    last_modified_at TIMESTAMP NOT NULL,
    version INT NOT NULL
);

CREATE TABLE scales (
    id VARCHAR(255) PRIMARY KEY,
    name VARCHAR(255) NOT NULL,
    ratio NUMERIC(10, 2) NOT NULL,
    gauge_mm NUMERIC(5, 2) NOT NULL,
    -- ... fields
    created_at TIMESTAMP NOT NULL,
    last_modified_at TIMESTAMP NOT NULL,
    version INT NOT NULL
);

CREATE TABLE catalog_items (
    id VARCHAR(255) PRIMARY KEY,  -- "marklin_39010_h0"
    manufacturer_id VARCHAR(255) NOT NULL,
    item_number VARCHAR(255) NOT NULL,
    scale_id VARCHAR(255) NOT NULL,
    railway_id VARCHAR(255) NOT NULL,
    category VARCHAR(50) NOT NULL,
    -- ... 30+ fields including rolling_stocks JSON
    created_at TIMESTAMP NOT NULL,
    last_modified_at TIMESTAMP NOT NULL,
    version INT NOT NULL,
    FOREIGN KEY (manufacturer_id) REFERENCES manufacturers(id),
    FOREIGN KEY (scale_id) REFERENCES scales(id),
    FOREIGN KEY (railway_id) REFERENCES railways(id)
);

CREATE TABLE rolling_stocks (
    id UUID PRIMARY KEY,
    catalog_item_id VARCHAR(255) NOT NULL,
    railway_id VARCHAR(255),
    class_name VARCHAR(255),
    -- ... 30+ technical fields
    created_at TIMESTAMP NOT NULL,
    last_modified_at TIMESTAMP NOT NULL,
    version INT NOT NULL,
    FOREIGN KEY (catalog_item_id) REFERENCES catalog_items(id)
);

CREATE TYPE <various_enums> AS ENUM (...);
```

**PostgreSQL enums defined:**
- `availability_status` (CURRENT, DISCONTINUED, REISSUED, etc.)
- `category` (LOCOMOTIVES, MULTIPLE_UNITS, etc.)
- `coupler_socket_type` (NEM_362, FLEISCHMANN, etc.)
- `dcc_interface` (NEM_651, NEM_652, etc.)
- `feature_flag` (YES, NO, NOT_AVAILABLE)
- `gauge` (GAUGE_O, GAUGE_HO, etc.)
- `length_unit` (mm, in)
- `measure_unit` (mm, in)
- `motor_type` (FIREBOX, TRACTION, etc.)
- `power_supply_unit` (AC_12V, AC_16V, etc.)
- `service_level` (INTERNATIONAL, REGIONAL, etc.)
- `speed_step_mode` (MAXIMUM_SPEED_14, etc.)
- Plus 10+ more

### 8.2 New Database Schema (Target)

**New tables to add** and **existing tables to modify:**

#### Table 1: users (NEW)
```sql
CREATE TABLE public.users (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    username VARCHAR(255) UNIQUE NOT NULL,
    email VARCHAR(255) UNIQUE NOT NULL,
    password_hash VARCHAR(255) NOT NULL,  -- bcrypt hash
    first_name VARCHAR(255),
    last_name VARCHAR(255),
    country_code VARCHAR(3),
    language_preference VARCHAR(5) DEFAULT 'en',
    is_active BOOLEAN DEFAULT TRUE,
    created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    last_modified_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    version INT NOT NULL DEFAULT 1,
    CONSTRAINT created_at_before_modified_at CHECK (created_at <= last_modified_at)
);

CREATE UNIQUE INDEX idx_users_email ON public.users(email);
CREATE UNIQUE INDEX idx_users_username ON public.users(username);
```

#### Table 2: Rename railways → railway_companies
```sql
-- Step 1: Create new table with new name
CREATE TABLE public.railway_companies AS SELECT * FROM railways;
DROP TABLE railways;

-- Step 2: Add new columns
ALTER TABLE railway_companies 
    ADD COLUMN status VARCHAR(50) NOT NULL DEFAULT 'ACTIVE',
    ADD COLUMN operating_since DATE,
    ADD COLUMN operating_until DATE,
    ADD COLUMN headquarters_address JSONB,
    ADD COLUMN websites JSONB,  -- Array of URLs
    ADD COLUMN wikipedia_url VARCHAR(255);

-- Step 3: Update status enum to support MERGED
DROP TYPE availability_status;
CREATE TYPE availability_status AS ENUM (
    'CURRENT', 'DISCONTINUED', 'REISSUED', 'AVAILABLE_BY_REQUEST', 'MERGED'
);
```

#### Table 3: Rename catalog_items → railway_models
```sql
-- Step 1: Create new table, remove scale_id from primary key
CREATE TABLE public.railway_models (
    id VARCHAR(255),  -- manufacturer_id + item_number, NOT including scale
    manufacturer_id VARCHAR(255) NOT NULL,
    item_number VARCHAR(255) NOT NULL,
    railway_id VARCHAR(255) NOT NULL,
    category VARCHAR(50) NOT NULL,
    name JSONB NOT NULL,  -- LocalizedText: {"en": "...", "de": "...", ...}
    description JSONB,
    image VARCHAR(255),  -- Filename/URL
    details JSONB,  -- LocalizedText for extended description
    -- ... all other fields from catalog_items
    created_at TIMESTAMP NOT NULL,
    last_modified_at TIMESTAMP NOT NULL,
    version INT NOT NULL,
    PRIMARY KEY (manufacturer_id, item_number),  -- Composite key
    FOREIGN KEY (manufacturer_id) REFERENCES manufacturers(id),
    FOREIGN KEY (railway_id) REFERENCES railway_companies(id)
);

-- Drop old table
DROP TABLE catalog_items;

-- Create unique constraint for TRN lookup
CREATE UNIQUE INDEX idx_railway_models_trn ON public.railway_models(manufacturer_id, item_number);
```

#### Table 4: Modify rolling_stocks
```sql
ALTER TABLE rolling_stocks
    ADD COLUMN scale_id VARCHAR(255),  -- Move from railway_models
    ADD COLUMN id_external VARCHAR(255),  -- TRN: "trn:rolling-stock:{uuid}"
    -- Make sure all technical fields exist per schema
    -- These fields must exist (validate against JSON schema):
    -- - wheel_set_axles_count, motor_type, power_supply_unit, brake_system,
    -- - coupling_socket, minimum_radius, maximum_speed, dcc_interface, etc.
    ADD FOREIGN KEY (scale_id) REFERENCES scales(id);

-- Update foreign key to reference new railway_models table
ALTER TABLE rolling_stocks
    DROP CONSTRAINT rolling_stocks_catalog_item_id_fkey;
ALTER TABLE rolling_stocks
    RENAME COLUMN catalog_item_id TO railway_model_id;
ALTER TABLE rolling_stocks
    ADD CONSTRAINT rolling_stocks_railway_model_fkey
    FOREIGN KEY (railway_model_id, manufacturer_id) REFERENCES railway_models(id, manufacturer_id);
    -- Note: Composite key requires manufacturer_id in rolling_stocks
```

#### Table 5: collections (NEW)
```sql
CREATE TABLE public.collections (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    owner_id UUID NOT NULL,
    name VARCHAR(255) NOT NULL,
    description TEXT,
    is_default BOOLEAN DEFAULT FALSE,
    is_public BOOLEAN DEFAULT FALSE,
    created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    last_modified_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    version INT NOT NULL DEFAULT 1,
    FOREIGN KEY (owner_id) REFERENCES users(id) ON DELETE CASCADE,
    UNIQUE(owner_id, name),  -- User can't have duplicate collection names
    CHECK (created_at <= last_modified_at)
);

CREATE INDEX idx_collections_owner_id ON public.collections(owner_id);
```

#### Table 6: collection_items (NEW)
```sql
CREATE TABLE public.collection_items (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    owner_id UUID NOT NULL,
    collection_id UUID NOT NULL,
    railway_model_id VARCHAR(255) NOT NULL,
    manufacturer_id VARCHAR(255) NOT NULL,  -- Denormalized for composite FK
    added_date DATE NOT NULL DEFAULT CURRENT_DATE,
    removed_date DATE,
    purchase_condition VARCHAR(50),
    model_condition VARCHAR(50),
    box_condition VARCHAR(50),
    notes TEXT,
    image VARCHAR(255),
    purchase_type VARCHAR(50),
    purchase_date DATE,
    purchase_price_amount NUMERIC(12, 2),
    purchase_price_currency CHAR(3),
    seller_id VARCHAR(255),
    sale_date DATE,
    sale_price_amount NUMERIC(12, 2),
    sale_price_currency CHAR(3),
    deposit_amount NUMERIC(12, 2),
    expected_delivery DATE,
    created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    last_modified_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    version INT NOT NULL DEFAULT 1,
    FOREIGN KEY (owner_id) REFERENCES users(id) ON DELETE CASCADE,
    FOREIGN KEY (collection_id) REFERENCES collections(id) ON DELETE CASCADE,
    FOREIGN KEY (manufacturer_id, railway_model_id) 
        REFERENCES railway_models(manufacturer_id, id),
    FOREIGN KEY (seller_id, owner_id) REFERENCES sellers(id, owner_id),
    CHECK (owner_id = owner_id),  -- Ownership constraint
    CHECK (created_at <= last_modified_at),
    CHECK (removed_date IS NULL OR removed_date >= added_date),
    CHECK (purchase_date IS NULL OR purchase_date >= added_date)
);

CREATE INDEX idx_collection_items_owner_id ON public.collection_items(owner_id);
CREATE INDEX idx_collection_items_collection_id ON public.collection_items(collection_id);
```

#### Table 7: owned_rolling_stocks (NEW)
```sql
CREATE TABLE public.owned_rolling_stocks (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    owner_id UUID NOT NULL,
    collection_item_id UUID NOT NULL,
    rolling_stock_id UUID,
    notes TEXT,
    dcc_address SMALLINT CHECK (dcc_address >= 1 AND dcc_address <= 10239),
    installed_decoder_id VARCHAR(255),
    current_coupler_id VARCHAR(255),
    created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    last_modified_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    version INT NOT NULL DEFAULT 1,
    FOREIGN KEY (owner_id) REFERENCES users(id) ON DELETE CASCADE,
    FOREIGN KEY (collection_item_id) REFERENCES collection_items(id) ON DELETE CASCADE,
    FOREIGN KEY (rolling_stock_id) REFERENCES rolling_stocks(id),
    FOREIGN KEY (installed_decoder_id, owner_id) REFERENCES decoders(id, manufacturer_id),  -- Adjust per schema
    CHECK (owner_id = collection_items.owner_id)  -- Composite constraint
);

CREATE INDEX idx_owned_rolling_stocks_owner_id ON public.owned_rolling_stocks(owner_id);
CREATE INDEX idx_owned_rolling_stocks_collection_item_id ON public.owned_rolling_stocks(collection_item_id);
```

#### Table 8: sellers (NEW)
```sql
CREATE TABLE public.sellers (
    id VARCHAR(255),
    owner_id UUID NOT NULL,
    name VARCHAR(255) NOT NULL,
    slug VARCHAR(255),  -- Computed or provided
    email VARCHAR(255),
    website VARCHAR(255),
    is_private BOOLEAN DEFAULT TRUE,  -- Owner-scoped
    created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    last_modified_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    version INT NOT NULL DEFAULT 1,
    PRIMARY KEY (id, owner_id),  -- Composite: seller_id + user_id
    FOREIGN KEY (owner_id) REFERENCES users(id) ON DELETE CASCADE,
    UNIQUE(owner_id, slug)
);

CREATE INDEX idx_sellers_owner_id ON public.sellers(owner_id);
```

#### Table 9: maintenance_cards (NEW)
```sql
CREATE TABLE public.maintenance_cards (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    owner_id UUID NOT NULL,
    collection_item_id UUID NOT NULL,
    owned_rolling_stock_id UUID,
    created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    last_modified_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    version INT NOT NULL DEFAULT 1,
    FOREIGN KEY (owner_id) REFERENCES users(id) ON DELETE CASCADE,
    FOREIGN KEY (collection_item_id) REFERENCES collection_items(id) ON DELETE CASCADE,
    FOREIGN KEY (owned_rolling_stock_id) REFERENCES owned_rolling_stocks(id)
);

CREATE INDEX idx_maintenance_cards_owner_id ON public.maintenance_cards(owner_id);
```

#### Table 10: maintenance_events (NEW)
```sql
CREATE TABLE public.maintenance_events (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    owner_id UUID NOT NULL,
    maintenance_card_id UUID NOT NULL,
    event_type VARCHAR(50) NOT NULL,  -- CLEANING, REPAIR, SERVICE, etc.
    performed_date DATE NOT NULL,
    performed_by VARCHAR(255),
    notes TEXT,
    created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    last_modified_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    version INT NOT NULL DEFAULT 1,
    FOREIGN KEY (owner_id) REFERENCES users(id) ON DELETE CASCADE,
    FOREIGN KEY (maintenance_card_id) REFERENCES maintenance_cards(id) ON DELETE CASCADE
);

CREATE INDEX idx_maintenance_events_owner_id ON public.maintenance_events(owner_id);
CREATE INDEX idx_maintenance_events_maintenance_card_id ON public.maintenance_events(maintenance_card_id);
```

#### Table 11: track_products (NEW)
```sql
CREATE TABLE public.track_products (
    manufacturer_id VARCHAR(255),
    product_code VARCHAR(255),
    name JSONB NOT NULL,  -- LocalizedText
    description JSONB,
    details JSONB,  -- LocalizedText
    image VARCHAR(255),
    type VARCHAR(50),  -- STRAIGHT, CURVE, SWITCH, etc.
    radius NUMERIC(10, 2),
    length_mm NUMERIC(10, 2),
    created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    last_modified_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    version INT NOT NULL DEFAULT 1,
    PRIMARY KEY (manufacturer_id, product_code),
    FOREIGN KEY (manufacturer_id) REFERENCES manufacturers(id)
);
```

#### Table 12-20: Continue with TrackInventory, TrackPurchase, Prototype, FormationCategory, TrainFormation, FormationElement, Wishlist, WishlistItem, Decoder, DigitalRollingStock, CouplerType

[Detailed schemas for each follow similar patterns...]

---

## 9. REST API Endpoint Plan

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

## 10. Rust Implementation Plan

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

## 12. Referential Integrity and Validation

### 12.1 Database Constraints

**Foreign key constraints enforce relationships:**

```sql
ALTER TABLE collection_items
ADD CONSTRAINT fk_collection_items_railway_model
    FOREIGN KEY (manufacturer_id, railway_model_id)
    REFERENCES railway_models(manufacturer_id, id)
    ON DELETE RESTRICT
    ON UPDATE CASCADE;

ALTER TABLE collection_items
ADD CONSTRAINT fk_collection_items_seller
    FOREIGN KEY (seller_id, owner_id)
    REFERENCES sellers(id, owner_id)
    ON DELETE SET NULL
    ON UPDATE CASCADE;

ALTER TABLE owned_rolling_stocks
ADD CONSTRAINT fk_owned_rolling_stock_collection_item
    FOREIGN KEY (collection_item_id)
    REFERENCES collection_items(id)
    ON DELETE CASCADE;
```

**Ownership inheritance via composite key:**

```sql
CREATE TABLE collection_items (
    id UUID,
    owner_id UUID,
    PRIMARY KEY (id),
    FOREIGN KEY (owner_id) REFERENCES users(id)
);

CREATE TABLE owned_rolling_stocks (
    id UUID,
    owner_id UUID,
    collection_item_id UUID,
    PRIMARY KEY (id),
    FOREIGN KEY (owner_id) REFERENCES users(id),
    FOREIGN KEY (collection_item_id) REFERENCES collection_items(id),
    -- Ownership constraint: collection_item.owner_id must match owner_id
    CHECK (EXISTS(
        SELECT 1 FROM collection_items ci
        WHERE ci.id = collection_item_id
        AND ci.owner_id = owned_rolling_stocks.owner_id
    ))
);
```

### 12.2 Application-Level Validation

**Validation of referenced resources:**

1. When creating CollectionItem, verify that:
   - RailwayModel exists in shared catalog
   - Seller (if provided) belongs to same user
   - Purchase details (if provided) are consistent

2. When creating OwnedRollingStock, verify that:
   - CollectionItem exists and belongs to same user
   - RollingStock (if provided) exists in shared catalog
   - Decoder (if provided) exists in shared catalog
   - DCC address is in valid range (1-10239)

3. When creating TrainFormation, verify that:
   - FormationCategory exists (and is public or owned by user)
   - All FormationElements reference valid Prototypes or OwnedRollingStocks

### 12.3 Validation Rules from JSON Schema

**Apply to all entity creation/update operations:**

- **Required fields**: Map to `#[validate]` attributes
- **String length**: Use `#[validate(length(min = x, max = y))]`
- **Enums**: Validate against allowed values
- **Numeric ranges**: Use `#[validate(range(min = x, max = y))]`
- **Dates**: Validate format and logical constraints
- **Email/URI**: Use `#[validate(email)]`, `#[validate(url)]`
- **Conditional requirements**: Implement in service layer

**Example:**

```rust
#[derive(Debug, Validate)]
pub struct CreateCollectionItemRequest {
    #[validate(length(min = 1, max = 255))]
    pub railway_model_id: String,
    
    #[validate(range(min = 1, max = 10239))]
    pub dcc_address: Option<u16>,
    
    #[validate(email)]
    pub seller_email: Option<String>,
}
```

---

## 13. Import/Export Compatibility

### 13.1 Import Manifest Format

**Accepts Rusty Shed JSON manifest with this root structure:**

```json
{
  "id": "user-import-{uuid}",
  "owner": "username or email",
  "version": "1.0",
  "lastModified": "2024-01-15T10:30:00Z",
  "data": {
    "manufacturers": [...],
    "railwayCompanies": [...],
    "railways": [...],  // Legacy, map to railwayCompanies
    "scales": [...],
    "railwayModels": [...],
    "rollingStocks": [...],
    "collections": [...],
    "collectionItems": [...],
    "ownedRollingStocks": [...],
    "sellers": [...],
    "maintenanceCards": [...],
    "maintenanceEvents": [...],
    "trackProducts": [...],
    "trackInventories": [...],
    "trackInventoryItems": [...],
    "trackPurchases": [...],
    "prototypes": [...],
    "formationCategories": [...],
    "trainFormations": [...],
    "formationElements": [...],
    "wishlists": [...],
    "wishlistItems": [...],
    "decoders": [...],
    "digitalRollingStocks": [...],
    "couplerTypes": [...]
  }
}
```

### 13.2 Import Algorithm

**Two-phase import:**

**Phase 1: Structural Validation**
1. Parse JSON against JSON Schema
2. Validate each entity against target schema constraints
3. Check required fields, types, enums, formats
4. Report validation errors with line numbers

**Phase 2: Referential Integrity**
1. Load all manufacturers, railways, scales into memory (lookup tables)
2. For each railwayModel, verify manufacturer_id exists
3. For each rollingStock, verify railway_model_id exists
4. For each collectionItem, verify railway_model_id exists
5. For each ownedRollingStock, verify collection_item_id and rolling_stock_id exist
6. For seller references, verify they belong to importing user
7. Build dependency graph, detect circular references
8. Report integrity errors with entity IDs

**Phase 3: Database Import (if validation passes)**
1. Begin transaction
2. Create missing shared catalog entities (manufacturer, railway, scale)
   - If exists, skip (or update if version is newer)
3. Create user-owned entities, assigning owner_id from authenticated user
4. Update any existing owned entities with newer versions
5. Commit transaction
6. Return import summary: X entities imported, Y skipped, Z updated

### 13.3 Export Manifest

**Endpoint: GET /users/{userId}/export**

Returns JSON manifest in Rusty Shed format containing:
- All shared catalog entities referenced by user's data
- All user-owned entities (collections, wishlists, track inventory, etc.)
- Preserves TRN identifiers for all entities
- Preserves relationships via ID references
- Includes Metadata (created_at, version, etc.)
- Does NOT include password_hash or sensitive auth info

**Deduplication:** If multiple collections reference same RailwayModel, include RailwayModel only once in output.

---

## 14. Testing Strategy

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

## 15. Implementation Phases and Dependencies

### Phase 1: OpenAPI Alignment (FIRST)
**Duration:** 1-2 days
**Objective:** Define target API contract before implementing any code.

**Tasks:**
1. Create new `openapi/openapi-v2.yaml` with target structure
2. Define shared catalog endpoints (read-only):
   - GET /api/v1/manufacturers, /api/v1/railway-companies, /api/v1/scales, /api/v1/railway-models, etc.
   - Define request/response schemas for all 25+ entities
   - Define TRN identifier format in schemas
3. Define user-owned resource endpoints (require auth):
   - GET/POST /api/v1/users/{userId}/collections
   - GET/POST /api/v1/users/{userId}/collection-items, etc. (50+ endpoints)
4. Define authentication schemes:
   - JWT Bearer token in Authorization header
   - Define login/logout/refresh endpoints and payloads
5. Define common error responses (RFC 7807 format)
6. Document enum values and validation rules
7. Update security definitions in OpenAPI

**Files to create/modify:**
- Create: `openapi/openapi-v2.yaml` (or replace existing, depending on strategy)
- Reference: Existing enums in crates/libs/catalog/src/*/mod.rs

**Acceptance Criteria:**
- All 25+ entities have documented endpoints
- All TRN formats documented in schema
- Shared vs. user-owned resources clearly marked
- Authentication scheme defined
- Ready for Rust implementation to follow contract

---

### Phase 2: Multi-User Architecture Foundation
**Duration:** 1-2 days
**Dependencies:** Phase 1 (OpenAPI defined)
**Objective:** Establish user authentication and context propagation.

**Tasks:**
1. Create new `crates/libs/users/` crate with User entity
2. Implement User struct, UserId newtype, User repository
3. Create new users table in database
4. Create JWT authentication middleware
   - Extract token from Authorization header
   - Validate JWT signature
   - Load User from database
5. Create AuthContext extractor for Axum routes
6. Create new `crates/services/server/src/auth/` module
   - POST /auth/login endpoint (email + password)
   - POST /auth/refresh-token endpoint
   - POST /auth/logout endpoint

**Files to create:**
- `crates/libs/users/Cargo.toml`
- `crates/libs/users/src/user.rs`
- `crates/libs/users/src/user_id.rs`
- `crates/libs/users/src/errors.rs`
- `crates/libs/users/src/lib.rs`
- `crates/services/server/src/auth/middleware.rs`
- `crates/services/server/src/auth/extractors.rs`
- `crates/services/server/src/auth/handlers.rs`

**Database migrations:**
- Create users table
- Add created_by_user_id, last_modified_by_user_id columns to Metadata

**Acceptance Criteria:**
- POST /auth/login returns valid JWT token
- JWT token validated on protected endpoints
- AuthContext extractor available in handlers
- Database constraints enforce user ownership
- Tests verify cross-user isolation

---

### Phase 3: Database Schema Alignment
**Duration:** 2-3 days
**Dependencies:** Phase 2 (User entity created)
**Objective:** Update database schema to support multi-user and target entities.

**Tasks:**
1. Modify existing migration files in migrations/ directory (DO NOT create new files)
2. Rename railways table → railway_companies
3. Rename catalog_items table → railway_models
   - Change primary key from composite with scale to (manufacturer_id, item_number)
   - Move scale_id to rolling_stocks table
4. Create 15+ new tables: Collections, CollectionItems, OwnedRollingStocks, Sellers, MaintenanceCards, MaintenanceEvents, TrackProducts, TrackInventory, TrackInventoryItems, TrackPurchases, Prototypes, FormationCategories, TrainFormations, FormationElements, Wishlists, WishlistItems, Decoders, DigitalRollingStocks, CouplerTypes
5. Add owner_id columns to all user-owned tables
6. Add foreign key constraints between all related entities
7. Update PostgreSQL enum definitions (add status values, etc.)
8. Create indexes for common queries (by owner_id, by collection_id, etc.)
9. Create unique constraints for slug-based identifiers

**Files to modify:**
- migrations/202212*.up.sql (Existing migration files)
- migrations/202301*.up.sql (Existing migration files)
- Note: Create a comprehensive combined migration that transforms the schema

**Acceptance Criteria:**
- Database schema matches target design
- All foreign keys defined with appropriate cascading behavior
- Ownership constraints enforced at database level
- Indexes created for performance
- Existing data (manufacturers, railways, scales) preserved
- Migration can be run on fresh installation

---

### Phase 4: Domain Model Alignment
**Duration:** 3-4 days
**Dependencies:** Phase 3 (Database schema ready)
**Objective:** Create Rust domain types for all target entities.

**Tasks:**
1. Create new modules in `crates/libs/catalog/src/`:
   - collections/, collection_items/, owned_rolling_stocks/, sellers/
   - maintenance_cards/, maintenance_events/
   - track_products/, track_inventory/, track_purchases/
   - prototypes/, formation_categories/, train_formations/, formation_elements/
   - wishlists/, wishlist_items/
   - decoders/, digital_rolling_stocks/, coupler_types/
   - trn/ (for TRN generation and parsing)

2. Rename existing modules:
   - railways/ → railway_companies/
   - catalog_items/ → railway_models/

3. For each new module, implement:
   - Domain struct with all fields per JSON schema
   - ID newtype wrapper
   - Serialization/Deserialization via serde
   - Validation via validator crate
   - Custom error types

4. Create Money and LocalizedText types (or extend existing)

5. Implement Trn trait for all entities
   - Methods to generate TRN strings
   - Parsers to extract components from TRN strings

6. Update common/metadata.rs to include user tracking fields

**Files to create:** ~25 new modules, each with 3-4 files

**Acceptance Criteria:**
- All domain structs compile with serde, validator, and thiserror
- TRN generation and parsing working correctly
- Serialization/deserialization round-trip tests passing
- Enum values match JSON schema
- Validation rules enforced
- No breaking changes to existing public API types

---

### Phase 5: Repository Layer and Data Access
**Duration:** 2-3 days
**Dependencies:** Phase 4 (Domain models ready), Phase 3 (Database ready)
**Objective:** Implement CRUD operations for all entities.

**Tasks:**
1. Create repository modules in `crates/libs/data/src/` for all entities
2. For each entity, implement:
   - Async trait with CRUD methods
   - SQL queries via sqlx (sqlx::query! or sqlx::query_as!)
   - Ownership enforcement: All queries include WHERE owner_id = $X (for user-owned entities)
   - Error handling for FK violations, constraint violations
   - Transaction support for multi-entity operations

3. Implement repository methods for:
   - Creating entity
   - Retrieving by ID (with ownership check)
   - Listing for user (paginated)
   - Updating entity
   - Deleting entity

4. Create integration tests for each repository
   - Test cross-user isolation
   - Test foreign key constraints
   - Test transaction rollback on constraint violation

**Files to create:** ~25 repository modules in crates/libs/data/src/

**Acceptance Criteria:**
- All CRUD operations working
- Ownership checked at SQL query level
- Cross-user isolation verified in tests
- FK constraints enforced
- Error messages clear and actionable

---

### Phase 6: REST API Implementation
**Duration:** 3-4 days
**Dependencies:** Phase 5 (Repositories ready), Phase 1 (OpenAPI defined)
**Objective:** Implement all REST endpoints.

**Tasks:**
1. Create handler modules in `crates/services/server/src/handlers/api/`
2. For each resource, implement handlers for:
   - GET /api/v1/{resource} (list with pagination)
   - GET /api/v1/{resource}/{id} (get one)
   - POST /api/v1/{resource} (create)
   - PATCH /api/v1/{resource}/{id} (update)
   - DELETE /api/v1/{resource}/{id} (delete)
   - Nested resources (GET /api/v1/{resource}/{id}/{nested})

3. Create DTOs (request/response) for each operation
   - Request DTOs with validation
   - Response DTOs with TRN identifiers
   - Conversion functions between DTOs and domain models

4. Add ownership check extractor for user-owned resources
5. Update app.rs to wire all new routes into the Axum router
6. Implement pagination and filtering
7. Update error response format to match OpenAPI spec

**Files to create:** ~15 handler modules, ~30 DTO modules

**Acceptance Criteria:**
- All endpoints return correct HTTP status codes
- Requests validated against schema
- Responses include TRN identifiers
- Ownership enforced
- Error responses in RFC 7807 format
- API tests passing

---

### Phase 7: Admin Functionality and User Proposal Workflow (NEW)
**Duration:** 2-3 days
**Dependencies:** Phase 6 (API endpoints ready)
**Objective:** Implement admin catalog management and user proposal workflow.

**Tasks:**
1. Create RailwayModelProposal entity and database table
   - proposer_id, proposed_model_data, status, reviewer_id, review_feedback
   - Add deleted_at timestamp (soft delete)

2. Create proposal repository and service layer
   - Insert proposal, update status, fetch pending proposals

3. Create API endpoints:
   - POST /api/v1/users/{userId}/railway-model-proposals (user proposes)
   - GET /api/v1/users/{userId}/railway-model-proposals (user views own)
   - GET /api/v1/admin/railway-model-proposals (admin views all pending)
   - PATCH /api/v1/admin/railway-model-proposals/{proposalId} (approve/reject)

4. Create admin role and authorization checks
   - Add `is_admin` to User entity
   - Admin-only endpoints require role check

5. Implement proposal approval workflow
   - On approval: Create RailwayModel and return ID to proposer
   - On rejection: Store feedback for user to view

6. Create seller favoriting endpoints
   - POST /api/v1/users/{userId}/favorite-sellers/{sellerId}
   - DELETE /api/v1/users/{userId}/favorite-sellers/{sellerId}
   - GET /api/v1/users/{userId}/favorite-sellers

**Files to create/modify:**
- Create: crates/libs/catalog/src/railway_model_proposals/
- Create: crates/services/server/src/handlers/api/admin/
- Modify: users entity to include is_admin flag
- Modify: sellers repository to remove owner_id, add favorite tracking

**Acceptance Criteria:**
- Proposal workflow works end-to-end
- Admin can approve proposals → creates RailwayModel
- Admin can reject proposals → user sees feedback
- Seller favoriting works correctly
- Role-based access control enforced

---

### Phase 8: Testing and Verification
**Duration:** 2-3 days
**Dependencies:** All previous phases
**Objective:** Comprehensive testing and verification.

**Tasks:**
1. Add unit tests for all domain models
   - Validation, serialization, TRN generation
   - RailwayModelProposal status transitions
   - Seller favoriting logic

2. Add integration tests for all repositories
   - Cross-user isolation, FK constraints
   - Soft delete behavior for catalog entities
   - Proposal workflow database operations

3. Add API endpoint tests
   - Happy path, error cases, auth required
   - User proposal submission and viewing
   - Admin proposal approval/rejection
   - Seller favoriting endpoints

4. Add end-to-end tests
   - Create user, login, create collection, add items
   - User submits railway model proposal
   - Admin approves proposal → new model appears in catalog
   - Admin rejects proposal → user sees feedback
   - User favorites and unfavorites sellers

5. Run all existing tests to verify no regressions
6. Update OpenAPI spec documentation
7. Document breaking changes and new features

**Acceptance Criteria:**
- All tests passing (unit, integration, API, E2E)
- Code coverage > 80% for critical paths
- OpenAPI spec matches implementation
- No regressions in existing functionality
- Proposal workflow fully tested
- Soft delete behavior verified

---

## 16. Risks and Breaking Changes

### Breaking Changes

1. **API Path Changes**: Existing `/manufacturers` → `/api/v1/manufacturers`
   - All clients must update API endpoints
   - Consider maintaining `/api/v1-legacy/` routes temporarily for backward compatibility

2. **Authentication Requirement**: New user-owned resources require JWT token
   - Existing clients with no auth support will break
   - Public endpoints (catalog) remain unauthenticated

3. **ID Format Changes**: CatalogItem → RailwayModel ID format changes
   - `marklin_39010_h0` → `marklin_39010` (scale removed from ID)
   - Database migration must handle existing data

4. **Table Renames**: railways → railway_companies, catalog_items → railway_models
   - Any existing integrations referencing old table names will break
   - Database views could provide compatibility layer

5. **Enum Value Changes**: E.g., `NOT_AVAILABLE` → `NOT_APPLICABLE`
   - Existing stored values must be migrated/validated
   - Deserialization should handle both old and new values

### Technical Risks

1. **Database Migration Complexity**: Renaming tables and restructuring composite keys is risky
   - **Mitigation**: Comprehensive test database with large dataset, rollback plan, staging environment validation

2. **Data Loss Risk**: Scale moved from catalog_items to rolling_stocks
   - **Mitigation**: Ensure all existing catalog_items have rolling_stock entries, preserve historical data

3. **Performance Impact**: Adding owner_id to all queries and indexes
   - **Mitigation**: Create strategic indexes, test with realistic dataset sizes

4. **JWT Token Expiration**: Existing sessions will not work
   - **Mitigation**: Clear communication about re-login requirement, mobile app support for token refresh

5. **Foreign Key Constraint Violations**: Cross-user references during import
   - **Mitigation**: Comprehensive referential integrity validation before import, transaction rollback on failure

### Operational Risks

1. **Downtime during Migration**: Large database schema changes may require downtime
   - **Mitigation**: Plan for maintenance window, have rollback procedure, test on staging

2. **Data Integrity**: Ensuring no data loss or corruption during migration
   - **Mitigation**: Backups before migration, verification queries after migration

3. **User Communication**: Users need to know about breaking changes
   - **Mitigation**: Documentation, deprecation warnings, migration guide

---

## 17. Unresolved Questions and Assumptions - RESOLVED

### Decisions Confirmed by Project Team

#### ✅ 1. Seller Ownership - RESOLVED
**Decision**: Sellers are **SHARED** global resources
- Sellers table has NO `owner_id` column
- Users can favorite sellers via new `user_favorite_sellers` join table
- **Implementation**: 
  - `sellers` table: id, name, slug, email, website, is_active, metadata
  - `user_favorite_sellers` table: (user_id, seller_id) - tracks user preferences
  - Endpoints: GET /api/v1/sellers (public list), POST/DELETE /api/v1/users/{userId}/favorite-sellers/{sellerId}

#### ✅ 2. Prototype and FormationCategory Sharing - RESOLVED
**Decision**: 
- **Prototype**: ALWAYS PUBLIC/SHARED (master data, non-private)
  - Remove `is_public` flag; treat as immutable reference catalog
  - Endpoints: GET /api/v1/prototypes (read-only for users)
- **FormationCategory**: User-created with VISIBILITY FLAG
  - Add `is_public` boolean (true = shared, false = user-private)
  - Endpoints: GET/POST /api/v1/users/{userId}/formation-categories

#### ✅ 3. Authentication Strategy - CONFIRMED
**Decision**: JWT with refresh tokens (as planned)
- Access token TTL: 1 hour
- Refresh token TTL: 7 days
- Bearer token in Authorization header
- Proceed with existing assumption

#### ✅ 4. Coupler Types - CONFIRMED
**Decision**: Predefined shared catalog only (non-customizable)
- CouplerType is immutable reference data
- No user customization allowed
- Endpoints: GET /api/v1/coupler-types (read-only)

#### ✅ 5. Existing User Data Migration - OUT OF SCOPE
**Decision**: NO MIGRATION REQUIRED
- Trenako and Rusty Shed are separate systems for now
- No data import from existing single-user Trenako to multi-user version
- Users start fresh with the new multi-user platform
- **Impact**: Phase 7 (Import/Export) is REMOVED

#### ✅ 6. Import/Export - OUT OF SCOPE
**Decision**: Import/Export functionality REMOVED from scope
- Manifest import/export not required for initial multi-user implementation
- API serves as integration point for future Rusty Shed compatibility
- May be added as Phase 9+ in future work
- **Impact**: Phase 7 completely eliminated; reduces scope by 1-2 days

#### ✅ 7. Admin Functionality - NEW FEATURE
**Decision**: Admin can create/edit railway models + USER PROPOSAL WORKFLOW
- **Admin Capability**: POST /api/v1/admin/railway-models (create shared catalog)
- **User Proposal Workflow** (NEW):
  1. Users propose new RailwayModel via POST /api/v1/users/{userId}/railway-model-proposals
  2. Admins review pending proposals via GET /api/v1/admin/railway-model-proposals
  3. Admins approve (creates RailwayModel) or reject with feedback
  4. Users view proposal status and feedback

**New Entity: RailwayModelProposal**
```rust
pub struct RailwayModelProposal {
    pub id: ProposalId,  // UUID
    pub proposer_id: UserId,
    pub manufacturer_id: ManufacturerId,
    pub product_code: String,
    pub railway_id: RailwayId,
    pub category: CatalogItemCategory,
    pub name: LocalizedText,
    pub details: Option<LocalizedText>,
    pub image: Option<String>,
    pub status: ProposalStatus,  // PENDING, APPROVED, REJECTED
    pub reviewer_id: Option<UserId>,  // Admin who reviewed
    pub review_feedback: Option<String>,
    pub metadata: Metadata,
}

pub enum ProposalStatus {
    Pending,
    Approved,
    Rejected,
}
```

**Endpoints Added**:
- POST /api/v1/users/{userId}/railway-model-proposals (user proposes)
- GET /api/v1/users/{userId}/railway-model-proposals (user views own)
- GET /api/v1/admin/railway-model-proposals (admin views all pending)
- PATCH /api/v1/admin/railway-model-proposals/{proposalId} (admin approves/rejects)

#### ✅ 8. Soft vs. Hard Deletes - RESOLVED
**Decision**: MIXED approach
- **Shared Catalog Entities** (Manufacturer, RailwayCompany, RailwayModel, RollingStock, Decoder, TrackProduct, CouplerType, Prototype, Seller):
  - Use SOFT DELETE via `deleted_at` TIMESTAMP column
  - Prevents accidental deletion of referenced entities
  - Queries filter: `WHERE deleted_at IS NULL`
  - Admin recovery possible
  
- **User Data Entities** (Collection, CollectionItem, OwnedRollingStock, MaintenanceCard, TrackInventory, TrainFormation, Wishlist, DigitalRollingStock, FormationCategory):
  - Use HARD DELETE (cascade per foreign key settings)
  - User data deletion is permanent
  - Transactions provide atomicity guarantee

**Database Changes**:
```sql
-- Add deleted_at to shared catalog tables
ALTER TABLE manufacturers ADD COLUMN deleted_at TIMESTAMP;
ALTER TABLE railway_companies ADD COLUMN deleted_at TIMESTAMP;
ALTER TABLE scales ADD COLUMN deleted_at TIMESTAMP;
ALTER TABLE railway_models ADD COLUMN deleted_at TIMESTAMP;
ALTER TABLE rolling_stocks ADD COLUMN deleted_at TIMESTAMP;
ALTER TABLE decoders ADD COLUMN deleted_at TIMESTAMP;
ALTER TABLE track_products ADD COLUMN deleted_at TIMESTAMP;
ALTER TABLE coupler_types ADD COLUMN deleted_at TIMESTAMP;
ALTER TABLE prototypes ADD COLUMN deleted_at TIMESTAMP;
ALTER TABLE sellers ADD COLUMN deleted_at TIMESTAMP;

-- Query pattern
SELECT * FROM manufacturers WHERE deleted_at IS NULL;

-- Foreign key constraint remains valid even if referenced row is "deleted"
-- Prevents cascading deletions and data loss
```

---

### Confirmed Assumptions (10 Total)

1. ✅ All new tables follow Metadata pattern (created_at, last_modified_at, version)
2. ✅ User passwords stored as bcrypt hashes, never exposed in API
3. ✅ TRN identifiers computed/serialized in API layer, not database primary keys
4. ✅ All user-owned resources enforce ownership at database (FK) and application level
5. ✅ Shared catalog entities are read-only for normal users (no PUT/DELETE)
6. ✅ Pagination defaults: 20 items per page, max 100
7. ✅ All timestamps are UTC
8. ✅ All monetary values stored as integers (cents), serialized with currency code
9. ✅ LocalizedText always includes English; other languages optional
10. ✅ Seller favoriting is per-user preference, not ownership (no access control)

---

## 18. Final Implementation Checklist

Before merging implementation to main branch, verify:

### Code Quality
- [ ] All code compiles with `cargo build`
- [ ] All tests pass: `cargo make test`
- [ ] No clippy warnings: `cargo make clippy`
- [ ] Code formatted: `cargo make fmt-check`
- [ ] Code coverage > 80% for new code
- [ ] No unwrap() calls in production code (use ? or proper error handling)

### Database
- [ ] Migration files modify only existing files (no new migration files created)
- [ ] Database schema matches target design document
- [ ] All foreign keys have correct ON DELETE/ON UPDATE behavior
- [ ] Unique constraints for all identifiers
- [ ] Indexes created for performance-critical queries
- [ ] Test database can be freshly created and migrated successfully

### API
- [ ] All endpoints implemented and working
- [ ] OpenAPI spec matches implementation
- [ ] All endpoints require auth where specified
- [ ] Ownership enforcement working (cross-user isolation verified)
- [ ] Error responses in RFC 7807 format
- [ ] All 25+ entities have endpoints

### Domain Models
- [ ] All target entities implemented
- [ ] All fields per JSON schema present
- [ ] Serialization/deserialization round-trip verified
- [ ] Validation rules enforced
- [ ] TRN generation and parsing working

### Authentication
- [ ] JWT token issued on login
- [ ] JWT signature validated on protected endpoints
- [ ] Token expiration enforced
- [ ] Refresh token working
- [ ] AuthContext extractor available to handlers

### Admin Functionality
- [ ] RailwayModelProposal entity implemented with status tracking
- [ ] User proposal submission working (POST /api/v1/users/{userId}/railway-model-proposals)
- [ ] Admin proposal review working (GET /api/v1/admin/railway-model-proposals)
- [ ] Admin approval creates RailwayModel correctly
- [ ] Admin rejection stores feedback for user
- [ ] Soft delete working for catalog entities (deleted_at timestamp)
- [ ] Admin role and authorization working

### Seller Favoriting
- [ ] Sellers table has no owner_id (shared)
- [ ] user_favorite_sellers join table working
- [ ] Add/remove favorite endpoints working
- [ ] User can view their favorite sellers

### Testing
- [ ] Unit tests for all domain models
- [ ] Integration tests for all repositories
- [ ] API endpoint tests (all CRUD, auth, error cases)
- [ ] Proposal workflow tests
- [ ] Cross-user isolation tests
- [ ] FK constraint tests
- [ ] E2E flow tests
- [ ] Soft delete behavior verified

### Documentation
- [ ] OpenAPI spec updated and validated
- [ ] Admin API endpoints documented
- [ ] User proposal workflow documented
- [ ] Breaking changes documented
- [ ] README updated with new API examples
- [ ] Code comments explain non-obvious logic

### Backward Compatibility
- [ ] No data loss during migration
- [ ] Existing tests still pass
- [ ] Soft delete prevents accidental data loss
- [ ] Rollback procedure documented

---

## 19. Summary and Next Steps

This migration plan transforms Trenako from a single-user catalog application into a multi-user platform with comprehensive user-owned data management, admin controls, and user contribution workflows.

**Key Architectural Changes:**
1. Add authentication (JWT) and authorization (user ownership)
2. Create 25+ new domain entities and database tables
3. Rename/restructure existing entities to match target schema
4. Implement TRN identifier system for all entities
5. Add admin functionality for railroad model approvals
6. Add user proposal workflow for community contributions
7. Implement soft deletes for catalog data integrity
8. Add seller favoriting system (users can favorite shared sellers)

**Implementation Approach:**
- 8 phases, ordered to minimize risk and maximize parallel work
- Phase 1 (OpenAPI) defines the contract before implementation
- Phases 2-3 establish multi-user foundation
- Phases 4-6 implement business logic and APIs
- Phase 7 add admin and proposal workflow
- Phase 8 comprehensive testing and verification

**Success Criteria:**
- All 25+ entities implemented with full CRUD APIs
- Multi-user isolation enforced at database and application level
- Proposal workflow fully functional (users propose, admins approve)
- Soft delete for catalog prevents accidental data loss
- 80%+ test coverage, zero regressions
- OpenAPI spec matches implementation
- Zero data loss during migration

**Next Steps for Implementation Agent:**
1. Review this migration plan for accuracy and completeness
2. Raise any questions about unclear sections before starting Phase 1
3. Begin with Phase 1 (OpenAPI Alignment) as the first implementation task
4. Follow the 8-phase breakdown for structured progress
5. Run the final checklist before marking migration complete

---

**Document Version:** 1.0
**Last Updated:** [Current Date]
**Status:** Migration Planning Complete - Ready for Implementation
**Review Status:** Awaiting implementation team review and questions

