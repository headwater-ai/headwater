---
paths:
  - 'tools/taxonomy/drive_n8n.py'
  - 'tools/taxonomy/n8n-fixtures.sh'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[The n8n fixture figures are held against a real run and written by HEADWATER_BLESS, never typed](../../docs/process/decisions/0028-the-n8n-fixture-figures-are-held-against-a-real-run-and-written-by-headwater-bless-never-typed.md) (`docs/process/decisions/0028-the-n8n-fixture-figures-are-held-against-a-real-run-and-written-by-headwater-bless-never-typed.md`) governs these files. Each figure that the n8n fixture READMEs and the n8n evaluation state is held against a real run of the engine in CI. `HEADWATER_BLESS=1` writes the figures from that run, so nobody types one by hand. The bless refuses to run under `CI`, because a write there would hide the mismatch that the job exists to catch. No person has accepted that document.

Read that document before you edit these files.
