---
id: HW-DR-0171
status: current
status_since: 2026-12-16
summary: "An agent_rules output names a source by `{name}`, `{folder}` and `{id}`. Validate refuses every other placeholder. A source that the template cannot give a path of its own gets no file, and `generate` and `generate --check` exit 1 and name it. A budget prune, a Claude Code pattern with a brace and the root of an AGENTS.md stay report lines"
last_verified: 2026-12-16
title: "An agent_rules output names each source by its stem, folder or identifier, and a source with no path of its own fails generate"
provenance:
  warrant: asserted
  agency: agent
  drafted_by: claude-opus-5-5
  activity: measure+draft
  evidence_basis: evidenced
relations:
  constrains:
    - HW-DR-0115
  governs:
    - engine/crates/generate/src/agent_rules.rs
  traces_to:
    - HW-IFACE-headwater-generate
---

# An agent_rules output names each source by its stem, folder or identifier, and a source with no path of its own fails generate

## Context

[HW-DR-0115](0115-an-agent-rules-file-is-a-budgeted-pointer-at-the-copilot-instructions-path.md) names each rule file by `{name}`, the file stem of its source. When two sources have one stem, the emitter writes neither file and does not overwrite. That refusal was a line of "what this verb does not write, and why", and nothing else. `generate`, `generate --check` and `check` all exited 0.

An adopter measured the cost at engine 0.12.0 ([#2462](https://github.com/headwater-ai/headwater/issues/2462), adopter note R38). Their monorepo keeps one technical specification in each component folder, and each file is `technical.md`. The projection wrote 0 rule files for 32 of 32 specifications, and every gate stayed green. The template also had no other way to separate the sources. An output that held `hw-{id}` was refused, because it held no `{name}`. An output that held `{component}` wrote the text `{component}` into the file name, because the emitter replaced `{name}` and nothing else.

The owner put the adopter's findings R27 to R40 into this run on 2026-12-16, in a comment on the issue.

## Decision

**An `agent_rules` output has three placeholders.** `{name}` is the file stem of the source. `{folder}` is the name of the directory that holds the source, so `docs/specifications/a/technical.md` gives `a`. `{id}` is the identifier of the source. The emitter fills each one before it places a path under a subfolder root. So [HW-DR-0128](0128-a-corpus-root-in-a-subfolder-writes-its-agent-rules-under-the-harness-directory-at-the-top-level.md) writes the same bytes for an output that holds only `{name}`.

**An output must hold `{name}` or `{id}`, except the output `{dir}/AGENTS.md`.** `{folder}` alone does not qualify, because two sources in one folder give one path.

**`taxonomy validate` and `taxonomy resolve` refuse every other placeholder in an `agent_rules` output.** The refusal names `projections.<i>.output`, the placeholder, and the three that the output accepts. Before this record, such a placeholder was text in the file name. `{dir}` stays admitted at that stage, and [HW-DR-0140](0140-a-codex-agents-md-is-the-agent-rules-pointer-in-each-governed-directory-and-yields-to-a-hand-written-one.md) still limits it to the whole template `{dir}/AGENTS.md`.

**A source that the template cannot give a path of its own fails the run.** There are three causes:

1. Two or more sources of one declaration have one path. HW-DR-0115 still writes neither file.
2. The template holds a placeholder that the source cannot fill. A source at the root of the corpus has no `{folder}`. A source with no identifier has no `{id}`. An identifier that holds `/` or `\`, or starts with `.`, does not fill `{id}`, because it is not one file name.
3. Two declarations name one path, as #2111 found. Neither writes it.

`generate` writes every other rule file and then exits 1. `generate --check` exits 1 too, so the two still agree. Each run names every such source by its path. The last sentence tells the reader to change the output template, for example with `{folder}` or `{id}`, or to rename a source. It does not tell the reader to run `headwater generate`, because that run fails in the same way. This failure is not a refusal before the first write. One collision does not cost an adopter every other rule file.

**Three withheld rules stay report lines, and do not fail the run.**

- A rule that the budget withholds. HW-DR-0115 designs that withholding, and `projection.budget.exceeded` in `headwater check` reports it. The issue accepts "a finding reports it" as its bar.
- A Claude Code rule that a pattern with `{` or `\` withholds ([HW-DR-0124](0124-a-claude-code-rule-file-is-the-agent-rules-pointer-under-claude-rules-with-a-translated-paths-list.md)). Its remedy is a change to a pattern and not to a template, and HW-DR-0124 records the exit 0 on purpose.
- A pattern that maps to the root in the `{dir}/AGENTS.md` form, and a file that yields to a hand-written one (HW-DR-0140).

## Consequences

An adopter whose sources share one stem writes `.github/instructions/hw-{folder}-{name}.instructions.md`, and two files named `technical.md` in the folders `a` and `b` give two rule files. A gate that was green while it wrote nothing is now red until the template separates the sources.

A placeholder for a facet value, such as `{component}`, was the adopter's third request. It is a later extension, and this record does not admit it. Validate now refuses it, so a later engine can admit it without a change to a file that an earlier engine wrote.

A declaration whose output names neither `{name}` nor `{id}` is still a line of "what this verb does not write, and why". That refusal names a declaration and no source, and this record does not change its exit status.

This repository declares one `agent_rules` output, `.claude/rules/{name}.md`. It has no two sources with one stem, so the change moves no committed rule file here.
