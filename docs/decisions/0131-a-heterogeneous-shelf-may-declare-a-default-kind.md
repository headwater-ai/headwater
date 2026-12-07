---
id: HW-DR-0131
status: current
status_since: 2026-12-06
summary: "A heterogeneous shelf may name a `default_kind`, the kind of a document that states no discriminator. So only the exception pages state a kind, and a stated value still chooses among the shelf's `kinds`."
last_verified: 2026-12-06
title: "131 — A heterogeneous shelf may declare a default kind"
provenance:
  warrant: asserted
  drafted_by: claude-opus-5-5
relations:
  traces_to:
    - HW-OBL-0059
    - HW-OBL-0119
  governs:
    - engine/crates/census/src/shelves.rs
    - engine/crates/census/src/resolve.rs
    - engine/crates/meta/meta-schema.yml
---

# 131 — A heterogeneous shelf may declare a default kind

## Context

[#2104](https://github.com/headwater-ai/headwater/issues/2104) reported that a section contract binds every document of a shelf. An adopter kept one index page among pages of one main kind. The index page does not have the sections of the main kind, so seven `section.required.missing` findings went into adoption debt for this reason alone.

The issue said that a shelf admits one kind. That is true of a homogeneous shelf only. A heterogeneous shelf already admits several kinds, and each document states its kind in the discriminator facet. This repository uses the form: the `spec_series` shelf admits a design part and two registers, and the `reviews` shelf admits a prompt and a record.

The gap was the cost. On a heterogeneous shelf each document must state the discriminator, or kind resolution stops at step 3 and the document gets no kind. So one index page among 40 notes costs 40 discriminator lines, not one. In this repository, 20 of the 24 discriminator lines on heterogeneous shelves state the main kind of their shelf. That is 13 of 16 under `docs/spec/` and 7 of 8 under `docs/reviews/`.

The issue offered two outcomes. One made a section optional or conditional. The other let a document declare its kind. The owner ruled on #2104 on 2026-12-06: take the kind declared per document.

## Decision

**A heterogeneous shelf may name a `default_kind`.** A document on the shelf that states no discriminator takes that kind. The meta-schema moves from 0.14.0 to 0.15.0, and the member is optional.

    shelves.notes:
      path: docs/notes/**
      homogeneous: false
      discriminator: note_type
      kinds: [note, notes_index]
      default_kind: note

**The default applies only when the facet is absent.** A stated value still chooses among the shelf's `kinds`. A value that the shelf does not admit is still `shelf.discriminator.unresolved`, and a value that is not one word still stops resolution. So the default never stands in for a wrong kind.

**The default is one of the shelf's `kinds`, and it is never abstract.** The shelf reader refuses a default outside the list, a default that names an abstract kind, and a default on a homogeneous shelf. The resolver refuses a default that names no declared kind, at the address `shelves.<name>.default_kind`.

`headwater explain` prints the step: "`notes` is heterogeneous and the document states no `note_type`, so the shelf's default kind `note` applies". The census places a file with no front matter on such a shelf as the default kind. It places a file on a homogeneous shelf in the same way.

**The alternative not taken is an `admits` list on a homogeneous shelf.** A shelf would name one kind and also admit others, which a document then states. That changes what `homogeneous` means, and it changes `shelf.placement_is_primary`, which forbids the discriminator on a homogeneous shelf. The default gives the adopter the same result and changes no rule. Revisit this choice if an adopter needs the discriminator on a shelf that also needs `placement_is_primary`.

**The other outcome not taken is an optional or a conditional section.** The owner chose the kind declared per document. Revisit that choice if a document of the main kind must still lack one of its sections. A second kind is then the wrong remedy.

## Consequences

A shelf of one main kind and a few exception pages states the discriminator on the exception pages only. A page of the main kind that states nothing keeps the whole contract of the main kind. The decisive fixture is `engine/crates/cli/tests/default_kind.rs`. In it, an index page that states its kind passes with no finding. A plain page that states nothing fails on the section of the default kind.

The risk that an author states a cheaper kind does not change. `taxonomy audit` counts a defaulted document as the kind that it resolves to, so its discriminator distribution needs no change. [HW-OBL-0119](../obligations/0119-an-audit-reading-carries-no-declared-bar-so-a-distribution-cannot-become-a-finding.md) still holds that the distribution has no declared bar.

Kind resolution step 4 still has no syntax, and this record does not give it one. [HW-OBL-0059](../obligations/0059-kind-resolution-declares-a-fourth-step-that-no-syntax-supports.md) stays open.

The JSON Schema export binds each heterogeneous shelf to the root schema and selects a kind by the discriminator value alone. It does not state a default, so the exported schema does not check a document that takes the default kind.

This repository's `spec_series` and `reviews` shelves do not move to a default in this change. That move edits the design-spec bundle and moves the lock, and it is a separate change.
