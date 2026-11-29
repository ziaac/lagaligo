-- Skeleton table read by GET /api/health.
CREATE TABLE IF NOT EXISTS app_meta (
  key   text PRIMARY KEY,
  value text NOT NULL
);

INSERT INTO app_meta (key, value) VALUES ('schema_version', '1')
  ON CONFLICT (key) DO NOTHING;
