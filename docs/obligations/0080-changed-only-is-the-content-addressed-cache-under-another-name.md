---
id: HW-OBL-0080
title: "`--changed-only` is the content-addressed cache under another name"
status: current
status_since: 2026-08-13
waiting_on: ruling
last_verified: 2026-12-04
summary: "A warm commit hook misses its 200 ms budget by 383 ms, and a change-scoped flag stays refused because it hides a verdict input."
provenance:
  warrant: accepted
  agency: mixed
  drafted_by: claude-opus-5
  activity: draft+revise
  accepted_by: j.baxter
  evidence_basis: evidenced
relations:
  traces_to:
    - HW-DR-0006
  governs:
    - tools/measure/mcp-check.sh
    - tools/measure/mcp-check-2026-12-04-body-digest.txt
---

# `--changed-only` is the content-addressed cache under another name

## Context

[The engine architecture](../spec/engine-architecture.md#cli) states that there is no `--changed-only`, and this record holds the measurement behind that sentence. The one job such a flag has is to pay for a 200 ms commit hook without moving the verdict. In 2026-08 the cache paid it. At 477 and at 489 typed documents it did not, and the commit hook went past its target. At 501 typed documents, after [#1450](https://github.com/headwater-ai/headwater/issues/1450), it pays it again.

**The measurement, and the conditions it was taken under.** On 2026-10-01, over this repository at 501 typed documents, a warm `headwater check --strict` cost 193 ms of user and system CPU time. The same run with `--no-cache` cost 587 ms. `sh tools/measure/mcp-check.sh` took both values with the `dev-release` engine on an 18-core host. Each is the median of 5 samples, and each sample is the mean of 3 runs. The load average of the host was near 12 during the run. In the same session, the engine before #1450 cost 257 ms and 610 ms. On 2026-09-30, at 489 documents, the values were 233 ms and 587 ms. So on that date a warm cache saved about two thirds of a cold run, and the rest was just inside the hook budget.

**The measurement of 2026-12-04.** At 755 typed documents and 73.3 MB of tracked Markdown, a warm `headwater check --strict` cost 583 ms of user and system CPU time. The same run with `--no-cache` cost 1,067 ms. `explain --json`, which is Phase A, cost 417 ms. Each value is the median of 7 samples from `sh tools/measure/mcp-check.sh` on the same 18-core host. The engine before [#2226](https://github.com/headwater-ai/headwater/issues/2226) cost 760 ms, 1,237 ms and 640 ms in the same session. That engine took a second digest of every body when it parsed it. `tools/measure/mcp-check-2026-12-04-body-digest.txt` records both runs. So the commit hook misses its budget by 383 ms, and the cache does not keep it inside.

**Where the time of a warm run goes.** `sh tools/measure/check-phases.sh` prints the CPU time of each stage of one warm run, from an engine built with the `phase-times` feature. On 2026-10-01 the stages summed to 222 ms against 223 ms for the whole run on that build, at a load average near 26. Phase A was 96 ms. The check of every rule was 109 ms, and the edge rules were 62 ms of that. Everything else was 17 ms. Before #1450 the first edge rule alone cost about 96 ms. It asks for the revision of each `governs` target, and each revision read its own files. So a file that many edges name was read once for each edge. That was 524 reads of 299 files, or 37 MB for 8.5 MB of distinct bytes. Now one resolver reads each file once. A timing with no host, no build profile and no corpus size cannot be derived again. So this paragraph states all three.

The first measurement, in 2026-08, was 54 to 61 ms warm and 470 to 486 ms with `--no-cache`. It used seven runs of each, a release build, an eight-core host and 158 classified documents. The warm run grew by about four times while the corpus grew by about three times.

The cache also derives what moved from content hashes rather than from a list that a caller supplies. A flag that took such a list would add an input to the verdict that no reviewer sees. [The engine architecture](../spec/engine-architecture.md) forbids that in the paragraph that now states there is no flag.

**One closed argument loses a premise here.** [Q12](../decisions/0012-migration-path-for-an-existing-corpus.md) refused `--since <ref>` on three grounds, and the third was that the name is taken by `--changed-only`. No binary ever carried that flag, so the name was taken by a line in [the engine architecture](../spec/engine-architecture.md) rather than by a mechanism. Q12's ruling stands on its other two grounds. The first is that a flag which decides the findings that count makes two runs over one tree disagree. The second is that such a flag turns an unchecked document into an unreported one. That decision record and the [first-contact evaluation](../evaluations/first-contact.md) keep their text, because each one records what was argued on its date.

## Obligation

What no flag reaches is Phase A. `headwater explain` walks the corpus, parses it, builds the graph and runs no check. On 2026-10-01 it cost 103 ms at 501 typed documents, in the same run as the values above. In 2026-08 it cost 36 to 45 ms at 158 documents. So Phase A is now about half of the warm run. The warm cache does not serve the other half either, because a served verdict still reads the digest of every file that its key names. To scope it is to cache the census and the graph, and [Q6](../spec/decisions.md#q6--where-the-corpus-graph-lives-at-rest) rules that nothing stores the graph. [HW-OBL-0072](0072-a-cache-of-check-results-does-not-make-a-run-proportional.md) carries what that leaves open in [the engine architecture](../spec/engine-architecture.md)'s own promise.

## Discharge

What reopens this is a parse cache, and no flag at any corpus size. A cache of one parse per file is disposable, derived, and verdict-neutral under the `--no-cache` byte-identity differential that already runs on every gate. Q6 forbids a canonical stored graph, and it does not forbid such a cache.

The trigger to build one is Phase A alone passing the 200 ms hook budget. On 2026-10-01 Phase A cost 103 ms over 501 typed documents. On 2026-12-04 it cost 417 ms over 755, so the trigger has fired. The bytes grew faster than the document count: most of the 73.3 MB of Markdown is probe transcripts under `docs/probe-runs/`. What reopens this record is the measurement rather than the document count. The owner rules whether to build the parse cache. The owner also rules whether the refusal of the flag stands while the budget is missed. `sh tools/measure/mcp-check.sh` prints the Phase A value on its last line.

On 2026-10-01 the commit hook was inside its target by 7 ms. This record predicted that a larger corpus would take that margin before Phase A reached the trigger. On 2026-12-04 both had happened. At 501 documents the warm run spends about 90 ms after Phase A, and `check-phases.sh` names each stage of it. The stage that grows with the governed code is the digest of each governed file. [The engine architecture](../spec/engine-architecture.md) keeps the 200 ms target and states the measurement beside it. This record stays open. It waits on the owner's ruling above and on the next measurement.
