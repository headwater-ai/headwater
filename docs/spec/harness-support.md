---
id: HW-SPEC-harness-support
status: current
status_since: 2026-09-06
summary: The eleven capabilities a harness supplies at the four moments, stated once for every harness, and the recorded support of Claude Code, GitHub Copilot and OpenAI Codex.
last_verified: 2026-09-09
doc_type: design_spec
title: "Harness support"
provenance:
  warrant: accepted
  agency: mixed
  drafted_by: claude-fable-5
  activity: draft
  accepted_by: j.baxter
  evidence_basis: evidenced
relations:
  builds_on: [HW-SPEC-the-recorder-contract]
  traces_to:
    - HW-SPEC-ai-integration
    - HW-DR-0192
  governs:
    - .claude/settings.json
    - .claude/hooks/fixtures.sh
    - .claude/hooks/fixtures-live.sh
    - AGENTS.md
---

# Harness support

[AI integration](ai-integration.md#the-four-moments) names the four moments at which a corpus serves an agent. [The hook contract](ai-integration.md#the-hook-contract-and-what-a-hook-cannot-bind) states what a position passes, what it returns, and what it binds, which is nothing. Both are written against this engine and against no harness. What a particular harness offers at each moment is a fact about that harness, and it moves on the vendor's cadence. This part holds that record in one place, so that a change in a harness moves one table here and no sentence of [AI integration](ai-integration.md).

The reader is a person who binds this engine to a harness, including a harness this repository does not run. The capability vocabulary is the half that holds still. The support table is the half that a vendor moves.

## What a harness is

A **harness** is the program that runs an agent against a checkout. It brokers three things, and every capability below is a claim about one of them. It decides what context the model reads without asking. It hands control to configured scripts at fixed positions in its loop, and takes it back. It keeps the register of what a person, or the model, invokes by name.

A harness is not one program per vendor. "Copilot" names an IDE integration, a terminal program, a hosted coding agent, a code reviewer and a completion engine. Each of the five supports a different subset of the table. A support claim therefore names a surface, and a claim that names only a vendor compresses real variance. The table below carries one column per vendor and states, in the notes, where the surfaces of one vendor disagree.

## The eleven capabilities

Eleven capabilities cover the integration this engine asks for. Three carry context to the model, four intercept the loop, three are invoked by name, and one is a protocol rather than a harness feature. Each entry states which moment of [AI integration](ai-integration.md) it serves, and the terms the harness must meet. The terms are the hook contract's vocabulary: what the harness passes, and what it does with what comes back.

### Context: standing, scoped, injected

**C1 — standing context.** A file the harness reads whole into every session, with no action from the model. It carries the conventions and the one directive that [names a skill before any description competes](ai-integration.md#how-a-skill-reaches-an-agent-and-what-nothing-does). The terms: the file lives in the checkout, and the harness reads it at session start. It costs its size on every request, which is why [AI integration](ai-integration.md) prices it against the subagent.

**C2 — scoped context.** Instructions attached only when work touches a matching path, which is [read-time rule loading](ai-integration.md#read-time-rule-loading). The terms: the checkout declares which file covers which paths, and the harness attaches on match. A harness offers this as a glob a rule file declares, or as a file per directory. A projection follows whichever shape the harness reads. Either way the attached files are generated projections of canonical documents under a declared size budget, which [AI integration](ai-integration.md) requires. None of them is a second authored copy of a rule.

**C3 — injected context.** A position that runs when a prompt is submitted, whose output joins the model's context before the model acts. It serves [intent-time routing](ai-integration.md#intent-time-routing). The terms: the harness passes the prompt as text, and it returns standard output to the model. Claude Code and Codex return plain text verbatim. Copilot reads only one JSON object, and it returns the string of its `additionalContext` member. Silence is a result that costs nothing, because a wrong pointer costs more than a missing one.

### Interception: refusal, advisory, gate, read advisory

**C4 — write refusal.** A position before a tool call that can deny the call with a reason the agent reads. It serves backfill at the [write moment](ai-integration.md#write-time-hooks): a raw write of a new document is refused, and the refusal names `headwater new`. The terms: the harness passes the tool name and the one path, and a denial carries prose. The harness gives that prose to the agent rather than to a log.

**C5 — write advisory.** A position before a tool call that edits a file, which adds context and blocks nothing. It serves impact detection. It comes before the edit, so the agent reads the governing set while the change is still a plan. The same position names a path that the governed scope admits and that no document governs. It then prints the front-matter lines that declare the edge, and it writes nothing. Where a target written as the path names another path, it [prints the reason in place of those lines](../interfaces/headwater-route.md). This needs no second binding, because `headwater route` answers both cases in one call. The terms: the harness passes the tool name and the one path, and it gives the added context to the agent without a decision. The posture is the substance: [AI integration](ai-integration.md) keeps it advisory, because a blocking gate trains the reflex answer that destroys the signal.

C5 also names a derived artifact, which is a file that a producer writes. It has two moments. At the edit moment, the `PreToolUse` position on `Write|Edit` runs `headwater hook write`. That moment adds a part that names the row and the treatment of the record, and the command that rebuilds the file. At the conflict moment, the `PostToolUse` position on `Bash` runs `derived.sh`. A merge, a rebase, a cherry-pick or a revert that stops on a conflict is a shell call. So the session hears of the conflict on that call, and it names each unmerged file that a producer writes. Both positions read `headwater derived` through one reader in `lib.sh`. The conflict position is bound on Claude Code alone. For Copilot and Codex, the name of the shell tool on a `PostToolUse` payload is not measured. The first cost measurement is from 2026-09-27, with the `dev-release` engine, over six runs at a load average near 28. A shell call with no merge cost 8 to 9 ms. On that call the position reads the payload with the engine and then tests the merge state. It runs `headwater derived` only inside a stopped merge. A shell call inside a stopped merge cost 20 to 21 ms. One run of `headwater derived` over this corpus cost 32 ms, and each call of the write hook pays that once. That call cost 365 to 440 ms at the same load.

**C11 — read advisory.** A position before a tool call that reads a file, which adds context and blocks nothing. It serves the [read moment](ai-integration.md#read-time-rule-loading) with the pointers that C5 names. A session then hears the governing set when it opens a file, and not only when it changes one. It is not C2: C2 attaches a generated rule file on a glob, and C11 is a hook position that calls `headwater route`. For a document, it also calls `headwater explain`, to say when that document is not in force. The terms are the terms of C5, and the tool is the read tool of the harness. It has the number 11 so that no earlier number moves.

The cost of C11 is paid on every read. `.claude/hooks/fixtures-live.sh` times the whole hook with no harness. The first measurement is from 2026-09-24, on this corpus, with the `dev-release` engine and a warm cache. One read cost 69 to 78 ms, over six runs on each of three paths. On 2026-09-26 one read of `.claude/hooks/write.sh` cost 232 to 237 ms over six runs, on a host at a load average near 60. The hook before #953, at the same load, cost 197 to 207 ms. The difference is the pointers that the hook now reads from `route --json` one member at a time.

**C6 — turn gate.** A position at the end of a turn that can refuse the end and hand the agent a report. It serves the [review moment](ai-integration.md#review-time-checks). A binding calls the commit gate itself, so what stops a turn and what stops a commit stay one file. The terms: a blocking verdict that carries the report, and a flag that says the gate already blocked this turn. A gate with no such flag is a loop.

### Invocation: commands, skills, agents

**C7 — commands.** A procedure a person invokes by name. The workflow commands of this repository include the build-order iteration, the stacked run, and the board review. The terms: a file per command in the checkout, and the harness offers it under the name the file carries.

**C8 — skills.** An instruction package the model selects by description, which [AI integration](ai-integration.md) grades as [scent](ai-integration.md#scent-is-the-thing-being-engineered) and measures rather than trusts. The terms: a directory per skill in the checkout, a description the harness serves to the model, and loading on selection rather than always.

**C9 — isolated agents.** A scoped instruction set that runs in its own context and reports back, which is what keeps the always-on prompt small. The terms: a file per agent in the checkout, and an isolated context per run.

### The protocol surface

**C10 — tools.** The [MCP server](ai-integration.md#agent-surfaces) is the one surface that is not harness work at all, because the protocol is the point of the protocol. What varies per harness is registration. Either the checkout declares the server, so that every session of that repository gets it, or only the operator's personal configuration can. A checkout that cannot register its own server has the tools only where every operator has done the same work once each.

## What every binding owes, whatever the harness

Four terms hold for a binding to any harness, and the first three restate the hook contract at this altitude.

- **A binding calls a verb that ships, and carries no rule of its own.** Two entry points to one answer are two answers as soon as one drifts. For the five shipped moments that verb is [`headwater hook`](../interfaces/headwater-hook.md).
- **A binding fails open, even where the harness fails closed.** Copilot's documentation makes an erroring pre-tool hook deny the call. On such a harness the binding catches every failure of its own. A missing engine, or an unparseable input, must never deny an edit that the positions below already hold.
- **A binding binds nothing, and the position under it does.** The commit gate and the CI job hold every change, no cell of the table below reaches either, and a column prices earliness alone.
- **A fixture suite drives every position over recorded input, including every refusal.** `.claude/hooks/fixtures.sh` is the reference: a hook that has refused nothing is a hook that nobody has seen work.

## The support table

The Claude Code column is bound in `.claude/`. Two suites hold it: `.claude/hooks/fixtures.sh` for the positions, and `.claude/skills/fixtures.sh` for the skills. The Codex and Copilot rows for C3 through C6 bind the same way, in `.codex/hooks.json` and `.github/hooks/*.json`, and `.claude/hooks/fixtures.sh` holds their cases too. `.claude/hooks/fixtures-live.sh` reruns the live confirmation against a real install of each harness, and nothing gates on it, the same posture as `headwater probe`. The remaining cells of both columns are read from vendor documentation dated 2026-08-25, and no fixture holds them. The Claude Code C2 cell is read from [the Claude Code memory page](https://code.claude.com/docs/en/memory), dated 2026-12-01 UTC, and no fixture holds it either. The Codex C2 cell is read from [the Codex `AGENTS.md` page](https://learn.chatgpt.com/docs/agent-configuration/agents-md), read on 2026-12-07 UTC+10, and no fixture holds it. The Copilot C8 and C10 cells and the Codex C9 and C10 cells were read again on 2026-12-22, and no fixture holds them. Their sources are the [Copilot CLI command reference](https://docs.github.com/en/copilot/reference/copilot-cli-reference/cli-command-reference), [the Copilot CLI MCP page](https://docs.github.com/en/copilot/how-tos/copilot-cli/customize-copilot/add-mcp-servers), [the Codex subagents page](https://learn.chatgpt.com/docs/agent-configuration/subagents) and [the Codex MCP page](https://learn.chatgpt.com/docs/extend/mcp).

A live run against copilot-cli 1.0.83 confirmed every Copilot case in `fixtures-live.sh` on 2026-09-09. Its own reachability probe and per-case timeout undercounted a working install. A trivial prompt took 44 seconds to answer, well past the 30-second probe. A live install then read as unreachable. Every case skipped in silence. The suite now waits 90 and 180 seconds, not 30 and 100.

| Capability | Claude Code | GitHub Copilot | OpenAI Codex |
|---|---|---|---|
| C1 standing context | `CLAUDE.md` | `.github/copilot-instructions.md`, and it reads `AGENTS.md` | `AGENTS.md` |
| C2 scoped context | `.claude/rules/*.md`, with a `paths` glob list, written by an `agent_rules` projection ([HW-DR-0124](../decisions/0124-a-claude-code-rule-file-is-the-agent-rules-pointer-under-claude-rules-with-a-translated-paths-list.md)) | `.github/instructions/*.instructions.md`, with an `applyTo` glob | an `AGENTS.md` in the directory it covers, read from the project root down to the working directory, written by an `agent_rules` projection ([HW-DR-0140](../decisions/0140-a-codex-agents-md-is-the-agent-rules-pointer-in-each-governed-directory-and-yields-to-a-hand-written-one.md)) |
| C3 injected context | `UserPromptSubmit` hook | `userPromptSubmitted` hook | `UserPromptSubmit` hook |
| C4 write refusal | `PreToolUse`, deny with a reason | `preToolUse`, deny with a reason, and an erroring hook denies | `PreToolUse`, exit 2 with the reason on standard error |
| C5 write advisory | `PreToolUse`, added context and no decision, and `PostToolUse` adds one line when the edit left a governing edge suspect. `PostToolUse` on `Bash` names a derived artifact that a stopped merge left in conflict | `preToolUse`, and whether it gives added context to the agent is not measured | `PreToolUse`, and whether it gives added context to the agent is not measured |
| C11 read advisory | `PreToolUse` on `Read`, bound and held by `.claude/hooks/fixtures.sh`, and whether the agent receives the added context is not measured live | not bound: the name of the read tool is not measured, and `.claude/hooks/fixtures-live.sh` records it | not bindable: Codex reads a file through its shell, and a shell call reaches no read matcher |
| C6 turn gate | `Stop`, exit 2 blocks the turn | `agentStop`, `decision: block` on the CLI and the cloud agent, and the IDE's `Stop` cannot block | `Stop` is documented, and whether it blocks is not |
| C7 commands | `.claude/commands/*.md` | `.github/prompts/*.prompt.md` | `~/.codex/prompts/*.md`, personal rather than repository configuration |
| C8 skills | `.claude/skills/*/SKILL.md` | `.github/skills/`, and it reads `.agents/skills/` and then `.claude/skills/`, and the first skill of a name wins | `.agents/skills/`, selected by name in the composer |
| C9 isolated agents | `.claude/agents/*.md` | `--agent <name>` reads `.claude/agents/<name>.md` directly, and the `task` tool dispatches a persona from `.github/agents/*.agent.md` where the checkout holds no `.claude/agents/` | `.codex/agents/*.toml` in the checkout |
| C10 tool registration | `.mcp.json` in the checkout | `.mcp.json` or `.github/mcp.json` on the CLI, in a trusted folder, a workspace file in the IDE, and repository settings for the cloud agent | `[mcp_servers]` in `config.toml`, operator configuration, or in `.codex/config.toml` of a trusted project |
| position registration | `.claude/settings.json` | `.github/hooks/*.json`, in a trusted folder on the CLI, and the CLI and the IDE also read `.claude/settings.json` | `.codex/hooks.json`, or `~/.codex/hooks.json`, behind a feature flag that ships on |

The binary writes the files of the C8 cells, and of the C9 cells of Claude Code and Copilot. [`headwater init --harness`](../interfaces/headwater-init.md#the-harness-step) writes four skills and the maintainer agent into any repository, from text in the binary. With no selection, it writes them at the C8 paths of all three columns and at the C9 path of Claude Code. It also writes the hook entries in `.claude/settings.json`, six of which call `headwater hook`, and the `headwater mcp` server in `.mcp.json` ([#1871](https://github.com/headwater-ai/headwater/issues/1871), [#1648](https://github.com/headwater-ai/headwater/issues/1648)). The Copilot CLI reads the same entries. This repository installs them the same way. A repository that uses one tool can name it, and the step then writes only the files that this tool reads ([one agent tool](../interfaces/headwater-init.md#one-agent-tool)). For a repository that names `copilot-cli`, the step writes the agent at the C9 path of Copilot, `.github/agents/headwater-maintainer.agent.md`. It writes the hook entries to `.github/hooks/headwater.json`, and no path of that set is under `.claude/` ([HW-DR-0192](../decisions/0192-a-repository-that-selects-the-copilot-cli-alone-gets-the-agent-and-the-hook-entries-at-the-paths-of-that-tool.md)). For a repository that names `codex`, the step writes the four skills and no other file of the set. It writes no agent definition, no MCP server entry and no hook registration for Codex. The hook registration is owed ([HW-OBL-0232](../obligations/0232-headwater-init-harness-ships-no-hook-and-no-hook-configuration-for-any-harness.md)).

**Claude Code and the Copilot CLI also load the set as one agent plugin.** [`headwater init --harness --plugin`](../interfaces/headwater-init.md#the-agent-plugin) writes one folder that both tools read ([#2576](https://github.com/headwater-ai/headwater/issues/2576)). A repository that enables it holds no harness file. The sessions below ran on Linux on 2026-12-23, in scratch repositories. The folder came from a build of the change that added the option, which no release held on that date. One repository of each tool had a declaration, and the other had none.

| What the session showed | Claude Code 2.1.355 | Copilot CLI 1.0.86 |
|---|---|---|
| How the plugin loaded | `--plugin-dir` | `enabledPlugins` in the settings file of the repository, in a trusted folder |
| Declared: the hooks that ran | version, intent, read, touch, write and review | version, intent and review |
| Declared: the version line | the agent quoted it | the agent quoted it |
| Declared: a new document | the write hook refused it | the agent did not try to write one |
| Declared: the MCP server | connected, and `kinds` answered | connected |
| The maintainer agent | started, and it answered | offered |
| No declaration: the hooks | six runs, and each printed nothing | no run of the engine by a hook |
| No declaration: the MCP server | connected, with no tool | connected, with no tool |

A trial on 2026-12-22 used a folder put together by hand, with a stand-in for `headwater hook`. In it, the Copilot CLI also ran the read, touch and write hooks, and the write hook refused a new document. No session of the Copilot CLI ran those three hooks from a folder that the step wrote. The pull request of #2576 holds the record of the trial and of the sessions. No live session of either tool showed a finding of the review hook. `engine/crates/cli/tests/init_harness_plugin.rs` holds that case, and it runs the entries with no agent tool.

These uses of the plugin are not tested: Codex, the Copilot IDE, the Copilot cloud agent, and each tool on Windows. In Claude Code, the route through `claude plugin install` is not tested in a session either.

Every Claude Code cell except C2 is bound. The Codex and Copilot rows for C3 through C6 are bound the same way, each held by `.claude/hooks/fixtures.sh`. C11 is bound for Claude Code alone, and its row states why for the other two. `.claude/hooks/fixtures-live.sh` is the live confirmation behind that, and it reruns against a real install rather than resting on one session. Every other cell of both columns is a file this repository ships or a claim vendor documentation makes, and no fixture holds either kind.

**The shape converged, and it is the shape this repository already ships.** All three harnesses read a `SKILL.md` under a per-skill directory. All three name the same four positions, and all three read a standing file from the checkout. Two of them read this repository's own files: Copilot's IDE discovers hooks in `.claude/settings.json`, and its skill loader reads `.claude/skills/`. So part of the Claude Code binding is loaded by a second harness through that harness's own choice, which nothing here has measured. A binding for either other column is registration of the same verb, not a port of any logic. An entry finds the engine and says when there is none, and it carries nothing else.

**The posture inversion is the one hazard the vocabulary has to name.** Every position of this repository fails open, and one harness documents a pre-tool position that fails closed on error. The second term of the binding contract above exists for that cell.

**A second inversion held on the turn gate, and a live run is what found it.** Copilot's `agentStop` does not fail closed on exit 2. An exit-2 hook there is logged, and the turn ends anyway. The block that works is a `decision: block` object on standard output at exit 0. `headwater hook review` branches on the `COPILOT_CLI` environment variable for that difference, and Claude Code and Codex keep the exit-2 path the hook contract states. It reads the same variable for the two outputs that the person reads: the advisory, and the line for a missing engine. The same variable selects the Copilot form of C3 in `headwater hook intent`. The Copilot CLI changelog, read on 2026-12-16, says that from 1.0.65 Copilot adds the `additionalContext` of a `userPromptSubmitted` hook to the prompt.

**Copilot resolves an agent from two places, and the C9 cell names both.** `--agent <name>` reads `.claude/agents/<name>.md` directly, confirmed live by removing this repository's own `.github/agents/hw-queue.agent.md` and finding dispatch unchanged. That reading is of 2026-09-09 ([#759](https://github.com/headwater-ai/headwater/pull/759)), and it is a reading of the `--agent` flag in a checkout that holds both folders. There, the mirror files under `.github/agents/` serve a picker, not dispatch. A resumed session drops this identity unless `--agent` names it again. A bare `--resume` answers in Copilot's own voice. A repeated `--agent` restores both the persona and its memory of the session. The same round trip, run twice, confirmed this.

**Copilot's own agent can dispatch a persona itself, through a `task` tool.** The C9 cell names it since 2026-12-24. A running session can launch a named persona as an in-process sub-task. It reads the report back, synchronously or in the background. The synchronous case is confirmed live. Its model handling is stricter than the CLI's own `--agent` flag. An unavailable model in a persona's front matter fails the dispatch outright. `--agent` instead warns, and substitutes a model that exists. No cell of this table rested on the `task` tool until 2026-12-24, and [`tools/run/copilot-next-run.md`](https://github.com/headwater-ai/headwater/blob/main/tools/run/copilot-next-run.md) states why.

**With no `.claude/` folder, the Copilot CLI dispatches an agent from `.github/agents/` and runs each hook entry from `.github/hooks/`.** Two readings of Copilot CLI 1.0.129 on 2026-12-24 agree. An adopter put the maintainer agent and six hook entries at those paths by hand, in a repository with no `.claude/` folder ([#2692](https://github.com/headwater-ai/headwater/issues/2692)). Each entry ran, and the tool offered the agent and dispatched it. This project then ran two sessions over the seven files that `headwater init --harness --for copilot-cli` wrote, with `--trust-folder`, on the model that the tool picked, `mai-code-2-flash`. In the first session, the `intent`, `read`, `write`, `touch` and `review` moments each called the engine. A raw write of a new document was refused, and the refusal reached the model. The `task` tool dispatched `headwater-maintainer` from `.github/agents/headwater-maintainer.agent.md`, with the tools `Bash`, `Read`, `Grep`, `Glob` and `Skill`, and the agent ran one shell command. In the second session, no engine was on the `PATH`. The entry on `SessionStart` printed its one line, and the model quoted it. Neither reading tried the `--agent` flag, and neither tried a checkout that holds both folders. This project ran a third session on 2026-12-25, with the same version and the same flag. Its repository held a `lib.local.sh` in `.github/hooks/`, beside the hook file, and no `headwater` was on the `PATH`. The `hw_engine` of that file ran 75 times and found the engine, and its `hw_local_intent` ran one time. A raw write of a new document was refused. The log of the session does not name the entry of each call. The tool printed no warning about the file.

**The IDE differs from the CLI under one vendor name.** Copilot's completion surface reads none of this table, and its IDE cannot block a turn where its CLI can. Its code reviewer reads instructions from the base branch rather than the feature branch. The column records the most capable surface, and a person binding one surface reads the vendor's own reference for that surface.

**No column moves enforcement.** The table prices where a finding arrives, and the [hook contract](ai-integration.md#the-hook-contract-and-what-a-hook-cannot-bind) already prices what that is worth. A refusal at write time costs one retry, and the same refusal at review time costs a rewrite. Whether any cell earns its context cost is a [probe](ai-integration.md#measuring-whether-any-of-this-works) question. Probe campaigns have measured the hook and skills layer of the Claude Code column, and [the register of open obligations](open-obligations.md#unmeasured-claims) states what each one read. No cell of this table rests on a result.
