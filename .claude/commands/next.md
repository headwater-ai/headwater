---
description: Work one iteration of the Headwater build order in this session, over the same agents the run uses, then stop
argument-hint: "[issue number, optional]"
---

Work one iteration of the Headwater build order (org project "Headwater build order", `headwater-ai/headwater`), then stop. `$ARGUMENTS`, if given, names the issue; without it, dispatch `hw-queue` and take the top of what it writes.

**The value rule binds here too.** `.claude/commands/next-run.md` states it once, under *The value rule*, and this file does not restate it. Before you start, name the ground the work stands on.

## What is the same

The stages are the same agent definitions the run uses, dispatched by `subagent_type` and in the same order: `hw-adjudicate`, then `hw-iterate`, which dispatches the builder and the verifier, and the maintainer when the builder could not, and reports once, and `hw-integrate` once the merge is ruled. A veto of its PASS goes back to it by `SendMessage`. Each carries its own procedure, its own write boundary and its own fixed report block, and the `hw-run-policy`, `hw-run-parent` and `hw-verification-bar` skills carry the rest. Render each dispatch with `run-dir.sh dispatch`, as `.claude/commands/next-run.md` says, and pass paths, never pasted prose.

## What differs

**Width is one and the parent is this session.** There is no run directory unless you make one; the scratch directory under `$CLAUDE_JOB_DIR/tmp/issue-<N>/` is enough for one iteration's notes.

**Run `/next` from a top-level session, never from a subagent.** Each stage is one level deeper than the agent that dispatched it, and in run `20261122-next1959`, at session, then a parent subagent, then `hw-iterate`, then the builder, the builder had no `Agent` tool. It could not dispatch `headwater-maintainer`, or the explore agent that searches the code for it. `hw-iterate` now runs the upkeep pass in its place, but nothing gives the builder its explore agent back (#1998).

**The merge is the human's unless they said otherwise.** Report the verdict of `hw-iterate` and your ruling, and dispatch `hw-integrate` only when the person in the session says merge. A run has a standing license to merge; a single iteration by hand does not.

**A refusal stops here.** When `hw-adjudicate` returns `VERDICT: REFUSE`, say what changed and ask, because the second reader is a person rather than a run that can redirect.

**Report the four lines** the build agent returns, and take the fourth seriously: *what you learned that is written down nowhere yet*.
