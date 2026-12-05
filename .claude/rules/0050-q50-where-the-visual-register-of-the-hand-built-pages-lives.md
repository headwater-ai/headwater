---
paths:
  - 'tools/site/site-tokens.css'
  - 'tools/site/refresh-site-tokens.sh'
  - 'mkdocs/hooks/site_tokens.py'
  - 'mkdocs/overrides/css/headwater.css'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[50 — Where the visual register of the hand-built pages lives](../../docs/decisions/0050-q50-where-the-visual-register-of-the-hand-built-pages-lives.md) (`docs/decisions/0050-q50-where-the-visual-register-of-the-hand-built-pages-lives.md`) governs these files. The hand-built pages read as a specification rather than as a product page, and one file holds the color tokens and type stacks that carry it. A script writes that file into each hand-built page before the commit, because the content policy of those pages admits no linked stylesheet, and the generated half links the same file because its own policy admits one. No person has accepted that document.

Read that document before you edit these files.
