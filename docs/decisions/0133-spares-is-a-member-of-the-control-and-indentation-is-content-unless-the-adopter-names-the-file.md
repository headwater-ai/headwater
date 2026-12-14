---
id: HW-DR-0133
status: current
status_since: 2026-12-07
summary: "A blocking control, and not its check, declares `spares`, the findings that its gate leaves out. The classes are `white_space`, `existing` and `leading_white_space`. Indentation is content unless the adopter names the file, because indentation is syntax in some languages."
last_verified: 2026-12-07
title: "133 — spares is a member of the control, and indentation is content unless the adopter names the file"
provenance:
  warrant: asserted
  agency: agent
  drafted_by: claude-opus-5-5
  activity: draft
  evidence_basis: evidenced
relations:
  governs:
    - engine/crates/check/src/spare.rs
    - engine/crates/check/src/register.rs
  traces_to:
    - HW-IFACE-headwater-check
    - HW-SPEC-check-layer
---

# 133 — spares is a member of the control, and indentation is content unless the adopter names the file

## Context

A control with `posture: blocking` makes `headwater check --strict` fail on each live finding of its rule ([the check layer](../spec/check-layer.md), [#2015](https://github.com/headwater-ai/headwater/issues/2015)). Three cases came up where an adopter wanted a blocking control to let some findings through and still block the others:

- **A white-space change.** [#2100](https://github.com/headwater-ai/headwater/issues/2100) found that a change that moved only white space in a governed file failed a blocking stale-link control. The reading that the stamp records was still true.
- **Old findings.** [#2103](https://github.com/headwater-ai/headwater/issues/2103) asked how an adopter can promote a rule to blocking while old findings of that rule still stand.
- **A re-indent.** [#2278](https://github.com/headwater-ai/headwater/issues/2278) found that `spares: [white_space]` does not cover a change that moves only indentation.

PR [#2120](https://github.com/headwater-ai/headwater/pull/2120) (`8b102fc88`, 2026-11-26) built `white_space`. PR [#2295](https://github.com/headwater-ai/headwater/pull/2295) (`399cddc49`, 2026-12-06) built `existing`. PR [#2300](https://github.com/headwater-ai/headwater/pull/2300) (`905814500`, 2026-12-07) built `leading_white_space`. [The check contract](../interfaces/headwater-check.md) and the check layer state the behavior. [HW-OBL-0278](../obligations/0278-eight-rulings-and-engine-choices-of-late-november-are-stated-in-contract-prose-and-held-by-no-decision-record.md) found, as its item 3, that no record held the reasons.

## Decision

**`spares` is a member of the control.** A blocking control can declare `spares`, the classes of finding that it leaves out of its gate. The check does not declare it, and no relation or command-line flag declares it. On 2026-11-25 at 23:20 UTC+10, a session ruled this as option A on #2100, under the owner's delegation ("if you have recommendations then take them"). The [ruling comment](https://github.com/headwater-ai/headwater/issues/2100#issuecomment-7162871837) says that the owner can overturn it. The owner restated the reason on 2026-12-07: **the control owns what it forgives, so a loosening is visible where the control is declared.** Two other reasons come from the check layer and the #2100 ruling:

- Severity belongs to the check, and blocking belongs to the control. A check does not know whether it blocks. So an exemption from the gate is a decision about the gate, and the finding stays the same finding at its own severity.
- The #2100 ruling did not choose a setting on the `governs` relation, because a lower severity does not stop a finding that blocks. It did not choose a command-line flag, because nothing would declare or record the flag.

**The classes are `white_space`, `existing` and `leading_white_space`.**

- **`white_space`** spares a suspect finding when each touched file moved only white space, and the prior bytes rebuild the recorded stamp. The rebuild matters. When a content edit landed in an earlier change that nobody re-read, the rebuilt digest is not the stamp, and the finding still blocks.
- **`existing`** spares a finding that stood before the change, so an adopter can promote a rule while old findings of it still stand. It is a warnings ratchet. The resolver admits it only on a control whose rule reads one document at a time. A change gives the engine the prior state of one document, and not of the whole corpus. The engine stores no baseline.
- **`leading_white_space`** spares a re-indent, and only at the file patterns that it names, for example `{leading_white_space: ["**/*.java"]}`. The resolver refuses it with no pattern, and it refuses an empty list.

**Indentation is content unless the adopter names the file.** The owner chose option (a) on #2278 on 2026-12-06, and restated the reason on 2026-12-07. **Indentation is syntax in some languages, such as Python and YAML. So only the adopter can say by file pattern that it is safe to ignore.** The engine reads bytes and no language, so it cannot tell a Python file from a Java file by what it holds. So `white_space` does not cover indentation, and `leading_white_space` covers only the files that the adopter names.

**A package does not ship `spares`.** An adopter adds the member with an overlay `add`. An `add` requires the key to be absent from the base, so a package release that ships the key breaks each overlay that adds it.

## Consequences

The overlay of an adopter shows each loosening of a gate beside the posture that it loosens. A reviewer who reads a promotion to `blocking` reads its exemptions in the same place.

A spared finding stays live at its own severity, and the text and JSON reports name the control that spared it. So an exemption hides no finding. An error that stood still fails `--strict` under `existing`, because `existing` acts only on the gate of the control.

`existing` does not see one case. A change can remove one finding and add another with the same rule and message in the same document. Then the count does not move, and the new finding is spared. The check contract states this limit.

**What reopens this record.** A fourth class of exemption reopens the list of classes. A rule of the engine that must read a language, for example to tell syntax from layout, reopens the rule that indentation is content.
