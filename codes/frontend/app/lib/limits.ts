/** The thresholds of the Mapping table (Task 2 of the engine spec). They are choices and can be changed. */
export const THRESHOLDS = { min: 3, low: 10, share: 90 } as const;

/** Limits of a feedback entry. The same values are enforced by the backend (`feedback.rs`), a test compares them. */
export const MESSAGE_MIN_CHARS = 10;
export const MESSAGE_MAX_CHARS = 2000;
export const CONTACT_MAX_CHARS = 200;
export const MAX_CONTEXT_WORDS = 32;

/** How long the backend keeps a hashed attempt for the feedback rate limit (backend `feedback.rs`). */
export const ATTEMPT_HOURS = 24;

/**
 * The columns of the `feedback` table that hold what a reader sent (migration 0003, without the id).
 * The Privacy page lists exactly these. A test compares this list with the migration.
 */
export const FEEDBACK_FIELDS = ["kind", "message", "contact", "lang", "page_id", "line_id", "word_ids", "created_at"] as const;
