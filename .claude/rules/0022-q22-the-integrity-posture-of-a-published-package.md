---
paths:
  - 'engine/crates/resolve/tests/publish.rs'
  - 'engine/crates/cli/tests/publish.rs'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[22 — The integrity posture of a published package](../../docs/decisions/0022-q22-the-integrity-posture-of-a-published-package.md) (`docs/decisions/0022-q22-the-integrity-posture-of-a-published-package.md`) governs these files. A package digest checks a fetched artifact against a pin that a person committed, and it is never a signature. The in-house SHA-256 is held against a second implementation rather than replaced by a dependency. No person has accepted that document.

Read that document before you edit these files.
