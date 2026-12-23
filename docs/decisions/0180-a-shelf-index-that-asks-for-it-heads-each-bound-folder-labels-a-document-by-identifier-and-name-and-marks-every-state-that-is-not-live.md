---
id: HW-DR-0180
status: current
status_since: 2026-12-18
summary: "A shelf_index entry that states `show` can head each folder value that the shelf path binds. It can label a row `ID — name` and mark every state that is not live. An entry with no `show` keeps its flat list and its terminal marks, and emitter set 2 escapes its link text. The member names no facet, so it does not bring back `group_by`."
last_verified: 2026-12-23
title: "A shelf index that asks for it heads each bound folder, labels a document by identifier and name, and marks every state that is not live"
provenance:
  warrant: asserted
  agency: agent
  drafted_by: claude-opus-5-5
  activity: draft
relations:
  constrains:
    - HW-DR-0108
  governs:
    - engine/crates/generate/src/shelf_index.rs
  traces_to:
    - HW-DR-0139
    - HW-DR-0154
    - HW-IFACE-headwater-generate
---

# A shelf index that asks for it heads each bound folder, labels a document by identifier and name, and marks every state that is not live

## Context

An adopter keeps a register of design documents in folders that bind two facets, such as `docs/design/{context}/{team}/`. They want the generated shelf index to replace their hand register (#2378). The index that `headwater generate` writes is one flat list. A row shows the name of the document, or its identifier when it has no name, and never both. A row marks a terminal state such as `superseded`, but a `draft` row looks the same as a `current` row. So the adopter kept a second register by hand, and the two drifted.

The adopter asked for three things. The first is a heading for each folder that binds a facet. The second is a label of the form "identifier — title". The third is the state of a document that is not live. They also asked that a shelf with no bound facet and no title keep the bytes it has today.

Two earlier rulings limit the answer. The owner removed `shelf.group_by` on 2026-12-07 (#2263). The owner ruled that the folder binding of [HW-DR-0139](0139-a-bound-facet-takes-its-value-from-its-folder.md) is the one way to put documents of a shelf into groups. #123 and #427 made the name the default label, because an index of bare identifiers was hard to read.

## Decision

A `shelf_index` entry can state `show`, a list of one or more of three values. Each value is independent of the others.

- `bound_facets` writes one heading for each value that a document of the index holds, for each facet that the shelf path binds. Two bound facets nest in pattern order, `##` and then `###`, to level 6. The value is the one that every reader reads. On an `overridable` shelf, a value that the document states decides the heading. Groups follow the bytes of each value, which is the path order of the sidebar. Inside a group, the rows keep the reading order that [HW-DR-0108](0108-the-site-sidebar-lists-a-shelf-in-path-order-and-the-shelf-index-keeps-the-reading-order.md) gives the index. A filter runs first, so a value with no admitted document gets no heading. A shelf whose path binds nothing writes its flat list.
- `identifier` labels a row `ID — name` when the document has both. With one of the two, the row shows that one. With neither, it shows the file name.
- `state` marks each row whose state is not live, in the form ` (draft)`. The engine reads the role of the state and never its name. A live state, a document with no state, and a value that the facet does not declare get no mark.

An entry that states `show` also escapes the link text, so a title that holds `]` stays one link. The escape copies a closed code span unchanged.

The member names no facet. It reads the folder binding of HW-DR-0139, and it adds no second way to group a shelf, so the #2263 ruling stands. The engine refuses `show` on every kind but `shelf_index`, an empty list, and a value named twice. The meta-schema refuses a value outside the three. The pointer page of an entry with `committed: false` ([HW-DR-0154](0154-a-list-with-one-row-for-each-document-is-not-stored-where-documents-take-consecutive-numbers.md)) names no document, so it ignores `show`. The full list that `headwater export --into` writes uses it.

`show` is opt-in, and the default does not change. A default would move 399 rows in the 14 stored indexes of this repository, and every stored index of every adopter when they upgrade. It would also print `HW-DR-0135 — 135 — …` here, because the titles of these decision records open with their number.

**This decision reopens when** a second adopter states `show` with all three values, or when the owner rules that the default should change. The emitter stays the same then. The cost is a raise of the emitter set, which moves every stored index and every `.headwater/corpus.json`.

## Consequences

- An adopter adds one line to a `shelf_index` entry, `show: [bound_facets, identifier, state]`, and the index can replace a hand register. An engine older than meta-schema 0.25.0 refuses the member by name, so the engine must be upgraded first.
- An index with no `show` keeps its flat list of names and its terminal marks. No stored index of this repository moves, because no entry here states `show`.
- A title with an unbalanced `]` broke its link in an index with no `show` until emitter set 2. The fix moved default bytes, so it waited for a raise of the emitter set.
- `shelf_sections` takes no `show`, because its heading is already the document.

**Note of 2026-12-23 (#2551).** Emitter set 2 is the raise that the second consequence waited for. Every `shelf_index` entry now escapes its link text, with `show` or with none. So an index with no `show` does not keep its bytes where a title holds `\`, `[`, `]`, `<` or a backtick that nothing closes. Every other byte of such an index stays, and it still marks the terminal states alone. The ruling that `show` is opt-in stands, and so does the condition that reopens this decision. A `shelf_sections` file still takes no `show`. From emitter set 2, it marks every state that is not live on the pointer line under each heading, as `show: [state]` marks a row. The [interface contract](../interfaces/headwater-generate.md) states both clauses.
