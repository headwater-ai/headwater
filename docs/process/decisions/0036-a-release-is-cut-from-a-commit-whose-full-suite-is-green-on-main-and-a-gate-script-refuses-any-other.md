---
id: HW-PD-0036
status: current
status_since: 2026-12-23
summary: "release.yml, publish-crates.yml and release-taxonomy.yml each publish only when tools/ci/release-gate.sh passes the tagged commit. It asks for a green push run of CI on main and a green Windows run. A green branch run does not count."
last_verified: 2026-12-26
title: "A release is cut from a commit whose full suite is green on main, and a gate script refuses any other"
provenance:
  warrant: asserted
  agency: agent
  drafted_by: claude-fable-5-2
  activity: draft
  evidence_basis: reconstructed
  reconstructed_from: "issue #2630, which quotes the order of the owner of 2026-12-23, the job times of workflow run 51247950951, and issue #2640 for the amendment of 2026-12-24"
relations:
  governs:
    - to: .github/workflows/release.yml
      verified_revision: sha256:b94ad76be6a4ab9648d84629e9ce4fc4bde635a3e64b92f05f440746105c3b68
    - .github/workflows/publish-crates.yml
    - to: .github/workflows/release-taxonomy.yml
      verified_revision: sha256:5affa38ef6001153ec751809feddf61a909a20689dcf3b742e3d7bd343abba6c
    - .github/workflows/engine-windows.yml
    - tools/ci/release-gate.sh
    - tools/ci/release-gate-fixtures.sh
    - tools/repo/release.py
  traces_to:
    - HW-PD-0030
    - HW-PD-0015
    - HW-PD-0012
    - HW-PD-0017
    - HW-PD-0009
    - HW-DR-0088
---

# A release is cut from a commit whose full suite is green on main, and a gate script refuses any other

## Context

A pull request merges when each required check of the ruleset has a success on its head ([HW-PD-0030](0030-merges-are-direct-squash-merges-of-a-head-whose-required-checks-passed-with-no-merge-queue.md)). The ruleset requires two checks, `Engine tests` and `headwater check (advisory)`. On workflow run 51247950951, those two jobs took 1716 seconds and 2712 seconds. That is one run on hosted runners.

