import { EvidenceCard } from "~/components/EvidenceCard";
import { OmittedList } from "~/components/OmittedList";
import { TierIcon } from "~/components/TierIcon";
import { useT } from "~/i18n/context";
import type { Candidate, EntryInfo, Tier } from "~/lib/api";
import { inheritedTier } from "~/lib/reasons";

/**
 * One possible reading with the reason for its place: lexicon evidence (with its cards), or the fixed rule. It
 * shows the consonants that Lontara does not write, and whether the input is the best outcome of this spelling or
 * only one of several. Its level is shown only when it differs from the level of the word (`cardTier`). The one
 * component that shows a candidate. The explanations are in the (i) of the section "Possible readings".
 */
export function CandidateRow({
  rank,
  candidate,
  entries,
  cardTier,
}: {
  rank: number;
  candidate: Candidate;
  entries: Record<string, EntryInfo>;
  cardTier?: Tier;
}) {
  const t = useT();
  const withEvidence = candidate.order_reason === "lexicon_evidence";
  const own = cardTier ? inheritedTier(cardTier, candidate.tier) : candidate.tier;
  return (
    <li className={withEvidence ? "candidate candidate-evidence" : "candidate"}>
      <header className="candidate-head">
        <span className="t-detail">{t("decode.rank", { rank })}</span>
        <span className="candidate-latin t-latin" lang="und">
          {candidate.latin}
        </span>
        {own ? <TierIcon tier={own} /> : null}
        <span className={withEvidence ? "reason-dot reason-evidence t-detail" : "reason-dot reason-fixed t-detail"}>
          {withEvidence ? t("decode.reason.evidence", { strength: candidate.evidence_strength }) : t("decode.reason.fixed")}
        </span>
      </header>
      {candidate.reencode === "via_alternative" ? <p className="t-detail">{t("decode.reencode.via_alternative")}</p> : null}
      {candidate.omitted.length > 0 ? <OmittedList items={candidate.omitted} titleKey="decode.omitted.title" withTip={false} /> : null}
      {candidate.evidence.length > 0 ? (
        <section className="block">
          <h5 className="block-title t-label">{t("evidence.title")}</h5>
          <div className="evidence-list">
            {candidate.evidence.map((evidence) => (
              <EvidenceCard
                key={`${evidence.entry_id}-${evidence.ordinal}`}
                evidence={evidence}
                entry={entries[evidence.entry_id]}
                cardTier={candidate.tier}
              />
            ))}
          </div>
        </section>
      ) : null}
    </li>
  );
}
