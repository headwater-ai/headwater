---
id: HW-SPEC-orchestration-architecture
status: current
status_since: 2026-09-22
summary: "The six stages of a build-order run, what each one owns and never does, where the veto sits, and how claims order the merges."
last_verified: 2026-11-23
title: "Orchestration architecture"
provenance:
  warrant: asserted
  agency: agent
  drafted_by: claude-opus-5
  activity: draft
  evidence_basis: reconstructed
  reconstructed_from: "HW-EVAL-the-build-order-as-a-multi-agent-system, HW-PD-0001 through HW-PD-0007, and the five agent definitions, two commands and two skills this document governs, read at bddbac2b"
relations:
  traces_to:
    - HW-EVAL-the-build-order-as-a-multi-agent-system
    - HW-PD-0001
    - HW-PD-0002
    - HW-PD-0003
    - HW-PD-0004
    - HW-PD-0005
    - HW-PD-0006
    - HW-PD-0007
    - HW-PD-0022
    - HW-PD-0023
    - HW-PD-0025
  governs:
    - to: .claude/commands/next-run.md
      verified_revision: sha256:ff3bf7ab2aa540db97e647fd5d912d6b374c7cc86e974c06776a628196a81918
    - to: .claude/commands/next.md
      verified_revision: sha256:65438398940081eb75033a65eeb674007624aea69b885aaded52eeb0e0d93f4c
    - to: .claude/commands/next-experiment.md
      verified_revision: sha256:270efc411caed5a020fb846c7a09eac2f54e5d90554af816a098a5523435f7b5
    - to: .claude/agents/hw-queue.md
      verified_revision: sha256:9de674029827069d8f6fbda962e1d70929fed914ddc6c13c5288f28cff233e37
    - to: .claude/agents/hw-adjudicate.md
      verified_revision: sha256:f592617ef3457700823611f9bcecfb5fc2c898bd580150b9cd6abdb90f18f0e0
    - to: .claude/agents/hw-iterate.md
      verified_revision: sha256:d313e7a24da8b6e751c7afa1465262f0f8bf4e5a463d9c97a29c34b3f85abeae
    - to: .claude/agents/hw-build.md
      verified_revision: sha256:514d9bd8928adead987b1a24cc5ad55bb2aa46b8bd8c42346610acf2d7434c77
    - to: .claude/agents/hw-verify.md
      verified_revision: sha256:1608411f1139430ff5dbc7cf4f3743162a54831d6d553f4e7f9cefdaed8ba165
    - to: .claude/agents/hw-integrate.md
      verified_revision: sha256:6b3591141c22065cf43157c6da45fc1a9e588ce574c9d284b4defeb3f627e112
    - to: .claude/skills/hw-run-policy/SKILL.md
      verified_revision: sha256:90e6375ab97876c5fd9d19e0898f7ddfb769a885d1ca2aab240942c821af2472
    - to: .claude/agents/fixtures.sh
      verified_revision: sha256:185333ea04efeea26addf2257a14883a7f834927f0b084e7819de99c1525302f
    - to: .claude/skills/hw-verification-bar/SKILL.md
      verified_revision: sha256:369e10d5bb2d2c41ff9c3e5e377412e364320128368c8e4fa1e8a37a7f2976c7
---

# Orchestration architecture

One parent, six stages, and a merge decision that never leaves the parent.

## What this part states, and what the evaluation holds

This part states the architecture of the build order as it stands. [The build order as a multi-agent system](../evaluations/the-build-order-as-a-multi-agent-system.md) is the evidence under it, and the two documents do different work. The evaluation is a point-in-time record. It holds what a twenty-hour run and the runs after it measured about their own orchestrator. It holds the cost model those measurements settle, what the design refused, and the numbers a later run answers to. It stands as written, and nothing edits it to match a definition that moved.

This part carries no run number, no session identifier and no measurement. It states what each participant owns, what each one may never do, and where each decision is taken. An edit to an agent definition is an edit to this part, because a definition is the implementation and this is the statement of it.

The reader outside this repository is an adopter who runs an agentic loop over a corpus of their own. What transfers is the shape rather than the issue list. One parent rules and never builds. Six stages each own one act. A unit of cost decides where a stage boundary goes. A coordination channel carries no authority at all.

