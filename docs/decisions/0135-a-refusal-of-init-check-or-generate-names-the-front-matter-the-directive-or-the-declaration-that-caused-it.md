---
id: HW-DR-0135
status: current
status_since: 2026-12-07
summary: "A message that stops an adopter names the thing that the adopter must change. That is the front matter of an untyped file, the directive form, the missing `init` step, or the `output` that owns a path. The author can act only on what a message names, and #1984 found two messages that named a step that failed."
last_verified: 2026-12-07
title: "135 — A refusal of init, check or generate names the front matter, the directive or the declaration that caused it"
provenance:
  warrant: asserted
  agency: agent
  drafted_by: claude-opus-5-5
  activity: draft
  evidence_basis: evidenced
relations:
  governs:
    - engine/crates/generate/src/lib.rs
    - engine/crates/census/src/census.rs
    - engine/crates/check/src/suppression.rs
    - engine/crates/lock/src/lib.rs
  traces_to:
    - HW-IFACE-headwater-generate
    - HW-HOW-bring-an-existing-docs-tree-under-headwater
---

# 135 — A refusal of init, check or generate names the front matter, the directive or the declaration that caused it

## Context

[#1984](https://github.com/headwater-ai/headwater/issues/1984) followed an adopter who already had a folder of documentation and wanted Headwater to check it. No page told the adopter the order of the steps. Two messages also gave advice that did not work:

- The census line for a file that a shelf claims with no front matter said to run `headwater new` instead. `headwater new` never overwrites a file, so it refused, and the file stayed untyped.
- A verb that found no `.headwater/` directory sent the adopter to a step that failed, because the step before it was missing.

PR [#2209](https://github.com/headwater-ai/headwater/pull/2209) (`f455cb2d2`, 2026-12-02) wrote [the how-to](../how-to/bring-an-existing-docs-tree-under-headwater.md) and changed five messages. [HW-OBL-0278](../obligations/0278-eight-rulings-and-engine-choices-of-late-november-are-stated-in-contract-prose-and-held-by-no-decision-record.md) found, as its item 5, that [the generate contract](../interfaces/headwater-generate.md) states the new refusal and gives no reason for it.

## Decision

**A message that stops the work names the thing that the author must change.** It names the front matter, the directive or the declaration that caused it. It does not name a verb as the remedy when that verb cannot repair the cause. PR #2209 applied the rule in four places:

- **An untyped file.** The census line names the kind and the facets that the file owes when its shelf admits one kind. It names the discriminator and the kinds that the shelf admits when the shelf admits more than one. It does not send the author to `headwater new`. `headwater check`, `headwater explain`, `headwater infer` and the conformance report read the same text, because the census writes it once.
- **No directive applied.** When no suppression directive applied in a run, the suppressions block of `headwater check` names `headwater help check`, which shows the form of a directive. A reader who already writes directives does not see the line.
- **No corpus.** `LockError::Uninitialized` names `headwater init` and then `headwater taxonomy resolve`, in that order, for every verb that reads the lock.
- **An authored file on a generated path.** `headwater generate` refuses to overwrite a file that has no generated-file marker. The refusal names the kind of the declaration that owns the path and its `output` as the taxonomy writes it. It says that the author can change that `output` or move the file. The corpus descriptor has a path that no declaration names, so its refusal says only to move the file.

The reason is the same in each case. The author can act only on what the message names. A message that names the wrong remedy costs a run, and in the first case it left the file untyped with no further advice.

## Consequences

The generate contract states the `Occupied` refusal and cites this record. The how-to walks an adopter through each of the four messages in the order that the adopter meets them.

The printed fixtures of the CLI hold each message: `check-untyped-existing`, `check-clean`, `generate-occupied` and `infer-no-headwater`. A change to one of these messages moves a fixture, and the reviewer of that change reads it against this record.

A new refusal in one of these verbs owes the same test. Does it name the front matter, the directive or the declaration that the author must change? No check reads that question, so it stays with the author and the reviewer.

**What reopens this record.** A refusal whose cause the engine cannot name, because the cause is outside the tree that the engine reads, reopens the rule for that refusal.

## Amendment (2026-12-15)

**The "No corpus" clause now names every step, in one order.** [HW-DR-0170](0170-the-engine-names-the-last-released-standard-package-and-its-digest-and-its-setup-advice-is-one-order.md) replaces the two names with four numbered steps: `headwater init`, `headwater taxonomy vendor` with the address and the digest of the last released `headwater/standard`, one namespace line in the overlay, and `headwater taxonomy resolve`. [#2391](https://github.com/headwater-ai/headwater/issues/2391) found that the two names led a reader back to the start. A lock that is absent where a declaration is there names the steps that are left, and it keeps the old sentence where the resolve is all that is left. The `infer-no-headwater` fixture moved with the text.
