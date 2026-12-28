---
id: HW-DR-0139
status: current
status_since: 2026-12-07
summary: "A bound facet takes its value from its folder, and every reader reads that value. A stated value that differs is an error unless the shelf names the facet `overridable`. A stated value that equals the folder is a warning."
last_verified: 2026-12-08
title: "139 — A bound facet takes its value from its folder"
provenance:
  warrant: asserted
  drafted_by: claude-opus-5-5
relations:
  traces_to:
    - HW-SPEC-taxonomy-model
    - HW-IFACE-headwater-check
    - HW-OBL-0278
    - HW-DR-0131
    - HW-OBL-0103
  governs:
    - engine/crates/check/src/bound_facet.rs
    - engine/crates/check/src/placement.rs
    - engine/crates/census/src/census.rs
    - engine/crates/census/src/resolve.rs
    - engine/crates/census/src/shelves.rs
    - engine/crates/generate/src/identity.rs
---

# 139 — A bound facet takes its value from its folder

## Context

A shelf path can bind a facet to a whole segment. In the path `docs/contexts/{context}/contracts/**`, the folder under `contexts/` gives the value of `context` to each document below it. headwater/standard 4.30.0 added the binding for [#2101](https://github.com/headwater-ai/headwater/issues/2101).

The owner ruled on #2101 that a document on such a shelf also states the value in its front matter. The engine did not fill the value in from the folder. The reason was that `check` is not the only reader of a facet. The query crate, `explain`, `generate` and the JSON export read the front matter. A value that only `check` derived would give them a different answer. So `shelf.bound_facet.disagrees` reported a missing value as an error, and the facet was the one stated exception to placement-is-primary. No decision record held that ruling. [HW-OBL-0278](../obligations/0278-eight-rulings-and-engine-choices-of-late-november-are-stated-in-contract-prose-and-held-by-no-decision-record.md) item 1 records the gap.

On 2026-12-07 the owner reversed it in [#2302](https://github.com/headwater-ai/headwater/issues/2302), under the heading "Placement default". The owner gave three reasons:

- An adopter writes the same value twice on every document of a bound shelf, and the folder already states it.
- A value written twice is a second truth that can disagree with the folder after a move.
- The rule then matches `shelf.placement_is_primary`, which forbids a restated kind on a homogeneous shelf.

The issue left one clause open: what the engine does with a restated value that equals the folder. On 2026-12-07 the owner answered "Advisory finding". A restated value is advice and never blocks, so a strict run stays green on upgrade. A value that differs from a strictly bound folder stays an error.

## Decision

**The folder supplies the value of a bound facet, and every reader reads that value.** The census records one `FolderBindsFacet` step for each bound facet, after the kind. Where the front matter states no value, the census fills the folder's value in. Each reader reads the filled facets through `headwater_census::census::Row::facets`. The readers are `check`, the query crate, `explain`, `route`, MCP, `generate`, the JSON export and `taxonomy audit`. The front matter that `show` prints and that a writer edits stays as the author wrote it.

**A stated value that differs from a strictly bound folder is an error.** `shelf.bound_facet.disagrees` reports it at the facet's line. It names the shelf, the facet, the folder and the value. A document that states no value gets no finding from this rule or from `facet.required.missing`.

**A shelf names the bindings that a stated value may override.** The shelf member is `overridable: [<facet>, ...]`, and meta-schema 0.16.0 adds it. Each name must be a `{name}` segment of the shelf's path, and the census refuses a name that the path does not bind. On an overridable binding, a stated value that differs is the resolved value, and there is no finding. Every binding is strict unless the shelf names it, so every existing taxonomy keeps its meaning.

**A stated value that equals the folder is a warning from `shelf.placement_is_primary`.** The rule reports it at the restated key, on a strict and on an overridable binding. The remedy is to remove the line. The finding carries no patch, for the reason that [HW-OBL-0103](../obligations/0103-the-front-matter-half-of-a-patch-has-no-writer.md) states: no writer deletes a key inside front matter. A restated kind stays an error from the same rule. The two halves differ in severity because of the owner's ruling on the open clause. The adjudication of #2302 proposed an error and gave silence as the alternative, and the owner ruled for advice.

**A folder name that the facet's value set does not admit is `facet.value.not_permitted`.** That rule reads the filled value, and it reports at line 1, because the value has no line in the file.

The ruling does not supersede or override a record, because no record held the ruling on #2101. It amends the two statements that held it: [the taxonomy model](../spec/taxonomy-model.md#placement-is-primary-metadata-fills-the-gap) and [`headwater check`](../interfaces/headwater-check.md).

## Consequences

**Migration.** An adopter who obeyed #2101 has a restated value on each document of a bound shelf. Nothing has to change before the upgrade. After it, each restated value that equals its folder is a warning from `shelf.placement_is_primary`, and `check --strict` still passes. Each line is redundant, and the remedy is one deletion per document, for example `sed -i '/^context: billing$/d'` over the files of one folder. A value that differs from a strictly bound folder was an error before and is still an error.

**headwater/standard 5.10.0** restates `OB-PLACE-2` for the strict half alone, and the promotion threshold of `CT-PLACE-2` names a differing value only. `CT-PLACE-1` discharges the restatement half under `OB-PLACE-1`. No rule identifier is added, so an engine inside the package floor skips no rule.

**Four rule versions move:** `shelf.bound_facet.disagrees` to 2, `shelf.placement_is_primary` to 3, `facet.required.missing` to 3, and `facet.value.not_permitted` to 4. A warm cache from the editions before holds verdicts that the new editions do not reach.

**What reopens the restatement half.** Reopen the severity when an adopter shows that the warnings cost more than the second truth they prevent. Silence is the alternative. It is cheaper for an adopter who stated every value. But a stated value that agrees with the folder today can go stale after a move, and then nothing reports it. The patch half opens when a writer for key deletion in front matter lands under HW-OBL-0103.

**Amended on 2026-12-15 by [#2383](https://github.com/headwater-ai/headwater/issues/2383): the restated bound value carries a patch.** The Decision above says that the warning carries no patch. Since #2383, the finding carries `Patch::Remove`, and `headwater check --fix` removes the line. The removal changes no resolved value, because every reader takes the value from the folder. The writer cuts the bytes of the line out of the source and changes no other byte, so a CRLF file keeps each CRLF. A comment after the value stays, on a line of its own. The finding gets no patch in two cases. The first is a file that is not Markdown, whose front matter is a comment header. The second is a facet that decides the kind on a shelf that is not homogeneous, which `taxonomy validate` refuses. A value that differs from a strict binding keeps its error and gets no patch, because it has two remedies. A restated kind also keeps its error with no patch. The rule reports any value of the kind, and that value can show a file in the wrong folder. `shelf.placement_is_primary` moves to version 4. `engine/crates/cli/tests/bound_facet.rs` holds the cases.

**Out of scope.** A shelf that binds its own discriminator still resolves the kind from the front matter. The folder binding comes after the kind and decides no kind. So `taxonomy validate` refuses such a shelf under `determinism`. A document on it must state the discriminator, and the remedy of `shelf.placement_is_primary` for that restatement would remove the line and un-type the document.

**Extended on 2026-12-28 by [HW-DR-0207](0207-a-root-shelf-path-stands-for-each-corpus-root.md): the corpus root is a second place that supplies a value.** A facet with `value_from: root` takes the identifier of the corpus root of the document. It uses the two findings of this record, and both rules move one version. Nothing about a facet that a folder binds changes.
