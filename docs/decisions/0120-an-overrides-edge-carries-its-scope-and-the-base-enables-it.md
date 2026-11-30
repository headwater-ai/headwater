---
id: HW-DR-0120
status: current
status_since: 2026-11-30
summary: "The base package declares `overrides`, and each edge carries a `scope` that the winner owns and the back-link on the loser repeats. The scope of an adjudication is that attribute and the prose."
last_verified: 2026-11-30
title: "120 — An overrides edge carries its scope, and the base enables it"
provenance:
  warrant: asserted
  drafted_by: claude-opus-5-5
relations:
  traces_to:
    - HW-DR-0018
---

# 120 — An overrides edge carries its scope, and the base enables it

## Context

[HW-DR-0018](0018-recording-adjudicated-disagreements.md) ruled that an adjudication is a decision document that carries `overrides` against the decision whose effect it displaces. The loser stays `current`, and only its effect goes. Two statements in that record do not match the package, and this record answers both. HW-DR-0018 stays as written.

**"Scope comes from the endpoints and the prose."** A reader who opens the loser sees the back-link and learns that the loser is overridden. The endpoints do not say which part. One decision can lose to several winners, each for a different part, and the endpoints of each edge are then the same document. Only the prose of each winner tells the parts apart, and a reader of the loser does not open each winner to find out.

**"The base enables five, and `overrides` is not one of them. An adopter … enables it by reference in one line."** That line does not resolve. The base package declares no `optional` block, so `$package.optional.overrides` names nothing. An adopter had to write the whole declaration in an overlay. No relation of this corpus resolved as `overrides`, so no adjudication could be recorded at all.

The owner agreed the shape in the discussion of #1541 on 2026-10-12, and #1721 records it.

## Decision

**The base package declares `overrides`, with the inverse `overridden_by`.** It is in the succession family, runs from a decision to a decision, requires both halves, and takes many targets. So one decision can carry several winners, and one adjudication can override several decisions. The relation sets no state on its target, because the loser stays `current`. The base now enables six relations, and the sixth is `overrides`. headwater/standard 5.4.0 is the release.

**Each edge carries a `scope` attribute, and the winner owns it.** The value is a short statement of the part of the loser that the winner displaces. The declaration is `scope: {type: string, owner: source}`, as `cue` on `traces_to` is. The winner is the document that states the ruling, so the winner is the source of the value.

**The back-link repeats the value of its source.** [The taxonomy model](../spec/taxonomy-model.md#instance-attributes-and-which-end-owns-each-one) gave a source-owned attribute on a symmetric relation one value per direction. It said nothing about a relation that declares an inverse. On such a relation, the value belongs to the document that writes the relation's own name, and the inverse half on the target repeats it. Two rules hold this:

- `relation.reciprocity.missing` writes the missing half with each source-owned attribute of the half that exists. So `headwater check --fix` writes `overridden_by` on the loser with the scope of its winner.
- `relation.attribute.diverged` reports a back-link whose source-owned value differs from the value of its source. The finding is on the back-link, at error severity, and `--fix` writes the value of the source onto it. The rule names no relation. It reads every relation that declares an inverse and a source-owned attribute and is not symmetric. A symmetric relation keeps one value per direction.

The scope of an adjudication is therefore the `scope` attribute on the edge, and the prose. The endpoints say which documents the ruling joins, and the attribute says which part of the loser it reaches.

## Consequences

A reader who opens an overridden decision sees each winner and the part that each one displaces. The ruling of HW-DR-0018 stands: the edge does not become a node. A scope is a string on the edge, and a string is the value space a facet already has.

A loser with two winners that displace the same part in different ways is a conflict between the two winners. It is recorded as `conflicts_with` between them, and `relation.pair.invalid` reports it. No new mechanism is necessary.

The obligation `OB-REL-14` and the control `CT-REL-14` bind the new rule. The control is advisory with promotion criteria, because the severity is already an error and the remedy is mechanical.

`relation.pair.invalid` goes quiet on a pair that an `overrides` edge settles, once a current winner overrides one end and links the other (owner, 2026-11-30, #1541). Any scope settles the pair, because the engine cannot compare a scope with a conflict. Two questions stay open. A decision can carry so many overrides that it should be superseded, and a finding for that needs a threshold that nobody has ruled on. `headwater new` writes a bare far half and takes no scope. So a scaffolded `overrides` edge has no scope until an author writes one on the winner, and `--fix` then copies it.

`headwater taxonomy diff` measures this release as a major. The one break is `relation.mention.undeclared`, which fails at the same locations before and after. 57 of its messages list `overrides` among the relations the taxonomy offers, where they listed it nowhere before. The package ships it as a minor, and the owner rules on the number before the tag.
