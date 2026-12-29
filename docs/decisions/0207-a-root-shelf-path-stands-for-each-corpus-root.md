---
id: HW-DR-0207
status: current
status_since: 2026-12-28
summary: "`{root}` in a shelf path stands for each corpus root. One declared shelf stays one shelf by name, and under several roots the lock holds a list of paths for it. `{shelf}` in an output is then each folder. The record also rules named roots, `{root:<id>}` in an output or a `governs` target, and a facet that takes its value from the root."
last_verified: 2026-12-28
title: "207 — A `{root}` shelf path stands for each corpus root"
provenance:
  warrant: asserted
  agency: agent
  drafted_by: claude-opus-5-6
  activity: draft
  evidence_basis: evidenced
relations:
  constrains:
    - HW-DR-0146
  traces_to:
    - HW-DR-0125
    - HW-DR-0139
    - HW-DR-0074
  governs:
    - engine/crates/resolve/src/shelf_path.rs
    - engine/crates/census/src/shelves.rs
    - engine/crates/generate/src/shelf_index.rs
---

# 207 — A `{root}` shelf path stands for each corpus root

## Context

One organization publishes one taxonomy package, and each repository reads it from its own corpus root through `{root}` ([HW-DR-0146](0146-a-shelf-path-that-opens-with-root-is-read-from-the-corpus-root.md)). One corpus can also list several roots, one for each team or service ([HW-DR-0125](0125-a-monorepo-is-one-corpus-whose-declaration-lists-several-roots-under-one-lock.md)). The two did not combine. Engine 0.20.2 refused a `{root}` shelf under two roots, and the refusal told the adopter to override the path of each shared shelf. An override names one folder, so the documents of every other root stayed without a kind.

