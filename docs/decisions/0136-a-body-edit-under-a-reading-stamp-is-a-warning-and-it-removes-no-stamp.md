---
id: HW-DR-0136
status: current
status_since: 2026-12-07
summary: "`relation.source.body_changed` reports a reading stamp whose document changed its body as a warning, and nothing removes the stamp. No owner stated why it is a warning. This record reconstructs the reason from the check-layer rule that blocking belongs to the control, and from the OB-REL-15 rationale."
last_verified: 2026-12-07
title: "136 — A body edit under a reading stamp is a warning, and it removes no stamp"
provenance:
  warrant: asserted
  agency: agent
  drafted_by: claude-opus-5-5
  activity: draft
  evidence_basis: reconstructed
  reconstructed_from: "the contract prose and the OB-REL-15 rationale"
relations:
  governs:
    - engine/crates/check/src/body_changed.rs
  traces_to:
    - HW-IFACE-headwater-check
---

# 136 — A body edit under a reading stamp is a warning, and it removes no stamp

## Context

A `verified_revision` stamp on an edge says that a person read the document against the bytes that the edge reaches, at that digest. `relation.target.suspect` reports the stamp when the target moves. It reads nothing of the document that declares the edge. So when the text of the document moves instead, the stamp still reads as verified. [#2020](https://github.com/headwater-ai/headwater/issues/2020) found a rewritten paragraph about a hook that left every stamp on the hook looking re-read.

PR [#2208](https://github.com/headwater-ai/headwater/pull/2208) (`fc033c8b6`, 2026-12-01) added `relation.source.body_changed` in `engine/crates/check/src/body_changed.rs`. In a run with `--change`, it reports each reading stamp on an edge whose document changed its body. The finding is a warning. The rule carries no patch, so `--fix` writes nothing for it. [The check contract](../interfaces/headwater-check.md) states this behavior.

The only statement of why is the rationale of OB-REL-15 in the source of the `headwater/standard` package:

> A `verified_revision` stamp says that a person read the document against what the edge reaches. An edit to the body of the document does not state a re-reading, so it must not stamp the edge, and it does not remove the stamp either. The stamp then vouches for a reading of text that no longer stands, and the drift rule cannot see it, because the target did not move. The author of the edit is the one person who can re-read the document against its target, and the change is the one moment that author is present

That rationale says why the rule exists and why it removes no stamp. It does not say why the finding is a warning and not an error. The maintainer of PR #2208 wrote: "No commit, work item or discussion supports why a warning and not an error". [HW-OBL-0278](../obligations/0278-eight-rulings-and-engine-choices-of-late-november-are-stated-in-contract-prose-and-held-by-no-decision-record.md) records this gap as its item 6.

## Decision

**A body edit under a reading stamp is a warning, and it removes no stamp.** The reasons below are reconstructed. The drafting agent wrote them on 2026-12-07 from the contract prose and the OB-REL-15 rationale. No owner stated them, and no record before this one holds them.

- **Severity belongs to the check, and blocking belongs to the control.** [The check layer](../spec/check-layer.md) rules this under *posture at the gate* ([#2015](https://github.com/headwater-ai/headwater/issues/2015)). An adopter who wants a body edit under a stamp to block promotes CT-REL-15 with one `override` line, and the finding then fails `--strict`. An error would block every adopter with no choice. A warning lets each adopter make that choice where the control is declared.
- **The edit does not show that the reading is wrong.** Many body edits do not change what the document says about its target. A spelling fix or a new paragraph about a different subject leaves the reading true. Only the author can tell, so the rule asks the author and does not decide.
- **Removing the stamp would delete a record that is still true.** The stamp records a reading of a target that did not move. The text around it changed, and the reading itself happened. A removal would also make the next drift of the target invisible, because `relation.target.suspect` reports only a stamped edge.

**Where the owner may veto.** The first reason is the one that decides the severity. The owner can rule that a body edit under a stamp is an error by default. Then a new record supersedes this one. The severity in `body_changed.rs` and the check contract change with it.

## Consequences

An author who edits a document with stamped edges sees one warning for each stamp in the run with `--change`. The author re-reads the document against each target and restamps the edge, or leaves the stamp because the reading still holds.

CT-REL-15 is `advisory` in the `headwater/standard` package, with promotion criteria of one release over an adopting corpus and no false positive. A promotion in this repository is an overlay `override`, and it does not change this record.

A baseline stamp gives no finding, because it records no reading. An edge with no stamp gives no finding, because nothing says that a person read it. An edge whose target digest moved gives no finding from this rule, because `relation.target.suspect` reports that edge.

**What reopens this record.** An owner ruling on the severity reopens it. Evidence from an adopting corpus that the warning has false positives, or that adopters ignore it, also reopens it.
