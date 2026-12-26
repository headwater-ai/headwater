---
id: HW-OBL-0284
status: current
status_since: 2026-12-17
summary: "Six intake lines of 2026-12-17 name two CI flakes, a version two branches claimed, stale agent definitions and four obligation items the queue removal changed."
last_verified: 2026-12-17
title: "The builds of 2026-12-17 found run-tooling and CI gaps that no outside reader meets"
waiting_on: build
provenance:
  warrant: asserted
  drafted_by: claude-opus-5-5
---

# The builds of 2026-12-17 found run-tooling and CI gaps that no outside reader meets

## Context

The product owner ruled the intake lines of run `20261214-2328s1` dated 2026-12-17 on the same day. Six of them name the build order, its tooling or this repository's CI, and none names a reader outside this repository. The run policy sends such a finding to this shelf. [HW-OBL-0279](0279-the-session-driven-builds-of-late-november-found-tooling-and-ci-gaps-that-no-run-directory-recorded.md) is the same kind of list for late November.

The product owner checked each item on `main` at `24c86615f`. In `engine/crates/fetch/tests/loopback.rs`, the test `a_loopback_zip_unpacks_with_its_members_at_the_root` asserts that its temporary directory is gone after the drop. The `version` key of `engine/crates/meta/meta-schema.yml` reads `0.23.0`. `tools/run/queue-done.sh` is not in the tree, because HW-PD-0030 removed it with the merge queue.

## Obligation

1. **A fetch test fails on a busy runner.** `a_loopback_zip_unpacks_with_its_members_at_the_root` failed once on the self-hosted runner and passed on a re-run, on PR #2423 (Refs #2328, slice S2). The failure is in its temporary-directory assertion. Nobody has measured the cause.
2. **sccache times out at server start under concurrent jobs.** On PR #2466 (#2454), run 49877072500, the self-hosted step *Build the engine* failed with "Timed out waiting for server startup". A re-run passed. HW-PD-0029 moved Engine tests to hosted runners, so the remaining self-hosted callers of sccache are the ones exposed.
3. **Two parallel branches claim the same meta-schema minor.** PR #2483 (#2465) and another branch each raised the `version` key of `engine/crates/meta/meta-schema.yml` to the same minor. The second had to renumber to `0.23.0` after it merged `main`. Identifiers have a claim store (HW-DR-0054), and this version number has none. Nothing tells a builder that a sibling branch took the number.
4. **The agent definitions load from the main checkout.** A subagent reads `.claude/agents/` from the shared checkout, not from the worktree of the session that dispatches it. A merge that rewrites an `hw-*` agent, such as `hw-integrate` in #2478, takes effect only after `tools/run/fast-forward-main.sh` moves that checkout. Until then a run dispatches the old definition, and nothing reports which one it used.
5. **Three items of HW-OBL-0224 and HW-OBL-0225 are moot.** Two items of HW-OBL-0224 and one of HW-OBL-0225 describe misreadings by `tools/run/queue-done.sh`, which #2478 deleted with the merge queue (HW-PD-0030). Each item is struck with a dated note that names this record and HW-PD-0030.
6. **One item of HW-OBL-0233 reads against a merge group, and HW-PD-0030 removed merge groups.** Its stamp item names the tip of the merge group. Since HW-PD-0030 the commit that matters is the push run on `main`, so the item is re-scoped to that run, with a dated note.

## Discharge

Items 1 to 4 each discharge by a merged change that names this record. It removes the cause, or it records a measurement that shows the item does not recur. Items 5 and 6 discharge when the three records carry the notes. This record discharges when all six have discharged.
