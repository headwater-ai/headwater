---
id: HW-EVAL-two-triggers-one-verdict-how-this-repository-s-ci-decides-where-a-job-runs-and-what-it-trusts
status: current
status_since: 2026-09-21
summary: "The event that started a run decides which of two machines it takes, and every other condition in the workflow can only take work away."
last_verified: 2026-12-16
title: "Two triggers, one verdict: how this repository's CI decides where a job runs and what it trusts"
provenance:
  warrant: asserted
  agency: agent
  drafted_by: claude-opus-5
  activity: measure+draft
  evidence_basis: evidenced
relations:
  governs:
    - to: .github/workflows/ci.yml
      verified_revision: sha256:fe387a6fa610ec6a02362fac798765fe8cc052ca3a1d7b683c6a5302c26d9603
---

# Two triggers, one verdict: how this repository's CI decides where a job runs and what it trusts

This repository is public, it has one maintainer, and since 2026-09-21 it builds itself on self-hosted runners. Those three facts together decide the shape of `.github/workflows/ci.yml`, and until this document nothing stated the shape as a whole. The rules lived in the header comment of the workflow. That is where a person editing the file meets them, and nowhere a person asking how the arrangement works would look. This evaluation is that statement. The workflow keeps the rules an editor must obey, and this document carries the reasoning and the measurements behind them. The decisions it measures are records of their own, [HW-PD-0013](../decisions/0013-self-hosted-eligibility-in-ci-is-decided-by-the-event-alone-and-a-push-to-any-branch-is-eligible.md) to [HW-PD-0019](../decisions/0019-ci-runs-actions-from-the-actions-organization-only-and-carries-no-build-state-between-self-hosted-jobs.md), and a later change supersedes one of them by identifier.

The reader outside this repository is an adopter who runs `headwater check` over a corpus of their own in CI. They are considering a self-hosted runner because a hosted one is slow. The security argument below is the part that transfers, and it transfers with nothing changed. It is a property of how GitHub dispatches workflow runs, rather than a property of this corpus. The last section separates that from the part that belongs here.

