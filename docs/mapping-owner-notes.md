# Owner notes on the Matthes mapping table (Task 3)

These are the decisions and checks of the project owner, recorded as they were given. A note here never changes a status in `codes/engine/data/matthes_map.csv`. Statuses are computed by `scripts/mapping/derive.py` from recorded facts.

## 2026-11-30

Decisions given by the owner after reading `docs/mapping-study.md`:

1. The four rows `va_a`, `va_i`, `va_u`, `va_o` stay `flagged`. No exception to the rule "the Unicode name matches the romanization". Reason recorded: the Unicode name of the letter is VA, while `letters.csv` and the lexicon read it as "w". Data support shows consistency of the model readings, not correctness. No Lontara reader has reviewed it.
2. The thresholds are approved as choices that can be changed: at least 3 occurrences for a rule, low support below 10, variable below 90 percent.
3. The final consonant set for candidates is `ng` only, as a result of the data. It is only what appears in Matthes's spelling. That spelling may not mark the glottal stop, so a candidate with a glottal stop is out of scope, not wrong. No other final consonant is added without support in the data.

## Sample check of the table

Not recorded. The owner has not yet stated that samples of the table were checked. When that happens, add a dated line here with what was checked. A sample check does not change any status.

## Lontara reader review

None. No Lontara reader is available before the deadline. When a reader reviews a rule, record the reviewer, the date and the rule id here and as a per-rule update.
