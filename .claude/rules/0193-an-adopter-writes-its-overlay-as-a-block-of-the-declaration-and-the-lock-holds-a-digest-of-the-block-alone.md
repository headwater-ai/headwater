---
paths:
  - 'engine/crates/resolve/src/declared_overlay.rs'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[An adopter writes its overlay as a block of the declaration, and the lock holds a digest of the block alone](../../docs/decisions/0193-an-adopter-writes-its-overlay-as-a-block-of-the-declaration-and-the-lock-holds-a-digest-of-the-block-alone.md) (`docs/decisions/0193-an-adopter-writes-its-overlay-as-a-block-of-the-declaration-and-the-lock-holds-a-digest-of-the-block-alone.md`) governs these files. `taxonomy.overlay` takes a path or a mapping of overlay operations. The lock lists the mapping under `.headwater/taxonomy.yml`, with a digest of the block and not of the file. No person has accepted that document.

Read that document before you edit these files.
