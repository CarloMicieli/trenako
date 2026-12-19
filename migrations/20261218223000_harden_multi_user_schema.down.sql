DROP INDEX IF EXISTS public.idx_shared_sellers_active;
DROP INDEX IF EXISTS public.idx_shared_prototypes_active;
DROP INDEX IF EXISTS public.idx_shared_coupler_types_active;
DROP INDEX IF EXISTS public.idx_shared_decoders_active;
DROP INDEX IF EXISTS public.idx_shared_track_products_active;
DROP INDEX IF EXISTS public.idx_shared_rolling_stocks_active;
DROP INDEX IF EXISTS public.idx_shared_catalog_items_active;
DROP INDEX IF EXISTS public.idx_shared_scales_active;
DROP INDEX IF EXISTS public.idx_shared_railways_active;
DROP INDEX IF EXISTS public.idx_shared_manufacturers_active;

ALTER TABLE public.digital_rolling_stocks
    DROP CONSTRAINT IF EXISTS "FK_digital_rolling_stocks_owned_stock_owner";
ALTER TABLE public.wishlist_items
    DROP CONSTRAINT IF EXISTS "FK_wishlist_items_wishlist_owner";
ALTER TABLE public.formation_elements
    DROP CONSTRAINT IF EXISTS "CHK_formation_elements_traction",
    DROP CONSTRAINT IF EXISTS "FK_formation_elements_stock_owner",
    DROP CONSTRAINT IF EXISTS "FK_formation_elements_formation_owner";
ALTER TABLE public.track_purchases
    DROP CONSTRAINT IF EXISTS "FK_track_purchases_inventory_owner";
ALTER TABLE public.track_inventory_items
    DROP CONSTRAINT IF EXISTS "FK_track_items_inventory_owner";
ALTER TABLE public.maintenance_events
    DROP CONSTRAINT IF EXISTS "FK_maintenance_events_card_owner";
ALTER TABLE public.maintenance_cards
    DROP CONSTRAINT IF EXISTS "FK_maintenance_cards_owned_stock_owner",
    DROP CONSTRAINT IF EXISTS "FK_maintenance_cards_collection_owner";
ALTER TABLE public.owned_rolling_stocks
    DROP CONSTRAINT IF EXISTS "FK_owned_rolling_stocks_collection_owner";

ALTER TABLE public.wishlists
    DROP CONSTRAINT IF EXISTS "UK_wishlists_id_owner";
ALTER TABLE public.train_formations
    DROP CONSTRAINT IF EXISTS "UK_train_formations_id_owner";
ALTER TABLE public.track_inventories
    DROP CONSTRAINT IF EXISTS "UK_track_inventories_id_owner";
ALTER TABLE public.maintenance_cards
    DROP CONSTRAINT IF EXISTS "UK_maintenance_cards_id_owner";
ALTER TABLE public.owned_rolling_stocks
    DROP CONSTRAINT IF EXISTS "UK_owned_rolling_stocks_id_owner";
ALTER TABLE public.collection_items
    DROP CONSTRAINT IF EXISTS "UK_collection_items_id_owner";

ALTER TABLE public.track_products DROP COLUMN IF EXISTS image;
ALTER TABLE public.owned_rolling_stocks
    DROP COLUMN IF EXISTS current_coupler_id,
    DROP COLUMN IF EXISTS installed_decoder_id;

ALTER TABLE public.track_purchases
    ALTER COLUMN price_amount TYPE NUMERIC(12, 2) USING (price_amount::NUMERIC / 100);
ALTER TABLE public.maintenance_events
    ALTER COLUMN cost_amount TYPE NUMERIC(12, 2) USING (cost_amount::NUMERIC / 100);
ALTER TABLE public.collection_items
    ALTER COLUMN purchase_price_amount TYPE NUMERIC(12, 2) USING (purchase_price_amount::NUMERIC / 100),
    ALTER COLUMN sale_price_amount TYPE NUMERIC(12, 2) USING (sale_price_amount::NUMERIC / 100);
