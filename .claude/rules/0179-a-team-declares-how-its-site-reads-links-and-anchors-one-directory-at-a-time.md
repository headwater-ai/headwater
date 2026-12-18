---
paths:
  - 'engine/crates/graph/src/links.rs'
  - 'engine/crates/resolve/src/sites.rs'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[A team declares how its site reads links and anchors, one directory at a time](../../docs/decisions/0179-a-team-declares-how-its-site-reads-links-and-anchors-one-directory-at-a-time.md) (`docs/decisions/0179-a-team-declares-how-its-site-reads-links-and-anchors-one-directory-at-a-time.md`) governs these files. corpus.sites declares how one directory reads a link: the root of a leading slash, the page extension the builder adds and the anchor rule (github or vitepress). With no sites key every reading is the reading before it, so a VitePress tree passes with no link rewritten and no other tree moves. No person has accepted that document.

Read that document before you edit these files.
