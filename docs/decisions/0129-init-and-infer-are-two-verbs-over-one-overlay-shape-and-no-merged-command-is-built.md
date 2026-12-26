---
id: HW-DR-0129
status: current
status_since: 2026-12-06
summary: "`headwater init` and `headwater infer` are two verbs over one overlay shape, and no merged command is built. `init` writes the overlay skeleton from the interview, and `infer` reads the tree and emits the fragment, the misfit report and the adoption payload. The owner ruled it on 2026-11-25."
last_verified: 2026-12-06
title: "129 — init and infer are two verbs over one overlay shape, and no merged command is built"
provenance:
  warrant: accepted
  agency: agent
  drafted_by: claude-opus-5-5
  activity: draft
  accepted_by: j.baxter
  evidence_basis: evidenced
relations:
  constrains:
    - HW-DR-0003
  traces_to:
    - HW-EVAL-first-contact
    - HW-EVAL-default-taxonomy-first-run
    - HW-SPEC-distribution-and-federation
---

# 129 — init and infer are two verbs over one overlay shape, and no merged command is built

## Context

Two evaluations recorded that `headwater init` and `headwater infer` are one command with two evidence sources. [The first-run walkthrough](../evaluations/default-taxonomy-first-run.md) argued that both commands emit one artifact shape. So it called them one command with two inputs, which are what the tree shows and what the answers say. [First contact](../evaluations/first-contact.md) repeated it as settled by Q3. [HW-DR-0003](0003-how-much-of-the-default-taxonomy-ships-in-the-box.md) says that the interview "is `headwater infer` with a second evidence source".

The engine went the other way. `init` and `infer` ship as two verbs, and an adopter runs them in sequence: `init`, then `taxonomy resolve`, then `infer`. [Distribution and federation](../spec/distribution-and-federation.md#the-interview) describes them as separate verbs over one overlay shape and says that one command with two inputs is not built. Until this record, no decision stated which of the two is the direction. [#2061](https://github.com/headwater-ai/headwater/issues/2061) asked the owner.

## Decision

**`headwater init` and `headwater infer` are two verbs over one overlay shape, and no merged command is built.** The owner ruled on 2026-11-25 at 17:20 UTC+10, in a [comment on #2061](https://github.com/headwater-ai/headwater/issues/2061#issuecomment-7155485740):

> keep `headwater init` and `headwater infer` as two commands, and record that as the decision, superseding the two older write-ups that proposed one command. No merge is to be built.

- `init` asks the interview questions and writes the overlay skeleton.
- `infer` reads the tree. It emits three artifacts from one read: an overlay fragment, a report of what no proposed shelf or kind explains, and the adoption payload ([the `headwater infer` contract](../interfaces/headwater-infer.md)).
- The two verbs share the shape of the overlay, and not a code path. The adopter puts the fragment that `infer` prints under `add:` in the overlay that `init` wrote.

**The reason is that the two verbs already work, and a merge is new behavior that nobody asks for.** Both verbs ship and run in sequence. A merged command would be new engine behavior, and no open issue and no adopter asks for it. The case for the merge was that an adopter runs one verb on first contact. No adopter has reported that the second verb blocks adoption.

**The two evaluations keep their text.** Each one carries a dated note that cites this record. Both evaluations hold other evidence, and `supersedes` would mark the whole of each one superseded, so this record does not declare it.

## Consequences

[Distribution and federation](../spec/distribution-and-federation.md#the-interview) cites this record where it says that one command with two inputs is not built. Its fourth bullet names `infer` as the verb that emits the three artifacts. HW-DR-0003 carries a dated amendment that cites this record, and its decision about the base package and the bundles does not change.

Nothing in the engine changes. `init` and `infer` already behave as this record states.

**What reopens this record.** An adopter who reports that two verbs on first contact block adoption reopens it. A merged command would then be a separate issue, with its own decision.

**Note, 2026-12-26.** The three artifacts are those of a plain run. `headwater infer --headers <folder>` is a fourth output, only when asked and in a run of its own ([HW-DR-0199](0199-a-command-proposes-the-header-of-each-existing-file-from-that-file-alone-and-a-person-accepts-each-one.md)). It merges nothing into `init`.
