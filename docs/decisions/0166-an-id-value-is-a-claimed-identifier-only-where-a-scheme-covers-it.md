---
id: HW-DR-0166
status: current
status_since: 2026-12-15
summary: "An `id` value is an identifier of the corpus where the kind of its document declares an identifier scheme, or where the pattern of a declared scheme admits the value. Any other `id`, such as the `index` that a site generator writes, belongs to another tool. The engine keeps it in the index, and the rules that compare identifiers do not read it."
last_verified: 2026-12-15
title: "166 — An id value is a claimed identifier only where a scheme covers it"
provenance:
  warrant: asserted
  agency: agent
  drafted_by: claude-opus-5-5
  activity: draft
  evidence_basis: evidenced
relations:
  constrains:
    - HW-DR-0068
  governs:
    - engine/crates/graph/src/index.rs
  traces_to:
    - HW-DR-0054
---

# 166 — An id value is a claimed identifier only where a scheme covers it

## Context

[HW-DR-0068](0068-the-front-matter-key-that-carries-a-minted-identifier-is-id.md) makes `id` the key that holds the identifier of every kind. The engine read that ruling as "every `id` value is ours". So it compared every `id` in the corpus, on typed documents and on untyped documents.

Other tools also write `id`. A site generator such as Docusaurus or Backstage writes `id: index` on the first page of each folder. An adopter put such a tree under Headwater, and [#2390](https://github.com/headwater-ai/headwater/issues/2390) records what the engine reported. Two pages with `id: index` were an `identifier.claimed_twice` error, and the corpus had 230 of them. A link whose text was `index` became a `link.identifier.mismatch`, and the corpus had 26 of them. When the adopter gave the pages a kind that `headwater infer` proposed, `relation.mention.undeclared` reported each word such as `catalog` that another page held as its `id`, and that gave 3,520 findings. None of these values is an identifier that the corpus minted or that an author can repair.

## Decision

**An `id` value is a claimed identifier where the kind of its document declares an identifier scheme, or where the pattern of any declared scheme admits the value. Any other `id` is a name that another tool owns.**

The test of the pattern is the exact match that the minter uses, and not the prefix. A corpus whose lock declares no scheme has no claimed identifier. A pattern that does not parse admits nothing, and the kinds that mint under it still count by the first half. The same test applies to each former identifier, with the kind of the document that lists it, because a former value can come from a namespace that no current scheme admits.

The engine keeps every `id` in its index and marks the values that count. Four readers read the mark:

- `identifier.claimed_twice` compares only counted values, live and former.
- `link.identifier.mismatch` reads only a counted value as a name that link text can give. It still reports every value as what a link reached.
- `relation.mention.undeclared` reads only a counted value as a mention. The source document's own `id` is not filtered.
- `identifier.claim.missing` counts only a counted live holder when it decides whether a claim is contended, so that it agrees with the duplicate report.

A relation that names a value which does not count, and which two typed documents hold, binds to no document. `relation.target.unresolved` reports it at the line that wrote the relation and names both documents. Before this ruling the edge bound to the first document in path order, and only the duplicate report showed the clash. With that report filtered, the binding would choose a document in silence.

**Removing the value from the index is rejected.** A typed document with no indexed `id` reads as a document that declares no identifier, which is the error `identifier.unusable`. Every typed page of the adopter's tree would then be an error. The index also could not tell "fix that document" from "fix this link" for an untyped `id`, and a link could not say which document it reached.

**Counting only typed documents is rejected.** An untyped document that holds `HW-DR-0005` beside a typed decision with the same value is a clash that a later typing pass makes real. The pattern half keeps that clash.

## Consequences

The rule loses one clash. Two untyped documents that hold one malformed value, such as `HW-DR-5`, are no clash, and an untyped one that matches a malformed typed one is no clash either. The typed document still gets `identifier.pattern.not_met`, and the clash returns when a kind types the untyped file.

Two typed documents of a kind that declares no scheme can hold one `id`, and the engine reports that only where a relation names the value. `headwater explain` given that value still answers with the first document in path order.

A directive or an adoption entry that covered one of the findings that this ruling removes now matches nothing. The editions of `identifier.claimed_twice`, `link.identifier.mismatch`, `relation.mention.undeclared`, `relation.target.unresolved` and `identifier.claim.missing` went up, so a cached verdict is not served across the change. The claim store, `headwater new` and the comparison of corpora do not change. In this repository, all 912 `id` values in the corpus match a scheme of the lock, so no finding changes here.
