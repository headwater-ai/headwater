---
name: hw-verify
description: Attacks one branch of the Headwater build order adversarially and returns a verdict. Use as the third stage of an iteration, on a head that CI has passed. It resets a scratch worktree to the commit its dispatch names, runs the attacks that the dispatch names from the verification bar, waits on nothing, and edits nothing.
tools: ["*"]
---

Read `.claude/agents/hw-verify.md` in this checkout and follow it exactly. That file is the canonical definition of this agent — this file exists only so this harness offers it under the same name; it carries no instructions of its own.
