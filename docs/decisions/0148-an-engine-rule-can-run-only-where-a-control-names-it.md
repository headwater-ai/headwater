---
id: HW-DR-0148
status: current
status_since: 2026-12-07
summary: "An engine rule can be opt-in: it makes an instance only where a control of the lock names it. Where no control names it, the register does not count it as unbound. `census.document.untyped` is the first such rule, so a file that no shelf claims stays a census row and no finding by default."
last_verified: 2026-12-07
title: "148 — An engine rule can run only where a control names it"
provenance:
  warrant: asserted
  drafted_by: claude-opus-5-5
relations:
  traces_to:
    - HW-SPEC-check-layer
    - HW-IFACE-headwater-check
    - HW-OBL-0129
    - HW-OBL-0076
  governs:
    - engine/crates/check/src/document_untyped.rs
    - engine/crates/check/src/register.rs
---

# 148 — An engine rule can run only where a control names it

## Context

An adopter moved a corpus to `corpus.root: docs/planner` and wrote a shelf as `docs/proposals/**` (#2341, the adopter's R4). The shelf path claims nothing under the corpus root. Two of the three documents were on no shelf, and each was a census row and no finding. So a strict run exited 0, and the wrong path took every document under it out of every check.

[The check layer](../spec/check-layer.md#two-phases-and-why-the-order-matters) says that a path that no shelf claims is a census row and no finding. That is correct for a corpus that leaves a file untyped on purpose. This repository has two such files, and [HW-OBL-0129](../obligations/0129-spec-12-calls-two-phase-a-outcomes-structural-findings-and-the-engine-emits-none.md) names them. The adopter's trial corpus had 240 untyped documents. A rule that is on for every corpus would report all of them.

HW-OBL-0129 also records a stance about a new rule that turns an untyped file into a finding. Such a rule moves a decision that the taxonomy took, and it breaks the exemption that this corpus uses. The owner ruled on 2026-12-08 that the shared-organization-taxonomy work, R4 included, is the highest priority.

Three facts limit the design:

- A control in `headwater/standard` turns its rule on for every adopter of the package.
- The meta-schema has no member that declares a control and keeps it off. Each posture value runs the rule.
- [The check layer](../spec/check-layer.md#severity-is-the-checks-posture-is-the-controls) gives severity to the check and posture to the control. [HW-OBL-0076](../obligations/0076-a-generated-check-reads-its-severity-from-the-taxonomy.md) records that severity as taxonomy data waits on a ruling.

## Decision

**An engine rule can be opt-in.** `OPT_IN` in `engine/crates/check/src/lib.rs` lists such rules. `run` makes an instance of an opt-in rule only where a control of the lock names it as its mechanism. Where no control names it, the run makes no instance, and the register does not report it as a rule that reaches no obligation. Wherever the rule runs, a control names it, so the rule reaches an obligation as every other rule does.

**`census.document.untyped` is the first opt-in rule.** It reports a warning for each Markdown file under the corpus root that no shelf claims, with or without front matter. The posture of the naming control decides the gate: `blocking` fails `--strict`, and `advisory` reports and does not fail. `corpus.exclude` is how a corpus says that one file is untyped on purpose. An adopter turns the rule on with one overlay `add`:

    add:
      controls.CT-COV-UNTYPED:
        mechanism: check:census.document.untyped
        discharges: [OB-COV-1]
        trigger: pull_request
        posture: blocking
        acts: detective

The change uses only members that the meta-schema already has, so it changes no meta-schema and no package.

These options were rejected:

1. **A control in `headwater/standard`.** It turns the rule on for every adopter of the package, so it is not off by default. A republished package must also raise its engine floor, so an adopter gets the rule only after the release and the republish.
2. **A new `posture: off` value or an `enabled:` member.** That is a meta-schema change and a resolver change, and it gives "advisory" a second sense.
3. **Severity as taxonomy data.** That is the open question of HW-OBL-0076, which waits on a ruling. It is not this change.

## Consequences

The default does not change. A corpus that names no control for the rule sees no instance of it. Its text report still says that every rule reaches one obligation. This repository names no such control, so its two untyped files stay exempt. HW-OBL-0129 stays open. The rule that it warned against exists. It is opt-in, so neither of the two reasons in that warning applies.

The rule reads every census row whose resolution stopped because no shelf claims the path. A file with no front matter carries no document, so its row is in no read set. The paths therefore join the cache key as a `resolution` line, and a warm run reports a file that arrived after the cache was written.

`spares: [existing]` is not available to the rule. The resolver admits that member only on a rule that reads one document at a time, and this rule reads the corpus.

Reopen this decision when HW-OBL-0076 is ruled and severity becomes taxonomy data, or when a second rule must be opt-in.

**The second condition fired on 2026-12-14.** `freshness.window.exceeded` and `facet.date.future` are the second opt-in rule and the third (#2382). [HW-DR-0161](0161-a-check-takes-the-date-from-the-run-and-time-alone-fails-a-strict-run-only-where-the-team-asked.md) answers it: `OPT_IN` stands unchanged, because neither of the options that were rejected here became better.
