---
id: HW-OBL-0274
status: discharged
status_since: 2026-11-29
summary: "An asserted document requires `drafted_by` and `activity`, and no rule reads that row, because `headwater new` does not know who drafted the document it writes."
last_verified: 2026-11-29
title: "The asserted row requires drafted_by and activity, and the scaffolder knows neither"
waiting_on: ruling
provenance:
  warrant: asserted
  agency: agent
  drafted_by: claude-opus-5
  activity: measure+draft
  evidence_basis: evidenced
relations:
  traces_to:
    - HW-SPEC-authoring-and-lifecycle
    - engine/crates/scaffold/src/write.rs
---

# The asserted row requires drafted_by and activity, and the scaffolder knows neither

## Context

[Authoring and lifecycle](../spec/authoring-and-lifecycle.md#the-warrant-and-what-each-value-requires) states what each warrant requires. The `asserted` row requires `drafted_by`, `activity`, and the sources that produced the content. Since [HW-OBL-0030](0030-the-provenance-block-belongs-to-the-engine-and-nothing-states.md) was discharged, `provenance.shape.invalid` reads the shape of the block: which members it has, and the kind of each value. It does not read whether a member is present. No other rule reads the Requires column of the `asserted` row.

`headwater new` writes `warrant: asserted` and no other member of the block, because nobody has accepted the new document ([#1409](https://github.com/headwater-ai/headwater/issues/1409)). The verb does not know who ran it, and the comment in `engine/crates/scaffold/src/write.rs` says so. The same verb runs for a person and for an agent, so it does not know `agency` either. It knows `activity: scaffold`, but that value goes stale as soon as an author writes the body.

## Obligation

On `origin/main` at `66dca0279`, 172 of the 435 documents at `warrant: asserted` carry neither `drafted_by` nor `activity`. Every document that `headwater new` writes is one more. A rule that read the Requires column would report each of them on its first day. It would also report every scaffolded document after that. So the row is stated and not read. An adopter who runs `headwater new` gets a document that the specification calls incomplete, and no check reports it.

The question for the owner: where does `drafted_by` come from for a scaffolded document? Three answers are open. The verb takes a `--drafted-by` option. The verb reads the git identity of the caller. Or the scaffolder writes nothing, and the Requires column of the `asserted` row changes. Whether the column becomes a rule follows from the answer.

## Discharge

This record is discharged when two things are true. The owner has ruled on the source of `drafted_by`. And either a rule reads the Requires column of the `asserted` row, or the row states only what the scaffolder can write. Until then, `provenance.shape.invalid` reads a misspelled or misshaped member, and it reads nothing about an absent one.

**The owner ruled on 2026-11-29, and this record is discharged against [HW-DR-0118](../decisions/0118-headwater-new-records-drafted-by-from-an-override-or-the-git-identity-and-the-asserted-row-recommends-it.md).** `headwater new` writes `drafted_by` from `--drafted-by` when the caller gives one. Otherwise, when the root is inside a git work tree, it writes the name that `git config user.name` prints. Outside a work tree, or with no name set, it writes nothing. [Authoring and lifecycle](../spec/authoring-and-lifecycle.md#the-warrant-and-what-each-value-requires) now recommends `drafted_by` and `activity` for `asserted` and does not require them. So the row states only what the scaffolder can write, which is the second branch of the clause above. No rule reads the recommended members. The 172 documents that carry no `drafted_by` stay as they are.
