---
id: HW-SPEC-graph-build
status: current
status_since: 2026-09-30
summary: "How the graph crate indexes identifiers and paths, turns relation blocks into edges, binds links and anchors, and reports each miss without a severity."
last_verified: 2026-12-01
title: "Graph build"
provenance:
  warrant: asserted
  agency: agent
  drafted_by: claude-opus-5-5
  activity: measure+draft+revise
  evidence_basis: evidenced
relations:
  governs:
    - engine/crates/graph/src/**
  traces_to:
    - HW-SPEC-engine-architecture
    - HW-SPEC-conceptual-model
    - HW-SPEC-check-layer
    - HW-DR-0074
    - HW-IFACE-headwater-explain
---

# Graph build

## Scope

This spec describes the inside of the graph build stage of [the engine architecture](../spec/engine-architecture.md#pipeline). One crate builds that stage, and it is `graph` under `engine/crates/`.

The stage takes three inputs. The first is the census, with the parsed document of each row. The second is the relation and anchor declarations of the resolved lock. The third is the set of anchor resolvers over the corpus. The stage gives one value, `Graph`, to every consumer after it: checks, queries, projections, export and explain.

Other documents state what the stage does, and this spec does not repeat them:

- [The engine architecture](../spec/engine-architecture.md#pipeline) states the promise of the stage, and [Nothing stores the graph](../spec/engine-architecture.md#nothing-stores-the-graph) states why every run builds the graph again.
- [The conceptual model](../spec/conceptual-model.md#external-anchor) states what a relation, an external anchor and a prose link are.
- [HW-DR-0074](../decisions/0074-a-code-path-anchor-is-a-pattern-over-the-tree-and-it-binds-when-the-pattern-matches-at-least-one-entry.md) states how a `code_path` pattern binds.
- The [`headwater explain`](../interfaces/headwater-explain.md) contract states what a reader sees of an edge.

The public Rust API of the crate is not in this spec ([HW-DR-0098](../decisions/0098-an-engine-subsystem-is-described-by-a-technical-design-spec-on-a-shelf-of-its-own-and-its-behavior-stays-where-it-is-already-written.md)). The doc comments of the crate state it.

## Design

### One build in four passes

`Graph::build` in `lib.rs` runs four passes in a fixed order. `Index::build` makes the indexes, `edges::build` resolves each `relations:` block, `links::bind` binds each prose link, and `Scope::reach` walks each declared governed scope. The same step reads the citations of each citation scope with `Scope::citations`. The first three passes read the rows of the census, and the fourth reads the tree through the resolvers. No pass opens a document file. A second read of the corpus could disagree with the census, and coverage is a function of the census and the graph together.

The census decides the node set. A row is a node when `Outcome::node` of the census crate gives it a kind and the row declares an identifier. That set includes a generated document that declares an identifier. The [generate contract](../interfaces/headwater-generate.md#a-generated-document-is-a-document-of-the-corpus) excuses a generated file from checks and not from identity. So a projection that other documents cite can be an end of an edge.

`Config` names the front matter key of the identifier (`id`, [HW-DR-0068](../decisions/0068-the-front-matter-key-that-carries-a-minted-identifier-is-id.md)) and of the relation block (`relations`, [Q4](../spec/decisions.md#q4--relation-storage)). Both are parameters and not literals, so a change to either declaration changes one default. `Config::claims` holds the parsed pattern of each declared scheme and the kinds that mint under a scheme. An `id` value counts as an identifier of the corpus where its kind is one of those kinds, or where a pattern admits the value ([HW-DR-0166](../decisions/0166-an-id-value-is-a-claimed-identifier-only-where-a-scheme-covers-it.md)). With no `claims`, every value counts, which is what a test with no taxonomy gets.

### Two indexes

`index.rs` holds an identifier index and a path index. Q4 makes an edge target an identifier and never a path, so edge resolution reads the identifier index. A prose link is a relative path, so link binding reads the path index. One index with both keys would accept a path as an edge target, which Q4 forbids.

The identifier index has two parts. `Index::typed` is the node set. `Index::untyped` holds each other document that declares an identifier, and nothing in it is a node. It lets a report tell a target that is a document with no kind from a target that is nothing. The first is a defect of the target document, and the second is a defect of the link. So each report goes to the author who can repair it.

Each node also carries the former identifiers that its document lists in the facet in the `former_identifier` role, and `Config::former_identifier_facet` names that facet. `Index::node` and `Index::near_miss` try the live identifier first and then the former ones. The node that they return carries its live identifier, so an edge to a former identifier binds to the live one ([authoring and lifecycle](../spec/authoring-and-lifecycle.md#identifiers)). A blank value names nothing, so both find no document for it, also where a document writes `id: ""`. The index reads a null `id` (`id:` with no value, `~`, `null`, `Null`, `NULL`) as that blank value, and a null former identifier lists nothing. A document with a blank `id` stays in the index, and `Index::counts` is false for the value, so no rule compares it.

`Index::near_miss` answers the second question: it finds the document with no kind that carries the identifier an edge names. The path index holds every row of the census. So a link to a file that the corpus excludes says so, and it is not reported as broken. `Defect` records what the index could not make of a document: no identifier, an identifier that is not a scalar, or a duplicate. A duplicate compares every live and every former identifier that counts. The index keeps a value that does not count, such as the `id: index` of a site generator, and marks it with `Node::counts` and `PathEntry::counts`. The link and mention binders read only a value that counts, and an edge to a value that does not count, where two typed documents hold it, binds to nothing (`Unbound::AmbiguousName`).

### Declarations

`declarations.rs` reads the `relations` and `anchors` declarations of the lock. It reads only the fields that edge resolution needs, and it validates nothing, because the meta-schema owns the shape. It refuses a relation that declares no `to`, once, against the declaration. Otherwise every target of that relation reports the same defect.

It reads `inverse` because an author can write either half of a pair. It carries `from`, `reciprocal`, `sets_target_state`, `invalid_when` and `evidence_at` for the checks, and resolution never reads them. A relation is lifecycle-sensitive when its own declaration says so or when `core.requires` marks its family. The crate reads `core.requires` through `headwater_resolve::core` and does not read it a second time.

### Edges

`edges::build` reads the `relations:` block of each node. An entry is a scalar target or a mapping with `to:` and instance attributes, and both produce the same edge ([the conceptual model](../spec/conceptual-model.md#the-authored-form)). One entry and a sequence of one entry are also the same. An entry whose value is null (`key:`, `~`, `null`) or an empty sequence declares no edge and no finding. A null item in a sequence also declares no edge. A mapping entry whose `to:` is null names no target, and the reader reports it as an entry with no `to`. A quoted `""` or `"~"` is text that the author wrote, so it stays a target. A blank target binds to no document, and `relation.target.unresolved` reports it. A target that no anchor kind binds can be the path of a document that has a kind or an `id`. Where the relation admits a document, the finding then names the one at that path. It gives the `id` to write in place of the path, or says to give the document its `id` or its kind first. A target can also be an absolute path, a path that leaves the repository, or a path with a file at it. The finding then never offers the path as an identifier to mint.

The identity of an edge is the triple of source identifier, relation name and normalized target (Q4). Where the `id` of a document at one end is blank, the triple holds the path of that document. So two documents with a blank `id` give two edges. List order carries no meaning, so nothing downstream reads it. A repeated triple in one document is a `Problem::RepeatedTriple`. A document whose `id` is absent or is not a scalar gets one `Problem::SourceHasNoIdentifier`, and not one report per target.

An edge carries the direction the author wrote and the direction the taxonomy declares. `Edge::declared_triple` gives both halves of a reciprocal pair the same triple. A reciprocity check then finds the missing half and does not need to know which name the author used.

The declaration decides whether a target is a document or an anchor. Where the `to` set holds a kind and an anchor kind, the index goes first and the resolvers after it. No document states that order, so [the register of open obligations](../spec/open-obligations.md) carries it. `Target` has four variants: `Document`, `Anchor`, `Withheld` and `Unbound`. `Unbound` names one of seven reasons. The target is nothing, or it is a document with no kind. No resolver claims it, or its anchor did not resolve. Two anchor kinds claim one string, or the target is the path of a typed document. Or the relation admits several anchor kinds and no document, and each anchor kind refused the string. That reason carries the refusal of each one.

The last reason is `Unbound::DocumentByPath` (#1410). A literal path to a document that has a kind and an identifier binds nothing, and the report names the identifier to write. An anchor onto that file would give the document a second name.

### Anchor resolvers

`anchors.rs` defines the `Resolver` trait. One resolver owns the identity of one anchor type. Each binding goes through `Resolver::resolve_for`, which also receives the identifier of the document that declares the edge. No resolver opens a socket, because check time stays offline and a result stays reproducible.

`Resolvers::over` gives a run the `source-tree` resolver alone. A caller adds other resolvers with `Resolvers::with`, which refuses a second resolver of one name. The snapshot resolver and the harvest resolver live in the `import` crate, because that crate depends on this one.

`SourceTree` first calls `normalize`, which is lexical. It trims white space, changes `\` to `/`, removes empty segments, `.` segments and a trailing `/`, and lets `..` remove the segment before it. It refuses an absolute path, an empty path and a path above the base. A path library that resolves `..` on the disk follows a symbolic link out of the repository. Two strings would then be one node for a reason that the corpus does not state. [HW-OBL-0061](../obligations/0061-an-anchor-resolver-normalizes-and-nothing-states-how.md) is open because no document states these steps as a rule. This paragraph describes the code and does not make it the rule.

`fill_root` reads `{root}` and `{root:<id>}` before `normalize`. It takes the corpus roots and their identifiers from the corpus, and `Graph::named_roots` gives them to the rules. `consumer_pattern` reads `{consumer}`, and `fill_target` is the one call that reads both placeholders. `bind` asks a resolver through `resolve_governed` for a relation of the `governance` family, and `SourceTree` binds a `{consumer}` target in that method alone. A literal pattern binds when its path exists. It binds to an excluded file as well, and it carries the exclusion that matched. A pattern with a wildcard walks the subtree under its literal prefix. An excluded entry is not a match there. A pattern that opens with `**/` reads the files git tracks in place of a walk. It reads them one time per process, and only where such a pattern is written. Every other pattern that opens on a wildcard is refused. `SourceTree` walks each prefix once per process and keeps no walk from one run to the next. `tree_revision` gives an anchor a revision, which is a digest of the entries it matched. When a pattern of an edge matches the document that declares the edge, `edges.rs` leaves that document out of the digest and keeps it in `matched`. `Edge::left_out` states that rule for every reader.

A target that ends in `#` and a region name names a region of one file ([HW-DR-0126](../decisions/0126-a-governs-edge-can-end-at-a-region-of-a-file-that-the-engine-s-own-headwater-region-markers-bound.md)). `split_region` holds this grammar, and `SourceTree` calls it after `normalize`. The resolver then reads the file for the lines between `headwater:region <name>` and `headwater:endregion <name>`. That reader splits bytes on newlines and loads no comment syntax. A region on a pattern, on a directory, or on a file that does not hold it well formed is refused. The identity is `<path>#<name>`, and the one matched entry is the file. `region_revision` is the revision, a one-line manifest over the region bytes. `bind` in `edges.rs` puts the path part in `PatternMember::pattern` and the name in `PatternMember::region`. So `Target::reaches` matches a path query against the file with no rule for regions. `bind` refuses a list with a region member, because the union digest of a list covers whole files.

