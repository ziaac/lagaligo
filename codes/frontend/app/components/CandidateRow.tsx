import { EvidenceCard } from "~/components/EvidenceCard";
import { InfoTip } from "~/components/InfoTip";
import { OmittedList } from "~/components/OmittedList";
import { TierBadge } from "~/components/TierBadge";
import { useT } from "~/i18n/context";
import type { Candidate, EntryInfo } from "~/lib/api";

/**
 * One possible reading with the reason for its place: lexicon evidence (with its cards), or the fixed rule. It
 * shows the level, the consonants that Lontara does not write, and whether the input is the best outcome of this
 * spelling or only one of several. The one component that shows a candidate.
 */
export function CandidateRow({
  rank,
  candidate,
  entries,
}: {
  rank: number;
  candidate: Candidate;
  entries: Record<string, EntryInfo>;
}) {
  const t = useT();
  const withEvidence = candidate.order_reason === "lexicon_evidence";
  return (
    <li className={withEvidence ? "candidate candidate-evidence" : "candidate"}>
      <header className="candidate-head">
        <span className="candidate-rank">{t("decode.rank", { rank })}</span>
        <span className="candidate-latin" lang="und">
          {candidate.latin}
        </span>
        <TierBadge tier={candidate.tier} />
        <span className={withEvidence ? "chip chip-ok" : "chip chip-note"}>
          {withEvidence ? t("decode.reason.evidence", { strength: candidate.evidence_strength }) : t("decode.reason.fixed")}
          {withEvidence ? <InfoTip text={t("decode.strength.tip")} /> : null}
        </span>
      </header>
      {candidate.reencode === "via_alternative" ? <p className="muted">{t("decode.reencode.via_alternative")}</p> : null}
      {candidate.omitted.length > 0 ? <OmittedList items={candidate.omitted} titleKey="decode.omitted.title" /> : null}
      {candidate.evidence.length > 0 ? (
        <section className="block">
          <h4 className="block-title">
            {t("evidence.title")} <InfoTip text={t("evidence.tip")} />
          </h4>
          <div className="evidence-list">
            {candidate.evidence.map((evidence) => (
              <EvidenceCard key={`${evidence.entry_id}-${evidence.ordinal}`} evidence={evidence} entry={entries[evidence.entry_id]} />
            ))}
          </div>
        </section>
      ) : null}
    </li>
  );
}
