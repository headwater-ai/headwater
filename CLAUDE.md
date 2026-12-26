# Headwater authoring conventions

This file holds only what every agent in this repository must obey, because every agent pays for it on every dispatch ([HW-PD-0001](docs/process/decisions/0001-orchestration-prose-has-one-owner-per-sentence.md)). How each rule is enforced lives in [DEVELOPING.md](DEVELOPING.md) under *What holds this repository*.

## Work in a worktree

Call `EnterWorktree` at the start of every session in this repository, before reading or editing a file, unless the user has already put the session in a worktree another way. Two sessions editing the checkout the harness runs from collide, and a worktree keeps a change isolated until it is ready to commit.

## The name is Headwater

**Headwater** is the name of the system, not a working name (decided 2026-08-10, [Q10](docs/spec/decisions.md#q10--naming)). Capitalize it in prose, including compounds: Headwater's, Headwater-specific, Headwater-native.

Write it as `headwater` in lower case only when it is an identifier: the CLI verb (`headwater check`), package names (`acme/headwater-taxonomy`), the `.headwater/` directory, the `headwater:` annotation prefix, and the `https://w3id.org/headwater/` namespace. Do not capitalize inside code spans or fenced code. Documents under `docs/reviews/` are point-in-time records and stay as written.

## No arbitrary line breaks in Markdown

Do not hard-wrap Markdown source. Write each paragraph, list item, and blockquote paragraph as one logical line. Never break a line for length, and remove such breaks when you edit a file that has them.

Line breaks are structural only: blank lines between blocks, one line per list item or table row, fenced/indented code kept verbatim. A deliberate hard break (rare) is a trailing backslash.

## American spelling

Use American English spelling everywhere: organization, artifact, behavior, customize, judgment, license, catalog. This is the ruling that ASD-STE100 rule 1.14 requires (decided 2026-08-10); do not reintroduce British forms. Documents under `docs/reviews/` are point-in-time records and stay as written.

## Avoid stock AI phrasing

Do not use the stock metaphors and intensifiers that AI-assisted prose overuses: "load-bearing", "first-class (citizen)", "battle-tested", "north star", "delve", "seamless", "holistic", "deep dive", "leverage" as a verb, "robust" as filler. Name the concrete thing the metaphor points at instead: who depends on it, what breaks without it, what it enforces. The list a check reads is `retired_terms` in `.headwater/overlay.yml`, and this paragraph is the statement of why. Add a term in both places, with the reason in the overlay. The filler words and wordy phrases that the same list retires, such as "very" and "prior to", are declared in the standard package, at `regimes.language.default.retired_terms` of `taxonomy-source/headwater-standard/taxonomy.yml`, and the overlay copies them.

Exception: documents under `docs/reviews/` are point-in-time review records and stay as written.

## What a check does with these rules

Every rule above is a check that `headwater check` runs, declared in this repository's taxonomy, and no second copy of any rule lives in a script. A rule is an error when its remedy is mechanical and total (a contraction, a British spelling, a hard-wrapped block, a retired term naming its replacement) or a declared value is absent or refused (a required facet). A rule is advisory when the remedy is a rewrite: a sentence past 25 words, a semicolon, a stock metaphor, and every voice category. `.githooks/pre-commit` runs `headwater check --strict`, which fails on an error and reports everything else, and CI runs it on every pull request. The gate prints these three until a clone sets them:

    git config core.hooksPath .githooks
    git config merge.headwater-regenerate.name "regenerate a derived artifact"
    git config merge.headwater-regenerate.driver ".githooks/merge-regenerate %O %A %B %P"

`.gitattributes` commits `-merge` for each derived fold, so a clone without these lines still conflicts on one. `.githooks/select-merge-driver` selects the driver in the clone's own `info/attributes` once the two `git config` lines are set, and the hooks run it on checkout, merge and commit. The driver line never goes in `.gitattributes`, because git reads a driver that no config defines as a text merge.

`headwater check --fix` writes the corrections the engine can derive without judgment and prints what it wrote on standard error. It leaves every finding whose remedy is a rewrite, and it refuses a file rather than half-writing one. Read the diff before you commit it.

The hook needs a built engine and fails open with one printed line when there is none. Build it with `cargo build --profile dev-release -p headwater-cli --manifest-path engine/Cargo.toml --locked`, never `--release` for a checked commit. Run `headwater check` yourself to read the advisory findings, which the hook does not print.

One harness hook you will meet: `headwater hook write` refuses a raw `Write` of a document under `docs/` that does not exist yet and names `headwater new`; an edit to an existing document passes.

**Two escape hatches.** A directive on the offending block marks a deliberate exception, with the reason in the source where a reader will find it:

    …the term the cited authors use. <!-- headwater allow=language.retired_term.used scope=block until=2027-12-31 reason=false_positive note=quoting Star and Griesemer -->

`reason` is `false_positive` where the rule is wrong and `accepted_deviation` where the rule is right and the text stands anyway. `scope` is `file`, `block` or `sentence`. `until` is required, so no exception is permanent. The second hatch is for debt: `headwater infer --owner <name> --write` records `(document, rule)` pairs under a task in the `adoption` block of `.headwater/taxonomy.lock`, and a pending finding does not fail a strict run.

**Writing governed prose.** Invoke the `ste-editor` skill before you rewrite a document under `docs/spec/`, `docs/subsystems/`, `docs/decisions/`, `docs/evaluations/`, `docs/obligations/`, `docs/interfaces/`, `docs/requirements/`, `docs/acceptance-criteria/`, `docs/tutorials/`, `docs/how-to/` or any shelf under `docs/process/`, and run `headwater check`. The skill carries the rules that no check reads.

## The skills, and when each one loads

Nothing makes a skill load ([AI integration](docs/spec/ai-integration.md#how-a-skill-reaches-an-agent-and-what-nothing-does)). This table is the one mechanism stronger than a description.

| skill | invoke it before |
|---|---|
| `headwater-orient` | you search `docs/` or open a specification part to find out what this repository already says |
| `headwater-authoring` | you add or revise any document under `docs/`, and whenever `headwater new` refuses |
| `headwater-taxonomy` | you touch `.headwater/packages/`, `docs/taxonomies/` or `.headwater/overlay.yml` |
| `ste-editor` | you rewrite prose under the governed shelves above |
| `headwater-engine` | the first cargo or CLI command of a session, and whenever a build fails on the toolchain |
| `repo-cleanup` | you retire a worktree, or a local or remote branch that a merged change left behind |
| `headwater-sweep` | you are asked to read a slice of the corpus for what no check can see |
| `hw-corpus` | you use a `headwater-` skill or agent on this corpus |

`hw-verification-bar` loads only from the build-order agents that name it. `hw-run-policy` loads from those agents and from `.claude/commands/next-run.md`, which loads it at the start of every session of the parent. The first two above are ordered: orientation finds the document, and authoring writes one. `headwater explain` answers from the graph the engine already built, so open a specification part only after it has named the right one.

`.claude/agents/headwater-maintainer.md` reports what a change touched, what is now stale, and what the corpus is owed; it proposes and never accepts. `.claude/agents/headwater-product-owner.md` reads the whole board, owns its structure and never its scope, and `/product-owner` runs it standalone. **The value rule both serve:** work must stand on one of four grounds: an outside reader, correctness, efficiency or documentation. `.claude/commands/next-run.md` states it once, and every other file cites it rather than restating it.

## Filing an issue

`.github/ISSUE_TEMPLATE/issue.md` is the shape, and it is the only copy of it. Anything filing through `gh` reads that file first and follows it by hand. **An issue opens with an `## ELI5` section**: two to five sentences of plain language for a reader who has never opened this repository, with no spec numbers, rule identifiers, verb or crate names. It is written last and read first. Nothing checks this, so the template and this paragraph are the whole mechanism.

## The identifier claim store

`headwater new` claims each identifier it mints as one file under `.headwater/ids/<scheme>/<identifier>`, so two branches that claim one value get an `add/add` conflict ([HW-DR-0054](docs/decisions/0054-the-upper-bound-of-a-reconcile-first-allocator-is-the-corpus-and-a-claim-store.md)). Three things bind a change: **a claim file is never empty**, **`.gitattributes` sets no `merge` attribute on `.headwater/ids/**`**, and **a mint never overwrites**: only `check --fix` re-points a claim, after a folder move. `headwater new` reads remote-tracking refs too, so fetch first.
