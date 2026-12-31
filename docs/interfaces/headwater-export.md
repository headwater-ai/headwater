---
id: HW-IFACE-headwater-export
status: current
status_since: 2026-09-06
summary: "How to emit a taxonomy export profile to a file or standard output with a declared loss census."
last_verified: 2026-08-25
title: "headwater export"
relations:
  governs:
    - [engine/crates/cli/src/lib.rs, engine/crates/cli/src/main.rs]
    - engine/crates/generate/src/export.rs
    - engine/crates/generate/src/lib.rs
    - engine/crates/cli/tests/export.rs
---

# headwater export

## Synopsis

    headwater export [--profile <name>] [--format <target>] [--at <date>] [--check] [--json] [--root <path>]

The command emits declared export profiles, or one selected emitter target to standard output.

## Description

Without `--format`, it writes every declared profile to its taxonomy-declared path. `--check` compares those files without writing. With `--format`, it writes one artifact to standard output, and it reports its projection census and the digest of the artifact to standard error. With `--format json`, that artifact is the graph export, and [The graph export, member by member](#the-graph-export-member-by-member) names each of its members.

The command refuses an ambiguous profile selection or an uncovered emitter loss.

**`export` is its own verb because a consumer outside the repository asks for one format at a time.** The engine ships `json` and `jsonschema`, and each later format waits for a consumer who asks for it ([the register of open obligations](../spec/open-obligations.md#what-waits-on-a-first-adopter)). With no `--profile`, the command writes every declared profile, so a filtered audience is never left out by accident.

**A `jsonschema` export gives a shelf that takes a facet from its folder a definition of its own** ([HW-DR-0139](../decisions/0139-a-bound-facet-takes-its-value-from-its-folder.md)). That definition does not require the facet, because `headwater check` reads the value from the folder. A facet that takes its value from the corpus root leaves the definition of each shelf in the same way. The binding path writes each `{name}` segment as `*`, so an editor reads the path as a glob. A shelf with a folder under each of several corpus roots gets one binding for each path ([HW-DR-0207](../decisions/0207-a-root-shelf-path-stands-for-each-corpus-root.md)). A schema reads front matter alone, so `loss_set` names what it cannot see. `facets.require_when.<kind>.<facet>` is a `require_when` condition that reads a facet that the folder or the corpus root supplies. The schema owes the conditional facet only where the front matter states the value. `facets.bound.<kind>.<facet>` is a folder name or a root identifier outside the value set of the facet, which `headwater check` reports at line 1. `shelves.<shelf>.discriminator` is a heterogeneous shelf that takes its discriminator from the folder.

**`--format` serves a reader who holds no clone.** That reader wants one vocabulary and reads bytes on a pipe. No declared output path is involved, so a target that no taxonomy declared is still reachable. Without the flag, the command writes what the taxonomy declared, to the paths that the taxonomy names, and `--check` has those files to compare against.

**The command prints the digest that a `harvests` pin takes.** The line is `digest sha256:<hex>`, with 64 lowercase hexadecimal digits after the prefix. The text after `digest ` is the exact value of `harvests.<name>.digest` in the taxonomy of a consumer that pins the export. Without `--format`, the report prints the line under the verdict of each declared export that holds the bytes this run derives. Those are the written, the rewritten and the unchanged exports. A second run writes nothing and prints the same digest. With `--format`, the line follows the census on standard error, and it is the digest of the bytes on standard output. On a run that exits 0, it is the last line. A census with an uncovered omission prints the defect sentence after it, and the run exits 1, so do not pin that export. So a publisher who redirects standard output to a file pins that file with this line and computes nothing. [`headwater generate`](headwater-generate.md) prints no digest.

**A run that refuses writes nothing.** Without `--check`, the command finds the verdict of every declared export before its first write. It follows the rule that [`headwater generate`](headwater-generate.md) states, and two of the refusals that rule names can apply to an export:

- an unmarked file at an output path, or something there that the command cannot read
- an output whose marker the census does not read

When one of them applies, the command writes no file, the exports that declare `committed: false` included, and it exits 1. The report lists each export that it did not write with the line `not written, because the run refused before it wrote this file`. Standard error says that the run wrote nothing and that the tree is as it was. The operating system can still refuse a write after an earlier write, because no check before the first write can find that failure.

**This command is the one writer of an export that declares `committed: false`.** Such an export is built at publish time, and the tree does not hold it. Without `--check`, the command writes it like every other declared export. With `--check`, it does not require the file and does not compare a copy that it finds. The report names the path with a line that is not an error. [`headwater generate`](headwater-generate.md) does not write the file.

**`--into <dir>` writes every projection that declares `committed: false` under `<dir>`, at its declared path** ([HW-DR-0154](../decisions/0154-a-list-with-one-row-for-each-document-is-not-stored-where-documents-take-consecutive-numbers.md)). That is each such graph export, the full list of each such shelf index, and each such site navigation. It is also the corpus descriptor, where the repository states that it [does not commit it](headwater-generate.md#a-descriptor-that-is-not-committed). It writes nothing in the tree, and it writes no committed output, because the tree holds that file. So it cannot put the full list of a shelf index over the pointer page that `headwater generate` keeps at the same path. A site build runs it into a directory that git ignores, and reads the lists there. The command makes the directory where it is not there. `--profile` and `--at` reach the graph exports as they do without `--into`. The command refuses `--into` with `--check` and with `--format`.

**`--at` dates an export that declares `committed: false`, and only that declared export.** No gate compares such a file, so a date inside it fails nothing. Its marker states that `headwater export` builds it at publish time and that no gate compares it. A committed export carries no date, because `generate --check` compares it by byte. So when the selected profiles include a committed export, the command refuses `--at` before it writes anything. The refusal names each committed path. Name a target with `--format`, or name with `--profile` a profile whose declared exports all state `committed: false`.

**With `--check`, the command reads the producer identity before it compares the bytes of any declared export.** A declared export was written by an emitter set, in the way every other projection was. So this command and [`headwater generate --check`](headwater-generate.md) make the same read of the corpus descriptor at `.headwater/corpus.json`. When the emitter set it records is not this engine's, a byte difference has two possible causes. A corpus moved, or an emitter moved, and the command cannot tell which. It reports both numbers, it says nothing about a remedy, and it exits non-zero. It says this before the drift sentence, which asserts what a run in that state does not know.

The read is of the descriptor and never of an export, so it holds whether or not the selected profile writes anything. A repository that holds no descriptor at that path records no emitter set, and a descriptor that records none is one an earlier engine wrote. Absence is not disagreement in either case, and the command then behaves as it always did.

**The command does not make that read where the repository states that it does not commit the descriptor** ([HW-DR-0186](../decisions/0186-a-repository-may-state-that-its-corpus-descriptor-is-not-committed.md)). It prints one line that says that it did not compare the emitter set. It exits 0 with the file absent, and with a file that records another emitter set. [`headwater generate`](headwater-generate.md#a-descriptor-that-is-not-committed) states the block that says so.

## Preconditions

The repository must load its taxonomy, corpus and projection declarations. A stream export must select one profile when several are declared. A declared export must have a writable or checkable target path.

## Options

| Option | What it does |
|---|---|
| `--profile <name>` | Selects one declared export profile. |
| `--format json\|jsonschema` | Emits one artifact to standard output in the named format. |
| `--at <date>` | Adds a generation date to a stream artifact, and to a declared export that states `committed: false`. The command refuses it with `--check`, and it refuses a run that selects a committed export. |
| `--check` | Checks declared output files without writing, and first checks the emitter set that the committed corpus descriptor records against this engine's. Where the repository does not commit the descriptor, it makes no such check and says so. |
| `--into <dir>` | Writes every projection that declares `committed: false` in full under `<dir>`, at its declared path, and nothing in the tree. |
| `--json` | Selects JSON output where the command supports a format choice. |
| `--root <path>` | Selects the repository to load. |
| `--no-color` | Force plain text on both streams: bold and dim weight plus glyphs, no escape sequence. The default already senses whether each stream is a terminal, and renders color only there. |
| `--no-banner` | Suppress the masthead: the line naming this binary and its version, that the root help screen alone prints. It is accepted here and does nothing, since only the root screen prints one. |

## Exit status

**0** means that declared outputs match, or that the stream artifact was emitted without an uncovered loss.

**1** means that loading, profile selection, emission or writing failed. It also means that `--at` selected a committed export, that `--check` found drift, or that `--check` found a producer difference. A failed `--check` ends with a closing message on standard error. A producer difference has a message of its own. Any other message claims a difference only for an export that the run compared, and it says so where the run did not read one.

**A refusal writes nothing to standard output, and a run that reported and then failed still wrote its report.** Drift found by `export --check` is the second case, where the regeneration report prints and the run then exits 1. A refusal of the command line, of a profile name or of an emitter target prints nothing there at all. The account of a refusal is one English sentence on standard error, under `--json` and `--format json` alike, which is what [HW-DR-0043](../decisions/0043-q43-whether-a-refusal-under-json-is-a-json-document.md) rules.

**A refusal of this verb names the spelling of the target that the caller typed.** `--json` and `--format json` reach one value, so the two write one artifact byte for byte. A message a person reads is not an artifact. A message that named the other flag would send a reader to a flag nobody typed.

**1**, and never 101, when standard output or standard error cannot be written, and one sentence on standard error names a failed standard output.

## Environment

The command reads no environment variable.

## Files

| Path | How this verb treats it |
|---|---|
| `.headwater/taxonomy.lock`, corpus and projections | Read to build the export. The verb follows each symbolic link on a corpus root, a shelf path and a projection output ([HW-DR-0141](../decisions/0141-a-configured-path-is-judged-by-where-its-symbolic-links-lead-and-one-that-leads-out-of-the-repository-is-refused.md)). A link that leads out of the repository stops the verb with exit 1, and the message names the link. So does a loop of links. |
| `.headwater/imports/` | Read where `.headwater/taxonomy.yml` declares an import, for the anchors that an imported snapshot supplies. An `imports` entry that does not read stops the verb with exit 1, and so does an `at` path outside the repository root. |
| the path each `harvests.<name>.at` names | Read where `.headwater/taxonomy.yml` declares a pinned corpus export, for the anchors that export supplies. A `harvests` entry that does not read stops the verb with exit 1, and so does an `at` path outside the repository root. A pin with no digest binds no anchor. An absent file binds no anchor, and neither does a file that fails the pinned digest or is not an export. |
| the lock of the corpus each `harvests.<name>.corpus` names | Read where `.headwater/taxonomy.yml` declares a live entry. A live entry names a corpus in the same repository and one export of that corpus. The path is from the top level of the git work tree. The verb reads `.headwater/taxonomy.lock` of that corpus, and it binds an anchor that one identifier scheme of that lock admits. To find a cycle, it also reads `.headwater/taxonomy.yml` of each corpus that a chain of live entries reaches. It reads no document of that corpus, unless it runs the rules of [`headwater check`](headwater-check.md#files), which read them. An entry that also names `at`, `digest` or `channel` stops the verb with exit 1. So does an entry that names `corpus` or `export` alone. A corpus that does not resolve binds no anchor, and neither does an entry outside a git work tree. |
| `.headwater/corpus.json` | Read under `--check` for the emitter set it records, before any declared export is compared, unless `descriptor.committed` is `false`. This verb never writes it in the tree. With that value, `--into` writes it under the directory. |
| the git repository that holds the corpus root | Asked with `--format`, and for an export that declares `committed: false`, for the commit that `source.commit` states. The verb asks for the commit at `HEAD`, whether git ignores the corpus root, and whether the work tree has a change under it. It writes nothing there. Where `git` is absent or the root is in no work tree, the export states `source.commit_absent` and the verb does not fail. |
| Declared export paths | Written without `--format` and `--check`, and an export that declares `committed: false` too. Under `--at`, only an export that declares `committed: false` is written, and it states the date. Under `--check`, an export that declares `committed: false` is not read. Under `--into`, nothing in the tree is written. |
| The directory that `--into` names | Made where it is not there. Each projection that declares `committed: false` is written under it at its declared path, over a file of this engine's that is there. |
| Standard output | Receives a stream artifact with `--format`. Without `--format`, receives the report, which prints `digest sha256:<hex>` under the verdict of each declared export that the run wrote, rewrote or found unchanged. |
| Standard error | Receives the stream projection census with `--format`, and then the line `digest sha256:<hex>` of the bytes on standard output. That value is the form `harvests.<name>.digest` takes. |

### The graph export, member by member

`headwater export --format json` writes the graph export as one JSON object to standard output. The tree holds no copy of it. This table names every member that the object can hold, and a test holds the table to what the engine writes. A path uses `.` between a key and its parent, and `[]` for each element of an array. The table describes the `json` target.

| Member | When it is present | What it means |
|---|---|---|
| `headwater:generated` | Always | The marker that says an engine wrote this artifact. |
| `version` | Always | The version of this format, as `Major.Minor`. Read this member. [Raising the version](#raising-the-version) says when it moves. |
| `export_version` | Always | The same value as `version`, under its earlier name. |
| `profile` | Always | The export profile that this artifact is. |
| `profile.name` | Always | The name of the profile. |
| `profile.target` | Always | The emitter target, which is `json` here. |
| `profile.filtered` | Always | `true` when the profile declares a filter. A reader of a filtered artifact does not take an absence as a fact about the corpus. |
| `profile.tombstone` | When `profile.filtered` is `true` | The tombstone grain that the profile declares: `counted` or `sealed`. |
| `profile.generated_at` | With `--at` only | The date that `--at` supplied. The engine never reads a clock for it. |
| `loss_set` | Always | One element for each loss that the target declares. The `json` target carries the graph with no loss, so this array is empty. |
| `loss_set[].class` | In each loss | What the loss is about: `node`, `edge` or `attribute`. |
| `loss_set[].name` | In each loss | The name of what the target drops. |
| `loss_set[].reason` | In each loss | The declared reason for the loss. |
| `census` | Always | The projection census, which compares what the artifact carries with what the corpus holds. |
| `census.accounted for` | Always | One element for each group of omitted items that a declared reason covers. The key contains a space. |
| `census.accounted for[].class` | In each element | `node`, `edge` or `attribute`. |
| `census.accounted for[].name` | In each element | The name of the omitted group. |
| `census.accounted for[].count` | In each element | How many items the reason covers, as a number. |
| `census.accounted for[].reason` | In each element | The reason that covers the omission, for example the filter rule that withheld a document. |
| `census.unaccounted for` | Always | One element for each omitted item that no declared reason covers. The key contains a space. An element is a defect in the emitter, and the command then exits 1. |
| `census.unaccounted for[].class` | In each element | `node`, `edge` or `attribute`. |
| `census.unaccounted for[].name` | In each element | The name of the omitted item. |
| `census.unaccounted for[].at` | In each element | Where the omitted item is. |
| `identifier_schemes` | Always, from `1.4` | One element for each identifier scheme of the corpus, sorted by name. Every scheme is here under every profile and both grains, also a scheme whose documents the profile withholds. A scheme says what the corpus can mint, and a reader compares it with its own schemes. A corpus with no scheme writes an empty list. |
| `identifier_schemes[].name` | In each element | The name of the scheme, as the lock declares it. |
| `identifier_schemes[].pattern` | In each element | The pattern of the scheme, as the lock declares it, with the `{namespace}` placeholder not filled. |
| `identifier_schemes[].namespace` | In each element | The namespace of the scheme. A reader with an engine builds its template from `pattern` and `namespace`, and that template is the one the lock gives. |
| `identifier_schemes[].spells` | In each element | The pattern with the namespace written in, for a reader with no engine. |
| `source` | Always, from `1.4` | The state of the corpus that the export was taken at. It holds exactly one of `lock` and `lock_absent`, and exactly one of `commit` and `commit_absent`. A reader never infers an absence from a missing member. |
| `source.lock` | When a lock file holds the taxonomy | The digest of the bytes of `.headwater/taxonomy.lock`, as `sha256:<hex>`. A reader with no engine checks it with `sha256sum`. |
| `source.lock_absent` | When no lock file holds the taxonomy | The sentence that says why. This verb always reads a lock file, so it never writes this member. A caller of the engine library that derives an export from no lock file writes it. |
| `source.commit` | With `--format`, and for an export that declares `committed: false`, when git holds the corpus root at one commit | The full hash of the commit. The verb writes it only where the work tree has no change under the corpus root, counting an untracked file that git does not ignore. |
| `source.commit_absent` | In every other case | The sentence that says why the export names no commit. There are four cases. The corpus root is in no git work tree, or git ignores it. The repository has no commit. The work tree has a change under the corpus root. The export is a committed file. A committed file cannot name the commit that holds it, and `--check` compares it byte for byte. |
| `tombstones` | When the profile is filtered and its grain is `counted` | One element for each filter rule that withheld at least one document. |
| `tombstones[].rule` | In each element | The filter rule. |
| `tombstones[].documents` | In each element | How many documents the rule withheld, as a number. |
| `tombstones[].identifiers` | In each element, from `1.3` | The `sha256:<hex>` digest of the identifier of each document that the rule withheld, sorted, with no duplicates. A withheld document with no identifier is counted in `documents` and is not listed. A tier that already holds an identifier can test it against this list, and a tier that holds none learns only the count ([HW-DR-0100](../decisions/0100-a-counted-tombstone-lists-a-digest-of-each-withheld-identifier-and-a-sealed-one-lists-nothing.md)). |
| `graph` | Always | The property graph. |
| `graph.documents` | Always | One element for each document that the profile carries. |
| `graph.documents[].path` | Always | The path of the document from the repository root. |
| `graph.documents[].kind` | Always | The kind of the document. |
| `graph.documents[].id` | When the document has an identifier | The identifier of the document. |
| `graph.documents[].warrant` | When the document has a warrant | The warrant, repeated here for a reader that reads no taxonomy. |
| `graph.documents[].facets` | Always | The facets as the document wrote them. Where the document does not state a facet, its folder ([HW-DR-0139](../decisions/0139-a-bound-facet-takes-its-value-from-its-folder.md)) or its corpus root ([HW-DR-0207](../decisions/0207-a-root-shelf-path-stands-for-each-corpus-root.md)) can supply the value. The keys come from the corpus, so this table does not name them. |
| `graph.anchors` | Always | One element for each anchor, such as a code path that a document governs. |
| `graph.anchors[].anchor_kind` | Always | The anchor kind. |
| `graph.anchors[].id` | Always | The normalized identity of the anchor. For an anchor that holds more than one pattern, it is a key and not a path. |
| `graph.anchors[].resolver` | Always | The resolver that bound the anchor. |
| `graph.anchors[].patterns` | When the anchor holds more than one pattern | The sorted, normalized patterns. Read this member for the files of a list anchor, and do not decode `id`. |
| `graph.anchors[].excluded_by` | When a corpus exclusion claims a single literal pattern | The exclusion pattern that claims the anchor. |
| `graph.edges` | Always | One element for each edge that the profile carries. |
| `graph.edges[].source` | Always | The path of the source document. |
| `graph.edges[].relation` | Always | The relation that the edge resolved to. |
| `graph.edges[].written_as` | Always | The relation name as the author wrote it. It can be the inverse of `relation`. |
| `graph.edges[].target` | Always | The target of the edge. The members it holds depend on `bound`. |
| `graph.edges[].target.bound` | Always | `document`, `anchor`, `withheld` or `nothing`. [What bound selects](#what-bound-selects) gives the members of each value. |
| `graph.edges[].target.id` | When `bound` is `document` or `anchor` | The identifier of the document, or the identity of the anchor. |
| `graph.edges[].target.path` | When `bound` is `document` | The path of the target document. |
| `graph.edges[].target.kind` | When `bound` is `document` | The kind of the target document. |
| `graph.edges[].target.anchor_kind` | When `bound` is `anchor` or `withheld` | The anchor kind. |
| `graph.edges[].target.resolver` | When `bound` is `anchor` | The resolver that bound the anchor. |
| `graph.edges[].target.patterns` | When `bound` is `anchor` and the anchor holds more than one pattern | The sorted, normalized patterns, as on the anchor. |
| `graph.edges[].target.rule` | When `bound` is `withheld` | The export profile whose filter withheld the target. |
| `graph.edges[].target.reason` | When `bound` is `nothing` | Why nothing bound the target, as one English sentence. Do not parse it. |
| `graph.edges[].attributes` | When the edge has instance attributes | The attributes as the author wrote them. The keys come from the corpus, so this table does not name them. |

#### What bound selects

| `bound` | Members of `target` | What it means |
|---|---|---|
| `document` | `id`, `path`, `kind` | A typed document is the target. |
| `anchor` | `anchor_kind`, `id`, `resolver`, and `patterns` for more than one pattern | An anchor is the target. |
| `withheld` | `anchor_kind`, `rule` | The source withheld the target under a declared export filter. This is not a defect. |
| `nothing` | `reason` | Nothing bound the target. The edge travels, so that a reader does not conclude that every relation resolved. |

### Raising the version

The current version is `1.4`. `version` and `export_version` carry this one value, from one constant in the engine. Read `version`. `export_version` stays because its removal is a major change, and that change costs every reader more than the duplicate costs.

These rules decide how a change to the members moves the version. This section is the one statement of them.

- **A member added moves the minor.** A member that the export writes in more cases than before also moves the minor, because a reader already handles it when it is present.
- **A member removed or renamed moves the major.** A change to the type or the meaning of a member also moves the major. So does a member that becomes conditional where it was always present, because a reader that relied on it then fails.
- **A reader that meets a major above the one it understands stops with a message.** A reader that meets a different minor warns and continues.

The history: `1.0` to `1.1` added `version` ([#343](https://github.com/headwater-ai/headwater/issues/343)). `1.1` to `1.2` added `patterns` to a list anchor and to an edge onto one ([#1247](https://github.com/headwater-ai/headwater/issues/1247)). `1.2` to `1.3` added `identifiers` to each `counted` tombstone ([#1309](https://github.com/headwater-ai/headwater/issues/1309)). `1.3` to `1.4` added `identifier_schemes` and `source` ([#2221](https://github.com/headwater-ai/headwater/issues/2221)).

**An export below `1.4` states no identifier schemes, and a tier that pins one gets an error.** [`headwater check`](headwater-check.md) reports the pin as `harvest.pin.schemes_unstated`, because nothing compared its schemes with those of the tier. The remedy is an export of the source from an engine that writes `1.4`, and a pin of the new digest. `source.commit` changes the digest of a stream export at each commit of the source, and it changes no committed export.

## See also

[Use the JSON Schema export in your editor and CI](../how-to/use-the-json-schema-export-in-your-editor-and-ci.md) cuts a `jsonschema` export into one schema for each kind. [`headwater generate`](headwater-generate.md) writes native projections. [`headwater taxonomy publish`](headwater-taxonomy.md) creates a package artifact. [Distribution and federation](../spec/distribution-and-federation.md#what-leaves-a-corpus) states the export rules that this command implements.
