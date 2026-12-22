---
paths:
  - 'engine/crates/resolve/src/descriptor.rs'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[A repository may state that its corpus descriptor is not committed](../../docs/decisions/0186-a-repository-may-state-that-its-corpus-descriptor-is-not-committed.md) (`docs/decisions/0186-a-repository-may-state-that-its-corpus-descriptor-is-not-committed.md`) governs these files. `descriptor: {committed: false}` in `.headwater/taxonomy.yml` states that a repository does not commit `.headwater/corpus.json`. `generate` still writes the file. `generate --check` passes where the file is absent or not current, and no gate compares the emitter set. The default does not change. No person has accepted that document.

Read that document before you edit these files.
