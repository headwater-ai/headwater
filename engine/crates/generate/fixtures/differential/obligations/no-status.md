---
id: OB-DIF-0003
status_since: 2026-03-02
summary: an obligation that states neither its status nor its wait
---

# An obligation with no status

The condition on `waiting_on` reads `status`, and this document states none, so the condition does not hold. The engine reports the missing `status` alone. The schema's `if` requires `status` to be present, so it reports the same one finding. A schema whose `if` named only the value would match a document with no `status` at all, and it would report `waiting_on` as well.
