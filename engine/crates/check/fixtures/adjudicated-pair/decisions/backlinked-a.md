---
id: DEC-FIX-backlinked-a
status: current
relations:
  conflicts_with:
    - DEC-FIX-backlinked-b
  prevailed_by:
    - DEC-FIX-backlinked-winner
summary: one side of a conflict that writes only the inverse half of its settlement
---

# backlinked-a

Declares `conflicts_with` at `DEC-FIX-backlinked-b`, and `prevailed_by` at `DEC-FIX-backlinked-winner`, which writes no `prevails_over` back.
