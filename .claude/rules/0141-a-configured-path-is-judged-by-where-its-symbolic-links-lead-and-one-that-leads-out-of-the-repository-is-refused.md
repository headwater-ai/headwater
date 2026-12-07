---
paths:
  - 'engine/crates/resolve/src/containment.rs'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[141 — A configured path is judged by where its symbolic links lead, and one that leads out of the repository is refused](../../docs/decisions/0141-a-configured-path-is-judged-by-where-its-symbolic-links-lead-and-one-that-leads-out-of-the-repository-is-refused.md) (`docs/decisions/0141-a-configured-path-is-judged-by-where-its-symbolic-links-lead-and-one-that-leads-out-of-the-repository-is-refused.md`) governs these files. The readers follow every symbolic link on the literal part of a corpus root, a shelf path or a projection output. They refuse a path that leads out of the repository through a link. A dangling link is judged by its text, and a loop is refused. The owner ruled it on 2026-12-07. No person has accepted that document.

Read that document before you edit these files.
