---
id: HW-IFACE-headwater-new
status: current
status_since: 2026-09-06
summary: "How to scaffold one typed document from the resolved taxonomy without overwriting existing files."
last_verified: 2026-12-16
title: "headwater new"
relations:
  governs:
    - [engine/crates/cli/src/lib.rs, engine/crates/cli/src/main.rs]
    - engine/crates/cli/src/scaffolding.rs
    - engine/crates/scaffold/src/lib.rs
    - .headwater/capture-cost.jsonl
  traces_to:
    - HW-DR-0118
    - HW-DR-0139
---

# headwater new

## Synopsis

    headwater new <kind> --title <text> [--summary <text>] [--relates <relation=identifier>] [--facet <facet=value>] [--shelf <name>] [--directory <path>] [--file-name <name>] [--drafted-by <who>] [--now <date>] [--root <path>]

The command proposes and writes one document whose kind, shelf, facets, sections and identifier come from the resolved taxonomy.

## Description

The command decides the complete artifact before it writes any file. It derives engine-owned fields and accepts a title and declared facet values. It can add relation edges that the taxonomy assigns to a scaffold or an agent.

**`--title` is required, because the engine invents neither a file name nor a name.** Unless the shelf layout or `--file-name` names the file, the file name and the facet in the `name` role both come from the title. `--summary` fills the facet in the `scent` role in the same way. Without `--summary`, that facet carries a prompt for a person to answer. `--now` sets the clock that the two date facets take, on the terms that [the check layer](../spec/check-layer.md#determinism-concretely) fixes for a check. [Authoring and lifecycle](../spec/authoring-and-lifecycle.md#templates-and-scaffolding) states what the command derives and what it leaves to a person.

The command writes `provenance: {warrant: asserted}` into each document, because nobody has accepted the document yet. It also writes `drafted_by` when it can name who drafted the document. The value is `--drafted-by` when the caller gives it. Otherwise, when the root is inside a git work tree, the value is the name that `git config user.name` prints. Outside a work tree, or with no name set, the command writes no `drafted_by` and still exits 0. The report prints `drafted_by —` and the origin of the value, beside the origin of each field. An agent passes its own identifier, because the git default names the person whose checkout the agent runs in. The command writes no other member of the provenance block ([HW-DR-0118](../decisions/0118-headwater-new-records-drafted-by-from-an-override-or-the-git-identity-and-the-asserted-row-recommends-it.md)). A person who accepts the document sets `warrant: accepted` and adds their name in `accepted_by`.

The command writes a heading, with a prompt under it, for each section that the document owes at the values it writes. A section that the kind owes under `sections.require_when` is owed only while its condition holds on those values. The values are the facets that the command writes, the folders that the path binds and the value that the corpus root gives. The command leaves out a section that is not owed yet, and its report names the section and its condition:

    section `Review` — owed while `status` is `accepted`, so this run did not write it

Add the heading when the document reaches that state. `headwater check` then reports `section.required.missing` until the section is there ([HW-DR-0182](../decisions/0182-a-kind-requires-a-section-while-a-facet-holds-a-named-value.md)).

A relation that declares `reciprocal: required` needs one half on each of its two documents. When the new document opens at a state whose role is `initial`, such as `draft`, the command writes nothing into the target document. The target document owes its half only when the new document leaves that state ([HW-DR-0086](../decisions/0086-a-reciprocal-half-is-owed-once-its-writer-leaves-its-initial-state.md)). For each owed half, the report prints one line in this form:

    the far half `<relation>` is owed by <target path> once this document leaves `<state>`, and `headwater check --fix` writes it then

While the new document stays at its initial state, `headwater check` reports no finding for the owed half. When you move the new document to a state whose role is not `initial`, the check reports `relation.reciprocity.missing` on it. Then `headwater check --fix` writes the far half into the target document.

When the new document does not open at an initial state, the command writes the far half into the target document at once. The report then names the path that it wrote.

The command writes no far half of a `reciprocal: symmetric` relation, at any opening state ([HW-DR-0101](../decisions/0101-new-writes-no-far-half-of-a-symmetric-relation-and-no-state-on-a-supersedes-target.md)). A symmetric relation is its own inverse, so the half in the new document states the edge. A far half in a live target would make `lifecycle.dependency.on_initial` report a live document that rests on a draft. The report prints one line in this form:

    the relation is symmetric, so this half states the edge from both ends and <target path> is not edited

The command sets no state on the target of a relation that declares `on_target.set_state`, such as `supersedes`, at any opening state ([HW-DR-0101](../decisions/0101-new-writes-no-far-half-of-a-symmetric-relation-and-no-state-on-a-supersedes-target.md)). When the new document leaves its initial state, `lifecycle.state.not_set_by_edge` reports a live target that is not at the state the relation sets. Then `headwater check --fix` writes the state and its stamp. The report prints one line in this form:

    the relation sets `<state>` on <target path>, and this run does not: `lifecycle.state.not_set_by_edge` reports it once this document has left its initial state, and `headwater check --fix` writes it

Where the kind binds a language regime that holds prose to something, the report states the regime. It also states whether `headwater check` has a mechanical rule for its controlled-language and profile pair, and it names each check of that rule that runs. A check that the regime lists under `exempt` is not named. It states the count of retired terms that regime names, and any construction a voice regime forbids for the kind. It never names a skill or a file outside the corpus. The engine reads no harness layout.

It never overwrites a document, and it never overwrites a claim. A kind whose scheme allocates `reconcile-first` gets one file of the identifier claim store, written before the document and holding the path of the document. That file records what the run minted, so an allocator on another branch reads a value this tree does not yet hold. In a git work tree, the allocator also reads the claim stores of every local branch and every remote-tracking ref, with no network. So it skips a value that a sibling branch committed before that branch merges ([HW-DR-0054](../decisions/0054-the-upper-bound-of-a-reconcile-first-allocator-is-the-corpus-and-a-claim-store.md)). The report names the count of refs it read. It also names the ref that carried the highest claim, when that claim is above every value on the tree. Where it read no ref, the report says that the bound covered this tree only, and why. The command writes the document and appends one capture-cost reading. If the document lands but the reading does not, the command reports the line to append and exits non-zero.

A relation can name a kind that has no identifier scheme. For such a kind, the command refuses and prints two lines to add under `add:` in the overlay. The message names the place that `taxonomy.overlay` in `.headwater/taxonomy.yml` states, which is the path of a file or the block itself ([the two forms of the overlay](../spec/distribution-and-federation.md#consuming)). For a block, the lines are indented to fit there. When the declaration has no `overlay` key, the message names the `overlay:` block to write. The first line declares a `minted-once` scheme with the pattern `{namespace}-<KIND>-{slug}`. The second line is `kinds.<kind>.identifier`. The scheme takes the namespace of the first scheme in the lock that has one. When no scheme has one, the lines show `ACME`, and the message tells you to replace it. The command changes the name and the pattern until they do not clash with a scheme in the lock. When every candidate clashes, the command prints no lines and tells you to declare a scheme yourself. It never writes the overlay.

## Preconditions

The repository must have a readable consumer declaration, resolved taxonomy lock, corpus and configuration. The requested kind must exist in the resolved taxonomy.

The title is required. A supplied relation must declare `created_by: scaffold` or `created_by: agent`, connect permitted kinds and resolve at its target. An anchor target binds through the resolvers that `headwater check` uses, so a `governs` pattern that matches no entry is refused. A `governs` pattern that opens with `{consumer}/` is for the consumers of the corpus, and the verb accepts it. The report says when it matches nothing here ([HW-DR-0210](../decisions/0210-a-governs-pattern-that-opens-with-consumer-is-for-the-consumers-of-the-corpus-and-can-match-nothing-here.md)). A review of the pull request that carries an `agent` edge accepts it ([HW-DR-0104](../decisions/0104-an-agent-writes-governs-traces-to-and-cited-in-through-the-verb-and-the-review-of-its-pull-request-is-the-acceptance.md)). A supplied facet must be required by the kind or bound by the shelf path. It must not be one that a declaration decides, and it must use a permitted value. A facet holds one value, so give `--facet` once for each facet. When `--facet` names one facet twice, the command refuses, names the facet and both values, and writes nothing, not even a claim. It refuses two equal values too. The identifier the run mints must be claimed by no document and by no file of the claim store.

A kind can sit on more than one shelf. For such a kind, `--shelf <name>` is required, because nothing else states which shelf the new document joins. Without it, the command refuses, names `--shelf <name>` and each shelf of the kind, and writes nothing, not even a claim. The shelf that the caller names then decides the folder, the layout, the bound facets and the discriminator. `--directory`, `--file-name` and `--facet` apply to that shelf. For a kind on one shelf, `--shelf` is optional and can name only that shelf. When `--shelf` names a shelf that the kind does not sit on, the command refuses and writes nothing. The refusal names the value and each shelf of the kind.

A shelf whose path puts a glob before a fixed file name, such as `docs/modules/*/README.md`, does not decide the directory. For a kind on such a shelf, `--directory` is required. A shelf such as `docs/specifications/*/*.md` puts a glob before a last segment that is also a glob. That shelf does not decide the directory either, so `--directory` is required there too. Without it, the command refuses, names `--directory <path>`, and writes nothing.

A shelf whose last segment is a glob and whose other segments are literal, such as `docs/standards/**`, names a folder. Without `--directory`, the command writes into that folder. With `--directory`, the command writes into the directory that the caller names. That directory must be the folder of the shelf or a directory under it, compared segment by segment, so `docs/standardsx` is not under `docs/standards`. A segment that a facet binds takes its value first, so `docs/contexts/{context}/contracts/**` with `context=billing` names the folder `docs/contexts/billing/contracts`.

A shelf whose path opens with `{root}` has one folder under each corpus root ([HW-DR-0207](../decisions/0207-a-root-shelf-path-stands-for-each-corpus-root.md)). In a corpus of several roots, `--directory` is required for a kind on such a shelf, whatever the shape of the path. Without it, the command refuses, lists the folder under each root, and writes nothing. The directory that the caller names picks the root, and a directory in none of the folders is refused.

Every directory that the caller names must be relative and must contain no `.`, `..` or empty segment. No segment can hold `*`, `?` or `[`, because the command reads the directory as a literal path and not as a glob. The path that results must match the path of the shelf, and no narrower shelf can claim it. Otherwise the command refuses, names the shelf and its path, and writes nothing, not even a claim. A shelf whose path is one file, such as `docs/INDEX.md`, decides the directory, and the command refuses `--directory` there. Under several corpus roots, `{root}/INDEX.md` is one file for each root, and `--directory` names the root folder of one. That shelf takes its path, and the command refuses when the file is already there.

`--file-name <name>` names the file on a shelf whose last segment is a glob. It replaces the slug of the title as the file name. For example, `--directory docs/proposals/0007-a-proposal --file-name README.md` writes `docs/proposals/0007-a-proposal/README.md`. The name must be one path segment that ends in `.md`. The command refuses an empty name, `.`, `..` and `.md` alone, and a name that holds `/`, `\`, `*`, `?`, `[`, `{` or `}`. The command refuses `--file-name` on a shelf whose path fixes the file name, such as `docs/modules/*/README.md`. It also refuses it on a shelf that declares a `layout`, because the layout decides the file name there. The command never writes over a file: a second run to a path that is already there refuses and writes nothing.

A shelf whose path binds a facet to a folder, such as `docs/contexts/{context}/contracts/**`, takes the folder from `--facet <facet>=<value>` for each bound segment. Without a value for each bound facet, the command refuses, names `--facet <facet>=<value>`, and writes nothing, not even a claim. The value must be a permitted value of the facet and one literal folder name. The command refuses an empty value, `.` and `..`, and a value that holds `/`, `\`, `*`, `?`, `[`, `{` or `}`. The folder supplies the value of the facet, so the document does not state it, whether or not the kind requires the facet ([HW-DR-0139](../decisions/0139-a-bound-facet-takes-its-value-from-its-folder.md)).

A facet that takes its value from the corpus root (`value_from: root`) also gets no line in the document. The root that holds the document gives the value, and a section that a condition over the facet owes is written for that root. The command refuses `--facet` for such a facet, and it names `--directory` as the way to pick the root ([HW-DR-0207](../decisions/0207-a-root-shelf-path-stands-for-each-corpus-root.md)).

A shelf path can bind the facet in the `name` role, such as `docs/design/{title}/**`. Then `--title` and the `--facet` value for that folder must agree. They agree in each of these two cases:

- The two hold the same words in the same order. A word is a run of letters and digits in any script. The command does not compare case, or the other characters between words, so `C guide` agrees with `C++ guide`.
- The `--facet` value is the slug of the title, which is the form of the title that the file name takes.

So `A first one` agrees with `A first one` and with `a-first-one`, and not with `other`. When the two do not agree, the command refuses and writes nothing, not even a claim. The refusal names both values and gives the slug, which agrees with the title. A second document in the same title folder must have a title that agrees with that folder.

The document must be under one of the corpus roots that `corpus.root` or `corpus.roots` declares in `.headwater/taxonomy.yml`. The census reads nothing outside the roots, so no check governs a document there. When the shelf puts the document under no root, the command refuses and writes nothing, and it writes no claim. The refusal names the shelf, its path and every root. To correct it, add the directory to `corpus.roots`, or correct the `path` of the shelf. The command compares a root with the path segment by segment and ignores a `.` segment, so a corpus whose root is `.` holds every shelf.

## Options

| Option | What it does |
|---|---|
| `<kind>` | Selects the document kind. |
| `--title <text>` | Supplies the document title and name facet. |
| `--relates <relation=identifier>` | Adds a repeatable relation that a scaffold or an agent creates. The value is an identifier, or a path or pattern where the relation admits an anchor. |
| `--summary <text>` | Supplies the value of the facet in the `scent` role. |
| `--facet <facet=value>` | Supplies a hand-entered facet value, or the folder of a facet that the shelf path binds. A facet that the corpus root gives is refused. Give it once for each facet. |
| `--shelf <name>` | Names the shelf that the document joins, by its name in the taxonomy. Required for a kind that sits on more than one shelf, and optional for a kind on one shelf. |
| `--directory <path>` | Names the directory where the shelf leaves it open. That is a shelf with a glob before its last segment, a folder under a shelf whose last segment is a glob, or a shelf that stands under several corpus roots. |
| `--file-name <name>` | Names the file, in place of the slug of the title, on a shelf whose last segment is a glob and that declares no `layout`. |
| `--drafted-by <who>` | Writes `<who>` as `drafted_by` under `provenance`, in place of the git identity. The command refuses an empty value and a value with a control character, and writes nothing. |
| `--now <date>` | Sets the document date in `YYYY-MM-DD` form. |
| `--root <path>` | Selects the repository to load. |
| `--no-color` | Force plain text on both streams: bold and dim weight plus glyphs, no escape sequence. The default already senses whether each stream is a terminal, and renders color only there. |
| `--no-banner` | Suppress the masthead: the line naming this binary and its version, that the root help screen alone prints. It is accepted here and does nothing, since only the root screen prints one. |

## Exit status

**0** means that the document and its capture-cost reading were written.

**1** means that the command line, taxonomy, requested values or write failed. A failed run can leave a document when its reading failed to append. A run whose claim could not be made writes nothing at all, because the claim is made before the document.

**1**, and never 101, when standard output or standard error cannot be written, and one sentence on standard error names a failed standard output.

## Environment

The command reads the system date when `--now` is absent. When `--drafted-by` is absent, it runs `git rev-parse --show-prefix` and then `git config --get user.name` against the root. So the git configuration of the caller, and the variables that git reads, decide the value. It reads no other environment variable.

## Files

| Path | How this verb treats it |
|---|---|
| `.headwater/taxonomy.lock` and corpus configuration | Read to derive the artifact. The verb follows each symbolic link on a corpus root, a shelf path and a projection output ([HW-DR-0141](../decisions/0141-a-configured-path-is-judged-by-where-its-symbolic-links-lead-and-one-that-leads-out-of-the-repository-is-refused.md)). A link that leads out of the repository stops the verb with exit 1, and the message names the link. So does a loop of links. |
| Documents and graph indexes | Read to validate identifiers and relations. |
| `.headwater/imports/` | Read where `.headwater/taxonomy.yml` declares an import, for the anchors that an imported snapshot supplies. An `imports` entry that does not read stops the verb with exit 1, and so does an `at` path outside the repository root. |
| the path each `harvests.<name>.at` names | Read where `.headwater/taxonomy.yml` declares a pinned corpus export, for the anchors that export supplies. A `harvests` entry that does not read stops the verb with exit 1, and so does an `at` path outside the repository root. A pin with no digest binds no anchor. An absent file binds no anchor, and neither does a file that fails the pinned digest or is not an export. |
| the lock of the corpus each `harvests.<name>.corpus` names | Read where `.headwater/taxonomy.yml` declares a live entry. A live entry names a corpus in the same repository and one export of that corpus. The path is from the top level of the git work tree. The verb reads `.headwater/taxonomy.lock` of that corpus, and it binds an anchor that one identifier scheme of that lock admits. To find a cycle, it also reads `.headwater/taxonomy.yml` of each corpus that a chain of live entries reaches. It reads no document of that corpus, unless it runs the rules of [`headwater check`](headwater-check.md#files), which read them. An entry that also names `at`, `digest` or `channel` stops the verb with exit 1. So does an entry that names `corpus` or `export` alone. A corpus that does not resolve binds no anchor, and neither does an entry outside a git work tree. |
| The selected document path | Written when it does not already exist. |
| The target document of a scaffold-created relation | Written with the far half of a required relation when the new document does not open at an initial state. Not written while the far half is owed, not written for a symmetric relation, and never written with a state. |
| `.headwater/ids/<scheme>/<identifier>` | Written before the document, for a scheme that allocates `reconcile-first`. It holds the path of the document, and it is never written twice. This verb never modifies it. After a folder move, [`headwater check --fix`](headwater-check.md) re-points it to the new path of its document, which is the one exception that the owner ruled in HW-DR-0054. |
| the claim-store paths of every local branch and every remote-tracking ref | Read, with no network, to raise the bound of a `reconcile-first` allocator. Outside a git work tree, or where git cannot read the refs, not read, and the report says so. |
| `.headwater/capture-cost.jsonl` | Appended with one reading after the document write. Git ignores it in a new repository, and [`headwater init`](headwater-init.md#the-files-that-git-ignores) says how a repository commits it. |
| the overlay: the file or the block that `taxonomy.overlay` names | Never written, and no declaration is taken from it. A refusal for a kind with no identifier scheme names it as the place to edit. |

## See also

[`headwater infer`](headwater-infer.md) reports adoption debt. [`headwater check`](headwater-check.md) checks the document after it lands.
