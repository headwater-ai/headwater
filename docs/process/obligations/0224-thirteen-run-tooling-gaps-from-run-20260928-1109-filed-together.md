---
id: HW-OBL-0224
status: current
status_since: 2026-09-29
summary: "Run 20260928-1109 surfaced thirteen findings about its own agents, hooks, run scripts and CI, none with a reader outside this repository. This record files them together under the intake cap."
last_verified: 2026-10-13
title: "Thirteen run-tooling gaps from run 20260928-1109, filed together"
waiting_on: ruling
---

# Thirteen run-tooling gaps from run 20260928-1109, filed together

## Context

`hw-run-policy` caps what one pass sends to the register as full records. Past the cap, one record lists the rest. Run `20260928-1109` wrote thirteen intake lines about the build order, its tooling and this repository's CI. The product owner ruled each one RECORD, on passes 2 to 9 of that run. None names a reader outside this repository. Each item below gives the stage that found it and the issue in hand at the time.

## Obligation

Five items stay open on 2026-10-13. Three of them wait on a person who reads or rules on a document. Two wait on a change to the engine or to a probe. Each item says what would move it.

**The run scripts and hooks.**

- `.claude/hooks/write.sh` (about lines 227-232) refuses a raw `Write` only on the "no document written there yet" answer of `headwater explain`. After #1367, a path through a dangling link out of the root gets the outside answer, so the hook advises there and does not refuse. No document says whether that is intended. A ruling on the intended answer moves it. (build, #1367)
- `tools/site/render-tutorial.py` and `tools/site/render-tutorial-fixtures.sh` are in the governed scope, `headwater route` says that nothing governs them, and no document names them. On 2026-10-13, `headwater explain tools/site/render-tutorial.py` says the path is outside every corpus root. A ruling on which document governs the two files, or on why none does, moves it. (hw-build, #1348)

**Parallel branches and CI.**

- The engine's check rule registry holds a hand-kept `RULES` count that each new rule bumps. Two branches that each add a rule compile alone and fail together. This cost two extra rounds and one queue ejection (#1311 against #1213, then against #1232). On 2026-12-24, `RULES` in `engine/crates/check/src/lib.rs` is still declared with a count that a person types, `[&str; 80]`. It was `[&str; 48]` on 2026-10-13. A change to the engine that derives the count moves it. (integrate, #1311)
- `headwater route` ranks HW-DR-0052 fifth of 445, the last slot of the default budget, by a margin of 12%. One new decision on identifiers or pull requests with a heavy summary moves it out and turns the route fixture red. The recorder case matches an exact phrase of the probe's task, and nothing holds a probe's expected value against the prose (PR #1362). A route fixture that does not depend on the rank of one document moves it. (verify, #1294)
- The ten documents that govern `.github/workflows/ci.yml` report `relation.target.suspect` on `origin/main` before #978 changed anything: 32 warnings on both trees. They are HW-OBL-0173, HW-PD-0013 to HW-PD-0020 and the evaluation of the two triggers. Each owes a new reading against the workflow, and a person who reads each one and stamps it with `headwater change --verified` moves it. (build, #978)

## Discharge

Each item discharges alone, when the file it names says or does what the item asks, or when a change records why it stays. The record discharges when every item has. An item that grows a reader outside this repository leaves this record for an issue, and the record says where it went.

Three items are discharged by the pull request for slice 1 of #1483:

- `.claude/agents/hw-build.md` ("Before you open the pull request") told a builder to rebase onto `origin/main`. After a push, the rebased branch cannot land without the force-push that the same definition forbids. #1311 merged `origin/main` instead. The paragraph now says to merge `origin/main`, and never to rebase a branch that is pushed. (build, #1311)
- `hw-adjudicate` switched the parent worktree to `origin/main` and back, and left `HEAD` detached. `.claude/agents/hw-adjudicate.md` now says, under "What you never do", that an adjudicator never switches, detaches or resets a checkout that it did not make. (adjudicate, #978)
- The mergeable wait in `.claude/agents/hw-verify.md`, `[ "$(gh pr view <N> --json mergeable -q .mergeable)" != UNKNOWN ]`, was met on an error. `gh pr view 1364` failed on this repository with "Could not resolve to a PullRequest", and the empty string is not `UNKNOWN`. The wait now reads `gh pr list --head <branch>`, and its condition fails on an empty answer. On 2026-10-13 the old condition was met for a branch with no pull request, and the new one was not. (hw-verify, #1357)

One item is discharged by #1419, which merged as `16eecca0`:

- `CLAUDE.md` tells every session to call `EnterWorktree`. A worktree-isolated parent passes that isolation to `hw-integrate`, and the harness then refuses its commands in the shared checkout. So the move, rebuild, regenerate and bless step of `.claude/agents/hw-integrate.md` could not run in a `/next-run` session. The item named two fixes, and #1419 took the second. The integrator now does the rebuild, regenerate, check and bless in a detached tree of its own under `.claude/worktrees/` at `origin/main`. It names the fast-forward of the shared checkout in its `LEFT` line for the owner. The shared checkout still does not move, and [HW-OBL-0221](0221-subagents-read-skills-from-the-shared-checkout-and-a-worktree-isolated-integrator-cannot-fast-forward-it-after-a-merge.md) holds that half. (parent, #764, seen on #1299)

Two items are discharged by #1518, the pull request for #1484:

- `tools/run/queue-done.sh` printed `UNMERGEABLE` for #1328 for about nine minutes before the merge queue ejected it with `merge_conflict`. At the same time `gh pr view` showed CLEAN and green. Nothing recorded `UNMERGEABLE` as a sign of a coming ejection. The script now ends at once on an `UNMERGEABLE` entry with `unmergeable: the queue will eject it with merge_conflict`, and `.claude/agents/hw-integrate.md` reads that line as an ejection. (hw-iterate, #1348)
- `tools/run/queue-done.sh` printed "ejected: merged" for PR #1353, which merged as `284e056b`. An integrator that trusts it reports a false ejection. The script now reads the last queue event on the timeline, and a removal with reason `merged` holds the wait until the merge is recorded. (integrate, #1334)

One item is discharged by #1481:

- Seven transcripts under `docs/probe-results/` recorded digests that nearly every merge moved. They were the campaign-pilot and second-campaign-pilot discovery arms of 2026-09-28, and the regression-probe transcripts of 2026-09-16 and 2026-09-17. Two branches that regenerated them conflicted. In run `20260928-1109` they caused four ejections or refusals (#1328 twice, #1349, #1356, #1362). #1448 took the read-set digest out of the result page. #1481 removed the four pins that remained. They were the composed selection digest with the probe count, the read-set mark, the lock mark, and the tree's lock in a refusal. A committed result now pins only what it read, so an unrelated merge leaves it alone, and no merge driver is owed. (integrate, #1328)

One item is discharged by the pull request for #1724:

- `hw-queue` could not write `queue.md` into the run directory from a worktree-isolated session, because the harness refused the path under the common directory. `tools/run/run-dir.sh` had no `queue <dir> <file>` verb, so the parent copied the file with a script. Now `hw-queue` writes the queue through `sh tools/run/run-dir.sh queue`, with one call for each issue. The script writes `queue.jsonl` in the run directory, so no agent copies a file there. (parent, no issue)
