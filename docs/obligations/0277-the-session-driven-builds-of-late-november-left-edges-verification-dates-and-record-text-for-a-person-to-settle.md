---
id: HW-OBL-0277
status: current
status_since: 2026-12-05
summary: "Builds from 2026-11-26 to 2026-12-05 ran with no intake pass, and left undeclared edges, unmoved verification dates and stale record text for a person."
last_verified: 2026-12-05
title: "The session-driven builds of late November left edges, verification dates and record text for a person to settle"
waiting_on: build
provenance:
  warrant: asserted
  drafted_by: claude-opus-5-5
---

# The session-driven builds of late November left edges, verification dates and record text for a person to settle

## Context

From 2026-11-26 to 2026-12-05, every build ran in a session with no run directory. So no build wrote to an `intake.md`, and no product-owner pass ruled what the builds found. The intake roundup of 2026-12-05 collected those lines from the build notes, the session run directories and the parent's log, and ruled each one. The run policy caps the records that one pass sends to this register at three. This record lists every line ruled Record whose remedy is an edit that a person decides, and whose reader is this repository alone.

The 2026-11-26 pass of run `20261125-0427` ruled three records for this register, named S1, S2 and S3. None of the three reached the tree. Items 1, 13 and 14 carry them.

The product owner confirmed each line on `main` at `0f1485961` where a symbol is named below. A line with no symbol is as the build recorded it.

## Obligation

Each item needs a person's decision: write the edge, the date or the sentence, or say that the text stays as it is.

**Edges that the prose makes true and that the front matter does not declare.** `headwater check` reports each one as `relation.mention.undeclared`, at info level.

1. The front matter of `docs/spec/taxonomy-model.md`, `docs/spec/ai-integration.md` and `docs/interfaces/headwater-check.md` declares no edge to HW-DR-0115, and each one names that record (S1 of the 2026-11-26 pass).
2. `docs/interfaces/headwater-explain.md` names HW-DR-0127 in its sibling-backlinks paragraph (#2220).
3. `docs/spec/distribution-and-federation.md` names HW-DR-0017, and HW-DR-0017 names HW-DR-0100 (#1436).
4. HW-OBL-0136 names HW-DR-0023 in its Discharge (#1494).
5. `docs/interfaces/headwater-new.md` and `docs/interfaces/headwater-mcp.md` name HW-DR-0118 (#2153). `docs/spec/ai-integration.md` names HW-DR-0123 at its two amended sentences (#2195).
6. HW-DR-0128 names HW-DR-0127, and `docs/interfaces/headwater-generate.md` names HW-DR-0128 (#2238).

**Verification dates that did not move when the text did.**

7. `last_verified` stayed where it was on `docs/interfaces/headwater-explain.md` (#2220 and #2069), `docs/interfaces/headwater-route.md` and `docs/interfaces/headwater-generate.md` (#2069), and `docs/interfaces/headwater-infer.md` (#2062). It also stayed on `docs/spec/distribution-and-federation.md`, which is `warrant: accepted` and gained a table row and a paragraph (#1436).

**Edges that a person re-reads and stamps again.**

8. HW-IFACE-headwater-show warns `relation.target.suspect` on `census/src/walk.rs`, `query/src/lib.rs` and `cli/src/main.rs`. #2220 moved `symlink_under` with no change in behavior (#1494, #2220). HW-DR-0063 and HW-DR-0087 went suspect on the citation-only edits of #2137.
9. HW-OBL-0080 declares two `governs` edges to `tools/measure/` with no `verified_revision`. `headwater check --fix --change` offers both as a mechanical fix (#2220). The review record of the browser review has a `traces_to` edge to `tools/site/site-figures-fixtures.sh` with no `verified_revision`. So it never goes suspect when that script moves (#1489).

**Record text that a merged change moved past.**

10. HW-OBL-0262 still lists its first item, which says that HW-OBL-0060 cites `engine/crates/census/src/pattern.rs`. Slice A of #2101 corrected that path.
11. HW-OBL-0176 does not say whether the wider scan of the other blessing test files is still owed. #2159 removed a second instance of the race in `engine/crates/adapter/tests/fixtures.rs`, and that file is absent from the record's `traces_to`. HW-OBL-0147 does not say whether the one-entry floor of #2160 on the rule-name case advances it. HW-OBL-0004 measures write tools that now let a session continue, and its treatment description may owe a sentence (#2195).
12. `.headwater/overlay.yml` still declares the `probe_result` kind, its two shelves, its projection and its navigation entries, which HW-OBL-0276 retired. `docs/spec/check-layer.md`, `docs/spec/the-recorder-contract.md` and `docs/spec/ai-integration.md` carry no pointer to HW-OBL-0276 (#2227). `docs/spec/ai-integration.md` (the agent rules file path) and `docs/spec/harness-support.md` (the C2 cell) state the top-level form alone, which HW-DR-0128 extended (#2238).
13. The Context table of HW-DR-0092 states line numbers of [the AI integration part](../spec/ai-integration.md) for a point-in-time count (S2 of the 2026-11-26 pass).
14. The `governs` list of `docs/interfaces/headwater-check.md` names neither `engine/crates/check/src/scope_unmatched.rs` nor `engine/crates/graph/src/scope.rs`, though the page states the contract of `relation.scope.unmatched`. `docs/subsystems/checks-and-cache.md` governs both by pattern (S3 of the 2026-11-26 pass). HW-DR-0126, HW-DR-0128 and HW-DR-0117 each describe code they do not govern: the region anchors, the agent rule placement and `site_nav.rs` (#2102, #2238, #2137). `taxonomy-source/headwater-decision-records/` has no governing document (#2233).

**Decisions that wait on the owner, an adopter or a measurement.**

15. HW-DR-0120 is unaccepted, and no edge records that it displaces part of HW-DR-0018. Writing an `overrides` edge is the owner's call (#1721). HW-DR-0023 has two sentences that #1494 made false, and it is `warrant: accepted`. HW-DR-0119 is unaccepted (#2161).
16. The reopen condition of the filtered-export placeholder, "the first adopter serves a filtered export to agents that traverse the graph", has no tracker (#1436).
17. `site_generator.depends_on` in `.headwater/overlay.yml` is read by no rule against `commands` (#2105).
18. Slice 3 of #2102 waits on an adopter who asks for it: `explain` printing the line span of a region, and `headwater new --relates governs=path#region`. `explain` already prints `path#name`.
19. `headwater check --fix --change` re-verifies every touched entry of a document, and nothing can re-verify one entry alone (#2137).
20. The `agent_rules` aggregate budget measures bytes on disk, not what an agent loads on one edit. Whether it should measure the load of one edit is a question for the specification (#2198).

## Discharge

This record discharges when each item above is written or is ruled to stay as it is. The record then names the commit or the ruling for each one. An item that grows an outside reader becomes an issue, and this record then names that issue.
