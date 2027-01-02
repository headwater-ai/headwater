---
id: HW-DR-0192
status: current
status_since: 2026-12-24
summary: "Under `harness: copilot-cli`, `init --harness` writes the agent to `.github/agents/headwater-maintainer.agent.md` and the hook entries to `.github/hooks/headwater.json`, and no file under `.claude/`. Every other repository keeps the paths of Claude Code."
last_verified: 2026-12-25
title: "A repository that selects the Copilot CLI alone gets the agent and the hook entries at the paths of that tool"
provenance:
  warrant: asserted
  agency: agent
  drafted_by: claude-fable-5-2
  activity: draft
  evidence_basis: evidenced
relations:
  constrains:
    - HW-DR-0077
  traces_to:
    - engine/crates/cli/tests/init_harness_for.rs
    - engine/crates/cli/tests/hook_verb.rs
    - engine/crates/cli/tests/init_harness_plugin.rs
---

# A repository that selects the Copilot CLI alone gets the agent and the hook entries at the paths of that tool

## Context

[`headwater init --harness`](../interfaces/headwater-init.md#the-harness-step) writes the agent support of a release into a repository. A repository can [select the one agent tool](../interfaces/headwater-init.md#one-agent-tool) that it uses. The step then writes the files of that tool alone. No decision record stated that selection before this one. The interface contract alone carried it, since [#2575](https://github.com/headwater-ai/headwater/issues/2575).

The owner ruled on 2026-12-17, on [#1648](https://github.com/headwater-ai/headwater/issues/1648), that the entries in `.claude/settings.json` are the Copilot configuration, because the Copilot CLI reads them. [HW-OBL-0232](../obligations/0232-headwater-init-harness-ships-no-hook-and-no-hook-configuration-for-any-harness.md) records that ruling, and the amendment of 2026-12-23 in [HW-DR-0077](0077-the-consumer-surface-is-what-an-adopter-receives-runs-and-must-have-installed-and-it-is-a-closed-and-declared-list.md) repeats it. So a repository that selected `copilot-cli` got seven files, and two of the seven were under `.claude/`. The two were the maintainer agent and the settings file with the hook entries.

[#2692](https://github.com/headwater-ai/headwater/issues/2692) reports what those two files cost a team that uses the Copilot CLI alone. A reader sees a folder with the name of a tool that the team does not use. The reader takes the two files for leftovers and deletes them. The agent and every hook then stop, and nothing reports it.

The adopter measured the paths that the Copilot CLI documents as its own, with Copilot CLI 1.0.129 on 2026-12-24. The repository held no `.claude/` folder. The agent was at `.github/agents/headwater-maintainer.agent.md`. The same hook entries were in `.github/hooks/headwater.json`, in the form `{"version": 1, "hooks": {…}}`. Each of the six entries of that release ran, the engine got the field names that Claude Code sends, and its answers reached the model. The tool offered the agent and dispatched it.

This project then ran two sessions of Copilot CLI 1.0.129 on 2026-12-24, over files that the step itself wrote. [Harness support](../spec/harness-support.md#the-support-table) records them. All seven entries ran from `.github/hooks/headwater.json`, a raw write of a new document was refused, and the tool dispatched the agent from `.github/agents/`.

Two paths can hold the hook entries of the Copilot CLI: `.github/hooks/headwater.json` and `.github/copilot/settings.json`. The issue offered both.

## Decision

**A repository that selects `copilot-cli` alone gets the agent and the hook entries at the paths of the Copilot CLI, and no file under `.claude/`.** The owner ruled on 2026-12-24, on #2692, in answer to the two questions of the issue: "1- yes. 2 - the former". The first answer reverses the ruling of 2026-12-17 for a repository that states `harness: copilot-cli`. The second answer chooses `.github/hooks/headwater.json` over `.github/copilot/settings.json`. The owner gave no reason for the choice of path, and this record gives none.

**The agent goes to `.github/agents/headwater-maintainer.agent.md`.** It holds the bytes, the record line and the digest of the file that another repository gets at `.claude/agents/headwater-maintainer.md`. One text has two places, and one repository never gets both from the step.

**The hook entries go to `.github/hooks/headwater.json`.** The file is one JSON object: `"version": 1`, and then `hooks`, which holds the seven entries under the event names of Claude Code. Each `command` was the command of the settings file, byte for byte, until the amendment of 2026-12-25 below. That is the form that the adopter measured. The step merges into this file as it merges into the settings file, so an entry of the adopter stays.

**Every other repository keeps the ruling of 2026-12-17.** With no `harness` line, with `claude-code` and with `codex`, the step writes the paths that it wrote before. A repository that uses Claude Code and the Copilot CLI selects `claude-code`, and the Copilot CLI reads those files under `.claude/`.

**A selection removes the copies of the other place.** The rule for a left-out copy already exists, and it covers this move. Under `copilot-cli`, the step removes the agent under `.claude/` where it wrote that file and nobody edited it. It also takes its hook entries out of `.claude/settings.json`. Under `claude-code` and `codex`, it does the same with the two files under `.github/`. With no selection, the step removes nothing.

## Consequences

A team that uses the Copilot CLI alone holds no folder with the name of another tool. So no reader takes a file of the set for a leftover.

A `copilot-cli` repository runs `headwater init --harness` one time after the upgrade. The step writes the two files under `.github/`. It removes the two copies under `.claude/`. `init --harness --check` fails until then, because it reads the new paths.

One thing does not move with this record, and the interface contract states it: `.mcp.json` stays at the root under every selection. The amendment of 2026-12-25 below moved the two other things that this list held.

**Amended 2026-12-25: the file that extends the hooks moves too, and the plugin reads the hook file.** [#2692](https://github.com/headwater-ai/headwater/issues/2692) asked for both, and the build of that issue made three choices that no owner ruling states. Each one has its reason here.

1. **The place is `.github/hooks/lib.local.sh`.** It is the directory of the file that holds the entries, so the line "define hw_engine in lib.local.sh beside these hooks" is true as written. The Copilot CLI reads `.github/hooks/*.json`. One session of Copilot CLI 1.0.129 on 2026-12-25 ran the entries with a `lib.local.sh` in that directory. The tool printed no warning about the file.
2. **Each selection has one place, and there is no second one to fall back to.** Under `copilot-cli`, the entry and the verb read `.github/hooks/lib.local.sh` and never `.claude/hooks/lib.local.sh`. A second place would keep a `.claude` path in each command of the hook file. So each `command` of the hook file now names the other directory. Each of the six commands that call the verb also sets `HEADWATER_HOOK_FOR=copilot-cli` on that call, which tells the verb the directory that the entry read. The entry on `SessionStart` calls no verb, so it differs in the directory alone. A `copilot-cli` repository that keeps the file under `.claude/hooks/` must move it. The step and the check each print one line while that file is there, and the step never moves it.
3. **An entry of the plugin reads `.github/hooks/headwater.json` only where `COPILOT_CLI` has a value.** Claude Code does not read that file. A person can open a `copilot-cli` repository in Claude Code with the plugin enabled, and the hooks of the plugin must run there. Under the Copilot CLI, the entry ends where the hook file calls the same moment, so each moment runs one time.

No release held the hook file before this amendment. So no released command of the hook file names `.claude/hooks`, and the step replaces the commands that a build between the two changes wrote.

**Amended 2026-12-26: four sentences of this record assume that each path is a file of its own.** A repository can make two of the JSON paths one file, with a symbolic link. [#2717](https://github.com/headwater-ai/headwater/issues/2717) found that layout, and the build of that issue supports it. No owner ruling states the choice. Where a link joins the paths, read the four sentences with these limits:

- "No file under `.claude/`": the step names no such path. But a selected path can be a link to the settings file. The step then writes through the link, and it makes that file when it is absent.
- "It also takes its hook entries out of `.claude/settings.json`": the entries stay where that path is a link. They also stay where a selected path leads to the same file.
- "Claude Code does not read that file": it reads the hook file where the settings path is one file with it.
- "Each moment runs one time": the settings file can keep the hook entries of an earlier selection. The Copilot CLI then finds each hook in two files.

[The interface contract](../interfaces/headwater-init.md#the-harness-step) states the layout and what a person does about it.

**Amended 2026-12-28: the agent of the Copilot CLI has no `effort` line.** The Decision says that this file "holds the bytes, the record line and the digest" of the copy for Claude Code. Read that sentence as true of the text without `effort`. [#2553](https://github.com/headwater-ai/headwater/issues/2553) reports that the Copilot CLI does not read `effort` and writes a warning for it at each start. No owner ruling states the choice. The step leaves out the `effort` line and the comment about it. The record line holds the digest of the text that is left. One source text remains, and the step makes both copies from it. The folder that `--plugin` writes keeps the line, because Claude Code reads that folder too.

**Amended 2027-01-02: the folder that `--plugin` writes holds both copies of the agent.** Read the last sentence of the amendment of 2026-12-28 as true of the copy for Claude Code alone ([#3007](https://github.com/headwater-ai/headwater/issues/3007)). Claude Code applies `effort` from the agent of a plugin, so that line has an effect there and the step does not remove it. Each tool now has its own manifest in the folder, and through it each one reads its own copy. The copy for the Copilot CLI has no `effort` line. No owner ruling states the choice. [The agent plugin](../interfaces/headwater-init.md#the-agent-plugin) states which tool reads which file.

The Codex configuration that HW-OBL-0232 owes meets the same rule. A file of one tool goes to the path that this tool documents as its own. A repository with no selection is the exception that the ruling of 2026-12-17 keeps.

A release of the Copilot CLI that stops reading one of the two paths reopens this record. `engine/crates/cli/tests/init_harness_for.rs` holds what the step writes, and no test holds what the tool reads.
