---
id: HW-IFACE-headwater-infer
status: current
status_since: 2026-09-06
summary: "How to record uncovered findings as adoption tasks, propose an overlay fragment for unshelved directories, and propose front matter for existing pages that have none."
last_verified: 2026-08-25
title: "headwater infer"
relations:
  governs:
    - [engine/crates/cli/src/lib.rs, engine/crates/cli/src/main.rs, engine/crates/cli/src/propose.rs, engine/crates/cli/src/moving.rs, engine/crates/cli/src/headers.rs, engine/crates/scaffold/src/headers.rs]
    - .headwater/taxonomy.lock
---

# headwater infer

## Synopsis

    headwater infer [--owner <name>] [--until <date>] [--write] [--now <date>] [--root <path>]
    headwater infer --move <from> <to> [--root <path>]
    headwater infer --headers <folder> [--write] [--root <path>]

A run without `--move` and `--headers` reports findings as document and rule pairs. They are the findings that would fail `headwater check --strict` and that no adoption task accounts for. It also proposes a shelf and a kind for each directory of documents that no shelf claims. It names each file that the proposal leaves untyped.

## Description

Without `--write`, that run prints the proposed payload and changes nothing. With `--write`, it appends new tasks to the authored adoption block in `.headwater/taxonomy.lock`.

It mints identifiers above every declared one, deduplicates pairs by document and rule, and prints what it carried through. A second run with the same inputs proposes no new task.

