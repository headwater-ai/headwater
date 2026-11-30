---
id: DEC-FIX-winner-five
status: current
relations:
  overrides:
    - {to: DEC-FIX-loser, scope: "the backup window"}
summary: a winner whose loser carries a bare back-link with no scope
---

# a winner whose loser carries a bare back-link with no scope

A value on one half and none on the other is a difference, so `relation.attribute.diverged` reports the bare back-link on the loser.
