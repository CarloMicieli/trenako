ALTER TABLE public.rolling_stocks DROP COLUMN IF EXISTS deleted_at;
ALTER TABLE public.catalog_items DROP COLUMN IF EXISTS deleted_at;
ALTER TABLE public.scales DROP COLUMN IF EXISTS deleted_at;
ALTER TABLE public.railways DROP COLUMN IF EXISTS deleted_at;
ALTER TABLE public.manufacturers DROP COLUMN IF EXISTS deleted_at;

DROP TABLE IF EXISTS public.railway_model_proposals;
DROP TABLE IF EXISTS public.user_favorite_sellers;
DROP TABLE IF EXISTS public.sellers;
DROP TABLE IF EXISTS public.owned_rolling_stocks;
DROP TABLE IF EXISTS public.collection_items;
DROP TABLE IF EXISTS public.collections;
DROP TABLE IF EXISTS public.users;
