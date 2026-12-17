---
id: HW-DR-0175
status: current
status_since: 2026-12-16
summary: "A governed scope entry may name one marker file, such as `pom.xml`. The deepest folder above a file that holds it is the file's unit. The ratchet reports a new unit that nothing reaches once, and a unit that stood unreached is old debt. The opt-in rule `relation.scope.unreached` reports each unreached unit, and a pair at the unit's path holds it"
last_verified: 2026-12-17
title: "A governed scope entry may name a folder marker, and a folder that nothing reaches is one finding and one debt"
provenance:
  warrant: asserted
  agency: agent
  drafted_by: claude-opus-5-5
  activity: measure+draft
relations:
  governs:
    - engine/crates/graph/src/scope.rs
    - engine/crates/check/src/scope_ratchet.rs
    - engine/crates/check/src/scope_unreached.rs
  traces_to:
    - HW-OBL-0119
    - HW-OBL-0272
    - HW-DR-0161
    - HW-DR-0148
    - HW-DR-0122
---

# A governed scope entry may name a folder marker, and a folder that nothing reaches is one finding and one debt

## Context

A corpus declares its governed scope as `anchors.<kind>.scope`. `relation.scope.ungoverned` reports each file that a change adds to the scope when no `governance` edge reaches the file. The unit of that finding is one file.

An adopter measured the cost at engine 0.12.0 ([#2460](https://github.com/headwater-ai/headwater/issues/2460), adopter note R36). Their monorepo has 2,389 files in scope and 152 module folders, each marked by a `pom.xml`. Of those modules, 98 have a specification that reaches every file, 6 have one that reaches some files, and 48 have none. The audit reads 529 ungoverned files. The adopter's bar is "every module has a specification", and a count of 529 files does not state it. A change that adds a module of ten files gets ten findings for one gap.

Three facts of the engine before this record decide the shape of the fix:

- An adoption pair holds one exact path and refuses a `*` in it. Nothing checks that the path names a document. So a pair whose path is a folder already holds a finding whose path is that folder.
- `headwater infer` proposes a pair for each finding that fails a strict run, from a full run. The ratchet reads a change, so a full run skips it, and `infer` cannot propose a pair for it.
- No rule reports the present gaps of the scope on a full run. Only `taxonomy audit` reads them, and an audit reading is not a finding ([HW-OBL-0119](../obligations/0119-an-audit-reading-carries-no-declared-bar-so-a-distribution-cannot-become-a-finding.md)).

## Decision

**The member.** A scope entry written as a mapping may carry `marker: <file name>`, such as `pom.xml`. The value is one file name. `taxonomy validate` and `resolve` refuse an empty value, the value `.` or `..`, and a value that opens or ends with white space. They also refuse a value that holds a `/`, a `\`, `*`, `?`, `[` or `{`. The refusal is under anchor integrity, at `anchors.<kind>.scope.<index>.marker`. A pattern string has no marker, and an entry with no marker reads per file. The meta-schema version is 0.22.0.

**The unit.** Under an entry with a marker, the unit of a file is the deepest folder that holds the file and a marker file. The entry must admit that marker file. A nested module is its own unit. A file with no such folder above it has no unit and reads per file. The unit is named by its folder path relative to the root, with no trailing slash, and `.` names the root. Where two entries that admit a file declare markers, the deeper unit wins. `Reach::unit_of` and `Reach::units` in `engine/crates/graph/src/scope.rs` are the one reader of a unit, so every rule that reads a unit agrees on it.

**Reached.** Nothing reaches a unit when no file of the unit is governed by the per-file reach test of `relation.scope.ungoverned`. A unit with at least one governed file is partly reached.

**The ratchet (slice A, rule version 4).** Under an entry with a marker:

- A change can add a file to a unit that nothing reaches, and also add the unit's marker file. That is new debt at unit grain. The rule reports one finding for the unit, at the unit's path. The message names the folder, the marker and the count of files the change added there.
- A change can add a file to a unit that nothing reaches, where the marker file stood before the change. That gives no finding. The unit stood unreached before the change, so it is old debt at unit grain. A file that stood ungoverned is old debt at file grain in the same way.
- A file that a change adds to a partly reached unit gives the per-file finding.
- The removal half groups in the same way. A file can lose its last edge in a unit that nothing reaches now. That gives one finding for the unit, and it names every prior document that reached a file of it. In a partly reached unit, it gives the per-file finding.

**The present gaps (slice B).** A new rule, `relation.scope.unreached`, reads the scope and the edges of the graph and needs no change. It runs only where a control names it, as the other opt-in rules do ([HW-DR-0148](0148-an-engine-rule-can-run-only-where-a-control-names-it.md), [HW-DR-0161](0161-a-check-takes-the-date-from-the-run-and-time-alone-fails-a-strict-run-only-where-the-team-asked.md)). The standard package ships no control for it. Under an entry with a marker, it reports each unit that nothing reaches, one finding for each unit. A partly reached unit gives no finding of this rule, because it is reached at module grain. Under an entry with no marker, it reports each ungoverned file. A file that no marked folder stands above has no unit, and it reads per file too. A path that two entries admit is one finding. The rule calls the per-file test and the unit reader of the ratchet. So the two rules agree on what an edge reaches. The severity is a warning with no patch. The verdict reads the scope walk, which no read set holds. So the rule is never cached, on the terms of `relation.citation.undeclared` ([HW-DR-0122](0122-comment-scan-reads-a-citation-in-the-comment-syntax-of-its-file-and-a-test-site-scope-says-where-to-look.md)).

**Folder debt (slice B).** A pair `{path: <unit>, rule: relation.scope.unreached}` holds the finding of a unit until its `until`. `adoption.rs` does not change for it. `headwater infer` proposes the pair where the corpus sets the control to `posture: blocking`. A unit pair is not a glob. It holds one cell, and when a change reaches the unit, the finding and the debt close.

## Consequences

The old-debt arm is what makes a unit pair the whole record of a module that the team knows has no specification. Without it, each change to a held module would fail the ratchet under a second rule that `infer` cannot propose. The arm has a cost: a file added to a module that nothing reaches gets no finding from the ratchet. The full-run rule still reports the module, and its pair states the debt. This question opens again when an adopter reports a held module that grew with no finding, past what its owner knew.

Every scope with no marker reads as it did. This repository writes no marker in its eight patterns, so no finding and no figure here moves.

The check side counts the scope with nothing ignored, and `taxonomy audit` drops what git ignores. So on a local tree, an ignored file inside a scope can give a finding of the slice B rule. CI and the audit do not give it. Under an entry with a marker, such a file is in the unit of its module and adds no unit. [HW-OBL-0272](../obligations/0272-a-governed-scope-pattern-whose-only-matches-git-ignores-passes-check-and-fails-taxonomy-validate.md) records the same difference.

A run with `--change` that names both rules in controls reports a new unreached unit under both. Each rule has its own pair.

A partly reached unit gives no finding of the slice B rule. So a full run does not report a file of that unit that no edge reaches. The ratchet still reports each such file that a change adds. A team that wants every file of a module reached writes the entry with no marker, and the rule then reads each file.

The decisive fixture is `engine/crates/cli/tests/scope_unreached.rs`, over the marker fixture of slice A. With a blocking control, `check` with no change gives one finding, at `scope-marker-src/c`. `infer --write` proposes the one pair for it, and `check --strict` then exits 0 with the finding held as debt. A run dated after the `until` of the task gives the finding back. With no control, there is no finding.
