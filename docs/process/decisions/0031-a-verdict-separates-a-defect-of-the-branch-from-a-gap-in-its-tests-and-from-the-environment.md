---
id: HW-PD-0031
status: current
status_since: 2026-12-22
summary: "The verifier returns PASS, FAIL or BLOCKED. A surviving mutant with no behavior defect is a PASS with a case to add, and a check that main fails too is BLOCKED. Every veto of a PASS is counted."
last_verified: 2026-12-22
title: "A verdict separates a defect of the branch from a gap in its tests and from the environment"
provenance:
  warrant: asserted
  agency: agent
  drafted_by: claude-fable-5-2
  activity: measure+draft
  evidence_basis: reconstructed
  reconstructed_from: "The handover files and log.jsonl of run 20261122-0114, the verify reports under the scratch directory of session 07646a60 read on 2026-12-22, the pull request and CI records of headwater-ai/headwater read the same day, the owner's rulings of 2026-12-22 in the session that reviewed HW-SPEC-orchestration-architecture, and the 1,000 newest workflow runs of headwater-ai/headwater of 2026-12-25 to 2026-12-29, read on 2026-12-29"
relations:
  traces_to:
    - HW-PD-0002
    - HW-PD-0003
    - HW-PD-0004
    - HW-PD-0022
  governs:
    - to: tools/run/cases-only-fixtures.sh
      verified_revision: sha256:4cf96a14ef992f8d7a5ae5a1373e296b256e242da35871dc0deeeccc77e3f7ad
    - to: tools/run/gate-fixtures.sh
      verified_revision: sha256:42809308f4c91fd5e2f86dd03ed2f42be5ed1059dc4bf857fae853295450a5d4
    - to: tools/run/mutants-fixtures.sh
      verified_revision: sha256:751c9a5d53e3a705806cdd394423dce0e5217887104743058f5c33130a58d6cb
    - to: .claude/agents/hw-verify.md
      verified_revision: sha256:7208aac1dfa3f57b8bc92f5c2ac958cb5f5f908983739e5c199756493e598fc2
    - to: tools/run/cases-only.sh
      verified_revision: sha256:f6d55042ca96f818f0375e3fa52fe4420fba27446a1004d5a9f13841159643e7
    - to: tools/run/gate.sh
      verified_revision: sha256:02a8c2e169c2867fde9b5dc9c6d19193738e4e05ea19af78f8b8be12eb12371e
    - to: tools/run/mutants.sh
      verified_revision: sha256:f85a6e9affd96ec23da0a44ed3d9dc56027f6c54223460e407dec76206027f8f
    - to: tools/run/pr-settled.sh
      verified_revision: sha256:88657770c73b809d913edc69c8f55b8c8d7e96b69e1f79281af8ff0b49ceffac
    - to: tools/run/pr-settled-fixtures.sh
      verified_revision: sha256:07b06ee3b3dd59c488df1f26d152befece30bda30788884798377765b944fc1f
    - to: tools/run/ci-wait.sh
      verified_revision: sha256:bb2c9be1bf544feebf9369633cf3431edc4e8b0f8a518e046b1261cdb219a75c
    - to: tools/run/ci-wait-fixtures.sh
      verified_revision: sha256:0ef96ab75fa4efa4bf7dab5e40cc2b4ee2a754e8df953ffbcef9d41d6faa7e8a
---

# A verdict separates a defect of the branch from a gap in its tests and from the environment

## Context

Before this decision, `hw-verify` returned `PASS` or `FAIL`. A `FAIL` goes back to the builder, and each one is a round. A round is a resumed builder, a fresh verifier with a cold build, and a wait on CI. CI on a pull request took 31 minutes at the median, over the 60 runs read on 2026-12-22.

Run `20261122-0114` recorded a round count for 35 issues. 21 took one round, 10 took two, and 4 took three.

One session kept 27 `FAIL` reports in its scratch directory. On 2026-12-22, a review read the first finding of about 20 of them. About half named a surviving mutant and no behavior defect. About five named a cause outside the branch. The causes were a check that `main` failed too, a conflict after `main` moved, and CI that had not finished. About five named a defect. One person read one session by hand, so these are proportions and not rates.

Two earlier remedies did not remove the first of those causes. `hw-verify` made a surviving mutant advisory from the second round, after run `20260929-1205` stopped two issues at three `FAIL` verdicts with no defect found. `hw-build` told a builder, in prose, to break each fix before it reported. The finding still arrived in the first round.

[HW-PD-0004](0004-coordination-is-a-create-only-claim-and-authority-stays-on-the-tree.md) keeps the veto of a `PASS` with the parent. The parent rules from the block that `hw-iterate` already read, and no run counted how often that ruling changed an outcome. The owner ruled on 2026-12-22 that the veto is measured before anything about it changes.

## Decision

**A verdict is one of three, and each one says who acts next.** `FAIL` is a defect of the branch. [HW-PD-0038](0038-a-defect-below-the-bar-is-a-follow-up-that-a-script-files-and-a-defect-on-one-of-five-grounds-is-a-fail.md) says which defects are a `FAIL`, and where every other defect goes. The builder repairs it, and it is a round. `PASS` with a `CASES` line is a branch that behaves and tests that do not hold all of it. `BLOCKED` is a branch with nothing in it to repair.

