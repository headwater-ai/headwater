---
id: HW-REG-open-questions
doc_type: decision_register
title: Open questions, closed and redirected
status: superseded
status_since: 2026-08-11
summary: "A closed redirect page. Each of its 22 headings is an anchor that older documents cite, and each one links the decision record that holds the answer now. The decisions shelf is the complete list."
last_verified: 2026-12-16
provenance:
  warrant: asserted
  agency: agent
  drafted_by: claude-opus-5-5
  activity: revise
  evidence_basis: evidenced
relations:
  superseded_by:
    - HW-REG-open-obligations
---

# Open questions, closed and redirected

This page began as the list of questions that the design phase left open. All twenty-one closed, and each answer is now a record on [the decisions shelf](../decisions/README.md). Older documents cite a heading of this page, so each heading stays here and links the record that holds the answer.

**This page is closed, and it lists no other decision.** [The decisions shelf](../decisions/README.md) is the complete list. Until 2026-12-16 a projection wrote one heading here for each decision, so every pull request that added a decision changed this file. [HW-DR-0154](../decisions/0154-a-list-with-one-row-for-each-document-is-not-stored-where-documents-take-consecutive-numbers.md) ended that. The headings below are the ones that a citation in this corpus reaches.

## 1 — Implementation language

[HW-DR-0001](../decisions/0001-implementation-language.md) — The language is Rust, with a WebAssembly build of the same crate for editor and browser embedding.

## 2 — Schema format

[HW-DR-0002](../decisions/0002-schema-format.md) — YAML 1.2 is the concrete syntax, and Headwater owns the schema language, the reference sublanguage, the overlay language and the meta-schema.

## 3 — How much of the default taxonomy ships in the box

[HW-DR-0003](../decisions/0003-how-much-of-the-default-taxonomy-ships-in-the-box.md) — The base package is minimal and derived from the core, and optional content ships as add-only bundles.

## 4 — Relation storage

[HW-DR-0004](../decisions/0004-relation-storage.md) — Front matter is authoritative, and a relation instance is an object rather than a pointer.

## 5 — Voice checking depth

[HW-DR-0005](../decisions/0005-voice-checking-depth.md) — Voice checking stays lexical, with a curated pattern set, a per-category posture and a reasoned escape hatch.

## 6 — Where the corpus graph lives at rest

[HW-DR-0006](../decisions/0006-where-the-corpus-graph-lives-at-rest.md) — The graph never rests. Every run rebuilds it, and no derived artifact is canonical for anything.

## 7 — Scope of the MCP surface

[HW-DR-0007](../decisions/0007-scope-of-the-mcp-surface.md) — Three classes of tool, and a landed write never ships.

## 8 — Probe cost and cadence

[HW-DR-0008](../decisions/0008-probe-cost-and-cadence.md) — A probe is a document with a declared expectation, and cadence follows the purpose of the run.

## 9 — Multi-repository corpora

[HW-DR-0009](../decisions/0009-multi-repository-corpora.md) — A repository holds one or more corpora, the tier above harvests pinned exports, and no merged graph exists.

## 10 — Naming

[HW-DR-0010](../decisions/0010-naming.md) — The name is Headwater, capitalized in prose and lower case as an identifier.

## 11 — License and distribution posture

[HW-DR-0011](../decisions/0011-license-and-distribution-posture.md) — Apache-2.0 for the engine, the library, the base package and the bundles, ratified by the owner on 2026-08-11.

## 12 — Migration path for an existing corpus

[HW-DR-0012](../decisions/0012-migration-path-for-an-existing-corpus.md) — Adoption is a migration from no taxonomy, and `headwater infer` computes the adoption payload.

## 13 — LinkML and SHACL as substrate

[HW-DR-0013](../decisions/0013-linkml-and-shacl-as-substrate.md) — Headwater owns the language, emitters never chain, and LinkML is the last of six siblings.

## 14 — Discovery surface

[HW-DR-0014](../decisions/0014-discovery-surface.md) — The corpus descriptor is a generated projection at `.headwater/corpus.json`, and registration went to Q16.

## 15 — A synthesized content tier

[HW-DR-0015](../decisions/0015-a-synthesized-content-tier.md) — Every document carries a warrant from a closed set of four, and `asserted` content is admitted with limits.

## 16 — Public presence

[HW-DR-0016](../decisions/0016-public-presence.md) — Registration needs a channel with an obliged reader, a directory of corpora is refused, and the site is a projection of this corpus.

## 17 — Governed access and the solution layer

[HW-DR-0017](../decisions/0017-governed-access-and-the-solution-layer.md) — The serving boundary is the export step of each publishing corpus. A profile filters for an audience, and Headwater has no principals.

## 18 — Recording adjudicated disagreements

[HW-DR-0018](../decisions/0018-recording-adjudicated-disagreements.md) — The edge does not become a node. An adjudication is a decision document that carries `overrides`.

## 19 — Inbound integration: an external system of record

[HW-DR-0019](../decisions/0019-inbound-integration-an-external-system-of-record.md) — Imported content is `transcribed` against a committed pin, and an imported edge carries full weight from the first release.

## 20 — Where scent lives

[HW-DR-0020](../decisions/0020-where-scent-lives.md) — An optional source-owned cue sits on a relation instance, graded against the alternatives in view at the point of decision.

## 21 — Terminological succession, and validity under merge

[HW-DR-0021](../decisions/0021-terminological-succession-and-validity-under-merge.md) — A retired-term lexicon sits in the language regime, and a verdict reports the read set that a merge may void.

## 69 — A paragraph limit counts sentences under the language rule and never words

[HW-DR-0069](../decisions/0069-a-paragraph-limit-counts-sentences-under-the-language-rule-and-never-words.md) (superseded) — No word-length rule joins the check layer. The six-sentence limit of the standard the house regime declares lands as a fifth defect of the language rule, advisory permanently. The paragraph that raised the question is a hand-kept index, and a derived list repairs it where no lexical rule reads it.

[HW-DR-0087](../decisions/0087-no-paragraph-limit-joins-the-language-rule-because-most-paragraphs-past-six-sentences-hold-one-topic.md) — The six-sentence paragraph defect is retired before it lands. 50 of 60 sampled paragraphs past six sentences held one topic, so the count misses what rule 6.5 asks, and no word count replaces it.
