[Back to Index](00-INDEX.md) | [Next Document →](#)

# Testing Strategy

---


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


---

[Back to Index](00-INDEX.md)
