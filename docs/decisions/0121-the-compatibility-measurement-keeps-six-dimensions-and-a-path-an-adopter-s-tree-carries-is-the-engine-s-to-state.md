---
id: HW-DR-0121
status: current
status_since: 2026-12-01
summary: "`headwater taxonomy diff` keeps its six dimensions and adds no seventh for a path in an adopter's tree, because a package artifact declares no install path. Its compatible verdict now says that it does not ask the question."
last_verified: 2026-12-01
title: "121 — The compatibility measurement keeps six dimensions, and a path an adopter's tree carries is the engine's to state"
provenance:
  warrant: asserted
  agency: agent
  drafted_by: claude-opus-5-5
  activity: measure+draft
  evidence_basis: evidenced
relations:
  governs:
    - engine/crates/compat/src/lib.rs
---

# 121 — The compatibility measurement keeps six dimensions, and a path an adopter's tree carries is the engine's to state

## Context

[HW-DR-0067](0067-the-vendored-package-root-moves-under-headwater-and-the-old-root-is-named-in-a-refusal.md) moved the vendored package root from `packages/` to `.headwater/packages/`. Three interface contracts state that path row by row: [`headwater taxonomy`](../interfaces/headwater-taxonomy.md), [`headwater check`](../interfaces/headwater-check.md) and [`headwater conformance`](../interfaces/headwater-conformance.md). No dimension of `headwater taxonomy diff` reported the move. [HW-OBL-0184](../obligations/0184-nothing-states-why-the-vendored-package-root-is-visible-in-an-adopter-tree.md) named that gap, and [#821](https://github.com/headwater-ai/headwater/issues/821) asked for one of two outcomes. The first outcome is a seventh dimension that reads a path an adopter's tree carries. The second outcome is a record that the six stay, with the reason.

**The six dimensions are fixed, and none of them reads an install path.** [The taxonomy model](../spec/taxonomy-model.md#versioning-by-measured-compatibility) names `classification`, `instance_validity`, `consequence`, `projection`, `identifier` and `addressability`. It makes the set the engine's, and the same for every taxonomy. The constant `DIMENSIONS` in `headwater-compat` holds those six. Five of them ask what a change does to a corpus. The sixth asks what a change does to the surface that an overlay addresses.

**`diff` measures a package artifact, and an artifact carries no install path.** The measurement compares the taxonomy that the lock records with a published artifact. The artifact names the package and points at its content. The vendored root is not in it. That root is `PACKAGES` in `engine/crates/resolve/src/package.rs`, which is a constant of the engine. The consumer-surface manifest in `.headwater/overlay.yml` lists the archive and package paths that a release installs, and it does not list the vendored root either. So two artifacts that differ only in where their files are installed do not exist, and a seventh dimension has no field to read. The issue's own case against the seventh dimension names this mismatch.

**A path that a package declares is measured already.** A shelf `path:` is in the package, and an adopter's tree carries it. A move of a shelf breaks `classification`, `identifier` and `projection`. The test `a_shelf_that_moves_reaches_classification_identifier_and_projection` in `engine/crates/cli/tests/diff.rs` holds that.

**The silence was the defect.** Of a compatible result, the verb said only that a minor or a patch is not a question the six ask. A reader of the text report could read that verdict as a statement that no path moved. A program that reads `"bump": "no_major"` from `diff --json` could read it the same way.

## Decision

**The compatibility measurement keeps its six dimensions.** It is a measurement of a taxonomy, read as what a corpus and an overlay surface do under it. A path that the engine writes in an adopter's tree is not a property of a taxonomy, so no dimension reads it.

**The compatible verdict states the question that it does not ask.** The sentence of `Bump::NoMajor` keeps its first part and adds one clause. The clause reads *"neither is whether a path an adopter's tree carries moved"*. It also gives the reason: the engine owns that path, and the package does not. The verdict that requires a major version does not print the clause, and the undecided verdict does not print it either. The test `a_version_bump_alone_moves_no_dimension` holds the clause on a compatible run. The test `a_declaration_that_breaks_a_document_names_that_document` holds its absence on a broken run. The [`headwater taxonomy` contract](../interfaces/headwater-taxonomy.md) states the same limit for `no_major` in the `diff --json` document, which adds no member.

**Three things hold a path that the engine owns.** The interface contracts state each path row by row. When a path moves, a decision record names the old path in a refusal, and HW-DR-0067 is the instance. When a stated contract breaks, the engine version moves by judgment. [HW-DR-0060](0060-the-engine-s-version-stays-one-number-and-a-build-s-exact-commit-is-a-separate-unwired-fact.md) states what that version is, and this record does not reopen it.

**What reopens this:** a package artifact format that declares where its files are installed. An outside adopter who reports a path move that `diff` reported as compatible also reopens it. Either one gives a seventh dimension something to read.

## Consequences

**No owner ruling was needed.** The record keeps the fixed set that the specification already states. It adds one clause to one sentence of the engine and one sentence to one contract paragraph. One edit reverses each of them. A seventh dimension needs an owner ruling, because it contradicts the fixed set.

**The JSON document keeps its shape.** No member moves, and the `version` member stays as it was. A program that reads `no_major` gets the limit from the contract and not from the document.

**HW-OBL-0184 stays discharged.** Its paragraph on the compatibility gap and the paragraph of HW-DR-0067 on #821 now cite this record. So a reader of either document is not sent to a closed issue.
