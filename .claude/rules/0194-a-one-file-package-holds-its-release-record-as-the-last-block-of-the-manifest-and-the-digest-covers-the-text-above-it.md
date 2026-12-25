---
paths:
  - 'engine/crates/resolve/src/one_file.rs'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[A one-file package holds its release record as the last block of the manifest, and the digest covers the text above it](../../docs/decisions/0194-a-one-file-package-holds-its-release-record-as-the-last-block-of-the-manifest-and-the-digest-covers-the-text-above-it.md) (`docs/decisions/0194-a-one-file-package-holds-its-release-record-as-the-last-block-of-the-manifest-and-the-digest-covers-the-text-above-it.md`) governs these files. A package can be one `package.yml` that ends in a `release:` block. The member digest of the manifest is over the text above that block, and the reader refuses a block that differs by one byte from its own rendering. No person has accepted that document.

Read that document before you edit these files.
