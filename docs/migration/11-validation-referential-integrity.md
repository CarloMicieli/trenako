[Back to Index](00-INDEX.md) | [Next Document →](#)

# Referential Integrity and Validation

---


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


---

[Back to Index](00-INDEX.md)
