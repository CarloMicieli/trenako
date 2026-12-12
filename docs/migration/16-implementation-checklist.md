[Back to Index](00-INDEX.md) | [Next Document →](#)

# Final Implementation Checklist

---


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


---

[Back to Index](00-INDEX.md)
