[Back to Index](00-INDEX.md) | [Next Document →](#)

# Risks and Breaking Changes

---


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


---

[Back to Index](00-INDEX.md)
