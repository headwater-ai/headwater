---
id: HW-DR-0204
status: current
status_since: 2026-12-27
summary: "`lifecycle.successor.absent` warns about a document at the state that a succession relation sets, when no document is named as its replacement. It never fails a strict run on its own. The bracket and the rule file say that no replacement in force is named, because a missing link does not prove that nothing replaced it."
last_verified: 2026-12-27
title: "A replaced document that names no replacement is a warning, and no agent is told that nothing replaced it"
provenance:
  warrant: asserted
  drafted_by: claude-opus-5-6
relations:
  constrains:
    - HW-DR-0142
    - HW-DR-0198
  traces_to:
    - HW-DR-0086
    - HW-DR-0139
    - HW-DR-0148
    - HW-IFACE-headwater-check
    - HW-IFACE-headwater-route
  governs:
    - engine/crates/check/src/successor_absent.rs
---

# A replaced document that names no replacement is a warning, and no agent is told that nothing replaced it

## Context

[Authoring and lifecycle](../spec/authoring-and-lifecycle.md#lifecycle) says that `superseded` names a successor. Until engine 0.20.1, no rule held that. A document that stood at `superseded` with no link to a replacement passed `headwater check --strict` with no finding. `lifecycle.state.not_set_by_edge` reads the link and asks for the state, and nothing read the state and asked for the link ([#2404](https://github.com/headwater-ai/headwater/issues/2404)).

[HW-DR-0198](0198-every-answer-an-agent-reads-marks-a-document-that-is-not-in-force-and-names-what-replaced-it.md) then gave each surface that an agent reads one bracket. For a document with no landed link, the bracket said that nothing replaced it. The engine did not know that. It knew only that it found no replacement in force. The author can forget the link, the link can fail to resolve, or the successor can still be a draft.

The owner ruled on 2026-12-27 that the finding is a warning and not an error, and that the text for agents changes with it. Both ship in engine 0.20.1.

## Decision

**A document at a state that says "replaced" names its replacement, or the run warns.** The rule is `lifecycle.successor.absent`, and it gives one finding at the key of the state.

**The declarations say which states count, and the engine names none.** A state counts for a kind when one declared relation meets four conditions:

- its family is `succession`
- its `on_target.set_state` names the state, and the role of that state is not live and not initial
- its source end governs
- it admits the kind at its `to` end

In `headwater/standard`, that gives `superseded` alone. `deprecated` and `discharged` owe no successor, because no succession relation sets them. The family is a closed word of the meta-schema, so the engine can read it. HW-DR-0198 does not use the family for the bracket, and that ruling stands. A governance relation can set `deprecated`, and a document can also reach that state with no link.

**One link from either end satisfies the rule.** The link can be of any relation that puts its source in the place of its target, by the reading of HW-DR-0198. The rule and the bracket call one function for it. A draft successor satisfies the rule, because a replacement is named. `overrides` sets no state, so it does not satisfy the rule.

**A link that is written and does not work belongs to another rule.** The instance is a skip with a reason in each of these cases:

- the target does not resolve
- the source of an import withheld the target
- the document names itself
- the key stands outside the `relations` block

A key with no value names nothing, so the rule reports the document.

**The finding is a warning in every corpus.** The author picks among repairs, so the finding stands on neither ground of [HW-DR-0142](0142-an-error-stands-on-a-mechanical-remedy-or-on-a-value-the-declaration-requires-or-admits.md). It carries no patch, and `headwater check --fix` writes nothing for it.

**A person says that nothing replaced the document in one of two ways.** Where the state is not committed yet, the person writes a terminal state that no relation sets, such as `deprecated`. Where the state is committed, `lifecycle.transition.not_permitted` refuses that move, because `superseded` is terminal. The person then writes a directive in the body, with `scope=file`, the reason `accepted_deviation` and a note. The directive has an end date, so a person reads the case again.

**Agents read one phrase for every such document: `no replacement in force is named`.** It is true when the link is absent, when the link does not resolve and when the successor is a draft. It is also true of a draft and of a `deprecated` document. The bracket, the hooks, the rule files and the `AGENTS.md` entries all print it. The hooks compose the text from the JSON document, and the JSON document holds no role. So one phrase serves every state.

**This decision reopens when** an adopter shows a corpus where the warning is wrong for a common case. It also reopens when the owner wants the missing link to stop a commit.

## Consequences

- The engine ships the rule before a package names it. `headwater check` then prints that the rule reaches no obligation. The next release of `headwater/standard` can bind it to a control with `posture: advisory`. A blocking posture fails a strict run, and the ruling is a warning.
- An adopter that wants a gate adds a control of its own that names the rule, with `posture: blocking`.
- The emitter set is 4, because the sentence in a rule file changes. `headwater generate --check` fails in each repository that upgrades, until one run of `headwater generate`.
- On 2026-12-27, before this record, the rule made 737 instances over the 737 typed documents of this repository, and it gave no finding. Each of the 11 documents at `superseded` names its successor.
- A chain of replacements that ends at a retired document gets no finding from this rule. The bracket adds `, not in force` to the name of such a successor. #2404 stays open for that case.
