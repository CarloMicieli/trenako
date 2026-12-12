[Back to Index](00-INDEX.md) | [Next Document →](#)

# Multi-User Architecture and Ownership Matrix

---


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


---

[Back to Index](00-INDEX.md)
