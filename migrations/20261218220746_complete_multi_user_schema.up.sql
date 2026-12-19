ALTER TABLE public.rolling_stocks
    ADD COLUMN IF NOT EXISTS scale_id VARCHAR(25),
    ADD COLUMN IF NOT EXISTS id_external VARCHAR(255);

DO $$
BEGIN
    IF NOT EXISTS (
        SELECT 1 FROM pg_constraint
        WHERE conname = 'FK_rolling_stocks_scales'
    ) THEN
        ALTER TABLE public.rolling_stocks
            ADD CONSTRAINT "FK_rolling_stocks_scales"
            FOREIGN KEY (scale_id) REFERENCES public.scales(scale_id) ON DELETE RESTRICT;
    END IF;
END $$;

CREATE OR REPLACE VIEW public.railway_models AS
SELECT
    catalog_item_id AS id,
    manufacturer_id,
    item_number,
    scale_id,
    category,
    NULL::varchar AS name_de,
    NULL::varchar AS name_en,
    NULL::varchar AS name_fr,
    NULL::varchar AS name_it,
    description_de,
    description_en,
    description_fr,
    description_it,
    availability_status,
    created_at,
    last_modified_at,
    version,
    deleted_at
FROM public.catalog_items;

CREATE TABLE IF NOT EXISTS public.maintenance_cards (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    owner_id UUID NOT NULL REFERENCES public.users(id) ON DELETE CASCADE,
    collection_item_id UUID REFERENCES public.collection_items(id) ON DELETE CASCADE,
    owned_rolling_stock_id UUID REFERENCES public.owned_rolling_stocks(id) ON DELETE CASCADE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    last_modified_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    version INTEGER NOT NULL DEFAULT 1,
    CONSTRAINT "CHK_maintenance_cards_reference" CHECK (
        collection_item_id IS NOT NULL OR owned_rolling_stock_id IS NOT NULL
    )
);

CREATE TABLE IF NOT EXISTS public.maintenance_events (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    owner_id UUID NOT NULL REFERENCES public.users(id) ON DELETE CASCADE,
    maintenance_card_id UUID NOT NULL REFERENCES public.maintenance_cards(id) ON DELETE CASCADE,
    event_type VARCHAR(50) NOT NULL,
    performed_date DATE NOT NULL,
    performed_by VARCHAR(255),
    notes TEXT,
    cost_amount NUMERIC(12, 2),
    cost_currency CHAR(3),
    created_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    last_modified_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    version INTEGER NOT NULL DEFAULT 1
);

CREATE TABLE IF NOT EXISTS public.track_products (
    manufacturer_id VARCHAR(50) NOT NULL REFERENCES public.manufacturers(manufacturer_id) ON DELETE RESTRICT,
    product_code VARCHAR(255) NOT NULL,
    name JSONB NOT NULL,
    description JSONB,
    details JSONB,
    track_type VARCHAR(50),
    length NUMERIC(10, 2),
    radius NUMERIC(10, 2),
    deleted_at TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    last_modified_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    version INTEGER NOT NULL DEFAULT 1,
    PRIMARY KEY (manufacturer_id, product_code)
);

CREATE TABLE IF NOT EXISTS public.track_inventories (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    owner_id UUID NOT NULL REFERENCES public.users(id) ON DELETE CASCADE,
    name VARCHAR(255) NOT NULL,
    description TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    last_modified_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    version INTEGER NOT NULL DEFAULT 1,
    UNIQUE (owner_id, name)
);

CREATE TABLE IF NOT EXISTS public.track_inventory_items (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    owner_id UUID NOT NULL REFERENCES public.users(id) ON DELETE CASCADE,
    track_inventory_id UUID NOT NULL REFERENCES public.track_inventories(id) ON DELETE CASCADE,
    manufacturer_id VARCHAR(50),
    product_code VARCHAR(255),
    quantity INTEGER NOT NULL DEFAULT 1 CHECK (quantity >= 0),
    created_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    last_modified_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    version INTEGER NOT NULL DEFAULT 1,
    FOREIGN KEY (manufacturer_id, product_code)
        REFERENCES public.track_products(manufacturer_id, product_code) ON DELETE RESTRICT
);

CREATE TABLE IF NOT EXISTS public.track_purchases (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    owner_id UUID NOT NULL REFERENCES public.users(id) ON DELETE CASCADE,
    track_inventory_id UUID NOT NULL REFERENCES public.track_inventories(id) ON DELETE CASCADE,
    purchase_date DATE NOT NULL,
    seller_id UUID REFERENCES public.sellers(id) ON DELETE SET NULL,
    price_amount NUMERIC(12, 2),
    price_currency CHAR(3),
    created_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    last_modified_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    version INTEGER NOT NULL DEFAULT 1
);

CREATE TABLE IF NOT EXISTS public.prototypes (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name JSONB NOT NULL,
    description JSONB,
    deleted_at TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    last_modified_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    version INTEGER NOT NULL DEFAULT 1
);

CREATE TABLE IF NOT EXISTS public.formation_categories (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    owner_id UUID REFERENCES public.users(id) ON DELETE CASCADE,
    name VARCHAR(255) NOT NULL,
    is_public BOOLEAN NOT NULL DEFAULT FALSE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    last_modified_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    version INTEGER NOT NULL DEFAULT 1
);

