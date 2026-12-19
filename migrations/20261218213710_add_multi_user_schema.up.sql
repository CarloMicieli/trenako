CREATE EXTENSION IF NOT EXISTS pgcrypto;

CREATE TABLE IF NOT EXISTS public.users (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    username VARCHAR(255) NOT NULL,
    email VARCHAR(255) NOT NULL,
    password_hash VARCHAR(255) NOT NULL,
    first_name VARCHAR(255),
    last_name VARCHAR(255),
    country_code VARCHAR(3),
    language_preference VARCHAR(5) NOT NULL DEFAULT 'en',
    role VARCHAR(20) NOT NULL DEFAULT 'USER',
    status VARCHAR(20) NOT NULL DEFAULT 'ACTIVE',
    is_admin BOOLEAN NOT NULL DEFAULT FALSE,
    is_active BOOLEAN NOT NULL DEFAULT TRUE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    last_modified_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    version INTEGER NOT NULL DEFAULT 1,
    CONSTRAINT "UK_users_username" UNIQUE (username),
    CONSTRAINT "UK_users_email" UNIQUE (email),
    CONSTRAINT "CHK_users_username_length" CHECK (LENGTH(username) >= 3),
    CONSTRAINT "CHK_users_created_before_modified" CHECK (created_at <= last_modified_at)
);

CREATE TABLE IF NOT EXISTS public.collections (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    owner_id UUID NOT NULL REFERENCES public.users(id) ON DELETE CASCADE,
    name VARCHAR(255) NOT NULL,
    description TEXT,
    is_default BOOLEAN NOT NULL DEFAULT FALSE,
    is_public BOOLEAN NOT NULL DEFAULT FALSE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    last_modified_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    version INTEGER NOT NULL DEFAULT 1,
    CONSTRAINT "UK_collections_owner_name" UNIQUE (owner_id, name),
    CONSTRAINT "CHK_collections_created_before_modified" CHECK (created_at <= last_modified_at)
);

CREATE INDEX IF NOT EXISTS idx_collections_owner_id ON public.collections(owner_id);

CREATE TABLE IF NOT EXISTS public.collection_items (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    owner_id UUID NOT NULL REFERENCES public.users(id) ON DELETE CASCADE,
    collection_id UUID NOT NULL REFERENCES public.collections(id) ON DELETE CASCADE,
    railway_model_id VARCHAR(76) NOT NULL REFERENCES public.catalog_items(catalog_item_id) ON DELETE RESTRICT,
    added_date DATE NOT NULL DEFAULT CURRENT_DATE,
    removed_date DATE,
    purchase_condition VARCHAR(50),
    model_condition VARCHAR(50),
    box_condition VARCHAR(50),
    notes TEXT,
    purchase_price_amount NUMERIC(12, 2),
    purchase_price_currency CHAR(3),
    sale_price_amount NUMERIC(12, 2),
    sale_price_currency CHAR(3),
    created_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    last_modified_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    version INTEGER NOT NULL DEFAULT 1,
    CONSTRAINT "CHK_collection_items_dates" CHECK (removed_date IS NULL OR removed_date >= added_date),
    CONSTRAINT "CHK_collection_items_created_before_modified" CHECK (created_at <= last_modified_at)
);

CREATE INDEX IF NOT EXISTS idx_collection_items_owner_id ON public.collection_items(owner_id);
CREATE INDEX IF NOT EXISTS idx_collection_items_collection_id ON public.collection_items(collection_id);

CREATE TABLE IF NOT EXISTS public.owned_rolling_stocks (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    owner_id UUID NOT NULL REFERENCES public.users(id) ON DELETE CASCADE,
    collection_item_id UUID NOT NULL REFERENCES public.collection_items(id) ON DELETE CASCADE,
    rolling_stock_id UUID REFERENCES public.rolling_stocks(rolling_stock_id) ON DELETE RESTRICT,
    notes TEXT,
    dcc_address SMALLINT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    last_modified_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    version INTEGER NOT NULL DEFAULT 1,
    CONSTRAINT "CHK_owned_rolling_stocks_dcc_address" CHECK (dcc_address IS NULL OR dcc_address BETWEEN 1 AND 10239)
);

CREATE INDEX IF NOT EXISTS idx_owned_rolling_stocks_owner_id ON public.owned_rolling_stocks(owner_id);

CREATE TABLE IF NOT EXISTS public.sellers (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name VARCHAR(255) NOT NULL,
    slug VARCHAR(255) NOT NULL UNIQUE,
    email VARCHAR(255),
    website VARCHAR(255),
    is_active BOOLEAN NOT NULL DEFAULT TRUE,
    deleted_at TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    last_modified_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    version INTEGER NOT NULL DEFAULT 1
);

CREATE TABLE IF NOT EXISTS public.user_favorite_sellers (
    user_id UUID NOT NULL REFERENCES public.users(id) ON DELETE CASCADE,
    seller_id UUID NOT NULL REFERENCES public.sellers(id) ON DELETE CASCADE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    PRIMARY KEY (user_id, seller_id)
);

CREATE TABLE IF NOT EXISTS public.railway_model_proposals (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    proposer_id UUID NOT NULL REFERENCES public.users(id) ON DELETE CASCADE,
    manufacturer_id VARCHAR(50) NOT NULL REFERENCES public.manufacturers(manufacturer_id) ON DELETE RESTRICT,
    product_code VARCHAR(255) NOT NULL,
    railway_id VARCHAR(50) NOT NULL REFERENCES public.railways(railway_id) ON DELETE RESTRICT,
    category VARCHAR(50) NOT NULL,
    name JSONB NOT NULL,
    details JSONB,
    image VARCHAR(255),
    status VARCHAR(20) NOT NULL DEFAULT 'PENDING',
    reviewer_id UUID REFERENCES public.users(id) ON DELETE SET NULL,
    review_feedback TEXT,
    deleted_at TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    last_modified_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    version INTEGER NOT NULL DEFAULT 1,
    CONSTRAINT "CHK_railway_model_proposals_status" CHECK (status IN ('PENDING', 'APPROVED', 'REJECTED'))
);

ALTER TABLE public.manufacturers ADD COLUMN IF NOT EXISTS deleted_at TIMESTAMPTZ;
ALTER TABLE public.railways ADD COLUMN IF NOT EXISTS deleted_at TIMESTAMPTZ;
ALTER TABLE public.scales ADD COLUMN IF NOT EXISTS deleted_at TIMESTAMPTZ;
ALTER TABLE public.catalog_items ADD COLUMN IF NOT EXISTS deleted_at TIMESTAMPTZ;
ALTER TABLE public.rolling_stocks ADD COLUMN IF NOT EXISTS deleted_at TIMESTAMPTZ;
