---
id: HW-DR-0172
status: current
status_since: 2026-12-16
summary: "A pair of adoption debt names a path, and a moved document leaves it behind. `headwater infer --move <from> <to>` carries the pair to the new path in its first task. The ledger names a closed pair whose path is gone, and the command. An identifier key, the change manifest and the claim store are refused."
last_verified: 2026-12-16
title: "A pair of adoption debt follows a moved document by an explicit move, and the report names the move"
provenance:
  warrant: asserted
  agency: agent
  drafted_by: claude-opus-5-5
  activity: measure+draft
  evidence_basis: evidenced
relations:
  governs:
    - engine/crates/cli/src/moving.rs
  traces_to:
    - HW-SPEC-distribution-and-federation
    - HW-IFACE-headwater-infer
    - HW-OBL-0082
---

# A pair of adoption debt follows a moved document by an explicit move, and the report names the move

## Context

[#2458](https://github.com/headwater-ai/headwater/issues/2458) is an adopter who moved a document that held adoption debt. A task holds `(document, rule)` pairs, and the engine matches a finding to a pair on the rule and the path. After `git mv setup.md setup-engine.md`, the pair at `setup.md` met no finding and closed. The finding at `setup-engine.md` was held by no task, and `check --strict` failed.

The only remedy was a second `infer --write`. It minted a new task with the owner and the end date of that run. So the debt got a new end date, and nothing said so. The adopter measured it at engine 0.12.0:

- 1 of 1 pair closed after one rename, and `check --strict` exited 1.
- In a copy with 20 pairs in 3 tasks, one move gave 19 open and 1 closed.
- In a second copy, 14 of 196 pairs were closed, and one move made it 15 of 196.
- A hand edit of `path:` gave 20 of 20 open, and exit 0.

This repository had the same defect. Its lock held 10 pairs in 2 tasks. Task `AD-1` held one pair at `docs/spec/02-taxonomy-model.md`. No file stands at that path, because each specification part has a slug for its name. Nothing said why the pair closed.

## Decision

**A person moves a pair with one command, and the engine never guesses a move.** `headwater infer --move <from> <to>` changes the `path` of every pair at `<from>`, in any task, to `<to>`. Where `<to>` is a directory, every pair under `<from>/` gets the same path under `<to>/`. The task, its `id`, `statement`, `owner` and `until`, the rule and the order of the pairs do not change. [The infer interface](../interfaces/headwater-infer.md) states the verb.

**The verb refuses where a move would be a guess, and it then writes nothing:**

- A file stands at `<from>`. The document did not move, or a new document is in its place. A pair holds one document, so a new document at the old path does not get the debt.
- Nothing stands at `<to>`, or at the new path of a pair in the directory form.
- No pair names `<from>`, or no pair is under it. A path with an error must not pass.
- A pair of the same rule already names the new path, in any task. One cell would then have two owners.
- A path is absolute, leaves the root, or holds `*`. The lock refuses a glob in a pair.

**The report names the move.** The `adoption` ledger of `headwater check` adds one line for a closed pair of an open task when two conditions are true. The census holds no file at the path of the pair. The rule of the pair fails a strict run at a path that no task holds. The line names both paths and the command. Where more than one path is possible, it gives the count and `<new path>`. A closed pair whose file still stands is debt that somebody fixed, and it gets no line. `headwater infer` prints the same line before its proposal, so a new task is not a silent extension. The line is not a finding. It changes no exit status, no rule version and no cache key.

**The verb writes through `headwater_lock::rewrite_adoption`.** That function keeps the resolution and its `digest` byte for byte, because the digest does not cover the adoption block. So a move is a second edit of the authored half of the lock, and it does not touch the generated half. [HW-OBL-0082](../obligations/0082-the-lock-is-half-generated-and-half-authored-and-nothing.md) asks for the rule of that seam, and this record does not close it.

**Three other mechanisms were refused:**

| mechanism | ruling | why |
|---|---|---|
| Key a pair by the `id` of its document, with the path as a fallback | refused | It changes the pair format. `adoption::read` refuses a task with a key that it does not read. So each older engine in the package floor refuses a task that a new engine wrote, and the held findings come back. Not every kind has an `id`, and a guide is the example of the adopter. A finding of `identifier.*` is about the `id` itself. The 196 pairs of the adopter carry no `id` and would need a migration. |
| `check --fix --change` changes the pair | refused | The change manifest drops the old path of a rename. `headwater_vcs` reads the rename from git, and it writes only the new path. The remedy would be two commands. Git finds a rename by a similarity score, which is a guess. `--fix` has never written the lock. |
| The claim store gives `moved(P) = Q` ([#2383](https://github.com/headwater-ai/headwater/issues/2383)) | refused as the mechanism | A document with no claimed `id` has no evidence. `moved` refuses a change of file name by design, so that an identifier is not used again. The case of the adopter is a change of file name. |

The verb is total and mechanical. It works for every document, with or without an `id`, and it keeps the lock format.

**The condition that opens this record again.** The claim store can state `moved(P) = Q`. Then `check --fix` can carry a pair in the batch that changes the claim, and the ledger line can name the claim as evidence. The record also opens again when an adopter shows a set of moves that the directory form does not cover.

## Consequences

- After `git mv`, one command makes `check --strict` pass again. The pair keeps its first task, owner and end date. `engine/crates/cli/tests/adoption.rs` holds this with a move to a new file name.
- A new document at the old path raises its own findings, and no task holds them.
- An `infer --write` after a move still mints a new task. The ledger line before the proposal shows that.
- The pair `AD-1` of this repository now gets a line only if its rule fails at a path that no task holds. Whether `AD-1` moved or is finished is a ruling for the owner, and this change does not edit the lock of this repository.

**Note, 2026-12-18.** The owner ruled on 2026-12-17 that `AD-1` moved and is not finished ([#2493](https://github.com/headwater-ai/headwater/issues/2493)). `headwater infer --move docs/spec/02-taxonomy-model.md docs/spec/taxonomy-model.md` moved the pair, and the task, owner and end date stayed the same. The claim store of [#2383](https://github.com/headwater-ai/headwater/issues/2383) could not carry this move, because the file name changed and no claim names the old path.
