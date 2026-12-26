---
id: HW-DR-0203
status: current
status_since: 2026-12-27
summary: "`headwater/standard` 6.0.0 binds its `default` language regime on `governed_document` with `controlled: ste-house`, and declares one `agent_rules` entry for each of three tools. One overlay line or block turns each default off, and no payload ships from 5.x."
last_verified: 2026-12-27
title: "The standard package reads the style of prose and writes agent rule files by default, and an overlay turns each one off"
provenance:
  warrant: asserted
  agency: agent
  drafted_by: claude-opus-5-6
  activity: measure+draft
  evidence_basis: reconstructed
  reconstructed_from: "the owner's rulings and the measurements of the adjudication, on #2791 and #2794"
relations:
  constrains:
    - HW-DR-0056
    - HW-DR-0196
  traces_to:
    - HW-DR-0084
    - HW-DR-0117
    - HW-DR-0130
    - HW-DR-0201
    - HW-DR-0202
    - HW-OBL-0166
    - HW-IFACE-headwater-generate
  governs:
    - engine/crates/cli/tests/default_language.rs
    - engine/crates/cli/tests/default_agent_rules.rs
---

# The standard package reads the style of prose and writes agent rule files by default, and an overlay turns each one off

## Context

An adopter who took `headwater/standard` and declared nothing got no style finding and no agent rule file. Each capability waited for a setting that the adopter had to discover. The owner ruled on both on 2026-12-26:

- On the style checks, [#2794](https://github.com/headwater-ai/headwater/issues/2794): "Turn them on. No real adopters yet", and then "turn it all on - they can turn it off if desired". So the ruling covers the four checks of the controlled language and the retired terms.
- On the rule files, [#2791](https://github.com/headwater-ai/headwater/issues/2791): "3 on by default".
- On the version: "6 is fine".

The specification already said that a corpus has a default language regime, and nothing in the engine or in the package made that true. [HW-OBL-0166](../obligations/0166-spec-2-states-a-corpus-wide-default-language-regime-that-no-rule-of-this-engine-reads.md) held that question with two futures. In one, the default becomes real. In the other, the specification drops the claim.

## Decision

**Both defaults are on in `headwater/standard` 6.0.0.** This takes the first future of HW-OBL-0166.

**The package binds the regime, and the engine gains no fallback.** `governed_document` states `language: default`, and the regime states `controlled: ste-house`. The two mechanisms differ in three places:

| | the package binds the regime | the engine falls back to the regime named `default` |
|---|---|---|
| a kind that an adopter declares with `is_a: governed_document` | is read | is read |
| a kind that an adopter declares with no `is_a` | is not read, until it states `language: default` | is read |
| a repository on an older package | does not change | meets new errors when it moves the engine alone |

The third row decides it. A new engine must not fail a corpus whose taxonomy did not move. And the name of a regime must not carry a meaning that no declaration states.

**A kind that names its own regime answers to that regime alone.** The binding is an ordinary one, so the nearest declaration wins.

**Each default has an off switch, and so has each style check.** These are the lines:

| what goes off | the overlay |
|---|---|
| every style check | `remove: [kinds.governed_document.language]` |
| one check of the controlled language | `add: {regimes.language.default.exempt: [<name>]}`, with a name that [HW-DR-0201](0201-a-language-regime-exempts-one-check-of-the-controlled-language-by-name-and-the-four-names-are-a-closed-set.md) lists |
| the retired terms | `remove: [regimes.language.default.retired_terms]` |
| one kind | a regime with `controlled: none`, and `kinds.<kind>.language` that names it |
| the agent rule files | `remove_from.projections` with the three entries |

**The three `agent_rules` entries are the ones that [HW-DR-0202](0202-a-projection-names-the-agent-tools-it-is-for-and-a-repository-takes-the-entries-for-the-tool-it-selected.md) prepared.** Claude Code and no selection take `.claude/rules/{id}.md`, the Copilot CLI takes `.github/instructions/{id}.instructions.md`, and Codex takes `{dir}/AGENTS.md`. An entry names no shelf, so every document with a `governs` edge is a source. <!-- headwater allow=surface.local_path.instructed scope=block until=2027-12-27 reason=false_positive note=paths the package writes into the repository of an adopter -->

**No migration payload ships from 5.x.** A payload moves an address or a value of the adopter, and 6.0.0 moves none. The payload from 4.x keeps its one step, and its range moves to 6.x. A payload with a range from 4.x through 5.x was rejected. It gives an adopter on 5.x a task about the `sequence` facet, which is a different transition.

**5.14.0 is never published.** It states a floor of engine 0.19.0, and that engine refuses it at `headwater taxonomy resolve`. 6.0.0 states `>=0.20.0 <2` and follows 5.13.1 for an adopter.

## Consequences

**Text that passed a strict run can fail after the upgrade.** A contraction, a British spelling and 14 of the retired terms are errors. An existing tree meets many of them. The table gives the new findings on four trees that other teams wrote:

| tree and commit | documents | errors | warnings |
|---|---|---|---|
| `modernisation-platform` at `62c73e700`, decision records | 45 | 66 | 115 |
| `cosmos-sdk` at `88fbe9303`, `docs/architecture` | 63 | 199 | 875 |
| `arduino-cli` at `5a581b949`, its documentation | 19 | 118 | 251 |
| `n8n` at `b0550cb3c`, its agent skills | 35 | 331 | 460 |

**A new repository does not meet them.** One document of each author kind from `headwater new`, in eight selections of bundles, gave no style finding, and each strict run exited 0.

**A repository whose documents govern code gets files that it did not ask for.** `headwater generate --check` fails after the upgrade until somebody runs `headwater generate` and commits the result. A repository where nothing governs code gets no file. Nobody ran an agent on these files, so their effect is unmeasured.

**Each new entry of the shipped list is now a major version**, because a published kind binds the regime. [The taxonomy model](../spec/taxonomy-model.md#the-language-regime-carries-the-terms-that-the-corpus-retired) states the rule. Before 6.0.0, such an entry was a minor.

**A selection of an agent tool now owes a resolve on this package.** `headwater init --harness --for <tool>` leaves the lock stale, and it prints the two commands that are owed.

**This repository takes both out of its own overlay.** Its kinds name `ste_house`, and its rule files keep the names that they had.

**What reopens this.** An adopter who turns the style checks off as a whole, and says that the default was the reason, is evidence against the first half. A measured reading in which the rule files make an agent worse is evidence against the second. One of either reopens that half.
