---
id: HW-DR-0161
status: current
status_since: 2026-12-14
summary: "Each check takes one UTC day from the run, and a rule that reads the day has it in its cache key. A rule that reads a window is off until a team asks. Time alone fails a strict run only where a team wrote an expiry, an error severity or a blocking posture."
last_verified: 2026-12-14
title: "161 — A check takes the date from the run, and time alone fails a strict run only where the team asked"
provenance:
  warrant: asserted
  agency: agent
  drafted_by: claude-opus-5-5
  activity: measure+draft
relations:
  governs:
    - engine/crates/check/src/freshness.rs
    - engine/crates/check/src/context.rs
  traces_to:
    - HW-SPEC-check-layer
    - HW-SPEC-authoring-and-lifecycle
    - HW-IFACE-headwater-check
    - HW-DR-0148
    - HW-OBL-0076
    - HW-OBL-0119
    - HW-OBL-0126
---

# 161 — A check takes the date from the run, and time alone fails a strict run only where the team asked

## Context

An adopter declared a freshness window of 30 days (#2382, the adopter's R22). A document that a person last verified in 2020 passed `headwater check --strict`, and so did a document dated 2031. [Authoring and lifecycle](../spec/authoring-and-lifecycle.md#freshness-and-staleness) said that the engine reports both, and no code did. Only `headwater taxonomy audit` read `stale_after_days`.

A rule that reads the date gives a different report on another day over the same commit. So two questions need an answer before such a rule lands. The first is how a cached run and a `--no-cache` run agree. The second is whether a commit that passed yesterday can fail today with nothing changed.

The engine already had the mechanism and one rule that used it, `relation.participation.overdue`. A measurement over that rule on 2026-12-14 gave these results:

| case | result |
|---|---|
| a cold cached run against a warm run on one date | the same bytes |
| a cache from 2026-12-14, read on 2026-12-15 | 5 of 99 keyed instances evaluated again, and 94 served |
| that run against `--no-cache` on 2026-12-15 | the same bytes |
| the zone UTC+14 against the zone UTC-11, with no `--now` | the same bytes |

[The check layer](../spec/check-layer.md#temporal-inputs-the-clock-and-the-prior-version) stated most of that contract, and no record stated the rest.

[HW-DR-0148](0148-an-engine-rule-can-run-only-where-a-control-names-it.md) made `census.document.untyped` the first opt-in rule. It said to reopen that decision when a second rule must be opt-in. This is that event.

## Decision

1. **A run has one date.** `--now <YYYY-MM-DD>` states it, or the host clock does. The verb reads the clock once, before it walks the corpus, and no check calls a clock. A host with no readable clock and no `--now` is refused.
2. **The date is the UTC calendar day.** The owner ruled UTC on #1987 (2026-11-22). No setting changes the zone.
3. **The date is in the cache key of each rule that reads it, and of no other rule.** Such a rule declares `NEEDS_CLOCK`. That one declaration gives the date to the rule and puts the date in the key. So a cached run and a `--no-cache` run agree at one date, and a new day evaluates only the rules that declare it. The runner applies an expiry date after the cache, so an expiry is in no key.
4. **The promise is the same corpus, the same lock, the same date and the same bytes.** It is not one verdict for one commit on two days. A team that needs that states `--now`, as a test and a CI job do.
5. **Time alone never fails a strict run unless the team asked.** There are three ways to ask, and each one is a line that the team wrote. The first is an expiry date: `until` on an adoption task, on a suppression, on an `allow:` entry or on a waiver. The second is `severity: error` on a windowed expectation. The third is `posture: blocking` on the control that names a rule that reads the date. `headwater/standard` ships none of the three.
6. **A rule that reads a window is off until the team asks for it.** An expectation is its own request, because the team writes `within`. A rule that reads a window that a package already ships is in `OPT_IN`. `headwater/standard` ships `stale_after_days: 180`, so without the opt-in an engine upgrade alone gives every adopter new findings.
7. **`spares: [existing]` takes the calendar out of a blocking control.** Such a control blocks only a finding that the change added. The engine reads both versions at one date, so a document that became stale overnight stood before the change. Only a rule that reads one document at a time can have this member.
8. **A window is exceeded after its last day, and an expiry holds through its last day.** A window of 30 days allows day 30 and reports day 31.
9. **A date is too late when it is more than one day after the date of the run.** A person writes the local date, and no zone is more than 14 hours ahead of UTC. So a correct local date is at most one day ahead.

**Two opt-in rules follow this contract, and each one is a warning.** `freshness.window.exceeded` reports a document whose freshness date is further back than `stale_after_days`. It passes a document at a terminal state, because nobody verifies that document again. It reads a document at its initial state, such as a draft, as it reads a live one. A draft that nobody verified for longer than the window is a finding, because the team still reads it. It skips a document with `warrant: asserted`, with the reason, because the specification says that the engine never reports one as stale. `facet.date.future` reports a date that is too late, in each facet with the role `freshness`, `state_entered` or `created`. It reads every document, whatever the warrant and the state.

**The answer to HW-DR-0148 is that `OPT_IN` stands unchanged for the second rule and the third.** A control in the package still turns a rule on for every adopter. A `posture: off` value is still a meta-schema change. HW-OBL-0076 still waits on a ruling about severity.

These options were rejected:

1. **A fix that writes the date of the run.** It states that a person read the document, and nobody did.
2. **One rule for both defects.** A team can want the future rule as a gate and the window rule as a report, and one control holds one posture.
3. **A future rule over the freshness facet alone.** A `status_since` in 2031 silently holds every participation window of its document open, and no other rule reports it.

## Consequences

The default does not change. A corpus that names no control for the two rules sees no instance of either one. An adopter turns one on with an overlay `add`:

    add:
      controls.CT-FRESH-WINDOW:
        mechanism: check:freshness.window.exceeded
        discharges: [OB-FACET-4]
        trigger: pull_request
        posture: advisory
        acts: detective

This repository names neither rule in a control.

The decisive case is in `engine/crates/cli/tests/freshness.rs`. It writes a cache on the last day inside the window and reads it one day later. A rule that reads the date and does not declare it fails that case.

`taxonomy resolve` refuses a taxonomy with no facet in the freshness role, and it refuses such a facet with no window. So every corpus that resolves states a window, and the control is what decides whether the window rule runs.

HW-OBL-0126 stays open. The window rule follows the specification as it is written, and a ruling there can change which documents it skips.

Reopen this decision when a rule needs a date finer than one day, or when an adopter needs a zone other than UTC.
