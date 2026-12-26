---
id: HW-DR-0190
status: current
status_since: 2026-12-24
summary: "The declarative regime forbids agent_passive, a category that reads the shape of a sentence. Of 50 sampled findings over this repository, 46 had a clean active rewrite."
last_verified: 2026-12-24
title: "A passive whose sentence names the agent is a voice category that reads a shape, and the declarative regime forbids it"
provenance:
  warrant: asserted
  agency: agent
  drafted_by: claude-fable-5-2
  activity: draft
  evidence_basis: evidenced
relations:
  traces_to:
    - HW-DR-0005
    - HW-OBL-0002
    - engine/crates/check/src/voice.rs
---

# A passive whose sentence names the agent is a voice category that reads a shape, and the declarative regime forbids it

## Context

`voice.forbidden_construction` knew three categories: `future_intent`, `change_narration` and `phased_rollout`. Each one is a list of phrases, and none reads a passive verb. [HW-DR-0005](0005-voice-checking-depth.md) rules that a voice category whose remedy is a rewrite stays advisory.

A trial with Vale on 2026-12-23 measured two rules for a passive. A rule for each passive was 86% false in a sample of 50. The usual form of a contract page is "a target that matches no path is refused", and that form names no agent. The second rule read a passive whose sentence names the agent after "by". It had 154 alerts in 99 files, and 46 of 50 sampled alerts had a clean active rewrite.

