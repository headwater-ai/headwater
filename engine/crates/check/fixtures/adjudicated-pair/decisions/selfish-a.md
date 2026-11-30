---
id: DEC-FIX-selfish-a
status: current
relations:
  conflicts_with:
    - DEC-FIX-selfish-b
  prevails_over:
    - DEC-FIX-selfish-a
summary: one side of a conflict that declares it prevails over itself
---

# selfish-a

Declares `conflicts_with` at `DEC-FIX-selfish-b`, and `prevails_over` at itself, which settles nothing.
