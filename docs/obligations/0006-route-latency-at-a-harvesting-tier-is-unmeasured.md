---
id: HW-OBL-0006
title: "Route latency at a harvesting tier is unmeasured"
status: current
status_since: 2026-08-10
waiting_on: build
last_verified: 2026-08-13
summary: "Q9 claims that harvest keeps a solution-tier route query inside 100 ms, and no such tier exists."
provenance:
  warrant: accepted
  agency: mixed
  drafted_by: claude-opus-5
  activity: draft+revise
  accepted_by: j.baxter
  evidence_basis: evidenced
relations:
  traces_to:
    - HW-DR-0009
---

# Route latency at a harvesting tier is unmeasured

## Context

[Q9](../spec/decisions.md#q9--multi-repository-corpora) rules that the tier above harvests pinned exports and that no merged graph exists. Harvest should keep a solution-tier route query inside the same 100 ms budget.

## Obligation

Route latency at that tier is the instrument, and this corpus owes a reading of it.

## Discharge

The route query exists now, and its latency at one corpus is measured. A release build over 36 documents answers the verb in 20 to 30 ms. Inside one session, where the walk is paid once, a call is about 3.5 ms. So the cost is the walk rather than the route, and the tier the instrument names does not exist. The claim stays open with a baseline on the record.

One more reading is on record, and it is not the reading that this record owes. On 2026-12-03, `sh tools/measure/sibling-corpus.sh` measured `headwater route` over this repository, which harvests nothing. The verb cost 647 ms of CPU time at 755 typed documents, which is past the budget before any tier exists. `headwater export --format json` over the same corpus cost 606 ms, as a proxy for the derivation of one sibling of that size. [HW-DR-0127](../decisions/0127-a-harvests-entry-reads-a-corpus-in-the-same-repository-live-and-every-corpus-in-a-repository-is-checked-for-an-identifier-clash.md) states the method, and it rules that a route query derives no export. A tier that reads a sibling corpus live is built now, so the claim has a first reading over a real tier.

That reading is over a test tier and not over the tier that this record names. On 2026-12-04, a tier of 1 typed document read a sibling corpus of 2 typed documents live, with the `dev-release` engine of [#2219](https://github.com/headwater-ai/headwater/issues/2219). `headwater route` cost 20.9 ms of CPU time, and it read the lock of the sibling and no document of it. `headwater check` cost 38.6 ms with a warm cache and 68.6 ms with no cache, and each run derived the export of the sibling. Each figure is the median of 10 samples, and each sample is the mean of 10 runs. `a_change_to_a_sibling_document_changes_what_resolves_and_no_file_of_the_tier_is_edited` in `engine/crates/cli/tests/harvest_live.rs` builds that tier, and `HEADWATER_KEEP_LIVE_TREE` keeps it on disk. The reading shows that the live form adds no derivation to a route query. It does not show the cost at the size of a real tier, so the claim stays open.
