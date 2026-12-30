---
id: HW-PD-0023
status: current
status_since: 2026-09-28
summary: "A loop script restarts the build-order parent when a call of the parent passes 130k tokens of context or the session reaches four merges. The parent drains to zero before it exits, and the next session resumes from the handover file of each issue."
last_verified: 2026-12-25
title: "A build-order parent restarts every few merges, drains to zero first, and resumes from the handover files on disk"
provenance:
  warrant: asserted
  agency: agent
  drafted_by: claude-opus-5-5
  activity: measure+draft
  evidence_basis: evidenced
relations:
  governs:
    - to: tools/run/supervise.sh
      verified_revision: sha256:c61aecd9235ec510f20a0f99869f1067cfda87b953066dcc0dc15f34f9ff178b
    - to: tools/run/supervise-fixtures.sh
      verified_revision: sha256:1dd0231e77ea6a69e1f7190f00e0d3ff157ee907fe598d3cc2f6b86ce877fa43
---

# A build-order parent restarts every few merges, drains to zero first, and resumes from the handover files on disk

## Context

The parent of a build-order run reads its whole context again on every call. [HW-PD-0003](0003-a-dispatch-pays-when-it-retires-more-parent-turns-than-it-costs.md) makes one parent turn at full context the unit of cost. A parent that runs a whole build order in one session therefore pays more for each call than the call before it.

Run `20260927-0443` measured that cost in session `b5554ef1`. The parent made 1,368 calls and read 245M tokens of context, a mean of 179k for each call. Its first call was 52k. Its context grew by about 1.2k for each call between compactions, and each of the 7 compactions was made by hand. The parent made about 30 calls for each closed issue. The owner pays the 5-hour and 7-day windows of the plan, and those windows cap how many issues a run can close.

A subagent runs inside the process of its parent and ends with it. A test with a headless `claude -p` parent showed that nothing reattaches to a new session. Only what is on disk survives a restart. Issue #1275 sets the bar: a mean under 120k for each call, over all parent sessions of one run.

The same run measured the time of each stage, as median and 75th percentile. Adjudicate took 2.8 and 3.4 minutes. A first build took 27.8 and 37.9 minutes, and a rework build took 15.6 and 24.1 minutes. Verify took 6.0 and 10.0 minutes, and integrate took 29.2 and 35.2 minutes. A drain to zero, sampled at each merge, took 25 and 35 minutes.

## Decision

The owner posted three rulings on #1275 on 2026-09-28, in the comment titled "Design, with the owner's rulings (2026-09-28)". They are quoted here in full. One thing changes: the target of the HW-PD-0007 link. The comment wrote it relative to the issue page, and this copy writes it relative to this file.

> 1. **Stop and drain.** A parent session drains to zero in flight before it exits. An overlapping handover, where the next session starts while the old one drains, is not built now.
> 2. **Rework after a restart goes to a fresh `hw-build`.** Doctrine line 7 sends a FAIL back to the agent that built the branch. After a handover that agent no longer exists, so a fresh builder gets the verifier's finding and the `## Follow-up` of the old `build.md`. The token cost is about the same: verify takes 6.0 min at the median, which is past the subagent's five-minute cache lifetime ([HW-PD-0007](0007-a-background-wait-caps-below-the-cache-lifetime-and-re-issues-itself.md)), so a resumed builder already writes its whole context again. Line 7 is amended to say so.
> 3. **The handover recovers the per-issue manager of #1276 as well as a bare stage.** The handover file has one shape whether the parent or a manager runs the stages.

The manager of #1276 is `hw-iterate`. Ruling 2 narrows [HW-PD-0022](0022-the-verify-and-rework-loop-for-one-issue-runs-below-the-parent.md), which resumes a builder by its id, to one parent session. After a restart, a fresh `hw-iterate` reads the handover file and gives the rework to a fresh builder. No rework is owed when the `## Follow-up` of the old `build.md` answers the finding and the head of the pull request carries a commit made after it. Then the fresh `hw-iterate` dispatches a verify. The product owner ruled this on 2026-11-22 in run `20261122-0114`, after a fresh builder of #1986 rebuilt a branch whose veto was already answered.

`tools/run/supervise.sh` runs one parent session at a time, as `claude -p "/next-run --resume <run-id>"`. It reads the context of each call of the parent from the stream. The stream also carries the calls of each subagent, and the loop does not read them. It creates `<run>/drain` when a call of the parent passes 130k tokens, or when the session has made 4 merges. The first session of a run stays interactive, because it puts the rulings of the product owner to the owner.

`tools/run/run-dir.sh` carries the state that a restart keeps:

