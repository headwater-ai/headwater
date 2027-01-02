---
id: HW-SPEC-orchestration-architecture
status: current
status_since: 2026-09-22
summary: "The six stages of a build-order run, what each one owns and never does, where the veto sits, and how claims order the merges."
last_verified: 2026-12-30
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
    - HW-PD-0021
    - HW-PD-0023
    - HW-PD-0025
    - HW-PD-0030
    - HW-PD-0031
    - HW-PD-0032
    - HW-PD-0033
    - HW-PD-0034
    - HW-PD-0038
  governs:
    - to: .claude/commands/next-run.md
      verified_revision: sha256:710b59ae77486c1f3e1ab9cbe58a8b181a9c11327bf3605a746abdadcfe5c5b8
    - to: .claude/commands/next.md
      verified_revision: sha256:c9cf183c8fb6f3423b2440aebdbf9aae441320f8217d8e6086563e919ec49077
    - to: .claude/commands/next-experiment.md
      verified_revision: sha256:806a16bad866d71e297679f4955ba23381fc40d3b656df09cbdcf93f99bfa7df
    - to: .claude/agents/hw-queue.md
      verified_revision: sha256:4bbcfcbd37d31a9310d3bcf108af3ecb95f86795af5fed75affbd0785eafd1d2
    - to: .claude/agents/hw-adjudicate.md
      verified_revision: sha256:94b23bc95cf9d08f806ab0806a4726fb237db30786e4acc63554af376f289bf4
    - to: .claude/agents/hw-build.md
      verified_revision: sha256:6a14734e17ac21ef84c80f97135c2cea214f84a69e96f576fa917b88ec391e8f
    - to: .claude/agents/hw-explore.md
      verified_revision: sha256:ad30bd17a58cbfc8034d8d2654f76eb784f4c1e365b2075cae43f6d8e28d0be9
    - to: .claude/agents/hw-verify.md
      verified_revision: sha256:3258a1f30cc28705e3561a6d3bcae1a3f7704291e42ecace2eca51eda02eb116
    - to: .claude/agents/hw-integrate.md
      verified_revision: sha256:4eacf61d18730a1fb409a4e1da13871dc0cdbd3be0f4626750507f9e8e4fa89d
    - to: .claude/skills/hw-run-policy/SKILL.md
      verified_revision: sha256:d471d4aa2e0a55695975d62859c1c73a2181c0f07dc9cafff475daee21ed2da3
    - to: .claude/skills/hw-run-parent/SKILL.md
      verified_revision: sha256:a3baff45f8907de2f45a83459b26ae450a5821dfe169302ce21f032998e3c4b6
    - to: .claude/agents/fixtures.sh
      verified_revision: sha256:ba78a4a8ac0230e40499f51cb5361b0ad5caed791f6624d89ff78a4b307262c2
    - to: tools/run/build-note-fixtures.sh
      verified_revision: sha256:e67e3724c50b3cc5bf911c94da8ee777a213a91e04ffa65a171b98365a784b6b
    - to: tools/run/build-note.py
      verified_revision: sha256:415d24a46eb6130200a389cfdcd22b551bb5fcd0ec50265a8fb66d947cb5ca5c
    - to: tools/run/build-note.sh
      verified_revision: sha256:ccd6e76f86f4399745c9614396990dd4553eec43ce49385ec10fe3f6840df96e
    - to: tools/run/iterate-fixtures.sh
      verified_revision: sha256:a85571036c26b15b5653da40f634c8627915716b252cba8905fb015b41a7cfa9
    - to: tools/run/iterate.sh
      verified_revision: sha256:3b6916235580fd14244cd74fa3c88b44adbaf5174eb4a158cae149866d7d19be
    - to: .claude/skills/hw-verification-bar/SKILL.md
      verified_revision: sha256:97bf43548e8126e679708a11f22b6aa63db47fb495a7a77635f2ba67159e8bfb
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
    parent -->|"the note, any waits-on"| iterate["tools/run/iterate.sh<br/>a script, no model"]
    iterate -->|"the note, any waits-on"| build["hw-build"]
    iterate -->|"the green head, the attacks"| verify["hw-verify"]
    build -->|"one question"| explore["hw-explore"]
    build -->|"the branch"| maintainer["headwater-maintainer"]
    parent -->|"every ruling so far"| integrate["hw-integrate"]

    queue -->|"queue.jsonl, ordered"| parent
    adjudicate -->|"BUILD or REFUSE<br/>FOOTPRINT, DERIVED, FIXTURE"| parent
    build -->|"BRANCH, FIXTURE, EXPLORE<br/>UPKEEP, SHIPPED, NEXT, LEARNED"| iterate
    verify -->|"PASS, FAIL or BLOCKED<br/>FIRED, CASES, FOLLOWUPS, UNCHECKED"| iterate
    maintainer -->|"Stale, Owed"| build
    explore -->|"paths, line ranges, symbols"| build
    iterate -->|"PASS, STOP or BLOCKED<br/>PR, HEAD, ROUNDS, UNCHECKED"| parent
    integrate -->|"MERGED<br/>REGENERATED, LEFT"| parent

    parent -.->|"the veto of a PASS, by checkpoint"| iterate
    iterate -.->|"each FAIL, by resume"| build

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

