---
id: OB-DIF-0002
status: superseded
status_since: 2026-03-02
summary: a closed obligation that states no wait, because it waits on nothing
---

# A closed obligation with no wait

`status` is `superseded`, so the condition on `waiting_on` does not hold. Neither the engine nor the emitted schema reports it. A schema that left `waiting_on` in the unconditional `required` array would report it, and the engine would not.
