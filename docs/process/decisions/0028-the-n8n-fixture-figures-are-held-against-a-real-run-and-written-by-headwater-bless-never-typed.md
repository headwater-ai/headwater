---
id: HW-PD-0028
status: current
status_since: 2026-12-07
summary: "Each figure that the n8n fixture READMEs and the n8n evaluation state is held against a real run of the engine in CI. `HEADWATER_BLESS=1` writes the figures from that run, so nobody types one by hand. The bless refuses to run under `CI`, because a write there would hide the mismatch that the job exists to catch."
last_verified: 2026-12-07
title: "The n8n fixture figures are held against a real run and written by HEADWATER_BLESS, never typed"
provenance:
  warrant: asserted
  agency: agent
  drafted_by: claude-opus-5-5
  activity: draft
  evidence_basis: evidenced
relations:
  governs:
    - tools/taxonomy/drive_n8n.py
    - tools/taxonomy/n8n-fixtures.sh
  traces_to:
    - HW-EVAL-n8n-worked-example
---

# The n8n fixture figures are held against a real run and written by HEADWATER_BLESS, never typed

## Context

Three fixtures under `docs/taxonomies/` each type a real corpus of the n8n monorepo at one pin. Each fixture README prints a recipe under *How to run this corpus* and states what the recipe reports under *What a run reports*. [The n8n evaluation](../../evaluations/n8n-worked-example.md) restates figures from those READMEs. Each number there is a claim about this engine, copied into prose, and prose does not derive its numbers again.

The figures went stale with no warning. All three recipes failed at `headwater taxonomy resolve` for four minor versions of the vendored package, because no check read `docs/taxonomies/`. `tools/taxonomy/n8n-fixtures.sh` and `tools/taxonomy/drive_n8n.py` now run each recipe as the README prints it and compare each figure with the run. [#1452](https://github.com/headwater-ai/headwater/issues/1452) extended the hold to a check-instance count stated outside *What a run reports*, and to the evaluation.

Until [#2165](https://github.com/headwater-ai/headwater/issues/2165), a change that moved a figure left a person to type the new value into each README and into the evaluation. PR [#2180](https://github.com/headwater-ai/headwater/pull/2180) (`6516f7036`, 2026-11-30) added the bless. [HW-OBL-0231](../obligations/0231-five-run-tooling-gaps-from-run-20261001-1107-filed-together.md) found, as its third bullet, that no document governed either script.

## Decision

**Each held figure is held against a real run, in CI, and the job blocks.** The driver reads the commands out of each README, runs them against a scratch root, and compares each figure with the run. It carries no second copy of any number. An edited figure fails the job, and the failure names the file and both values.

**`HEADWATER_BLESS=1` writes the figures, and a person never types one.** A bless sets each held figure of *What a run reports* to the value that the run reports. Then it sets each held figure of the evaluation to the value that its README now states. It prints each change as `old -> new`, and then it runs every arm of the hold over the written files. It writes no figure that the hold does not read.

**A bless refuses where the sentence must change, and writes nothing to that file.** A number is not always the only thing that moves. The bless refuses in three cases. A figure that is zero by default is now not zero. An `all N of them errors` sentence stands, and the errors do not equal the findings now. A row of the evaluation does not add up. A person rewrites that sentence.

**A bless exits 2 under `CI`.** In CI, a write would correct the figure and then pass, so it would hide the mismatch that the job exists to catch.

**`tools/run/pre-pr.sh` runs the bless.** So a build of the build order writes the n8n figures that its change moved. The builder reads the diff and commits it. The recorded fixtures of the engine have a bless of their own, in the workspace suite. The default run of `pre-pr.sh` leaves that suite to CI (owner, 2026-12-22), and `--full` runs it blessed. So a builder blesses the fixtures of the crates that it changed, as `.claude/agents/hw-build.md` says.

## Consequences

A change that moves an n8n figure shows the new figure as a diff that a reviewer reads. The figure is not a number that a person typed. A round trip arm holds the bless itself. A write over planted wrong figures must give the same bytes as a write over the page as it stands.

The evaluation still declares no `traces_to` onto `tools/taxonomy/drive_n8n.py` or onto the three fixture READMEs. The fourth bullet of HW-OBL-0231 records that gap, and this record does not discharge it.

**What reopens this record.** A figure that a run cannot produce, such as a measurement from outside the engine, reopens the rule that no figure is typed.
