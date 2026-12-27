---
id: HW-DR-0198
status: current
status_since: 2026-12-26
summary: "`route`, `explain`, the hooks and the MCP tools always list a superseded, deprecated or draft document. One bracket gives its state and its replacement. A generated rule file for a replaced document drops the old summary and sends the agent to the replacement. Where no replacement in force is named, the file says so."
last_verified: 2026-12-26
title: "Every answer an agent reads marks a document that is not in force and names what replaced it"
provenance:
  warrant: asserted
  drafted_by: claude-opus-5-6
relations:
  constrains:
    - HW-DR-0115
    - HW-DR-0140
    - HW-DR-0174
  traces_to:
    - HW-DR-0070
    - HW-DR-0086
    - HW-DR-0180
    - HW-OBL-0197
    - HW-IFACE-headwater-generate
    - HW-IFACE-headwater-hook
  governs:
    - engine/crates/query/src/lifecycle.rs
---

# Every answer an agent reads marks a document that is not in force and names what replaced it

## Context

A record that a later record replaced stays in the corpus, because it says why the older choice was made. [Authoring and lifecycle](../spec/authoring-and-lifecycle.md) keeps it as a record that nothing new may depend on. The surfaces that an agent reads did not say so. `headwater route`, `headwater explain`, the read and write hooks and the MCP tools gave the path and the summary of a replaced record. They gave nothing about its state. A generated agent rule file told the agent that the replaced record governs the file, and to read it before an edit ([#2775](https://github.com/headwater-ai/headwater/issues/2775)).

On 2026-12-26, 10 of the 210 documents of this repository with a `governs` edge stood at a terminal state. Each of the 10 had a rule file that called it the governing document.

Three answers were possible. A surface can list the document with a mark. It can mark the document in an answer and leave it out of the rule files. It can leave the document out of every surface.

The owner ruled on 2026-12-26 for the first: always list the document, mark it, and send the agent to the replacement. No measurement shows that the mark changes what an agent does. [HW-OBL-0197](../obligations/0197-a-superseded-document-claims-no-reliance-and-nothing-measures-whether-a-session-honors-that.md) records a trial with 28 of 30 sessions against 26 of 30, and those intervals overlap.

## Decision

**Every pointer carries the state of its document and the documents that replaced it.** The engine reads both one time, in `headwater-query`, and each surface prints the same words. A document that is not live gets one bracket after its summary:

| Document | Bracket |
|---|---|
| Something replaced it | `[superseded: replaced by ACME-DR-0002, docs/decisions/0002-queue.md]` |
| No replacement in force is named, and its state is not a live one | `[deprecated: not live, and no replacement in force is named]` |
| Its state is live, the facet does not admit its state, or it states none | no bracket |

**The engine reads roles and never names.** The state comes from the facet in the `state` role, and the role of the value decides whether it is live. The replacement is the governing end of an edge whose relation declares `on_target.set_state`, with a state that is not live and not initial. A relation that sets a live state puts its target in force, so it replaces nothing. The `succession` family alone does not decide it, because `overrides` is in that family and leaves the document that it overrides in force.

**An edge counts from the moment that its successor leaves the initial state.** [HW-DR-0086](0086-a-reciprocal-half-is-owed-once-its-writer-leaves-its-initial-state.md) reads a document at its initial state in the same way: it owes its target nothing yet. So a replaced document is marked before `headwater check --fix` moves its state. A draft successor replaces nothing.

**A chain names its live end.** When B replaced A and C replaced B, the bracket of A names C. When the chain has no live end, the bracket names the direct successor and adds `, not in force`.

**A rule file for a retired document is a redirect.** A document is retired when something replaced it, or when its state is a terminal one. Its rule file says that the document does not govern the files now, gives the state, and links to the replacement. When no document replaced it by a landed link, the file says that no replacement in force is named. When no replacement is in force, the file gives the state of each one. It then tells the agent to take no rule from any of them. It holds no summary and no copied section, because each one states the old ruling as a fact. A draft keeps its summary and its section, and one sentence gives its state. This changes the body that [HW-DR-0115](0115-an-agent-rules-file-is-a-budgeted-pointer-at-the-copilot-instructions-path.md), [HW-DR-0140](0140-a-codex-agents-md-is-the-agent-rules-pointer-in-each-governed-directory-and-yields-to-a-hand-written-one.md) and [HW-DR-0174](0174-an-agent-rules-projection-may-copy-one-named-section-of-its-source-into-the-rule-file.md) state for such a source.

**No surface leaves the document out, and no route puts the successor in its place.** A replaced record can be the only answer to a question about an old choice. It can also be the only document that governs a file, because the replacement does not always declare the same files. A rule file that disappears then leaves that file with no rule, and nothing says so. A successor that no term of the task reached has no evidence to print, and [HW-DR-0070](0070-the-matched-purposes-take-turns-at-a-route-budget-and-each-pointer-states-what-reached-it.md) asks each pointer to state its evidence.

A shelf index keeps the mark that [HW-DR-0180](0180-a-shelf-index-that-asks-for-it-heads-each-bound-folder-labels-a-document-by-identifier-and-name-and-marks-every-state-that-is-not-live.md) gives it. The text of a related edge does not state the state of the far document, as it does not state the warrant.

**This decision reopens when** a trial shows that agents still act on a marked document. It also reopens when an adopter asks for rule files of live documents alone.

## Consequences

- When a supersession lands, `headwater generate` writes the rule file of the old document again, and `--check` reports the committed copy as stale.
- `json::VERSION` of `headwater-query` is `1.5`. A pointer and an `explain` document each hold `live` and `replaced_by` always, and `state` where the document states one that its facet admits.
- The emitter set went to 3 with this decision, because a rule file of an unchanged corpus can change. The next `headwater generate` in each repository that upgrades writes `.headwater/corpus.json` again.
- The read hook runs `headwater explain` for each path that ends in `.md`, one more run of the engine for each such read. A read of a code file costs what it cost.
- The bracket makes a line longer, so an answer with a small budget of bytes holds less of other text.

**Note of 2026-12-27 (#2404).** The bracket and the rule file said that nothing replaced a document when the engine found no landed link. A missing link does not prove that, so both now say that no replacement in force is named. [HW-DR-0204](0204-a-replaced-document-that-names-no-replacement-is-a-warning-and-no-agent-is-told-that-nothing-replaced-it.md) records the ruling and the warning that goes with it. The table, the summary and the paragraph on a rule file state the new words, and the emitter set is 4. Every other part of this decision stands.
