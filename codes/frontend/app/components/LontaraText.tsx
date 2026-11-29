/** Lontara text in its font. The language is Buginese (bug), so that screen readers and browsers know it. */
export function LontaraText({ text, large = false }: { text: string; large?: boolean }) {
  return (
    <span className={large ? "lontara lontara-large" : "lontara"} lang="bug">
      {text}
    </span>
  );
}