The payload records only the pairs whose findings would fail `check --strict`. These are the errors, and each finding of any severity that a `posture: blocking` control discharges. An advisory finding stays live in the report, because it fails no strict run, and a pair for it would only hide it ([#1989](https://github.com/headwater-ai/headwater/issues/1989)). Where the run leaves advisory findings out, the command prints their count on one line after the count of pairs. No option changes this. An author can still write an advisory pair into the block by hand. The block accepts a pair of any rule that the engine carries. The path of a pair is the path of its finding. So a pair for `relation.scope.unreached` names the folder of a scope unit, and one pair holds the whole module ([HW-DR-0175](../decisions/0175-a-governed-scope-entry-may-name-a-folder-marker-and-a-folder-that-nothing-reaches-is-one-finding-and-one-debt.md)). The command proposes it only where a control names that rule at `posture: blocking`, because the rule is off where no control names it.

The `adoption` ledger of [`headwater check`](headwater-check.md) names a closed pair whose path is gone, where its rule fails at a path that no task holds. The command prints the same line before the proposal. A new task for that finding has a new owner and a new end date. The line shows that reset before a `--write` makes it.

The statement of each task names the rule and states no count. The statement is authored text that no run rewrites, so a count in it would not move as the debt is worked down. The `adoption` ledger of [`headwater check`](headwater-check.md) gives the live count for each task.

### Moving a pair after a document moves

A pair holds a rule on a path. After `git mv`, the pair at the old path meets no finding and closes. No task holds the finding at the new path, so `check --strict` fails. `headwater infer --move <from> <to>` carries the pair to the new path in the task that holds it ([HW-DR-0172](../decisions/0172-a-pair-of-adoption-debt-follows-a-moved-document-by-an-explicit-move-and-the-report-names-the-move.md)).

- Every pair whose path is `<from>`, in any task, gets the path `<to>`. The task, its `id`, `statement`, `owner` and `until`, the rule and the order of the pairs do not change.
- Where `<to>` is a directory, every pair whose path is under `<from>/` gets the same path under `<to>/`. This is the step after a shelf moves. A pair at `<from>` itself gets `<to>/` and its own file name, as after `git mv <file> <directory>/`.
- The command edits the block as it is written, so a pair in a task that `headwater check` refuses also moves. It runs no check.
- It writes only the `adoption` block. The resolution and its `digest` do not change, because the digest does not cover the block.
- It prints one line for each pair that it moved. The line names the old path, the new path, the rule, the task, the owner and the end date.

The command refuses, and writes nothing, when:

- A file stands at `<from>`. The document did not move, or a new document is in its place, and a pair holds one document.
- Nothing stands at `<to>`, or, for a directory, at the new path of a pair.
- No pair names `<from>`, or no pair is under it.
- A pair of the same rule already names the new path, in any task. One cell would then have two owners.
- A path is absolute, leaves the root, or holds `*`.

`--move` cannot be used with `--write`, `--owner` or `--until`.

### A header for each existing file

`headwater infer --headers <folder>` proposes the front matter of each page in a folder that has none ([HW-DR-0199](../decisions/0199-a-command-proposes-the-header-of-each-existing-file-from-that-file-alone-and-a-person-accepts-each-one.md)). It prints each header and writes nothing. With `--write`, it puts each header at the top of its file. Every value comes from the file itself, and each one carries a mark until a person accepts it. A run with `--headers` reads no finding and proposes no adoption task.

A run proposes a header for a file when all of these are true:

- The file is below the folder and is Markdown.
- A declared shelf claims the file, and the shelf or its `default_kind` gives the kind.
- The file has no front-matter block.
- The file shows one or more of the values below.

A file that has a front-matter block is counted and never changed, so a second run proposes nothing. The run also counts each generated file, each excluded file and each file that the engine cannot read, and it changes none of them. It names each other file that it leaves, with the reason. A file that opens with a `---` or `+++` line that this engine does not read as front matter is one of them.

**A page that is not a document of the kind gets a header too.** The shelf types every page that it claims, and the run reads no meaning. Exclude a `README.md` or a template in `.headwater/taxonomy.yml` before you write.

#### The values and their sources

The run finds each facet by its role in the taxonomy, not by its name. The names in this table are the names in `headwater/standard`.

| Value | Source in the file | Not proposed when |
|---|---|---|
| `id` | The number in the file name, such as `0001-use-git.md`, `adr-010-queues.md` or `12-hosts.md`, written in the form of the identifier scheme of the kind. A letter prefix is `adr`, `dr`, `rfc` or `decision`. | The kind has no scheme. The scheme needs more than a number. The number does not fit the scheme. A second number follows the first, as in a date. Another Markdown file of the same directory has the number, or another file of the run gets the same `id`. A document, a claim file or a claim on a branch of the local repository already has the `id`. |
| `title`, role `name` | The first level-1 heading, without its number. The number must be the one in the file name, with a `:`, `.`, `)` or dash after it, as in `ADR 002: `. | No level-1 heading has text. |
| `status`, role `state` | A `Status:` line above the first section, a heading such as `## Status: Accepted`, or the first line under a heading `Status`. | The first word is not a state that the table of words below gives. Other text of the status region names another state or says that the record ended. A part of the status region is struck through. Two such lines disagree. |
| `status_since`, role `state_entered` | A `Date:` line above the first section or in the `Status` section, whose whole value is one date in the form `YYYY-MM-DD`. | The date has another form, or is not a date of the calendar. Two dates disagree. The run proposes no `status`. The proposed state is terminal, because the date is then usually the date of the first decision. |
| `summary`, role `scent` | The first sentence under a heading `Summary` or `Abstract`. | No such heading has a paragraph directly under it. The run never takes the first sentence of the page. |

The run leaves out a title or a summary that holds a control character. It proposes the state, the date of the state and the summary only where the kind requires them. It leaves out a facet that the folder of the shelf or the corpus root supplies.

**The report shows a character that reorders or breaks a line as visible text** ([#2442](https://github.com/headwater-ai/headwater/issues/2442)). A title or a summary of a page can hold such a character. For example, a right-to-left override is `\u{202e}` in the report, and [HW-DR-0132](../decisions/0132-every-verb-that-prints-a-document-value-writes-it-through-headwater-paint-visible.md) lists the set. The file that `--write` writes keeps the exact value, so this form is in the report only.

A page has one status region, wherever its status lines are. The region is everything above the first section, and the whole of each `Status` section with its heading. A `Status` section ends at the next heading of the same or a higher level. All the text of the region counts, in any form: a sub-heading, a list, a table, a quotation, a footnote, code or HTML. The title of the page and a comment do not count.

A footnote gives no title, status, date or summary. A heading in a footnote opens no section and ends none. But the words of a footnote in the status region count. So `[^1]: Rejected.` below `Status: Accepted[^1]` leaves out the `status`. A footnote is in the region when its own text is there. The position of its marker does not matter.

A word is a run of letters or a run of digits, so `Accepted-2020-03-01` holds the word `accepted`. Where a state has more than one word, all its words must be there in order.

These 16 words say that a record ended: `superseded`, `superceded`, `replaced`, `replacement`, `replacements`, `obsolete`, `obsoleted`, `succeeded`, `deprecated`, `rejected`, `withdrawn`, `abandoned`, `retired`, `reverted`, `cancelled` and `canceled`. The list is closed, the case of a letter does not matter, and the run does not know another word for the same thing. One of these words anywhere in the status region leaves out a `status` that the first word of the status line gives. That first word can itself be one of the 16, as in `Superseded by ADR 5`. Then another of them counts only where it is a different state that the kind permits. The run does not read what the word is about. So a live page that says "the replacement for the old queue" gets no `status`, and a person writes it.

The report quotes the text that is the reason. Where the status line itself is clear, the reason is in the text near the status. The report then says that this text names another state or a replacement, or that a part of it is struck through. It does not say which record replaced the other.

The first word of a status line gives the state:

| First word | State |
|---|---|
| A state that the kind permits, in any case | That state. |
| `accepted`, `approved` | The one permitted state with the role `live`. Where the kind permits no such state or more than one, no state. |
| `proposed` | The initial state of the lifecycle regime of the kind. |
| Any other word, such as `rejected`, `pending` or `partly` | No state. |

The run never proposes a value for any other facet. In particular, it never writes `last_verified`, `accepted_by`, `drafted_by` or `evidence_basis`, a date from git or from the clock, or a relation. Where a status line has the word `superseded` or `replaced`, the report says that the run proposes no relation.

#### The mark, and how a person accepts a value

Each proposed line ends in a YAML comment that names its source:

```yaml
---
id: ACME-DR-0002 # proposed, from the file name
title: "Keep one queue" # proposed, from the first heading
status: current # proposed, from the status line
status_since: 2024-03-04 # proposed, from the date line
provenance:
  warrant: asserted
---
```

The comments come from a fixed set and hold no text of the file. `warrant: asserted` says that nobody accepted the document, and [`headwater explain`](headwater-explain.md) and [`headwater route`](headwater-route.md) show it.

A person accepts one document at a time. Read each value against the file, correct it, and remove its comment. Add the values that the report names as missing. Then write `warrant: accepted` and `accepted_by`. No option accepts a folder, because one acceptance of many documents is not a reading of each one.

**A proposed header owes the sources of its content, and the comments are where it states them.** [Authoring and lifecycle](../spec/authoring-and-lifecycle.md#the-warrant-and-what-each-value-requires) asks for the sources of a document whose warrant is `asserted`. The source of each proposed value is a part of the file itself, and the comment on that line names the part. The provenance block has no member for the sources of an `asserted` document, so the run adds none, and no rule reports their absence. The row for `accepted` asks for no sources, so the comments can go when a person accepts the document.

No rule reads the comments. So a comment that stays on a document with `warrant: accepted` is not reported.

#### What the write does

The run writes every header or none. It opens every file before it changes one, and a file that does not open for writing stops the run with nothing changed. Every byte of the file after the header stays the same. A file whose first line ends in CRLF gets a header with CRLF line ends. A byte-order mark stays the first character of the file.

The report gives the header of each file and what the header leaves for a person. Then it counts the files that it read, the headers, and each required value as proposed out of owed.

**A strict run can pass before the write and fail after it.** A file with no front matter raises no finding that fails `headwater check --strict`. The same file with a header owes each required facet of its kind. The report prints the steps that end the failure. Review the diff, and run `headwater check --fix` for the claim files. Then accept each document, or run `headwater infer --write --owner <name>`.

The command refuses, and writes nothing, when:

- The folder is absolute, leaves the root, does not exist or is a file.
- No shelf claims a file below the folder. Declare a shelf first, as [Bring an existing docs tree under Headwater](../how-to/bring-an-existing-docs-tree-under-headwater.md#declare-a-shelf-and-a-kind-from-the-fragment) shows.
- A file does not open for writing. A folder with more files than the process can hold open is one such case.

`--headers` cannot be used with `--owner`, `--until`, `--move` or `--now`.

### The overlay fragment

The section `what this taxonomy does not explain` prints a candidate overlay fragment from the same read of the tree. Each line of the fragment goes under the `add:` key of the overlay without an edit, and `headwater taxonomy resolve` then accepts it. The text above the fragment names the overlay file, or the `overlay` block of `.headwater/taxonomy.yml` where the declaration holds one. Where the declaration has no `overlay` key, the text names the `overlay:` block to write. For a block, each line is indented to fit there. The verb never writes the fragment. An author reads it, edits it if necessary, and puts it in the overlay.

The grouping rule:

- The fragment reads only the files that no declared shelf claims.
- It groups those files by their parent directory.
- It proposes one shelf and one kind for each directory that holds two or more documents with front matter.

For each such directory, the fragment declares four things:

- A shelf whose path is `<directory>/*.md`, that is homogeneous and that names the kind. The path claims the Markdown files of that directory and no subdirectory.
- A kind that is a `governed_document`. It requires each front-matter key that every document of the group writes, and it permits each key that only some documents write. It requires each heading that every document of the group writes, at any level, outside a block quote and a footnote. A heading that ends in an explicit id, such as `## Setup {#install}`, gives the section `Setup` ([HW-DR-0167](../decisions/0167-a-heading-that-ends-in-an-explicit-id-answers-to-that-id-and-to-the-anchor-it-had-before.md)). A comment in a heading is not part of the section that the heading gives, so `## Steps <!-- note -->` gives the section `Steps`.
- A purpose for the kind. Its intent and its phrase are a first draft, because a tree does not state what a document is for.
- A facet for each front-matter key that the bound taxonomy does not already declare, at `volatility: mutable`.

The kind also has a lifecycle where the bound taxonomy gives one that `headwater taxonomy resolve` accepts for it. With a lifecycle, `headwater check --fix` sets a document at `current` to the state that a relation declares, for example `superseded` when a later document replaces it. There are three cases:

- `governed_document` binds a lifecycle. The proposed kind inherits it, and the fragment writes no `lifecycle` line.
- Another kind that is a `governed_document`, and is not abstract, has the lifecycle `standard`. The fragment writes `lifecycle: standard`.
- Neither is there. The block has a `#` comment that says that the kind has no lifecycle. It also says that `headwater check --fix` then writes the link back and leaves the status of a replaced document as it is.

Each block opens with a `#` comment that names its evidence: the directory, the number of documents, the keys and the headings that it read.

The fragment declares no identifier scheme for a kind that it proposes. A scheme names no document. Only an `id` value in the front matter of a document names it, and the engine does not allocate that value. So after the fragment resolves, a proposed kind that has documents with no `id` gets one `identifier.unusable` finding, which is on the lock and gives their count ([HW-DR-0183](../decisions/0183-a-kind-with-no-identifier-scheme-is-reported-once-at-the-taxonomy.md)). With a scheme, each of those documents gets a finding of its own. An `id` that is a sequence or a mapping names no document either, and that document gets a finding at its own path. So does a document with no `id` whose `relations:` block is lost. Where some documents of a group write no `id` that is one value, a second `#` comment follows the evidence line. It gives the count of those documents, names the rule, and names the run that records them as adoption debt. Where every document of the group writes one `id` value, the block has no comment about `id`. The report line above the fragment gives the same order: put the fragment under `add:`, run `headwater taxonomy resolve`, and then run `headwater infer --write --owner <name>` again. That second run reads the resolved taxonomy, so it records each `identifier.unusable` pair and each other finding that the fragment causes as an adoption task.

The slug rule: the shelf, the kind and the purpose of one directory take one name. The name is the last segment of the directory path, in lowercase. Each character that is not a letter or a digit changes to `_`. Where that name is already declared, or another directory gives the same name, the name is the whole directory path, changed in the same way. Where that name is also taken, the verb adds `_2`, `_3` and so on.

### What the proposal does not explain

After the fragment, the section names each file that stays untyped with the fragment in the overlay, and one reason for each file:

- `no front matter`: the file opens with no front-matter block.
- `alone in its directory`: the file is the only document with front matter in its directory, so it is no evidence of a kind.
- `unreadable`: the engine could not read the file. `census.entry.unread` reports each such file as an error, so the payload holds it, and the section counts these files apart from the others.
- `ambiguous shelf`: two shelves of equal specificity claim the path.
- `discriminator`: a heterogeneous shelf claims the path and its discriminator does not name a kind.
- `abstract kind`: the shelf or the discriminator names an abstract kind.

`headwater taxonomy resolve` refuses two shelves of equal specificity. It also refuses a shelf that names an abstract kind as its kind or in its list of kinds. So a lock that it wrote never gives `ambiguous shelf` or `abstract kind`. The verb keeps both reasons for a lock that it did not write.

Where a declared shelf claims one or more files that have no front matter, the section ends with one line. The line gives their count and names `headwater infer --headers <folder>`.

Where every file classified, the section prints one line that says that there is nothing to propose. Where no directory holds two documents with front matter, the section also says that there is nothing to propose. It then names each unexplained file with its reason.

## Preconditions

The repository must load through its committed taxonomy lock and corpus. On a tree with no `.headwater/` directory, run `headwater init` and `headwater taxonomy resolve` first. The command refuses such a tree with a message that names `headwater init` and then `headwater taxonomy resolve`, in that order. A tree that has `.headwater/` and no lock gets a message that names `headwater taxonomy resolve` alone. The host date must exist unless `--now` supplies one. `--until` cannot be before the evaluation date.

`--write` requires `--owner`, except with `--headers`. The lock's adoption block must be readable if it exists.

## Options

| Option | What it does |
|---|---|
| `--owner <name>` | Names the person or team that owns proposed debt. Required with `--write`, and refused with `--headers`. |
| `--until <date>` | Sets the task expiry date. It defaults to ninety days after the evaluation date. |
| `--write` | Appends proposed tasks to the lock. With `--headers`, writes the proposed headers into the files. |
| `--headers <folder>` | Proposes a header for each page of the folder that has none, and runs nothing else. The folder is relative to the root. |
| `--move <from> <to>` | Changes the path of each pair under `<from>` to `<to>`, in the task that holds it, and runs nothing else. |
| `--now <date>` | Sets the evaluation date in `YYYY-MM-DD` form. |
| `--root <path>` | Selects the repository to load. |
| `--no-color` | Force plain text on both streams: bold and dim weight plus glyphs, no escape sequence. The default already senses whether each stream is a terminal, and renders color only there. |
| `--no-banner` | Suppress the masthead: the line naming this binary and its version, that the root help screen alone prints. It is accepted here and does nothing, since only the root screen prints one. |

## Exit status

**0** means that the report completed. Findings in the report do not change this status.

**1** means that the repository, date, options or adoption block could not be read or written.

**1** also means that `--move` refused, for one of the causes in *Moving a pair after a document moves*. The lock is then unchanged.

**1** also means that `--headers` refused, for one of the causes in *A header for each existing file*. Every file is then unchanged.

**1** also means that the payload this run built did not load. That is a defect in this engine, because the verb escapes every value it writes.

**1**, and never 101, when standard output or standard error cannot be written, and one sentence on standard error names a failed standard output.

## Environment

The command reads the system date when `--now` is absent. It reads no other environment variable.

## Files

| Path | How this verb treats it |
|---|---|
| `.headwater/taxonomy.lock` and corpus | Read to run checks and inspect existing adoption tasks. The fragment reads the front-matter keys and the headings of each file that no shelf claims. |
| `.headwater/imports/` | Read where `.headwater/taxonomy.yml` declares an import, for the anchors that an imported snapshot supplies. An `imports` entry that does not read stops the verb with exit 1, and so does an `at` path outside the repository root. |
| the path each `harvests.<name>.at` names | Read where `.headwater/taxonomy.yml` declares a pinned corpus export, for the anchors that export supplies. A `harvests` entry that does not read stops the verb with exit 1, and so does an `at` path outside the repository root. A pin with no digest binds no anchor. An absent file binds no anchor, and neither does a file that fails the pinned digest or is not an export. |
| the lock of the corpus each `harvests.<name>.corpus` names | Read where `.headwater/taxonomy.yml` declares a live entry. A live entry names a corpus in the same repository and one export of that corpus. The path is from the top level of the git work tree. The verb reads `.headwater/taxonomy.lock` of that corpus, and it binds an anchor that one identifier scheme of that lock admits. To find a cycle, it also reads `.headwater/taxonomy.yml` of each corpus that a chain of live entries reaches. It reads no document of that corpus, unless it runs the rules of [`headwater check`](headwater-check.md#files), which read them. An entry that also names `at`, `digest` or `channel` stops the verb with exit 1. So does an entry that names `corpus` or `export` alone. A corpus that does not resolve binds no anchor, and neither does an entry outside a git work tree. |
| `.headwater/corpora.yml` at the top level of the git work tree | Read by the check run that the verb takes its findings from. The repository file ([HW-DR-0127](../decisions/0127-a-harvests-entry-reads-a-corpus-in-the-same-repository-live-and-every-corpus-in-a-repository-is-checked-for-an-identifier-clash.md)). Its `skip:` list names each corpus that the search for corpora leaves out, by a path from the top level. Its `allow:` list holds each dated exception to `corpus.identifier.clash`. An absent file is an empty file. A file that does not read skips nothing and allows nothing, and `corpus.search.unread` reports it. The verb never writes it. |
| `.headwater/taxonomy.lock` of each other corpus in the git work tree | Read by the check run that the verb takes its findings from. The search asks git for each `.headwater/taxonomy.lock` and each `.headwater/taxonomy.yml` that the index tracks, or that is untracked and not ignored. The verb reads the identifier schemes of each lock and no document of that corpus. A corpus on the skip list is not read. The search does not run where the corpus root is in no git work tree. It also does not run where git ignores the root or the skip list names it. The verb then reads no other lock. |
| `.headwater/taxonomy.lock` | Written only with `--write`, by appending proposed tasks. Never written with `--headers`. |
| the Markdown files of the folder that `--headers` names | Read for the values that they show. With `--write`, each file that gets a header is written, all of them or none. |
| `.headwater/ids/`, and the claim-store paths of every local branch and every remote-tracking ref | Read with `--headers`, with no network, to find an `id` that is already used. Outside a git work tree, or where git cannot read the refs, the refs are not read, and the report says so. |

## See also

[`headwater check`](headwater-check.md) produces the findings. [`headwater taxonomy resolve`](headwater-taxonomy.md) refreshes the lock after source changes.
