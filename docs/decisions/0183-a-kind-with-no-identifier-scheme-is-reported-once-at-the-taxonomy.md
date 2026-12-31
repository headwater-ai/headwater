---
id: HW-DR-0183
status: current
status_since: 2026-12-22
summary: "A kind that a relation admits and that names no identifier scheme gets one `identifier.unusable` error on the lock. It counts the documents that write no `id` or a blank one. `taxonomy validate` and `taxonomy resolve` name each such kind and refuse none. A lost `relations:` block and an `id` that is not a scalar stay on their document."
last_verified: 2026-12-22
title: "183 — A kind with no identifier scheme is reported once, at the taxonomy"
provenance:
  warrant: asserted
  agency: agent
  drafted_by: claude-opus-5-6
  activity: draft
  evidence_basis: unevidenced
relations:
  governs:
    - engine/crates/check/src/identity.rs
    - engine/crates/cli/src/schemeless.rs
  traces_to:
    - HW-DR-0166
    - HW-DR-0068
    - HW-OBL-0107
---

# 183 — A kind with no identifier scheme is reported once, at the taxonomy

## Context

A relation names a document by its identifier. So a document with no `id` is neither end of any edge, and `identifier.unusable` reports it as an error. The rule reported each such document on its own path.

An adopter gave front matter to 622 files and declared no identifier scheme for their kind. Of these, 459 documents needed an `id`, and the strict run gave an error for each one. [#2352](https://github.com/headwater-ai/headwater/issues/2352) records the trial. The cause was one missing declaration. No line of the output named it, and `taxonomy validate` and `taxonomy resolve` had said nothing about the kind.

A missing scheme is not a defect in every case. [HW-DR-0166](0166-an-id-value-is-a-claimed-identifier-only-where-a-scheme-covers-it.md) lets a kind with no scheme hold documents whose `id` another tool wrote. The stock package also ships one such kind, `specification` ([HW-OBL-0107](../obligations/0107-the-base-package-ships-a-kind-that-the-scaffolder-refuses-to-write.md)), and `headwater infer` proposes such kinds.

## Decision

**A kind that a relation admits and that names no identifier scheme is one fact about the taxonomy. The engine reports it once, and it refuses nothing for it.**

The population is one function that the check layer and the two taxonomy verbs share. It holds each concrete kind that a declared relation admits at either end, through the `is_a` chain, and that has no scheme through that chain.

- `headwater taxonomy validate` prints the count of these kinds and the name of each one. It prints the count at zero, and it moves no exit status.
- `headwater taxonomy resolve` prints the same block on standard error, where the count is not zero. Standard output and the exit status do not move.
- `headwater check` gives one `identifier.unusable` error for each of these kinds that has a document with no `id`. The finding is on the lock. It gives the count of the documents with no `id` and the count of the documents of the kind. The remedy names two edits, because a scheme gives no document an identifier: declare a scheme, and write an `id` in each document.

**Two defects of one file stay on that file.** A document whose `relations:` block is lost with its `id` is reported at its own path, and the count on the kind includes it. A document whose `id` is not a scalar is reported at its own path too. Under a kind that declares a scheme, each document with no `id` is reported at its own path.

A kind with no scheme whose documents all write an `id` gets no finding.

**Note of 2026-12-31 ([#2862](https://github.com/headwater-ai/headwater/issues/2862)).** A blank `id` is no identifier. So under a kind with no scheme, each count of documents with no `id` above includes the documents whose `id` is blank.

**A refusal in `validate` or `resolve` is rejected.** It would stop each adopter of the stock package before the first lock, for a kind that the adopter did not write. It would also refuse the fragment that `headwater infer` prints.

**A declaration that says "the documents of this kind carry no identifier" is rejected.** It needs a new member of the taxonomy language, and [HW-DR-0068](0068-the-front-matter-key-that-carries-a-minted-identifier-is-id.md) closes `identifier` to one member, `scheme`. With such a member, a kind could lose its edges and the run would say nothing. This question opens again on one condition. An adopter wants a permanent kind with no identifiers, and an adoption entry with an `until` date does not serve that adopter.

## Consequences

An adopter with the corpus of the trial meets one error, which names the kind and the two edits. The text report still lists each document with no `id` in its graph section, so the list of files is not lost.

An adoption entry holds a pair of a path and a rule. So one pair on the lock holds every kind with no scheme, and it also holds such a kind that a later change declares. `relation.scope.unmatched` already has this grain.

An adopter who recorded one pair for each document sees those pairs close after the upgrade, and meets one new error that no pair holds. `headwater infer --write` records it. A directive in a document that covered the old finding now matches nothing, and no directive can hide the finding on the lock.

A control can spare `existing` findings of this rule. A finding on the lock stands where a change does not carry the lock. So under such a control, a change that adds a document with no `id` to a kind with no scheme does not fail the gate. The run still reports the kind.

A run with `--path` over a documentation folder holds back the finding on the lock, because the lock is outside the filter. Such a strict run does not fail for it, and it prints the count of findings outside the filter. A run with no `--path` reports the kind.

A stock adopter sees `specification` in the block of `validate` and of `resolve`, before a document of the kind exists. That is the defect of HW-OBL-0107, reported. The package still owes the repair.

The edition of `identifier.unusable` is 2, so no cached verdict is served across the change. The rule keeps its name, and the control and the obligation that name it do not move.
