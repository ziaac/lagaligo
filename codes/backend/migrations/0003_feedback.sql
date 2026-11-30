-- Reader feedback. Safe to run on a database that already holds the lexicon: it only adds two tables.
-- `feedback` holds what the reader wrote. It has no address, no hash of an address, and no user agent.
-- `feedback_attempts` holds a keyed hash of the client address and the time, for the rate limit only.
-- Rows older than 24 hours are deleted by the application on every attempt.
CREATE TABLE IF NOT EXISTS feedback (
  id          bigserial PRIMARY KEY,
  created_at  timestamptz NOT NULL DEFAULT now(),
  kind        text NOT NULL CHECK (kind IN ('reading', 'line_reading', 'translation', 'suggestion', 'other')),
  message     text NOT NULL CHECK (char_length(message) BETWEEN 10 AND 2000),
  contact     text CHECK (contact IS NULL OR char_length(contact) BETWEEN 1 AND 200),
  lang        text NOT NULL CHECK (lang IN ('en', 'id')),
  page_id     text,
  line_id     text,
  word_ids    text[]
);

CREATE TABLE IF NOT EXISTS feedback_attempts (
  ip_hash       bytea NOT NULL CHECK (octet_length(ip_hash) = 32),
  attempted_at  timestamptz NOT NULL DEFAULT now()
);

CREATE INDEX IF NOT EXISTS feedback_attempts_idx ON feedback_attempts (ip_hash, attempted_at);
