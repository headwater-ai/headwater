---
paths:
  - 'tools/site/site-tokens.css'
  - 'tools/site/refresh-site-tokens.sh'
  - 'mkdocs/hooks/site_tokens.py'
  - 'mkdocs/overrides/css/headwater.css'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[50 — Where the visual register of the hand-built pages lives](../../docs/decisions/0050-q50-where-the-visual-register-of-the-hand-built-pages-lives.md) (`docs/decisions/0050-q50-where-the-visual-register-of-the-hand-built-pages-lives.md`) governs these files. The register, which is the tone, and the layout of every hand-built page are open. Three rules stay: no invented social proof, terminal output as text a reader can copy, and the shared design tokens. One file holds the color tokens and type stacks, and a script writes it into each hand-built page before the commit. The content policy of those pages admits no linked stylesheet. The generated half links the same file, because its own policy admits one.

Read that document before you edit these files.
