[Back to Index](00-INDEX.md) | [Next Document →](#)

# REST API Endpoint Plan

---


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


---

[Back to Index](00-INDEX.md)
