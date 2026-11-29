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