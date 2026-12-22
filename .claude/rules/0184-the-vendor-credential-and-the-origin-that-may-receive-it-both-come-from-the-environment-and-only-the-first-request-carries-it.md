---
paths:
  - 'engine/crates/fetch/src/credential.rs'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[184 — The vendor credential and the origin that may receive it both come from the environment, and only the first request carries it](../../docs/decisions/0184-the-vendor-credential-and-the-origin-that-may-receive-it-both-come-from-the-environment-and-only-the-first-request-carries-it.md) (`docs/decisions/0184-the-vendor-credential-and-the-origin-that-may-receive-it-both-come-from-the-environment-and-only-the-first-request-carries-it.md`) governs these files. `taxonomy vendor` sends an `Authorization` value from one environment variable to the one origin that a second variable names. The declaration names neither, because a pull request edits it. No redirected request carries the value, and no output prints it. No person has accepted that document.

Read that document before you edit these files.
