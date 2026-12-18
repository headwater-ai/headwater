---
id: HW-DR-0176
status: current
status_since: 2026-12-18
summary: "Two rules read what an evidence basis owes. An evidenced claim with no evidence edge at its claimant end is a warning, and an owed provenance member that is absent is an error. A kind requires evidence_basis with provenance.require on the kind, and headwater new writes no value for it."
last_verified: 2026-12-18
title: "An evidenced claim owes an evidence edge at its claimant end and a reconstructed one owes its sources"
provenance:
  warrant: asserted
  agency: agent
  drafted_by: claude-opus-5-5
  activity: draft
  evidence_basis: evidenced
relations:
  traces_to:
    - HW-SPEC-authoring-and-lifecycle
    - HW-DR-0103
    - HW-DR-0142
---

# An evidenced claim owes an evidence edge at its claimant end and a reconstructed one owes its sources

## Context

[Authoring and lifecycle](../spec/authoring-and-lifecycle.md#evidence-has-three-honest-states-not-two) states what each honest state requires. `evidenced` requires a resolving pointer of the evidence family. `reconstructed` requires the sources that it was reconstructed from. Before #2376, no rule read either requirement. A corpus that wrote `evidenced` with no edge, and `reconstructed` with no source, passed a strict run with no finding. The specification table said "None" for the rule that reads `reconstructed_from`.

`warrant.evidence.unsupported` reads an evidence edge that a document has, and it reports a target whose warrant is `asserted`. It is edge-scoped, so it cannot report an edge that is absent. [HW-DR-0103](0103-an-evidence-relation-declares-which-end-is-the-evidence-and-discharges-declares-the-source.md) gives each evidence relation `evidence_at`, which says which end is the evidence.

The issue also asks that a kind can require `evidence_basis`. `facets.require` names declared facets, and a taxonomy can declare a facet that has the name `evidence_basis`. So that list cannot also name a member of the provenance block.

## Decision

**Two rules, because the two defects have two scopes and two severities.**

- `warrant.evidence.absent` reads a document that states `evidence_basis: evidenced`. It is neighbourhood-scoped, because the defect is an edge that nobody declared. It reports the document when no resolving edge of the evidence family reaches it at the claimant end.
- `provenance.member.missing` reads one document. It reports `reconstructed` with no `reconstructed_from`, and a document with no `evidence_basis` where its kind requires one. A member is absent when it has no key, a null value or a blank string. A member of another kind belongs to `provenance.shape.invalid`, so one defect gets one finding.

**The claimant end is the end that is not the evidence.** For a relation with `evidence_at: to`, or with no `evidence_at`, the source makes the claim. For `evidence_at: from`, the target makes the claim. So `discharges` supports the obligation and not the evaluation. A specification that cites an evaluation does not support the evaluation. Either half of an edge can be the one that is written. The rule reads the family and never a relation name.

**What counts as an edge.** An edge to a document counts, whatever the warrant of the target, because `warrant.evidence.unsupported` reports an `asserted` target. An edge to a bound anchor counts. An edge whose target does not resolve does not count. A target that the source withheld is never a defect. Where it is the only edge that could count, the instance is a skip with a reason. A link in the prose is not an edge. The rule makes no instance over a kind that no evidence relation admits at its claimant end. So a taxonomy with no evidence relation gets no instance, and a corpus with no provenance block gets no finding from either rule.

**The severities, under [HW-DR-0142](0142-an-error-stands-on-a-mechanical-remedy-or-on-a-value-the-declaration-requires-or-admits.md).** `provenance.member.missing` is an error on the second ground: a value that the declaration requires is absent. `warrant.evidence.absent` is a warning, because it stands on neither ground. The author chooses between three repairs: declare the edge, write `reconstructed` and its sources, or write `unevidenced`. `evidenced` is an admitted value, and the question is whether it is true. The rule reads edges and not prose, so it also reports a document whose prose names its evidence. A team that wants a gate sets `CT-WARRANT-7` to `posture: blocking`.

**The spelling of the kind requirement.** A kind declares `provenance: {require: [evidence_basis]}`. The requirement unions down the `is_a` chain, as `facets.require` does. The meta-schema closes the list at `evidence_basis`. The other members are owed because of the value beside them, and the engine reads that value.

**`headwater new` writes neither member.** The engine does not know what a document rests on or what it was reconstructed from. So a new document of a kind that requires `evidence_basis` fails a strict run until its author states the basis.

**The `by whom` half of the `reconstructed` row is not a rule.** `drafted_by` stays recommended, as [HW-DR-0118](0118-headwater-new-records-drafted-by-from-an-override-or-the-git-identity-and-the-asserted-row-recommends-it.md) rules.

## Consequences

The source of the standard package adds, for its release 5.12.0, `OB-WARRANT-7` and `CT-WARRANT-7` for the warning, permanently advisory. It adds `OB-WARRANT-8` and `CT-WARRANT-8` for the error, advisory with promotion criteria. A `reconstructed` document that names no source passed a strict run before, and it fails one now. The `requires_engine` floor moves at the engine release that ships the two rules.

In this repository, 19 of the 20 `reconstructed` documents that named no source now carry `reconstructed_from`. Each value copies the words with which the document already names its sources. The one document whose text names no source is recorded as adoption debt. The `evidenced` documents with no evidence edge stay as they are, and each gets a warning. To choose an edge for each of them would invent evidence, and to lower each claim would change what the document says.

The view of a neighbourhood now carries the withheld edges of the document at its center, and the binding of each withheld target joins the cache key of the instance. Without it, a withheld target that becomes a dead one moves no byte of the read set, and a warm run serves the old verdict.

No rule reads the gap register that the specification names for `unevidenced` documents.
