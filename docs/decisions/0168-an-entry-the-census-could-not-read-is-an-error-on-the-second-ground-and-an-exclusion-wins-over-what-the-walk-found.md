---
id: HW-DR-0168
status: current
status_since: 2026-12-15
summary: "An entry under the corpus root that the census could not read and no exclusion names fails `check --strict` as `census.entry.unread`. The rule is on for every corpus, on the second ground of HW-DR-0142. An exclusion wins over what the walk found, and a link to a file inside the repository is spared."
last_verified: 2026-12-15
title: "168 — An entry the census could not read is an error, and an exclusion wins over what the walk found"
provenance:
  warrant: asserted
  drafted_by: claude-opus-5-5
relations:
  constrains:
    - HW-DR-0142
  traces_to:
    - HW-SPEC-check-layer
    - HW-IFACE-headwater-check
    - HW-DR-0148
    - HW-OBL-0129
  governs:
    - engine/crates/check/src/entry_unread.rs
---

# 168 — An entry the census could not read is an error, and an exclusion wins over what the walk found

## Context

The census gives each entry under the corpus root one row. Two of its outcomes say that the engine did not read the entry. An `unreadable` row is a file whose front matter does not load, whose bytes are not text, or that does not open. An `unwalkable` row is a symlink, a named pipe, a socket or a device. It is also an unreadable directory, a name that is not UTF-8, or a corpus root that is not a directory.

Before this record, each such row was a census row and no finding. So `check --strict` exited 0 over a corpus whose documents nobody had read (#1737). An adopter measured it on four malformed files on a homogeneous shelf (the adopter's R23). On 2026-12-14, a scratch corpus of 14 entries gave 5 `unreadable` rows and 8 `unwalkable` rows. No finding named any of them.

The same measurement found three more facts:

- `corpus.exclude` did not exempt a symlink or a pipe. The census tested the walk's outcome before the exclusion, so an excluded link stayed `unwalkable`.
- Every symlink was `unwalkable`, a live link to a file in the repository too.
- A missing corpus root was an `unwalkable` row, and a strict run passed over it.

The owner ruled on 2026-12-14 that one rule covers both outcomes, and that the finding names the file and the reason. The parent of the run ruled three more points on the same day. A live link that stays in the repository is spared. A missing corpus root fails. `corpus.exclude` is tested before the outcome of the walk.

## Decision

**One engine rule, `census.entry.unread`, reports each such row as an error, and it is on for every corpus.** It is not one of the opt-in rules of [HW-DR-0148](0148-an-engine-rule-can-run-only-where-a-control-names-it.md). It reads every `unreadable` row and every `unwalkable` row but one. It reads a row on a shelf and off one, and it matches on the census outcome and never on a file extension. It reads no file with no front matter, because that is an ordinary corpus state.

**The rule stands on the second ground of [HW-DR-0142](0142-an-error-stands-on-a-mechanical-remedy-or-on-a-value-the-declaration-requires-or-admits.md).** The second ground of HW-DR-0142 covers what a declaration covers, and not only a document. The corpus declaration is a declaration. `corpus.root` requires the engine to read each entry under the root, and `corpus.exclude` admits an unread entry that it names, with a reason. An entry that is not read and that no exclusion names is an entry that the declaration does not admit. So it is an error on the second ground. A header that does not load is the same error. Its document gives none of the values that its declaration requires, and nobody can read them.

This adds no third ground. The engine already applied the second ground to things that are not documents. The table of grounds in `engine/crates/check/tests/editions.rs` lists `adoption.task.expired`, which reads a lock entry. It also lists `corpus.search.unread`, `harvest.pin.unread` and `import.pin.unread`, which read declared paths. The sentence in HW-DR-0142 was narrower than its own table. HW-DR-0142 stays in force, and this record constrains it.

**`corpus.exclude` wins over what the walk found, where a pattern can match the path.** An excluded symlink, pipe, socket or device is `excluded`. An exclusion of the entries under a directory also names a directory that the walk could not read, because `**` matches zero segments. An exclusion never names a missing corpus root, because the remedy is the declaration that names the root. A name that is not UTF-8 matches no pattern, so no exclusion can name it.

**A link to a regular file or a directory inside the repository is spared.** The file at its end is in the repository under its own path, and the census reads it there. A link that leads out of the repository is an error. No clone carries the file at its end, so the verdict would otherwise change from host to host. The walk decides where each link leads, once, so no rule reads the disk again.

## Consequences

- A tree that held such an entry passed `check --strict` before and fails it now. There are two exits. Name an entry that is not a document under `corpus.exclude`, with a reason. Or record the findings as debt with `headwater infer --write --owner <name>`. A suppression directive is no exit, because the engine reads none from a file that it cannot parse.
- `headwater/standard` 5.11.0 adds the control `CT-COV-6`, which names the rule and discharges `OB-COV-1`. It is advisory with promotion criteria. The rule reports an error whatever the posture, so a corpus on an older package gets the rule from the engine alone.
- An `unreadable` row and an `unwalkable` row carry no document, so neither is in a read set. The rows join the cache key of the rule on a `resolution` line. So a warm run reports an entry that breaks, and drops the finding after the repair.
- The rejected option was a third ground of error, "the engine could not read it". It would let any read failure become an error with no declaration behind it.
- A file with no front matter on a shelf stays a census row and no finding. An opt-in rule for it is the remaining clause of #1737. [HW-DR-0161](0161-a-check-takes-the-date-from-the-run-and-time-alone-fails-a-strict-run-only-where-the-team-asked.md) already answered the review that HW-DR-0148 names for a second opt-in rule, so that rule joins `OPT_IN` as a list entry.
