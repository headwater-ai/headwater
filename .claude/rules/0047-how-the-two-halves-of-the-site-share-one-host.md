---
paths:
  - 'tools/site/assemble-site.sh'
  - 'tools/site/cloudflare-build.sh'
  - '/wrangler.jsonc'
  - 'site/_headers'
  - 'site/_redirects'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[47 — How the two halves of the site share one host](../../docs/decisions/0047-how-the-two-halves-of-the-site-share-one-host.md) (`docs/decisions/0047-how-the-two-halves-of-the-site-share-one-host.md`) governs these files. One directory holds both halves of the site, composed by `tools/site/assemble-site.sh` with the hand-built half last. The Cloudflare Workers Builds build command runs that script, which puts a build on the deploy path for the first time. No person has accepted that document.

Read that document before you edit these files.
