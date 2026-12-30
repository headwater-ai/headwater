---
description: Work one iteration of the Headwater build order in this session, over the same stages the run uses, then stop
argument-hint: "[issue number, optional]"
---

Work one iteration of the Headwater build order (org project "Headwater build order", `headwater-ai/headwater`), then stop. `$ARGUMENTS`, if given, names the issue; without it, dispatch `hw-queue` and take the top of what it writes.

**The value rule binds here too.** `.claude/commands/next-run.md` states it once, under *The value rule*, and this file does not restate it. Before you start, name the ground the work stands on.

## What is the same

The stages are the ones the run uses, in the same order: `hw-adjudicate`, dispatched by `subagent_type`; then the loop script, which starts the builder and the verifier and reports once; and `hw-integrate` once the merge is ruled. A veto of a PASS goes back to the loop as `.claude/commands/next-run.md` says. The `hw-run-policy`, `hw-run-parent` and `hw-verification-bar` skills carry the rest. Render each dispatch with `run-dir.sh`, and pass paths, never pasted prose.

## What differs

**Width is one and the parent is this session.** The loop script reads a checkpoint, so make a run directory first with `run-dir.sh start`. On a `BUILD` report, run `run-dir.sh accept`, then `sh tools/run/iterate.sh start <run> <issue>`, then `sh tools/run/iterate.sh wait <run> <issue>`. `hw-run-parent` says how to wait, and whose the permission mode is.

**The merge is the human's unless they said otherwise.** Report the verdict of the loop and your ruling, and dispatch `hw-integrate` only when the person in the session says merge. A run has a standing license to merge; a single iteration by hand does not.

**A refusal stops here.** When `hw-adjudicate` returns `VERDICT: REFUSE`, say what changed and ask, because the second reader is a person rather than a run that can redirect.

**Report the pull request and the `SHIPPED`, `NEXT` and `LEARNED` lines** of the loop report, and take the last one seriously: it is what the builder learned that is written down nowhere yet.