On 2026-12-23 the owner ordered a shorter wait before a merge ([#2630](https://github.com/headwater-ai/headwater/issues/2630)). The issue quotes the order: "Yes go ahead". On the risk that `main` goes red after a merge, the owner wrote: "I don't mind fixing forward". So a merge waits only on what the ruleset requires, and some suites give their first verdict on a commit after it is on `main`:

- The `push` run of `.github/workflows/ci.yml` on `main` is the first test of the merged tree. It is also the only run of each step that a gate script skips on a branch.
- `.github/workflows/engine-windows.yml` is not a required check, and `sh tools/run/integrate.sh ready` does not wait for it. A pull request that names no engine path does not start it.

A commit of `main` can thus be merged and not yet tested in full. Before this record, nothing stated what a release requires of CI. The release guide asked for "a green CI run" on the commit, and no workflow read one. A green check on the pull request does not answer the question, because the run on the branch skips what only `main` runs.

## Decision

This record rules the three things that a tag publishes. `release.yml` creates the engine release, `publish-crates.yml` publishes the crates, and `release-taxonomy.yml` creates the taxonomy release. **Each of the three is published only from a commit that has both of these runs:**

1. A completed `push` run of `.github/workflows/ci.yml` whose head branch is `main` and whose conclusion is `success`.
2. A completed run of `.github/workflows/engine-windows.yml` whose conclusion is `success`.

**`tools/ci/release-gate.sh <sha or tag>` is the one reader of that rule.** It exits 0 when the commit has both runs, and it prints the identifier of each run. In every other case it exits 1 and prints one line for each run that is missing. The line says what the script found: no run, a run in progress, or a run and its conclusion. These cases are refusals:

- a green run of the same commit on a branch other than `main`.
- a `pull_request` run.
- a run in progress, a cancelled run and a skipped run.
- an API error and an empty answer.

Nothing reads as green by default. The script knows a workflow by the path of its file, because a second workflow file can state the name `CI`.

**`release.yml` runs the script in its `gate` job, and its `publish` job needs that job.** The `gate` job has the same condition as `publish`. So a hand run with `publish: false` builds each archive and runs each smoke job, and it asks nothing of CI. The `gate` job alone has the `actions: read` permission.

**`publish-crates.yml` and `release-taxonomy.yml` each run the script in a `gate` job of their own, and the job that publishes needs that job.** In `publish-crates.yml` that job is the one that holds the crates.io token. In `release-taxonomy.yml` it is the one that has the `contents: write` permission. Each `gate` job reads the tag from the output of a `tag` job, as the `gate` job of `release.yml` does. Each `gate` job checks out the commit that the workflow runs from, and it names no `ref`. The commit of a tag older than the script does not have the script. The script resolves the tag.

**Amended 2026-12-24: the rule covers the crates and the taxonomy release ([#2640](https://github.com/headwater-ai/headwater/issues/2640)).** Before that date, the rule covered the engine release alone, and the two other workflows did not run the gate. An engine tag starts `publish-crates.yml` at the same time as `release.yml`, so the crates of a refused release could reach crates.io. A crate version on crates.io can be yanked and never replaced. The taxonomy release has the same reason. The workflow builds the engine from the commit of the tag, and that engine writes the artifact and its digest. So a defect of that commit is in the artifact. That release is immutable ([HW-PD-0009](0009-a-release-gets-all-its-assets-in-one-create-call-and-a-person-deletes-it-to-run-again.md)). The taxonomy release still does not wait on an engine release ([HW-DR-0088](../../decisions/0088-an-engine-release-and-a-taxonomy-release-have-disjoint-tag-namespaces-and-are-cut-independently.md)). It waits on the two runs of its own commit.

**`engine-windows.yml` runs on each push to `main`, and that trigger has no path filter.** Without it, a commit whose pull request named no engine path has no Windows run, and the gate refuses it. On `main` the concurrency group of the workflow names the commit. So a run on `main` never cancels the run of a different commit, and it never replaces one that waits. [HW-PD-0017](0017-ci-concurrency-is-per-ref-and-every-ref-but-main-cancels-a-superseded-run.md) rules that `main` keeps each run. A group for each ref keeps the run in progress, and it lets a newer run replace a run that waits. The job stays out of the ruleset. Its `pull_request` trigger keeps its path filter, which [HW-PD-0015](0015-a-condition-in-ci-may-take-work-away-and-never-grant-it-so-one-run-per-commit-comes-from-a-job-level-if.md) forbids only for a required check.

**The Windows run can come from a person.** The script accepts a run of `engine-windows.yml` from each event. When the run of a commit is cancelled, a person runs it again, or starts the workflow by hand at that commit.

## Consequences

An engine tag on a commit whose runs are not complete builds its archives and creates no release, and it publishes no crate. A taxonomy tag on such a commit builds nothing. The person who cuts the release runs the script before the tag, and [the release guide](../how-to/cut-a-release.md) says so in its step 6. When the `gate` job refuses, the guide says to wait for the two runs and then to run the failed jobs again.

No pull request runs a release workflow ([HW-PD-0012](0012-the-release-workflows-are-separate-from-ci-one-tag-value-serves-both-entry-points-and-fixtures-read-them-statically.md)). So `tools/ci/release-gate-fixtures.sh` is the only run of the gate before a tag. It also reads the three workflows as text, and it refuses a copy of one in which the job that publishes does not need `gate`. It finds that job by what the job holds and not by its name. It gives the script a fake `gh`, and the `headwater` job of `ci.yml` runs it on every push. Its decisive case is a commit whose `CI` run is green on a branch and absent on `main`.

Each push to `main` now starts one run on a hosted Windows runner. Before this record, only a pull request that named an engine path started one.

The gate reads the conclusion of a workflow run. It does not read which steps of that run were skipped. So a step of `ci.yml` that tests the tree and skips on a branch must run on a push to `main`. `tools/ci/probe-gate.sh` is the pattern: it writes `false` only on a push to a branch other than `main`. `tools/ci/merge-gate.sh` follows that pattern for four suites, and it also writes `false` on a pull request, which is never a run on `main`. Since 2026-12-23 it follows the pattern for one more output, which skips fourteen script suites by the paths of a change. Since 2026-12-25 a third output skips the JDK and the JetBrains suite in the same way. Each output is `true` on a push to `main`. `tools/ci/merge-gate-fixtures.sh` holds this for the merge gate: its first case is a push to `main`, which must write `true`. One step of `ci.yml` skips on `main` on purpose. It reports the findings of a change, and a push to `main` has no change to report.

A taxonomy tag on a commit that reached `main` before 2026-12-23 has no Windows run, because the push trigger of `engine-windows.yml` dates from that day. A person starts the Windows workflow by hand at that commit, as the paragraph above permits, and then runs the refused jobs again. A hand run of `publish-crates.yml` or `release-taxonomy.yml` for an older tag asks the gate the same question, so the same remedy applies.

This record opens again when a release ships a defect that a suite outside the two runs would have found. It also opens again when the ruleset requires the Windows job.

**Note of 2026-12-27.** `tools/repo/release.py publish` runs the same gate on the commit before it pushes the tag, and it stops when the gate refuses. The workflows still run the gate on the tagged commit.
