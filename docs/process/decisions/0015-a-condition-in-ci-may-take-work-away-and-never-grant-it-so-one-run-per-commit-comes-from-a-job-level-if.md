---
id: HW-PD-0015
status: current
status_since: 2026-09-27
summary: "The job-level if skips a duplicate pull_request run and grants nothing. No trigger filter replaces it, and each job name stays a literal."
last_verified: 2026-12-23
title: "A condition in CI may take work away and never grant it, so one run per commit comes from a job-level if"
provenance:
  warrant: asserted
  agency: agent
  drafted_by: claude-opus-5.5
  activity: draft
  evidence_basis: reconstructed
  reconstructed_from: "comments of `.github/workflows/ci.yml`: header rules 3 and 4 and the comments on the `if:` of the `engine` job"
relations:
  governs:
    - to: .github/workflows/ci.yml
      verified_revision: sha256:55079f36854eac12382df1872c505591b6d60ad39ee9f6c1014e71fb7a0e6134
    - to: tools/ci/probe-gate.sh
      verified_revision: sha256:45642b1f4ea6e540eaaf37590d5348c6c456237f3e073608082d94867daa3c23
    - to: tools/ci/merge-gate.sh
      verified_revision: sha256:54c23b66aac94224a8e30c0fb85c70abfece3ce98739672dedfab3dff288c48e
    - to: tools/ci/merge-gate-fixtures.sh
      verified_revision: sha256:b6d20fe1d33b146ffcd2018235de50cd40e17c0326adbdc8950f632356c92441
    - to: tools/ci/probe-gate-fixtures.sh
      verified_revision: sha256:2528224ae697152cb5b9ce330107d2ae1a997966988731b2ecf3b5693bcc2a47
---

# A condition in CI may take work away and never grant it, so one run per commit comes from a job-level if

## Context

Before this record, the reasons lived in comments of `.github/workflows/ci.yml` on 2026-09-27. The comments were header rules 3 and 4 (lines 44 to 50) and the comments on the `if:` of the `engine` job (lines 196 to 207). [Two triggers, one verdict](../evaluations/two-triggers-one-verdict-how-this-repository-s-ci-decides-where-a-job-runs-and-what-it-trusts.md#a-condition-that-only-takes-work-away-is-safe-and-that-is-why-one-run-per-commit-is-safe) holds the argument, and [Two triggers, one verdict](../evaluations/two-triggers-one-verdict-how-this-repository-s-ci-decides-where-a-job-runs-and-what-it-trusts.md#two-check-runs-of-one-name-and-what-settles-between-them) holds the measurement of two check runs on one commit.

A push to a branch of this repository that has an open pull request starts two runs on one commit. One is the `push` run and one is the `pull_request` run.

## Decision

**Take away, never grant.** A condition in `ci.yml` may skip work. It never gives a job a runner or an event that the job does not have without the condition.

**One run per commit.** The job-level `if:` of `engine` and `headwater` skips the `pull_request` run for a branch of this repository. The `push` run on the same commit already answers. A pull request from a fork keeps its run. When the `if:` is deleted, a fork gets the run that it had before. That is why the `if:` may read a field of a pull request and `runs-on` may not ([HW-PD-0013](0013-self-hosted-eligibility-in-ci-is-decided-by-the-event-alone-and-a-push-to-any-branch-is-eligible.md)).

**No trigger filter.** The `pull_request` trigger stays without a filter. A skipped workflow leaves a required check pending forever.

**Literal job names.** Each job `name:` is a literal. GitHub does not evaluate an expression in the name of a job that it skips, and it shows the source text instead.

## Consequences

A pull request from a branch of this repository shows two check runs of each required name on one commit. GitHub reads the pair together, so a skipped run never hides a failed one.

**Amended 2026-12-22: `tools/ci/probe-gate.sh` decides one suite.** The gate skipped three probe suites on a branch that changes no probe path. The owner took two of them, `tools/probe/oracle-fixtures.sh` and `tools/probe/probe-oracle-fixtures.sh`, out of CI. They now run before a paid run, as [HW-DR-0112](../../decisions/0112-the-additive-campaign-measures-eleven-actions-by-five-layers-in-seven-scenarios.md) records. The gate still decides `tools/probe/try-fixtures.sh`.

**Amended 2026-12-23: `tools/ci/merge-gate.sh` decides four suites.** The owner ordered a shorter wait before a merge ([#2630](https://github.com/headwater-ai/headwater/issues/2630)). The gate writes `after_merge=false` on a push to a branch other than `main` and on a `pull_request` event. Four suites of the `headwater` job then skip: `.githooks/fixtures.sh`, `tools/engine/color-fixtures.sh`, `.claude/hooks/fixtures.sh` and `tools/site/figures-fixtures.sh`. A push to `main` runs each one, and so does every other event and every value that the gate cannot read. The condition is on a step, so the job still runs and its name still reports. Each step skips on the literal `false` alone, so a gate that wrote nothing takes no work away. The `pull_request` arm is a deliberate difference from the probe gate. A pull request from a fork has no `push` run in this repository. Without that arm, an outside contributor keeps the whole wait. `tools/ci/merge-gate-fixtures.sh` holds the gate, and it refuses a sixth place in `ci.yml` that reads the output.

**Amended 2026-12-23: the merge gate reads the paths of a change.** The same script writes two more outputs, `engine` and `tools` ([#2630](https://github.com/headwater-ai/headwater/issues/2630)). Each is `true` on a push to `main`, on every event but `push` and `pull_request`, and on every value that the gate cannot read. On a branch push and on a pull request, the gate reads the paths from the merge base with `origin/main` to the head. An output is `false` only when that diff succeeds and names no path of its run set. The engine run set is every path but three kinds: a document under `docs/` that no engine source names, a path under `.headwater/ids/`, and `.headwater/capture-cost.jsonl`. The tools run set is `tools/`, `.githooks/`, `.claude/` and `.github/`. When `engine` is `false`, every step of the `engine` job after its gate step skips. When `tools` is `false`, fourteen script suites of the `headwater` job skip. Each condition is on a step, so both jobs still run and both names still report. Each step skips on the literal `false` alone. No trigger has a filter.

The engine run set is the rest of the tree and not a list of paths. The engine tests read this repository by name in many places outside `engine/`, and four searches for those reads each missed one. The three kinds that the set leaves out are what a change to documents alone names. The engine tests read some documents by name, so the gate reads the engine sources. A document is in the run set when a string literal of a Rust source under `engine/crates` names it, or names a directory above it. `docs` itself is the one such literal that the gate does not count. That is deliberate. Some engine tests read the whole corpus of this repository, so a change to a document that no source names can fail one. With `docs/` in the run set, no change skips at all. Of the 150 commits on `main` to `1a96b3922`, 1 names no path of the engine run set, and it names no path at all. 2 more name documents alone, and the engine steps run on each, because an engine source names a document of each. The owner accepted a looser test before a merge where a release stays safe ([#2630](https://github.com/headwater-ai/headwater/issues/2630)). [HW-PD-0036](0036-a-release-is-cut-from-a-commit-whose-full-suite-is-green-on-main-and-a-gate-script-refuses-any-other.md) keeps the release safe, because the push run on `main` runs every step. `tools/ci/merge-gate-fixtures.sh` holds the two outputs, and it declares each step of `ci.yml` that may read one.

A new condition that grants work, a filter on a trigger, or an expression in a job name is a defect under this record.
