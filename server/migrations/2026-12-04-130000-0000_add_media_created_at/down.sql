DROP INDEX IF EXISTS media_created_at_idx;
ALTER TABLE media DROP COLUMN IF EXISTS created_at;
