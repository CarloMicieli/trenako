ALTER TABLE public.owned_rolling_stocks
    ADD COLUMN IF NOT EXISTS installed_decoder_id VARCHAR(255),
    ADD COLUMN IF NOT EXISTS current_coupler_id VARCHAR(255);

ALTER TABLE public.track_products
    ADD COLUMN IF NOT EXISTS image VARCHAR(255);

ALTER TABLE public.collection_items
    ALTER COLUMN purchase_price_amount TYPE BIGINT USING ROUND(purchase_price_amount * 100)::BIGINT,
    ALTER COLUMN sale_price_amount TYPE BIGINT USING ROUND(sale_price_amount * 100)::BIGINT;
ALTER TABLE public.maintenance_events
    ALTER COLUMN cost_amount TYPE BIGINT USING ROUND(cost_amount * 100)::BIGINT;
ALTER TABLE public.track_purchases
    ALTER COLUMN price_amount TYPE BIGINT USING ROUND(price_amount * 100)::BIGINT;

ALTER TABLE public.collection_items
    ADD CONSTRAINT "UK_collection_items_id_owner" UNIQUE (id, owner_id);
ALTER TABLE public.owned_rolling_stocks
    ADD CONSTRAINT "UK_owned_rolling_stocks_id_owner" UNIQUE (id, owner_id);
ALTER TABLE public.maintenance_cards
    ADD CONSTRAINT "UK_maintenance_cards_id_owner" UNIQUE (id, owner_id);
ALTER TABLE public.track_inventories
    ADD CONSTRAINT "UK_track_inventories_id_owner" UNIQUE (id, owner_id);
ALTER TABLE public.train_formations
    ADD CONSTRAINT "UK_train_formations_id_owner" UNIQUE (id, owner_id);
ALTER TABLE public.wishlists
    ADD CONSTRAINT "UK_wishlists_id_owner" UNIQUE (id, owner_id);

ALTER TABLE public.owned_rolling_stocks
    ADD CONSTRAINT "FK_owned_rolling_stocks_collection_owner"
        FOREIGN KEY (collection_item_id, owner_id)
        REFERENCES public.collection_items(id, owner_id) ON DELETE CASCADE;
ALTER TABLE public.maintenance_cards
    ADD CONSTRAINT "FK_maintenance_cards_collection_owner"
        FOREIGN KEY (collection_item_id, owner_id)
        REFERENCES public.collection_items(id, owner_id) ON DELETE CASCADE,
    ADD CONSTRAINT "FK_maintenance_cards_owned_stock_owner"
        FOREIGN KEY (owned_rolling_stock_id, owner_id)
        REFERENCES public.owned_rolling_stocks(id, owner_id) ON DELETE CASCADE;
ALTER TABLE public.maintenance_events
    ADD CONSTRAINT "FK_maintenance_events_card_owner"
        FOREIGN KEY (maintenance_card_id, owner_id)
        REFERENCES public.maintenance_cards(id, owner_id) ON DELETE CASCADE;
ALTER TABLE public.track_inventory_items
    ADD CONSTRAINT "FK_track_items_inventory_owner"
        FOREIGN KEY (track_inventory_id, owner_id)
        REFERENCES public.track_inventories(id, owner_id) ON DELETE CASCADE;
ALTER TABLE public.track_purchases
    ADD CONSTRAINT "FK_track_purchases_inventory_owner"
        FOREIGN KEY (track_inventory_id, owner_id)
        REFERENCES public.track_inventories(id, owner_id) ON DELETE CASCADE;
ALTER TABLE public.formation_elements
    ADD CONSTRAINT "FK_formation_elements_formation_owner"
        FOREIGN KEY (train_formation_id, owner_id)
        REFERENCES public.train_formations(id, owner_id) ON DELETE CASCADE,
    ADD CONSTRAINT "FK_formation_elements_stock_owner"
        FOREIGN KEY (owned_rolling_stock_id, owner_id)
        REFERENCES public.owned_rolling_stocks(id, owner_id) ON DELETE SET NULL,
    ADD CONSTRAINT "CHK_formation_elements_traction"
        CHECK (traction_override IS NULL OR traction_override IN (-1, 0, 1));
ALTER TABLE public.wishlist_items
    ADD CONSTRAINT "FK_wishlist_items_wishlist_owner"
        FOREIGN KEY (wishlist_id, owner_id)
        REFERENCES public.wishlists(id, owner_id) ON DELETE CASCADE;
ALTER TABLE public.digital_rolling_stocks
    ADD CONSTRAINT "FK_digital_rolling_stocks_owned_stock_owner"
        FOREIGN KEY (owned_rolling_stock_id, owner_id)
        REFERENCES public.owned_rolling_stocks(id, owner_id) ON DELETE SET NULL;

CREATE INDEX IF NOT EXISTS idx_shared_manufacturers_active ON public.manufacturers(deleted_at);
CREATE INDEX IF NOT EXISTS idx_shared_railways_active ON public.railways(deleted_at);
CREATE INDEX IF NOT EXISTS idx_shared_scales_active ON public.scales(deleted_at);
CREATE INDEX IF NOT EXISTS idx_shared_catalog_items_active ON public.catalog_items(deleted_at);
CREATE INDEX IF NOT EXISTS idx_shared_rolling_stocks_active ON public.rolling_stocks(deleted_at);
CREATE INDEX IF NOT EXISTS idx_shared_track_products_active ON public.track_products(deleted_at);
CREATE INDEX IF NOT EXISTS idx_shared_decoders_active ON public.decoders(deleted_at);
CREATE INDEX IF NOT EXISTS idx_shared_coupler_types_active ON public.coupler_types(deleted_at);
CREATE INDEX IF NOT EXISTS idx_shared_prototypes_active ON public.prototypes(deleted_at);
CREATE INDEX IF NOT EXISTS idx_shared_sellers_active ON public.sellers(deleted_at);
