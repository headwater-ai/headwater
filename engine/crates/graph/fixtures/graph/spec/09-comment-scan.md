---
id: SPEC-FIX-scanned
doc_type: design_spec
relations:
  shown_by:
    - graph/sites/cites.rs
    - graph/sites/silent.rs
---

# An anchor that binds through a comment at its target

The first target cites this document in a comment, so the edge binds. The
second target exists and cites nothing, so the edge is unbound for a reason
that no path resolver can give.
