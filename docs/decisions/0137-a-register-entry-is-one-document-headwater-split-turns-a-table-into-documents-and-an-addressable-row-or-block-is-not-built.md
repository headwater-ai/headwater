---
id: HW-DR-0137
status: current
status_since: 2026-12-07
summary: "Each entry of a register is one document, and `headwater split` turns a register table or a file of headed sections into one document per entry. A row or a block inside a document does not get an identifier of its own. The owner ruled it on 2026-12-05, to revisit only when an adopter shows a table that cannot be split."
last_verified: 2026-12-07
title: "137 — A register entry is one document, headwater split turns a table into documents, and an addressable row or block is not built"
provenance:
  warrant: asserted
  agency: agent
  drafted_by: claude-opus-5-5
  activity: draft
  evidence_basis: evidenced
relations:
  governs:
    - engine/crates/cli/src/split.rs
    - engine/crates/scaffold/src/split.rs
  traces_to:
    - HW-SPEC-conceptual-model
    - HW-IFACE-headwater-split
---

# 137 — A register entry is one document, headwater split turns a table into documents, and an addressable row or block is not built

## Context

Many teams keep their decisions or requirements as rows of one table, or as headed sections of one long document. Two outside adoption trials that the owner reviewed in November 2026 had such registers. One trial had about 1,900 rows, and the other had 523 headed blocks. Headwater reads whole files, so it did not see those entries.

[The conceptual model](../spec/conceptual-model.md) says that a relation endpoint is always a declared kind or a declared anchor kind. Identifiers, lifecycle and edges attach to documents. The engine already composes small documents into one page: a `shelf_sections` projection writes one section for each document ([#127](https://github.com/headwater-ai/headwater/issues/127), [#909](https://github.com/headwater-ai/headwater/issues/909)). One trial split 461 rows into documents that way.

[#2027](https://github.com/headwater-ai/headwater/issues/2027) put two options to the owner:

- **Option A.** One entity is one file, and an import tool splits a register into documents.
- **Option B.** A block inside a document gets its own identifier. That is a change to the conceptual model.

## Decision

**Each entry of a register is one document, and a tool splits a register into documents.** The owner chose option A on 2026-12-05, at about 21:10 UTC+10, in the words "Splitter, revisit later". The ruling is a [comment on #2027](https://github.com/headwater-ai/headwater/issues/2027#issuecomment-7437047609).

**An addressable row or block is not built.** A row or a headed block inside a document does not get its own identifier, lifecycle or edges.

The reasons are in the issue. Option A keeps the conceptual model as it is, and the engine already builds a register page from small documents. One trial already split 461 rows this way. Option B would change the conceptual model, because it adds an endpoint that is neither a document nor an anchor.

[#2281](https://github.com/headwater-ai/headwater/issues/2281) was the build issue for the tool. PR [#2285](https://github.com/headwater-ai/headwater/pull/2285) (`39da1dd19`, 2026-12-05) shipped [headwater split](../interfaces/headwater-split.md). It reads a pipe table, with one entry in each row, or headed sections, with one entry under each heading at one level. It writes one document per entry and keeps each identifier that the scheme of the kind admits.

## Consequences

An adopter with a register runs `headwater split` once and then works with one document per entry. A register page that the adopter wants to keep is a projection of those documents.

A `headwater split` refusal names the file and the line that it cannot split. An adopter can quote that line on #2027 as the evidence that reopens this record.

No obligation record tracks the reopen condition. The condition waits on an event outside this repository, and no build work is owed until it occurs. So the condition is in this record, where the next reader of the question meets it.

**What reopens this record.** An adopter shows a register that `headwater split` cannot turn into documents. The reason must be one that a change to the splitter cannot remove.