**A run is a tree and never a mesh.** Authority flows down from the parent, and a report flows back up. No stage instructs another stage. [HW-PD-0004](../decisions/0004-coordination-is-a-create-only-claim-and-authority-stays-on-the-tree.md) settles this on a live case. One session declined to edit a governed file on a peer session's reasoning, and that refusal was correct. A peer's message carries no owner authority. In a mesh, every agent adjudicates provenance on every message. On a tree, provenance is never in question. The loop script is a node of the tree, so what it sends to its builder flows down.

**Two channels cross the tree sideways, and neither one carries a decision.** The first is the claim store. The adjudicator declares the artifact footprint of a change. The parent claims each artifact on a turn it already pays for. A second claimant records what it waits on rather than failing. The second channel is the merge order that follows from those claims. The integrator merges the widest footprint first, and it merges a branch only after every branch that branch waits on.

**Every stage but one is an agent definition, and each one loads fresh on every dispatch.** The parent dispatches by name and pastes nothing a definition already states. Each definition declares its own model in its own front matter, so a per-stage model choice is one line rather than a paragraph of prose. Each stage returns a fixed report block, so a parent that has compacted acts by matching a block rather than by recalling a rule. The loop stage is a script. It starts two of the definitions, `hw-build` and `hw-verify`, as processes of its own.

