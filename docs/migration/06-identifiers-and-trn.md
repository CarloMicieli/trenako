[Back to Index](00-INDEX.md) | [Next Document →](#)

# Identifier and TRN Strategy

---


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


---

[Back to Index](00-INDEX.md)
