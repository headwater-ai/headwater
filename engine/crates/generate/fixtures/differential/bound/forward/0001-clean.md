---
id: PR-DIF-0001
status: current
status_since: 2026-03-06
summary: a proposal that states no fill, because its folder supplies it
---

# A proposal whose folder supplies its fill

`proposal` requires `fill`, and the folder `forward/` supplies it (HW-DR-0139). The engine accepts this document, so the schema must accept it too. Before #2398 the schema required `fill` here and rejected a document the engine accepts.
