---
paths:
  - 'engine/crates/cli/src/survey.rs'
  - 'engine/crates/cli/src/survey/links.rs'
  - 'engine/crates/cli/src/survey/records.rs'
  - 'engine/crates/cli/src/survey/statements.rs'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[A repository with no setup gets its broken links from one verb that writes nothing](../../docs/decisions/0173-a-repository-with-no-setup-gets-its-broken-links-from-one-verb-that-writes-nothing.md) (`docs/decisions/0173-a-repository-with-no-setup-gets-its-broken-links-from-one-verb-that-writes-nothing.md`) governs these files. `headwater survey` reports the broken links of any git repository with no setup. It is its own verb and writes nothing. It reads every tracked Markdown file, leaves templates and test files out of its text, exits 0, and differs from `check` in one direction only. No person has accepted that document.

Read that document before you edit these files.
