---
id: HW-OBL-0232
status: current
status_since: 2026-10-02
summary: "The harness step writes hook entries that call `headwater hook`, and Claude Code and the Copilot CLI read them. It still writes no hook registration for Codex."
last_verified: 2026-12-24
title: "headwater init --harness ships no hook and no hook configuration for any harness"
waiting_on: build
provenance:
  warrant: asserted
relations:
  traces_to:
    - HW-DR-0077
    - HW-IFACE-headwater-init
    - HW-DR-0192
---

# headwater init --harness ships no hook and no hook configuration for any harness

## Context

[The vision and scope](../spec/vision-and-scope.md) says that the harness hooks ship with the first release. [AI integration](../spec/ai-integration.md) calls the skills and the hooks the adoption model. [HW-DR-0077](../decisions/0077-the-consumer-surface-is-what-an-adopter-receives-runs-and-must-have-installed-and-it-is-a-closed-and-declared-list.md) found that no release carried either, and it says that an obligation record holds that gap.

Since [#1586](https://github.com/headwater-ai/headwater/pull/1586), [`headwater init --harness`](../interfaces/headwater-init.md#the-harness-step) writes the skills half. It writes four skills at two paths each and the maintainer agent at one path, or fewer files where the repository [selects one agent tool](../interfaces/headwater-init.md#one-agent-tool). Until #1871 it wrote no hook. The repository that maintains this engine runs six hook positions: intent, read, write, review, derived and touch. It registers them in its own harness configuration. Until [#1648](https://github.com/headwater-ai/headwater/issues/1648), each position was a `sh` script that put together several verbs. [Harness support](../spec/harness-support.md) names a hook configuration for each of three harnesses: Claude Code, Copilot and Codex. Until #1871 the step wrote none of the three.

Two rulings stop each obvious delivery:

- HW-DR-0077 says that the executable that a harness calls is a `headwater` verb, and that no script body ships. So the step cannot ship the scripts as they are.
- [AI integration](../spec/ai-integration.md) says that no hook introduces a verb. A `headwater hook <moment>` verb is a second entry point to `route` and to `check`. So the step cannot fold each script into one hook verb.

A third delivery is a flag on the verbs that ship, for example one that makes `route` read the payload of a harness. That is arguably the same second entry point. The choice among the three amends a ruling, so it is the owner's ([#1578](https://github.com/headwater-ai/headwater/issues/1578)).

The owner ruled on 2026-10-03, on #1578. One `headwater hook` verb delivers the hooks, and no shell script ships first. The change that builds the verb amends the [AI integration](../spec/ai-integration.md) rule that no hook introduces a verb, and it makes that amendment first. The hook work does not block the current milestone, so [#1648](https://github.com/headwater-ai/headwater/issues/1648) carries it in milestone 0.16.

The owner ruled again on 2026-10-28 and 2026-10-29, in the body of epic [#1868](https://github.com/headwater-ai/headwater/issues/1868). That ruling is later than the one of 2026-10-03, and it replaces it for delivery. `headwater init --harness` ships the hooks layer as `sh` scripts, and the hook verb does not come first. HW-DR-0077 records this in its amendment of 2026-10-29. [#1871](https://github.com/headwater-ai/headwater/issues/1871) built it. The step now writes six scripts under `.claude/hooks/`: intent, read, write, review, lib and touch. It adds their entries to `.claude/settings.json` and the `headwater mcp` server to `.mcp.json`. Each script calls verbs only. `engine/crates/cli/tests/init_hooks.rs` runs them in a scratch adopter.

On 2026-12-16 an adopter measured that the Copilot CLI runs the Claude Code hook entries of `.claude/settings.json`. The GitHub hooks reference says that it reads them. Since [#2455](https://github.com/headwater-ai/headwater/issues/2455), the intent hook writes the form that the Copilot CLI reads, as the review hook already did. The step still writes no `.github/hooks/hooks.json` and no configuration for Codex.

The owner ruled on 2026-12-17, on [#1648](https://github.com/headwater-ai/headwater/issues/1648), that the entries in `.claude/settings.json` are the Copilot configuration, because the Copilot CLI reads them. So no `.github/hooks/hooks.json` is owed. On 2026-12-23 the first slice of #1648 replaced the six scripts with [`headwater hook`](../interfaces/headwater-hook.md), and it amended both rulings that the list above gives. Only Codex is left.

The owner ruled on 2026-12-24, on [#2692](https://github.com/headwater-ai/headwater/issues/2692), and [HW-DR-0192](../decisions/0192-a-repository-that-selects-the-copilot-cli-alone-gets-the-agent-and-the-hook-entries-at-the-paths-of-that-tool.md) records it. A repository that selects `copilot-cli` alone now gets entries for the same events in `.github/hooks/headwater.json`, and no file under `.claude/`. The sentence above stands: no `.github/hooks/hooks.json` is owed, and every other repository keeps the entries in `.claude/settings.json`. Codex is still the one harness with no configuration.

## Obligation

- The harness step owes a hook configuration for each harness that [harness support](../spec/harness-support.md) names. It writes the configuration that Claude Code and the Copilot CLI read. It owes the Codex configuration.
- [The vision and scope](../spec/vision-and-scope.md) and [AI integration](../spec/ai-integration.md) owed a sentence that matches what a release carries. Both have it since #1648.
- The advisory of the `review` moment is stated for Codex and not measured. Since #2611 the moment prints `{"systemMessage": …}` where `COPILOT_CLI` has no value, which is the form that Claude Code shows to the person. Nothing measured what Codex does with that object at a stop. The Codex configuration owes that measurement.

## Discharge

The record discharges when `headwater init --harness` writes the hook configuration of each harness that [harness support](../spec/harness-support.md) names. A test must then hold that the step writes each one, and that each hook calls only verbs. The part for Claude Code and the Copilot CLI is done: `init_hooks.rs` and `hook_verb.rs` hold it.
