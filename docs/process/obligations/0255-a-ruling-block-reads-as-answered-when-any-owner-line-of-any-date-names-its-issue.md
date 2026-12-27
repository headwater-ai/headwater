---
id: HW-OBL-0255
status: discharged
status_since: 2026-12-27
summary: "`run-dir.sh rulings` read any OWNER line on an issue as the answer to every block on it. Each block now records how many answers its issue had when it was owed, and only a later one marks it."
last_verified: 2026-12-27
title: "A RULING block reads as answered when any OWNER line of any date names its issue"
waiting_on: build
provenance:
  warrant: asserted
---

# A RULING block reads as answered when any OWNER line of any date names its issue

## Context

`hw-run-policy` sends a finding about the build order, its tooling or the CI of this repository to this shelf. Run `20261122-0114` wrote intake line 90. The product owner ruled it RECORD into this record, which its end-of-run report calls P10. This record read the function again on `0cdd96298`.

## Obligation

`answered_issues` in `tools/run/run-dir.sh` marks an issue answered when any `OWNER` line of `decisions.md` names it, and it reads no date and no block order. On 2026-11-23 both RULING blocks owed on #1968 rendered `answered: yes`, from the merge license that the owner gave on 2026-11-22. A block needs the time at which it was owed before a comparison can work, so the remedy is more than one line.

## Discharge

This record discharges when `rulings` marks a block answered only by an `OWNER` line written after the block was owed. A fixture holds a block owed after the last answer.

The record is discharged on 2026-12-27, by the second pull request of the lessons of run `20261223-0201`. `run-dir.sh owe` now writes `before` on each block, which is the number of answers on its issue at that time. `rulings` marks the block answered when the issue has more answers than that. A case in `tools/run/run-dir-fixtures.sh` owes a block after the last answer, and it failed on the tool as it stood. A block of a run that began before this change has no `before`, and any answer on its issue still marks it.

Two limits stay. One `OWNER` line marks every open block on its issue. `run-dir.sh next` still releases a queue entry marked `ruling` on any `OWNER` line that names its issue.
