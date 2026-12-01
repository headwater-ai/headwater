---
id: HW-OBL-0143
status: current
status_since: 2026-09-06
last_verified: 2026-12-01
title: "A specification sentence closes a set with a count the source exceeds, and 115 of 127 candidates are unchecked"
summary: "Three sentences that closed a set with a wrong count were found by accident, and 115 more candidates were never checked."
provenance:
  warrant: accepted
  agency: agent
  drafted_by: claude-sonnet-5
  activity: draft
  accepted_by: j.baxter
  evidence_basis: evidenced
waiting_on: measurement
relations:
  governs:
    - tools/measure/spec-count-sentences.py
    - tools/measure/spec-count-sentences-fixtures.sh
    - tools/measure/spec-count-sentences.tsv
---

# A specification sentence closes a set with a count the source exceeds, and 115 of 127 candidates are unchecked

## Context

Pull request #262, commit 7772252, fixed three sentences of one defect class. A specification sentence closes a set with a count, with "both", or with "either", and the source it describes has one more member. The three sentences were in `docs/spec/check-layer.md`, `docs/spec/conceptual-model.md`, and `docs/spec/taxonomy-model.md`. The find came from writing an interface_contract, because a contract forces an exhaustive enumeration where a specification wrote a summary. A grep of `docs/spec/` for a sentence closing a set with a number word, "both", or "either" returns 1109 candidates. Restricting to a definite determiner or a pronoun subject gives 497. Restricting to a noun a source can enumerate — exits, verbs, crates, rules, kinds, facets, relations, shelves, formats, streams, severities, scopes, emitters, arms — gives 127.

## Obligation

Twelve of the 127 candidates are checked, and nine passed while three failed. The three failures are the sentences #262 already corrected. A further 115 candidates remain unchecked against the source each one describes. No rule reads a count in prose against a source, and none could without knowing which source a sentence describes. The gap is not a cost the check layer has priced. It is a class the check layer's own subject matter excludes.

**Two more instances were found on 2026-09-30, and [#1487](https://github.com/headwater-ai/headwater/issues/1487) fixed both.** [The check layer](../spec/check-layer.md) named six barriers where the read set prints seven, because it left out `link.fragment.unresolved`. [The recorder contract](../spec/the-recorder-contract.md) gave the `tier` key two values where `Tier::ALL` in `engine/crates/probe/src/lib.rs` has three, because it left out `documentation`. Neither sentence was in the population of 127. The first names no number word, and the second is a table row.

**The population was re-derived on 2026-10-01, and it is 90 sentences.** The original greps were described and not recorded, so this filter is new, and its counts do not compare with 1109, 497 and 127. The unit is one sentence of running prose in `docs/spec/*.md`. The filter skips fenced code and table rows. A sentence ends at a period, a question mark or an exclamation mark, followed by a space. Three nested filters apply:

1. The sentence holds a number word from `two` to `twelve`, or `both`, or `either`. 1207 sentences match.
2. That word follows `the`, `these`, `those`, `its`, `their`, `all`, `they` or `it`. 343 sentences match.
3. The sentence also names a noun that a source can enumerate, in the singular or the plural. The nouns are exit, exit status, verb, crate, rule, kind, facet, relation, shelf, format, stream, severity, scope, emitter, arm, barrier, tier and key. 90 sentences match.

**The filter is committed, and a ledger records a verdict for each candidate.** `tools/measure/spec-count-sentences.py` applies the filter above, and it also skips front matter. `tools/measure/spec-count-sentences.tsv` holds one row for each candidate, keyed on the sentence text and never on a line number. Each row names a verdict and the source that the verdict rests on. `--compare` names each candidate with no row, each row with no candidate, and each row that is still `unchecked`. On 2026-12-01, at commit `7776c6f29`, the three filters matched 1211, 335 and 88 sentences. A reconstruction that also read front matter matched 1215, 338 and 88. Four `summary` lines hold a number word, three of them follow a determiner, and none of them names an enumerable noun. The filter of 2026-10-01 was not committed, so 88 and 90 do not compare exactly.

**38 of the 88 candidates are checked, and 2 of the 38 were wrong.** The 38 are the candidates in seven parts of the specification. The parts are the check layer, distribution and federation, the taxonomy model, authoring and lifecycle, the assurance model, the engine architecture and the glossary. 14 hold against their source, and 22 refer back to items that the same sentence or the one before it names. The 2 wrong sentences are rewritten with no count. A rewrite takes a sentence out of the population, so the instrument now lists 86 candidates. The 2 `fixed` rows stay in the ledger as the receipt. The filter misses a table row and a list with no number word, as the two instances above show. So a sweep of the 88 does not close the class.

**57 of the 88 candidates are checked, and none of the 19 in the second change was wrong.** The 19 are the candidates in [AI integration](../spec/ai-integration.md) and [the recorder contract](../spec/the-recorder-contract.md). 13 hold against their source, and 6 refer back to items that the text near them names. Most of the sources are in `engine/crates/probe/src/`. No sentence of the two parts changed, so the instrument still lists 86 candidates. [#1521](https://github.com/headwater-ai/headwater/issues/1521) checks the last 31 candidates, in the registers of the specification, in one more change.

## Discharge

Discharge requires every one of the 127 candidates checked against its source, or the population re-derived with a stated filter and checked again. A sentence found wrong needs correction, or its count replaced by a reference to the verb or file that produces it. The [`headwater taxonomy` contract](../interfaces/headwater-taxonomy.md#description) states that a count in prose goes false at the next change to the population that it counts. This waits on the sweep running to completion. No rule traces a sentence to the source it describes, and none has been designed.
