import { GlossView } from "~/components/GlossView";
import { InfoTip } from "~/components/InfoTip";
import { LontaraText } from "~/components/LontaraText";
import { TierBadge } from "~/components/TierBadge";
import { useT } from "~/i18n/context";
import type { EntryInfo, Evidence } from "~/lib/api";
import { latinConfidenceKey, lontaraStatusKey } from "~/lib/reasons";

/**
 * One lexicon reading that supports a candidate: the Dutch headword with its page, the gloss, the reading as the
 * dictionary has it, and how that reading was obtained. It is always flagged, and it says that no person audited it.
 * The one component that shows lexicon evidence.
 */
export function EvidenceCard({ evidence, entry }: { evidence: Evidence; entry: EntryInfo | undefined }) {
  const t = useT();
  const statusKey = evidence.lontara_status ? lontaraStatusKey(evidence.lontara_status) : null;
  const confidenceKey = evidence.latin_confidence ? latinConfidenceKey(evidence.latin_confidence) : null;
  return (
    <article className="evidence-card">
      <header className="evidence-head">
        <span className="field-label">{t("evidence.headword")}</span>
        <strong lang="nl">{entry?.headword_nl ?? evidence.entry_id}</strong>
        {entry ? <span className="muted">{t("evidence.page", { page: entry.printed_page })}</span> : null}
        <TierBadge tier={evidence.tier} />
      </header>
      {entry ? <GlossView entry={entry} /> : null}
      {entry?.note ? (
        <p className="evidence-line">
          <span className="field-label">{t("evidence.note")}</span> <span lang="nl">{entry.note}</span>
        </p>
      ) : null}
      <p className="evidence-line">
        <span className="field-label">{t("evidence.latin")}</span> <span className="latin-chip">{evidence.latin_raw ?? evidence.entry_id}</span>
        {confidenceKey ? <span className="chip">{t(confidenceKey)}</span> : null}
      </p>
      <p className="evidence-line">
        <span className="field-label">{t("evidence.stored")}</span>{" "}
        {evidence.stored_lontara ? <LontaraText text={evidence.stored_lontara} /> : <span className="muted">{t("evidence.stored.none")}</span>}
      </p>
      <p className="evidence-line">
        <span className="field-label">{t("evidence.status")}</span>{" "}
        <span className="chip">{statusKey ? t(statusKey) : evidence.lontara_status}</span>
        <span className="chip chip-note">{t("evidence.weight", { weight: evidence.weight })}</span>
        <InfoTip text={t("evidence.audit")} />
      </p>
    </article>
  );
}
