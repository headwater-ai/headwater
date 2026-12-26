---
id: HW-DR-0202
status: current
status_since: 2026-12-26
summary: "`harness: [<tool>...]` on an `agent_rules` projection names the tools it is for. A resolve drops each entry that does not name the tool of the `harness:` line, and `unselected` stands for no line. The rule files of a package use `{id}`, with 2048 bytes for one file and 196608 in all."
last_verified: 2026-12-26
title: "A projection names the agent tools it is for, and a repository takes the entries for the tool it selected"
provenance:
  warrant: asserted
  agency: agent
  drafted_by: claude-opus-5-6
  activity: measure+draft
  evidence_basis: reconstructed
  reconstructed_from: "the owner's ruling and the measurements of the adjudication, both on #2791"
relations:
  constrains:
    - HW-DR-0115
  traces_to:
    - HW-DR-0192
    - HW-DR-0185
    - HW-DR-0171
    - HW-IFACE-headwater-generate
  governs:
    - engine/crates/resolve/src/tool.rs
    - engine/crates/resolve/tests/tool.rs
    - engine/crates/cli/src/harness_selection.rs
    - engine/crates/cli/tests/harness_projection.rs
---

# A projection names the agent tools it is for, and a repository takes the entries for the tool it selected

## Context

The owner ruled on 2026-12-26 that the standard package writes agent rule files by default. The words are "3 on by default", and [#2791](https://github.com/headwater-ai/headwater/issues/2791) carries the ruling.

A package has one list of projections for every adopter, and each agent tool reads its rules from a folder of its own. A repository states its tool in one line of `.headwater/taxonomy.yml`, such as `harness: copilot-cli`. Before this record, `headwater init --harness` alone read that line. So an entry for Claude Code in the package puts files under `.claude/` in a repository that selected the Copilot CLI. [HW-DR-0192](0192-a-repository-that-selects-the-copilot-cli-alone-gets-the-agent-and-the-hook-entries-at-the-paths-of-that-tool.md) keeps that folder out of such a repository, and the tool there reads none of the files.

The adjudication of the issue also measured two defaults that a package cannot take from [HW-DR-0115](0115-an-agent-rules-file-is-a-budgeted-pointer-at-the-copilot-instructions-path.md):

| what the package would state | what it does to an adopter |
|---|---|
| an output with `{name}` | two documents with one file stem make `generate --check` exit 1. An overlay that already declares `.claude/rules/{name}.md` does not resolve |
| 600 bytes for one file and 8192 in all | the budget withholds about 145 of the 158 rule files that this repository had |

## Decision

**A projection takes `harness`, a list of the tools that it is for.** The set is closed: `claude-code`, `copilot-cli`, `codex` and `unselected`. The meta-schema moves from 0.29.0 to 0.30.0, and the member is optional. An entry that does not state it is for every repository, so no output moves with the engine.

**`unselected` stands for a repository with no `harness:` line.** It is a value of the list and never of the line. Without it, a package cannot say what a repository that named no tool gets. The two other answers are every form, which writes `AGENTS.md` into source folders that nobody offered, and no form, which is no default.

**A resolve keeps the entries for the selected tool.** It drops the others after every overlay operation and before any reader of the list. So an overlay can `remove_from` an entry for a tool that is not selected, and two entries for two tools can name one output. `taxonomy diff` and `taxonomy migrate` resolve their candidate in the same way, so a diff counts the files of the selected tool alone.

**A published package keeps every entry.** A publisher selects no tool for its adopters. The reader that a publish runs sees the full list, so it refuses two entries with one output there. A package that wants one output for two tools names both tools in one entry.

**The lock records the selection, and only where a projection names a tool.** The line is `harness:`, outside the digest, as `corpus_namespace:` is ([HW-DR-0185](0185-the-consumer-declaration-states-the-corpus-namespace-and-an-x-key-belongs-to-the-adopter.md)). `taxonomy.lock.stale` compares it with the declaration, because the declaration is no source of the lock. Every other lock keeps its bytes.

**A `harness:` value that names no tool is refused at a resolve only where a projection names one.** Elsewhere the value decides nothing. A repository that passes with such a value continues to pass.

**The member is for an `agent_rules` alone.** `taxonomy resolve` and `taxonomy validate` refuse it on another kind, and they refuse an empty list and a tool named twice. A refused entry is never dropped, so the refusal is the same under every selection.

**The rule files of a package use `{id}` and a budget of 2048 and 196608 bytes.** Each governing document has an identifier, and no two documents share one. The two figures are the ones that the owner set for this repository in [#2198](https://github.com/headwater-ai/headwater/issues/2198) and [#2579](https://github.com/headwater-ai/headwater/issues/2579). An `AGENTS.md` holds an entry for each document that governs its folder, so it takes 8192 bytes for one file. This amends the 600 bytes and the 8 KB that HW-DR-0115 suggests for a package.

## Consequences

**No package states the member with this record.** The three entries of the standard package are a later change of the same issue, in a new version of the package. That change is [HW-DR-0203](0203-the-standard-package-reads-the-style-of-prose-and-writes-agent-rule-files-by-default-and-an-overlay-turns-each-one-off.md).

**A change of the selection is a change of the resolved taxonomy.** After an edit of the line, a repository runs `headwater taxonomy resolve` and `headwater generate`. `headwater init --harness` prints that when the lock is for another tool. `generate` names each file of the earlier tool that is still there, and a person deletes it.

**An entry that a resolve drops gets no further check in that repository.** A budget or an output that the engine refuses is then found where the tool is selected, or where the package is published.

**A package that states the member needs an engine that knows it.** An earlier engine refuses the package at `headwater taxonomy resolve`, because its meta-schema does not declare the member.
