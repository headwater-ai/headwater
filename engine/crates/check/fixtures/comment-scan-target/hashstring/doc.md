---
id: HW-VER-0006
status: current
status_since: 2026-01-05
summary: governs a Python file that holds this identifier only inside a string
relations:
  governs:
    - comment-scan-target-src/hashstring/sample.py
---

# Governs a citation that is only inside a string

`sample.py` holds `HW-VER-0006` only inside a string literal that opens with `#`, and a string is not a comment.
