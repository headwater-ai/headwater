---
id: HW-OBL-0106
title: "A shelf layout names a file at birth and no rule reads it"
status: current
status_since: 2026-08-14
waiting_on: ruling
last_verified: 2026-12-18
summary: "A shelf layout is read by the scaffolder and by nothing else, and a rule that read it would report every document that a person renamed or typed by hand."
provenance:
  warrant: accepted
  agency: mixed
  drafted_by: claude-opus-5
  activity: measure+draft
  accepted_by: j.baxter
  evidence_basis: evidenced
relations:
  traces_to:
    - HW-SPEC-authoring-and-lifecycle
    - HW-SPEC-taxonomy-model
---

# A shelf layout names a file at birth and no rule reads it

## Context

`shelves.<name>.layout` is the template that a file name on a shelf comes from. `headwater new` writes a name with it. Since [HW-DR-0178](../decisions/0178-a-shelf-layout-is-held-where-a-control-asks-and-the-slug-is-free-after-birth.md), the opt-in rule `shelf.layout.not_met` holds every part of a name but the slug, where a control names the rule. No rule compares the slug with the title.

Two shelves that number their files declared no layout. So the verb named a record after its title alone, and `headwater new obligation_record --title "A governs edge reaches the path it names and nothing under it"` wrote `docs/obligations/a-governs-edge-reaches-the-path-it-names-and-nothing-under-it.md`. That name sorts under `a` among siblings named `0001-` through `0105-`, and a person renamed both records of [#150](https://github.com/headwater-ai/headwater/issues/150) by hand.

Both shelves now declare `{seq:04d}-{slug}.md`. `{seq}` reads the sequence of the identifier that the run mints. The number in the file name and the number in `HW-OBL-0106` are therefore one value written twice. No facet holds a third copy.

## Obligation

The declaration fixes a slug at the moment of birth, and nothing holds the slug against the title after that. A file that a person renames to another slug answers to no rule, and neither does a slug that a person typed by hand. The number, a facet value and a literal part answer to `shelf.layout.not_met` where a control names it.

`taxonomy audit` takes the measurement, one row for each shelf that declares a layout. It renders each name again through the function that `headwater new` writes one with, and it reports how many files carry the name that comes back. A shelf that no declaration lets it measure is held apart from the count, and the row states where the absence lives. This record holds no figure, because a figure here is one that nothing re-derives.

Two causes hold the remaining shelves apart, and each one blocks a rule for a different reason.

The specification shelf was a third cause through headwater/standard 4.x, because its layout read the `sequence` facet. [HW-DR-0117](../decisions/0117-the-specification-series-names-a-part-by-its-slug-and-carries-no-sequence.md) lays it out as `{slug}.md` in 5.0.0, and the audit now measures it like every other shelf.

Every obligation record that disagrees carries a name truncated from its title, and no declaration states a width.

A decision title opens with the token `Q<n>`, and a file name that a person typed drops it. `Q4 — Relation storage` renders `0004-q4-relation-storage.md`, and the file is `0004-relation-storage.md`. The one decision that the scaffolder named keeps the token.

## Discharge

A rule that compares the slug with the title needs two declarations that this taxonomy does not carry. It needs a stated width for a slug, or the ruling that a name is never truncated. It needs a ruling on the second numbering vocabulary that a decision title carries.

The other answer is the ruling that the slug binds the scaffolder alone. [HW-DR-0178](../decisions/0178-a-shelf-layout-is-held-where-a-control-asks-and-the-slug-is-free-after-birth.md) takes that answer until a ruling states the two declarations, and a later change of the title is then a fact outside the declaration.

The verb takes the measurement under either answer. A rule of this shape reports every document that a person renamed or typed by hand, and it repairs none of them. [The check layer](../spec/check-layer.md#fixability) puts a rename below the fixability bar, since a rename breaks every inbound link that names the old path.