CREATE TABLE IF NOT EXISTS public.train_formations (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    owner_id UUID NOT NULL REFERENCES public.users(id) ON DELETE CASCADE,
    formation_category_id UUID REFERENCES public.formation_categories(id) ON DELETE SET NULL,
    name VARCHAR(255) NOT NULL,
    description TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    last_modified_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    version INTEGER NOT NULL DEFAULT 1
);

CREATE TABLE IF NOT EXISTS public.formation_elements (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    owner_id UUID NOT NULL REFERENCES public.users(id) ON DELETE CASCADE,
    train_formation_id UUID NOT NULL REFERENCES public.train_formations(id) ON DELETE CASCADE,
    prototype_id UUID REFERENCES public.prototypes(id) ON DELETE RESTRICT,
    owned_rolling_stock_id UUID REFERENCES public.owned_rolling_stocks(id) ON DELETE SET NULL,
    position_order INTEGER NOT NULL DEFAULT 0,
    traction_override INTEGER,
    created_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    last_modified_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    version INTEGER NOT NULL DEFAULT 1,
    UNIQUE (train_formation_id, position_order)
);

CREATE TABLE IF NOT EXISTS public.wishlists (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    owner_id UUID NOT NULL REFERENCES public.users(id) ON DELETE CASCADE,
    name VARCHAR(255) NOT NULL,
    description TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    last_modified_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    version INTEGER NOT NULL DEFAULT 1,
    UNIQUE (owner_id, name)
);

CREATE TABLE IF NOT EXISTS public.wishlist_items (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    owner_id UUID NOT NULL REFERENCES public.users(id) ON DELETE CASCADE,
    wishlist_id UUID NOT NULL REFERENCES public.wishlists(id) ON DELETE CASCADE,
    railway_model_id VARCHAR(76) REFERENCES public.catalog_items(catalog_item_id) ON DELETE RESTRICT,
    status VARCHAR(20) NOT NULL DEFAULT 'WANTED',
    priority VARCHAR(20) NOT NULL DEFAULT 'NORMAL',
    notes TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    last_modified_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    version INTEGER NOT NULL DEFAULT 1,
    CONSTRAINT "CHK_wishlist_items_status" CHECK (status IN ('WANTED', 'ON_ORDER', 'PURCHASED', 'IGNORED')),
    CONSTRAINT "CHK_wishlist_items_priority" CHECK (priority IN ('LOW', 'NORMAL', 'HIGH'))
);

CREATE TABLE IF NOT EXISTS public.decoders (
    manufacturer_id VARCHAR(50) NOT NULL REFERENCES public.manufacturers(manufacturer_id) ON DELETE RESTRICT,
    product_code VARCHAR(255) NOT NULL,
    name VARCHAR(255) NOT NULL,
    protocol VARCHAR(50),
    interface VARCHAR(50),
    deleted_at TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    last_modified_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    version INTEGER NOT NULL DEFAULT 1,
    PRIMARY KEY (manufacturer_id, product_code)
);

CREATE TABLE IF NOT EXISTS public.coupler_types (
    manufacturer_id VARCHAR(50) NOT NULL REFERENCES public.manufacturers(manufacturer_id) ON DELETE RESTRICT,
    slug VARCHAR(255) NOT NULL,
    name VARCHAR(255) NOT NULL,
    deleted_at TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    last_modified_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    version INTEGER NOT NULL DEFAULT 1,
    PRIMARY KEY (manufacturer_id, slug)
);

CREATE TABLE IF NOT EXISTS public.digital_rolling_stocks (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    owner_id UUID NOT NULL REFERENCES public.users(id) ON DELETE CASCADE,
    owned_rolling_stock_id UUID REFERENCES public.owned_rolling_stocks(id) ON DELETE SET NULL,
    decoder_manufacturer_id VARCHAR(50),
    decoder_product_code VARCHAR(255),
    dcc_address SMALLINT CHECK (dcc_address IS NULL OR dcc_address BETWEEN 1 AND 10239),
    created_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    last_modified_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    version INTEGER NOT NULL DEFAULT 1,
    FOREIGN KEY (decoder_manufacturer_id, decoder_product_code)
        REFERENCES public.decoders(manufacturer_id, product_code) ON DELETE RESTRICT
);

CREATE INDEX IF NOT EXISTS idx_maintenance_cards_owner_id ON public.maintenance_cards(owner_id);
CREATE INDEX IF NOT EXISTS idx_maintenance_events_owner_id ON public.maintenance_events(owner_id);
CREATE INDEX IF NOT EXISTS idx_track_inventories_owner_id ON public.track_inventories(owner_id);
CREATE INDEX IF NOT EXISTS idx_track_inventory_items_owner_id ON public.track_inventory_items(owner_id);
CREATE INDEX IF NOT EXISTS idx_track_purchases_owner_id ON public.track_purchases(owner_id);
CREATE INDEX IF NOT EXISTS idx_formation_categories_owner_id ON public.formation_categories(owner_id);
CREATE INDEX IF NOT EXISTS idx_train_formations_owner_id ON public.train_formations(owner_id);
CREATE INDEX IF NOT EXISTS idx_wishlists_owner_id ON public.wishlists(owner_id);
CREATE INDEX IF NOT EXISTS idx_wishlist_items_owner_id ON public.wishlist_items(owner_id);
CREATE INDEX IF NOT EXISTS idx_digital_rolling_stocks_owner_id ON public.digital_rolling_stocks(owner_id);
