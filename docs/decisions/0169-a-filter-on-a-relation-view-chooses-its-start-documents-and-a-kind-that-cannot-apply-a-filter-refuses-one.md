---
id: HW-DR-0169
status: current
status_since: 2026-12-15
summary: "A filter on a relation_view removes the rows of the start documents it withholds, and every later cell still names its document. A kind that ignores a filter refuses one, and the filter of an agent_rules joins no profile."
last_verified: 2026-12-15
title: "A filter on a relation view chooses its start documents, and a kind that cannot apply a filter refuses one"
provenance:
  warrant: asserted
  agency: agent
  drafted_by: claude-opus-5-5
  activity: measure+draft
  evidence_basis: evidenced
relations:
  constrains:
    - HW-DR-0114
  governs:
    - engine/crates/generate/src/relation_view.rs
    - engine/crates/generate/src/agent_rules.rs
  traces_to:
    - HW-SPEC-distribution-and-federation
---

# A filter on a relation view chooses its start documents, and a kind that cannot apply a filter refuses one

## Context

[#2379](https://github.com/headwater-ai/headwater/issues/2379) reports that a `filter` on a `relation_view` validated, resolved and generated at exit 0. The view came out byte for byte as if it had no filter. The adopter wanted a view of the live decisions only, with the superseded ones left out.

The adjudication of #2379 measured this on a scratch copy of this repository with 147 decisions, 5 of them `superseded`. A view over `supersedes` wrote 147 rows with and without `filter: {exclude: {status: [superseded, deprecated]}}`. A `shelf_index` with the same filter wrote 142 rows. `shelf_index` and `shelf_sections` have applied the filter since #325, through `shelf_index::admitted`.

The same measurement found that the defect is a class. The meta-schema declares `filter` on every projection kind, because it cannot say "on four kinds". `agent_rules`, `site_nav`, `verb_index`, `consumer_surface` and `probe_result` accepted a filter and wrote the same bytes without it. A filter clause over a facet that the taxonomy does not declare, such as `stauts`, was also accepted on a shelf projection. An `exclude` clause over that facet withholds nothing, so one misspelling gives the unfiltered view back.

Point 2 of the owner's ruling of 2026-11-22, which [HW-DR-0114](0114-a-relation-view-follows-an-ordered-chain-of-relations-from-every-document-of-one-shelf.md) records, says that every document of the start shelf is a row. A filter narrows that point, so this record constrains HW-DR-0114.

## Decision

**A filter on a `relation_view` chooses its start documents, and nothing else.** The emitter takes the documents of the start shelf, keeps those that `Filter::admits` carries, and walks the chain from each of them. With no filter, point 2 of HW-DR-0114 holds in full, and the view writes the same bytes as a view that never stated a filter.

**A later cell names its document whatever the filter says.** An empty cell in the matrix states that no such link exists. If the filter removed a later document, a requirement whose criterion the filter withholds would read as a requirement that nothing verifies. So a live decision that supersedes a filtered one keeps its row, and its second cell names the old decision with its status. The old decision loses only its own row.

**`include` and `exclude` keep the meaning that `Filter::admits` gives them for the export.** A document passes when it matches every `include` clause and no `exclude` clause. A document that states no value for an `include` facet does not pass. One function serves every kind that applies a filter.

**A filter that admits no document of a shelf that holds documents writes no file.** The reason names the filter, as the two shelf emitters do. An unfiltered view of an empty shelf keeps its output. A filtered view says in its opening sentence that a filter chose its rows.

**Four kinds apply a filter: `shelf_index`, `shelf_sections`, `relation_view` and `graph_export`.** `Projections::read` refuses a `filter` on `agent_rules`, `site_nav`, `verb_index`, `consumer_surface` and `probe_result`, and names the projection by index and kind. `template` and `transcription` are not built, and each already says why it writes nothing, so neither is refused.

**A filter clause over an undeclared facet is refused on the three shelf projections.** A `graph_export` is not refused at read, because its export already refuses the same clause as `Refusal::Unevaluable`. A move of that refusal would change what `headwater export` does. `taxonomy validate`, `taxonomy resolve` and `taxonomy resolve --check` carry both refusals, because each one reads the refusals of `Projections::read`.

**A filtered view is not a disclosure boundary.** A later cell can name a document that the filter withholds. [Distribution and federation](../spec/distribution-and-federation.md) asks every projection of a profile to regenerate from the filtered graph, and a filtered view does not do that by design. No export carries a view, because `headwater export` writes only `graph_export`.

**An entry with no `profile` joins the profile `default`.** A filter on such an entry is the filter of every other unprofiled entry, the unnamed `graph_export` included. The adjudication measured 665 documents in this repository's default export, and 631 when a filtered view with no `profile` was added. So a filtered view names a `profile` of its own wherever the corpus has a `graph_export`. The grouping rule does not change here.

This record opens again when an export carries a view, or when an adopter needs a filter on `agent_rules`.

## Consequences

An adopter who wrote a filter on a `relation_view` gets the view they asked for on the next `headwater generate`. An adopter who wrote a filter on one of the five kinds that ignore it gets a refusal at `taxonomy resolve`, and removes the key. A filter on a `site_nav` that the export of the same profile read now has to move to the `graph_export` entry of that profile.

A misspelled facet in the filter of a shelf projection stops `taxonomy resolve` and does not write a view that looks filtered and is not. A value that the facet does not declare, such as `supersedd`, was still accepted on every kind, the export included. Since #2397, `taxonomy resolve` refuses it on the four kinds that apply a filter.

`engine/crates/generate/tests/shelf_index_filter.rs` holds the view cases over `fixtures/filter.taxonomy.yml`, and `engine/crates/generate/tests/relation_view.rs` holds the two refusals. [The `headwater generate` contract](../interfaces/headwater-generate.md) states the list of kinds that take a filter.

## Amendment (2027-01-01)

[#2989](https://github.com/headwater-ai/headwater/issues/2989) is the adopter that this record waits for: a repository that wants no rule file for a document that is not in force. This amendment replaces what the record says of `agent_rules`, and changes nothing else.

**Five kinds apply a filter: `shelf_index`, `shelf_sections`, `relation_view`, `agent_rules` and `graph_export`.** `Projections::read` still refuses a `filter` on `site_nav`, `verb_index`, `consumer_surface` and `probe_result`. An `agent_rules` has the two refusals of a shelf projection, for an undeclared facet and for an undeclared value.

**A filter on an `agent_rules` chooses its source documents.** `Filter::admits` reads each document before the emitter reads its `governs` patterns. A withheld document is no source. It uses none of the `budget`, it shares no path with another source, and it causes no failure. Where the filter withholds a document and leaves no source, the command writes no file and names the filter.

**A rule file that an earlier run wrote for a withheld document is stale.** `generate --check` names it, and `generate` removes it. The reason is the one that holds for a budget: an agent loads the file for as long as it is there. This holds inside the corpus root too. Before this amendment, a rule file there that a budget withheld stopped the run as an orphan. The adjudication of #2989 measured 118 such files, and the run removed none of them.

**The filter of an `agent_rules` is its own, and it joins no profile, `default` included.** A profile is one audience with one filter, and it decides what leaves the corpus. A rule file is in no export, so its filter says nothing of an audience. Two `agent_rules` with no `profile` can state two different filters.

**`filter` and `profile` together on one `agent_rules` are refused.** The refusal tells the author to remove `profile`, which selects nothing on this kind. An `agent_rules` with a `profile` and no `filter` is accepted as before, and it takes no filter from that profile.

Two alternatives were refused. The filter could join the profile, as the filter of a shelf projection does. Then a filter on an entry with no `profile` removes documents from the unnamed export, which the measurement of 665 and 631 documents shows. Or the command could accept `filter` and `profile` together and keep the filter out of the profile. Then one profile has two filters, and nothing tells the author which one applies.

`engine/crates/generate/tests/agent_rules_filter.rs` holds the plan, and `engine/crates/cli/tests/agent_rules.rs` holds the stale files.
