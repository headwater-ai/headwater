---
paths:
  - 'tools/site/release-index.py'
  - 'tools/site/release-index-fixtures.sh'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[A second verb may read a location, and the release index is the one thing it reads](../../docs/decisions/0187-a-second-verb-may-read-a-location-and-the-release-index-is-the-one-thing-it-reads.md) (`docs/decisions/0187-a-second-verb-may-read-a-location-and-the-release-index-is-the-one-thing-it-reads.md`) governs these files. `headwater releases` may read the release index from an `https://` location, through `headwater-fetch` and with no credential. The index names what the bytes must be and proves nothing about them, so the verb that fetches the bytes still checks them. No person has accepted that document.

Read that document before you edit these files.
