import { useT } from "~/i18n/context";
import type { LettersData } from "~/lib/api";
import { onlySpeaker, withoutSound } from "~/lib/letters";

/** Where the sound comes from, from the manifest: who spoke, what the speaker did, and what nobody has confirmed. */
export function SoundSource({ data }: { data: LettersData }) {
  const t = useT();
  const speaker = onlySpeaker(data);
  const missing = withoutSound(data);
  return (
    <section className="letters-source" aria-labelledby="letters-source-title">
      <h2 id="letters-source-title">{t("letters.source.title")}</h2>
      <p>{t("sound.note")}</p>
      {speaker ? (
        <>
          <p>{t("letters.source.speaker", { code: speaker.speaker_code, source: speaker.audio_source === "human" ? t("letters.source.human") : speaker.audio_source, clips: speaker.clips })}</p>
          <p>{speaker.reviewed ? t("letters.source.reviewed", { clips: speaker.clips, date: speaker.review_date }) : t("letters.source.not_reviewed")}</p>
        </>
      ) : (
        <p>{t("letters.source.many", { n: data.speakers.length })}</p>
      )}
      <p>{t("letters.source.second_reader")}</p>
      {data.clipped > 0 ? <p>{t("letters.source.clipped", { n: data.clipped, total: data.clips })}</p> : null}
      {missing.length > 0 ? <p role="note">{t("letters.source.missing", { n: missing.length, list: missing.map((m) => m.roman).join(", ") })}</p> : null}
    </section>
  );
}
