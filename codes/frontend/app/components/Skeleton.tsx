/** Placeholder that mimics the shape of the content that will arrive. */
export function SkeletonRows({ rows }: { rows: number }) {
  return (
    <div className="skeleton-rows" aria-hidden="true">
      {Array.from({ length: rows }, (_, index) => (
        <div key={index} className="skeleton-row">
          <span className="skeleton-bar skeleton-label" />
          <span className="skeleton-bar skeleton-value" />
        </div>
      ))}
    </div>
  );
}

/** The shape of a result card: a head with the word and a level, a block of glyphs, and a few candidate rows. */
export function SkeletonResult() {
  return (
    <div className="result-card skeleton-result" aria-hidden="true">
      <div className="skeleton-head">
        <span className="skeleton-bar skeleton-chip" />
        <span className="skeleton-bar skeleton-glyph" />
        <span className="skeleton-bar skeleton-chip" />
      </div>
      <div className="skeleton-strip">
        <span className="skeleton-bar skeleton-cell" />
        <span className="skeleton-bar skeleton-cell" />
        <span className="skeleton-bar skeleton-cell" />
      </div>
      <div className="skeleton-candidates">
        <span className="skeleton-bar skeleton-line" />
        <span className="skeleton-bar skeleton-line" />
        <span className="skeleton-bar skeleton-line skeleton-short" />
      </div>
    </div>
  );
}
/** The shape of the letters table: a row of vowel heads and rows of cells. */
export function SkeletonLetters() {
  return (
    <div className="skeleton-letters" aria-hidden="true">
      {Array.from({ length: 8 }, (_, row) => (
        <div key={row} className="skeleton-letter-row">
          {Array.from({ length: 7 }, (_, cell) => (
            <span key={cell} className="skeleton-bar skeleton-letter-cell" />
          ))}
        </div>
      ))}
    </div>
  );
}