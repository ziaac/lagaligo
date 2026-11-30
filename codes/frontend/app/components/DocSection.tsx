import { useId, type ReactNode } from "react";

/** One section of the Disclaimer page and the Privacy page: a heading and its paragraphs or list. */
export function DocSection({ title, children }: { title: string; children: ReactNode }) {
  const id = useId();
  return (
    <section className="doc-section" aria-labelledby={id}>
      <h2 id={id}>{title}</h2>
      {children}
    </section>
  );
}
