[Back to Index](00-INDEX.md) | [Next Document →](#)

# OpenAPI Specification & Assessment

---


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


---

[Back to Index](00-INDEX.md)
