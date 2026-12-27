---
id: HW-DR-0199
status: current
status_since: 2026-12-26
summary: "`headwater infer --headers` writes front matter into pages that have none, from the text and the name of each file alone. Each line is marked as proposed. No date comes from git, and no command writes `last_verified` or `accepted_by`."
last_verified: 2026-12-26
title: "A command proposes the header of each existing file, from that file alone, and a person accepts each one"
provenance:
  warrant: asserted
  agency: agent
  drafted_by: claude-opus-5-6
  activity: measure+draft
  evidence_basis: evidenced
relations:
  traces_to:
    - HW-DR-0012
    - HW-OBL-0057
    - HW-OBL-0126
    - HW-IFACE-headwater-infer
  governs:
    - engine/crates/scaffold/src/headers.rs
    - engine/crates/cli/src/headers.rs
---

# A command proposes the header of each existing file, from that file alone, and a person accepts each one

## Context

An existing docs tree has pages with no front matter, and each required facet of each page was typing by hand ([#2785](https://github.com/headwater-ai/headwater/issues/2785)). No verb wrote front matter into a page that exists. Much of what a header needs is already in the page. In 15 folders of public repositories, a script counted 435 numbered records with no front matter. Of the 435, 383 have a title and 332 have a status line. 232 have an ISO date line, and 95 have a Summary or an Abstract heading.

The owner ruled on 2026-12-26: "a command proposes the header block of each existing file, only when asked, only from facts the file already shows, every value marked as proposed until a person accepts it".

[HW-OBL-0057](../obligations/0057-a-retrofit-cannot-recover-the-two-dates-or-the-acceptance.md) records what three earlier retrofits of this repository lost. One took `status_since` from the first commit and `last_verified` from the last one, and neither is the fact that the facet asks for. Each of the three wrote one `accepted_by` over many documents in one change.

## Decision

**`headwater infer --headers <folder>` proposes the header, and `--write` puts it in the file.** It is a mode of `infer`, as `--move` is, and it runs alone. Plain `infer` keeps the three outputs that [HW-DR-0012](0012-migration-path-for-an-existing-corpus.md) gives it, and it names this mode in one line. [The contract](../interfaces/headwater-infer.md#a-header-for-each-existing-file) has the table of the sources and of each case that is left out.

**A value comes from the text or the name of that one file, and a doubtful value is left out.** The identifier comes from the number in the file name. The title comes from the first heading, the state from a status line, and the date of the state from a `Date:` line. The summary comes from the first sentence under a `Summary` or an `Abstract` heading. The report names each required value that the file does not show.

**What a retrofit may write into the two dates and into the acceptance:**

- **`status_since`** takes a date that the document itself states for a state that is still open. It never takes a date from git or from the clock. A state that ended gets no date, because its date line is usually the date of the first decision.
- **`last_verified`** gets no value from a command. It is the date on which a person confirmed the document, and no file shows it.
- **`accepted_by`** gets no value from a command, and no option accepts a folder. Each acceptance is the edit of one document by a person who read it.

**The mark is a YAML comment on each proposed line, with `warrant: asserted` below them.** `status: current # proposed, from the status line` is one such line. The comment comes from a fixed set and holds no text of the file. A person reads the value and then removes the comment. The warrant is the half that the engine reads, and `explain` and `route` show it.

Three alternatives were refused:

- **The first commit date and its author.** The issue listed both as facts. The file does not show them, and a shallow clone gives a false date.
- **The first sentence of the page as its summary.** To choose that sentence is a guess about what the page is for.
- **A new verb.** It would add a second first-run command for the same act.

## Consequences

- A page with no header does not fail `headwater check --strict`, and the same page with a header owes each required facet. So a run with `--write` can turn a green strict run red until its last steps are done. The report says so and prints the steps.
- The run leaves `last_verified` missing on each document of a kind that requires it. [HW-OBL-0126](../obligations/0126-every-asserted-document-carries-the-freshness-date-that-spec-3-says-it-cannot.md) holds the conflict between that requirement and the `asserted` warrant, and this record does not settle it.
- No rule reads the comments, so a comment that stays on an accepted document is not reported.
- The run proposes no relation. A file whose status says that another record replaced it is named in the report. On 2026-12-27 the owner closed the question of a proposed relation, which was the second part of [#2785](https://github.com/headwater-ai/headwater/issues/2785). Where one file declares the relation, `headwater check --fix` writes the other half with no mark. So a value that no person accepted would lose its mark. The relation would also reach few pages. In public repositories, a script read 599 numbered pages with no front matter. Only 3 of them can get an `id` and have a status line that is just a link after "Superseded by" or a similar wording. Others name the replacement in more words, such as "in part". The question opens again when an adopter asks for the relation, or when a real folder has five or more pairs that both files state.
- The owner can add git facts later without a change to a file that this command wrote.