HW-DR-0146 stated two conditions that open it again. The first is a consumer with several roots that needs one declared shelf under each. The second is a hub that declares an output under the corpus root. [#2842](https://github.com/headwater-ai/headwater/issues/2842) reports both. The owner ruled on 2026-12-28 to build it.

## Decision

### `{root}` in a shelf path

**`{root}` in a shelf path stands for each corpus root.** `{root}/decisions/**` under the roots `docs/a` and `svc/b/docs` types the documents of `docs/a/decisions/` and of `svc/b/docs/decisions/`. The package stays as it was published, and the repository overrides nothing.

**One declared shelf stays one shelf by name.** Under two or more roots, the lock writes the `path` of the shelf as a list. It holds one path for each root, in the order of the declaration. Under one root it writes the string that it wrote before. The alternative is one shelf for each root. That breaks each reference to a shelf by name, for the reason that HW-DR-0146 gives.

**No author writes a list.** The meta-schema keeps `path` a string, and `taxonomy resolve` writes the list after it holds the taxonomy to the meta-schema. Reopen this when a consumer needs one shelf over folders that are not one path under each root.

**A document takes the path that matches it.** Corpus roots never overlap, so one path of a shelf matches a document at most. The specificity of the match is that of the matched path. So a narrower literal shelf in one root wins there, and it has no effect in the other roots. A bound segment such as `{domain}` is read at the position that it has under that root. Determinism holds each path, and it reports a tie between two shelves once.

**An override still wins.** A consumer that overrides the `path` of a shared shelf with a literal path has a shelf in that one place.

### `{shelf}` in an output

**`{shelf}` is the folder that the `path` of the shelf opens with, before the first glob or bound segment.** Where the shelf has one path under each root, `{shelf}` is each of those folders. A `shelf_index` or a `shelf_sections` then writes one file in each folder, and each file lists the documents under its own folder. So `{shelf}/README.md` of the standard package works with no edit. A shelf whose author wrote a wildcard, such as `docs/*/design/**`, has one path, and `{shelf}` stays `docs` there.

**An output that is one path lists the whole shelf**, from every root.

Four rules follow for a shelf that stands in several folders:

- A folder with no document gets no file. One line of the report names all the empty folders of the shelf.
- A projection that states an `identity` and writes `{shelf}` writes nothing, because one identifier cannot name several files.
- A `relation_view` that writes `{shelf}` writes nothing, because a view is one file. It takes one literal path.
- The site navigation puts the shelf in one group, and that group names the index of each folder with the folder beside the label.

### `headwater new`

**`headwater new` needs `--directory` for a shelf that stands under several roots.** Without it, the command refuses and lists the folders. The first root is no default, because the order of a list does not say where a document belongs. The directory that the caller names picks the root. The sequence of an identifier runs over all the roots.

### Named roots

**`corpus.roots` can also be a mapping from an identifier to a path**, such as `{planner: docs/a, billing: docs/b}`. The list form stays, and its roots have no identifier. An identifier matches `[a-z][a-z0-9_-]*`.

**`{root:<id>}` names one root where exactly one path is necessary: a projection `output` and a `governs` target.** An identifier that no root has is refused, and the message lists the identifiers.

**`{root:<id>}` in a shelf path is refused.** A publisher has no roots, so it cannot tell a tie from two different roots. The message says to write the literal path in the overlay, or `{root}`. Reopen this when a hub needs a shelf in one named root of each consumer.

**`{root}` in an output is the one corpus root, and under several roots it is refused.** An output is one path. The message lists the identifiers and names `{root:<id>}`, and it names `{shelf}` for a file in each folder. The placement rule is that of a shelf path: the whole first segment, with a segment after it. An output that holds `{root}` and `{shelf}` is refused, because `{shelf}` opens at the repository root.

**An output in a named root lists the whole shelf.** The identifier says where the file goes, and it does not say which documents the file holds. A filter on the root facet narrows the list.

**`{root}` in a `governs` target stays unresolved under several roots.** A target is the statement of one author in one document. A silent union binds a file in a root that the author did not mean. Two targets with `{root:<id>}` say both.

**`{root}` in the `scope` of an anchor means each root**, as in a shelf path, because a scope is a set of paths. That statement is for [#2529](https://github.com/headwater-ai/headwater/issues/2529), which owns that scope.

### The root as a facet

**A facet can take its value from the corpus root of the document.** The declaration is `facets.service: {type: string, volatility: stable, value_from: root}`, and the value is the identifier of the root. The mechanism is that of a facet that a folder fills ([HW-DR-0139](0139-a-bound-facet-takes-its-value-from-its-folder.md)). So each rule, condition, filter and export reads the value as it reads any other facet, and `headwater explain` prints the step that gave it. `root` is the one value of `value_from`. Reopen this when an adopter needs a value that is not the identifier.

**A document does not state the value.** A stated value that differs is an error from `shelf.bound_facet.disagrees`. A stated value that is equal is a warning from `shelf.placement_is_primary`, and `headwater check --fix` removes the line. `headwater new` refuses `--facet` for it, and `headwater split` refuses a column that maps to it. No shelf can make the value `overridable`, because no shelf gives it. A document of every kind has the value, also where its kind does not name the facet. A file under no corpus root has none.

**The lock holds the identifiers inside the facet.** `taxonomy resolve` writes `roots: {planner: docs/a, billing: svc/b/docs}` beside the member. No source can write that block, because the meta-schema does not have it. A published package holds the member alone.

**A resolve refuses the facet when no corpus root has an identifier.** The message shows the mapping to write, such as `roots: {main: docs}` for one root. So a package with this member makes each consumer name its roots.

**Four other declarations of such a facet are refused, by a resolve and by a publish:**

- an engine role on the facet, because the engine writes the value of that role
- a `type` that is not `string`
- the facet as the `discriminator` of a shelf, because the kind comes before the value
- the facet as a placeholder in the path or the layout of a shelf, or in the pattern of an identifier

**The set of values is open unless the taxonomy closes it.** With `values`, `facet.value.not_permitted` reports each document under a root whose identifier is outside the set. A condition or a filter that names another value is then refused at resolve. Without `values`, any identifier is a value. So a filter with a misspelled identifier admits nothing, and no message says so.

## Consequences

**The engine carries all of this record but the scope of an anchor**, which waits for #2529.

**No taxonomy that resolved before changes.** Every declaration that this first part gives a meaning was refused. A lock with one root, or with literal shelves, keeps its bytes. So the rule set of the engine and the format of the lock keep their numbers. An older engine that reads a list says that the shelf declares no `path`, and it stops.

**One output form changed.** An engine before named roots wrote `{root}/INDEX.md` into a folder with the name `{root}`. A repository with one root and such an output now gets the file under its root. The old folder stays for its owner to delete. The lock of the earlier engine holds the output unfilled. `headwater generate` refuses that lock and names `headwater taxonomy resolve`.

**The lock records the identifiers with the roots.** Its `corpus_roots:` block is a mapping where the roots have identifiers, and a list where they have none. A lock has the block when a shelf path, an output or a facet took a root. An identifier that moves to another path changes where an output goes and which documents have the value. So a renamed identifier, two exchanged identifiers and a moved root each make the lock stale. A `governs` target is read at check time, so it puts no root in the lock.

**A publisher holds each identifier apart.** `taxonomy publish` keeps `{root}` and `{root:<id>}` in an output, and it checks a copy where each identifier is a folder of its own. So `{root:a}/INDEX.md` and `{root:b}/INDEX.md` for two shelves are two files. No publisher knows the identifiers of its consumers, so `taxonomy resolve` in the repository of the consumer refuses an unknown one.

**An export holds an identifier as the value of a facet, and nowhere else.** The JSON export gives the value of a root facet on each document. The corpus descriptor names a root by its path. The JSON Schema export does not require the facet, because an editor reads front matter alone.

**A package that uses `value_from` needs an engine of 0.21.0 or later.** An earlier engine refuses the source of such a package at `taxonomy resolve`. It does not refuse a lock that a later engine wrote, and it reads the facet as one that nothing gives a value. So a package states the floor in `requires_engine`.

**Two rule versions move:** `shelf.bound_facet.disagrees` to 3 and `shelf.placement_is_primary` to 5.

**A package whose shelves all open with `{root}` can be published.** `taxonomy publish` read `{shelf}` of each such shelf as an empty prefix, so two of them with `{shelf}/README.md` looked like one file. The publisher now reads the outputs under the deferred root, as it reads the paths.

**The corpus descriptor names one entry point for each shelf.** For a shelf under several roots, that is the first document of the whole shelf in reading order.

**The JSON Schema export and `taxonomy kinds` give one row for each path.** Each row keeps one string for the path, so neither format changes.
