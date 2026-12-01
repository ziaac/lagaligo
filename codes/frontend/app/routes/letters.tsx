import { Link } from "react-router";
import { Breadcrumbs } from "~/components/Breadcrumbs";
import { InfoTip } from "~/components/InfoTip";
import { SkeletonLetters } from "~/components/Skeleton";
import { SoundNote } from "~/components/SoundControl";
import { SoundSource } from "~/components/SoundSource";
import { SyllableTable } from "~/components/SyllableTable";
import { TierIcon } from "~/components/TierIcon";
import { useLang, useT } from "~/i18n/context";
import { t as translate } from "~/i18n";
import { seedIndex } from "~/lib/letters-index";
import { buildIndex } from "~/lib/syllables";
import { useLetters } from "~/lib/use-letters";
import { useSyllableAudio } from "~/lib/use-syllable-audio";
import type { Route } from "./+types/letters";

export function meta({ params }: Route.MetaArgs) {
  const lang = params.lang === "id" ? "id" : "en";
  return [{ title: `${translate(lang, "letters.title")} | ${translate(lang, "site.name")}` }];
}

/** The letters and sounds page: the table of 138 syllables, each a button that plays its clip, and where the sound comes from. */
export default function Letters() {
  const t = useT();
  const lang = useLang();
  const state = useLetters();
  const audio = useSyllableAudio();
  // The table of this page is the table that the play buttons need. A second request is not necessary.
  if (state.kind === "ready") seedIndex(buildIndex(state.data));
  return (
    <>
      <Breadcrumbs items={[{ label: t("nav.home"), to: `/${lang}` }, { label: t("nav.letters") }]} />
      <div className="page-title-row">
        <h1>
          {t("letters.title")} <InfoTip text={t("letters.tip")} />
        </h1>
        <Link className="link-button" to={`/${lang}/disclaimer`}>
          {t("nav.disclaimer")}
        </Link>
      </div>
      {state.kind === "loading" ? <SkeletonLetters /> : null}
      {state.kind === "error" ? (
        <div className="notice notice-oos" role="alert">
          <strong>{t("letters.error.title")}</strong>
          <p className="notice-text">{t(`error.api.${state.code}`, { chars: 0, words: 0 })}</p>
        </div>
      ) : null}
      {state.kind === "ready" ? (
        <>
          <SoundNote />
          <SyllableTable data={state.data} playing={audio.playing} onPlay={audio.play} />
          {audio.failed ? (
            <p className="notice notice-warn" role="status">
              {t("letters.clip.failed", { name: state.data.syllables.find((s) => s.key === audio.failed)?.roman ?? audio.failed })}
            </p>
          ) : null}
          <p className="notice notice-fixed letters-unconfirmed">
            <TierIcon tier="flagged" /> {t("disclaimer.unvalidated.letters")}
          </p>
          <SoundSource data={state.data} />
        </>
      ) : null}
    </>
  );
}
