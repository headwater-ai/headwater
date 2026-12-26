---
id: HW-OBL-0288
status: current
status_since: 2026-12-22
summary: "The specification calls a missing `warrant` a finding, and every warrant rule skips a document that declares none, so a strict run passes over it."
last_verified: 2026-12-22
title: "An absent warrant is a finding in the specification and in no rule of the engine"
waiting_on: build
provenance:
  warrant: asserted
  agency: agent
  drafted_by: claude-opus-5-6
  activity: measure+draft
  evidence_basis: evidenced
relations:
  traces_to:
    - HW-SPEC-authoring-and-lifecycle
    - engine/crates/check/src/warrant.rs
---

# An absent warrant is a finding in the specification and in no rule of the engine

## Context

[Authoring and lifecycle](../spec/authoring-and-lifecycle.md#the-warrant-and-what-each-value-requires) says that `warrant` "is required, its value set is closed, and an absent value is a finding rather than a default". `warrant.value.not_permitted` reads the closed set. No rule reads the first and the last part of that sentence.

[HW-OBL-0125](0125-nine-documents-state-a-warrant-outside-the-closed-set-and-only-a-person-can-set-the-value.md) named this gap beside the documents that stated a warrant outside the set. That record is discharged, and this record carries the gap that it left. The two defects are separate, because a wrong value and a missing value have different remedies.

## Obligation

**The engine owes a rule that reports a hand-authored document with no warrant.** `warrant.value.not_permitted` in `engine/crates/check/src/warrant.rs` skips such a document and states why. `warrant.acceptance.unpaired`, `warrant.acceptance.at_initial` and `warrant.evidence.unsupported` skip it too. `provenance.shape.invalid` reads the members that a block writes, and it does not report one that is absent. So a document that states nothing about who stands behind it passes `headwater check --strict`.

**This corpus owes a warrant for each document that states none.** The warrant reading of `headwater taxonomy audit` gives the count on every run, as the documents on which the warrant is absent. An agent cannot write `accepted` for one of them, because acceptance is the act of a person.

## Discharge

This record is discharged when a rule reports a hand-authored document whose warrant is absent, and a fixture fails without that rule. The documents of this corpus that the rule reports then state a warrant, or an adoption task with an owner and an end date holds them.