The owner ruled on 2026-12-23, in session, on [#2632](https://github.com/headwater-ai/headwater/issues/2632): "I agree with the '1 to 3' recommendations related to vale". Item 1 of those recommendations is a native advisory voice category of `headwater check`, and no Vale step.

Those figures are of the Vale rule and of the shelves that the trial chose. The engine reads other text: the body and the `summary` of each document whose kind binds the `declarative` regime. The parser removes each quotation and each code span first. So the engine owed a sample of its own.

## Decision

**The engine knows a fourth category, `agent_passive`, and the `declarative` regime of `headwater/standard` 5.13.0 forbids it.** A finding is a warning with no patch. Its remedy line tells the author to make the agent the subject and to write the verb in the active voice.

**The category is a shape, and it reads these parts in this order.** A finite form of "be" comes first: `am`, `is`, `are`, `was` or `were`. At most one adverb that ends in `-ly` can follow. Then comes a past participle, then `by`, then a word that opens an agent. That word is one of 19 determiners and pronouns, or it starts with a capital letter or with `#`. White space alone separates the parts, so a comma ends the shape.

**The shape leaves these out.**

- A passive with no `by`, which is the usual form of a contract page.
- `by` before a method, such as "by counterexample" and "by changing syntax", because no word of the list opens it.
- 17 participles whose `by` usually names a key, an order or a quantity, such as `sorted`, `followed` and `divided`.
- Each participle in `-ed` that starts with `un`, such as `unchanged`. An irregular participle of the list, such as `understood`, is read.
- An agent that is a code span and nothing else. The parser gives a voice rule no code span, so the word after `by` is not there to read. This is a miss, and a fixture holds it.
- A possessive such as "our", and a name with no capital letter.

**The lists are written by hand for this engine.** The irregular participles start with the 24 that stood between a finite "be" and `by` in the Markdown of this repository on 2026-12-24. The engine takes no list from write-good or from another project, so `NOTICE` gains no line.

**The category gets no `pattern set` line in the text report.** A pattern set is a list of entries, and a shape has none to count. [The contract of the verb](../interfaces/headwater-check.md#preconditions) says so.

**The sample passes the bar.** The engine reported 139 findings of the category over this repository at `4a22f3673`. For that run, an override in the overlay forbade the category. A Python `random.Random(2632).sample` drew 50 of the 139. The list was in the order of path, line, column and message. A hand read found a clean active rewrite for 46 of the 50. The bar of the issue is at most 5 of 50 without one.

The 4 without a clean rewrite fall in two modes. In 2, the sentence is "every declared purpose is served by a concrete kind". The active form is "a concrete kind serves every declared purpose", which reads as one kind for all purposes. In the other 2, `by` names a means. One is "a served copy is reached by a pointer". The other is "the engine is tuned by the text its verbs print". The one who acts is a person that the sentence does not name.

| # | document | line | words | clean active rewrite |
|---|---|---|---|---|
| 1 | `docs/obligations/0123-a-facet-that-applies-to-one-value-of-another-facet-has-nowhere-to-say-so.md` | 67 | `was answered by` | yes |
| 2 | `docs/decisions/0025-q25-where-the-namespace-goes-in-an-identifier-and-who-declares-it.md` | 32 | `is inherited by` | yes |
| 3 | `docs/process/obligations/0173-four-inline-gates-in-the-workflow-decide-an-exit-status-and-no-suite-provokes-one.md` | 46 | `are held by` | yes |
| 4 | `docs/subsystems/checks-and-cache.md` | 232 | `is read by` | yes |
| 5 | `docs/obligations/0106-a-shelf-layout-names-a-file-at-birth-and-no-rule-reads-it.md` | 8 | `is read by` | yes |
| 6 | `docs/decisions/0054-the-upper-bound-of-a-reconcile-first-allocator-is-the-corpus-and-a-claim-store.md` | 59 | `is bootstrapped by` | yes |
| 7 | `docs/decisions/0099-a-namespace-does-not-keep-two-corpora-apart-and-no-rule-compares-identifier-schemes-across-two-locks.md` | 48 | `is superseded by` | yes |
| 8 | `docs/interfaces/headwater-derived.md` | 31 | `are held by` | yes |
| 9 | `docs/probes/a-figure-a-session-adds-to-a-hand-built-page-is-measured-and-never-typed.md` | 40 | `is typed by` | yes |
| 10 | `docs/decisions/0067-the-vendored-package-root-moves-under-headwater-and-the-old-root-is-named-in-a-refusal.md` | 46 | `is discharged by` | yes |
| 11 | `docs/obligations/0278-eight-rulings-and-engine-choices-of-late-november-are-stated-in-contract-prose-and-held-by-no-decision-record.md` | 48 | `is discharged by` | yes |
| 12 | `docs/process/obligations/0225-eight-run-tooling-gaps-from-run-20260929-1205-filed-together.md` | 27 | `are discharged by` | yes |
| 13 | `docs/spec/decisions.md` | 229 | `is read by` | yes |
| 14 | `docs/interfaces/headwater-check.md` | 348 | `is read by` | yes |
| 15 | `docs/decisions/0050-q50-where-the-visual-register-of-the-hand-built-pages-lives.md` | 52 | `is covered by` | yes |
| 16 | `docs/obligations/0185-whether-an-admitted-library-entry-may-require-a-bundle-that-admission-refuses.md` | 33 | `is served by` | no: the active form moves the scope of `every` |
| 17 | `docs/taxonomies/brd-prd/doctrine.md` | 106 | `is served by` | yes |
| 18 | `docs/process/obligations/0225-eight-run-tooling-gaps-from-run-20260929-1205-filed-together.md` | 38 | `is discharged by` | yes |
| 19 | `docs/obligations/0176-a-blessed-fixture-is-read-by-a-sibling-case-that-runs-while-the-write-truncates-it.md` | 22 | `is read by` | yes |
| 20 | `docs/decisions/0175-a-governed-scope-entry-may-name-a-folder-marker-and-a-folder-that-nothing-reaches-is-one-finding-and-one-debt.md` | 46 | `is governed by` | yes |
| 21 | `docs/obligations/0278-eight-rulings-and-engine-choices-of-late-november-are-stated-in-contract-prose-and-held-by-no-decision-record.md` | 46 | `is discharged by` | yes |
| 22 | `docs/spec/distribution-and-federation.md` | 685 | `are governed by` | yes |
| 23 | `docs/taxonomies/decision-record/doctrine.md` | 26 | `is written by` | yes |
| 24 | `docs/decisions/0028-q28-whether-an-evaluation-is-governed-prose.md` | 53 | `was drafted by` | yes |
| 25 | `docs/obligations/0028-a-run-cannot-report-the-corpus-tree-because-nothing-computes.md` | 39 | `is read by` | yes |
| 26 | `docs/spec/distribution-and-federation.md` | 414 | `are written by` | yes |
| 27 | `docs/process/obligations/0224-thirteen-run-tooling-gaps-from-run-20260928-1109-filed-together.md` | 46 | `are discharged by` | yes |
| 28 | `docs/spec/distribution-and-federation.md` | 596 | `is reached by` | no: `by` names a means, and the one who acts is not in the sentence |
| 29 | `docs/decisions/0033-q33-whether-the-command-line-is-derived-and-who-a-flag-belongs-to.md` | 74 | `is read by` | yes |
| 30 | `docs/taxonomies/README.md` | 48 | `is served by` | no: the active form moves the scope of `every` |
| 31 | `docs/decisions/0063-every-required-facet-of-a-generated-document-is-derived-and-the-emitter-composes-the-summary.md` | 94 | `was found by` | yes |
| 32 | `docs/process/decisions/0013-self-hosted-eligibility-in-ci-is-decided-by-the-event-alone-and-a-push-to-any-branch-is-eligible.md` | 21 | `is decided by` | yes |
| 33 | `docs/decisions/0024-q24-readability-and-what-a-sweep-can-be-asked-about.md` | 54 | `is read by` | yes |
| 34 | `docs/obligations/0155-probe-s-fourteen-refusals-have-no-coverage-test-and-three-of-them-are-named-by-no-test-at-all.md` | 11 | `are named by` | yes |
| 35 | `docs/obligations/0124-a-probe-result-is-printed-and-never-committed-so-nothing-regenerates-one.md` | 30 | `is declared by` | yes |
| 36 | `docs/obligations/0128-nothing-holds-a-crate-to-having-a-contract-under-a-root-that-excludes-it.md` | 56 | `was refused by` | yes |
| 37 | `docs/obligations/0155-probe-s-fourteen-refusals-have-no-coverage-test-and-three-of-them-are-named-by-no-test-at-all.md` | 48 | `were named by` | yes |
| 38 | `docs/decisions/0073-a-verification-is-a-kind-and-its-identity-is-minted-rather-than-found-in-the-code-that-cites-it.md` | 42 | `is held by` | yes |
| 39 | `docs/decisions/0027-q27-whether-a-decision-record-is-governed-prose.md` | 48 | `are accepted by` | yes |
| 40 | `docs/decisions/0112-the-additive-campaign-measures-eleven-actions-by-five-layers-in-seven-scenarios.md` | 65 | `is tuned by` | no: `by` names a means, and the one who acts is not in the sentence |
| 41 | `docs/decisions/0025-q25-where-the-namespace-goes-in-an-identifier-and-who-declares-it.md` | 32 | `is minted by` | yes |
| 42 | `docs/decisions/0022-q22-the-integrity-posture-of-a-published-package.md` | 44 | `was caught by` | yes |
| 43 | `docs/spec/distribution-and-federation.md` | 166 | `are read by` | yes |
| 44 | `docs/interfaces/headwater-export.md` | 51 | `was written by` | yes |
| 45 | `docs/process/obligations/0220-no-disk-floor-is-stated-for-a-build-order-run-and-nothing-prunes-the-cargo-pool.md` | 29 | `is discharged by` | yes |
| 46 | `docs/obligations/0071-a-corpus-scoped-check-makes-the-coverage-rule-unreachable.md` | 48 | `is owed by` | yes |
| 47 | `docs/decisions/0012-migration-path-for-an-existing-corpus.md` | 30 | `is governed by` | yes |
| 48 | `docs/decisions/0172-a-pair-of-adoption-debt-follows-a-moved-document-by-an-explicit-move-and-the-report-names-the-move.md` | 27 | `was held by` | yes |
| 49 | `docs/obligations/0234-thirteen-test-gaps-that-the-verifiers-of-run-20261002-1233-left-in-the-recorder-the-probe-tools-and-the-spec-guards.md` | 36 | `is held by` | yes |
| 50 | `docs/process/decisions/0001-orchestration-prose-has-one-owner-per-sentence.md` | 28 | `is selected by` | yes |

**`requirement_prospective` does not forbid the category.** The issue names the check of the declarative regime alone. A requirement states by convention what "shall be" done, with no agent.

## Consequences

The ground of this category is not time. [The Voice section](../spec/authoring-and-lifecycle.md#voice) defines the declarative regime by the present tense and the present state. A passive that names its agent is a preference of the active-voice rule of ASD-STE100. The owner ruled its home, so the regime carries it. An adopter whose declarative kinds bind no controlled language gets the findings too. An adopter that does not want them removes the name from `forbid` with an `override` in the overlay.

An engine before the one that knows the category reads package 5.13.0 and reports nothing for the fourth name. It prints no line about that, because the regime keeps three categories that it knows. `requires_engine` does not move.

**Amended 2026-12-26: `requires_engine` moves in package 5.13.1.** Its floor is engine 0.19.0, the first release that knows the category. An older engine refuses that package at install and names both versions. Package 5.13.0 is never tagged.

This repository gained 139 advisory findings. `--strict` exits 0 with them, and no finding of the category is rewritten in this change.

[HW-OBL-0002](../obligations/0002-declarative-voice-is-called-detectable-at-useful-precision.md) stays open. It concerns the three time categories, and no one of them has a sample of 50 findings to read. This category is the first voice category with such a sample.

The line and the count of a finding in the table are those of `4a22f3673`. A later edit to a document moves them.
