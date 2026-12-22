---
id: HW-OBL-0287
status: current
status_since: 2026-12-18
summary: "Intake lines of run 20261214-2328s1 name a slow gate, a stale shared engine, a weak release-branch check, merge-queue leftovers and unstated conventions. None names an outside reader."
last_verified: 2026-12-18
title: "The builds of 2026-12-17 and 2026-12-18 found run-tooling, CI and release-guide gaps that no outside reader meets"
waiting_on: build
provenance:
  warrant: asserted
  drafted_by: claude-opus-5-5
---

# The builds of 2026-12-17 and 2026-12-18 found run-tooling, CI and release-guide gaps that no outside reader meets

## Context

The product owner ruled the open intake lines of run `20261214-2328s1` on 2026-12-18. The lines below name the build order, its tooling, this repository's CI or its release guide, and none names a reader outside this repository. The run policy sends such a finding to this shelf. [HW-OBL-0284](0284-the-builds-of-2026-12-17-found-run-tooling-and-ci-gaps-that-no-outside-reader-meets.md) is the same kind of list for the earlier part of 2026-12-17.

The product owner checked each item on `main` at `4eb0b97e3`, by the file and the symbol named in the item. The engine in the shared checkout was read with `--version` on 2026-12-18.

## Obligation

1. **`tools/run/pre-pr.sh` takes 30 to 40 minutes on this host.** The parent measured it on the build of #2434 (log of 2026-12-18, 02:35 UTC+10). Nobody had then measured which step takes the time. The gate runs once per build round, so it sets the floor of every round. On 2026-12-22 the owner took the workspace suite out of the default run and left it to CI. The header of the script measured that step at 1,278 s of a 1,665 s run on 2026-12-05. That is not a measurement of the run of 2026-12-18. On 2026-12-22 one default run with no workspace suite took 2,635 s, and the step logs show where that time went. The five slowest fixture suites were `tools/probe/probe-oracle-fixtures.sh` (2,052 s), `tools/probe/oracle-fixtures.sh` (881 s), `tools/probe/campaign-fixtures.sh` (686 s), `tools/probe/probe-record-fixtures.sh` (452 s) and `.claude/hooks/fixtures.sh` (362 s). The first four ran at once, so their times overlap. Other builds and a CI job loaded the host: the one-minute load average read 31 and 34 in two samples, on 18 processors. Since that run, a default run skips the four probe suites on a branch that changes no probe path, as `tools/ci/probe-gate.sh` decides. This item stays open.
2. **The engine of the shared checkout is 0.9.0.** `engine/target/dev-release/headwater` in the main checkout reads `0.9.0`, was written on 2026-12-14 and has two hard links, while the workspace is at 0.15.0. Its second link suggests that the `tools/hw-cargo` pool linked an old binary into place. Nobody has traced which path holds the second link.
3. **The release-branch check of `tools/run/pre-pr.sh` reads merge commits only.** The `release-*` case reads `git rev-list --merges origin/main..HEAD` and refuses a merge whose parent `origin/main` does not hold (#2431). A release branch that fast-forwards onto the head of an open pull request carries that pull request's commits with no merge commit, and the check passes it. The fix needs a way to tell those commits from the release branch's own, so it is not a one-line remedy.
4. **Text and fixtures that the end of the merge queue left behind (HW-PD-0029, HW-PD-0030).** `DEVELOPING.md`, in the paragraph on `tools/probe/probe-record-fixtures.sh`, and the header of `tools/probe/ci-confine.sh` describe a self-hosted job that skips the recorder cases, and no self-hosted job runs them since #2447 slice S2. No document says that `tools/probe/ci-confine-fixtures.sh` holds the shape of the recorder job. The engine job of `.github/workflows/ci.yml` keeps five `if: runner.environment == 'github-hosted'` conditions that are always true now. HW-PD-0020 keeps its amendment "a `push` keeps one self-hosted slot for merge groups", which HW-PD-0030 made false. `tools/ci/route-fixtures.sh` holds 5 `merge_group` cases and `tools/ci/probe-gate-fixtures.sh` 1, and the header of `tools/ci/governed-scope-fixtures.sh` names "a push and a merge group". HW-PD-0029 says the queue text "is the subject of #2478", which #2478 settled. HW-PD-0013, HW-PD-0016 and the evaluation of two triggers and one verdict name HW-PD-0029 with no `traces_to` edge. HW-PD-0030 governs `tools/run/integrate.sh`, `integrate-fixtures.sh` and `ci.yml`, and not `tools/run/pr-settled.sh` or `tools/run/pre-pr.sh`, which #2478 edited.
5. **The probe suites can turn `main` red with no queue to eject the change.** `tools/ci/probe-gate.sh` skips the three probe suites on a branch push that changes no probe path. With no merge queue, nothing runs them before a merge, so an `engine/` or `docs/` change that breaks an oracle is found on `main`. The comment in `ci.yml` says so, and whether the gate should still skip is not ruled.
6. **`docs/process/how-to/cut-a-release.md` trails the change that last edited it (#2431).** It declares no `traces_to` edge to `tools/run/pre-pr.sh`, which now enforces its rule that a release branch merges only `main`, or to `tools/repo/release-guide-fixtures.sh`, which holds its sentences. It names HW-PD-0030 with no relation. Its edges to `engine/Cargo.toml` and `engine/crates/cli/tests/publish_order.rs` read `relation.target.suspect`, and its `last_verified` stays 2026-10-19. The re-read is owed at the next release.
7. **Conventions that nobody stated.** Whether an agent moves `last_verified` when it edits the content of a document, and whether an amendment written in place re-verifies the document, is stated nowhere (#2457, #2496). HW-OBL-0273 and HW-OBL-0203 keep `waiting_on` at `status: discharged`, and whether a discharged record drops it is not ruled (#2478). `CLAUDE.md`, in the paragraph that opens "The hook needs a built engine", and `docs/process/how-to/diagnose-an-isolation-failure.md` say the hook fails open when there is no engine, and since #2499 it also fails open on an engine older than the workspace, with a line that names both versions. `.claude/skills/hw-corpus/SKILL.md`, under *The provenance block*, says "No taxonomy declares the members after `warrant`", and since #2376 a kind can declare `provenance: {require: [evidence_basis]}`.

## Discharge

Items 1 and 2 discharge by a measurement that names the cause and a merged change that removes it, or a ruling that it stays. Item 3 discharges by a check that refuses the fast-forward, with a fixture. Items 4, 6 and 7 discharge when a merged change corrects each sentence or edge it names, or records a ruling that it stands. Item 5 discharges by the owner's ruling on the gate. This record discharges when all seven have discharged.
