---
id: HW-SPEC-taxonomy-resolution
status: current
status_since: 2026-09-30
summary: "How six crates load taxonomy sources, prove that overlays commute, merge them, resolve references last, and write the content-hashed lock."
last_verified: 2026-11-26
title: "Taxonomy resolution"
provenance:
  warrant: asserted
  agency: agent
  drafted_by: claude-opus-5-5
  activity: measure+draft+revise
  evidence_basis: evidenced
relations:
  governs:
    - engine/crates/yaml/src/**
    - engine/crates/ref/src/**
    - engine/crates/meta/src/**
    - engine/crates/resolve/src/**
    - engine/crates/lock/src/**
    - engine/crates/hash/src/**
  traces_to:
    - HW-SPEC-engine-architecture
    - HW-SPEC-taxonomy-model
    - HW-SPEC-distribution-and-federation
    - HW-SPEC-check-layer
    - HW-DR-0002
    - HW-IFACE-headwater-taxonomy
    - HW-DR-0040
---

# Taxonomy resolution

## Scope

This spec describes the inside of the resolve stage of [the engine architecture](../spec/engine-architecture.md#pipeline). Six crates under `engine/crates/` build that stage: `yaml`, `ref`, `meta`, `resolve`, `lock` and `hash`.

The stage has two inputs. The first is the base package under `.headwater/packages/`, with the bundles that the consumer selects. The second is the adopter overlay, which is a file such as `.headwater/overlay.yml` or a block of `.headwater/taxonomy.yml`. The stage gives a `Resolution`, and it writes that result as the content-hashed `Lock` in `.headwater/taxonomy.lock`. Every later stage reads the lock and never the sources.

Other documents state what the stage does, and this spec does not repeat them:

- [The engine architecture](../spec/engine-architecture.md#pipeline) states the promise of the stage.
- [The taxonomy model](../spec/taxonomy-model.md#customization-by-composition) states the overlay operations, their preconditions, confluence, the `$`-reference sublanguage and the immutable core.
- [Distribution and federation](../spec/distribution-and-federation.md#publishing) states how a package is published, pinned, vendored and migrated.
- [Q2](../decisions/0002-schema-format.md) states the dialect of a taxonomy source, and [Q22](../decisions/0022-q22-the-integrity-posture-of-a-published-package.md) states the integrity posture of a published package.
- The [`headwater taxonomy`](../interfaces/headwater-taxonomy.md) contract states what an author sees of each verb.

The public Rust API of the crates is not in this spec ([HW-DR-0098](../decisions/0098-an-engine-subsystem-is-described-by-a-technical-design-spec-on-a-shelf-of-its-own-and-its-behavior-stays-where-it-is-already-written.md)). The doc comments of the crates state it.

## Design

### A loader on the Q2 dialect

`yaml` is the only crate that knows YAML. `loader.rs` reads an event stream and gives a tree with a span on every node. A syntax error stops the load, because no tree exists to say more about. A source that nests its collections more than 256 deep also stops the load, before the loader builds a tree. `MAX_DEPTH` states that bound, and it counts block and flow collections together. The tree builder calls itself once for each level, so a source nested 20,000 deep used all the stack and stopped the process with a signal and no message. The loader collects every other refusal, so an author who wrote three anchors reads three lines in one run.

The loader refuses a duplicate key, an anchor, an alias, a merge key and an explicit tag. It also refuses a character that YAML 1.2 does not admit in a stream, such as a raw NUL, BEL or DEL. The load stops at the first one, at its position. The parser ends the stream at a NUL, so a front matter block with one lost every key after it and said nothing (#1737). A `$`-reference is the one reuse mechanism, and an overlay cannot address an alias. `value.rs` has no `Null`, `Bool` or `Int` variant. A scalar keeps its text and its style, because the meta-schema and not the YAML resolver decides a type. `core_schema.rs` gives that type only where a declared type asks for it. So `no` stays the string `no`.

`span.rs` writes each position in the coordinates of an editor: lines and columns from one, and byte offsets into the source. [The check layer](../spec/check-layer.md) anchors each finding to a line, and this is where that line comes from. `json.rs` holds a JSON writer that crates outside this subsystem import. Its reader is the loader, because JSON is a subset of the YAML 1.2 core schema. Before the load, `field` and `count` join each escaped surrogate pair into its character, because the loader refuses a surrogate.

### The `$`-reference sublanguage and the overlay address

`ref` makes one path production executable. An address is written where only an address is legal: a key under `add:`, `override:` and `add_to:`, and an entry of `remove:`. A reference is written in value position, where a literal is also legal, and the `$` sigil tells the two apart. The root set of a reference is closed to `vocabularies` and `package`.

`ref` parses and does not resolve. `Reference::parse` says that a text is well formed, and it says nothing about whether the node exists. Each refusal carries a byte offset, so a finding puts the caret under the segment that is wrong. `Address::is_disjoint_from` is the predicate that confluence uses.

### The meta-schema, in its own dialect

`meta` reads `meta-schema.yml`, which ships with the engine. The meta-schema is a YAML source on the Q2 dialect, and `yaml` loads it as it loads a taxonomy source. JSON Schema cannot resolve a `$`-reference, and a second schema language would drift from the first.

`shape.rs` reads the shape language: eight forms and two modifiers. `schema.rs` turns an overlay address into the shape at the node that the address names. `validate.rs` runs the four checks that one source can decide. They are structural conformance, reference well-formedness, the reserved `package` root, and the rule that an address never reaches into a list. `validate::skipped` names each check that needs a resolved tree, so a caller never reports a pass that it did not run.

Two error types exist, because two different persons read them. A `SchemaError` is a defect of `meta-schema.yml`. A `MetaError` is a finding about the source of an adopter, with a span.

Ten positions of the meta-schema mark a required declaration that has no stated form ([HW-OBL-0043](../obligations/0043-two-meta-schema-surfaces-have-a-required-declaration.md)). Eight value sets are closed to the values that this corpus writes ([HW-OBL-0049](../obligations/0049-the-meta-schema-closes-eight-value-sets-that-nothing-states.md)). The meta-schema has one notion of a required member, and an overlay that supplies a required declaration needs a second ([HW-OBL-0033](../obligations/0033-a-required-declaration-that-an-overlay-may-supply.md)). The code shows the current reading at each of these points, and each obligation holds the open question.

### Two small languages beside the schema

`pattern.rs` is the glob language of a shelf path and of a corpus exclusion. It has four forms: `**` as a whole segment, `*`, `?` and a literal. A segment that is `.` is read away, so `./a/**` matches what `a/**` matches, and `pattern::plain` gives that reading as text (#2528). A shelf path has a fifth form: a whole segment `{name}` binds the facet `name` to the folder at that segment. Only `Pattern::shelf` reads it, and `Pattern::new` reads braces as literal text, so a code-path anchor keeps its meaning. Specificity orders two patterns first by the literal segments before the first `**`, compared position by position from the left, and then by the count of literal characters ([HW-DR-0150](../decisions/0150-a-literal-segment-beats-a-wildcard-at-one-position-before-the-first-any-depth-segment.md)). A bound segment counts as a wildcard segment with no literal character. `Pattern::overlaps` asks whether any path matches both patterns. The determinism rule asks that question with no corpus, so a collision of two shelves is reported before somebody writes the file that shows it.

`identifier.rs` is the template language of an `identifier_scheme` pattern: `{namespace}`, `{slug}` and `{seq:0Nd}`. A `{slug}` is read only in terminal position, because a free token before another segment has two readings. That restriction makes `Template::disjoint` exact in both directions. The grammar is in `meta` because `resolve` and `check` both read it, and `resolve` cannot see `check`.

### The resolver runs in five steps, and the order is deliberate

`resolve/src/lib.rs` runs five steps in this order:

1. Validate every source against the meta-schema (`source.rs`). No partial load exists.
2. Check confluence, statically, before anything merges.
3. Apply every operation. Each one asserts a precondition about the tree. Then fill the corpus namespace. `namespace.rs` takes it from the declaration or from the adopter's overlay, and it refuses two values that differ ([HW-DR-0185](../decisions/0185-the-consumer-declaration-states-the-corpus-namespace-and-an-x-key-belongs-to-the-adopter.md)). It copies the value into each identifier scheme that states none. Before that fill, `tool.rs` leaves out each projection for an agent tool that the consumer did not select ([HW-DR-0202](../decisions/0202-a-projection-names-the-agent-tools-it-is-for-and-a-repository-takes-the-entries-for-the-tool-it-selected.md)). `shelf_path.rs` writes it in place of each `{namespace}` and `{namespace_lower}` of a shelf `path` or `layout`. Neither fill is an operation.
4. Resolve every reference, over the merged tree.
5. Check the immutable core, on the result.

The obvious order resolves a reference when it reads the source. That order freezes the base value of `vocabularies.lifecycle_state` before an overlay that overrides it is read. The override then changes nothing that a check can see.

### Confluence is static

`confluence.rs` reads the operations and never the tree, so its answer does not depend on the base. A publisher can then prove before a release that every subset of its bundles resolves. The check runs over pairs from two different sources, because the file orders two operations of one source.

Two `add` operations commute when no leaf that one writes is a prefix of a leaf that the other writes. Every other pair owns its whole subtree, and `Address::is_disjoint_from` decides it. Two pairs are ordered and not tested. The first is a library entry that writes into an entry it names in `requires` ([HW-DR-0095](../decisions/0095-q67-one-library-entry-may-address-the-keys-of-an-entry-it-names-in-requires-and-confluence-holds-over-the-dependency-order.md)), and `order.rs` puts the dependency first. The second is the adopter's overlay or the hub layer of an assembly, and a selected bundle, except where both `add` one leaf ([#2022](https://github.com/headwater-ai/headwater/issues/2022), [HW-DR-0145](../decisions/0145-an-assembly-overlay-is-a-hub-layer-that-may-add-override-and-remove-and-it-applies-after-every-bundle-it-selects.md)). That pair is the `add` collision of the taxonomy model. The check raises it as `AddCollides` against the operation of the adopter's overlay or the hub layer, and the bundle is the declaring file ([HW-DR-0147](../decisions/0147-an-overlay-add-that-writes-a-leaf-a-bundle-adds-is-a-collision-and-taxonomy-diff-reports-it-under-addressability.md)). `order.rs` puts the adopter's overlay or the hub layer after every other overlay. It refuses a cycle among the selected bundles, and a dependent write whose dependency the selection lacks.

### Operations with preconditions

`operation.rs` reads an overlay as operations of five kinds: `add`, `override`, `add_to`, `remove_from` and `remove`. It computes the set of leaves that each `add` writes. The addressed path is the wrong input to the confluence predicate. The design-spec bundle adds `kinds.design_spec`, and the adopter overlay adds `kinds.design_spec.identifier`. The two addresses overlap, and the written leaves do not.

`merge.rs` applies each operation and returns a new tree. A failed operation therefore leaves no half-applied tree. An `add` writes its value leaf by leaf (`graft_leaves`), and each leaf asserts its own absence from the tree that the operation meets. A parent mapping that another overlay made is therefore not a collision. Whether a bundle may extend a list with `add_to` is an open question ([HW-OBL-0031](../obligations/0031-list-extension-in-an-add-only-overlay.md)), and this spec states no answer.

### References resolve last

`references.rs` collects every substitution against the merged tree before it writes one. So no reference reads a value that another reference put there. A scalar is a reference only where the shape at its position carries `reference: allowed`. Elsewhere, `$` is an ordinary character. In a position that admits a reference, `$$` is one literal `$`.

### The core is checked on the result

`core.rs` reads the resolved taxonomy and never an operation. An overlay can rename every shelf and every state, and it passes. A requirement names a role or a purpose, never a name, so the satisfier of a `facet_role` requirement is the facet that carries the role. The refusal names the operation that removed the last satisfier, so the author does not search thirty lines. A relation family is lifecycle-sensitive when a member declares `lifecycle_sensitive: true` or declares `on_target: {set_state: ...}`.

### Validation of the result

`rules.rs` runs the checks of `headwater taxonomy validate` that read a resolved tree. `RULES` lists every item of the list in [the taxonomy model](../spec/taxonomy-model.md) and where it runs. `Ran::Partly` marks a rule that this code decides in part, because the other part needs a declaration that the language does not have. A finding here names an address and no line. A merged tree does not know which source declared a node, and an overlay writes the same address. `Resolution::validate` in `lib.rs` holds the operations, so it adds the source back in two places. A refused shelf path names the source that wrote it. A name that a `remove` orphaned is reported at that `remove`, with its source and its line. An orphan that no `remove` covers keeps the address of the declaration that reads it.

### Selection, assembly and templates

`package.rs` reads the consumer declaration and the package manifest, and it gives the resolver an ordered list of sources. It reads the corpus roots through `roots.rs`, which takes `corpus.root` or `corpus.roots`. The second is a list, or a mapping from an identifier to a path. `roots::placeholder` is the one parser of `{root}` and `{root:<id>}`, and each reader of a path that names a root calls it. `roots.rs` refuses a root that is absolute or that climbs above the repository root. It also refuses a list that is empty, repeats a root or holds one root under another ([HW-DR-0125](../decisions/0125-a-monorepo-is-one-corpus-whose-declaration-lists-several-roots-under-one-lock.md)). After the last refusal it returns each root in its normal form, and this is the one place a declared root is normalized (#2528). So `docs/` and `./docs` are `docs`, and `.` and `./` are the repository root, which is the empty string to the engine and `.` to a reader (`roots::shown`). A refusal quotes the root as written. `containment.rs` holds that test, and each reader and writer of a declared path calls it (#1967). That test reads the text of the path. `containment.rs` also holds `leads_out`, which follows each symbolic link on the literal part of a declared path. `package.rs` gives that test to `roots.rs`, which asks it of each corpus root as written, and a root that leads out of the repository is refused ([HW-DR-0141](../decisions/0141-a-configured-path-is-judged-by-where-its-symbolic-links-lead-and-one-that-leads-out-of-the-repository-is-refused.md)). `sites.rs` reads `corpus.sites` into `Consumer::sites`, and it refuses each site that the engine cannot read ([HW-DR-0179](../decisions/0179-a-team-declares-how-its-site-reads-links-and-anchors-one-directory-at-a-time.md)). `package.rs` also calls `leads_out` on each site root. The sites are not a source of the lock. `package.rs` refuses a list or a mapping under `taxonomy.digest`, a list under `taxonomy.overlay`, and any value but a list under `taxonomy.bundles` or `corpus.exclude`. A value read as absent is a setting that the engine dropped (#2730). A refusal from `package::consumer` prints each control character of a value as visible text. An error of the YAML loader that `source.rs` returns does the same ([HW-DR-0132](../decisions/0132-every-verb-that-prints-a-document-value-writes-it-through-headwater-paint-visible.md)). `unread_key.rs` holds the keys that the readers of the declaration take at the top level, under `taxonomy` and under `corpus`, and it names each other key there (#2550). A change that adds a key to a reader adds it to that list too. `declared_overlay.rs` holds the two forms of the overlay: a path, or a mapping whose spans are positions in the declaration. Its `source_bytes` gives the bytes that the digest of a lock source is over. For the declaration these are a canonical text of the block alone. The lock and `taxonomy.lock.stale` both read a source through it ([HW-DR-0193](../decisions/0193-an-adopter-writes-its-overlay-as-a-block-of-the-declaration-and-the-lock-holds-a-digest-of-the-block-alone.md)). The manifest and the taxonomy source are two files or two blocks of one file, because `package` is a reserved reference root. `one_file.rs` holds the second form: the test for it, the `release:` block that ends the manifest, and the engine floor that a publish asks for. The source of that taxonomy is the text of the whole manifest, so each span is a line of `package.yml` ([HW-DR-0194](../decisions/0194-a-one-file-package-holds-its-release-record-as-the-last-block-of-the-manifest-and-the-digest-covers-the-text-above-it.md)). `selection.rs` finds the bundle that a consumer left out. It derives the answer from the same traversal as the refusal, and it does not read `requires` ([HW-DR-0040](../decisions/0040-q40-whether-extends-bundle-requires-and-an-overlay-s-taxonomy-key-are-a-mechanism-or-a-label.md)). `assembly.rs` resolves a named selection of the bundles of one package. It marks the overlay of the recipe as the hub layer, and it refuses an overlay that holds no operation. A recipe can also live outside the package that it selects from, in a folder of a hub. `recipe_at` reads such a recipe, and it refuses one that declares no `from.digest`. `pinned` holds the package to that digest with `release::verify` before it reads the manifest, the taxonomy or a bundle. A recipe inside its package that declares `from.digest` is refused, because the recipe is a file of the release that it would pin.

`shelf_path.rs` fills a shelf path whose first segment is `{root}` with the corpus root of the consumer ([HW-DR-0146](../decisions/0146-a-shelf-path-that-opens-with-root-is-read-from-the-corpus-root.md)). `resolve_corpus` runs it after the merge and the corpus namespace fill, and before the references resolve. `repository()` and the candidates of `taxonomy migrate` and `taxonomy diff` call `resolve_corpus` with the declaration of the consumer. `resolve` passes none, so a publisher keeps `{root}`, and `rules::publishable` reads a copy that is filled under the deferred root `ROOT`. The fill refuses `{root}` in any place but the whole first segment. The same fill reads each projection output, where `{root:<id>}` takes the root with that identifier. An output is one path, so `{root}` there is refused under several roots. The deferred copy of a publisher reads `{root:<id>}` as the folder `ROOT-<id>`. In a shelf path, under several roots, the fill leaves `{root}` in place, and `expand` writes one path for each root after the meta-schema has held the tree ([HW-DR-0207](../decisions/0207-a-root-shelf-path-stands-for-each-corpus-root.md)). `paths` is the one reader of a `path` that can be a string or a list. A facet with `value_from: root` takes the roots at the same two points. The fill refuses it where the roots have no identifier, and `give` writes `roots:`, a mapping from identifier to path, into the facet beside `expand`. `root` is reserved, so `rules.rs` never reads `{root}` as a facet binding. Determinism also refuses a facet named `root`.

`tool.rs` is the one reader of the `harness:` line of the declaration. `package.rs` carries the answer as a value, a refusal included, because a line that no projection depends on stops no resolve. `keep` drops each `agent_rules` that is for other tools, and it records the position of each. `Resolution::list_owners` skips those positions, so a refusal of `projections.<i>` names the source that wrote the entry.

`template.rs` holds each template of a package against the taxonomy of that package. `publish` calls it, because only that verb sees every bundle a package ships. A placeholder is skipped and not typed. A template with a kind name and no readable front matter is refused, so that no publisher has a bypass.

### Flatten, render and order

`flatten.rs` renders a named assembly as one package with no bundle selection at run time. When the recipe pins its package by digest, `distribution.derived_from` records that digest as `package_digest`. Where the recipe states `one_file: true`, it puts the taxonomy and the conformance rules into the manifest, and it raises the engine range with `one_file::raised`. It returns bytes and writes no path, so a test can hold the equality before publication writes a byte. `render.rs` writes a resolution back as text in one canonical form. It keeps the declaration order, and it writes a scalar plain where every character allows it and double-quoted otherwise. The round-trip fixture reads that text again, and the lock hashes it.

### Publishing, release and migration

`release.rs` holds the digest of a published package. The digest proves that the artifact on disk is the artifact that the consumer pinned. It does not prove who published the artifact ([HW-OBL-0115](../obligations/0115-a-pinned-digest-authenticates-the-pin-and-never-the-publisher.md)). `vendor` reads the name, the version and the engine range from `package.yml`, which the digest covers, and not from the header of the record. No crate of this subsystem opens a socket, and `headwater-fetch` turns a location into a directory before `vendor` reads it.

A corpus states the engines it asks for in the `engine` line of `.headwater/taxonomy.yml`, and a package states the engines it needs in `requires_engine`. `package::sources()` refuses the pair when no version is in both ranges, and the refusal names both ranges. `release::overlap` makes that decision with the comparator parser that `release::satisfies` uses. `release::satisfies` stops at the first comparator that does not hold, and `release::overlap` reads every comparator. So each place that takes a range as input calls `release::readable` first. A range with an unreadable comparator is refused wherever that comparator stands ([#2396](https://github.com/headwater-ai/headwater/issues/2396)). It looks for one version that both ranges take, among the versions at each bound and next to it. Both functions read a version as SemVer 2.0.0, and a pre-release satisfies only a range that names one of the same three numbers ([HW-DR-0157](../decisions/0157-a-package-version-is-read-as-semver-2-0-0-and-a-pre-release-satisfies-only-a-range-that-names-one.md)). `package::consumer()` refuses an unquoted range that starts with `>`, because YAML reads that `>` as the start of a folded block. That refusal names the `engine` key and shows the line in quotes. `package::consumer()` also refuses a range with build metadata, which `release::names_a_build` finds, and it reads the `engine_label` key. `release::is_build_label` holds the grammar of a label for the key and for `release::BUILD_LABEL`, the label that this engine was built with. The two stay out of `readable` and `satisfies`, because `taxonomy diff --to` gives a `+` a meaning ([HW-DR-0195](../decisions/0195-a-build-label-is-a-name-of-its-own-and-a-corpus-asks-for-it-with-the-engine-label-key.md)). `engine/crates/resolve/tests/engine-ranges.tsv` is the case table of the range syntax. Two scripts choose a release before an engine is installed, and their fixtures hold each script to the same table.

`migration.rs` reads the migration payload of a major version. The split between a mechanical step and a judgment step is derived from the target list of each step. One target is mechanical, two or more are a closed choice, and none is a re-statement. A `task:` on a mechanical step is refused, not dropped. The publisher holds the target half against the base with every bundle, and the source half against the base alone.

### The lock

`lock` writes one resolution with a digest over it. The identity of a resolution is its canonical text, and `render` makes that text the same for every legal order of an overlay set. A reader can compute that identity from the file in front of them, which a tree identity does not allow.

`write` runs every rule of `taxonomy validate`, and it returns the findings instead of a lock when a rule fires. So a lock is always a validated taxonomy. `read` checks the format, the digest and the `rules` field against the rule set of the engine. A lock that another rule set validated is refused. After the digest check, `read` runs one rule again (`rules::contained`). It is the half of `projection targets` that holds each shelf path and each projection output inside the repository. So a lock that somebody edited and digested again cannot send a writer outside the repository (#1967). `read` has no tree, because it also reads lock text from git. `at` reads the lock of a tree. After `read`, it follows the symbolic links on each shelf path and projection output with `containment::linked_out`. So a link made after the lock was written cannot send a writer outside the repository either ([HW-DR-0141](../decisions/0141-a-configured-path-is-judged-by-where-its-symbolic-links-lead-and-one-that-leads-out-of-the-repository-is-refused.md)).

Where the resolution filled a corpus root into a shelf path, a projection output or a facet, the lock writes a `corpus_roots:` block. The block is a list of the roots, and it is a mapping from identifier to path where the roots have identifiers. A lock that filled none writes no block. The digest does not cover the block, as it does not cover `founded:`, so the lock format stays 3. `taxonomy.lock.stale` reads the block to report a change of a corpus root or of its identifier. Where the declaration states `corpus.namespace`, the lock writes the value in a `corpus_namespace:` line. That line is also outside the digest, and the same rule reads it to report a change of the namespace. Where a projection names an agent tool, the lock writes the selection in a `harness:` line, on the same terms.

Each source path and each part of a `founded:` record in the lock reads back as the resolution holds it. `lock` writes such a text with no quotation marks where the loader gives the same text back, and as a double-quoted scalar everywhere else (#2699).

The `adoption` block is the one authored part of the lock. `taxonomy resolve` carries it through unchanged, and the digest does not cover it. `rewrite_adoption` replaces the block and does not resolve again. `authored_at` reads the block when the rest of the lock does not read. `diverged` names the block only when every line outside it is identical. No document states which lines are authored and which are generated ([HW-OBL-0082](../obligations/0082-the-lock-is-half-generated-and-half-authored-and-nothing.md)), so this paragraph describes the code and does not make the rule.

### One SHA-256

`hash` is FIPS 180-4 SHA-256 in about eighty lines, with no dependency. The lock, the census and the check cache hash, and they must agree on the digest of one byte string. So one implementation exists, and no other crate carries a second. The crate also carries `normalized`, which removes white space that changes no word. `doc` and `check` both apply it before they digest text, so the two crates agree on what a white-space edit is. `digest` writes the `sha256:` prefix, so a later engine can change the function and name it. [Q22](../decisions/0022-q22-the-integrity-posture-of-a-published-package.md) records why the package digest uses this function and not a vetted crate.

## Invariants

A change to these crates must keep each of these. Each item names the test that holds it. That test is in the `tests/` directory of the crate or in the unit tests of the module.

- **The loader keeps the Q2 dialect.** Each accepted source loads to its recorded tree (`accepted_sources_load_to_the_recorded_tree`), and each rejected source reports its recorded errors (`rejected_sources_report_the_recorded_errors`). The sources of this repository load (`this_repositorys_own_sources_load`). A character that YAML 1.2 does not admit stops the load at its own line and column (`a_character_yaml_does_not_admit_is_refused_where_it_stands`). A source with a tab, CRLF, NEL or an escaped NUL still loads (`a_printable_source_still_loads`).
- **One grammar reads every address and every reference** (`addresses_parse_to_the_recorded_segments`, `references_parse_to_the_recorded_root_and_address`, `scalars_classify_to_the_recorded_reading`). Disjointness is recorded for each pair (`address_pairs_record_which_subtrees_overlap`).
- **A source validates to its recorded verdict** (`taxonomy_sources_validate_to_the_recorded_verdict`, `overlay_sources_validate_to_the_recorded_verdict`), and the meta-schema reads to its recorded shapes (`the_meta_schema_reads_to_the_recorded_shapes`).
- **No order of an overlay set changes the result** (`no_permutation_of_an_overlay_set_changes_the_result`), and no order changes the digest (`every_order_of_an_overlay_set_produces_one_digest`).
- **A resolved taxonomy resolves to itself** (`a_resolved_taxonomy_resolves_to_itself`), and each case resolves to its recorded result (`every_case_resolves_to_the_recorded_result`).
- **Each rule that runs in `rules.rs` has a case that fails it** (`every_rule_that_runs_here_has_a_case_that_fails_it`).
- **Each overlay of this repository reaches a declaration that is there** (`every_overlay_of_this_repository_reaches_a_declaration_that_is_there`).
- **A declared dependency applies first, and every order of one selection writes one lock** (`every_order_of_a_selection_writes_one_lock_with_dependencies_first_and_the_rest_in_name_order`, `a_reordered_selection_is_not_a_stale_lock`, `the_shipped_set_applies_each_dependency_before_its_dependents`), and a cycle names each bundle in it (`a_cycle_of_three_names_each_bundle_in_it_and_no_other`).
- **The adopter's overlay applies after every selected bundle** (`an_adopter_overlay_given_first_applies_after_every_bundle`, `a_consumers_overlay_overrides_and_removes_what_its_selected_bundles_add`, the cases `adopter-overrides-a-bundle` and `adopter-removes-from-a-bundle`), and two bundles beside it that do not commute are still refused (`two-bundles-conflict-beside-an-adopter`).
- **The hub layer of an assembly takes the same order** (`a_hub_layer_given_first_applies_after_every_bundle`, the cases `hub-overrides-a-bundle` and `hub-removes-a-base-declaration-and-adds-a-kind`). The resolver still refuses an `add` over a leaf that a bundle adds (`hub-adds-over-a-bundle-leaf`). It also refuses two bundles beside it that do not commute (`two-bundles-conflict-beside-a-hub`), and a `namespace` in it (`hub-declares-a-namespace`).
- **The digest is over the canonical text and not the file** (`the_digest_is_over_the_canonical_text_and_not_the_file`), and the committed lock is what the sources resolve to (`the_committed_lock_is_what_the_sources_resolve_to`).
- **One shared `{root}` shelf types a document under each corpus root, and a shelf without `{root}` keeps its path** (`one_shared_shelf_types_the_proposals_under_three_corpus_roots`, `a_repository_relative_shelf_keeps_its_meaning` in the CLI target `shelf_root`).
- **One shared package types a document under each of several corpus roots, with no override** (`one_shared_package_types_a_document_under_each_of_several_roots` in the CLI target `shelf_root`).
- **An output goes into the corpus root that it names, and one that no root fills writes no lock** (`an_index_goes_into_the_root_that_the_package_names`, `an_output_that_no_one_root_fills_is_refused_and_writes_no_lock` in the CLI target `shelf_root`).
- **The record of roots with no identifier keeps its bytes** (`the_record_of_roots_with_no_identifier_keeps_its_bytes` in the CLI target `shelf_root`).
- **A lock from another rule set or format is refused** (`a_lock_whose_rules_field_is_stale_is_refused_and_names_the_remedy`, `an_old_format_lock_is_refused_without_saying_which_engine_is_newer`).
- **A lock whose shelf path or projection output leaves the repository is refused, even with a digest that matches** (`a_re_digested_lock_with_a_climbing_path_is_refused`, `a_hand_edited_lock_with_a_climbing_path_is_refused_before_any_write`).
- **A corpus range and a package range must have a version in common.** Two ranges overlap only when one version satisfies both (`two_ranges_overlap_when_one_version_is_in_both`). A pre-release is that version only when both ranges name one of its three numbers (`two_ranges_overlap_on_a_pre_release_only_when_both_name_one`). Each row of the range table is what `release::satisfies` answers (`every_row_of_the_range_table_is_what_the_engine_answers`).
- **A range is read whole where it is input, and publish refuses a version it cannot order.** An unreadable comparator after one that does not hold is still refused (`a_range_is_read_whole_wherever_it_is_input`, `a_payload_range_with_an_unreadable_comparator_is_refused_at_publish`, `a_corpus_range_with_an_unreadable_second_comparator_is_refused`). `taxonomy publish` refuses `banana` and `5.10.1-acme.01`, with and without `--assembly` (`a_version_the_engine_cannot_order_is_refused_at_publish`).
- **The SHA-256 is correct.** It matches the published vectors (`the_published_vectors`) and each length around a block boundary (`every_length_around_a_block_boundary`), and a second implementation agrees on every subject (`a_second_implementation_agrees_on_every_subject`). A digest that arrives in pieces is the digest of the whole at every split (`an_incremental_digest_agrees_with_one_call_at_every_split`).

The overlay resolver and the lock are correctness roots ([the check layer](../spec/check-layer.md#the-correctness-roots)).
