---
id: HW-DR-0201
status: current
status_since: 2026-12-26
summary: "`exempt` on a language regime turns off one of four checks by name: `sentence_length`, `semicolon`, `contraction` or `spelling`. An absent member exempts nothing. A retired term is not in the set, because removing its entry turns it off."
last_verified: 2026-12-26
title: "A language regime exempts one check of the controlled language by name, and the four names are a closed set"
provenance:
  warrant: asserted
  agency: agent
  drafted_by: claude-opus-5-6
  activity: measure+draft
  evidence_basis: reconstructed
  reconstructed_from: "the owner's ruling and the measurements of the adjudication, both on #2794"
relations:
  constrains:
    - HW-DR-0056
  traces_to:
    - HW-OBL-0089
    - HW-DR-0084
  governs:
    - engine/crates/check/src/language.rs
    - engine/crates/cli/tests/exempt_check.rs
    - engine/crates/meta/meta-schema.yml
---

# A language regime exempts one check of the controlled language by name, and the four names are a closed set

## Context

`language.controlled.not_met` is one rule with four checks: sentence length, a semicolon in running prose, a contraction and a British spelling. A language regime turned them on together with `controlled`, and `controlled: none` turned them off together. An adopter that wanted three of the four had no line to write.

The owner ruled on 2026-12-26 that the standard package turns its style checks on by default. The words are "turn it all on - they can turn it off if desired". [#2794](https://github.com/headwater-ai/headwater/issues/2794) carries the ruling. The second half of the ruling needs a way to turn off each check. The adjudication of that issue ran each overlay that can turn something off, over 11 documents with planted violations:

| what an adopter turns off | the overlay | before this record |
|---|---|---|
| the four checks together | `controlled: none` on the regime | works |
| one retired term | `remove_from`, with the whole entry | works |
| the spelling check | a `tag` of `en-GB` | works, and states a false tag for an American corpus |
| the sentence-length check, the semicolon check or the contraction check | none | not possible |

## Decision

**A language regime takes `exempt`, a list of the checks that it does not run.** The meta-schema moves from 0.28.0 to 0.29.0, and the member is optional. A regime that does not state it exempts nothing, so no verdict of a corpus moves with the engine.

**The set is closed, and it has four names.** `headwater taxonomy resolve` refuses any other value and lists the set.

| name | the check that does not run |
|---|---|
| `sentence_length` | a sentence past 25 words |
| `semicolon` | a semicolon in running prose |
| `contraction` | a contraction |
| `spelling` | a British spelling, from the built-in table and from the `spellings` of the regime |

**`spelling` covers both tables.** One finding comes from the two of them, and an adopter who turns off the check expects no finding of it. A tag other than `en-US` turns off the built-in table alone, because the rule reads the declared words under any tag.

**A retired term is not in the set.** Each term is an entry of the regime, so an overlay removes one entry with `remove_from` and the list with `remove`. With a second switch for the same finding, two lines of one overlay can disagree.

**The switch is on the regime and not on a control.** A control of the taxonomy names the whole rule and not one check of it. Removing the control does not stop the rule either. The adjudication removed `CT-LANG-1`, and the rule still reported. The run gained one warning. The regime is also what a kind binds. So a second regime with its own `exempt` turns off a check for one kind. A path that `outside_root` lists answers to the same member.

## Consequences

**An overlay turns off a check of a regime that a package declares with one line**, such as `regimes.language.default.exempt: [semicolon]` under `add`. The package does not state the member, so the line adds it.

**An exemption is a statement about the corpus and leaves no trace on a document.** The document passes, and no count of skipped instances states the check that did not run. A reader learns it from the regime, and `headwater new` names only the checks that run.

**`headwater new` also omits the spelling check where no table applies.** That is a regime whose tag is not `en-US` and that declares no `spellings`. The report named the check there before, and the check read nothing.

**`language.controlled.not_met` moves to edition 8.** An earlier engine that reads the same lock ignores the member and caches the finding that the regime exempts. The new edition keeps that verdict out of a later run.

**An overlay that states `exempt` needs an engine that knows it.** An earlier engine refuses the overlay at `headwater taxonomy resolve`, because its meta-schema does not declare the member.

**No package states the member here, and no kind of a package binds a regime when this record lands.** The default of the standard package is a later change of the same issue, with its own record. That change is [HW-DR-0203](0203-the-standard-package-reads-the-style-of-prose-and-writes-agent-rule-files-by-default-and-an-overlay-turns-each-one-off.md).