`CommentScan` binds an edge when the comments of the target file cite the identifier of the document that declares the edge (#967). It reads only identifiers that have a claim file under `.headwater/ids/` ([HW-DR-0054](../decisions/0054-the-upper-bound-of-a-reconcile-first-allocator-is-the-corpus-and-a-claim-store.md)). The resolvers exist before the index does, so the claim store answers the question the index cannot answer yet. `comments.rs` finds the comment bytes of a source file in one of two syntaxes ([HW-DR-0122](../decisions/0122-comment-scan-reads-a-citation-in-the-comment-syntax-of-its-file-and-a-test-site-scope-says-where-to-look.md)). `Syntax::of` decides the syntax from the extension, or from a `#!` first line where the file has no extension. The scaffolder calls the same classifier. The `//` reader walks byte by byte through four states, so a `//` inside a string is not a comment. The check crate calls the same function, so the walk has one copy. The `#` reader reads a `#` at the start of a line or after white space, outside a string on that line. It follows a triple-quoted string across lines, so a Python docstring is not a comment. Each reader gives one output line for each input line.

### Prose links

`links::bind` binds every prose link of each classified document to what it points at ([HW-DR-0177](../decisions/0177-a-rule-reads-the-links-and-the-directives-of-a-classified-document-only.md)). It reads no link of an untyped or a generated file, and a link to any file still binds. No link becomes an edge ([the conceptual model](../spec/conceptual-model.md#prose-links-are-not-relations)). A link inside a block quote is counted and never bound, because it is a claim of another author. A destination binds when the raw text or the percent-decoded text names a file, and it is broken only when neither does. A query string comes off before the path is bound. With no site declared, a leading `/` is the root of the repository. Under a site that `corpus.sites` declares, the site that holds the citing document reads `/` from its own root. It also tries the page form of each reading first ([HW-DR-0179](../decisions/0179-a-team-declares-how-its-site-reads-links-and-anchors-one-directory-at-a-time.md)). `Graph::sites` keeps the sites, so the anchors, the patch and the cache key read the value that the bind read. A mail address in angle brackets binds as external, because its form says that it is mail and no scheme does. The fragment stays on the record and is not resolved, because a heading is the business of a check.

### Governed scope

`scope.rs` is the one reader of `anchors.<kind>.scope`. `Scope::contains` tests one path with no walk, `Scope::unmatched` finds each pattern that matches no entry, and `Scope::reach` lists what each pattern admits. The last two go through the resolver of the anchor kind, so a scope and an anchor use one matcher. `Graph::build` counts a scope with nothing ignored, because [the check layer](../spec/check-layer.md) keeps each version control command off the check loop. `taxonomy audit` then drops the entries that git ignores, with `Reach::retain_unignored`. A root with no tree beside it counts nothing. `Scope::coverage` makes the one decision that `taxonomy validate` and `headwater check` both take: no tree, or each pattern that `Scope::unmatched` finds. The two verbs pass it different ignored sets (#2099). `Graph::scope` is empty when the taxonomy declares no scope. `governed` is the one reach test of the governed scope. It takes one `Reach`, which is one scope entry, and the caller's test of whether a kind descends from a listed kind. The test is a parameter, because the kind hierarchy is the check crate's `Shape`. An entry with a `reached_by` list counts only the edges from documents of an admitted kind (#2459). `taxonomy audit` counts an entry governed by it, and `relation.scope.ungoverned` reports an added entry that it does not hold. So the figure and the rule agree about each path (#1573). `Reach::unit_of` names the unit of a path under an entry with a `marker`: the deepest folder above the path that holds a marker file of the entry, and `.` for the root. `Reach::units` lists each unit of the entry with its files, and asks the caller's per-file test whether a governed file is among them. Every rule that reads a unit calls these two, so no two rules disagree about one unit ([HW-DR-0175](../decisions/0175-a-governed-scope-entry-may-name-a-folder-marker-and-a-folder-that-nothing-reaches-is-one-finding-and-one-debt.md)). A scope on an anchor kind whose resolver is `comment-scan` is a citation scope and not a governed scope ([HW-DR-0122](../decisions/0122-comment-scan-reads-a-citation-in-the-comment-syntax-of-its-file-and-a-test-site-scope-says-where-to-look.md)). `Member::walker` walks its patterns with `source-tree`, because `comment-scan` binds no pattern on its own. So `taxonomy validate`, which registers no `comment-scan`, and `headwater check` bind one set of files. `Graph::build` splits the scope with `Scope::split_citations`, and `Graph::scope` holds the governed part alone, so no coverage reading counts a citation scope. For the other part, `Scope::citations` asks the resolver of the anchor kind through `Resolver::citations`. `CommentScan` reads each file through the same steps that bind an edge, and keeps each minted identifier that a comment cites. The pairs go to `Graph::citations`, and `relation.citation.undeclared` reads them.

## Invariants

A change to this crate must keep each of these. A test holds each one that names a test, in `engine/crates/graph/tests/fixtures.rs` or in the unit tests of the module.

- **The stage decides identity and nothing about legality.** It writes no severity. Whether a missing target stops a run is the decision of a check.
- **Every node is a census row that resolved a kind and declares an identifier.** The stage does no second walk of the corpus (`every_node_of_the_graph_is_a_row_of_the_census_that_resolved_a_kind`).
- **Two spellings of one anchor are one node** (`two_spellings_of_one_anchor_are_one_node`). `normalize` stays lexical.
- **Both halves of a reciprocal pair give one triple** (`both_halves_of_a_reciprocal_pair_normalize_to_one_triple`), and each edge half falls in exactly one class (`every_edge_half_falls_in_exactly_one_class`).
- **A repeated triple is found in constant time, so many relation targets on one document stay linear** (`many_unresolved_relation_targets_check_in_linear_time` in `engine/crates/cli/tests/linear_scale.rs`).
- **A target with no kind and a target that is nothing are two reports** (`an_untyped_target_and_a_target_that_is_nothing_are_two_reports`).
- **A quoted link is counted and never bound** (`a_quoted_link_is_counted_and_never_bound`).
- **An edge onto a list anchor binds when each of its patterns matches at least one entry** ([HW-DR-0074](../decisions/0074-a-code-path-anchor-is-a-pattern-over-the-tree-and-it-binds-when-the-pattern-matches-at-least-one-entry.md)). A member that opens with `{consumer}/` binds with none ([HW-DR-0210](../decisions/0210-a-governs-pattern-that-opens-with-consumer-is-for-the-consumers-of-the-corpus-and-can-match-nothing-here.md)). A literal path to an excluded file still binds (`an_anchor_inside_an_exclusion_resolves_and_names_the_rule`).
- **No resolver opens a socket, and one name has one resolver.** The walk cache of `SourceTree` never outlives one process.
- **The relation names that a document can write and the names that a template can write are one set** (`engine/crates/graph/tests/vocabulary.rs`).
- **The recorded graph of the fixture tree is the assertion** (`graph.report` and `graph.rows`)**.** Record it again with `HEADWATER_BLESS=1` and read the diff.

The anchor resolver and the identifier index are correctness roots ([the check layer](../spec/check-layer.md#the-correctness-roots)). A wrong answer from either one causes no error, and every check over the graph passes on the wrong graph. [HW-OBL-0064](../obligations/0064-two-identity-components-are-correctness-roots-that-spec-12.md) records that no fixture set is asked of either one yet.
