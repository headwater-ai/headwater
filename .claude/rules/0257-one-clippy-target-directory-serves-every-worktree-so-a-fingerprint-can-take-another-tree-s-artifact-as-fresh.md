---
paths:
  - 'tools/engine/clippy.sh'
  - 'tools/engine/clippy-fixtures.sh'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[One clippy target directory serves every worktree, so a fingerprint can take another tree's artifact as fresh](../../docs/process/obligations/0257-one-clippy-target-directory-serves-every-worktree-so-a-fingerprint-can-take-another-tree-s-artifact-as-fresh.md) (`docs/process/obligations/0257-one-clippy-target-directory-serves-every-worktree-so-a-fingerprint-can-take-another-tree-s-artifact-as-fresh.md`) governs these files. tools/engine/clippy.sh keeps one target directory for every worktree. This gave a false red on 2026-11-24, and the same trap can give a false green. No person has accepted that document.

Read that document before you edit these files.
