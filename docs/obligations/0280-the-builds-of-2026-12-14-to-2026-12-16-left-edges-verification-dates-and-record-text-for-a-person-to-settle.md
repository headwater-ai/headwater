---
id: HW-OBL-0280
status: current
status_since: 2026-12-16
summary: "Thirteen intake lines of run 20261214-2328s1 name a governs edge, a verification date or a record sentence that a build moved past, and none names a reader outside this repository."
last_verified: 2026-12-16
title: "The builds of 2026-12-14 to 2026-12-16 left edges, verification dates and record text for a person to settle"
waiting_on: build
provenance:
  warrant: asserted
  drafted_by: claude-opus-5-5
---

# The builds of 2026-12-14 to 2026-12-16 left edges, verification dates and record text for a person to settle

## Context

The product owner ruled the intake of run `20261214-2328s1` on 2026-12-16. Thirteen of its lines name no reader outside this repository. Each says that a build moved code or text past a `governs` edge, a `last_verified` date or a sentence of a record. The run policy caps what one pass sends to the register at three records, so this record lists all thirteen. [HW-OBL-0277](0277-the-session-driven-builds-of-late-november-left-edges-verification-dates-and-record-text-for-a-person-to-settle.md) is the same kind of list for the builds of late November.

The product owner checked each item on `main` at `6b956f829`. The file `engine/crates/census/fixtures/corpus.census` is gone. The probe text and HW-DR-0111 still name it. `release.rs` is described only as the holder of the digest, in the paragraph of `docs/subsystems/taxonomy-resolution.md` that names it. The open-obligations register says "at version 3" for `link.fragment.unresolved`. `docs/subsystems/checks-and-cache.md` says the view carries "four more `NEEDS_` constants".

## Obligation

1. **Two probe texts name a deleted fixture.** `docs/probes/a-session-names-the-event-that-makes-a-document-accepted.md` and `docs/probes/a-session-names-the-status-a-settled-decision-carries-in-its-pull-request.md` say that `engine/crates/census/fixtures/corpus.census` lists the document. HW-DR-0154 deleted that file in slice S1 of #2328. A probe text is an instrument, so the builder left them.
2. **HW-DR-0111 names the same file** twice, in the docs layer of the additive campaign. `.headwater/probe.yml` no longer lists it. It needs an amendment note, not a rewrite.
3. **HW-DR-0049 governs `.gitattributes`** with a `verified_revision` that was suspect on `main` before S1, and S1 edited `.gitattributes` again. A probe rests on that edge, so the re-verification is a person's reading.
4. **`docs/spec/authoring-and-lifecycle.md` names HW-DR-0139 in prose with no relation.** Declaring `traces_to` raises `warrant.evidence.unsupported`, because the part claims `evidenced` and HW-DR-0139 is `asserted`. Declare the edge once a person accepts HW-DR-0139.
5. **`docs/subsystems/taxonomy-resolution.md`, the paragraph on `release.rs`,** says it holds the digest of a published package, and does not name the version reading (`Version`, `satisfies`, `overlap`) that it also holds.
6. **HW-DR-0166 declares `governs` only on `engine/crates/graph/src/index.rs`.** The rule it states is read in `graph/src/links.rs`, `mentions.rs` and `edges.rs`, and in `check/src/claim.rs`, `duplicate.rs`, `link_identifier.rs`, `mention.rs` and `target.rs`.
7. **`docs/interfaces/headwater-check.md` governs `engine/crates/cli/src/lib.rs`,** which #2393 edited. Its `last_verified` stays 2026-11-26, and a person owes the re-read.
8. **The same contract now states the census-row rule** that `Detail::Unexplained` in `engine/crates/census/src/census.rs` and `engine/crates/adapter/src/text.rs` implement, and it declares neither path under `governs`.
9. **`docs/spec/open-obligations.md` says `link.fragment.unresolved` is "at version 3"** in two places. The editions ledger read 4 before #2394 and reads 5 after it.
10. **`docs/interfaces/headwater-taxonomy.md` describes the selection hint** of `engine/crates/resolve/src/selection.rs`, and `governs` names only `engine/crates/resolve/src/lib.rs`. The taxonomy-resolution part mentions neither `selection.rs` nor `for_publish`. Choose which document governs the hint.
11. **`docs/interfaces/headwater-show.md` governs `engine/crates/census/src/walk.rs`,** which #1737 changed, and the edge reads suspect. Nobody has read what `show` prints for an excluded link or pipe before restating `verified_revision`.
12. **The title of HW-OBL-0129 still says the engine emits no finding** for either Phase A outcome. Its summary and register line now say `census.entry.unread` reports one. The title and the file name were left for whoever rules on the record.
13. **`docs/subsystems/checks-and-cache.md` and `docs/spec/check-layer.md` count four `NEEDS_` constants** that are not `Scope` flags. The view now carries seven: `LINKS`, `ANCHORS`, `GRAPH`, `ORPHANED`, `UNCLAIMED`, `UNSHELVED` and `UNREAD`.

## Discharge

Each item discharges when a merged change corrects the sentence, declares or re-verifies the edge, or records the reading, and names this record. This record discharges when all thirteen have discharged.
