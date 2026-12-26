---
paths:
  - 'engine/crates/check/src/entry_unread.rs'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[168 — An entry the census could not read is an error, and an exclusion wins over what the walk found](../../docs/decisions/0168-an-entry-the-census-could-not-read-is-an-error-on-the-second-ground-and-an-exclusion-wins-over-what-the-walk-found.md) (`docs/decisions/0168-an-entry-the-census-could-not-read-is-an-error-on-the-second-ground-and-an-exclusion-wins-over-what-the-walk-found.md`) governs these files. An entry under the corpus root that the census could not read and no exclusion names fails `check --strict` as `census.entry.unread`. The rule is on for every corpus, on the second ground of HW-DR-0142. An exclusion wins over what the walk found, and a link to a file inside the repository is spared. No person has accepted that document.

Read that document before you edit these files.
