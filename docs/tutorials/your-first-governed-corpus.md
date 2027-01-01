---
id: HW-TUT-your-first-governed-corpus
status: current
status_since: 2026-09-06
summary: "Two decision records, one of which replaces the other, pass a strict check after fourteen steps. The reader learns the twelve words that a finding uses."
last_verified: 2026-12-31
title: "Your first governed corpus"
provenance:
  warrant: asserted
  agency: agent
  drafted_by: claude-opus-5
  activity: measure+draft
  evidence_basis: evidenced
relations:
  traces_to:
    - HW-DR-0016
---

# Your first governed corpus

This tutorial takes an empty directory to a repository that passes `headwater check --strict`. You write two decision records (ADRs), and one replaces the other. The check finds that only one of them says so, and one command repairs that. The tutorial explains each word of the vocabulary where it first needs it. Every step ends in a state that a command reports, so no step asks you to judge the result by eye.

**CI runs every command of the steps below against the release that this page installs, and every output block below is what that run printed.** The dates in the blocks are fixed at 2026-09-09, so that the page does not change each day.

## Before you start

You need four things.

- `git`, and a name and an email address configured in it.
- Linux on x86_64 or ARM, macOS on Apple silicon or Intel, or Windows on x86_64. You do not need a Rust toolchain.
- `curl` and `tar`, to install the engine. On Windows, PowerShell installs it instead.
- About twenty minutes.

Three facts about the blocks below.

- **A block is a command or it is output.** Every step gives the command first and what it printed after. The source cannot mark a command with a prompt, because CI runs each command block of the steps exactly as the page writes it. So read the sentence above a block before you paste it.
- **Your dates differ.** The engine reads a clock, and it puts the date of your run into what it writes. Where a block below shows `2026-09-09`, yours shows the date of your run in UTC. East of UTC early in the day, or west of UTC late in the day, that date is one day off your local date.
- **This page trims long output.** A block that is shorter than the real output says so on the line above it.

Install the engine once. The block below downloads the release archive for Linux on x86_64 and puts the `headwater` binary in `~/.local/bin`. The archive holds a static build, so it needs no particular C library.

```sh
mkdir -p ~/.local/bin
curl -fsSLO https://github.com/headwater-ai/headwater/releases/download/v0.21.2/headwater-v0.21.2-x86_64-unknown-linux-musl.tar.gz
tar -xzf headwater-v0.21.2-x86_64-unknown-linux-musl.tar.gz -C ~/.local/bin headwater
```