## The topology

```mermaid
flowchart LR
    owner(["the owner"]) -->|"/next-run"| parent["the parent<br/>doctrine, loop, veto"]

    parent -->|"top of the run"| queue["hw-queue"]
    parent -->|"one issue"| adjudicate["hw-adjudicate"]
    parent -->|"the note, any waits-on"| iterate["hw-iterate"]
    iterate -->|"the note, any waits-on"| build["hw-build"]
    iterate -->|"the branch, the attacks"| verify["hw-verify"]
    parent -->|"every ruling so far"| integrate["hw-integrate"]

    queue -->|"queue.jsonl, ordered"| parent
    adjudicate -->|"BUILD or REFUSE<br/>FOOTPRINT, DERIVED, FIXTURE"| parent
    build -->|"BRANCH, PR<br/>FIXTURE, PUSHED, EXPLORE"| iterate
    verify -->|"PASS or FAIL<br/>RAN, FIRED, UNCHECKED"| iterate
    iterate -->|"PASS or STOP<br/>ROUNDS, UNCHECKED, EXPLORE"| parent
    integrate -->|"MERGED<br/>REGENERATED, LEFT"| parent

    parent -.->|"the veto of a PASS, by SendMessage"| iterate
    iterate -.->|"each FAIL, by SendMessage"| build

    subgraph rundir["the run directory, under the git common dir"]
        direction LR
        doctrine["doctrine.md<br/>ten numbered lines"]
        ledger["log.jsonl<br/>findings.jsonl"]
        claims[("one create-only file<br/>per claimed artifact")]
    end

    parent -->|"reads, on a turn already paid"| doctrine
    parent -->|"claims the footprint"| claims
    claims -->|"widest footprint first"| integrate
    integrate -->|"releases the claims"| claims
    integrate -->|"one line per iteration"| ledger

    integrate ==>|"direct squash merge<br/>of a ready head"| checkout[("the shared checkout<br/>and origin/main")]
```

**A run is a tree and never a mesh.** Authority flows down from the parent, and a report flows back up. No stage instructs another stage. [HW-PD-0004](../decisions/0004-coordination-is-a-create-only-claim-and-authority-stays-on-the-tree.md) settles this on a live case. One session declined to edit a governed file on a peer session's reasoning, and that refusal was correct. A peer's message carries no owner authority. In a mesh, every agent adjudicates provenance on every message. On a tree, provenance is never in question. `hw-iterate` is a node of the tree, so its message to its builder flows down.

**Two channels cross the tree sideways, and neither one carries a decision.** The first is the claim store. The adjudicator declares the artifact footprint of a change. The parent claims each artifact on a turn it already pays for. A second claimant records what it waits on rather than failing. The second channel is the merge order that follows from those claims. The integrator enqueues the widest footprint first, and it enqueues a branch only after every branch that branch waits on.

**Every stage is an agent definition, and each one loads fresh on every dispatch.** The parent dispatches by name and pastes nothing a definition already states. Each definition declares its own model in its own front matter, so a per-stage model choice is one line rather than a paragraph of prose. Each stage returns a fixed report block, so a parent that has compacted acts by matching a block rather than by recalling a rule.

