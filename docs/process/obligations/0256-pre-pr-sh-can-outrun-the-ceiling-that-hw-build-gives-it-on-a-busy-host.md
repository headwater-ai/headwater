---
id: HW-OBL-0256
status: discharged
status_since: 2026-11-30
summary: "hw-build gives tools/run/pre-pr.sh a timeout of 600000 ms. On a busy host one run passed that limit, and its second run took about 35 minutes."
last_verified: 2026-11-30
title: "pre-pr.sh can outrun the ceiling that hw-build gives it on a busy host"
waiting_on: build
provenance:
  warrant: asserted
---

# pre-pr.sh can outrun the ceiling that hw-build gives it on a busy host

## Context

`hw-run-policy` sends a finding about the build order, its tooling or the CI of this repository to this shelf. Run `20261122-0114` wrote intake line 119. The product owner ruled it RECORD into this record, which its end-of-run report calls P11. This record checked the agent definition again on `0cdd96298`. The times are as the hw-iterate of #1990 reported them.

## Obligation

`.claude/agents/hw-build.md` tells a builder to run `sh tools/run/pre-pr.sh` with a `timeout` of 600000. On a busy host, a run for #1990 passed that limit, and its second run took about 35 minutes. A longer run needs a background job and a wait on its exit, which is the shape that the run policy gives for a suite. So the remedy is more than one line.

## Discharge

This record discharges when `hw-build.md` gives `pre-pr.sh` a shape that a slow host does not cut off. A script that runs inside the limit on a busy host also discharges it.

**This record is discharged.** `.claude/agents/hw-build.md` tells a builder to start `pre-pr.sh` in the background. The builder then waits in the foreground with `tools/run/wait-for.sh` on a line that each exit prints. No Bash call with a time limit holds the script, so a slow host does not cut it off. The header of `tools/run/pre-pr.sh` states the measured duration: a median of 2,502 s over 29 complete runs from 2026-11-25 to 2026-11-30. A case in `.claude/agents/fixtures.sh` holds both statements. #2162 made the change.

**Added 2026-12-30: no builder starts the whole `pre-pr.sh` now.** `tools/run/iterate.sh` runs `tools/run/gate.sh`, which runs `pre-pr.sh`, and no Bash call of an agent holds either one (#2871). The case in `.claude/agents/fixtures.sh` now refuses a definition that gives `pre-pr.sh` a Bash limit, and it still holds that the header alone states the duration.
