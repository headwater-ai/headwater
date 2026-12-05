---
id: GV-SWP-0001
status: current
status_since: 2026-12-01
summary: the cache keeps one entry for each path, and its stamp records a reading of an older file
relations:
  governs:
    - to: src/cache.txt
      verified_revision: "sha256:0"
    - src/walk.txt
  traces_to:
    - src/traced.txt
---

# The cache

The cache keeps one entry for each path. The recorded `verified_revision` of `src/cache.txt` is not the digest of that file, so the edge is suspect.