**Two skills carry what more than one stage obeys.** [`hw-run-policy`](https://github.com/headwater-ai/headwater/blob/main/.claude/skills/hw-run-policy/SKILL.md) holds the standing rulings and the environment of a run, and every stage invokes it before it begins. [`hw-verification-bar`](https://github.com/headwater-ai/headwater/blob/main/.claude/skills/hw-verification-bar/SKILL.md) holds the adversarial checks and the review questions behind them. `hw-iterate` chooses attacks from the bar. The builder runs them first, and the verifier runs them again.

## Roles and responsibilities

### The parent

[`.claude/commands/next-run.md`](https://github.com/headwater-ai/headwater/blob/main/.claude/commands/next-run.md) is the entrypoint and the parent's whole doctrine. [`.claude/commands/next.md`](https://github.com/headwater-ai/headwater/blob/main/.claude/commands/next.md) runs one iteration over the same definitions and the same two skills, at width one. There the merge belongs to the person in the session.

**The parent owns three things: the doctrine, the loop and the veto.** The doctrine is at most ten numbered lines and at most six hundred tokens. A run copies it into the run directory, so that a compacted parent acts from it alone. The loop dispatches the queue, fills the slots, and advances on each report. The veto is the merge decision on a final `PASS`, and it is the one judgment that never leaves the parent.

**The parent never builds, never merges by hand and never reads the board.** It runs no `gh` call and no `cargo build`. The pull request number arrives inside the report of `hw-iterate`, and merge state arrives inside the report of `hw-integrate`. Board state arrives as a queue file. The parent never runs `git show` or `git diff` against a build branch. Every build belongs to the integrator or to a worker's own worktree. [HW-PD-0003](../decisions/0003-a-dispatch-pays-when-it-retires-more-parent-turns-than-it-costs.md) is the rule under each of those refusals.

**The parent waits by ending its turn.** With agents in flight, an ended turn is the blocking wait, and each report wakes it. A check on a timer buys nothing and costs a turn at the parent's full context. Its prompt cache holds that context for an hour, so a report arrives warm whether or not the parent looked.

**A parent session ends every few merges, and the run outlives it.** The parent reads its whole context again on every call, so a long session pays more for each call than the call before it. `tools/run/supervise.sh` starts each session after the first. The first session starts the script in the background, after the owner's rulings are recorded and nothing is in flight. The `hw-run-policy` skill states the command. The script creates a drain file when a call passes a context threshold or when the session reaches a count of merges. In drain the parent starts no new stage, and it exits when nothing is in flight, because every subagent ends with its process. The next session reads the handover file of each issue and dispatches the stage that each one needs. A veto of a `PASS` whose `hw-iterate` ended with the old session goes back through the handover file as a failed verify. [HW-PD-0023](../decisions/0023-a-build-order-parent-restarts-every-few-merges-drains-to-zero-first-and-resumes-from-the-handover-files-on-disk.md) records the three rulings and the measurement.

**The parent escalates to a person on two conditions and rules on everything else.** A redirect that changes milestone order and a decision that needs an owner rather than an answer both go to the human. [`headwater-product-owner`](https://github.com/headwater-ai/headwater/blob/main/.claude/agents/headwater-product-owner.md) reads the whole board and writes one ruling block for each decision the owner owes. The parent records the owner's answer in the run's decisions file, and the next pass of the product owner posts that answer on the issue. Until then, the adjudication stage reads the recorded answer as the ruling. [`headwater-maintainer`](https://github.com/headwater-ai/headwater/blob/main/.claude/agents/headwater-maintainer.md) reports what a change left stale. Both propose, and neither accepts.

### The queue stage

[`.claude/agents/hw-queue.md`](https://github.com/headwater-ai/headwater/blob/main/.claude/agents/hw-queue.md) reads the whole issue list and the milestone list once. It writes the eligible issues into the run directory in order, with one `run-dir.sh queue` call for each issue. It never queues an issue labeled `paid-experiment`, and it names each one on an `EXPERIMENT:` line of its report ([HW-PD-0025](../decisions/0025-a-paid-try-runs-under-its-own-command-and-never-under-the-build-order.md)).

**It owns the population and the order.** It applies the value rule, sorts a defect above everything else, and marks each candidate with the artifacts that change most likely regenerates. The parent then reads one report and never the board. A board dump read once is re-read on every later turn of the run. An issue with an open GitHub `blocked by` link stays in its place, marked `blocked`, and `run-dir.sh next` holds it until the parent rules it `open`. So the queue raises a dependency to the parent and never decides it.

**It never claims an issue and never edits the board.** A claim belongs to the construction stage, so that the claim is atomic and survives an agent that dies. A misfiled issue, a finished milestone or a missing label is a line in this stage's report. [`headwater-product-owner`](https://github.com/headwater-ai/headwater/blob/main/.claude/agents/headwater-product-owner.md) owns the structure of the board and never its scope.

### The adjudication stage

[`.claude/agents/hw-adjudicate.md`](https://github.com/headwater-ai/headwater/blob/main/.claude/agents/hw-adjudicate.md) settles whether one issue's premise still holds, before anything is built.

**It owns the premise, the footprint and the decisive fixture.** It writes a note for the construction stage, which starts near an empty context and reads nothing the adjudicator saw unless the note carries it. Its report is a fixed block of four lines. They are the verdict, the paths the parent claims, the derived folds that nobody claims, and the decisive fixture. That fixture is the one test that would catch the thing the issue exists to prevent.

**Refusal is licensed in words, and a refusal is a completion rather than a failure.** [HW-PD-0002](../decisions/0002-adjudication-is-a-separate-stage-and-refusal-is-licensed.md) settles that this stage stands alone for exactly that reason. An agent handed a prescribed remedy implements the remedy and cannot find the error in it. An agent that first settles whether the premise holds can. A refusal has three kinds, and the parent rules on the kind rather than on the prose.

**It never builds and never edits the board.** Not a fixture and not a scaffold. The note says what to build, and the construction stage builds it.

### The loop stage

[`.claude/agents/hw-iterate.md`](https://github.com/headwater-ai/headwater/blob/main/.claude/agents/hw-iterate.md) owns the build, verify and rework loop for one adjudicated issue, and reports to the parent once ([HW-PD-0022](../decisions/0022-the-verify-and-rework-loop-for-one-issue-runs-below-the-parent.md)).

**It owns the intermediate verdicts and never the final one.** It dispatches the construction stage and a fresh verification stage, each in its own worktree. It chooses each verifier's attacks from [`hw-verification-bar`](https://github.com/headwater-ai/headwater/blob/main/.claude/skills/hw-verification-bar/SKILL.md). It sends each `FAIL` to the same builder by `SendMessage`, with the finding verbatim, and it never replaces the builder. It stops at the third `FAIL` of one issue. The parent rules its `PASS` or its `STOP`, and a veto of a `PASS` comes back to it.

**It never merges, never enqueues, never writes to the board and never reads the branch.** It reads verdicts and notes. The verifier reads the code, and that is why the verifier is a separate agent.

### The construction stage

[`.claude/agents/hw-build.md`](https://github.com/headwater-ai/headwater/blob/main/.claude/agents/hw-build.md) builds one adjudicated issue in a worktree of its own and opens the pull request. `hw-iterate` dispatches it.

**It owns the branch, the commits and the pull request.** It claims the issue on the board before its first commit, because a board claim is atomic and needs no coordinator. It extends the contract, the decision clause or the case table the note names before it writes any implementation. It runs the format gate and re-blesses each recorded fixture that the change moved before it pushes. It reports when the pull request is open, and it does not wait for continuous integration. The verifier waits for that run, and a red run comes back to the builder as a `FAIL` that names the failed checks.

**It never merges, never force-pushes and never touches the shared checkout.** The integrator alone writes `main`. A generating verb run in the shared checkout while a merge lands is the silent bad merge from the other direction.

**A `waits-on` line is the integrator's to honor rather than this stage's to build around.** Construction builds against `origin/main` as it stands. The integrator enqueues the awaited change first and this branch after it, and nothing merges `main` into a branch whose agent is still running.

### The verification stage

[`.claude/agents/hw-verify.md`](https://github.com/headwater-ai/headwater/blob/main/.claude/agents/hw-verify.md) attacks one branch adversarially and returns a verdict to `hw-iterate`, which dispatched it.

**It owns the attacks and the evidence, and never the ruling.** It detaches its own worktree at the branch and runs the attacks `hw-iterate` chose from [`hw-verification-bar`](https://github.com/headwater-ai/headwater/blob/main/.claude/skills/hw-verification-bar/SKILL.md). It leaves the workspace suite, clippy and the format check to CI, which it waits on last: CI runs them on the commit it detached at, so a second run here loads the host and adds no evidence. The builder's default `tools/run/pre-pr.sh` leaves the workspace suite to CI too. Its block reports what fired, what held, and every claim in the build note it could not test.

**A verdict of `PASS` says what the verifier ran, and never that the branch is sound.** The line of unchecked claims is what makes a verdict readable, and a verdict that omits it is a verdict nobody can calibrate. `hw-iterate` and the parent both know this when they rule.

**It edits nothing, and the tool list is the boundary.** The definition grants no `Edit` and no `Write`, because a verifier able to repair a branch verifies its own repair.

### The integration stage

[`.claude/agents/hw-integrate.md`](https://github.com/headwater-ai/headwater/blob/main/.claude/agents/hw-integrate.md) hands every ruled pull request to the GitHub merge queue and waits for each to land or be ejected ([HW-PD-0020](../decisions/0020-merges-go-through-the-github-merge-queue-one-squash-commit-per-pull-request.md)). Then it moves the shared checkout, rebuilds and regenerates once, and writes back to the board.

**It is the sole owner of the shared checkout and of that checkout's engine target.** Depth one is a mutex rather than a tuning constant, because every merge touches the same checkout, the same target directory and the same `origin/main`. Two of them at once would check out `main` in one directory together.

**A fresh integrator runs each dispatch and exits with it.** A long-lived integrator accumulates every merge it ran and then compacts, which is the parent's own failure one level down.

**The queue tests the composition, so a branch that is only behind `main` is not brought current by hand.** The queue runs CI on the tip of a group built from `main` and the queued heads. It lands one squash commit for each pull request. The integrator merges `main` into a branch on two conditions only. The queue ejects the branch for a conflict, or GitHub reports a conflict before the integrator enqueues it. It reports an ejected pull request with the failing check, and the parent rules on it again.

**Amended 2026-12-17: the integrator merges directly, and there is no queue ([HW-PD-0030](../decisions/0030-merges-are-direct-squash-merges-of-a-head-whose-required-checks-passed-with-no-merge-queue.md)).** The integrator waits until each required check has a success on the ruled head, and then squash-merges it with `--match-head-commit`. A pull request that GitHub reports `CONFLICTING` goes back to its builder, who merges `origin/main` into the branch. Nothing tests the composition before a merge, so a red `main` is fixed forward by a pull request. The integrator does not move the shared checkout, rebuild or regenerate. The paragraph that opens this section and the one above state the stage while the queue ran.

**It fuses six mechanical acts that all touch the one checkout.** The merge, the rebuild, the regenerate, the write-back, the claim release and the ledger line are one dispatch rather than six parent turns. It rebuilds the engine before it regenerates, once after the last merge of the dispatch. A binary built before the merges writes what the previous engine produced, and then passes its own output.

**It never rules and never edits a file by hand.** The definition grants no `Edit` and no `Write`, and that is the boundary. A pull request the parent did not rule on is not this stage's to enqueue, whatever the verdict says. A derived artifact left stale by a merge is a small pull request of its own rather than a hand edit of `main`.

## What the nine rulings settle

Nine records under [`docs/process/decisions/`](../decisions/README.md) settle this architecture. Each one owns a different part of it, and this part cites each rather than restating the argument.

**[HW-PD-0001](../decisions/0001-orchestration-prose-has-one-owner-per-sentence.md) decides where any sentence of orchestration prose lives.** Eight ordered tests answer it, and the first test that matches wins. A rule a check reads goes to the taxonomy. A rule the parent obeys on every turn goes to the doctrine block. A rule one stage obeys goes to that stage's definition. A rule two or more stages obey goes to a skill. A rule every agent obeys goes to `CLAUDE.md`. A sentence that changes per dispatch goes to the dispatch template. Measurement and rationale go under `docs/`. One further test applies to every sentence: ask who performs the action the sentence constrains. A sentence whose performer is not its reader needs a check rather than a reader.

**[HW-PD-0002](../decisions/0002-adjudication-is-a-separate-stage-and-refusal-is-licensed.md) keeps adjudication apart from construction and licenses refusal.** The boundary costs one parent turn per issue over a fused shape, and the ruling pays that turn deliberately. A whole run whose adjudicators return "build as specified" on every slot is the condition that reopens the record, and nothing else is.

**[HW-PD-0003](../decisions/0003-a-dispatch-pays-when-it-retires-more-parent-turns-than-it-costs.md) fixes the unit of cost, and the unit is not a token.** One parent turn at the parent's full context is the unit, because the parent re-reads its whole context on every turn. A dispatch is worth making only when it retires more parent turns than the one it spends. The integrator passes that test and a fresh agent per poll fails it. A change to the run states which of three quantities it serves: fewer parent turns, a smaller parent context, or a smaller agent context.

**[HW-PD-0004](../decisions/0004-coordination-is-a-create-only-claim-and-authority-stays-on-the-tree.md) moves coordination off the parent and keeps authority on the tree.** A claim is a file opened create-only, under a run directory that every worktree reaches with one command and no socket. A claim file is never empty, because it holds the issue and the branch that made it. A second claimant records what it waits on, and the integrator merges in footprint order. The veto and the instruction to re-verify a delta stay messages from the parent to a named agent. Each carries a decision that only the parent may make. A wait that one agent starts never outlives that agent.

**[HW-PD-0005](../decisions/0005-the-ledger-is-split-its-tabular-parts-are-jsonl-and-its-totals-are-derived.md) splits the ledger so that each part reads alone.** `doctrine.md` holds the parent's ten lines and reads without any other part. `log.jsonl` holds one object per iteration and `findings.jsonl` one object per open finding, each read by the line. `lessons.md` and `decisions.md` stay prose, because the owner reads them. Every total across iterations is derived when it is wanted and is never stored. The integrator writes the log line at the end of each merge.

**[HW-PD-0006](../decisions/0006-the-entrypoint-keeps-its-name-and-becomes-a-resumable-run.md) keeps the entrypoint's name and makes a run resumable.** The orchestrator is the one agent that cannot be reloaded. A subagent gets its definition fresh on every dispatch, and the parent runs in a person's own session. So a run writes its directory from the first iteration, and a compaction, a crash or a second invocation reads that directory and continues. Since HW-PD-0023, the directory also holds a handover file for each issue in flight, so a restarted parent continues without the context of the old one. The parent reads the doctrine on a turn it already pays for rather than on a re-read turn of its own. Each stage declares its model in its own front matter.

**[HW-PD-0007](../decisions/0007-a-background-wait-caps-below-the-cache-lifetime-and-re-issues-itself.md) bounds a background wait under the prompt-cache lifetime.** A subagent's cache holds its context for about five minutes. A turn that wakes after that pays to write the whole context back rather than to read it. So a wait that might run longer is wrapped in a timeout under the lifetime and re-issued on return. Each bounded call is one blocking loop, ended before the agent that started it exits. The parent is exempt, because its own cache holds for an hour.

**[HW-PD-0021](../decisions/0021-a-subagent-waits-in-the-foreground-because-a-background-wait-wakes-its-parent.md) runs that bounded wait in the foreground.** A subagent whose only work left is a background wait ends its turn. Each attempt then wakes its parent at the full context of the parent. So `hw-verify` waits on continuous integration and `hw-integrate` waits on the merge queue, each with `wait-for.sh` in the foreground, and each keeps its turn. `hw-iterate` and the parent wait on agents, not on a condition, so they end their turn and run no `wait-for.sh`.

**[HW-PD-0022](../decisions/0022-the-verify-and-rework-loop-for-one-issue-runs-below-the-parent.md) moves the loop for one issue below the parent.** Each `FAIL` woke the parent at its full context, so one agent per issue now owns build, verify and rework. The parent wakes for its report and rules the final verdict. The builder does not dispatch its own verifier, because that verifier would then not be independent. The instruction to rework a `FAIL` now goes from `hw-iterate` to its own builder, down the tree that HW-PD-0004 keeps.

**[HW-PD-0023](../decisions/0023-a-build-order-parent-restarts-every-few-merges-drains-to-zero-first-and-resumes-from-the-handover-files-on-disk.md) restarts the parent every few merges.** Run `20260927-0443` read a mean of 179k tokens of context for each parent call, over 1,368 calls. A loop script now starts a fresh parent session when a call passes 130k tokens or the session reaches four merges. The old session drains to zero first, because a subagent ends with its parent. The actor that ends a stage writes a handover file, and the next session resumes from it. Rework after a restart goes to a fresh builder, because the old one ended with the old parent.

## Where each part of this architecture lives

The front matter of this part declares a `governs` edge onto each `.claude/` file below. That relation is `created_by: agent`. An agent writes the edge with `headwater new --relates governs=<pattern>` when it creates a document, and by hand after that. The merge ruling on a reviewed pull request accepts it ([HW-DR-0104](../../decisions/0104-an-agent-writes-governs-traces-to-and-cited-in-through-the-verb-and-the-review-of-its-pull-request-is-the-acceptance.md)). So the author of each change keeps both the edge and the row true, and no check reports a definition that neither one reaches.

| File | What it holds |
|---|---|
| [`.claude/commands/next-run.md`](https://github.com/headwater-ai/headwater/blob/main/.claude/commands/next-run.md) | The entrypoint: the value rule, the doctrine block, the loop, the veto, the resume form and the dispatch template |
| [`.claude/commands/next.md`](https://github.com/headwater-ai/headwater/blob/main/.claude/commands/next.md) | The single-iteration form over the same definitions and skills, with the merge left to a person |
| [`.claude/commands/next-experiment.md`](https://github.com/headwater-ai/headwater/blob/main/.claude/commands/next-experiment.md) | One paid try of the tuning round, in a session of its own and never inside `/next-run`: the steps over the verbs of `tools/probe/try.sh` and the plain report to the owner ([HW-PD-0025](../decisions/0025-a-paid-try-runs-under-its-own-command-and-never-under-the-build-order.md)) |
| [`.claude/agents/hw-queue.md`](https://github.com/headwater-ai/headwater/blob/main/.claude/agents/hw-queue.md) | The queue stage: the eligible population, the selection order, the collision marks and the `EXPERIMENT` line for an issue it never queues |
| [`.claude/agents/hw-adjudicate.md`](https://github.com/headwater-ai/headwater/blob/main/.claude/agents/hw-adjudicate.md) | The adjudication stage: the premise, the claimed footprint and the derived folds, the decisive fixture and the three kinds of refusal |
| [`.claude/agents/hw-iterate.md`](https://github.com/headwater-ai/headwater/blob/main/.claude/agents/hw-iterate.md) | The loop stage: the dispatch of the builder and each verifier, the rework by resume, the checkpoint at each stage boundary, the stop at the third FAIL and the report |
| [`.claude/agents/hw-build.md`](https://github.com/headwater-ai/headwater/blob/main/.claude/agents/hw-build.md) | The construction stage: the worktree, the contract-first order, the pull request and the write boundary |
| [`.claude/agents/hw-verify.md`](https://github.com/headwater-ai/headwater/blob/main/.claude/agents/hw-verify.md) | The verification stage: its own worktree, the suite, the chosen attacks and the verdict block |
| [`.claude/agents/hw-integrate.md`](https://github.com/headwater-ai/headwater/blob/main/.claude/agents/hw-integrate.md) | The integration stage: the merge, the rebuild, the regenerate, the write-back, the claim release and the ledger line |
| [`.claude/skills/hw-run-policy/SKILL.md`](https://github.com/headwater-ai/headwater/blob/main/.claude/skills/hw-run-policy/SKILL.md) | The standing rulings, the environment of a run, and the same list read for cost |
| [`.claude/skills/hw-verification-bar/SKILL.md`](https://github.com/headwater-ai/headwater/blob/main/.claude/skills/hw-verification-bar/SKILL.md) | The adversarial checks a branch survives before it merges, and the review questions behind them |
| [`.claude/agents/headwater-product-owner.md`](https://github.com/headwater-ai/headwater/blob/main/.claude/agents/headwater-product-owner.md) | Board judgment: milestone order, what is finished and unclosed, the rulings the owner owes, ruling write-back and epic closure |
| [`.claude/agents/headwater-maintainer.md`](https://github.com/headwater-ai/headwater/blob/main/.claude/agents/headwater-maintainer.md) | What one change touched, what it left stale, and what the corpus is owed |
| [The evaluation](../evaluations/the-build-order-as-a-multi-agent-system.md) | The measurements under every ruling above, and the numbers a later run answers to |
| [`docs/process/decisions/`](../decisions/README.md) | The nine rulings this part states, each with the argument that settled it |
