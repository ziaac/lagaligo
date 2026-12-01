import { cachedIndex } from "~/lib/letters-index";
import { useMissing, useSounding } from "~/lib/audio-player";
import { markSyllables } from "~/lib/syllables";

/**
 * Lontara text whose syllable that sounds is lit, and whose syllables that have no clip are marked (a dashed line). When
 * nothing sounds and nothing is missing it is the text as it is, in one piece. `group` ties the text to the play button that
 * sounds it. The classes are the ones of the Lontara text, or of the word on its box on the manuscript page.
 */
export function SoundingText({ group, text, className = "lontara", large = false }: { group: string; text: string; className?: string; large?: boolean }) {
  const sounding = useSounding(group);
  const missing = useMissing(group);
  const index = cachedIndex();
  const classes = large ? `${className} lontara-large` : className;
  if ((sounding < 0 && missing === "") || !index) {
    return (
      <span className={classes} lang="bug">
        {text}
      </span>
    );
  }
  const missingAt = new Set(missing.split(",").filter(Boolean).map(Number));
  return (
    <span className={classes} lang="bug">
      {markSyllables(text, index, sounding, missingAt).map((part, i) => (
        <span key={`${i}-${part.text}`} className={part.mark === "lit" ? "syllable-lit" : part.mark === "missing" ? "syllable-missing" : undefined}>
          {part.text}
        </span>
      ))}
    </span>
  );
}
