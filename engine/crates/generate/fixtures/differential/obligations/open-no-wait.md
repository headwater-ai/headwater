---
id: OB-DIF-0001
status: current
status_since: 2026-03-02
summary: an open obligation that does not say what it waits on
---

# An open obligation with no wait

`obligation` owes `waiting_on` while `status` is `current`, and this document states none. The engine reports `facet.required.missing`, and the emitted schema fails the `then` of the conditional branch. The two sets must agree.