On another machine, follow [the install page](https://headwater.tools/install/) in place of the block above. It gives the archive for ARM Linux and for macOS, the PowerShell lines for Windows, and the checksum file of each archive. The blocks in the steps below are POSIX shell commands. On Windows, run them in Git Bash, which Git for Windows installs.

**Check.** `headwater --version` prints a number.

If your shell cannot find `headwater`, run the binary as `~/.local/bin/headwater`, or add `~/.local/bin` to your `PATH` and open a new shell.

This installs version 0.21.2 of the engine. It does not install a **taxonomy**, which is the list of document types and the fields each one needs. Step 3 fetches a published one. If you have a Rust toolchain, `cargo install headwater-cli --locked` is an alternative route, and the README's *Install* section describes it.

## Steps

### Step 1 — Make a repository that nothing describes

```sh
mkdir -p ~/headwater-tutorial/docs/decisions
cd ~/headwater-tutorial
git init
printf '# Store attempts in Postgres\n\nThe queue keeps every delivery attempt in Postgres.\n' > docs/decisions/postgres-note.md
```

**Check.** `ls docs/decisions` prints one line:

```
postgres-note.md
```

A repository with documentation in it, and nothing that says what the documentation is. Every adopter starts here.

### Step 2 — Ask the engine what it can read off the tree

```sh
headwater init
```

```
wrote .headwater/taxonomy.yml
wrote .headwater/overlay.yml
wrote .headwater/.gitignore
  /capture-cost.jsonl

what this read off the tree
  corpus root docs
  package headwater/standard is not under `.headwater/packages/`

what it cannot read off a tree, and asked instead
  the phrases each purpose answers, which decide what a task routes to
  the identifier scheme, and what its prefix discriminates
  which bundles this corpus already follows

Three steps are left:
  1. headwater taxonomy vendor https://github.com/headwater-ai/headwater/releases/download/taxonomy/headwater-standard/v6.0.0/headwater-standard-6.0.0.zip --expect sha256:434e328e12814d012af77c48c4d12492a93fbe319468288d0810ee59489c3a7b
  2. In `.headwater/taxonomy.yml`, add the line `  namespace: ACME` below `corpus:`. Replace ACME with the prefix of your own document numbers, as in ACME-DR-0001
  3. headwater taxonomy resolve
Step 1 downloads the package. With no network, get that zip another way, unpack it outside this repository, and give `vendor` the directory in place of the address
A package directory copied into `.headwater/packages/` takes the place of the `vendor` step. Then write the version it declares over `version: 0.0.0`.
Then answer the questions in .headwater/overlay.yml, and run `headwater infer`.
```

**Check.** `ls .headwater` prints `overlay.yml` and `taxonomy.yml`. It hides the third file, `.gitignore`, which keeps one log out of git, and step 8 says which.

The first heading names what a tree states about itself. The **corpus** is the tree of documents that Headwater checks. Here it is `docs`, because that directory holds the most Markdown. The second heading names three questions that no tree answers. This tutorial leaves them unanswered, and nothing below depends on them.

### Step 3 — Fetch the package into your tree

`headwater taxonomy vendor` is the first of the three steps that step 2 printed. Give it the `https://` location of a published zip and the digest that its publisher printed. It fetches the zip, checks every file against the digest, and installs the result. The command below fetches version 6.0.0 of `headwater/standard` from its release page.

```sh
headwater taxonomy vendor https://github.com/headwater-ai/headwater/releases/download/taxonomy/headwater-standard/v6.0.0/headwater-standard-6.0.0.zip --expect sha256:434e328e12814d012af77c48c4d12492a93fbe319468288d0810ee59489c3a7b
```

Trimmed to the account of what `vendor` fetched and installed.

```
vendored headwater/standard 6.0.0
  from https://github.com/headwater-ai/headwater/releases/download/taxonomy/headwater-standard/v6.0.0/headwater-standard-6.0.0.zip
  43 files, all of them the pinned bytes
  digest sha256:434e328e12814d012af77c48c4d12492a93fbe319468288d0810ee59489c3a7b
  doctrine at .headwater/packages/headwater-standard/doctrine/
  pinned taxonomy.digest in .headwater/taxonomy.yml
```

The last line says that `vendor` wrote the digest you passed into `.headwater/taxonomy.yml`, in place of the commented `# digest:` line that step 2 wrote. It writes it only after the files match it, and only where the file pins no digest yet.

The `from` line is the location that `vendor` fetched. The `digest` line says that the files are the bytes the publisher pinned. `.headwater/packages/headwater-standard` is where `vendor` installed the package in your tree ([HW-DR-0067](../decisions/0067-the-vendored-package-root-moves-under-headwater-and-the-old-root-is-named-in-a-refusal.md)).

**Check.** `ls .headwater/packages/headwater-standard` prints eight lines:

```
assemblies
bundles
conformance.yml
doctrine
migrations
package.yml
release.yml
taxonomy.yml
```

A **package** carries a taxonomy. That is the types of document (**kinds**), their fields (**facets**), the folders they live in (**shelves**) and the rules. `headwater/standard` is the base package, and the taxonomy it declares is deliberately small. Five of the eight entries are not taxonomy at all. `assemblies/` holds the publisher recipes this package ships. `bundles/` holds optional traditions nothing here selects. `doctrine/` holds the prose that explains them to a person. `migrations/` holds the edits that carry a corpus from version 4 of this package to version 6. `release.yml` is the publish record that carries the digest that this fetch checked. Nothing you run in this tutorial reads any of the five.

After the install, `headwater taxonomy vendor` is the one command in this tutorial that uses the network. Your organization can refuse a tool that reaches the network. Then get the zip by a means it allows, such as a mirror or an air-gapped copy. Unpack it, and give `vendor` that directory in place of the location. The digest check is the same for the two forms.

This step pinned two values in `.headwater/taxonomy.yml`: the version that it fetched, `6.0.0`, and the digest. Step 4 shows the two lines, and step 14 reads back what the digest buys.

### Step 4 — Answer what the package cannot know, and resolve

A **lock** is a validated taxonomy or it is nothing, and `headwater taxonomy resolve` writes it. Before it can, you give two answers that no package can know. One is the version of the package that your corpus takes, and one is the namespace of your own documents. A resolve without them refuses, and its message names the answer that is missing.

Open `.headwater/taxonomy.yml`. `headwater init` wrote `version: 0.0.0` as a placeholder, because it had no package to read a number from. Step 3 wrote `version: 6.0.0` over it, and the `digest` line above it. If the `version` line still says `version: 0.0.0`, change it to `version: 6.0.0`.

**Check.** `grep -E 'digest:|version:' .headwater/taxonomy.yml` prints two lines:

```
  digest: sha256:434e328e12814d012af77c48c4d12492a93fbe319468288d0810ee59489c3a7b
  version: 6.0.0
```

In the same file, add the line `  namespace: ACME` below the line `corpus:`. Those two lines then read:

```
corpus:
  namespace: ACME
```

**Check.** `grep -A1 '^corpus:' .headwater/taxonomy.yml` prints those two lines back.

A **namespace** is the prefix of the numbers of your own documents, as `ACME` is in `ACME-DR-0001`, the decision that step 6 writes. A package ships no namespace, because then every corpus that takes it would get the same one. Now resolve.

```sh
headwater taxonomy resolve
```

```
wrote .headwater/taxonomy.lock
  from .headwater/packages/headwater-standard/taxonomy.yml
  from .headwater/overlay.yml
  no lock was there, so there was no adoption block to carry
kinds that a relation admits and that declare no identifier scheme: 1
  kinds.specification
  Nothing here refuses. A document of the kind that writes no `id` can be neither end of an edge, and `headwater check` reports the kind once as `identifier.unusable`. Declare `kinds.<k>.identifier: {scheme: <name>}`, or write an `id` in each document.
```

**Check.** `ls .headwater/taxonomy.lock` prints the path.

An **overlay** is what your repository says on top of the package it takes. `headwater init` wrote yours in `.headwater/overlay.yml`, and it adds nothing yet. The last lines of the output name `specification`, a kind of the package that gives its documents no number. No document here is a `specification`, so you have nothing to do.

The lock is the one file every later command reads. `headwater taxonomy resolve` reads the version and never the digest, so the digest that step 3 wrote does not change this result. It matters starting at step 14. An edit to the package or to the overlay reaches nothing until you resolve again, and that is the trap that catches most newcomers.

### Step 5 — Check a corpus that nobody has typed

One part of the output of a check is the **census**. It lists the files under `docs`, and it says what the engine made of each one.

```sh
headwater check
```

Trimmed. The run prints the census, the graph, the counts, the register and the findings, and these are the lines that matter here. `headwater check --verbose` also prints the scope of each rule and the read set:

```
census
  1 files under the corpus root
        1 untyped

  docs/decisions/postgres-note.md
    untyped: no front matter, so nobody has typed this file. It sits on the
      `decisions` shelf, which types every file `decision`. Type it in place:
      open it with a `---` block that gives `status`, `status_since`, `summary`
      and `last_verified`. `headwater new decision` writes a new file and never
      overwrites this one
```

```
  1 seen, 0 classified, 0 checked, 12 check instances
```

```
  0 findings
```

**Check.** `headwater check --strict > /dev/null 2>&1; echo $?` prints `0`.

**The most important state in the tutorial.** The run is green, and it is green because it checked nothing: one file seen, none classified, none checked. Nothing read the note's links either, because nobody has typed it. A green run over an untyped corpus measures your taxonomy rather than your documents. Read the census before the verdict, on every run, forever.

### Step 6 — Type the document

Delete the note, and let the engine write the document in its place. For a note of three lines that is quicker, and you type a page you want to keep in place, as step 5 printed. [Bring an existing docs tree under Headwater](../how-to/bring-an-existing-docs-tree-under-headwater.md) shows how.

```sh
rm docs/decisions/postgres-note.md
headwater new decision --title "Store attempts in Postgres" --summary "The queue keeps every delivery attempt in Postgres." --drafted-by "Sam Rivera"
```

Trimmed to the first block. The run also prints the relations this document may declare, and a capture-cost reading:

```
wrote docs/decisions/0001-store-attempts-in-postgres.md

what the taxonomy decided
  kind decision on the shelf `decisions`
  identifier ACME-DR-0001 under `decision_id`, allocation reconcile-first
  status — `regimes.lifecycle.standard` opens at `draft`
  status_since — the facet is in the `state_entered` role, and the run's clock is the date
  summary — the facet is in the `scent` role, and `--summary` is the sentence
  last_verified — the facet is in the `freshness` role, and the run's clock is the date
  drafted_by — --drafted-by
  section `Context` — the kind requires it
  section `Decision` — the kind requires it
  section `Consequences` — the kind requires it
```

**Check.** `cat docs/decisions/0001-store-attempts-in-postgres.md` prints this, with your own dates:

```
---
id: ACME-DR-0001
status: draft
status_since: 2026-09-09
summary: "The queue keeps every delivery attempt in Postgres."
last_verified: 2026-09-09
provenance:
  warrant: asserted
  drafted_by: Sam Rivera
---

# Store attempts in Postgres

## Context

TODO write this section.

## Decision

TODO write this section.

## Consequences

TODO write this section.
```

Three words of the vocabulary arrive in that one block, and the verb names each one as it uses it.

A **shelf** is a region of the tree that carries a purpose, and `docs/decisions/**` is the shelf named `decisions`. Placement is the loudest signal a document sends, so a shelf decides first and metadata never contradicts it.

A **kind** is what a document permanently is. The `decisions` shelf holds one kind, so placement alone settled that this file is a `decision`. A kind names the facets a document must declare, the sections it must carry, and the relations it may declare.

A **facet** is a property of one document, written as a field in its front matter. `status`, `status_since`, `summary` and `last_verified` are the four that `decision` requires. A role filled three of them, and a guess filled none. `status` came from the lifecycle regime, and two dates came from the run's clock. `summary` carries no role of its own. `--summary <text>` states it directly, as `--title` states the name. Left unstated, the field carries a prompt for a person to answer.

The `provenance` block states what stands behind the document. The verb writes `warrant: asserted` in it, because nobody has accepted the decision yet. It also writes `drafted_by`, the name you gave `--drafted-by`. Without the option, `headwater new` takes your git `user.name`.

### Step 7 — Check again, and read the difference

```sh
headwater check
```

Trimmed to the two lines that moved:

```
census
  1 files under the corpus root
        1 typed
        1 typed decision
```

```
  1 seen, 1 classified, 1 checked, 36 check instances
```

**Check.** `headwater check 2>/dev/null | grep 'check instances'` prints the second block above.

The corpus did not grow. The count of checks that ran went from 12 to 36, because a typed document is a document that rules can reach. That is the whole trade this system asks for: type a document, and twenty-four more questions become answerable about it.

### Step 8 — Commit the first governed corpus

Git refuses a commit from an author it cannot name. `git config user.name` prints yours. If it prints nothing, run `git config --global user.name "Your Name"` and then `git config --global user.email "you@example.com"` with your own values.

```sh
git add -A
git commit -m "A first governed corpus"
```

**Check.** `git log --oneline` prints one line that ends in `A first governed corpus`. `git ls-files .headwater ':!.headwater/packages'` prints six files. You have met four of them: `.headwater/.gitignore`, `overlay.yml`, `taxonomy.yml` and `taxonomy.lock`. `headwater check` writes the `.gitignore` inside `.headwater/cache/`, and the paragraph below the block introduces the last one. The exclusion leaves out the package that you vendored at step 3. That package is a publisher's artifact and not a file you wrote, and `ls .headwater/packages/headwater-standard` already showed it to you.

```
.headwater/.gitignore
.headwater/cache/.gitignore
.headwater/ids/decision_id/ACME-DR-0001
.headwater/overlay.yml
.headwater/taxonomy.lock
.headwater/taxonomy.yml
```

**The file under `ids/` is the claim on the identifier that `headwater new` minted.** `decision_id` allocates reconcile-first, so the verb reads the tree for the highest value already spent. A tree tells it nothing about the branch somebody else holds. The claim file says the number is taken, and it holds the path of the document that took it. Two branches that mint one number add one path with two different contents, so the merge refuses and names both documents. Commit it with the document, and never write over one.

**One file under `.headwater/` is not in the list, because git ignores it.** `.headwater/capture-cost.jsonl` holds one reading per document that `headwater new` wrote, and it names no person and no agent. The line `/capture-cost.jsonl` that `headwater init` wrote in `.headwater/.gitignore` keeps it out of git. Headwater's own repository commits the log, so that `headwater capture` can trend it. To commit yours, write `!/capture-cost.jsonl` in place of that line. [The contract of `headwater init`](../interfaces/headwater-init.md#the-files-that-git-ignores) states the whole rule.

### Step 9 — Declare an edge between two documents

```sh
headwater new decision --title "Deliver at least once" --relates supersedes=ACME-DR-0001 --summary "Retrying a delivery is safe, so the queue may send one attempt twice."
```

Trimmed to the two blocks that matter:

```
wrote docs/decisions/0002-deliver-at-least-once.md
```

```
the edges it proposed
  supersedes ACME-DR-0001 — `created_by: scaffold`, so a scaffold pays for it
    the far half `superseded_by` is owed by docs/decisions/0001-store-attempts-in-postgres.md once this document leaves `draft`, and `headwater check --fix` writes it then
```

**Check.** `headwater check --strict > /dev/null 2>&1; echo $?` prints `0`.

A **relation** is a typed edge between two documents, and it names its target by identifier rather than by path. A path dies at the first rename and an identifier does not. `supersedes` requires both ends. The new decision is a draft, and nothing may rely on a draft yet, so the verb left the target alone. The far half is owed only once the new decision leaves `draft`.

### Step 10 — Promote the new decision, and read the finding

Open `docs/decisions/0002-deliver-at-least-once.md`. Change `status: draft` to `status: current`. A document states the state it will hold once your change lands, so a decision you propose as settled is `current`.

```sh
headwater check
```

Trimmed to the head of the findings block and to the error:

```
  7 findings
        1 ✗ error
        6 ▲ warn

  docs/decisions/0002-deliver-at-least-once.md:11:7 ✗ error
    relation.reciprocity.missing (OB-REL-1): `ACME-DR-0002` declares
      `supersedes: ACME-DR-0001`, and `supersedes` requires both ends, so
      docs/decisions/0001-store-attempts-in-postgres.md owes `superseded_by`
    fix (mechanical): add `superseded_by: ACME-DR-0002` under `relations:` in
      docs/decisions/0001-store-attempts-in-postgres.md
```

**Check.** `headwater check --strict > /dev/null 2>&1; echo $?` prints `1`.

The new decision is live now, so the far half is owed. One edge has one end.

The six warnings are `scaffold.placeholder.unwritten`. `headwater new` wrote the prompt `TODO write this section.` into the three sections of each decision, and each warning asks you to replace one prompt with your text. A warning does not fail a strict run, so this tutorial leaves the prompts in place. Write those sections before you commit a real decision.

Read the identifier in parentheses. An **obligation** is a claim that this system makes about itself, and the register records whether anything verifies the claim. `OB-REL-1` is the obligation that this rule discharges, and a finding names the one it serves.

Trimmed to the head of the register and to the last line of it. The same run printed both, above the findings:

```
  register
    67 obligations: 67 verified, 0 gap, 0 unverifiable, 0 with no disposition
       20 high, 20 verified
       41 medium, 41 verified
        6 low, 6 verified
```

```
    lifecycle.successor.absent reaches no obligation, so it names none
```

**Check.** `headwater check 2>/dev/null | grep 'obligations:'` prints the `67 obligations:` line of the register block above, and nothing else.

The obligations and their severities come from `headwater/standard`, which declares no gap, so this block reads `0 gap` on every run of yours. The rule on the last line gives a warning for a document that says it was replaced and names no replacement. The package does not name that rule yet, so its warning shows no obligation.

The word `mechanical` on the fix line is the second thing to read. A finding is an error when the repair takes no judgment, or when a value the taxonomy requires is missing or not allowed. A link to a file that is not there is an error too. A finding is advisory when the repair is a rewrite. This one takes no judgment, so the next step is a command rather than an edit.

### Step 11 — Let the engine make the repair

```sh
headwater check --fix
```

Trimmed to the first line. The account of what was written goes to standard error, and the cache accounting follows it there:

```
headwater: fixed docs/decisions/0001-store-attempts-in-postgres.md (1 patch)
```

**Check.** `headwater check --strict > /dev/null 2>&1; echo $?` prints `0`, and `grep -A2 '^relations:' docs/decisions/0001-store-attempts-in-postgres.md` prints:

```
relations:
  superseded_by:
    - ACME-DR-0002
```

`--fix` writes only the repairs that need no judgment, and it leaves every finding whose remedy is a rewrite. Read the diff before you commit it.

### Step 12 — Ask the engine what it knows about one document

```sh
headwater explain ACME-DR-0002
```

```
docs/decisions/0002-deliver-at-least-once.md
  ACME-DR-0002
  kind decision
    shelf `decisions` matched on `docs/decisions/**`
    `decisions` is homogeneous, so placement carries the kind `decision`
  purpose rationale, to explain why a choice was made and what it forecloses
  summary Retrying a delivery is safe, so the queue may send one attempt twice.
  warrant asserted
  state current
  requires the facets status, status_since, summary, last_verified
  requires the sections Context, Decision, Consequences
  may declare supersedes to governed_document, and the other end writes
    superseded_by
  may declare overrides to decision, and the other end writes overridden_by
  may declare governs to code_path
  may declare constrains to decision
  may declare conflicts_with to decision
  may declare traces_to to governed_document, code_path
  to ACME-DR-0001 supersedes — The queue keeps every delivery attempt in
    Postgres. (the target's own summary) [this document governs the reading]
  from docs/decisions/0001-store-attempts-in-postgres.md supersedes — The queue
    keeps every delivery attempt in Postgres. (the target's own summary) [this
    document governs the reading]
```

**Check.** The first line of that output is the path of the document whose identifier you named.

Every word this tutorial taught is on that screen at once. There you read the shelf, the kind, the state, the facets, the sections, the relations and both halves of the edge. The line to ACME-DR-0001 names the relation as this document wrote it, `supersedes`. The line from it names the relation the same way, as it reads from this document, although that document wrote it as `superseded_by`. This is the verb to reach for before you open a file.

### Step 13 — Ask a question in your own words

```sh
headwater route "why do we keep attempts in postgres"
```

```
route "why do we keep attempts in postgres"
  terms why do we keep attempts in postgres
  distinctive why do we keep attempts in postgres
  purpose behavior 3
  purpose rationale 3
  docs/decisions/0001-store-attempts-in-postgres.md — The queue keeps every
    delivery attempt in Postgres. [asserted: nobody accepted this document]
    [draft: replaced by ACME-DR-0002,
    docs/decisions/0002-deliver-at-least-once.md]
    matched attempts in postgres, rank 1 of 1
```

**Check.** The pointer line names `docs/decisions/0001-store-attempts-in-postgres.md`. The line under it names the words of your question that reached that document.

A **purpose** is the reader intent that a kind exists to serve. The base package declares two, `rationale` and `behavior`, and the route scored your question against both before it looked at any prose. That is why the `summary` facet deserves the most care in any document. Routing serves it as the only pointer a reader gets.

The pointer ends in two marks. The first is `[asserted: nobody accepted this document]`, because the decision still states the warrant that `headwater new` wrote. When a person accepts the decision, they change `warrant: asserted` to `warrant: accepted` and add their name in `accepted_by`. Then that mark goes away.

The second mark says that the document is not in force. It gives the status of the document, `draft`, and the document that replaced it. So you know to read `ACME-DR-0002` before you act on this one.

### Step 14 — Ask what you have not wired up

```sh
headwater conformance
```

Trimmed to the levels block:

```
levels
  L0 Pointed at — reached, 2 of 2 rules met
  L1 Classified — reached, 3 of 3 rules met
  L2 Regenerated — not reached, 3 of 4 rules met
    1 gap, 0 of them waived

L1 reached, against headwater/standard 6.0.0
  a level states what this repository wired up. It measures nothing about the
  corpus, no key declares one, and a waiver moves the exit status and never the
  level.
```

**Check.** The last line of the levels block reads `L1 reached, against headwater/standard 6.0.0`.

Your corpus already stands on the first two rungs. `pin.current` is what carried you there. It reads the digest that step 3 pinned against the record that `.headwater/packages/headwater-standard/release.yml` carries, and step 3 gave you both. A package that you copy from a source directory has no digest to pin, because nobody has published it, so it never reaches this rung. One gap remains, and one command closes it:

```sh
headwater generate
headwater conformance
```

**Check.** `headwater conformance 2>/dev/null | grep 'L2'` prints `  L2 Regenerated — reached, 4 of 4 rules met` and, further down, `L2 reached, against headwater/standard 6.0.0`.

`headwater generate` wrote the two projections that were missing, `docs/decisions/README.md` and `.headwater/corpus.json`, and that closed `projections.current`, the last rule L2 asks for. You have reached every rung of this ladder. The climb here took one pin and two commands, not a better decision record.

## The words this teaches

Say each of these twelve words back before you leave. A finding you meet later names two or three of them in one line.

**Corpus.** The tree of documents the engine walks, named by `corpus.root` in `.headwater/taxonomy.yml`. Everything outside it is invisible to every rule.

**Shelf.** A named part of the corpus, in practice a folder or a directory pattern. The shelf decides first what a document is, because placement is the loudest signal a document sends. Metadata never contradicts a shelf.

**Kind.** The type of a document, which is what it permanently is. A kind declares the purpose it serves and the facets a document of it must carry. It also declares the sections the document must contain, and the relations it may declare. `decision` is a kind. `draft decision` is not, because a draft is a state and not a species.

**Facet.** A property of one document, written as a field in its front matter. A facet may carry a role that the engine fills. That is how `status` arrives from the lifecycle regime, and how two dates arrive from the run's clock. The engine refuses a facet that no rule and no projection reads, and calls it unread.

**Overlay.** What your repository declares on top of the package it takes. An overlay adds what a package cannot know: your phrases, your extra kinds. `headwater taxonomy resolve` merges the package and the overlay into one lock, and every later command reads the lock.

**Obligation.** A claim that this system makes about itself, and the register records whether anything verifies the claim. When the package names the rule of a finding, the finding prints the obligation it discharges, in parentheses after the rule name. The register block of every run counts them. An obligation that nothing verifies can be a gap, which names an owner, or unverifiable, which records the reason.

**Package.** A versioned bundle of taxonomy that somebody publishes and you take.

**Namespace.** The prefix of the numbers of your own documents, as `ACME` is in `ACME-DR-0001`. You declare it, because no package can know it.

**Lock.** The resolved taxonomy, and the only file the checks read.

**Census.** The list of every file under the corpus root. It says how many files the engine typed and how many it checked.

**Relation.** A typed edge that names its target by identifier, and that may require both ends.

**Purpose.** The reader intent that a kind exists to serve. A route scores your question against each purpose before it reads any prose.

## Where to go next

**Point the engine at your own repository.** The steps above used a corpus made for the purpose. A tutorial cannot state what you should now see about a tree it has never read. Your own tree is the one that answers whether this is worth adopting. Run `headwater init` in it, fetch the package as step 3 did, answer and resolve as step 4 did, and then run this:

```sh
headwater infer
```

It reports the files that classify as nothing, and the documents that state no summary. Those two lists are the distance between your repository and a corpus. `headwater infer --owner <name> --write` records that distance as declared debt with an expiry, so a strict run passes while the work is outstanding. [Bring an existing docs tree under Headwater](../how-to/bring-an-existing-docs-tree-under-headwater.md) is the guide for the rest. It shows how to declare a shelf for your pages, type each page where it stands, and exclude what is not a document.

**Read `headwater check` next.** [The verb contract](../interfaces/headwater-check.md) states what it reads, what goes to each of its two streams, and each cause of its one non-zero exit.
