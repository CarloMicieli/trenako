[Back to Index](00-INDEX.md) | [Next Document →](#)

# Database Migration Plan

---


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


---

[Back to Index](00-INDEX.md)
