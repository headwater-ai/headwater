---
paths:
  - 'engine/crates/check/src/freshness.rs'
  - 'engine/crates/check/src/context.rs'
"headwater:generated": "agent_rules. `headwater generate` writes this file, and `headwater generate --check` holds it. Edit the corpus, not this file."
---

[161 — A check takes the date from the run, and time alone fails a strict run only where the team asked](../../docs/decisions/0161-a-check-takes-the-date-from-the-run-and-time-alone-fails-a-strict-run-only-where-the-team-asked.md) (`docs/decisions/0161-a-check-takes-the-date-from-the-run-and-time-alone-fails-a-strict-run-only-where-the-team-asked.md`) governs these files. Each check takes one UTC day from the run, and a rule that reads the day has it in its cache key. A rule that reads a window is off until a team asks. Time alone fails a strict run only where a team wrote an expiry, an error severity or a blocking posture. No person has accepted that document.

Read that document before you edit these files.
