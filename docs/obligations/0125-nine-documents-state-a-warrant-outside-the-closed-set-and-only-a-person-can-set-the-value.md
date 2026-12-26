---
id: HW-OBL-0125
status: discharged
status_since: 2026-12-22
waiting_on: ruling
summary: "Nine documents here stated `proposed`, a fifth warrant outside the closed set of four. The owner ruled on 2026-12-22 that they state `asserted`, and a check reads the value."
last_verified: 2026-09-30
title: "Nine documents state a warrant outside the closed set, and only a person can set the value"
provenance:
  warrant: asserted
  agency: agent
  drafted_by: claude-opus-5
  activity: measure+draft
  evidence_basis: evidenced
relations:
  traces_to:
    - HW-SPEC-authoring-and-lifecycle
---

# Nine documents state a warrant outside the closed set, and only a person can set the value

## Context

[Authoring and lifecycle](../spec/authoring-and-lifecycle.md#the-warrant-and-what-each-value-requires) states that the warrant "is required, its value set is closed, and an absent value is a finding rather than a default". The closed set holds `accepted`, `regenerated`, `transcribed` and `asserted`. Each value requires a different part of the provenance block, and [authoring and lifecycle](../spec/authoring-and-lifecycle.md) says the engine checks the pairing.

The warrant reading of `taxonomy audit` walks that closed set in full, and its first run over this repository found a fifth value. Nine documents state `warrant: proposed`. Eight are obligation records numbered 0115 through 0122, and the ninth is [HW-DR-0022](../decisions/0022-q22-the-integrity-posture-of-a-published-package.md). Every one of them was drafted by an agent, and every one also names an acceptor.

`proposed` appears in no package, in no overlay, in no skill and in no part of this specification. An agent coined it, and nine documents carry it.

**One check reads a warrant, and it reads a movement rather than a value.** `warrant.promoted` reads the value before a change and the value after it, and it counts the movement from `asserted` to `accepted`. It admits any value at either end, because a transition it does not recognize is not a promotion and is not its news either. So the pairing that [authoring and lifecycle](../spec/authoring-and-lifecycle.md) says the engine checks is still checked nowhere. An absent value is a finding nowhere. A value outside the closed set reached no report at all until the warrant reading landed. That reading is advisory and it gates nothing, so such a value is now visible and still unblocked.

**A reader is served an unknown warrant as a vouched one, and that is the part with teeth.** `headwater_query` sets the flag that makes a pointer state its warrant out loud by testing the value against `asserted` alone. Every other value, known or not, leaves the flag clear. [AI integration](../spec/ai-integration.md) makes a pointer to an `asserted` document state that warrant beside it. `docs/decisions/README.md` is the proof of what that costs here. It lists [HW-DR-0022](../decisions/0022-q22-the-integrity-posture-of-a-published-package.md) in the same form it lists an accepted decision, with no caveat, because `proposed` is not `asserted`. So an agent that reads that index sees a document nobody accepted, presented as one that somebody did.

The predicate fails open, which is the direction this project rules against everywhere else. A one-line change would set the flag for any value outside the closed set. It is not made here. The message beside the flag reads "asserted, and no human has accepted it", and that sentence is false about a `proposed` document. The flag and its message are one decision, and the ruling below decides which way it goes.

## Obligation

Two things are owed, and they are separable.

**The engine owes a check of the warrant.** [Authoring and lifecycle](../spec/authoring-and-lifecycle.md) already states the rule, the value space and the pairing table. So the declaration a check would read exists, and nothing reads it. Whether that value space belongs in a taxonomy or stays with the engine is the prior question, because [authoring and lifecycle](../spec/authoring-and-lifecycle.md) says no taxonomy declares it.

**The corpus owes a warrant for the nine documents.** Each states an acceptor, so `accepted` is the value the block already fits. An agent may not choose it. [HW-OBL-0108](0108-an-agent-writes-the-acceptance-stamp-of-every-document-in-this-corpus.md) records that an agent writing the acceptance stamp is the act under review. An agent that resolved these nine by picking `accepted` would perform that act nine more times.

**The query surface owes a reading of a value it does not know.** Three answers are open. It treats an unknown value as `asserted` and says so in a message that fits. It treats one as a defect of the document and refuses to serve a pointer at all. Or it keeps the current behavior, and a check that reads the warrant is what stops an unknown value ever reaching a corpus. The third answer is the one that pairs with the first obligation above.

## Discharge

`headwater taxonomy audit` reports the count on every run, under the warrant reading, apart from the four rows of the closed set. That is the instrument, and it is the whole of what runs today. Nothing reports the third finding, because a pointer that says nothing is what a reader sees.

The first half closes when a check reads the value against the closed set and a fixture fails without it. The second half closes when a human sets the value on the nine documents. A ruling that `proposed` belongs in the closed set closes it too, and that ruling states what the value requires. The third half closes with a ruling on what a pointer says about a warrant it does not know.

**The first half and the third half closed on 2026-09-30, in [#1438](https://github.com/headwater-ai/headwater/issues/1438).** The Context above records the state before that change.

- `warrant.value.not_permitted` is an error on a hand-authored document whose warrant is outside the closed set. `engine/crates/check/tests/warrant_value.rs` is the fixture that fails without it.
- `warrant.acceptance.unpaired` reads the pairing that [authoring and lifecycle](../spec/authoring-and-lifecycle.md) states for `accepted_by`. It found no instance in this corpus on the day it landed ([#1437](https://github.com/headwater-ai/headwater/issues/1437)).
- `warrant.evidence.unsupported` reads a target warrant outside the set as no support, so two more claims that rest on a `proposed` document are reported.
- A pointer reads no acceptance from a value outside the set. It names the value as written and does not call it `asserted`. The flag in the MCP contract is unchanged.

**The second half closed on 2026-12-22, and this record is discharged.** Until that day, task `AD-2` in the adoption block of `.headwater/taxonomy.lock` held the findings, so a strict run passed. The task had an end date of 2026-12-29. The owner ruled on 2026-12-22:

> don't extend AD-2 - change them to asserted

- Each of the nine documents now states `warrant: asserted`. [HW-OBL-0118](0118-the-published-read-set-names-no-anchor-so-a-gate-decides-nothing-about-one.md) and [HW-OBL-0120](0120-no-reader-takes-a-waiver-against-a-check-finding-so-one-arm-of-the-escape-partition-is-empty.md) stated it since 2026-10-15, when [#1765](https://github.com/headwater-ai/headwater/pull/1765) rewrote them. The change that carries this ruling set the other seven.
- Those seven carry no `accepted_by` now, because [authoring and lifecycle](../spec/authoring-and-lifecycle.md#the-warrant-and-what-each-value-requires) forbids an acceptor beside `asserted`. A person who reads one of them can still accept it.
- `proposed` does not join the closed set, and task `AD-2` is not in the adoption block.

**An absent warrant is a separate gap, and [HW-OBL-0288](0288-an-absent-warrant-is-a-finding-in-the-specification-and-in-no-rule-of-the-engine.md) holds it.** This record named that gap and never held it as one of its three halves.
