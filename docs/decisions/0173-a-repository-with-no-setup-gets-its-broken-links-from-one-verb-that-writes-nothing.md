---
id: HW-DR-0173
status: current
status_since: 2026-12-16
summary: "`headwater survey` reports the broken links of any git repository with no setup. It is its own verb and writes nothing. It reads every tracked Markdown file, leaves templates and test files out of its text, exits 0, and differs from `check` in one direction only."
last_verified: 2026-12-26
title: "A repository with no setup gets its broken links from one verb that writes nothing"
provenance:
  warrant: asserted
  agency: agent
  drafted_by: claude-opus-5-5
  activity: measure+draft
  evidence_basis: evidenced
relations:
  governs:
    - engine/crates/cli/src/survey.rs
    - engine/crates/cli/src/survey/links.rs
    - engine/crates/cli/src/survey/records.rs
    - engine/crates/cli/src/survey/statements.rs
  traces_to:
    - HW-IFACE-headwater-survey
    - HW-IFACE-headwater-check
---

# A repository with no setup gets its broken links from one verb that writes nothing

## Context

A stranger who runs `headwater check` in a repository that has never used Headwater gets a refusal, because no lock is there. On 2026-12-14, bare `check` refused in this way on log4brains, opentelemetry-specification and backstage. The adoption path gave a result on cosmos-sdk, but only 48 of its 427 findings were useful (11%). No verb read links without a corpus, so the first command of a stranger gave no true result ([#2395](https://github.com/headwater-ai/headwater/issues/2395)).

A scratch program over the link reader of the engine gave the true findings on all three named repositories, and no false one. The owner ruled on the issue on 2026-12-14. The ruling has four parts. It is a separate verb, named `headwater survey`. It writes nothing. It reads every tracked Markdown file, and then it says what adopting would add. It can leave out templates and fixtures.

`headwater check` still reads links only in the documents that a taxonomy classifies ([#1983](https://github.com/headwater-ai/headwater/issues/1983)).

## Decision

**A separate verb.** `headwater survey` reads the index of the git repository that holds the root, and every tracked `.md`, `.mdx` and `.markdown` file. It reads no lock, no overlay and no taxonomy. A broken setup therefore cannot stop it. [The contract](../interfaces/headwater-survey.md) states the case table that gives each link one verdict, and the text and the JSON of the report.

**It writes nothing.** The last line of the text says so. A test holds each byte of the tree and `git status --porcelain --ignored` the same before and after a run.

**Exit 0 when it ran.** A finding does not fail the run, the same as `check` without `--strict`. The verb has no `--strict`, because `check` is the gate. Reopen this when an adopter asks to gate a repository that has no setup.

**Templates and test files.** The verb reads them, and the default text leaves their findings out with a count. `--all` shows them. The list of directory names is in the contract. On log4brains, 5 of the 6 broken links were in templates and integration tests. They are broken as written, and they are of no use to a reader.

**One direction only.** Survey and `check` call one reader of destinations, fragments, percent escapes and slugs, which is `headwater_doc::address`. Where `check` reports a link as broken, survey can say "not judged". Survey never reports a link as broken where `check` reads the page and passes the link. The one exception is a difference in case on a file system that ignores case. The test `survey_never_reports_a_link_that_check_passes` holds this over one corpus.

**Decision records.** The verb counts the files that look like decision records. It names a record that says another record replaced it, when the replacement does not mention it. Each doubt ends in silence. Over 30 repositories, 16 had records, 9 pairs were found, and both of the 2 claims were true by hand.

**Replacements in both directions, in any Markdown file.** On 2026-12-26 the clause above became wider ([#2778](https://github.com/headwater-ai/headwater/issues/2778)). The verb also names a file that says it replaces a second file, when that second file says nothing of it. It reads both directions in every Markdown file but the templates and test files. It reads only a closed list of wordings and front matter fields that the contract states. The second file says something of it when it holds one of the words that the contract lists. A word counts in any form, in the front matter or in the 40 lines after it. So the verb loses some true claims, and that is accepted, because a false claim is not. In the 12,526 Markdown files of the same 30 repositories, the wider reading adds no claim, and both earlier claims stay. In 3 of those repositories, a new record says that it replaces an old one, and the old one agrees. When the words of the old record were removed from a copy, the verb named each of the 3 pairs. The same words anywhere in a line were wrong in most cases. So a file that is not a decision record has only the strict form. On this repository, whose own check holds both sides, the verb names no pair. On 2026-12-27 the list took four more words ([#2779](https://github.com/headwater-ai/headwater/issues/2779)): `superceded`, `obsolete`, `deprecated` and `succeeded by`. The report on the 30 repositories did not change. The verb now names 2 of those 3 copies, because the third old record says "deprecated" of another subject.

## Consequences

A stranger gets a true result from one command before any setup. On 2026-12-16 the verb gave 1 finding on log4brains, none on opentelemetry-specification, and 1 on backstage. Each one is true. On backstage it took 0.56 s and 75 MB. On 2026-12-26 it took between 0.54 s and 0.56 s and 78 MB in 5 runs, with the statements of each page read. The build without them took between 0.50 s and 0.53 s and 72 MB.

The verb judges the repository as git holds it, and not the built site. A page that a build script copies in gives a finding that is true of the repository and false of the site. The contract states this limit.

The verb does not read the link style that a site declares. When [#1982](https://github.com/headwater-ai/headwater/issues/1982) merges, survey can read it.

Three choices are reversible: no `--strict`, the default list of template and test directories, and a limit of 10 findings in the text.
