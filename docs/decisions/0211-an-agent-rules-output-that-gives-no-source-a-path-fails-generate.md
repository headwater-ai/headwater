---
id: HW-DR-0211
status: current
status_since: 2027-01-02
summary: "An agent_rules output that names neither `{name}` nor `{id}`, or that holds `{dir}` in any template but `{dir}/AGENTS.md`, fails `generate` and `generate --check`. The closing sentence names the declaration. Every other projection is still written, and the number of sources does not matter."
last_verified: 2027-01-02
title: "An agent_rules output that gives no source a path fails generate"
provenance:
  warrant: asserted
  agency: agent
  drafted_by: claude-opus-5-6
  activity: draft
  evidence_basis: reconstructed
  reconstructed_from: "the owner's ruling of 2027-01-02 on #2500, and the adjudication and the measurements of #2500"
relations:
  constrains:
    - HW-DR-0171
  traces_to:
    - HW-IFACE-headwater-generate
    - HW-DR-0140
  governs:
    - engine/crates/generate/src/agent_rules.rs
---

# An agent_rules output that gives no source a path fails generate

## Context

[HW-DR-0171](0171-an-agent-rules-output-names-each-source-by-its-stem-folder-or-identifier-and-a-source-with-no-path-of-its-own-fails-generate.md) fails `generate` for a source that the output cannot give a path of its own. It left one case open. An output that names neither `{name}` nor `{id}` gives no source a path, and that record says that it "does not change its exit status". So the command wrote no rule file, printed one line and exited 0.

Engine 0.23.0 showed the cost on an export of this repository on 2027-01-02. One `agent_rules` output was replaced for each run. The table gives the exit status of `generate` and of `generate --check`.

| Output | `generate` | `generate --check` |
|---|---|---|
| `.claude/rules/all.md` | 0 | 0 |
| `{dir}/CLAUDE.md` | 0 | 0 |
| `{dir}/{name}.md` | 0 | 0 |

Thus 3 of 3 refused outputs passed. `headwater conformance` read `projections.current` as met for the third one.

The owner answered the question of [#2500](https://github.com/headwater-ai/headwater/issues/2500) on 2027-01-02. The ruling is: "yes, fail: an agent_rules output that names neither {name} nor {id} fails generate and generate --check".

## Decision

**An `agent_rules` output that names neither `{name}` nor `{id}` fails `generate` and `generate --check`.** Each one exits 1. The output `{dir}/AGENTS.md` is the one exception, as in HW-DR-0171. This is the ruling of the owner, and `{dir}/CLAUDE.md` is one of the outputs that it covers.

**An output that holds `{dir}` in any other template fails in the same way, `{dir}/{name}.md` included.** The ruling of the owner does not name this case, because that output does name each source. The adjudication of #2500 added it. [HW-DR-0140](0140-a-codex-agents-md-is-the-agent-rules-pointer-in-each-governed-directory-and-yields-to-a-hand-written-one.md) refuses the output and states no exit status. The result is the same: no source gets a file. The reason of HW-DR-0171 therefore applies, which is that a gate does not stay green while a source gets no file.

**The fault is in the declaration, and the number of sources does not change it.** The run fails where the declaration has one source and where it has none. With one source, a fixed name would work only until a second document governs a path.

**The closing sentence names the declaration.** It gives the index, as `projections.<i>`, and the output. It tells the reader to write an output that holds `{name}` or `{id}` and no `{dir}`, or exactly `{dir}/AGENTS.md`. It does not tell the reader to run `headwater generate`, because that run fails again. Where a source of another declaration also has no path of its own, the sentence names the two faults.

**The failure is not a refusal before the first write.** Where no other failure refuses the run, the command writes every other projection and then exits 1, as HW-DR-0171 rules for a source. A marked file that an earlier run wrote for the declaration, under a different output, is an orphan. An orphan still refuses the run before the first write.

## Consequences

This record replaces one statement of HW-DR-0171, which is that such a declaration does not change the exit status. Every other rule of that record stands.

An adopter with such a declaration goes from a green gate to a red one on the upgrade. That gate passed while the declaration wrote nothing, so no rule file is lost. The remedy is one change to the output.

`headwater conformance` reads `projections.current` as a gap for such a declaration, and the gap names it. The gap also says that `headwater generate` fails until the output changes, because the fix line of that rule tells the reader to run it.

`taxonomy validate` and `taxonomy resolve` still accept the output. The ruling is on `generate`, and a refusal there would stop every verb that reads the lock.

No byte of an output changes, so the emitter set does not change. This repository declares one `agent_rules` output, `.claude/rules/{name}.md`, and it passes.
