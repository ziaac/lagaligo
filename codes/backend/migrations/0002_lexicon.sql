-- The lexicon of Matthes (1874), as read from the scanned dictionary by vision models.
-- Nothing here is audited by a person. Columns that the engine derives are marked (engine).
-- Values are stored as they are in the source file. Absent values stay NULL and are never invented.

CREATE TABLE IF NOT EXISTS lexicon_entries (
  id            text PRIMARY KEY,                -- for example kb_0002_L_001
  printed_page  integer NOT NULL,
  headword_nl   text NOT NULL,
  note          text,                             -- Dutch note, NULL when absent
  gloss_en      text,                             -- machine translation of the Dutch headword, NULL when absent
  gloss_id      text,                             -- machine translation of the Dutch headword, NULL when absent
  gloss_unsure  boolean NOT NULL,
  final_status  text NOT NULL,                    -- agree | resolved | unresolved
  flags         text[] NOT NULL DEFAULT '{}',
  reading_count integer NOT NULL
);

CREATE TABLE IF NOT EXISTS lexicon_readings (
  entry_id              text NOT NULL REFERENCES lexicon_entries(id) ON DELETE CASCADE,
  ordinal               integer NOT NULL,         -- position inside the entry, in file order
  variant               integer,
  latin_raw             text NOT NULL,            -- exactly as in the file
  latin_norm            text,                     -- (engine) normalized spelling, NULL when a piece has no rule
  latin_confidence      text NOT NULL,            -- high | low
  latin_alternatives    text[] NOT NULL DEFAULT '{}',
  lontara               text,                     -- as in the file, NULL when it was not read
  lontara_status        text NOT NULL,            -- agree | resolved | resolved_by_latin | unresolved | one_model | missing
  lontara_confidence    text,
  lontara_alternatives  text[] NOT NULL DEFAULT '{}',
  lontara_engine        text,                     -- (engine) best outcome of the normalized spelling
  lontara_outcomes      text[] NOT NULL DEFAULT '{}', -- (engine) every outcome of the normalized spelling
  engine_note           text NOT NULL,            -- (engine) ok | out_of_scope:<code> | too_many_outcomes
  engine_matches_stored boolean,                  -- (engine) stored Lontara equals the best outcome
  stored_among_outcomes boolean,                  -- (engine) stored Lontara is one of the outcomes
  PRIMARY KEY (entry_id, ordinal)
);

-- Evidence is found by the Lontara that a reading can give.
CREATE INDEX IF NOT EXISTS lexicon_readings_outcomes_idx ON lexicon_readings USING GIN (lontara_outcomes);
CREATE INDEX IF NOT EXISTS lexicon_readings_latin_norm_idx ON lexicon_readings (latin_norm);
CREATE INDEX IF NOT EXISTS lexicon_entries_headword_idx ON lexicon_entries (lower(headword_nl));

-- One row per finished import. The hash of the file and the fingerprint of the engine data tell a later run whether
-- anything changed.
CREATE TABLE IF NOT EXISTS lexicon_import_runs (
  id                 bigserial PRIMARY KEY,
  file_sha256        text NOT NULL,
  engine_fingerprint text NOT NULL,
  entries            integer NOT NULL,
  readings           integer NOT NULL,
  hard_mismatches    integer NOT NULL,              -- stored Lontara is not one of the outcomes
  top_differs        integer NOT NULL,              -- stored Lontara differs from the best outcome
  unmapped_readings  integer NOT NULL,              -- readings with a piece that has no rule
  finished_at        timestamptz NOT NULL DEFAULT now()
);
