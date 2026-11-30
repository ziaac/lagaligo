import { GlossView } from "~/components/GlossView";
import { LontaraText } from "~/components/LontaraText";
import { TierIcon } from "~/components/TierIcon";
import { useT } from "~/i18n/context";
import type { EntryInfo, Evidence, Tier } from "~/lib/api";
import { inheritedTier, latinConfidenceKey, lontaraStatusKey } from "~/lib/reasons";

/**
 * One lexicon reading that supports a candidate: the Dutch headword with its page, the gloss, the reading as the
 * dictionary has it, and how that reading was obtained. It is always flagged; its level is shown only when it differs
 * from the candidate's (`cardTier`). That no person audited it is said in the (i) of "Possible readings".
 * The one component that shows lexicon evidence.
 */
export function EvidenceCard({ evidence, entry, cardTier }: { evidence: Evidence; entry: EntryInfo | undefined; cardTier?: Tier }) {
  const t = useT();
  const statusKey = evidence.lontara_status ? lontaraStatusKey(evidence.lontara_status) : null;
  const confidenceKey = evidence.latin_confidence ? latinConfidenceKey(evidence.latin_confidence) : null;
  const own = cardTier ? inheritedTier(cardTier, evidence.tier) : evidence.tier;
  return (
    <article className="evidence-card">
      <header className="evidence-head">
        <span className="t-label">{t("evidence.latin")}</span>
        <span className="t-latin">{evidence.latin_raw ?? evidence.entry_id}</span>
        {own ? <TierIcon tier={own} /> : null}
      </header>
      {entry ? <GlossView entry={entry} /> : null}
      <p className="evidence-line t-detail">
        <span className="t-label">{t("evidence.headword")}</span>
        <span lang="nl">{entry?.headword_nl ?? evidence.entry_id}</span>
        {entry ? <span>{t("evidence.page", { page: entry.printed_page })}</span> : null}
      </p>
      {entry?.note ? (
        <p className="evidence-line t-detail">
          <span className="t-label">{t("evidence.note")}</span>
          <span lang="nl">{entry.note}</span>
        </p>
      ) : null}
      <p className="evidence-line t-detail">
        <span className="t-label">{t("evidence.stored")}</span>
        {evidence.stored_lontara ? <LontaraText text={evidence.stored_lontara} /> : <span>{t("evidence.stored.none")}</span>}
      </p>
      <p className="evidence-line t-detail">
        <span className="t-label">{t("evidence.status")}</span>
        <span>{statusKey ? t(statusKey) : evidence.lontara_status}</span>
        {confidenceKey ? <span>{t(confidenceKey)}</span> : null}
        <span>{t("evidence.weight", { weight: evidence.weight })}</span>
      </p>
    </article>
  );
}