Three subjects sit next door and are not here. [DEVELOPING.md](https://github.com/headwater-ai/headwater/blob/main/DEVELOPING.md) carries what CI runs, gate by gate. A fixture suite holds that list against the workflow in both directions, so this document does not repeat it. The runner containers are provisioned outside this repository, and their threat model and incident runbook live with that provisioning. [One clone, many agents](one-clone-many-agents-how-this-repository-isolates-the-sessions-that-build-it.md) carries how several sessions share one checkout, which is the question next to this one and not this one.

## The only boundary is the event, and it is the only one that can be

A fork can open a pull request against this repository. That pull request runs **the fork's own copy of the workflow file**, including any line the fork rewrote. So no condition written here defends against a hostile fork. A fork may delete a condition, invert it, or hardcode the self-hosted labels in place of the expression that chooses them.

One fact is not like the others. A `push` event fires only for a ref actually written to this repository, and writing one needs an access nobody outside the project holds. A fork pushes to the fork, and that fires a `push` in the fork. So `github.event_name == 'push'` is a claim about how the run was created, and a fork cannot make it true.

A `merge_group` event has the same property. GitHub starts it when the merge queue builds a group. The group holds `main` and the heads of the queued pull requests, and only a person with write access can queue one. A fork can open one of those pull requests, but it cannot put it in the queue. So the workflow treats `merge_group` as it treats `push`, and both are eligible for the self-hosted runner.

That is why self-hosted eligibility is written as a test on the event and never as a test on which repository opened the pull request. The second test reads `github.event.pull_request.head.repo.full_name`, which is webhook data that the pull request's author cannot forge. The distinction that matters is not whether the field is trustworthy. It is that the *condition reading it* lives in a file the author owns on their own fork. So the field is sound as data and unsound as a gate.

What actually stops a hostile fork's run is a repository setting rather than anything in the workflow. `fork_pr_contributor_approval` stands at `all_external_contributors`, which is the strictest value GitHub offers. Every run started by anyone outside this repository waits for a manual approval before a step executes. The workflow header states the rule that follows: never approve a run whose diff touches `.github/` without reading that diff first. Nothing enforces that sentence, and no expression substitutes for it.

A `push` is trusted in a narrow sense, and the narrowness matters. Trusted means written by someone with commit access, and not read by a person before it ran. The build-order agents push branches and open pull requests before anyone reviews them. A dependency that a `cargo build` pulls in can also run arbitrary code as its own build script. So the runner is one ephemeral container per job, and the container is what bounds a compromised dependency. It confines one to that job's cache volumes, and to a network that reaches nothing beside the runner.

## A condition that only takes work away is safe, and that is why one run per commit is safe

Until 2026-09-21 a pull request opened from a branch of this repository built the same commit twice. A `push` run built it on the self-hosted containers, and a `pull_request` run built it again on a GitHub-hosted runner. Both reported under the same two names onto the same head commit.

Both jobs now carry a condition that skips the `pull_request` run when the head repository is this repository. Deleting that condition, which a fork may do, gives the fork the run it would have had anyway: a GitHub-hosted runner, behind the same approval. Inverting it makes the fork's own run skip. The condition decides which of two runs does the work, and never which machine a run may use. So it grants a fork nothing it did not already hold.

The `pull_request` trigger stays, and the reason is a distinction GitHub documents and this repository depends on. A job skipped by its own condition reports success to a required status check. A **workflow** skipped by a trigger filter reports nothing at all, and the required check then waits forever. Removing the trigger would therefore make every fork pull request unmergeable, because a fork has no `push` run here to answer in its place.

## Two check-runs of one name, and what settles between them

A pull request from this repository now puts two check-runs of each required name on its head commit. One is the real conclusion from the `push` run, and one is a skipped result from the `pull_request` run. A merge gate that read only the most recent of those would be a gate a skip could satisfy.

GitHub reads them together rather than taking the latest. Its troubleshooting page states the rule for a name shared by two sources, which is that both must pass. The failure it documents for duplicate job names is a blocked merge rather than a masked one. This repository has measured the case. On 2026-09-21 commit `6751719d` failed both jobs on its `push` run while its `pull_request` run skipped, and the pull request read `BLOCKED`. Three superseded commits on pull requests #999 and #1001 carry the same disagreement in both completion orders, and each reports a combined state of failure.

One attempt to avoid the duplicate is recorded here because it looks correct and is not. A job name accepts an expression, so a skipped job can be given a name the ruleset does not require. The `push` run evaluates such an expression correctly. A job that GitHub **skips** does not: commit `0bf99400` reported both skipped check-runs with the raw expression text as their name. The names are literals, and they have to stay literals.

## What a pull request is tested at, and what nobody tests before a merge

A `push` run checks out the branch. So a pull request is tested at its head and never at its merge with `main`.

The run this replaced did check out the merge commit, and it is worth being exact about how much that was worth. The `pull_request` event fires on `opened`, `synchronize` and `reopened`, and all three are about the head branch. A base branch that moves afterwards causes GitHub to recompute the merge ref and starts no run, so the green check is never recomputed. That test therefore covered the merge with `main` as `main` stood at the last push to the head. Of the eight pull requests merged before the change, four went in with a head one commit behind `main`. For those four the check had certified a composition that never landed.

Until the merge queue, the run on `main` was the composition check. It is still the one run the workflow never cancels, for that reason. [The check layer](../../spec/check-layer.md) already rules the gap ordinary. Hook and CI can disagree only when the mainline moved, and the evaluation that counts is the one against the final merge base.

Closing the gap exactly costs one ruleset field. Turning on `strict_required_status_checks_policy` requires every head to contain the tip of `main` before merging. Under squash-only merges with linear history, a head that contains `main` squashes into the tree it already has. The field was off when this document was written, on a measurement. Of the last 40 runs on `main`, 39 were green, and the one failure was a runner error. By 2026-09-27 the ruleset had it on, and every merge put each other ruled branch behind `main` and cost it a full CI run.

The merge queue closes the gap without that cost ([HW-PD-0020](../decisions/0020-merges-go-through-the-github-merge-queue-one-squash-commit-per-pull-request.md)). It builds a group from `main` and up to five queued pull requests. It runs both required jobs on the tip of the group under the `merge_group` event. Then it lands one squash commit for each pull request. So the composition is tested before it lands, and the strict field goes off again. Each queue entry has its own ref, so the concurrency group, which is keyed on the ref, never cancels one entry's run with another's. The queue's own branches are excluded from the `push` trigger, so a queued commit is built once.

**Amended 2026-12-17: the merge queue is gone, and the gap is open again by choice ([HW-PD-0030](../decisions/0030-merges-are-direct-squash-merges-of-a-head-whose-required-checks-passed-with-no-merge-queue.md)).** The owner turned the queue off, because it ejected pull requests for reasons outside them, and accepted that `main` can break. No `merge_group` run exists, and the `push` trigger has no exclusion. The run on `main` is again the only composition check, as it was before the queue. The strict field stays off. The two paragraphs above and the `merge_group` paragraph of the section on triggers state what was true while the queue ran.

## The two runners cache different things, because they are different shapes

A GitHub-hosted runner starts empty. It restores a cargo cache and a pip cache through `actions/cache`, because without them every dependency rebuilds on every run.

The self-hosted container takes neither. Its cargo registry and its sccache directory are bind mounts that outlive each job's container. Restoring an archive over them would be an upload and a download, in place of a directory that is already correct.

Its `engine/target` is deliberately **not** carried between jobs. Two attempts to carry it broke the checkout and then the fixture suite in turn. A persistent directory inside the checked-out tree is a directory `actions/checkout` cannot remove. A symlink to one is a file the fixture scratch copies collect. So a self-hosted job always builds into a cold target directory, and sccache is what makes that cheap.

A run's cancellation is keyed on the ref rather than on the event. Keying it on the event, which is what the workflow did until 2026-09-21, exempted from cancellation exactly the runs that occupy the runner. The queue that made cancellation worth having is made of `push` runs. Every ref but `main` cancels a superseded run, and `main` never does.

## A full pool sends a push run to a hosted runner, and the router can only take work away

On 2026-09-23 the self-hosted pool was the slow part of CI. On that day, 84 jobs of `push` runs waited 11.8 hours in the queue and ran for 6.4 hours. The mean wait was 8.4 minutes, the longest wait was 35.6 minutes, and 30 waits were longer than 10 minutes. The pool is three slots on one host, and it was two slots for most of that day. Each run is two jobs.

A hosted runner is slower than a free slot, and faster than a full one. Over 35 green self-hosted runs, `Engine tests` took 3.2 minutes and `headwater check` took 6.8 minutes, as means. From 2026-09-15 to 2026-09-20 the same jobs took about 5.8 and 9.3 minutes on a hosted runner. So each job costs about 2.5 minutes more on a hosted runner. A queued job waits for a slot to become free, and a slot becomes free after 3 to 7 minutes.

The `route` job applies that comparison before the two jobs start. It runs on a hosted runner, because a job that measures a full queue cannot wait in that queue. It lists the queued and running jobs of this repository that ask for the `headwater` label. It uses the run's own token with `actions: read`, and that token cannot list the runners themselves. The rule is this: self-hosted when no such job is queued and the running ones plus two fit the pool, and hosted otherwise. The pool size is the variable `CI_SELF_HOSTED_SLOTS`, three when it is not set. Two routers that read the pool at the same time can both choose it. That costs one wait, which is what every run paid before the router existed.

The router obeys the rule of the section on conditions above, and the proof is in the expression and not in the script. The router gives one word, `overflow`. Each job compares it with the literal `'true'` inside the same `runs-on` expression that first tests for a `push` or a `merge_group`. A `pull_request` run gets a hosted runner whatever the router says. A `push` or `merge_group` run gets `CI_RUNNER` or a hosted runner, and no value of the word gives it a third label. So the router can move work from the self-hosted pool to a hosted runner, and it cannot move work in the other direction.

A router that fails must not skip the jobs, and the reason is the rule about skipped jobs above. By default, a job whose `needs:` fails or skips is skipped too, and a skipped job reports success to a required check. A router that failed on a fork pull request would therefore pass it without a test. Two mechanisms stop this. The router has no condition of its own, and its one step continues on an error and has a two-minute limit. An error, a missing permission or an answer it cannot read gives an empty word or `false`. The router can also fail as a whole job, when GitHub loses its runner or cannot set it up. For that case, the condition of each job opens with `!cancelled()`, so the job runs after a failed router. In both cases the word is empty or `false`, and the jobs run where they ran before the router existed. The branch that added the router showed each route and the fallback on its own `push` runs.

**Re-measured on 2026-12-16, and superseded in part.** The 2.5 minutes above no longer hold. On the push runs of 2026-12-15 and 2026-12-16, `headwater check (advisory)` took a median of 42.7 minutes self-hosted (n=18) and 77.0 minutes hosted (n=53). `Engine tests` took 13.8 minutes (n=20) and 16.7 minutes (n=71). So a slot is worth 34 minutes to the advisory job and about 3 minutes to `Engine tests`. [HW-PD-0029](../decisions/0029-engine-tests-always-runs-hosted-and-a-push-run-s-advisory-job-overflows-to-a-hosted-runner-only-on-a-full-pool.md) records the change that follows. `Engine tests` always runs on a hosted runner, and a push run asks the pool for one slot. The router also writes the time of the route, so that the advisory job can report how long a run took.

## What transfers, and what belongs to this repository

The event argument transfers whole. Any adopter with a public repository and a self-hosted runner faces the same asymmetry, and the same three settings answer it. Route the runner on the event. Hold fork pull requests for approval. Read the diff of anything that touches the workflow directory before approving it. The reasoning about skipped jobs against skipped workflows transfers too, because it is a property of required status checks rather than of any corpus.

What does not transfer is every number above. The cadence that makes strict status checks too expensive here is this repository's cadence. An adopter who merges twice a week should turn strict on rather than off. The split between a hosted cache and a bind mount is a property of owning the host. The decision to build into a cold target directory is the consequence of two specific failures rather than a general rule.

Two records name defects in the file this document governs, and neither is closed by it. [HW-OBL-0145](../obligations/0145-the-ci-job-named-advisory-carries-every-blocking-shell-suite-in-the-repository.md) records that the job named advisory blocks on most of its steps: 48 of 55 when the record was last verified, on 2026-09-21. On 2026-10-03 the job has 79 steps. [HW-OBL-0173](../obligations/0173-four-inline-gates-in-the-workflow-decide-an-exit-status-and-no-suite-provokes-one.md) records that four inline gates in the workflow decide an exit status and no suite provokes one.
