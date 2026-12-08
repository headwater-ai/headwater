---
id: HW-DR-0134
status: current
status_since: 2026-12-07
summary: "The pinned-export resolver reads no export whose major version is above `EXPORT_MAJOR`, so its pin is unread and nothing binds through it. `EXPORT_MAJOR` is a copy of the major of `headwater_generate::export::VERSION`, because `headwater-import` cannot name that crate, and one test holds the two equal."
last_verified: 2026-12-07
title: "134 — The pinned-export resolver reads no export above EXPORT_MAJOR, and EXPORT_MAJOR is the major of the export the binary writes"
provenance:
  warrant: asserted
  agency: agent
  drafted_by: claude-opus-5-5
  activity: draft
  evidence_basis: evidenced
relations:
  governs:
    - engine/crates/import/src/harvest.rs
  constrains:
    - HW-DR-0100
  traces_to:
    - HW-IFACE-headwater-export
---

# 134 — The pinned-export resolver reads no export above EXPORT_MAJOR, and EXPORT_MAJOR is the major of the export the binary writes

## Context

A `harvests` entry pins the native export of another corpus, and the pinned-export resolver in `engine/crates/import/src/harvest.rs` binds an anchor through it. Each export states its shape in `export_version`. [The export interface](../interfaces/headwater-export.md) states the rule for a reader under *Raising the version*. A reader that meets a major above the one it understands stops with a message.

[HW-DR-0100](0100-a-counted-tombstone-lists-a-digest-of-each-withheld-identifier-and-a-sealed-one-lists-nothing.md) governs the same file. It rules on the identifier list of a tombstone, which an export from version 1.3 carries. Before [#1469](https://github.com/headwater-ai/headwater/issues/1469), the resolver read `export_version` only to find that list. It read an export at major 2 as if the shape were major 1. So an anchor could bind through a shape that the engine did not know. The mutation run of #1469 also found two mutants of the resolver that no test killed.

PR [#2192](https://github.com/headwater-ai/headwater/pull/2192) (`e343d3f47`, 2026-12-01) added the refusal. [HW-OBL-0278](../obligations/0278-eight-rulings-and-engine-choices-of-late-november-are-stated-in-contract-prose-and-held-by-no-decision-record.md) found, as its item 4, that HW-DR-0100 states neither the refusal nor the constant.

## Decision

**The pinned-export resolver reads no export whose major version is above `EXPORT_MAJOR`.** Such an export is unread. Its pin is a `harvest.pin.unread` finding, and each anchor into it stays unresolved with a reason that names both majors. This is how the resolver obeys the reader rule of the export interface. A higher major can change the shape, so a guess at its meaning could bind an anchor wrongly.

**`EXPORT_MAJOR` is the major of `headwater_generate::export::VERSION`.** The resolver reads exports, and the generator writes them, so the major that the binary reads is the major that the binary writes. The value is in two places, because `headwater-import` cannot depend on `headwater-generate`. The doc comment of `EXPORT_MAJOR` says so. The test `the_export_major_the_resolver_reads_is_the_major_the_binary_writes` in `engine/crates/cli/tests/harvest.rs` holds the two equal. A change to the major of the export that does not also change `EXPORT_MAJOR` fails that test.

**One parse of `export_version` serves both rules.** The refusal of a higher major and the test for the identifier list of HW-DR-0100 read the same parsed value. So the two rules cannot disagree on what version an export states.

This record constrains HW-DR-0100 and does not change it. The rule of HW-DR-0100 applies only to an export that this record lets the resolver read.

## Consequences

An adopter who pins an export from a newer engine gets an unread pin and a message, and not a wrong binding. The adopter upgrades the engine or pins an older export.

A reader that meets a different minor warns and continues, as the export interface states. PR #2192 did not build that warning, by the owner's direction, and this record does not decide it.

A future major of the export moves both values in one change, and the test above fails until it does.

**What reopens this record.** Two events reopen the copy of the constant. One is a second reader of the native export inside the engine. The other is a crate structure in which `headwater-import` can name the version of the generator.
