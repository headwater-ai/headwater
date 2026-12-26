---
id: HW-DR-0178
status: current
status_since: 2026-12-18
summary: "An opt-in rule, `shelf.layout.not_met`, holds every part of a file name but the slug to the layout of its shelf. The slug is held to its alphabet only, and no rule compares it with the title, because the slug is free after birth."
last_verified: 2026-12-18
title: "178 — A shelf layout is held where a control asks, and the slug is free after birth"
provenance:
  warrant: asserted
  drafted_by: claude-opus-5-5
relations:
  traces_to:
    - HW-OBL-0106
    - HW-DR-0148
    - HW-DR-0142
    - HW-SPEC-authoring-and-lifecycle
    - HW-IFACE-headwater-check
  governs:
    - engine/crates/check/src/layout_held.rs
    - engine/crates/meta/src/layout.rs
---

# 178 — A shelf layout is held where a control asks, and the slug is free after birth

## Context

An adopter declared the shelf layout `acme-{seq:04d}-{slug}.md` and made three files by hand: `acme-12-short.md`, `acme-0093_Under_Score.md`, and `acme-0098-x.md`, which holds `ACME-DR-0097` (#2372, the adopter's R12). After `check --fix` wrote the claims, a strict run gave no finding and exited 0. Then `headwater new` wrote `acme-0098-a-file-that-new-wrote.md`, because the number 0097 was spent. Two files carried `0098`, and nothing reported it.

Before this record, only `headwater new` read a layout, and [authoring and lifecycle](../spec/authoring-and-lifecycle.md#templates-and-scaffolding) said that no rule read one. [HW-OBL-0106](../obligations/0106-a-shelf-layout-names-a-file-at-birth-and-no-rule-reads-it.md) gave the reason. A rule that renders the slug from the title has to choose a slug width and has to read the `Q<n>` token. Nobody ruled on either. That cost applies to the slug only. The number, the literal prefix, and a facet value need no such ruling.

On 2026-12-19 a measurement over this repository found 7 shelves with a numbered layout, which hold 494 documents. A rule that holds every part but the slug reports 0 of the 493 authored documents. A rule that also compares the slug with the title reports 211 of 494.

## Decision

1. **A layout is held only where a control asks.** The rule `shelf.layout.not_met` is opt-in under [HW-DR-0148](0148-an-engine-rule-can-run-only-where-a-control-names-it.md). It makes no instance where no control of the lock names it. Neither `headwater/standard` nor this repository names it.
2. **The rule holds every part of the name but the slug.** Each placeholder takes the value that `headwater new` gives it, from the same sources and in the same order. The first source is a facet that the document carries. The second is the folder of a facet that the shelf path binds. The third, for `{seq}`, is the sequence of the identifier, which the scheme of the document's kind reads. The layout pads the value as it pads it at birth.
3. **The slug is free after birth.** The rule holds the slug to the alphabet that `headwater new` writes and never compares it with the title. A title can change after birth, and that change is not a defect of the name.
4. **A finding is one warning for each file, with no fix.** Under [HW-DR-0142](0142-an-error-stands-on-a-mechanical-remedy-or-on-a-value-the-declaration-requires-or-admits.md), neither error ground holds. A rename breaks the inbound links, a wrong number has two repairs, and a file name is not a value that the document states. A control with `posture: blocking` makes the warning fail a strict run.
5. **A layout that holds `/` is compared on its last N segments**, where N is the number of segments in the layout. The folders above those N are the shelf's to judge. `taxonomy audit` compares the same tail.
6. **Three shelves make no instance.** The first is a shelf with no layout. The second is a layout whose only parts are the slug and an extension, such as `{slug}.md`. The third is a shelf whose path ends in a literal file name. A placeholder with no value is held to its shape only, because `identifier.pattern.not_met` and `facet.required.missing` own a missing value.

A control that turns the rule on discharges OB-PLACE-1 of `headwater/standard`: a document does not restate in metadata what its placement already states. A name and an identifier that carry two numbers are that restatement, and the two disagree.

## Consequences

The adopter's three files give one warning each, and a file that `headwater new` wrote gives none, also after its title changes. [HW-DR-0057](0057-a-shelf-layout-is-the-second-half-of-what-the-identifier-claim-store-covers.md) already makes a layout a reason for a claim. This rule adds the reading of the name that the claim store does not do.

The scanner, the renderer, the padding, and the slug alphabet of a layout are in `headwater-meta`, below `headwater-scaffold`. So the check reads the one scanner that `headwater new` writes with.

HW-OBL-0106 stays open, and it now names only the slug-against-title comparison. Each choice above can be reversed, and each one has a condition that reopens it:

- **The slug is shape-checked only.** Reopen this when HW-OBL-0106 gets a ruling that states a slug width and the `Q<n>` token, or when an adopter asks for the title comparison. The measured cost here is 211 of 494 findings.
- **One warning and no error.** Reopen this when `check --fix` gains a rename that repairs the inbound links. #2383 does so only for a folder move that the claim store proves.
- **Off by default.** Reopen this when `headwater/standard` wants the rule on for its own numbered shelves. That is a control in the package and a move of the lock.
- **A `/` layout compares its last N segments.** Reopen this when a shelf needs the folders above the layout held as well.
