---
paths:
  - 'engine/crates/check/src/spare.rs'
  - 'engine/crates/check/src/register.rs'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[133 — spares is a member of the control, and indentation is content unless the adopter names the file](../../docs/decisions/0133-spares-is-a-member-of-the-control-and-indentation-is-content-unless-the-adopter-names-the-file.md) (`docs/decisions/0133-spares-is-a-member-of-the-control-and-indentation-is-content-unless-the-adopter-names-the-file.md`) governs these files. A blocking control, and not its check, declares `spares`, the findings that its gate leaves out. The classes are `white_space`, `existing` and `leading_white_space`. Indentation is content unless the adopter names the file, because indentation is syntax in some languages. No person has accepted that document.

Read that document before you edit these files.
