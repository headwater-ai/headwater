---
id: HW-DR-0206
status: current
status_since: 2026-12-28
summary: "Each tag other than `en-US`, such as `en-GB` or `en-AU`, turns off the built-in American spelling list. The engine then reports only the pairs that `spellings` declares, and it does not check that a word is British or Australian. The heading of a section that the kind requires gets no spelling, contraction or retired-term finding, so `check --fix` cannot break the contract."
last_verified: 2026-12-28
title: "British spelling is the tag en-GB, it reports no American form by itself, and a required heading is not read for its words"
provenance:
  warrant: asserted
  agency: agent
  drafted_by: claude-opus-5-6
  activity: measure+draft
  evidence_basis: reconstructed
  reconstructed_from: "the owner's instruction of 2026-12-28 and the measurements of the adjudication, both for #2843"
relations:
  constrains:
    - HW-DR-0201
  traces_to:
    - HW-DR-0203
    - HW-DR-0182
    - HW-OBL-0074
  governs:
    - engine/crates/check/src/language.rs
    - engine/crates/check/src/retired.rs
    - engine/crates/check/src/sections.rs
    - engine/crates/cli/tests/british_spelling.rs
---

# British spelling is the tag en-GB, it reports no American form by itself, and a required heading is not read for its words

## Context

An organization that writes British English took `headwater/standard` 6.0.0, and the package read its normal words as errors. [#2843](https://github.com/headwater-ai/headwater/issues/2843) states two defects.

**The setting existed, and no page named it.** The engine reads its built-in table of 24 British words under the tag `en-US` alone. [HW-DR-0201](0201-a-language-regime-exempts-one-check-of-the-controlled-language-by-name-and-the-four-names-are-a-closed-set.md) mentions `en-GB` one time, as a tag that turns off the spelling check of an American corpus. The adjudication wrote one sentence for each of the 24 words and one required British heading:

| where the regime states its tag | `language.*` findings |
|---|---|
| `en-US`, as the package ships it | 25: the 24 words and the heading |
| `en-GB`, in the overlay of the repository | 0 |
| `en-GB`, in the hub layer of a published package | 0 |

**A required heading had no correct text.** A kind can require the heading `Behavioural Requirements`. Under `en-US` that heading was an error, and `headwater check --fix` wrote `Behavioral Requirements`. The next check then reported `section.required.missing`. A contraction and a retired term did the same under any tag. With the three headings `Behavioural Requirements`, `What we don't know` and `Prior to release`, the fix broke three of three under `en-US`, and two of three under `en-GB`.

The owner said on 2026-12-28 to implement the issue, and made no ruling on its design. The rulings below are the adjudicator's.

## Decision

**The British setting is the tag `en-GB`.** One line of an overlay or of a hub layer states it: `override: {regimes.language.default.tag: en-GB}`. There is no second table and no new member of the regime.

**The setting for Australian English is the tag `en-AU`, and it does the same thing.** The engine compares the tag with `en-US` and with nothing else. Each other tag turns off the built-in American list, and the engine then reports no spelling except the pairs that the regime declares in `spellings`. It does not check that a word is British or Australian. The tag states which English the corpus writes, and no word list stands behind it.

**Such a tag reports no American form by itself.** A reversed table would report correct text as an error, and it would write a patch for it. Of the 24 American forms in the table, 18 are correct in some British use:

| the American forms | count | why a British text can hold them |
|---|---|---|
| the forms of `organize` and `organization` | 6 | Oxford spelling writes `-ize` |
| the forms of `customize` and `customization` | 5 | Oxford spelling writes `-ize` |
| `license`, `licenses`, `licensed` | 3 | the verb has an `s` in British English |
| `judgment`, `judgments` | 2 | the usual form in British law |
| `artifact`, `artifacts` | 2 | a usual form in computing |
| the forms of `behavior` | 3 | none |
| the forms of `catalog` | 3 | none |

This split is the adjudicator's reading. Nobody measured it against a dictionary or a corpus.

**A team that refuses an American form declares it.** `spellings` takes the pair, such as `{behavior: behaviour}`. The rule reads a declared word under any tag, and `check --fix` writes the correction.

**A heading that the kind requires is the text of the taxonomy and not of the author.** `language.controlled.not_met` and `language.retired_term.used` pass over the whole heading. The first rule also counts the words of a sentence, so it does not report the length of such a heading either. A retired term with no replacement is passed over too.

- A kind requires each section of `sections.require` and `sections.require_when`, on itself and on each parent kind. The condition of `require_when` does not count. If it did, a change of status could make a heading wrong, and `check --fix` could then rename it.
- A heading is a required heading where it satisfies `section.required.missing`. The word rules call the matcher of that rule, so the two cannot disagree.
- The rules still read the text under the heading, and every other heading. A path outside the corpus root has no kind, so the rules read each of its headings.

**The default does not change.** `headwater/standard` states `en-US`, and a British word in a sentence is an error there.

## Consequences

**A team states British or Australian spelling one time.** A hub that states the tag in its layer gives it to each repository that takes the package. [The taxonomy model](../spec/taxonomy-model.md#a-tag-such-as-en-gb-or-en-au-states-british-or-australian-spelling) and [the guide for an existing tree](../how-to/bring-an-existing-docs-tree-under-headwater.md#write-british-or-australian-english) both show the line.

**A corpus can hold two forms of one word and get no finding.** Under `en-GB` or `en-AU`, a page can write `behavior` in one sentence and `behaviour` in the next. Reopen this ruling when an adopter that writes British or Australian English asks for American forms to be reported without a list of its own.

**A misspelled section name in a taxonomy stays in each document.** No word rule reports it on the document now. The author of the taxonomy corrects it in the contract.

**Both rules move to edition 9.** A warm cache of an earlier engine holds the finding on the heading under the same lock and the same document. No recorded corpus has such a heading, so the number alone holds the change ([HW-OBL-0074](../obligations/0074-a-check-version-is-raised-by-hand-and-nothing-catches-a-stale.md)).

**`voice.forbidden_construction` still reads each heading, a required one included.** It writes no patch, so it cannot break a contract. This record does not change it, and nobody measured whether a required heading meets it.

**One switch that turns off every style check is not part of this change.** The issue names it as optional. `controlled: none` turns off four checks, and the retired terms need a second line.