- `stage` writes `handover/<issue>`: the stage that the issue reached, and the paths to resume it. The actor that ends a stage writes it.
- `next` gives the next issue to dispatch. It skips an issue that has a claim, a handover or a log line. It also skips an issue that the run ruled gated, deferred or refused, and a `ruling` line of the queue that no `OWNER` line answers.
- `resume` gives one line for each open handover, with the action that the issue needs next.
- `rule` writes a ruling on one issue into `decisions.md`, in the form that `next` reads.
- While `drain` exists, `claim`, `stage`, `next` and `resume` each print `DRAIN`. The parent and `hw-iterate` see the signal on calls that they already make.

In drain, nothing starts a new stage. A stage that ends writes its checkpoint and stops. `hw-iterate` writes its checkpoint and returns `HANDOVER` at its next stage boundary. The parent rules a `PASS` and adds it to the integrator queue. An integrator that is already in flight finishes, and the parent dispatches no new integrator.

An adjudicate that reports during a drain is not claimed, because `claim` writes nothing in drain. The parent writes `stage adjudicated` with the note and the footprint. The next session claims that footprint from `resume` and dispatches `hw-iterate`. So no issue is adjudicated two times.

## Consequences

Tokens alone favor frequent restarts. A restart costs about 50k tokens of one-hour cache write, and about 20 calls at a smaller context pay it back. Throughput limits the rate. A drain empties the slots for about 25 minutes. At 2.5 merges for each hour and a restart every 4 merges, stop and drain loses an estimated 13 to 15% of throughput. The comment of 2026-09-28 states the owner's position on it: "We accept that loss for the simpler design."

A session that starts near 60k and drains from about 130k reaches a peak near 142k and a mean near 100k. That mean is under the bar. K is a ceiling behind the threshold. It is 4 at about 30 parent calls for each issue, and about 6 is correct after #1274 and #1276.

Run `20261028-2310` is the measurement of the defaults that this record uses, and it meets the bar. `run-census.sh --context` reads the mean over the sessions that the loop ran, from the streams that the loop keeps. Run `20261028-2310` ran the loop on the default thresholds and made 20 merges in 20 sessions of the loop. The parent made 609 calls in those sessions, at a mean of 63,825 tokens of context for each call. Its largest call was 112,698. The first session of a run is interactive and the loop keeps no stream of it, so the 609 calls do not include that session.

Run `20261122-0114` is not a measurement of the defaults. Its `decisions.md` records a restart of the loop on 2026-11-24 with a threshold of 300,000 and a K of 12. Its parent made 963 calls in 11 sessions of the loop, at a mean of 118,200, and its largest call was 266,898.

The loop did not print those numbers, because its counter read the wrong calls. `claude -p` writes the calls of each subagent into the stream of its parent. Each such line carries the identifier of its dispatch in `parent_tool_use_id`. Until a change for #1275 on 2026-12-23, the reader of the loop and `run-census.sh --context` counted those calls as calls of the parent. Over the streams of run `20261028-2310` that count was 2,998 calls at a mean of 73,663, and the largest was 266,550. No call of the parent in that run passed 130k, and 14 of its 20 sessions hold a call of a subagent past 130k. So each drain that the threshold started in that run was started by a subagent. The run did not keep its `DRAIN` lines, so their number is not known. The run restarted the parent about one time for each merge, against a K of 4.

The two readers now skip a line whose `parent_tool_use_id` is not null. A session of the loop therefore runs longer than a session of run `20261028-2310` did. No run has measured the bar with the corrected trigger. The `STOPPED` line of the next run gives that mean. The defaults stay at 130k and 4 until a run shows that they do not hold the bar.

The byte ceilings of [HW-PD-0003](0003-a-dispatch-pays-when-it-retires-more-parent-turns-than-it-costs.md) do not change. The doctrine gains the drain exception and the rework rule after a restart. `next-run.md` gains the resume form in a short section. The detail of the resume form stays in the header of `supervise.sh` and in `hw-run-policy`. `next-run.md` has the parent load that skill at the start of every session, the first included, so its full `stage` form and its intake rule bind from the first session. The ceiling of `next-run.md` stays at 8192 bytes: two clauses that `hw-run-policy` also states made the room.

Two points stay open. A third is answered. `claude -p` does write the calls of subagents into its stream, and the drain threshold did count them. The paragraphs above state the measurement and the repair. The headless permissions of a parent session are not tested. A signal to the loop ends the session that it started, but no test showed that its subagents end with it.

**Added 2026-12-30: the loop for one issue neither drains nor hands over.** `tools/run/iterate.sh` replaced `hw-iterate` ([HW-PD-0034](0034-the-loop-for-one-issue-becomes-a-script-and-a-model-rules-only-the-verdicts-a-script-cannot-read.md)). It is not a child of the parent, so it goes on when a session ends, and the next session waits on it again. Its builder keeps its own session, so the rework goes to that builder and not to a fresh one. The restart, the drain of the agents that the parent dispatches and the checkpoint files stand as this record rules them.
