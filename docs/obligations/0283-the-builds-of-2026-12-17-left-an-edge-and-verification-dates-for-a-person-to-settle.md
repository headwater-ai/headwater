---
id: HW-OBL-0283
status: current
status_since: 2026-12-17
summary: "Two intake lines of 2026-12-17 name an edge that an accepted record lacks and four verification dates that a build moved past. Neither names an outside reader."
last_verified: 2026-12-17
title: "The builds of 2026-12-17 left an edge and verification dates for a person to settle"
waiting_on: build
provenance:
  warrant: asserted
  drafted_by: claude-opus-5-5
---

# The builds of 2026-12-17 left an edge and verification dates for a person to settle

## Context

The product owner ruled the intake lines of run `20261214-2328s1` dated 2026-12-17 on the same day. Two of them come from the maintainer's report on #2460 slice B (`relation.scope.unreached`, PR #2488), and neither names a reader outside this repository. Each says that a build moved text past an edge or a `last_verified` date that a person settles. [HW-OBL-0280](0280-the-builds-of-2026-12-14-to-2026-12-16-left-edges-verification-dates-and-record-text-for-a-person-to-settle.md) is the same kind of list for the builds of 2026-12-14 to 2026-12-16.

The product owner checked each item on `main` at `24c86615f`. HW-OBL-0119 names HW-DR-0175 in its section on the governed scope gap, and its `traces_to` list holds `HW-SPEC-engine-architecture` alone. The `last_verified` dates read 2026-08-14 on HW-OBL-0119, 2026-11-25 on HW-OBL-0272, and 2026-11-26 on `docs/spec/check-layer.md` and `docs/subsystems/checks-and-cache.md`.

## Obligation

1. **HW-OBL-0119 names HW-DR-0175 and declares no edge to it.** A person accepted HW-OBL-0119, so the builder did not change its front matter. A person who re-reads it decides whether it gains a `traces_to` edge to HW-DR-0175.
2. **Four documents carry a `last_verified` date older than the prose that #2460 slice B extended:** HW-OBL-0119, HW-OBL-0272, `docs/spec/check-layer.md` and `docs/subsystems/checks-and-cache.md`. A person who re-reads each one decides its date.

## Discharge

Each item discharges when a merged change settles it and names this record. Item 1 settles by the edge or a note that it is not wanted, and item 2 by dates set after a re-read. This record discharges when both have discharged.
