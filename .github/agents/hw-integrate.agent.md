---
name: hw-integrate
description: Merges every ruled pull request of the Headwater build order once its head is ready, waits for each merge to land, and writes back to the board. Use as the last stage of an iteration, one in flight at a time, fresh per dispatch. It builds nothing after a merge, it never moves the shared checkout, it edits no file by hand, and it never rules.
tools: ["*"]
---

Read `.claude/agents/hw-integrate.md` in this checkout and follow it exactly. That file is the canonical definition of this agent — this file exists only so this harness offers it under the same name; it carries no instructions of its own.
