---
id: HW-OBL-0089
title: "A profile names its rules and never states them"
status: current
status_since: 2026-08-13
waiting_on: ruling
last_verified: 2026-11-30
summary: "`ste_house` names a controlled language and a profile, and three of its four rules are still constants in a Rust file."
provenance:
  warrant: accepted
  agency: mixed
  drafted_by: claude-opus-5
  activity: draft+revise
  accepted_by: j.baxter
  evidence_basis: evidenced
relations:
  traces_to:
    - HW-SPEC-taxonomy-model
---

# A profile names its rules and never states them

## Context

`regimes.language.ste_house` writes `controlled: ASD-STE100` and `profile: house`, and the engine matches that pair against a closed table and then applies four rules it holds in code. The 25-word limit is a constant in a Rust file.

## Obligation

So an adopter who wants 20 words has no declaration to write. One who wants the semicolon rule without the spelling rule waits for a build.

**Note of 2026-12-26: the second sentence above is out of date.** A regime takes `exempt`, so `exempt: [spelling]` turns off the spelling rule and keeps the semicolon rule ([HW-DR-0201](../decisions/0201-a-language-regime-exempts-one-check-of-the-controlled-language-by-name-and-the-four-names-are-a-closed-set.md)). The word limit is still a constant.

**The spelling rule was also smaller than the sentence it prints, and that half is now a declaration.** The finding says that the regime declares the tag `en-US`. The rule reads a built-in table of 24 words, built from the seven stems that `CLAUDE.md` names. Since #1471 a regime adds words through its `spellings` member. So an adopter declares `colour`, `centre` or `defence` and does not wait for a build. The word limit, the contraction table and the semicolon rule are still constants.

## Discharge

`source_form` and `retired_terms` went the other way in this milestone, and both are data. The spelling table followed them in part, because a regime now adds words through `spellings`. What is open is whether the remaining three rules of the profile should follow them. The cost is a value set per rule of a controlled language, and no specification states one. [The taxonomy model](../spec/taxonomy-model.md#language-is-declared-not-assumed) is where the statement belongs.
