---
id: HW-OBL-0278
status: current
status_since: 2026-12-05
summary: "Eight owner rulings and engine choices from 2026-11-26 to 2026-12-05 are stated in interface and spec prose, and no decision record holds the reason."
last_verified: 2026-12-05
title: "Eight rulings and engine choices of late November are stated in contract prose and held by no decision record"
waiting_on: build
provenance:
  warrant: asserted
  drafted_by: claude-opus-5-5
---

# Eight rulings and engine choices of late November are stated in contract prose and held by no decision record

## Context

The intake roundup of 2026-12-05 ruled on the lines that no pass had read. The session-driven builds of 2026-11-26 to 2026-12-05 wrote them. Eight of those lines say the same thing. An interface contract, a specification part or a code comment states a ruling or a choice in the engine. No record under `docs/decisions/` holds the reason for it. In each case the contract already tells an adopter what the engine does. What is missing is the reason, so the reader is this repository's next author, who meets the choice and cannot tell whether it was ruled.

[HW-OBL-0277](0277-the-session-driven-builds-of-late-november-left-edges-verification-dates-and-record-text-for-a-person-to-settle.md) lists the other lines of that roundup.

The product owner checked each claim on `main` at `0f1485961` where a file is named below. `EXPORT_MAJOR` occurs nowhere in HW-DR-0100. No decision record names `BodyDigest`, `headwater_paint` or a bound facet. `docs/spec/engine-architecture.md` has no row or sentence on peak memory.

## Obligation

Each item owes a decision record through `headwater-authoring`, or a sentence in an existing record that names the ruling:

1. **A facet bound to a shelf path segment is restated in front matter, and it is not derived** (the owner's ruling on #2101). `docs/spec/taxonomy-model.md` and `docs/interfaces/headwater-check.md` cite the ruling. No record states that it goes against "placement is primary", or what it costs. An adopter with one folder for each context writes the context twice in each document. Discharged on 2026-12-07 by [HW-DR-0139](../decisions/0139-a-bound-facet-takes-its-value-from-its-folder.md), which reverses the ruling for [#2302](https://github.com/headwater-ai/headwater/issues/2302): the folder supplies the value.
2. **Every verb that prints a document value writes it through `headwater_paint::visible`.** `check` did so from #1970, and `explain`, `route`, `show` and `generate` did so from #2069.
3. **The record states why `spares` is a member of the control, and why `white_space`, `existing` and `leading_white_space` are its three classes.** It also states why indentation is content unless a control names the file (the owner's option A on #2100, #2103 for `existing`, and the owner's option (a) on #2278 for `leading_white_space`). The #2278 ruling, on 2026-12-06, sets the class per file pattern and not on the anchor scope. The reason is that indentation is syntax in some languages only. Only `docs/interfaces/headwater-check.md` and `docs/spec/check-layer.md` give the reasons.
4. **The pinned-export resolver refuses an export whose major version is above `EXPORT_MAJOR`, and `EXPORT_MAJOR` equals the major of `headwater_generate::export::VERSION`** (#1469). HW-DR-0100 governs `engine/crates/import/src/harvest.rs` and states neither of the two.
5. **The refusals of `init`, `check` and `generate` name the front matter, the directive or the declaration that caused them.** The `Occupied` refusal names `output` (#1984). The sentence that states this behavior in `docs/interfaces/headwater-generate.md` gives no reason.
6. **A body edit under a reading stamp is a warning, and it removes no stamp** (#2020). The rationale of OB-REL-15 in the source of `headwater/standard` is the only statement of why.
7. **The census holds the source text of each document, and it computes the body digest when a rule first asks for it** (#2226, the `BodyDigest` type). This choice takes 170 ms off each verb. It also raises the peak memory of a warm check from 160,440 KB to 233,688 KB, which `tools/measure/mcp-check-2026-12-04-body-digest.txt` records. No sentence in the specification states that cost.
8. **The decision that would discharge the `governs` half of HW-OBL-0231** (#2165, proposed by its adjudication).

## Discharge

Each item discharges when a decision record or an amendment that states it is merged and names the issue it came from. This record discharges when all eight have discharged, or when the owner rules that an item needs no record and the ruling is quoted here.
