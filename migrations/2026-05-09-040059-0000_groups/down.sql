-- This file should undo anything in `up.sql`
DROP TABLE IF EXISTS groups;
DROP INDEX IF EXISTS group_id_key;
DROP TYPE IF EXISTS "GroupType";
