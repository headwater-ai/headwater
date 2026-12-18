---
id: SRT-FIX-governing
relations:
  governs:
    - to: "./{root}/code/**"
---

# The document that a change narrowed

It governs every file under `{root}/code/`, written with a leading `./`. `{root}` is then not the first segment, so the target is refused.