**A surviving mutant with no behavior defect is a `PASS`, in every round.** The verifier first tries the mutant as an input. Where the mutated code gives a wrong answer that a user can reach, the finding is a defect and the verdict is `FAIL`. In every other case the verifier names the missing case on its `CASES` line. A mutant that a veto of the parent names stays a `FAIL` until a case holds it.

**A push that changes cases alone needs no second verify.** `hw-iterate` sends the `CASES` line to the builder once. `tools/run/cases-only.sh` then reads the names of the files that differ between the verified commit and the new head. It passes only when each file is a test or a fixture. On a pass, `hw-iterate` reports `PASS` on the new head. `tools/run/integrate.sh ready` still requires CI on that head before the merge. Every other reading sends the branch to a full verify.

**`BLOCKED` is read and never judged.** When CI on the branch is red, `tools/run/pr-settled.sh` reads CI on `main`. It takes the newest of the last five commits whose CI has finished. A cancelled run tested nothing, so the script passes over a commit that has one, unless another run of that workflow answered it. From 2026-12-25 to 2026-12-29, 34 red branch heads finished. The tip of `main` was unfinished for 22 of them. The commit that the script now takes was at most four back for all 34. The script prints a `red-on-main:` line that names each check both fail. The verdict is `BLOCKED` only when that line names every red check. A pull request that does not merge cleanly, and a pool volume under the disk floor, are `BLOCKED` too. A `BLOCKED` verdict is not a round and does not count toward the three at which `hw-iterate` stops. A branch with a defect and a blocker is a `FAIL`. `tools/run/ci-wait.sh` waits for CI on a head with no model, and it sorts a red head by the same line. It is for a loop script and never for an agent.

**Added 2026-12-30: a script does the acts of `hw-iterate`.** `tools/run/iterate.sh` replaced that agent ([HW-PD-0034](0034-the-loop-for-one-issue-becomes-a-script-and-a-model-rules-only-the-verdicts-a-script-cannot-read.md)). Read each act of `hw-iterate` in this record as an act of the script. The mutants run in the gate that the script starts, so the builder reads each survivor in the result of that gate.

**The builder reads the mutants before it reports.** `tools/run/mutants.sh` runs `cargo mutants` over the lines of engine source that the branch changed. It prints each survivor and it never fails a build. The builder holds each survivor with a case, or it says in `build.md` why no case can. Since 2026-12-29, `tools/run/gate.sh` can hold that rule ([#2872](https://github.com/headwater-ai/headwater/issues/2872)). It runs the mutants beside `pre-pr.sh` and clippy. Its step `mutants` fails while a survivor has no written reason. `hw-build` runs it before it writes its note, and `tools/run/build-note.sh` copies each reason into `build.md`.

**Every veto is recorded.** The parent runs `run-dir.sh veto` before it sends a veto. That verb writes the checkpoint and one line of `vetoes.jsonl`, and `run-dir.sh end` prints the vetoes against the merge rulings. This record proposes a threshold, and the owner has not ruled on it. The question of who rules a `PASS` opens again when vetoes are under 5% of the rulings. The count is taken over 40 merge rulings or more.

## Consequences

A gap in the tests costs one message to the builder and one run of CI. It does not cost a fresh verifier and a cold build.

A check that `main` fails costs the parent one wake, as a `VERDICT: BLOCKED` report from `hw-iterate`. The parent already rules the fix-forward pull request for a red `main`, and it sends that `hw-iterate` one line when `main` is green.

**Three things can go wrong, and each has a limit.** A verifier can write a defect as a case. The only guard is the rule that it tries the mutant as an input first. The `CASES` line is in the report that the parent reads when it rules. `cases-only.sh` reads the names of files and not their content, so a push that removes a case passes it. Such a push cannot change what the verified commit does, and CI still runs on it. A `red-on-main:` line is true of one commit of `main`. A check can fail on `main` for one cause and on the branch for another, and it then reads as blocked. The second verify, after the builder merges `main`, is what finds that.

**`mutants.sh` writes each mutant into the builder's own worktree.** The copy that the tool makes holds `engine/` alone, and tests of this workspace read the repository above it. The script refuses a tree with an uncommitted change under `engine/`, and it puts `engine/` back at `HEAD` when a run leaves a mutant behind. It reads Rust alone. A host with no `cargo-mutants` gets a `MUTANTS: not run` line, which is never a pass.

**One run measured the cost, and it measured a limit too.** On 2026-12-23, the script ran over the 103 mutants of one merged change of about 500 lines. The run took 1,494 seconds: 586 for the build and the tests of the unchanged tree, and about 9 for each mutant. The tests caught 43 mutants, 22 did not compile, and 38 survived. The tool runs the tests of the crate that holds a mutant and of no other crate. A test in another crate holds much of this workspace, so the count of survivors is an upper bound. The builder judges each line, and that is why a survivor never fails a build.

**The number this decision answers to is rounds for each issue.** Run `20261122-0114` had 14 of 35 issues past one round. The next run that merges 20 issues or more reports the same count, and the count of `BLOCKED` verdicts and of `CASES` lines beside it.
