---
id: GV-SWP-0001
status: current
status_since: 2026-12-01
summary: one document declares one target twice, first with no stamp and then with a stale one
relations:
  governs:
    - src/twice.txt
    - to: src/twice.txt
      verified_revision: "sha256:0"
---

# Twice

The first entry records no revision and the second records a stale one. The pair is one pair, and it is suspect, because one of its two edges is.
