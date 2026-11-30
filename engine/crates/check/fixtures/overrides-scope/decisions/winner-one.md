---
id: DEC-FIX-winner-one
status: current
relations:
  overrides:
    - {to: DEC-FIX-loser, scope: "the storage choice"}
summary: a winner whose loser carries no back-link to it
---

# a winner whose loser carries no back-link to it

`relation.reciprocity.missing` reports this entry, and its patch writes the back-link with the scope.