**Three skills carry the rules of a run that no single definition holds.** [`hw-run-policy`](https://github.com/headwater-ai/headwater/blob/main/.claude/skills/hw-run-policy/SKILL.md) holds what two or more stages obey, and every stage invokes it before it begins. [`hw-run-parent`](https://github.com/headwater-ai/headwater/blob/main/.claude/skills/hw-run-parent/SKILL.md) holds what the parent alone obeys. The parent loads it beside `hw-run-policy`, and no stage invokes it. [`hw-verification-bar`](https://github.com/headwater-ai/headwater/blob/main/.claude/skills/hw-verification-bar/SKILL.md) holds the adversarial checks, the review questions behind them and the five grounds of a `FAIL`. The adjudicator chooses attacks from the bar, and the loop script can add one. The builder runs them first, and the verifier runs them again.

**The rules of the parent are a skill and not a part of the command.** `/next-run` and `/next` each make a parent, and both parents obey these rules. A rule in one command does not reach the parent of the other. The entrypoint also has a byte ceiling, and these rules are larger than it.

**A rule of one stage is in the definition of that stage.** Three definitions each hold a section for the traps of their own act. The sections are *The environment of a build*, *The environment of a verify* and *The environment of a merge*. So a stage does not load the rules of the other stages. `.claude/agents/fixtures.sh` refuses a rule that two of these homes state, and a byte ceiling keeps `hw-run-policy` from growing back.

## Roles and responsibilities

### The parent

[`.claude/commands/next-run.md`](https://github.com/headwater-ai/headwater/blob/main/.claude/commands/next-run.md) is the entrypoint and the parent's whole doctrine. [`.claude/commands/next.md`](https://github.com/headwater-ai/headwater/blob/main/.claude/commands/next.md) runs one iteration over the same definitions and the same three skills, at width one. There the merge belongs to the person in the session.

**The parent owns three things: the doctrine, the loop and the veto.** The doctrine is at most ten numbered lines and at most six hundred tokens. A run copies it into the run directory, so that a compacted parent acts from it alone. The loop dispatches the queue, fills the slots, and advances on each report. The veto is the merge decision on a final `PASS`, and it is the one judgment that never leaves the parent.

**The parent never builds, never merges by hand and never reads the board.** It runs no `gh` call and no `cargo build`. The pull request number arrives inside the report of the loop, and merge state arrives inside the report of `hw-integrate`. Board state arrives as a queue file. The parent never runs `git show` or `git diff` against a build branch. Every build belongs to a worker's own worktree. [HW-PD-0003](../decisions/0003-a-dispatch-pays-when-it-retires-more-parent-turns-than-it-costs.md) is the rule under each of those refusals.

**The parent adjudicates two issues ahead of its slots.** When each slot is full, it still dispatches `hw-adjudicate`, and `run-dir.sh hold` records the report with no claim. When a slot frees, `run-dir.sh pick` names the held issue whose footprint no live claim holds. `run-dir.sh accept` refuses a note that `main` moved under, and the issue goes to adjudication again ([HW-PD-0032](../decisions/0032-two-issues-are-adjudicated-ahead-of-a-slot-and-a-verify-slot-is-kept-for-the-life-of-its-loop.md)).

**The parent waits by ending its turn.** With agents in flight, an ended turn is the blocking wait, and each report wakes it. For a loop, it runs `iterate.sh wait` in the background, and the end of that command wakes it with the report. A check on a timer buys nothing and costs a turn at the parent's full context. Its prompt cache holds that context for an hour, so a report arrives warm whether or not the parent looked.

**A parent session ends every few merges, and the run outlives it.** The parent reads its whole context again on every call, so a long session pays more for each call than the call before it. `tools/run/supervise.sh` starts each session after the first. The first session starts the script in the background, after the owner's rulings are recorded and nothing is in flight. The `hw-run-parent` skill states the command. The script creates a drain file when a call passes a context threshold or when the session reaches a count of merges. In drain the parent starts no new stage, and it exits when no agent is in flight, because every subagent ends with its process. A loop script is not a child of the parent, so it goes on and the drain does not wait for it. The loop of the run lessons is the exception: no handover file names it, so the session waits for its report. The next session reads the handover file of each issue, and it waits on the loop or starts the stage that each one needs. [HW-PD-0023](../decisions/0023-a-build-order-parent-restarts-every-few-merges-drains-to-zero-first-and-resumes-from-the-handover-files-on-disk.md) records the three rulings and the measurement.

**The parent escalates to a person on two conditions and rules on everything else.** A redirect that changes milestone order and a decision that needs an owner rather than an answer both go to the human. [`headwater-product-owner`](https://github.com/headwater-ai/headwater/blob/main/.claude/agents/headwater-product-owner.md) reads the whole board and writes one ruling block for each decision the owner owes. The parent records the owner's answer in the run's decisions file, and the next pass of the product owner posts that answer on the issue. Until then, the adjudication stage reads the recorded answer as the ruling. [`headwater-maintainer`](https://github.com/headwater-ai/headwater/blob/main/.claude/agents/headwater-maintainer.md) reports what a change left stale. Both propose, and neither accepts.

### The queue stage

[`.claude/agents/hw-queue.md`](https://github.com/headwater-ai/headwater/blob/main/.claude/agents/hw-queue.md) reads the whole issue list and the milestone list once. It writes the eligible issues into the run directory in order, with one `run-dir.sh queue` call for each issue. It never queues an issue labeled `paid-experiment`, and it names each one on an `EXPERIMENT:` line of its report ([HW-PD-0025](../decisions/0025-a-paid-try-runs-under-its-own-command-and-never-under-the-build-order.md)).

**It owns the population and the order.** It applies the value rule, sorts a defect above everything else, and marks each candidate with the artifacts that change most likely regenerates. The parent then reads one report and never the board. A board dump read once is re-read on every later turn of the run. An issue with an open GitHub `blocked by` link stays in its place, marked `blocked`, and `run-dir.sh next` holds it until the parent rules it `open`. So the queue raises a dependency to the parent and never decides it.

**It never claims an issue and never edits the board.** A claim belongs to the construction stage, so that the claim is atomic and survives an agent that dies. A misfiled issue, a finished milestone or a missing label is a line in this stage's report. [`headwater-product-owner`](https://github.com/headwater-ai/headwater/blob/main/.claude/agents/headwater-product-owner.md) owns the structure of the board and never its scope.

### The adjudication stage

[`.claude/agents/hw-adjudicate.md`](https://github.com/headwater-ai/headwater/blob/main/.claude/agents/hw-adjudicate.md) settles whether one issue's premise still holds, before anything is built.

**It owns the premise, the footprint and the decisive fixture.** It writes a note for the construction stage, which starts near an empty context and reads nothing the adjudicator saw unless the note carries it. Its report is a fixed block of five lines. They are the verdict, the paths the parent claims, the derived folds that nobody claims, the decisive fixture, and the attacks. That fixture is the one test that would catch the thing the issue exists to prevent.

**It names the attacks that the verifier runs.** It chooses them by heading from [`hw-verification-bar`](https://github.com/headwater-ai/headwater/blob/main/.claude/skills/hw-verification-bar/SKILL.md), because it has just read the issue, the contract and the decisive fixture ([HW-PD-0033](../decisions/0033-integration-is-one-verb-that-stops-at-the-merge-call-and-the-adjudicator-names-the-attacks.md)).

**Refusal is licensed in words, and a refusal is a completion rather than a failure.** [HW-PD-0002](../decisions/0002-adjudication-is-a-separate-stage-and-refusal-is-licensed.md) settles that this stage stands alone for exactly that reason. An agent handed a prescribed remedy implements the remedy and cannot find the error in it. An agent that first settles whether the premise holds can. A refusal has three kinds, and the parent rules on the kind rather than on the prose.

**It never builds and never edits the board.** Not a fixture and not a scaffold. The note says what to build, and the construction stage builds it.

### The loop stage

[`tools/run/iterate.sh`](https://github.com/headwater-ai/headwater/blob/main/tools/run/iterate.sh) owns the build, verify and rework loop for one adjudicated issue, and reports to the parent once ([HW-PD-0034](../decisions/0034-the-loop-for-one-issue-becomes-a-script-and-a-model-rules-only-the-verdicts-a-script-cannot-read.md)). It is a script, because each verdict has one act.

**It owns the intermediate verdicts and never the final one.** It starts the construction stage and a fresh verification stage, each as a process in a worktree. It passes on the attacks that the adjudicator named. It sends each `FAIL` to the session of the same builder, with the block of the verdict word for word. It stops at the third `FAIL` of one slice of an issue. The parent rules its `PASS` or its `STOP`. A veto of a `PASS` is a checkpoint that reads as a failed verify. The parent then starts the script again, and the script takes the veto to the builder.

**It does the acts between a builder and a verifier.** It runs the gate, writes `build.md`, pushes the branch and opens the pull request. It then waits for CI, and it starts a verifier on a green head only. A gate or a CI run that fails goes to the builder and costs no verify.

**It sends a gap in the tests back once, and it does not verify again.** A `PASS` can carry a `CASES` line, which names the cases that the tests lack. The script sends that line to the builder. `tools/run/cases-only.sh` then reads the names of the files that changed. When each one is a test or a fixture, the script reports `PASS` on the new head. A `BLOCKED` verdict is not a round and never goes to the builder as a finding ([HW-PD-0031](../decisions/0031-a-verdict-separates-a-defect-of-the-branch-from-a-gap-in-its-tests-and-from-the-environment.md)).

**It asks a model two questions, and each answer is one word.** The first is whether the change grew enough to need one more attack. The second is whether the build note already answers a finding. No answer changes nothing: the script adds no attack, and it sends the finding to the builder.

**It outlives the session that started it.** The script runs in a unit of its own, so a restart of the parent stops no loop. It keeps its state in the run directory and goes on from there after its own death.

**It never merges, never adds to the integrator queue and never widens a permission.** A person sets the permission mode of its processes, and the script refuses a bypass of every check. A refusal that the harness reports is a `STOP`, and the owner rules on it. The one exception is a refusal by a hook of this repository, which tells an agent to correct its call. The header of the script states the limits of rounds, of repairs and of cost.

### The construction stage

[`.claude/agents/hw-build.md`](https://github.com/headwater-ai/headwater/blob/main/.claude/agents/hw-build.md) builds one adjudicated issue in a worktree of its own. The loop script starts it, and it resumes the same session for each finding.

**It owns the branch and the commits.** It claims the issue on the board before its first commit, because a board claim is atomic and needs no coordinator. It extends the contract, the decision clause or the case table the note names before it writes any implementation. It ends its turn when the change is committed and the tests of the changed crates pass. The loop script runs the gate, pushes the branch, opens the pull request and waits for CI. A step that fails comes back to the builder as the path of a result file.

**It answers each mutant that its tests leave alive.** `tools/run/mutants.sh` mutates the lines of engine source that the branch changed, and the gate runs it. The gate fails while a survivor has no case and no written reason, and the builder supplies one of the two.

**It writes what a script cannot know, and a script copies the rest.** The builder writes `hand.md`. That file holds what it built, why each number moved and the evidence for each clause. It also holds the claims that the builder could not check, and the changelog text. The loop script then runs [`tools/run/build-note.sh`](https://github.com/headwater-ai/headwater/blob/main/tools/run/build-note.sh), which writes `build.md` and the body of the pull request. It copies the result of the gate, the mutants and the two parts of the maintainer. It writes `Closes` only when each clause has evidence. It refuses a body that closes another issue, and the header of the script states the other refusals.

**It asks `hw-explore` where something is, and does not search for it.** [`.claude/agents/hw-explore.md`](https://github.com/headwater-ai/headwater/blob/main/.claude/agents/hw-explore.md) answers one question about the code and returns paths, line ranges and symbols. It reads and never edits. It runs on a cheaper model than the builder, so the lines of a search stay out of the builder's context.

**It dispatches the maintainer before its first turn ends.** [`headwater-maintainer`](https://github.com/headwater-ai/headwater/blob/main/.claude/agents/headwater-maintainer.md) reads the committed branch and reports what is stale and what the corpus is owed. The builder repairs each sentence that its own change made false. The two parts of the report go into `build.md` and into the body of the pull request, so the parent reads them when it rules.

**It never merges, never force-pushes and never touches the shared checkout.** The integrator alone writes `main`. A generating verb run in the shared checkout while a merge lands is the silent bad merge from the other direction.

**A `waits-on` line is the integrator's to honor rather than this stage's to build around.** Construction builds against `origin/main` as it stands. The integrator merges the awaited change first and this branch after it, and nothing merges `main` into a branch whose agent is still running.

### The verification stage

[`.claude/agents/hw-verify.md`](https://github.com/headwater-ai/headwater/blob/main/.claude/agents/hw-verify.md) attacks one branch adversarially and returns a verdict to the loop script, which started it.

**It owns the attacks and the evidence, and never the ruling.** It detaches its own worktree at the branch and runs the attacks that the adjudicator named from [`hw-verification-bar`](https://github.com/headwater-ai/headwater/blob/main/.claude/skills/hw-verification-bar/SKILL.md). Its dispatch names a commit on which CI is already green, and it verifies nothing when its worktree is at another commit. So it runs no wait on CI. It leaves the workspace suite, clippy and the format check to CI, because a second run of them on the same commit adds no evidence. Its block reports what fired, what held, and every claim in the build note it could not test.

**A verdict is one of three, and each one says who acts next.** `FAIL` is a defect of the branch on one of five grounds, and the builder repairs it. A defect on none of them goes on the `FOLLOWUPS` line and changes no verdict ([HW-PD-0038](../decisions/0038-a-defect-below-the-bar-is-a-follow-up-that-a-script-files-and-a-defect-on-one-of-five-grounds-is-a-fail.md)). `PASS` with a `CASES` line is a branch that behaves and tests that do not hold all of it. `BLOCKED` is a branch with nothing in it to repair. Its cause is a check that `main` fails too, a pull request that does not merge cleanly, or a disk under its floor. A surviving mutant with no behavior defect is never a `FAIL` ([HW-PD-0031](../decisions/0031-a-verdict-separates-a-defect-of-the-branch-from-a-gap-in-its-tests-and-from-the-environment.md)).

**A verdict of `PASS` says what the verifier ran, and never that the branch is sound.** The line of unchecked claims is what makes a verdict readable, and a verdict that omits it is a verdict nobody can calibrate. The parent knows this when it rules.

**It builds in a slot that the verifier before it left.** Each verifier of one issue builds in `target-verify-<N>`, so a later round compiles the workspace and not its third-party crates. The loop script removes that slot once, before it reports ([HW-PD-0032](../decisions/0032-two-issues-are-adjudicated-ahead-of-a-slot-and-a-verify-slot-is-kept-for-the-life-of-its-loop.md)).

**It edits nothing, and the tool list is the boundary.** The definition grants no `Edit` and no `Write`, because a verifier able to repair a branch verifies its own repair.

### The integration stage

[`.claude/agents/hw-integrate.md`](https://github.com/headwater-ai/headwater/blob/main/.claude/agents/hw-integrate.md) merges every pull request that the parent ruled, by a direct squash merge of the ruled head ([HW-PD-0030](../decisions/0030-merges-are-direct-squash-merges-of-a-head-whose-required-checks-passed-with-no-merge-queue.md)). Then it closes the issues, releases the claims and writes the ledger.

**It alone writes `main`, and one integrator runs at a time.** Depth one is what makes the merge order an order. Each integrator merges the widest footprint first, and two of them at once would merge in no order at all. The integrator reads the queue at each step, so it takes a ruling that the parent makes while it is live. The parent never dispatches a second one.

**A fresh integrator runs each dispatch and exits with it.** A long-lived integrator accumulates every merge it ran and then compacts, which is the parent's own failure one level down.

**It merges a head only when each required check has a success on that commit.** It checks that the head is the commit the parent ruled on. It also checks that the body accounts for every Done-when clause of each issue the merge closes. It waits until each check that the ruleset requires has a success on the ruled head. A skipped check and a pending check are not a success. Then it squash-merges with `--match-head-commit`, once.

**Nothing tests the composition before a merge.** A branch that is only behind `main` merges as it is. A pull request that GitHub reports `CONFLICTING` goes back to the parent, and its builder merges `origin/main` into the branch. The run of CI on `main` after each merge is the test of the composition. A red `main` is fixed forward by a pull request that the parent rules first.

**It builds nothing, and it does not move the shared checkout.** CI on `main` runs `headwater generate --check` on every push. So a derived artifact that a merge left stale shows as a red `main`, and a fix-forward pull request repairs it. `tools/run/fast-forward-main.sh` moves the shared checkout to `origin/main` before each parent session. When the engine of that checkout is older than the sources, the script also rebuilds it, because the hooks count an old engine as none. The parent runs the same script after a merge, unless a pending commit touches `.claude/`, `.githooks/` or `tools/run/`. The owner ruled this on 2026-12-25 ([#1997](https://github.com/headwater-ai/headwater/issues/1997)).

**It is one verb around one call.** `tools/run/integrate.sh next` runs each step and stops at the merge call, which it prints and never makes. The agent runs that command and calls the verb again. A refusal of the merge call is the owner's to lift, so the call stays with the agent ([HW-PD-0033](../decisions/0033-integration-is-one-verb-that-stops-at-the-merge-call-and-the-adjudicator-names-the-attacks.md)).

**It fuses four mechanical acts.** The merge, the write-back to the board, the claim release and the ledger line are one dispatch and not four parent turns.

**It never rules and never edits a file by hand.** The definition grants no `Edit` and no `Write`, and that is the boundary. A pull request the parent did not rule on is not this stage's to merge, whatever the verdict says.

## What the rulings settle

Sixteen records under [`docs/process/decisions/`](../decisions/README.md) settle this architecture. Each one owns a different part of it, and this part cites each rather than restating the argument.

**[HW-PD-0001](../decisions/0001-orchestration-prose-has-one-owner-per-sentence.md) decides where any sentence of orchestration prose lives.** Eight ordered tests answer it, and the first test that matches wins. A rule a check reads goes to the taxonomy. A rule the parent obeys on every turn goes to the doctrine block. A rule one stage obeys goes to that stage's definition. A rule two or more stages obey goes to a skill. A rule every agent obeys goes to `CLAUDE.md`. A sentence that changes per dispatch goes to the dispatch template. Measurement and rationale go under `docs/`. One further test applies to every sentence: ask who performs the action the sentence constrains. A sentence whose performer is not its reader needs a check rather than a reader.

**[HW-PD-0002](../decisions/0002-adjudication-is-a-separate-stage-and-refusal-is-licensed.md) keeps adjudication apart from construction and licenses refusal.** The boundary costs one parent turn per issue over a fused shape, and the ruling pays that turn deliberately. A whole run whose adjudicators return "build as specified" on every slot is the condition that reopens the record, and nothing else is.

**[HW-PD-0003](../decisions/0003-a-dispatch-pays-when-it-retires-more-parent-turns-than-it-costs.md) fixes the unit of cost, and the unit is not a token.** One parent turn at the parent's full context is the unit, because the parent re-reads its whole context on every turn. A dispatch is worth making only when it retires more parent turns than the one it spends. The integrator passes that test and a fresh agent per poll fails it. A change to the run states which of three quantities it serves: fewer parent turns, a smaller parent context, or a smaller agent context.

**[HW-PD-0004](../decisions/0004-coordination-is-a-create-only-claim-and-authority-stays-on-the-tree.md) moves coordination off the parent and keeps authority on the tree.** A claim is a file opened create-only, under a run directory that every worktree reaches with one command and no socket. A claim file is never empty, because it holds the issue and the branch that made it. A second claimant records what it waits on, and the integrator merges in footprint order. The veto and the instruction to re-verify a delta stay messages from the parent to a named agent. Each carries a decision that only the parent may make. A wait that one agent starts never outlives that agent.

**[HW-PD-0005](../decisions/0005-the-ledger-is-split-its-tabular-parts-are-jsonl-and-its-totals-are-derived.md) splits the ledger so that each part reads alone.** `doctrine.md` holds the parent's ten lines and reads without any other part. `log.jsonl` holds one object per iteration and `findings.jsonl` one object per open finding, each read by the line. `lessons.md` and `decisions.md` stay prose, because the owner reads them. Every total across iterations is derived when it is wanted and is never stored. The integrator writes the log line at the end of each merge.

**[HW-PD-0006](../decisions/0006-the-entrypoint-keeps-its-name-and-becomes-a-resumable-run.md) keeps the entrypoint's name and makes a run resumable.** The orchestrator is the one agent that cannot be reloaded. A subagent gets its definition fresh on every dispatch, and the parent runs in a person's own session. So a run writes its directory from the first iteration, and a compaction, a crash or a second invocation reads that directory and continues. Since HW-PD-0023, the directory also holds a handover file for each issue in flight, so a restarted parent continues without the context of the old one. The parent reads the doctrine on a turn it already pays for rather than on a re-read turn of its own. Each stage declares its model in its own front matter.

**[HW-PD-0007](../decisions/0007-a-background-wait-caps-below-the-cache-lifetime-and-re-issues-itself.md) bounds a background wait under the prompt-cache lifetime.** A subagent's cache holds its context for about five minutes, unless its definition asks for one hour. `hw-build` asks for one hour, because its session waits for the gate, for CI and for a verifier between two messages. A turn that wakes after the lifetime ends pays to write the whole context back rather than to read it. So a wait that might run longer is wrapped in a timeout under the lifetime and re-issued on return. Each bounded call is one blocking loop, ended before the agent that started it exits. The parent is exempt, because its own cache holds for an hour.

**[HW-PD-0021](../decisions/0021-a-subagent-waits-in-the-foreground-because-a-background-wait-wakes-its-parent.md) runs that bounded wait in the foreground.** A subagent whose only work left is a background wait ends its turn. Each attempt then wakes its parent at the full context of the parent. So `hw-integrate` waits on each ruled head and on each merge with `wait-for.sh` in the foreground, and it keeps its turn. No other stage waits on continuous integration, because the loop script does it. The parent has no parent to wake, so it ends its turn and runs no `wait-for.sh`.

**[HW-PD-0034](../decisions/0034-the-loop-for-one-issue-becomes-a-script-and-a-model-rules-only-the-verdicts-a-script-cannot-read.md) makes the loop for one issue a script below the parent.** Each act of the loop has one right answer, so no agent reads a verdict to route it. The parent wakes for one report and rules the final verdict. The builder does not start its own verifier, because that verifier would then not be independent. The record supersedes HW-PD-0022, which gave the loop to an agent that ended with its parent.

**[HW-PD-0023](../decisions/0023-a-build-order-parent-restarts-every-few-merges-drains-to-zero-first-and-resumes-from-the-handover-files-on-disk.md) restarts the parent every few merges.** Run `20260927-0443` read a mean of 179k tokens of context for each parent call, over 1,368 calls. A loop script now starts a fresh parent session when a call passes 130k tokens or the session reaches four merges. The old session drains to zero first, because a subagent ends with its parent. The actor that ends a stage writes a handover file, and the next session resumes from it. Since HW-PD-0034, a loop neither drains nor hands over, and its builder keeps its session over a restart.

**[HW-PD-0025](../decisions/0025-a-paid-try-runs-under-its-own-command-and-never-under-the-build-order.md) keeps a paid try out of the build order.** A try that spends money runs under `/next-experiment`, in a session of its own, with the owner reading each report. The queue stage never queues an issue labeled `paid-experiment`, and it names each one in its report.

**[HW-PD-0030](../decisions/0030-merges-are-direct-squash-merges-of-a-head-whose-required-checks-passed-with-no-merge-queue.md) removes the merge queue.** The integrator squash-merges a ruled head once each required check has a success on that commit. Nothing tests two pull requests together before a merge, so a red `main` is fixed forward. The record supersedes HW-PD-0020, which sent every merge through the queue.

**[HW-PD-0031](../decisions/0031-a-verdict-separates-a-defect-of-the-branch-from-a-gap-in-its-tests-and-from-the-environment.md) gives the verifier three verdicts and counts the veto.** A gap in the tests costs one message to the builder and no second verify. A check that `main` fails too costs the branch no round. The parent records each veto of a `PASS` with `run-dir.sh veto`, and `run-dir.sh end` prints the vetoes against the merge rulings.

**[HW-PD-0038](../decisions/0038-a-defect-below-the-bar-is-a-follow-up-that-a-script-files-and-a-defect-on-one-of-five-grounds-is-a-fail.md) sets the bar for a `FAIL`, and gives the rest a way to the board.** A finding on one of five grounds is a `FAIL` at any severity. The verifier writes every other defect on one line of its verdict. `tools/run/run-dir.sh` files that line in the run's `intake.md` when the loop script records the verdict, and the product owner rules on it.

**[HW-PD-0032](../decisions/0032-two-issues-are-adjudicated-ahead-of-a-slot-and-a-verify-slot-is-kept-for-the-life-of-its-loop.md) fills a slot without a wait and keeps a verifier's build.** The parent holds two adjudicated issues ahead of its slots and takes the one that collides with nothing. The verify slot of an issue stays in the pool for the life of its loop.

**[HW-PD-0033](../decisions/0033-integration-is-one-verb-that-stops-at-the-merge-call-and-the-adjudicator-names-the-attacks.md) makes integration one verb, and gives the attacks to the adjudicator.** The integrator's order, its checks, its waits and its ledger line are a script with fixture cases. The merge call alone stays with the agent.

## Where each part of this architecture lives

The front matter of this part declares a `governs` edge onto each `.claude/` file below and onto the loop script. That relation is `created_by: agent`. An agent writes the edge with `headwater new --relates governs=<pattern>` when it creates a document, and by hand after that. The merge ruling on a reviewed pull request accepts it ([HW-DR-0104](../../decisions/0104-an-agent-writes-governs-traces-to-and-cited-in-through-the-verb-and-the-review-of-its-pull-request-is-the-acceptance.md)). So the author of each change keeps both the edge and the row true, and no check reports a definition that neither one reaches.

| File | What it holds |
|---|---|
| [`.claude/commands/next-run.md`](https://github.com/headwater-ai/headwater/blob/main/.claude/commands/next-run.md) | The entrypoint: the value rule, the doctrine block, the loop, the veto, the resume form and the dispatch template |
| [`.claude/commands/next.md`](https://github.com/headwater-ai/headwater/blob/main/.claude/commands/next.md) | The single-iteration form over the same definitions and skills, with the merge left to a person |
| [`.claude/commands/next-experiment.md`](https://github.com/headwater-ai/headwater/blob/main/.claude/commands/next-experiment.md) | One paid try of the tuning round, in a session of its own and never inside `/next-run`: the steps over the verbs of `tools/probe/try.sh` and the plain report to the owner ([HW-PD-0025](../decisions/0025-a-paid-try-runs-under-its-own-command-and-never-under-the-build-order.md)) |
| [`.claude/agents/hw-queue.md`](https://github.com/headwater-ai/headwater/blob/main/.claude/agents/hw-queue.md) | The queue stage: the eligible population, the selection order, the collision marks and the `EXPERIMENT` line for an issue it never queues |
| [`.claude/agents/hw-adjudicate.md`](https://github.com/headwater-ai/headwater/blob/main/.claude/agents/hw-adjudicate.md) | The adjudication stage: the premise, the claimed footprint and the derived folds, the decisive fixture and the three kinds of refusal |
| [`tools/run/iterate.sh`](https://github.com/headwater-ai/headwater/blob/main/tools/run/iterate.sh) | The loop stage: each process it starts, the acts between two of them, the route of each verdict, the limits and the report |
| [`.claude/agents/hw-build.md`](https://github.com/headwater-ai/headwater/blob/main/.claude/agents/hw-build.md) | The construction stage: the contract-first order, the end of a turn, the report block, the environment of a build and the write boundary |
| [`.claude/agents/hw-explore.md`](https://github.com/headwater-ai/headwater/blob/main/.claude/agents/hw-explore.md) | The search that the construction stage hands down: one question, answered as paths, line ranges and symbols |
| [`.claude/agents/hw-verify.md`](https://github.com/headwater-ai/headwater/blob/main/.claude/agents/hw-verify.md) | The verification stage: the green head, the chosen attacks, the three verdicts and the verdict block |
| [`.claude/agents/hw-integrate.md`](https://github.com/headwater-ai/headwater/blob/main/.claude/agents/hw-integrate.md) | The integration stage: the check of each ruled head, the direct squash merge, the write-back, the claim release and the ledger line |
| [`.claude/skills/hw-run-policy/SKILL.md`](https://github.com/headwater-ai/headwater/blob/main/.claude/skills/hw-run-policy/SKILL.md) | What two or more stages obey: the standing rulings they share, the environment of a run, and the same list read for cost |
| [`.claude/skills/hw-run-parent/SKILL.md`](https://github.com/headwater-ai/headwater/blob/main/.claude/skills/hw-run-parent/SKILL.md) | What the parent alone obeys: the standing rulings of a run, the ledger verbs, and the move of the shared checkout |
| [`.claude/skills/hw-verification-bar/SKILL.md`](https://github.com/headwater-ai/headwater/blob/main/.claude/skills/hw-verification-bar/SKILL.md) | The adversarial checks a branch survives before it merges, the review questions behind them, and the five grounds of a `FAIL` |
| [`.claude/agents/headwater-product-owner.md`](https://github.com/headwater-ai/headwater/blob/main/.claude/agents/headwater-product-owner.md) | Board judgment: milestone order, what is finished and unclosed, the rulings the owner owes, ruling write-back and epic closure |
| [`.claude/agents/headwater-maintainer.md`](https://github.com/headwater-ai/headwater/blob/main/.claude/agents/headwater-maintainer.md) | What one change touched, what it left stale, and what the corpus is owed |
| [The evaluation](../evaluations/the-build-order-as-a-multi-agent-system.md) | The measurements under every ruling above, and the numbers a later run answers to |
| [`docs/process/decisions/`](../decisions/README.md) | The rulings this part states, each with the argument that settled it |
