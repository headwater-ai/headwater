---
id: HW-DR-0142
status: current
status_since: 2026-12-07
summary: "An error stands on a mechanical remedy or on a value that the declaration requires or admits and the document does not give. The owner ruled it on 2026-12-07, and a test in editions.rs lists each error with no patch under its ground."
last_verified: 2026-12-07
title: "142 — An error stands on a mechanical remedy or on a value the declaration requires or admits"
provenance:
  warrant: asserted
  agency: agent
  drafted_by: claude-opus-5-5
  activity: draft
  evidence_basis: evidenced
relations:
  traces_to:
    - HW-SPEC-check-layer
    - HW-OBL-0076
---

# 142 — An error stands on a mechanical remedy or on a value the declaration requires or admits

## Context

[The check layer](../spec/check-layer.md#fixability) stated one ground for an error: the remedy is mechanical and total. `DEVELOPING.md`, `CLAUDE.md` and the shipped `headwater-taxonomy` skill stated the same ground. The engine used a second one. `facet.required.missing` and `facet.value.blank` are errors, and each carries no patch, because the remedy is a value that somebody has to write (#1845).

The issue named those two rules. A measurement over the recorded corpora of `engine/crates/check` found more. Of the 71 rules in `RULES`, 24 report an error on a recorded corpus. 22 of those 24 report an error with no patch on at least one finding. No recorded corpus reaches 16 more rules, and their declaring files can report an error. Of the 38 rules, 14 stand on the stated ground: a dead reference, a hard-wrapped block or a stale lock has one correct repair. The other 24 report a value that is absent, or a value that the declaration does not admit. Examples are a value outside a closed set, a lifecycle state that the regime does not name, and a relation endpoint of the wrong kind.

The owner ruled twice on 2026-12-07. At about 09:40 UTC+10 the ruling was "Name the exception". The two facet rules stay errors, because a document that is missing a required facet is invalid, and the prose states the exception. At about 15:50 UTC+10 the ruling was "Widen: requires or admits". The second ground covers a value that the declaration does not admit. It also covers a value that the declaration requires and that is absent.

## Decision

A finding is an error on one of two grounds:

1. The remedy is mechanical and total. One correct outcome follows without judgment, whether or not this engine writes the patch.
2. The document does not give a value that its declaration requires or admits. A required value is absent, or a present value is one that the declaration does not admit.

A finding that stands on neither ground is advisory. A patch is not a ground: a finding on either ground can carry no patch.

`GROUNDS` in `engine/crates/check/tests/editions.rs` lists each rule that reports an error with no patch, with its ground. The test `every_unpatched_error_states_its_ground` fails on a rule that reports an error with no patch over a recorded corpus and that the table does not list. It also fails on a rule in `UNCOVERED` whose declaring file can report an error and that the table does not list.

## Consequences

The check layer, `DEVELOPING.md`, `CLAUDE.md`, the shipped `headwater-taxonomy` skill, the tutorial and three pages of the site state both grounds.

A new rule that reports an error with no patch fails the test until its author names the ground. The table reads the recorded corpora, so an error path that no corpus reaches on a rule outside `UNCOVERED` is not in the table. A fixture that reaches that path puts the rule in front of the test.

The table pins the severities of this engine. [HW-OBL-0076](../obligations/0076-a-generated-check-reads-its-severity-from-the-taxonomy.md) asks that a generated check read its severity from the taxonomy. If that lands, an adopter can raise a rule to an error that the table does not list. The table then pins the defaults only.

The posture of a control is a separate axis. A control whose posture is blocking can make a warning fail a strict run, and this decision does not change that.
