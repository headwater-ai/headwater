---
id: HW-OBL-0285
status: current
status_since: 2026-12-18
summary: "When warrant.evidence.absent landed, 122 documents of this corpus claimed evidenced and had no evidence edge at the claimant end, and one reconstructed evaluation named no source. A person decides, document by document, the edge or the lower basis."
last_verified: 2026-12-18
title: "122 evidenced documents name no evidence edge and one reconstructed evaluation names no source"
waiting_on: ruling
provenance:
  warrant: asserted
  agency: agent
  drafted_by: claude-opus-5-5
  activity: measure+draft
  evidence_basis: reconstructed
  reconstructed_from: "the findings of headwater check over this corpus on branch issue-2376-evidence-required"
relations:
  traces_to:
    - HW-DR-0176
    - HW-SPEC-authoring-and-lifecycle
---

# 122 evidenced documents name no evidence edge and one reconstructed evaluation names no source

## Context

[HW-DR-0176](../decisions/0176-an-evidenced-claim-owes-an-evidence-edge-at-its-claimant-end-and-a-reconstructed-one-owes-its-sources.md) adds two rules. `warrant.evidence.absent` warns on a document that claims `evidence_basis: evidenced` and has no resolving edge of the evidence family at its claimant end. `provenance.member.missing` is an error on a `reconstructed` document that names no `reconstructed_from`.

The first run of the two rules over this corpus, on the branch of #2376, gave these counts. By a search of the front matter under `docs/`, 515 documents claim `evidenced` and 22 claim `reconstructed`. `warrant.evidence.absent` warned on 122 documents. 20 of the 22 `reconstructed` documents named no source. The build added `reconstructed_from` to 19 of them, and each value copies the words with which the document already names its sources. The 20th, `docs/evaluations/what-the-paid-layer-campaign-of-2026-10-03-measured-by-arm-and-by-probe-line.md`, names no source in its text, so the build recorded it as adoption debt in `.headwater/taxonomy.lock`.

The 122 warnings by shelf: 40 under `docs/decisions/`, 39 under `docs/obligations/`, 17 under `docs/evaluations/`, 16 under `docs/process/decisions/`, 3 under `docs/interfaces/`, 2 under `docs/process/evaluations/`, 2 under `docs/process/obligations/`, and 1 each under `docs/acceptance-criteria/`, `docs/how-to/` and `docs/spec/`. Many of them name their evidence in prose, such as an issue, a pull request or a commit. Prose is not an edge, so the rule reports them.

## Obligation

1. **Each of the 122 documents gets an edge or a lower basis.** A person reads each one and declares a `traces_to` edge to the record or the file it rests on, or writes `reconstructed` with its sources, or writes `unevidenced`. A builder did not choose for them, because to choose an edge invents evidence, and to lower the basis changes what the document claims.
2. **The paid-layer evaluation of 2026-10-03 gets its sources or a lower basis.** A person who knows what the campaign read writes `reconstructed_from`, or writes `unevidenced`. Then the adoption pair for it leaves the lock.

## Discharge

Item 1 discharges when `headwater check` over this corpus reports no `warrant.evidence.absent` finding, or when a person rules that the rest stay as warnings. Item 2 discharges when the adoption pair for `provenance.member.missing` leaves `.headwater/taxonomy.lock`. This record discharges when both have discharged.
