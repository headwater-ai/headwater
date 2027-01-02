---
id: HW-IFACE-headwater-generate
status: current
status_since: 2026-09-06
summary: "How to write the projections declared by the taxonomy and detect stale generated files."
last_verified: 2026-11-25
title: "headwater generate"
relations:
  governs:
    - [engine/crates/cli/src/lib.rs, engine/crates/cli/src/main.rs]
    - engine/crates/generate/src/lib.rs
    - .headwater/corpus.json
  traces_to:
    - HW-DR-0108
    - HW-DR-0115
    - HW-DR-0117
    - HW-DR-0124
    - HW-DR-0169
    - HW-DR-0186
    - HW-DR-0191
---

# headwater generate

## Synopsis

    headwater generate [--check] [--root <path>]

The command writes every generated projection that the resolved taxonomy declares.

## Description

Without `--check`, it computes projections and writes marked generated files. With `--check`, it writes nothing and compares committed projections with the same plan.

It refuses to overwrite a file that lacks the generated-file marker. A stale projection or a marked file that the plan does not write is an error. There are two exceptions. One is a corpus descriptor that the repository states is [not committed](#a-descriptor-that-is-not-committed). The other is a marked file that the repository states [another repository delivered](#a-generated-file-that-another-repository-delivered).

**No control character that a document supplies reaches the report of this verb, and no character that reorders or breaks a line** ([#2069](https://github.com/headwater-ai/headwater/issues/2069), [#2442](https://github.com/headwater-ai/headwater/issues/2442)). A file name, an identifier and every other value from a document can hold such a character. A terminal or a CI log reads one as an instruction. The report on standard output and every refusal on standard error write each one as visible backslash text. For example, a line feed is `\n`, an escape is `\x1b` and a right-to-left override is `\u{202e}`. [HW-DR-0132](../decisions/0132-every-verb-that-prints-a-document-value-writes-it-through-headwater-paint-visible.md) lists the set. A value that opens with `::` has its first colon written as `\x3a`, so it cannot open a workflow command in a CI log. A backslash itself is not escaped, as in [`headwater check`](headwater-check.md). The projections themselves do not take these forms, because a projection is data and not a report. A JSON projection writes each such character with the string escape of JSON, so a parser gets back the exact value.

**A run that refuses writes nothing.** The command finds the verdict of every output before its first write. When one of these seven refusals applies, the command writes no file, and it exits 1:

- more than one transcript of one arm of one tier in one run, for the present arm, the absent arm or a component arm
- a pair of arms that holds a refused session that the recorder or the probe declaration caused
- a refused transcript whose state holds the refusal
- a marked file that no declaration writes and that no `delivered` entry names
- a `delivered` entry that the tree does not bear out
- an unmarked file at an output path, or something there that the command cannot read, except the output `{dir}/AGENTS.md`, which yields to each
- an output whose marker the census does not read

The report lists each output that it did not write with the line `not written, because the run refused before it wrote this file`. A refused transcript whose state releases the refusal is not a refusal of the run, so the command writes its result and continues.

Three failures can still come after a write, because no check before the first write can find them. The operating system can refuse a write. A projection can read a value that another projection writes in a cycle, and only a write shows the cycle. A later pass can find a new refusal. The first pass writes no transcript, so only a defect in this engine or a file that another writer adds during the run causes that. In that case the report lists the files that the earlier passes wrote, and it does not say that the run wrote nothing.

**A `graph_export` that declares `committed: false` is not written and not compared.** The tree does not hold that file, because `headwater export` builds it at publish time. The run names the path with the line `built at publish time by headwater export, and not written or compared here`, and that line is not an error. The command does not read a copy that a local export left at the path, and it does not report that copy as orphaned.

**A `shelf_index` and a `site_nav` take `committed: false` too, and every other kind refuses it** ([HW-DR-0154](../decisions/0154-a-list-with-one-row-for-each-document-is-not-stored-where-documents-take-consecutive-numbers.md)). A site navigation that declares it is not written and not compared, as a graph export is. A shelf index that declares it writes a pointer page at its path. The pointer page names the shelf, says that the list is built when the site is published, and names no document and no count. So a new document on the shelf leaves it as it was, and `--check` compares it like every committed file. The full list is built by `headwater export --into <dir>`. A shelf index that declares both `committed: false` and an `identity` is not written, and the run says why. A document of the corpus is read in the tree.

**The command also refuses a declaration whose kind requires what the generated file cannot carry, and it writes no file for that declaration.** Two refusals have this shape. The first reads the `facets.require` list of the declared kind. The front-matter block states the identifier, the discriminator of a heterogeneous shelf, and the facet in the `name` role. The command derives the state, the two dates and the summary. A facet that the path of the claiming shelf binds is omitted, because the folder supplies its value. A facet that takes its value from the corpus root is omitted too. A required facet outside that set is one that no author can add, because the only writer of a generated document is this engine.

The second reads the `sections.require` list of the same kind against the body that the emitter composes. No emitter of this engine reads a section contract. The headings of a generated body are the name of a shelf and the names of the documents on it. So a required section that no heading answers is also one that no author can add. Each refusal names the kind and the requirement, and the run prints it under *what this verb does not write, and why*.

**An output that names a corpus root is a path under that root in the lock.** `{root}/INDEX.md` and `{root:<id>}/INDEX.md` are filled by `headwater taxonomy resolve` ([the taxonomy model](../spec/taxonomy-model.md#the-thirteen-declarations)). A lock from an engine that did not fill them holds the text `{root}`. The command refuses such a lock and names `headwater taxonomy resolve`, and it makes no folder with that name.

**The command refuses two different shelves whose `shelf_index` or `shelf_sections` files have one path, and it refuses them when it reads the taxonomy.** The command expands each output over the shelves that its entry covers, as the emitters do. `{shelf}` becomes the literal prefix of the shelf's `path`, so `docs/design/{domain}/**` and `docs/design/{domain}/notes/**` both become `docs/design`. Under several corpus roots, a shelf that opens with `{root}` has one folder under each, and `{shelf}` becomes each of them. The command then writes one file in each folder that holds a document, and one line of the report names the folders that hold none. An entry that states an `identity` writes nothing there, because one identifier cannot name several files ([HW-DR-0207](../decisions/0207-a-root-shelf-path-stands-for-each-corpus-root.md)). The clash can be in one entry or in two entries, and of one kind or of the two kinds. The refusal names the two shelves, the path, and each `projections.<i>`. `taxonomy validate`, `taxonomy resolve` and `taxonomy publish` read the same declarations, so they refuse the same clash and write no lock. The refusal does not wait for a document, so a shelf that is empty or that a filter empties does not hide it. One shelf on one path in two entries is not a clash, because the two entries write the same file. The emitter does not write a literal output over several shelves, and the run names the reason. So that entry is not a clash either.

**With `--check`, the command reads the producer identity before it compares the bytes of any projection.** The corpus descriptor at `.headwater/corpus.json` records the emitter set of the engine that wrote it. When that number is not this engine's, the two runs do not agree about what the projections are. A byte difference then has two possible causes. A corpus moved, or an emitter moved, and the command cannot tell which. It reports both numbers, it withholds the instruction to regenerate for every projection in the run, and it exits non-zero. When the numbers agree, or when the committed descriptor records no emitter set, the command behaves as it always did. It makes no such read where the repository states that the descriptor is [not committed](#a-descriptor-that-is-not-committed).

A descriptor that records no emitter set is a descriptor an earlier engine wrote. Absence is not disagreement, so the command reports no producer difference for it. The first run of this engine over such a repository writes the member, and the pair agrees from then on.

**An emitter set is a number a person raises, and the raise moves `.headwater/corpus.json` in every repository.** An emitter that changes the bytes it produces for a corpus it produced other bytes for before raises the number. The next `headwater generate` in an adopter's repository then writes a new descriptor. That cost is the point: a regenerate is deliberate, and the taxonomy lock format already behaves this way.

Under *what this verb does not write, and why*, a run reports every projection kind this engine does not emit. It reports a kind the taxonomy declared at the output path of that declaration, and a kind no declaration named at `no declaration names one`. A reason is a property of this engine rather than of the corpus, so a reader gets it before writing the declaration. The run also reports each shelf of the taxonomy that no `shelf_index` declaration names, at `` shelf `<name>` ``. Its reason gives the declaration that adds an index. Name the shelf in the `for` of a `shelf_index` declaration, or add a `shelf_index` declaration for the shelf under `add_to: projections:` in the overlay. A shelf that a `shelf_index` declaration names gets an index or one of the reasons above, and never this line.

Under *unreadable documents*, a run names each file under the corpus root that the census could not read. Each entry gives the reason, and the line and column where the reader gives them. No projection holds such a file, so without this section a run would drop the file from every index and say nothing. Front matter that nests its collections more than 256 deep is one such file. The section is a report and not a refusal: it changes no exit status, and `headwater check` is the gate on an unreadable file.

A `consumer_surface` declaration writes one page from the `surface` block of the taxonomy. The page lists the archive, the integration points with what each one needs, the prerequisites, the companions and the commands. It does not list `adopter_documents` or `local_roots`, because they configure a check and an adopter does not receive or run them. A taxonomy with no `surface` block writes no page, and the run reports the declaration under *what this verb does not write, and why*. A change to the block makes the page stale, and `--check` reports it.

### What a projection writes, and why

**A shelf index writes a bullet for each document, and a shelf sections file writes a heading.** A bullet carries no anchor, so nothing outside the index cites one row. A heading is an address, so a reader cites the row rather than the file. That difference is the reason for two kinds. A member that changes the shape of one output is read by one kind and refused by the other, as `show` is ([HW-DR-0180](../decisions/0180-a-shelf-index-that-asks-for-it-heads-each-bound-folder-labels-a-document-by-identifier-and-name-and-marks-every-state-that-is-not-live.md)).

**A projection interpolates a path, a facet value and a declared identity, and nothing else.** The heading text is the value of the facet in the `name` role ([the taxonomy model](../spec/taxonomy-model.md#the-meta-schema)). An identifier is refused as the only label of a document that has a name, because a name exists to replace it. A shelf index that states `show: [identifier]` writes the identifier beside the name, and never in its place. A template on the declaration is refused, because it puts authored prose in a taxonomy source. A taxonomy source is not a document, so no language regime binds that prose and no rule reads its links. [Q4](../spec/decisions.md#q4--relation-storage) refused a second authoring location for an edge, and this rule applies that refusal to prose.

**Every decline is whole.** A shelf that cannot name every document produces no file, and the run names the document that stopped it. A file with one section missing hides the document that it dropped, and a citation into that section fails with no stated reason. Two documents may not carry one name either. A renderer numbers the second of two equal headings, so a citation from the name resolves to the first document only.

**A link that a projection writes to a document leads to that document, whatever characters its path holds.** The path is percent-encoded where Markdown or a URL gives a character a meaning. The characters of an ordinary path stay as they are. In a copied section, the projection encodes only the path of the source, and never the part of a link that the author wrote. A copied link that it cannot rewrite stays as the author wrote it, and the run names that link.

### The generated-file marker

**The marker is the record of the previous run.** The command reads the bytes on disk rather than a manifest, because a manifest beside the file is a second statement of one fact ([principle 2](../spec/vision-and-scope.md#design-principles)). It writes a path that holds nothing. It overwrites a file that carries the marker. It refuses anything else and names the path, so a projection cannot silently destroy an authored document. The one exception is a `shelf_sections` that states `region`. It writes between two marker lines of an authored file, and never the whole file ([A region of an authored document](#a-region-of-an-authored-document)). The refusal also names the declaration that owns the path, by its kind and by its `output` as the taxonomy writes it. It says that you can change that `output` or move the authored file. [HW-DR-0135](../decisions/0135-a-refusal-of-init-check-or-generate-names-the-front-matter-the-directive-or-the-declaration-that-caused-it.md) gives the reason: a refusal names the declaration that caused it, because the author can act only on what the message names. The corpus descriptor has a path that the engine defines and that no declaration names, so its refusal tells you to move the authored file.

**The command also refuses a whole-file output whose path holds something it cannot read.** That is a file that is not UTF-8, a directory, a file with no read permission, or a path below a regular file. The command read no marker there, so it does not know who wrote the content, and it leaves the content as it is. The line under the path gives the reason that the read failed. It names the declaration that owns the path, as the refusal of an unmarked file does. Move what is there, or change that `output`. `headwater generate --check` prints the same line and exits 1, and it does not report the path as not committed.

**The census gives a marked file an outcome of its own, and judges nothing about it.** A shelf index lands on the shelf it indexes and has no front matter. Without its own outcome, each run would report the index as an untyped document of that shelf. The census row names what holds the file, as an excluded path names the rule that excluded it. No check reads a generated document, for two reasons. Its content is a function of the emitter, and an author cannot repair it in the file. `generate --check` holds it to the bytes its emitter produces now.

**The marker sits on the first line, or inside the front-matter block.** A file with no front matter, such as a shelf index, carries it above everything. A generated document that declares an identity opens with the fence. It carries the marker as a member of the block, under the quoted key `headwater:generated`, as a JSON output does. The census reads a member inside the block and nowhere else, so prose that quotes the marker stays prose.

**The marker is a claim, and `--check` tests it.** Anything can write the line, and the census excuses a marked file from every document check. So a run reads the census beside its own plan, and a marked file that no declaration writes is an error. The one such file that is not an error is a file that the consumer declaration states [another repository delivered](#a-generated-file-that-another-repository-delivered). The census also reads the marked files under `.github/instructions/` and `.claude/rules/`, and each marked `AGENTS.md` in the work tree that git does not ignore. Outside a git work tree, git ignores nothing. An agent harness loads each of them. The census reads them although each is outside the corpus root. The cause is a removed or repointed declaration, or a marker that somebody wrote by hand. The remedy is to delete the file or to restore the declaration. `headwater check` tests the half of this claim that the declarations decide: `generated.marker.unclaimed` reports a marked file at a path that no declaration can write. That rule reads only the corpus root, so only `--check` names a marked file under `.github/instructions/` or `.claude/rules/`, or a marked `AGENTS.md` outside the root. `--check` tests the rest, which is a marked file at a path that a declaration names and that this run declined ([HW-OBL-0038](../obligations/0038-a-corpus-that-never-runs-generate-check-has-no-test.md)). <!-- headwater allow=surface.local_path.instructed scope=block until=2027-09-30 reason=false_positive note=the directory an agent harness loads rule files from in the repository of the adopter -->

**The census reads a marker in each format that a projection writes, and in no other format.** A projection writes Markdown, JSON, YAML and TOML, and a `relation_view` also writes CSV. A `graph_export` can land under the corpus root, and its file stays there when its declaration moves, so the census must read its marker. The census opens no image, archive or other format. The extension is not the whole test, because each kind writes its own content. A `graph_export` at a `.yml` path is JSON, and the census reads a YAML file for a marker on its first line only. So the command refuses an output in another format, and an output that the census would not read back as generated.

**No generated file states when it was generated.** `--check` compares bytes, and a timestamp makes every run differ from the last. [Q17](../spec/decisions.md#q17--governed-access-and-the-solution-layer) asks a filtered export to state when it ran. The two rules cannot both hold for an artifact this gate covers, and [the register of open obligations](../spec/open-obligations.md) carries that conflict.

**A date that a generated document carries is not a timestamp.** Each date folds the dates of the documents that the projection read. So the value is a function of committed bytes and not of the clock. The date in the `freshness` role is the stalest of those dates, because the file is only as fresh as the oldest thing it carries. Where no edge sets the state, the date in the `state_entered` role is the newest of them.

### A generated document is a document of the corpus

**A generated document that declares an identity is a node of the graph.** The marker exempts the file from checks and from nothing else. Its identifier and kind are functions of the emitter, and a wrong one is repaired in the declaration. The census reads the block, the identifier index holds it, and an edge can name it at either end.

**A declaration states that identity in three scalars: the identifier, the kind and the name.** All three are declarations, so the taxonomy holds them. A summary, a status, a date and a body are prose, and no member of the block carries one. An open mapping of facets would admit prose again, and the refusal of a template would then be about syntax only.

**Every other facet that the kind requires is derived** ([HW-DR-0063](../decisions/0063-every-required-facet-of-a-generated-document-is-derived-and-the-emitter-composes-the-summary.md)). The shelf gives the kind on a heterogeneous shelf. The graph gives the reciprocal half of each incoming edge. The engine reads a facet role and not a facet name, so a taxonomy that renames every facet reads the same. A facet that the shelf `layout` names comes from the output path. A facet that the path of the claiming shelf binds is omitted from the block. The census supplies the value of the folder to every reader, as [HW-DR-0139](../decisions/0139-a-bound-facet-takes-its-value-from-its-folder.md) rules. A facet with `value_from: root` is omitted in the same way, and the corpus root of the output gives its value. The written file gets no warning for the absent line, because no check reads a generated document. The emitter composes the summary. The command refuses a required facet in no role, in no layout, in no path binding and with no `value_from`, as the refusal above states.

**One test says which files are documents.** The identifier index, the edge builder and a shelf index all read it. So a shelf index holds a row for a generated document on its shelf. Two derivations would disagree about the files that a projection took over. A byte diff would then be the only report of the drop.

**An index row for a generated document carries the cue its emitter composed, where the kind requires one.** A kind that requires no facet in the `scent` role carries no cue, and nothing invents one. A row with no cue still meets [the assurance model](../spec/assurance-model.md#no-silent-passes-every-document-is-accounted-for), because the index names the document.

**`kind` names a kind, and never the facet that carries it.** The command reads the shelf that claims the output path. A heterogeneous shelf needs the discriminator. A homogeneous shelf states the kind itself, and [the taxonomy model](../spec/taxonomy-model.md#placement-is-primary-metadata-fills-the-gap) forbids a facet that restates it, so the block writes none.

**A generated document declares no edge, and it carries the reciprocal halves that it owes.** [Q4](../spec/decisions.md#q4--relation-storage) makes front matter the one place where an author writes an edge. A generated document has no author. So the engine derives each owed half from the edge that another document wrote, and it derives no other edge.

**The warrant does not change.** [Authoring and lifecycle](../spec/authoring-and-lifecycle.md#lifecycle) exempts a generated projection from acceptance and holds it to regeneration, and the census derives that warrant from the marker. A node carries the same value, and its declaration answers who stands behind it.

### A shelf index

**A `shelf_index` writes a flat list of names, unless the declaration states `show`** ([HW-DR-0180](../decisions/0180-a-shelf-index-that-asks-for-it-heads-each-bound-folder-labels-a-document-by-identifier-and-name-and-marks-every-state-that-is-not-live.md)). `show` lists one or more of three values, and each one is independent of the others. `bound_facets` writes a heading for each value of a facet that the shelf path binds, nested in pattern order. Groups follow the bytes of each value, and the rows of a group keep the reading order. A group heading addresses a group of documents and not one document. `identifier` labels a row `ID — name`. `state` marks every row whose state is not live, in the form ` (draft)`.

**Every `shelf_index` entry escapes its link text, with `show` or with none.** A title that holds an unbalanced `[` or `]` stays one link. Outside a closed code span, each `\`, `[`, `]` and `<` takes a backslash, and so does a backtick that nothing closes. An entry that states no `show` changes nothing else: it writes its flat list of names, and it marks the terminal states alone. A shelf whose path binds nothing writes its flat list. The pointer page of an entry with `committed: false` names no document, so it ignores `show`, and the full list that `headwater export --into` writes uses it.

**Each row of a shelf index links to the document that it names, whatever characters the file name holds.** `headwater check` reads no link of the index, because the index is a generated file. `headwater generate --check` fails on an index that differs from what the engine writes.

**A `shelf_sections` file marks every state that is not live, and it takes no `show`.** The mark is on the pointer line under the heading, in the form ` (draft)`. It is never in the heading, because a citation names the heading. A live state, a document that states no state, and a value that the facet does not declare get no mark. A region writes the same pointer line, so it carries the same mark.

**The engine refuses `show` on every kind but `shelf_index`, an empty list, and a value named twice.** The meta-schema refuses a value outside the three. `show` names no facet, because the folder binding is the one way to put the documents of a shelf into groups ([HW-DR-0139](../decisions/0139-a-bound-facet-takes-its-value-from-its-folder.md)).

### A site navigation

**A `site_nav` lists the documents of a shelf in path order, unless the declaration names the shelf under `precedence`.** Path order is numeric order on a shelf of numbered files ([HW-DR-0108](../decisions/0108-the-site-sidebar-lists-a-shelf-in-path-order-and-the-shelf-index-keeps-the-reading-order.md)). `precedence` is a list of shelf names. A shelf on that list reads in the reading order that its shelf index prints, and the relation family derives that order ([HW-DR-0117](../decisions/0117-the-specification-series-names-a-part-by-its-slug-and-carries-no-sequence.md)). Every other shelf keeps path order.

**The member changes only the order of the documents in a shelf.** It does not change which documents or shelves the file lists, the labels, or the order of the shelves and sections. The command refuses `precedence` on a declaration of another kind, and a `precedence` that is not a list. When `precedence` names a shelf that the taxonomy does not declare, the command does not write the file. The run gives the reason `` names a shelf `<name>` this taxonomy does not declare `` under *what this verb does not write, and why*.

### A verb index

A `verb_index` carries one row for each verb that the binary dispatches. Each row names the document that describes the verb, or carries a mark where no document does. That mark is the reason the artifact exists, because a missing description is what a reader acts on.

**The rows come from the engine and not from the graph.** The verb list is data of the engine, in the same class as the register and the corpus descriptor. It is neither a taxonomy source nor authored prose, so the interpolation rule above does not close it. The projection reads no path outside the corpus root, so [Q29](../spec/decisions.md#q29--whether-a-corpus-root-may-contain-code-and-what-an-interface-contract-may-reach) decides nothing here.

**The join is the whole command line.** A declaration names one shelf, and the emitter matches the facet in the `name` role against the name of a verb. `headwater check` names the verb `check`, and the bare word names nothing.

**Two states decline the whole file.** A document on the shelf that answers to no verb would drop from the index. A document with no name cannot join a verb. Either one loses a description that somebody wrote.

**An empty shelf is not a decline.** An index of verbs that nobody described is this artifact at its most useful. A shelf index of no documents differs, because it only asserts that a shelf exists.

**No projection holds a crate.** [HW-OBL-0128](../obligations/0128-nothing-holds-a-crate-to-having-a-contract-under-a-root-that-excludes-it.md) records that gap. A verb index answers the half that the command surface carries, and leaves the crate tree as that record found it.

### A relation view

A `relation_view` is a traceability matrix ([HW-DR-0114](../decisions/0114-a-relation-view-follows-an-ordered-chain-of-relations-from-every-document-of-one-shelf.md)). It starts from each document of the one shelf that `for` names, and it follows the relations that `relations` names, in order. The first column is the start document, and each later column is one step of the chain.

**A row is one path, and a missing link is an empty cell.** A document that reaches three documents at a step has three rows, and its own cell repeats on each of them. A document that reaches nothing at a step has one row, with an empty cell at that step and at each later step. So no document of the start shelf drops from the matrix, unless a `filter` withholds it. The rows sort by the path in each cell, from the first cell to the last.

**A `filter` chooses the start documents and nothing else** ([HW-DR-0169](../decisions/0169-a-filter-on-a-relation-view-chooses-its-start-documents-and-a-kind-that-cannot-apply-a-filter-refuses-one.md)). A start document that the filter withholds has no row. A later cell names its document whatever the filter says, because an empty cell states that no link exists. A filter that admits no document of a shelf that holds documents writes no file, and the reason names the filter. A filtered view says in its opening sentence that a filter chose its rows. A later cell can name a withheld document, so a filtered view is not a disclosure boundary. An entry with no `profile` joins the profile `default`, and its filter then filters the unnamed `graph_export` too. So give a filtered view a `profile` of its own.

**Five kinds apply a `filter`: `shelf_index`, `shelf_sections`, `relation_view`, `agent_rules` and `graph_export`.** The command refuses a `filter` on `site_nav`, `verb_index`, `consumer_surface` and `probe_result`. Each of them writes the same bytes with a filter and without one. It refuses a filter clause over a facet that the taxonomy does not declare on `shelf_index`, `shelf_sections`, `relation_view` and `agent_rules`. The export refuses the same clause on a `graph_export`. It refuses a clause value that the facet does not declare, such as `supersedd`, on all five kinds, in both directions. A facet that declares no `values` is an open set, and the command refuses no value of it.

**A shelf projection in a named profile takes the filter of that profile.** A `shelf_index`, `shelf_sections` or `relation_view` that names a `profile` and states no `filter` applies the filter that another entry of the profile states. The command refuses that filter on the entry when it names a facet the taxonomy does not declare. The profile `default` passes no filter on to these three kinds. A `graph_export` applies the filter of its profile in every profile, as it did before. The filter of an `agent_rules` joins no profile, as [the section on agent rules](#agent-rules) says.

**The command refuses a key that a kind does not read.** It refuses `tombstone` on every kind but `graph_export`, and the refusal tells you to state it on the `graph_export` of the same `profile`. It refuses `format` on every kind but `graph_export` and `relation_view`, and `for` on `consumer_surface`. `template` and `transcription` are not built, and the command refuses none of these keys on them. `headwater taxonomy validate` and `headwater taxonomy resolve` print each refusal too.

**A cell states four things.** It names the document, its lifecycle status, a state and the snapshot entry of `.headwater/observations.yml` that names the document. A verification states `declared`, `observed`, `suspect` or `unknown` against the document before it, as `headwater check` reads it. Any other edge between two documents holds `no stamp`. No cell reads the clock, so a change to a document, a stamp or the snapshot makes the committed view stale, and `--check` reports it.

**A step may reach code, and then it is the last step.** A step whose `to` names only anchor kinds, such as `governs`, writes the code paths it reaches in the last column. A `source-tree` anchor states `stamped`, `baseline`, `suspect` or `unstamped`, from the edge's `verified_revision` and the digest the anchor reaches now.

**`format` is the view's own, and the output's extension follows it.** `markdown` is the default and writes a table under a marker line. `csv` writes four fields for each cell under a first line that opens with `#`. `json` writes the rows as arrays of cells, with `null` for an empty cell and the marker as a member. A view is not an export emitter, so `format: json` does not enroll it in the emitter set of its profile. The output may hold `{shelf}`, which is the directory of the start shelf. A start shelf with a folder under each of several corpus roots names no one directory. A view that writes `{shelf}` over it writes nothing, and the run says why. Give that view a literal path.

**The command refuses a chain that cannot be walked.** It refuses `relations` on another kind, and a view with no `relations` or with a `for` that does not name one shelf. It refuses a step that names no declared relation. It refuses a step that reaches only code before the last step, and two steps that do not join. Two steps join when a `to` kind of the first is, or inherits from, a `from` kind of the second, or the reverse.

**A Markdown view is a page of the site.** A `site_nav` lists a Markdown view that sits in the directory of a shelf it covers, under the label "The traceability matrix". It lists no CSV or JSON view, because MkDocs serves neither as a page.

### Agent rules

An `agent_rules` projection writes one rule file for each document that governs code. The directory of the output selects the form. An output under `.claude/rules/` writes a Claude Code rule, the output `{dir}/AGENTS.md` writes one Codex file in each governed directory, and every other output writes a GitHub Copilot `.instructions.md` file. [HW-DR-0115](../decisions/0115-an-agent-rules-file-is-a-budgeted-pointer-at-the-copilot-instructions-path.md) states the Copilot form, and [HW-DR-0124](../decisions/0124-a-claude-code-rule-file-is-the-agent-rules-pointer-under-claude-rules-with-a-translated-paths-list.md) states the Claude Code form. This section says what the command writes for each. Each file is generated, budgeted, checked for regeneration. Its effect on agents is unmeasured. <!-- headwater allow=surface.local_path.instructed scope=block until=2027-09-30 reason=false_positive note=the directory an agent harness loads rule files from in the repository of the adopter -->

**A source is a document on a shelf that `for` names, with at least one `governs` edge.** An empty `for` means every shelf, as it does for every other kind. A document with no `governs` edge gets no file, and so does a document whose `governs` targets resolve to no pattern. A document whose patterns all open with `{consumer}/` is a source, also when they match nothing in this repository ([HW-DR-0210](../decisions/0210-a-governs-pattern-that-opens-with-consumer-is-for-the-consumers-of-the-corpus-and-can-match-nothing-here.md)).

**The report names each `governs` target that a rule file leaves out.** A target that binds nothing is a line of "what this verb does not write, and why". The line names the source, the target and the rule file. A list that binds nothing gives one line for each member, because one member that binds nothing unbinds the list. A target that repeats an earlier one adds no edge, and it gives a line too. A target gets no line where the rule file states the same pattern for another target of the source. When no target of the source binds, the line says that no file is written for it. The line does not change the exit status, and `--check` prints the same line. `headwater check` reports the error behind each line.

**A `filter` on an `agent_rules` chooses its sources** ([HW-DR-0169](../decisions/0169-a-filter-on-a-relation-view-chooses-its-start-documents-and-a-kind-that-cannot-apply-a-filter-refuses-one.md)). For example, `filter: {include: {status: [current]}}` writes a rule file for each source that is `current` and for no other. `include` and `exclude` have the meaning that they have for every other kind. A document that states no value for an `include` facet does not pass. A withheld document uses none of the `budget`, and it causes no failure. A marked file that an earlier run wrote for it is stale under `--check`, and the command removes it. A `{dir}/AGENTS.md` loses the entry, and the command removes the file when no entry stays. When the filter withholds a document and leaves no source, the command writes no file and names `projections.<i>.filter` in its report. That does not fail the run.

**The filter of an `agent_rules` is its own.** It has no effect on a `graph_export` or on another projection, and two `agent_rules` can state two different filters. The command refuses a `filter` and a `profile` together on one `agent_rules`, and the refusal says to remove `profile`. An `agent_rules` with a `profile` and no `filter` takes no filter from that profile, and it writes a rule for every source.

**The output must hold `{name}` or `{id}`.** `{name}` is the file stem of the source. The stem is the file name without `.md`, so `docs/standards/api-design.md` writes `.github/instructions/api-design.instructions.md` from the output `.github/instructions/{name}.instructions.md`. `{id}` is the identifier of the source. `{folder}` is the name of the directory that holds the source, so `docs/specs/a/technical.md` gives `a`. `{folder}` alone is not sufficient, because two sources in one folder give one path. The command refuses an output with neither `{name}` nor `{id}`, except the output `{dir}/AGENTS.md`. It writes no rule file for that declaration, and `generate` and `--check` exit 1, with any number of sources ([HW-DR-0211](../decisions/0211-an-agent-rules-output-that-gives-no-source-a-path-fails-generate.md)). The closing message names the declaration as `projections.<i>`, with its output. This failure alone does not stop the command, which writes every other projection. `taxonomy resolve` and `taxonomy validate` refuse an `agent_rules` output that holds any other placeholder, such as `{component}`, and the refusal names `projections.<i>.output`. A source that the output cannot give a path of its own gets no file. `generate` and `--check` then exit 1 and name the source. This occurs in three cases. Two sources give one path, for example two sources with one stem and an output with `{name}` alone. The command writes neither file, and it does not let one overwrite the other. A source cannot fill a placeholder. A source at the root of the corpus has no `{folder}`, and a source with no identifier has no `{id}`. An identifier that holds `/` or `\`, or starts with `.`, does not fill `{id}`. Two different outputs name one path. The command writes no file at that path and names both declarations by index. A marked file at that path is stale under `--check`, and the command removes it. In each case the command writes every other rule file. To repair it, change the output, for example to `.github/instructions/hw-{folder}-{name}.instructions.md`, or rename a source. The command refuses two `agent_rules` declarations with one output, because two budgets would then apply to each file. The refusal names both declarations by index. [HW-DR-0171](../decisions/0171-an-agent-rules-output-names-each-source-by-its-stem-folder-or-identifier-and-a-source-with-no-path-of-its-own-fails-generate.md) records the placeholders and the failure. <!-- headwater allow=surface.local_path.instructed scope=block until=2027-09-30 reason=false_positive note=a path an agent_rules declaration writes into the repository of the adopter -->

**The front matter opens on line 1.** `applyTo` holds the `governs` patterns as the source declares them, joined by a comma with no space, in double quotes. The command writes the pattern and not the paths it matched, because Copilot reads the glob itself. A pattern that the source opens with `{consumer}/` is written without that mark, whether or not it matches a file here. The quotes are necessary because a YAML value that starts with a character such as `@` does not load without them. The marker is a front-matter member, so `--check` holds the file. The orphan rule reads the file too, because the census reads each marked file under `.github/instructions/` and `.claude/rules/`. So when you remove the declaration, `--check` names the file that it wrote, and `generate` refuses to write until you delete that file. The orphan rule does not find a leftover at any other `output` outside the corpus root, except a marked `AGENTS.md`. After the declaration is gone, nothing on disk names that path. <!-- headwater allow=surface.local_path.instructed scope=block until=2027-09-30 reason=false_positive note=the directory an agent harness loads rule files from in the repository of the adopter -->

**A Claude Code rule holds `paths` in place of `applyTo`.** An output such as `.claude/rules/{name}.md` writes `paths:` and one block-list item for each `governs` pattern, in single quotes. It writes a `{consumer}/` pattern without the mark, as `applyTo` does. A `'` in a pattern doubles to `''`. Claude Code reads its glob in a different way, so the command translates each pattern to match the same paths. A pattern with no `/` gets a leading `/`, because Claude Code matches it at every depth and Headwater matches it at the root. A `[` becomes `\[`, because Claude Code reads `[` as the start of a bracket expression. Claude Code documents no escape for a literal `{` or `\`. So the command writes no rule for a source that has a pattern with either character. That source is a line of "what this verb does not write, and why", with the pattern. The command removes a marked copy at its path. The budget measures the bytes of the Claude Code file. To write both forms, declare two `agent_rules`, each with its own output and budget. <!-- headwater allow=surface.local_path.instructed scope=block until=2027-09-30 reason=false_positive note=the directory an agent harness loads rule files from in the repository of the adopter -->

**A root in a subfolder writes its rule files at the top level of the repository.** A harness reads `.github/instructions/` and `.claude/rules/` only at the top level, and it reads each pattern from there. The root's prefix is what `git rev-parse --show-prefix` prints from the root, such as `ctx/`. An output under either directory then moves to the top level, with the prefix after the directory. So `.github/instructions/{name}.instructions.md` writes `.github/instructions/ctx/api-design.instructions.md`, and `.claude/rules/{name}.md` writes `.claude/rules/ctx/api-design.md`. Each pattern gets the prefix, so `src/api/**` becomes `ctx/src/api/**`. A `{consumer}/` pattern does not get it, because that pattern is read from the top of a consumer repository. The source path in the body gets the prefix too, and the link goes from the new file to the source. The command prints each such path relative to the root, so the path starts with one `../` for each directory of the prefix. The budget measures these bytes, and so does `projection.budget.exceeded`. `--check` holds the file at the top level. The orphan rule reads `<rule dir>/<prefix>` at the top level. It also reads the rule directories under the root, so it names a file that an earlier engine wrote there. A root does not read the subdirectory of a different root that holds a consumer declaration. A root at the top level and a root outside a work tree have an empty prefix, and the paragraphs above describe their files. A copy with no `.git`, such as an unpacked archive, reads as the top level. [HW-DR-0128](../decisions/0128-a-corpus-root-in-a-subfolder-writes-its-agent-rules-under-the-harness-directory-at-the-top-level.md) records this layout. <!-- headwater allow=surface.local_path.instructed scope=block until=2027-09-30 reason=false_positive note=the directories an agent harness loads rule files from in the repository of the adopter -->

**The output `{dir}/AGENTS.md` writes one Codex file in each directory that a source governs.** The command refuses every other output that holds `{dir}`, `{dir}/{name}.md` included, and exits 1 in the same way. The directory of a pattern is its segments before the first segment that holds `*` or `?`. A pattern with no wildcard maps to its parent directory. So `src/api/**` writes `src/api/AGENTS.md`. The file holds one entry for each source that governs the directory, in reading precedence, and each entry names its patterns. A pattern that maps to the root is a line of "what this verb does not write, and why". Codex reads a root file in every session. A `{consumer}/` pattern that matches nothing here is such a line too. It makes no directory and no file, and the command removes a marked file that an earlier run wrote for it. `per_file` bounds one file, and the command drops the first entry that does not fit and every entry after it. `aggregate` prunes entries from the satellite end of the order. A file with no entry is not written. When a file that carries no marker is at the path, or a symlink, the command writes nothing there and reports the path as yielded. That does not fail `generate` or `--check`. The orphan rule reads each marked `AGENTS.md` outside the corpus root that git does not ignore. [HW-DR-0140](../decisions/0140-a-codex-agents-md-is-the-agent-rules-pointer-in-each-governed-directory-and-yields-to-a-hand-written-one.md) records this form and what it loses. Codex reads these files from the project root down to the working directory of a session. It does not read them by the file an agent edits. <!-- headwater allow=surface.local_path.instructed scope=block until=2027-09-30 reason=false_positive note=a path an agent_rules declaration writes into the repository of the adopter -->

**The body is a pointer to the source.** For a source that is not retired, it holds the label of the source, a relative link, the source path and the summary. The label is the link text, and the command escapes it as a `shelf_index` does, so a name that holds `]` stays one link. An entry of a `{dir}/AGENTS.md` file escapes its label in the same way. When nobody accepted the source, it also says so. It ends with the sentence "Read that document before you edit these files." It copies no other text from the source, unless the declaration states `copy_section`. An edit of the summary makes the committed file stale, and an edit of the body of the source does not.

**The rule file of a retired source is a redirect.** A source is retired when another document replaced it, or when its state is a terminal one. Its rule file says that the source does not govern the files now. It gives the state in backticks, such as `superseded`, and a link to each replacement with its path. When nobody accepted a replacement, the file says so beside its path. When no landed edge names a replacement, the file says that no replacement in force is named. When no replacement is in force, the file also gives the state of each one, or says that another document replaced it. The file holds no summary and no copied section, and the command reports no absent section for the source. It ends with the sentence "Read the replacement before you edit these files." When no landed edge names one, it ends with "Do not take a rule for these files from that document." When no replacement is in force, it ends with "None of these documents is in force. Do not take a rule for these files from them." An entry of a `{dir}/AGENTS.md` file says the same in one line. The command writes the file and does not leave it out, because the source can be the only document that governs those files. A `filter` on the `agent_rules` leaves it out where the declaration asks for that. So the committed file is stale from the run after a supersession lands. A source that is not live and not retired, such as a draft, keeps its summary and its section. One sentence then gives its state. The [route contract](headwater-route.md#description) states how the engine finds the state and the replacement. [HW-DR-0198](../decisions/0198-every-answer-an-agent-reads-marks-a-document-that-is-not-in-force-and-names-what-replaced-it.md) records the ruling.

**`copy_section` copies one section of each source into its rule file.** Its value is the text of one heading, such as `copy_section: Requirements`. The command finds the first heading of the source whose text is that value, outside a block quote and a footnote. Markup and an explicit `{#id}` are not part of the text. The section runs to the next such heading at the same level or above, or to the end of the body. The command copies those bytes of the source between the pointer sentence and the last sentence. It writes each CRLF line end as LF. It rewrites each relative link so that it resolves from the rule file, and it writes a reference link as an inline link. This includes a destination written with an escape and the `href` of an HTML `<a>` tag. The command reports each relative link that it cannot rewrite, with the source, and it does not fail. The copy counts against `per_file` and `aggregate`. An edit inside the section makes the committed file stale, and an edit outside it does not. A rule past `per_file` with a section is not written, and the report and `projection.budget.exceeded` name the section as a layer to trim. A source with no such section gets the pointer alone. The command reports that source, and it does not fail. `taxonomy resolve` and `taxonomy validate` refuse the member on every other kind, an empty value, and the output `{dir}/AGENTS.md`, which writes one entry for each source. [HW-DR-0174](../decisions/0174-an-agent-rules-projection-may-copy-one-named-section-of-its-source-into-the-rule-file.md) records the member.

**`budget` is taken on an `agent_rules` alone.** It holds `per_file` and `aggregate`, two positive whole numbers of bytes. The command refuses `budget` on every other kind, a figure that is zero or not a whole number, and a budget that omits a figure. It also refuses a `per_file` that is more than `aggregate`, because one file cannot hold more than every file together. That refusal names both figures. A `per_file` equal to `aggregate` is permitted. `taxonomy resolve` and `taxonomy validate` read the same declaration, so each makes every refusal above before it writes a lock. Each also refuses two `agent_rules` with one output. [#2088](https://github.com/headwater-ai/headwater/issues/2088) refuses an agent-facing projection with no budget.

**`harness` names the agent tools that an `agent_rules` is for.** Its value is a list of one or more of `claude-code`, `copilot-cli`, `codex` and `unselected`. The repository selects one tool with [the `harness:` line](headwater-init.md#one-agent-tool) of `.headwater/taxonomy.yml`, and `unselected` stands for a repository with no such line. `headwater taxonomy resolve` keeps an entry where its list names the selection, and it leaves every other entry out of the lock. So this command writes the files of the selected tool alone. An entry with no `harness` is for every repository. An overlay can still remove an entry for another tool with `remove_from`. `taxonomy resolve` and `taxonomy validate` refuse the member on every other kind, an empty list and a tool named twice. They also refuse a `harness:` line that names no tool, where a projection states the member. After a change of the line, run `headwater taxonomy resolve` and then this command. The command names each marked file of the earlier tool and writes nothing until you delete it. [HW-DR-0202](../decisions/0202-a-projection-names-the-agent-tools-it-is-for-and-a-repository-takes-the-entries-for-the-tool-it-selected.md) records the member.

**The command writes no rule past its budget.** It renders every rule first. A rule file past `per_file` is not written. The remaining rules stand in the derived reading precedence of their sources. A nucleus comes before its satellite, and a governing document comes before the document that it governs. The command keeps the longest head of that order that fits in `aggregate`, and it prunes the rest. So the rule of a satellite goes before the rule of its nucleus. Each rule that is not written is a line of "what this verb does not write, and why", with the size and the figure. A marked file can already be at the path of such a rule, inside the corpus root or outside it. An agent would keep loading it, so `--check` reports it as stale and the command removes it. A file at such a path can also show no marker, for example because the command cannot read it as text. The command then cannot tell who wrote the file, so it leaves the file as it is and does not report it. The command changes no source document to fit a budget. `projection.budget.exceeded` in [`headwater check`](headwater-check.md) reports each rule that the budget withholds ([#2090](https://github.com/headwater-ai/headwater/issues/2090)).

### Agent rules by default

**From version 6.0.0, `headwater/standard` declares three `agent_rules` entries, so a repository on that package gets rule files with no declaration of its own.** A resolve keeps the entry for the tool that [the `harness:` line](headwater-init.md#one-agent-tool) selects, and it leaves the others out. A repository where no document has a `governs` edge gets no file. [HW-DR-0203](../decisions/0203-the-standard-package-reads-the-style-of-prose-and-writes-agent-rule-files-by-default-and-an-overlay-turns-each-one-off.md) records the ruling.

| `harness:` line | the output | the budget, `per_file` and `aggregate` in bytes |
|---|---|---|
| `claude-code`, or no line | `.claude/rules/{id}.md` | 2048 and 196608 <!-- headwater allow=surface.local_path.instructed scope=block until=2027-09-30 reason=false_positive note=a path an agent_rules declaration writes into the repository of the adopter --> |
| `copilot-cli` | `.github/instructions/{id}.instructions.md` | 2048 and 196608 <!-- headwater allow=surface.local_path.instructed scope=block until=2027-09-30 reason=false_positive note=a path an agent_rules declaration writes into the repository of the adopter --> |
| `codex` | `{dir}/AGENTS.md` | 8192 and 196608 |

Nobody ran an agent on these files, so their effect on an agent is unmeasured.

**To turn the default off**, put this in the overlay. It removes all three entries, so the default stays off when you select another tool.

<!-- headwater allow=surface.local_path.instructed scope=block until=2027-09-30 reason=false_positive note=a path an agent_rules declaration writes into the repository of the adopter -->
```yaml
remove_from:
  projections:
    - {kind: agent_rules, harness: [claude-code, unselected], budget: {per_file: 2048, aggregate: 196608}, output: ".claude/rules/{id}.md"}
    - {kind: agent_rules, harness: [copilot-cli], budget: {per_file: 2048, aggregate: 196608}, output: ".github/instructions/{id}.instructions.md"}
    - {kind: agent_rules, harness: [codex], budget: {per_file: 8192, aggregate: 196608}, output: "{dir}/AGENTS.md"}
```

An entry of `remove_from` must agree with the entry of the package in every member. `taxonomy resolve` refuses an entry that the list does not hold, and the refusal prints that entry and the entries of the list.

**To change the budget**, remove the entry for your tool and add your own.

<!-- headwater allow=surface.local_path.instructed scope=block until=2027-09-30 reason=false_positive note=a path an agent_rules declaration writes into the repository of the adopter -->
```yaml
remove_from:
  projections:
    - {kind: agent_rules, harness: [claude-code, unselected], budget: {per_file: 2048, aggregate: 196608}, output: ".claude/rules/{id}.md"}
add_to:
  projections:
    - {kind: agent_rules, harness: [claude-code, unselected], budget: {per_file: 4096, aggregate: 65536}, output: ".claude/rules/{id}.md"}
```

**To write the Copilot form beside the Claude Code form**, add an entry with no `harness`. It writes its files for every selection. If you select `copilot-cli`, take this entry out again, because the package then writes the same output.

<!-- headwater allow=surface.local_path.instructed scope=block until=2027-09-30 reason=false_positive note=a path an agent_rules declaration writes into the repository of the adopter -->
```yaml
add_to:
  projections:
    - {kind: agent_rules, budget: {per_file: 2048, aggregate: 196608}, output: ".github/instructions/{id}.instructions.md"}
```

Run `headwater taxonomy resolve` and then `headwater generate` after each of these changes. When the change takes a rule file out, this command names the file and writes nothing until you delete it.

Three conditions of an existing repository need an action:

- **Git ignores `.claude/`.** The command writes the files and git does not track them, so `headwater generate --check` fails in every other clone. Commit `.claude/rules/`, or turn the default off. <!-- headwater allow=surface.local_path.instructed scope=block until=2027-09-30 reason=false_positive note=a path an agent_rules declaration writes into the repository of the adopter -->
- **The overlay already declares an `agent_rules`.** An entry with the output `.claude/rules/{name}.md` still applies, so each source then has two rule files. An entry with the output `.claude/rules/{id}.md` makes `taxonomy resolve` refuse, because two budgets would apply to one file. In both cases, put the entry of the package under `remove_from`, or take out your own. <!-- headwater allow=surface.local_path.instructed scope=block until=2027-09-30 reason=false_positive note=a path an agent_rules declaration writes into the repository of the adopter -->
- **A file that a person wrote is at an output path.** The command does not overwrite it. It names the path, writes no file at all and exits 1. Move your file, or take the entry of the package out and declare another output. A hand-written `AGENTS.md` is different. The command leaves it, reports the path as yielded and writes the other files.

### A region of an authored document

**A `shelf_sections` that states `region` fills one marked region of an authored file and leaves the rest as it is** ([HW-DR-0181](../decisions/0181-a-shelf-sections-projection-may-fill-a-marked-region-of-an-authored-document-with-the-full-text-of-each-document-on-its-shelf.md)). The author marks the region with two lines, `<!-- headwater:region <name> -->` and `<!-- headwater:endregion <name> -->`. The declaration names the file as its `output` and the name as its `region`. The marker grammar is the one that [HW-DR-0126](../decisions/0126-a-governs-edge-can-end-at-a-region-of-a-file-that-the-engine-s-own-headwater-region-markers-bound.md) states for a `governs` target. The engine owns the bytes between the two marker lines, and nothing else. The marker lines are not part of the region. An edit outside the region never makes the file stale, and an edit inside it always does.

**The region holds one entry for each document on the shelf, in the reading order that the corpus derives.** `filter` admits documents as it does for every shelf projection. An entry is a heading, a pointer line and the body. The heading is the value of the facet in the `name` role. The pointer line is the line that a `shelf_sections` file writes under each heading, with its mark on a state that is not live. The body is the whole body of the document after its front matter. The command writes the body with no byte dropped, a leading title heading included. The entry heading is one level below the nearest heading above the opening marker, or level 2 where no heading is above it. The headings of the body move so that the highest of them is one level below the entry heading. A heading in a footnote is not the nearest heading above the marker, and in a body it keeps its level. Each relative link in the body is rewritten so that it resolves from the file. A link to a heading of its own document becomes a link to that heading in the source. So a link in a copy points at the source document, and never at a copy. The command writes the region with LF line ends.

**The command writes no part of the region where it cannot write all of it, and names the document that stopped it.** It writes nothing where a document has no name or two documents have one name. It writes nothing where an entry name is the text of a heading outside the region, and a heading in a footnote counts here. It writes nothing where a heading would pass level 6, or where a body holds a `headwater:region` or `headwater:endregion` marker. Each is a line of "what this verb does not write, and why", as an empty shelf is.

**The command refuses a region that it cannot find, and does not change the file.** The file must be there, because a region projection never makes a file. It must be a file that the command can read as UTF-8 text. The region must open once and close once, after it opens. The file must not carry the generated-file marker. When one of these fails, `generate` and `--check` each print the path, the region, the declaration and the reason. An example is "region `requirements` of `docs/spec/widget-spec.md` opens twice". A write then writes no file at all, as for every refusal before the first write. `--check` names a stale region as `<path>#<name>`.

**`taxonomy resolve` and `taxonomy validate` refuse a `region` that the command could not hold.** They refuse it on every kind but `shelf_sections`. They refuse it on an entry with an `output` that holds `{shelf}`, or with no `for` or more than one shelf in `for`. They refuse it with `identity` or with `committed: false`. They refuse a region name that the marker grammar does not read, and an `output` that is not a Markdown file. They refuse two entries that name one region of one file. Two regions of one file, each named by its own entry, are permitted.

**`headwater check` reads the source and not the copy.** No document rule reads the lines of a region that a declaration names, and no directive in such a region is read. So a finding in a copied body is reported once, on its source, and `check --fix` writes nothing inside the region. A `headwater:region` that no declaration names is prose that the author wrote, and every rule reads it ([`headwater check`](headwater-check.md)).

**A committed region over a shelf with a numbered layout is a stored list.** Two branches that each add a document change the same lines, and the merge conflicts, as [HW-DR-0154](../decisions/0154-a-list-with-one-row-for-each-document-is-not-stored-where-documents-take-consecutive-numbers.md) describes for a shelf index. The merge driver cannot regenerate a file that a person also wrote. Resolve the conflict, then run `headwater generate`.

### The sites that the descriptor states

Each entry of `corpora` in `.headwater/corpus.json` has a `sites` member, directly after `excluded`. It lists each site that `corpus.sites` of `.headwater/taxonomy.yml` declares, in the order of the declaration ([HW-DR-0179](../decisions/0179-a-team-declares-how-its-site-reads-links-and-anchors-one-directory-at-a-time.md)). A reader of the descriptor then knows how a link and a heading anchor under each directory are read:

```json
"sites": [
  {
    "root": "docs",
    "page_extension": ".md",
    "anchors": "vitepress"
  }
]
```

| Member | What it states |
|---|---|
| `root` | The directory of the site, relative to the repository root. It is always there, in its normal form, so `./docs/` is written `docs`. The repository root is written `.` |
| `page_extension` | The extension that the site builder adds to a page link. It is there only where the declaration states it. With no such member, the engine adds no extension |
| `anchors` | The anchor rule of the site, `github` or `vitepress`. It is there only where the declaration states it. With no such member, the engine reads the GitHub anchor of each heading and each explicit id |

**An empty list means that no site is declared.** The command always writes the member, so a corpus with no `corpus.sites` has `"sites": []`. A descriptor with a `descriptor_version` below `1.3` has no such member. That file does not say if a site is declared.

**A change of `corpus.sites` makes the file stale.** Run `headwater generate`, and commit the file with the declaration. An edit to the text of a page does not change the member.

### A descriptor that is not committed

A repository can state that it does not commit its corpus descriptor, `.headwater/corpus.json` ([HW-DR-0186](../decisions/0186-a-repository-may-state-that-its-corpus-descriptor-is-not-committed.md)). The statement is a top-level block in `.headwater/taxonomy.yml`:

```yaml
descriptor:
  committed: false
```

Then run these two commands, in this order:

```sh
git rm --cached --ignore-unmatch .headwater/corpus.json
headwater init --git
```

The first command takes the file out of the index and leaves it on disk. The second one adds the line `/corpus.json` to [`.headwater/.gitignore`](headwater-init.md#the-files-that-git-ignores). In the other order, `init --git` writes no line, because it never hides a file that git tracks. `headwater generate` does not ask git about the file, so a copy that git still tracks goes stale and no gate fails on it. If you commit the file again later, delete that line together with the statement. No verb deletes it.

With no `descriptor` block, or with `committed: true`, the file is committed and compared like any other projection.

**Without `--check`, the command writes the file, with the same bytes as without the statement.** An agent opens the file in the tree, so a work tree that needs it runs `headwater generate` once. When the path holds something that the command cannot read, the command refuses, as it does for every output.

**With `--check`, the result depends on what is at the path:**

| `.headwater/corpus.json` | Exit status under the statement | Exit status without it |
|---|---|---|
| absent | 0, and a line that names `headwater generate` | 1 |
| current | 0 | 0 |
| not current | 0, and a line that names `headwater generate` | 1 |
| a file with no generated-file marker | 1 | 1 |
| a directory, or a file that the engine cannot read, such as one that is not UTF-8 | 1 | 1 |

Every other projection is still held to regeneration, so a stale shelf index or a stale committed export still exits 1.

**Under the statement, the command does not compare the emitter set, and it prints one line that says so.** The number in an ignored file does not say which engine wrote the committed projections. So two engines that regenerate the repository in turn are not reported as two engines. State one engine version with the `engine` key where more than one person or job regenerates.

**A document with a `governs` edge to `.headwater/corpus.json` still needs the file.** Its anchor binds to nothing where the file is absent, and `headwater check --strict` then fails.

The command refuses a `descriptor` that is not a mapping, and one that is empty. It refuses a key in the block other than `committed`, and a value other than `true` or `false`. The message names the key. An engine before the release that added this block ignores it, so its `--check` exits 1 for an absent file. State an `engine` range that begins at that release.

**`.headwater/capture-cost.jsonl` is ignored in git by default, and it needs no statement in the declaration.** `headwater init` writes the line, and [that contract](headwater-init.md#the-files-that-git-ignores) says how a repository commits the file instead. [`headwater new`](headwater-new.md) makes that file where it is absent, and `generate --check` never reads it. Where git ignores the file, [`headwater capture`](headwater-capture.md) reads only the documents that this machine made, because the readings of other machines are not in the repository.

### A generated file that another repository delivered

A repository can hold a generated file that another repository wrote ([HW-DR-0191](../decisions/0191-a-consumer-states-each-generated-file-that-a-hub-delivered-and-generate-accepts-a-stated-file.md)). For example, a hub generates a rule file from one of its standards, and a tool of the organization copies the file into each consumer. No declaration of the consumer writes that path, so the command reports the file as a marked file that no declaration writes. The consumer states each such file in a top-level block in `.headwater/taxonomy.yml`:

<!-- headwater allow=surface.local_path.instructed scope=block until=2027-09-30 reason=false_positive note=the directory an agent harness loads rule files from in the repository of the adopter -->

```yaml
delivered:
  - path: .github/instructions/python.instructions.md
    by: acme/hub
```

`path` is the path of one file, as `--check` prints it. `by` is the name of the package of the hub, and that package must be installed under `.headwater/packages/`. The block is not a source of the lock, so a change to it needs no `headwater taxonomy resolve`. With no `delivered` block, the command accepts no such file, and each marked file that no declaration writes is an error.

**The command accepts a stated file, and it does not write, compare or delete it.** The same rule applies with `--check` and without it. The report names each accepted file and its package below the heading `delivered by another repository, and not written here`. The command does not compare the file with what the hub wrote, so a hand edit to a delivered file passes. The tool that delivers the file must find that difference.

**A marked file that no entry names is still an error, in the same run.** An entry names one file. The command refuses a `path` that holds `*`, `?`, `[`, `]`, `{` or `}`, because a pattern would excuse files that nobody named.

**The command refuses an entry that the tree does not bear out.** The report names the path below the heading `stated as delivered, and refused`, and the line names the entry and its `by` value. The run exits 1 and writes no file. There are three causes:

| The tree | The remedy |
|---|---|
| No installed package has the name in `by`. | Write the name of the installed package of the hub, or remove the entry. |
| No file with a generated-file marker is at the path. This includes an absent file and a file that a person wrote. | Deliver the file, or remove the entry. |
| A declaration of this repository names the same path. | Remove the entry, or remove the declaration. |

Where no installed package has the name, the file is also reported as a marked file that no declaration writes.

**`headwater check` agrees.** `generated.marker.unclaimed` does not report a stated file inside the corpus root where the package in `by` is installed.

The command refuses a `delivered` value that is not a list, an empty list, and an entry that is not a mapping. It refuses an entry with no `path` or no `by`, an entry with any other key, and two entries with one path. It refuses a path that starts or ends with `/` or that holds a backslash. The message names the key. An engine at 0.18.0 or earlier ignores the block and reports each delivered file as an error. The first release after 0.18.0 reads the block, so state an `engine` range that begins at that release.

## Preconditions

The repository must have a readable consumer declaration, taxonomy lock, corpus and generated projection declarations. Existing generated targets must satisfy their write preconditions.

## Options

| Option | What it does |
|---|---|
| `--check` | Writes nothing and exits non-zero when a projection is stale, or when the committed corpus descriptor records an emitter set that is not this engine's. A descriptor that the repository states is [not committed](#a-descriptor-that-is-not-committed) causes neither. |
| `--root <path>` | Selects the repository to load. |
| `--no-color` | Force plain text on both streams: bold and dim weight plus glyphs, no escape sequence. The default already senses whether each stream is a terminal, and renders color only there. |
| `--no-banner` | Suppress the masthead: the line naming this binary and its version, that the root help screen alone prints. It is accepted here and does nothing, since only the root screen prints one. |

## Exit status

**0** means that all declared projections match or were written. A document that the census cannot read does not change the status.

**1** means that loading, planning or writing failed, that `--check` found drift, or that `--check` found a producer difference. It also means that an `agent_rules` output gives a source no path of its own, without or with `--check`. A refused `agent_rules` output gives the same status. Those two failures alone do not stop a write, and the run writes every other file. It also means that the command refused a `region`, without or with `--check`, and that run writes no file. It also means that the run refused a `delivered` entry, without or with `--check`, and that run writes no file. A failed `--check` ends with a closing message on standard error. That message does not tell you to run `headwater generate` where the command would refuse to write. Without `--check`, a refusal leaves the tree as the command found it.

**1**, and never 101, when standard output or standard error cannot be written, and one sentence on standard error names a failed standard output.

## Environment

The command reads no environment variable.

## Files

| Path | How this verb treats it |
|---|---|
| `.headwater/taxonomy.lock`, corpus and configuration | Read to build the projection plan. The verb follows each symbolic link on a corpus root, a shelf path and a projection output ([HW-DR-0141](../decisions/0141-a-configured-path-is-judged-by-where-its-symbolic-links-lead-and-one-that-leads-out-of-the-repository-is-refused.md)). A link that leads out of the repository stops the verb with exit 1, and the message names the link. So does a loop of links. |
| `.headwater/imports/` | Read where `.headwater/taxonomy.yml` declares an import, for the anchors that an imported snapshot supplies. An `imports` entry that does not read stops the verb with exit 1, and so does an `at` path outside the repository root. |
| the path each `harvests.<name>.at` names | Read where `.headwater/taxonomy.yml` declares a pinned corpus export, for the anchors that export supplies. A `harvests` entry that does not read stops the verb with exit 1, and so does an `at` path outside the repository root. A pin with no digest binds no anchor. An absent file binds no anchor, and neither does a file that fails the pinned digest or is not an export. |
| the lock of the corpus each `harvests.<name>.corpus` names | Read where `.headwater/taxonomy.yml` declares a live entry. A live entry names a corpus in the same repository and one export of that corpus. The path is from the top level of the git work tree. The verb reads `.headwater/taxonomy.lock` of that corpus, and it binds an anchor that one identifier scheme of that lock admits. To find a cycle, it also reads `.headwater/taxonomy.yml` of each corpus that a chain of live entries reaches. It reads no document of that corpus, unless it runs the rules of [`headwater check`](headwater-check.md#files), which read them. An entry that also names `at`, `digest` or `channel` stops the verb with exit 1. So does an entry that names `corpus` or `export` alone. A corpus that does not resolve binds no anchor, and neither does an entry outside a git work tree. |
| `.headwater/corpus.json` | Read under `--check` for the emitter set it records, before any projection is compared. Written like any other projection. Where `descriptor.committed` is `false`, `--check` does not read the emitter set and does not require the file. |
| each `AGENTS.md` outside the corpus root | Read for the generated-file marker, so that a leftover is named. The verb asks git what it ignores, and this search reads none of those paths. |
| Generated projection files | Written without `--check` when their marker permits it and the run refuses nothing. A `graph_export` or `site_nav` output that declares `committed: false` is not written and not read. A `shelf_index` that declares it writes its pointer page. |

## See also

[`headwater taxonomy resolve`](headwater-taxonomy.md) refreshes the lock. [`headwater export`](headwater-export.md) emits a selected profile.
