---
paths:
  - '.github/workflows/release.yml'
  - 'tools/site/fetch-apt.sh'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[94 — The APT repository is served from headwater.tools and signed by a subkey the owner's offline key certifies](../../docs/decisions/0094-the-apt-repository-is-served-from-headwater-tools-and-signed-by-a-subkey-the-owner-s-offline-key-certifies.md) (`docs/decisions/0094-the-apt-repository-is-served-from-headwater-tools-and-signed-by-a-subkey-the-owner-s-offline-key-certifies.md`) governs these files. Headwater ships one amd64 Debian package, taxonomy-free, through an APT repository on headwater.tools whose metadata a CI-held signing subkey signs No person has accepted that document.

Read that document before you edit these files.
