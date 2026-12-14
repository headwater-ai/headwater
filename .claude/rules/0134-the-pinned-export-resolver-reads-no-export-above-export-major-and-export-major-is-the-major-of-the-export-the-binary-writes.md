---
paths:
  - 'engine/crates/import/src/harvest.rs'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[134 — The pinned-export resolver reads no export above EXPORT_MAJOR, and EXPORT_MAJOR is the major of the export the binary writes](../../docs/decisions/0134-the-pinned-export-resolver-reads-no-export-above-export-major-and-export-major-is-the-major-of-the-export-the-binary-writes.md) (`docs/decisions/0134-the-pinned-export-resolver-reads-no-export-above-export-major-and-export-major-is-the-major-of-the-export-the-binary-writes.md`) governs these files. The pinned-export resolver reads no export whose major version is above `EXPORT_MAJOR`, so its pin is unread and nothing binds through it. `EXPORT_MAJOR` is a copy of the major of `headwater_generate::export::VERSION`, because `headwater-import` cannot name that crate, and one test holds the two equal. No person has accepted that document.

Read that document before you edit these files.
