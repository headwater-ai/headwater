---
id: HW-DR-0196
status: current
status_since: 2026-12-26
summary: "`headwater/standard` 5.14.0 lists 39 filler words and wordy phrases on the `default` language regime, which no kind binds. 14 name a replacement and are errors. `not_after` exempts a term directly after a named word."
last_verified: 2026-12-26
title: "The standard package ships two lists of retired terms on a regime that no kind binds, and only a total substitution is an error"
provenance:
  warrant: asserted
  agency: agent
  drafted_by: claude-opus-5-6
  activity: measure+draft
  evidence_basis: evidenced
relations:
  constrains:
    - HW-DR-0056
  traces_to:
    - HW-DR-0021
    - HW-DR-0023
  governs:
    - engine/crates/check/src/retired.rs
    - engine/crates/cli/tests/shipped_terms.rs
    - engine/crates/meta/meta-schema.yml
    - taxonomy-source/headwater-standard/taxonomy.yml
---

# The standard package ships two lists of retired terms on a regime that no kind binds, and only a total substitution is an error

## Context

`language.retired_term.used` reports a term that a language regime retires. Until package 5.14.0, `headwater/standard` retired none, so an adopter on the package alone had no list. A trial with the Vale prose linter on 2026-12-23 tuned two lists over the governed shelves of this repository, and a reader examined every alert. The filler list gave 23 alerts, 2 of them false. The wordy list gave 9 alerts, 1 of them false. The owner ruled on 2026-12-23 that the package takes both lists, and [#2633](https://github.com/headwater-ai/headwater/issues/2633) carries the ruling.

Three facts shape the change:

- [HW-DR-0056](0056-a-language-regime-reaches-prose-through-a-kind-so-the-starter-kit-s-doctrine-carries-the-writing-profile.md) rules that no kind of the package or of a bundle binds a language regime.
- An entry with a replacement is an error with a patch, and an entry without one is a warning. The entry decides that, and not the rule.
- The trial excepted "the very" from `very`, and an entry had no member that could say so.

## Decision

**The package declares the 39 terms on `regimes.language.default`, and binds no kind to it.** 11 are filler words and 28 are wordy phrases. An adopter turns the list on with one overlay line for each kind, such as `kinds.decision.language: default`. The doctrine page of the starter kit names that line. Whether a corpus has a default regime that needs no such line stays the question of [HW-OBL-0166](../obligations/0166-spec-2-states-a-corpus-wide-default-language-regime-that-no-rule-of-this-engine-reads.md), and this record does not answer it.

**An entry names a `replacement` only where the substitution keeps the meaning of the sentence.** A replacement makes the finding an error that stops a strict run, and `--fix` writes it with no reader. 14 of the 28 phrases meet that bar:

| phrase | replacement |
|---|---|
| `all of the` | `all the` |
| `due to the fact that` | `because` |
| `because of the fact that` | `because` |
| `at the present time` | `now` |
| `prior to` | `before` |
| `subsequent to` | `after` |
| `in spite of the fact that` | `although` |
| `has the ability to` | `can` |
| `is able to` | `can` |
| `are able to` | `can` |
| `each and every` | `every` |
| `on a regular basis` | `regularly` |
| `in close proximity to` | `near` |
| `take into account` | `consider` |

**The other 14 phrases are warnings, and the reason of each carries the shorter form and says when it is wrong.** The issue gives each of them a replacement. Each has an ordinary sentence of technical prose that the replacement breaks:

| phrase | shorter form | where the shorter form is wrong |
|---|---|---|
| `in order to` | `to` | `the cast that the array needs in order to compile` |
| `in the event that` | `if` | `the field in the event that the hook receives` |
| `at this point in time` | `now` | `the state at this point in time`, of a snapshot |
| `with the exception of` | `except` | `it stops with the exception of the parser` |
| `as a result of` | `because of` | `it is kept as a result of the query` |
| `make use of`, `makes use of` | `use`, `uses` | `to make use of the tool easier` |
| `the majority of`, `a majority of` | `most` | `the majority of the files` gives `most the files` |
| `a number of` | `several` | `it prints a number of bytes` |
| `for the purpose of` | `to` | `for the purpose of testing` gives `to testing` |
| `it is possible to` | `you can` | the reader is not the one who acts |
| `it is necessary to` | `you must` | the reader is not the one who acts |
| `there is no need to` | `you need not` | the reader is not the one who acts |

`in order to` moved on evidence from this corpus. `--fix` wrote `to` at five places. At two of the five, both in [HW-DR-0023](0023-the-engine-lint-floor.md), the result joined the verb before it and had to be written again by hand.

**`not_after` names the words after which a term is not reported.** The meta-schema moves from 0.27.0 to 0.28.0, and the member is an optional list. An occurrence with one of the words directly before it, in any case, is no finding. The rule reads every occurrence in the sentence, so "the very page is very long" is one finding. A sentence that holds an exempt occurrence gets no patch, because the patch finds the term again by itself and can find the exempt one. `very` carries `not_after: [the]`. `language.retired_term.used` moves to edition 8.

**Version 5.14.0 is a minor.** [The taxonomy model](../spec/taxonomy-model.md#the-language-regime-carries-the-terms-that-the-corpus-retired) said that a new entry forces a major version, because checks that passed then fail. An entry on a regime that nothing published binds moves no check of a corpus that binds nothing to it. `headwater taxonomy diff` of 5.14.0 over this repository, as it stood at 5.13.1, reports all six dimensions preserved. The model now states the rule for each case.

## Consequences

**A corpus that already binds a kind to `default` meets new errors on this upgrade.** It is the one corpus for which the minor is not quiet, and the changelog tells it so. `headwater check --fix` writes the 14 replacements.

**An overlay turns one term off with `remove_from`, and only with the whole entry as the package writes it.** A bare term and an entry with no reason are refused.

**This repository binds `ste_house`, so its overlay copies the 39 entries.** The meta-schema admits a reference only at the values of a facet, so no list is shared between two regimes. `engine/crates/cli/tests/shipped_terms.rs` fails when an entry of the package is absent from the copy or differs. The copy gave 32 findings in 23 documents, and all 32 are fixed. The adoption task AD-1 already held one of them, in the taxonomy model, so a report shows 31. None is new adoption debt.

**`requires_engine` does not move here.** Engine 0.19.0 installs the package and then refuses it at `headwater taxonomy resolve`, because it does not know `not_after`. The release commit raises the floor, and 5.14.0 gets no tag before then.

**These terms are not the constructions of [HW-OBL-0138](../obligations/0138-the-rest-of-the-editorial-pass-with-cli-src-main-rs-at-the-head-of-the-distribution.md).** That record keeps the counts of machine-written habits out of `retired_terms`. The 39 terms come from the trial and the ruling on #2633, and from none of those counts.

**A replacement in the list still has a rare second reading.** "Assign a prior to each parameter" writes `prior to` where "prior" is a noun. A directive on the block is the exit for one sentence, and `remove_from` is the exit for a corpus of statistics. A phrase moves to a warning when an adopter shows that its second reading is ordinary.

## Amendment (2026-12-27)

[HW-DR-0203](0203-the-standard-package-reads-the-style-of-prose-and-writes-agent-rule-files-by-default-and-an-overlay-turns-each-one-off.md) turns the list on by default. From version 6.0.0, `governed_document` binds the `default` regime, so the 39 terms read every kind that inherits from it and names no other regime. The title and the decision of this record say that no kind binds the regime, and that is true of 5.14.0 alone. The rule for which entry names a `replacement` stands, and so do the 39 entries and `not_after`. Two consequences move. A new entry on this regime is now a major version. And the floor rises in 6.0.0 and not in a release commit, so 5.14.0 gets no tag at all.

## Amendment (2026-12-30)

The rule skips the words inside a web address and a mail address. So "The rule reads every occurrence in the sentence" does not include an occurrence in an address. The rule also skips the words inside a file path, such as `docs/behaviour.md`. A term that is itself an address or a path is still found, inside a longer one too. So is a term with a separator between two names, such as `docs/old` or `and/or`. `docs/interfaces/headwater-check.md` states each form.
