---
id: HW-SPEC-parse-and-census
status: current
status_since: 2026-10-01
summary: "How three crates parse each document, walk the corpus root, resolve each kind with its derivation, give each file one census outcome, and run git."
last_verified: 2026-12-02
title: "Parse and census"
provenance:
  warrant: asserted
  agency: agent
  drafted_by: claude-opus-5-5
  activity: measure+draft+revise
  evidence_basis: evidenced
relations:
  governs:
    - engine/crates/doc/src/**
    - engine/crates/census/src/**
    - engine/crates/vcs/src/**
  traces_to:
    - HW-SPEC-engine-architecture
    - HW-SPEC-taxonomy-model
    - HW-SPEC-check-layer
    - HW-SPEC-assurance-model
    - HW-IFACE-headwater-change
    - HW-IFACE-headwater-derived
    - HW-IFACE-headwater-merge-driver
    - HW-DR-0006
    - HW-DR-0072
    - HW-DR-0084
    - HW-DR-0049
    - HW-DR-0125
---

# Parse and census

## Scope

This spec describes the inside of the parse stage of [the engine architecture](../spec/engine-architecture.md#pipeline), with the census that the stage emits. Three crates under `engine/crates/` build that stage: `doc`, `census` and `vcs`.

The stage has two inputs. The first is the corpus roots on disk, one root or more that the consumer declaration lists ([HW-DR-0125](../decisions/0125-a-monorepo-is-one-corpus-whose-declaration-lists-several-roots-under-one-lock.md)). The second is the shelves and kinds of the resolved taxonomy, which the [Taxonomy resolution](taxonomy-resolution.md) subsystem writes into the lock. The stage gives a `Census`, with one `Row` for each file under a corpus root. Each row carries the parsed `Document` where the stage read one. [Graph build](graph-build.md) reads the documents through the census and opens no document file itself.

The `vcs` crate is in this subsystem because `census` and `graph` use it, as the row of [the engine architecture](../spec/engine-architecture.md) states. It writes the change manifest that `headwater check --change` reads. It also answers six questions about the tree for other crates. Which paths does git ignore, and which merge attribute does git give a path? Where does the root sit below the git top level, and where is that top level? Since [#2395](https://github.com/headwater-ai/headwater/issues/2395) it also lists the files that git tracks, with the mode of each, for `headwater survey`. Since [#2733](https://github.com/headwater-ai/headwater/issues/2733) it also says whether the repository commits one path or ignores it, for `headwater init`.

Other documents state what the stage does, and this spec does not repeat them:

- [The engine architecture](../spec/engine-architecture.md#pipeline) states the promise of the parse stage and of the census.
- [The taxonomy model](../spec/taxonomy-model.md#kind-resolution) states the four steps of kind resolution.
- [The assurance model](../spec/assurance-model.md#no-silent-passes-every-document-is-accounted-for) states OB-COV-1, which the census discharges.
- [The check layer](../spec/check-layer.md#temporal-inputs-the-clock-and-the-prior-version) states the version control boundary of the check path and its two exceptions.
- The [`headwater change`](../interfaces/headwater-change.md) contract states the manifest, and the [merge driver](../interfaces/headwater-merge-driver.md) contract states what the driver does with a merge attribute.
- The [`headwater derived`](../interfaces/headwater-derived.md) contract states the population of derived files.

The public Rust API of each crate is not in this spec ([HW-DR-0098](../decisions/0098-an-engine-subsystem-is-described-by-a-technical-design-spec-on-a-shelf-of-its-own-and-its-behavior-stays-where-it-is-already-written.md)). The doc comments of the crates state it.

## Design

### Two sources in one document

`split.rs` cuts a document into its front matter and its body. It and two parts of `body.rs` read the source as bytes and not through a grammar: the fence repair, and the mark removal below. The opening fence is the first line of the file, so a thematic break later in the body is never front matter. `split` also removes a byte-order mark first, because an editor on Windows writes one, and without it every file of such a corpus is untyped. A file with no front matter does not reach that removal. So `scan` in `body.rs` removes one mark at byte 0 of such a file before the CommonMark parse. Without it, CommonMark reads the mark as text, and the first block of the file becomes a paragraph (#2441). A U+FEFF at any other position is content and stays.

The front matter loads through `headwater_yaml`, so the parser has no second YAML tree builder. The loader takes one parameter for this crate: empty front matter is an untyped document and not an unreadable file. A block that loads to a sequence or a scalar is `Reason::NotAMapping`, because facets have names. A block that nests its collections more than 256 deep does not load, and the census records the file as unreadable. The record gives the line and column of the first collection past that bound. `headwater check` and `headwater generate` both name such a file in their reports.

`parse` refuses a file with no front matter, and the census uses it for every Markdown file under the corpus root. `parse_commented` reads a comment header in place of a `---` block. The census uses it for a file that is not Markdown, on a shelf that declares a comment form. `parse_prose` reads a file with no block as an empty mapping. It is for prose outside the corpus root that a language regime lists ([HW-DR-0084](../decisions/0084-a-language-rule-reaches-front-door-prose-outside-the-corpus-root-and-no-other-rule-does.md)), and for the read-back of `check --fix`.

### A CommonMark parse, not a regular expression

`body.rs` scans the body with a CommonMark parser. [The check layer](../spec/check-layer.md) names the spans of the parser a correctness root, and the failure is a silent pass. A scan by regular expression reads a `# heading` inside a fenced code block as a heading, and a section contract then holds with no finding. A setext heading has no leading `#`, so a pattern match does not see it at all. The parser also reads a footnote in the GitHub form as text (#2817). CommonMark alone reads `[^1]: Rejected.` as a link to a file with that name. So a check reads a footnote as it reads a paragraph with the same text.

Before the parse, `body.rs` changes each tab at the end of a fence-only line to a space. CommonMark lets a tab follow a closing fence, and pulldown-cmark reads only a space there. Without the repair, the block stays open and each heading after it is code (#2395). One byte replaces one byte, so each span stays true.

The scan keeps three things. `Block` is each block in document order, with its span, its soft breaks, the info string of a fence, and whether a footnote holds it. `Link` is each link with its destination as written, because normalization belongs to the anchor resolvers. `Ownership` marks each run of text as `Authored`, `Quoted` or `Code`. A voice rule that reads a block quote as the author's own prose reports the grammar of another author as a defect. No exemption in the rule can repair that, because the rule cannot see the quote, and the parser can.

`lines.rs` turns a byte offset into a line and a column. A column is a count of characters from one, as the loader counts it. A byte column puts the caret inside an em dash, and this corpus has many.

### One reader of link destinations

`address.rs` reads a link destination and opens no file. It says whether a destination leaves the repository, and where its path stops and its fragment starts. It also says what the percent escapes of a destination spell, and which anchors the headings of a page give. The link graph binds with it, and `link.fragment.unresolved` compares with it, so two verbs cannot read one link in two ways (#2395). The question of what stands at a path belongs to the caller.

### One rewriter of copied links

`relink.rs` finds the links and the `<a>` tags in a stretch of a parsed body, and it writes the stretch again with new destinations. The caller supplies each new destination and tells the rewriter which links to leave. The rewriter returns each relative link that it left, so that the caller can name it. `headwater split` uses it, and so do the `agent_rules` and `shelf_sections` projections. Those three writers therefore cannot read one link in two ways (#2351).

### Sentences

`sentences.rs` splits the text that the author wrote into sentences. [The check layer](../spec/check-layer.md) puts segmentation on the correctness-root list, and [Q5](../spec/decisions.md#q5--voice-checking-depth) measured that 32 of 58 sentence-length errors on one landing were defects in the splitter. The module works on the runs that `body.rs` gives it, so it removes no Markdown itself.

It has three rules. A sentence ends at a terminator that a new sentence follows. A terminator inside code is not a terminator, because the parser marks that run `Code`. A quoted block holds no sentence of this document, so no rule downstream declares an exemption for a quotation. The splitter also finds each web address, mail address and file path in the text of a block. It gives each sentence a copy of its prose without them, and the word checks read that copy. It also gives the range of each address and path, in the source and in the text of the author. No correction cuts such a range (#2861, #2891). [HW-OBL-0153](../obligations/0153-the-rewritten-sentence-splitter-has-no-dedicated-conformance-fixtures.md) is open because the splitter has no data-driven fixture corpus.

### Errors and the provenance readers

`error.rs` gives each rejection a `Reason` and a span, and `render` writes one line per error in source order. The doc fixtures record that form. A file that cannot be split reports one error, because nothing after that point is readable.

`lib.rs` holds the names of the provenance block and its readers. [Authoring and lifecycle](../spec/authoring-and-lifecycle.md) gives the shape of that block to the engine and not to a taxonomy, so the four warrant values are constants here. The checks, the query layer and the audit read the set from these constants and do not spell the values again. `is_warrant` compares case exactly, because a reader that folded case would guess what the author meant.

### Why resolution and the census share a crate

The `census` crate holds kind resolution and the census. [The check layer](../spec/check-layer.md) names both a correctness root, and both fail in the same way: the result is green when it is wrong. A walk that misses a subtree reports nothing about it. A resolution that assigns the wrong kind runs the wrong checks and passes them. Thus the rules of the walk are written out in the code, and a fixture tree holds them.

### The walk

`walk.rs` enumerates each corpus root and merges the entries in path order, and its rules are stated in its module comment. The declaration refuses two roots where one is under the other, and the walk keeps a path that two roots give only once, so no file gives two entries. Every file gives exactly one entry, with one exception. The walk does not enter `.headwater/cache/`, where the engine keeps the caches of the repository. A walk whose root is that folder or is below it still reads it. A run with the cache and a run without it must print the same bytes ([HW-DR-0006](../decisions/0006-where-the-corpus-graph-lives-at-rest.md)), and an entry for a cache file breaks that. A file or a symbolic link at that exact path gives an entry, and so does a folder of the same name elsewhere.

A symbolic link is never followed, and it gives an entry of its own with its target. The entry also says whether the link leads to a regular file or a directory inside the repository, so no rule reads the disk again. A declared exclusion does not stop the walk, so an excluded file gives an entry with the rule that excluded it. A directory that the walk cannot read gives an entry, because that entry is the only record of the files under it. That entry carries the exclusion that names the files under it, because `**` matches zero segments. A missing root gives one entry, so a misconfigured root is a visible row and not an empty census. The walk still reads the other roots.

Order is the path, in bytes. Thus two runs over one tree give the same census, and a recorded census is a fixture. A named pipe, a socket or a device is `Special`, and nothing opens one. A read of a pipe with no writer does not end (#1333). `Classification` puts a path that nobody has written yet into exactly one of four places, by its name alone (#319).

The fixture tree `engine/crates/census/fixtures/walk/` holds one case for each rule.

### Shelves and kinds

`shelves.rs` reads two declarations from the resolved taxonomy: the shelves, and which kinds are abstract. It validates nothing else, and a key that it does not read passes through. A component that guessed at shape would be a second schema that nobody declared. The meta-schema owns shape.

### Kind resolution and its derivation

`resolve.rs` resolves a kind from a path and the front matter, and it records each step as a `Step`. `headwater explain` prints the derivation, and the MCP surface reads the same value, so the two say the same thing. Every resolution returns a derivation, the failed ones too, because the derivation of a failure tells an author which step to repair.

`resolve` returns a `Resolution`, never a `Result`. A document that no shelf claims, and a document with no discriminator, are ordinary states of a corpus that [the assurance model](../spec/assurance-model.md) counts. A `Result` would let a caller use `?`, and the file would leave the denominator at that line.

Three steps run. `shelf_for` is step 1 alone, because it needs only a path, so the census can ask it of a file with no front matter. It sorts the shelves that match by the specificity of their patterns, and it records the shelves that lost. Where two shelves tie, it reports the tie and picks neither. [HW-DR-0150](../decisions/0150-a-literal-segment-beats-a-wildcard-at-one-position-before-the-first-any-depth-segment.md) states the order, and step 1 of [kind resolution](../spec/taxonomy-model.md#kind-resolution) states it for a reader of the specification. Step 2 reads the kind from a homogeneous shelf, and step 3 reads a discriminator facet on a heterogeneous shelf. Where the document states no discriminator and the shelf names a `default_kind`, step 3 takes that kind ([HW-DR-0131](../decisions/0131-a-heterogeneous-shelf-may-declare-a-default-kind.md)). An unknown discriminator value stops the derivation, and the census keeps the row. [HW-OBL-0191](../obligations/0191-an-unknown-discriminator-value-removes-a-document-from-every-check-and-no-gate-reports-it.md) is open because no gate reports that row.

After the kind, `resolve` records what the place of the document supplies: each folder that binds a facet, and then each facet with `value_from: root`. `shelves.rs` finds the corpus root in the `roots:` of the facet, compares whole path segments, and gives the identifier. `supplied` holds the two sources as one list, so each reader of a bound facet also reads a root facet. The fill writes the value as quoted text, so the identifier `true` stays a string.

Step 4 is absent. Its input has no declared form in any schema, and an engine that invented one would own a declaration that the taxonomy owns. [HW-OBL-0059](../obligations/0059-kind-resolution-declares-a-fourth-step-that-no-syntax-supports.md) carries that finding.

### The census rows

`census::take` walks the root, and it gives each entry one `Row` with one `Outcome`. The outcomes are a closed set, and each match over them is exhaustive: `Typed`, `Generated`, `Untyped`, `Unreadable`, `Excluded`, `NotADocument` and `Unwalkable`. The census reports outcomes and never a severity. Whether an untyped document stops a run is the decision of a control.

A declared exclusion is tested first, before the outcome that the walk found. So an excluded link, pipe or unreadable directory is `Excluded`, and a missing corpus root is never excluded ([HW-DR-0168](../decisions/0168-an-entry-the-census-could-not-read-is-an-error-on-the-second-ground-and-an-exclusion-wins-over-what-the-walk-found.md)). `census.entry.unread` reports each `Unreadable` row and each `Unwalkable` row that is not a live link, and the census itself still reports no severity.

`Untyped` and `Unreadable` are two outcomes on purpose. A file with no front matter is an ordinary corpus state, and a file whose block does not load is a defect. If the two were one outcome, a malformed file could hide inside the untyped count that OB-COV-1 reads. The parser draws that line already: `Reason::NoFrontMatter` is untyped, and each other reason is unreadable.

At full depth, a row carries the document it parsed and a digest of the bytes it read. Graph build then reads the same parse, and a cache key names the same bytes that the run checked. A second read of the file could see a different file. The digest is over the bytes and not over the parse. Two documents that differ only where the parser discards text would otherwise share a key. The document also holds the text the walk read, because one rule asks for a digest of its body. The parse computes that digest only when the rule asks ([#2226](https://github.com/headwater-ai/headwater/issues/2226)). So the census keeps the Markdown it read in memory. On 2026-12-04 that raised the peak memory of a warm check from 160,440 KB to 233,688 KB.

**A census has a depth, and only `headwater route` reads at the shallow one** ([#2225](https://github.com/headwater-ai/headwater/issues/2225)). `census::take_at` takes a `Depth`. At `Depth::Full`, which `census::take` uses, the census reads each Markdown file whole, as above. At `Depth::FrontMatter`, it reads each Markdown file up to the end of its closing fence, line by line, and stops. After each line that can close the block, it gives the bytes it has read to `split`. So the rule for where a block ends stays in one place. A file with no closing fence is read to its end. A row at this depth has no digest. Its document has an empty body, and no rule asks for the digest of that body, so the parse never computes one. The walk, the exclusions and the order of steps are the same at both depths, so both depths count the same files. One outcome differs. A file whose front matter is UTF-8 and whose body is not is `Unreadable::NotText` at full depth. At front-matter depth, the census resolves it from its front matter, because it never reads the bytes that are not text. `headwater_api` returns a census at this depth only inside a `FrontMatterSession`. That type offers the query surface and no check context, because a row with no digest gives a cache key no content hash.

A file that carries the generated-file marker gets the outcome `Generated`. No author can repair its content in the file, so no document check reads it. `headwater generate --check` is the one verb that reports drift in it. A generated file that declares an identity still resolves a kind, so it can be a node. `Outcome::node` is the one definition of a node of the graph. The census cannot test the claim of the marker, because it does not read the projection declarations. The generator tests it, and `generated.marker.unclaimed` tests the half that the declarations decide. [HW-OBL-0164](../obligations/0164-the-regeneration-check-tests-byte-equality-before-the-marker-so-a-file-the-census-stopped-counting-as-generated-still-passes.md) is open on the projection side of that row.

A file can be several things at once, and a row has one outcome. So the module comment of `census.rs` fixes a precedence of ten steps. A statement about who wrote a file outranks what the engine would derive from its content. Thus an exclusion and the marker come before the parse.

**Step 3 decides whether a file that is not Markdown is a document.** A file in a format that a projection writes, which carries the marker, is `Generated`. Where the one shelf that claims the file declares a `comment` form, the census reads the file with `parse_commented` in that form. The file then goes through steps 4 to 10 as a Markdown file does. Bytes that are not text and a broken header are `Unreadable`. No header is `Untyped` on the shelf, and a header that loads goes to kind resolution. Every other file that is not Markdown is `NotADocument`, and so is a file that two shelves claim equally. The census reads a comment file whole at both depths, and the document it parses has an empty body ([HW-DR-0149](../decisions/0149-a-shelf-may-declare-a-comment-form-and-a-file-on-it-that-is-not-markdown-carries-its-front-matter-in-a-comment-header.md)).

### Paths outside the corpus root

`outside.rs` keeps the paths outside the corpus root that a language regime lists ([HW-DR-0084](../decisions/0084-a-language-rule-reaches-front-door-prose-outside-the-corpus-root-and-no-other-rule-does.md)). They are not census rows. A row is a member of the denominator, and a file that no kind binds would count against OB-COV-1 as a document that nothing checked. So the census keeps a second list, and its report prints the list on a line of its own. A pattern that matches nothing stays in the list and is reported by name.

`harness.rs` keeps a third list: the marked files under `.github/instructions/` and `.claude/rules/`, and each marked `AGENTS.md` outside the corpus root. Each census takes the files of the two directories. The search for an `AGENTS.md` lists the whole work tree, so only `headwater generate` and `headwater conformance` ask for it, through `Session::with_directory_files` ([#2524](https://github.com/headwater-ai/headwater/issues/2524)). It does not list a directory that git ignores. GitHub Copilot and Claude Code load rule files from those two directories, and Codex loads an `AGENTS.md` in each directory (HW-DR-0140). These files are not rows either. The orphan rule of the generator reads this list beside the rows, so a rule file that outlives its declaration is reported. The census report does not print the list.

### The derived population

`derived.rs` computes which files of a tree a producer writes, from four producers and the rule of each. It holds no list, because each hand statement of that population was wrong ([HW-DR-0049](../decisions/0049-a-corpus-wide-fold-is-derived-and-never-stored.md)). It is in the census crate because it reads the walk and the generated-file marker. The [`headwater derived`](../interfaces/headwater-derived.md) contract states the population and its treatments, and this spec does not repeat them.

### The one crate that runs git

`vcs` is the only crate of the workspace that starts a version control command. The check path runs none, and it opens no file that the manifest does not name. The load of a check run is outside that boundary ([HW-DR-0127](../decisions/0127-a-harvests-entry-reads-a-corpus-in-the-same-repository-live-and-every-corpus-in-a-repository-is-checked-for-an-identifier-clash.md)). It asks this crate for the git top level and for the list of the corpora of the work tree. A `code_path` pattern can open with `**/`. Its resolver asks this crate one time for the files the index tracks, and only where such a pattern is written ([HW-DR-0074](../decisions/0074-a-code-path-anchor-is-a-pattern-over-the-tree-and-it-binds-when-the-pattern-matches-at-least-one-entry.md)). A tier whose `harvests` entry reads a corpus live also reads that sibling corpus. So the manifest has to come from outside that path. Before this crate, a shell script of this repository was the only producer. [HW-DR-0072](../decisions/0072-the-binary-is-the-only-interface-an-adopter-must-run-and-every-integration-point-outside-it-is-declared.md) rules that an adopter reaches the whole loop through the binary, so the script moved into `produce`.

`produce` runs the git commands that the script ran: `rev-parse`, `diff --name-status`, `show` and `ls-files`. It also runs `merge-base`, to refuse a base revision that is not an ancestor of `HEAD`. It reads no corpus and parses no document. A deleted document goes into the manifest with its prior version. [HW-OBL-0127](../obligations/0127-a-deletion-is-invisible-where-the-version-that-stood-there-does-not-parse.md) is discharged: where that prior version does not parse, the retention rule skips its instance and names the path.

`ignored` gives the paths that git ignores. `taxonomy audit`, `derived.rs` and the search for a leftover `AGENTS.md` read it, so git decides what it ignores. `tracked::standing` says whether the index lists a path, and which `.gitignore` of the work tree decides it. A pattern of one clone is not an answer there, and a git that refuses is an error. Outside a git repository, the `init` step reads two `.gitignore` files by hand. No other reader of ignore rules exists. `merge_attributes` asks git for the `merge` attribute of each path. `names_merge` asks whether any attributes file names that attribute for a path. Git reads `!merge` and no line as the same answer, so `names_merge` adds a probe file. It fails closed: a probe that did not match is an error and never an answer. `names_merge` is `names_attribute` for `merge`, and `names_attribute` asks the same question for any one attribute. Each of the three gives `None` outside a git work tree, and an error where git refused inside one. `show_prefix` gives the path of the root below the git top level, which `headwater check --change` removes from each manifest path. It gives `None` outside a git work tree and also where git refused, because `check` then reads each path as written. `user_name` gives the `user.name` that git reports for the root, trimmed, which `headwater new` writes as `drafted_by`. It tests for a work tree first, because outside one git still reads the global configuration. It gives `None` outside a work tree, with no name, and where git refused.

The `attributes` module of the vcs crate holds the `.gitattributes` writes of `headwater init --git` that are not merge lines. `append_eol_line` appends `.headwater/** eol=lf` where `names_attribute` finds no line that sets `eol` for the lock, the declaration or the overlay. `root_names` reads one attributes file by hand, for a tree that no git repository answers for.

## Invariants

A change to these crates must keep each of these. A test holds each one that names a test.

- **A document parses to the recorded shape, and a rejected one to the recorded errors** (`accepted_documents_parse_to_the_recorded_shape`, `rejected_documents_report_the_recorded_errors` in `engine/crates/doc/tests/fixtures.rs`).
- **Every document of this repository parses, except the ones a list records** (`the_corpus_parses_except_where_this_records_otherwise`), and that list and the census agree (`the_census_and_the_parsers_exception_list_agree` in `engine/crates/census/tests/fixtures.rs`).
- **The pathological tree walks to the recorded census** (`the_pathological_tree_walks_to_the_recorded_census`). Each rule of the walk has a case in that tree.
- **This repository walks and types** (`this_repository_walks_to_more_than_forty_files_and_types_most_of_them`), **in path order** (`the_census_rows_are_in_path_order`).
- **No recorded fixture is a list of the documents of this repository** (`no_recorded_fixture_lists_the_documents_of_this_repository`, [HW-DR-0154](../decisions/0154-a-list-with-one-row-for-each-document-is-not-stored-where-documents-take-consecutive-numbers.md)).
- **The derived population is computed and never listed.** The producer cases of `engine/crates/census/tests/fixtures.rs`, from `every_producer_output_is_declared_and_every_declared_path_has_a_producer` on, hold it.
- **A declared derived file refuses a text merge** (the eight cases of `engine/crates/census/tests/merge_driver.rs`).
- **The manifest is the one the shell script wrote** (`a_known_add_and_modify_produces_the_hand_written_manifest` and the other unit tests of `engine/crates/vcs/src/lib.rs`). **A probe that did not match is an error** (`a_probe_that_did_not_match_is_an_error_and_never_an_answer`).
- **Five readers stay linear in their input** ([#1968](https://github.com/headwater-ai/headwater/issues/1968)). They are the YAML loader, the sentence reader, the line reader, the edge scope and the audit of a rendered report. The cases of the first four are in `engine/crates/cli/tests/linear_scale.rs`, which [`headwater check`](../interfaces/headwater-check.md#description) governs. The YAML loader reads many front matter keys in linear time (`many_unknown_front_matter_keys_check_in_linear_time`). The sentence reader and the line reader do the same for many sentences in one paragraph and many links on one line (`many_sentences_in_one_paragraph_check_in_linear_time` and `many_links_on_one_line_check_in_linear_time`). The edge scope belongs to [graph build](graph-build.md#invariants) and [checks and cache](checks-and-cache.md#invariants). It finds a repeated triple in constant time (`many_unresolved_relation_targets_check_in_linear_time`). The audit of a rendered report reads many records on one document in linear time (`many_records_on_one_document_are_audited_in_linear_time` in `engine/crates/adapter/tests/fixtures.rs`). A column far into a long line counts from the start of that line (`a_column_past_many_checkpoints_counts_from_the_line_start` in `engine/crates/doc/src/lines.rs`). The YAML loader keeps the first span of each key in a map, so the error for a repeated key names its first occurrence (`keys_that_differ_in_case_are_two_keys_and_a_repeat_names_its_own_first` and `a_key_repeated_three_times_names_the_first_in_both_errors` in `engine/crates/yaml/src/loader.rs`). At release scale, a release record of 200,000 keys is refused inside a time ceiling (`a_release_of_many_keys_is_refused_in_time_and_leaves_nothing` in `engine/crates/cli/tests/publish.rs`).
- **The recorded census of the fixture tree is the assertion.** Record it again with `HEADWATER_BLESS=1` and read the diff.

The parser, the sentence splitter, the census walker and kind resolution are correctness roots ([the check layer](../spec/check-layer.md#the-correctness-roots)). A wrong answer from any one of them causes no error, and [the check layer](../spec/check-layer.md) states what each one owes.
