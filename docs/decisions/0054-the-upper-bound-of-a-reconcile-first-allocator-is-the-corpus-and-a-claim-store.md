---
id: HW-DR-0054
status: current
status_since: 2026-09-06
summary: "A tree holds no concurrency, so two branches mint one number in silence. A claim store of one file for each identifier makes the two branches meet, and the rule that already reports a duplicate then fires on the branch."
last_verified: 2026-12-16
title: "54 — The upper bound of a reconcile-first allocator is the corpus and a claim store"
provenance:
  warrant: asserted
  agency: agent
  drafted_by: claude-opus-5
  activity: measure+draft
  evidence_basis: evidenced
relations:
  traces_to:
    - HW-DR-0021
---

# 54 — The upper bound of a reconcile-first allocator is the corpus and a claim store

## Context

[Authoring and lifecycle](../spec/authoring-and-lifecycle.md#identifiers) states that allocation reads a tree and that a tree holds no history. So the highest value a run finds is a lower bound on every value ever allocated. That sentence is about deletion, and it is correct about deletion. A tree holds no concurrency either, and nobody wrote that consequence down.

Every branch cut from one state reads the same corpus. So two branches mint the same number. Each branch is internally consistent and passes a strict run, the two file names differ, and the merge is silent. The pair first exists after the second merge, when no run reads either change. This corpus met the failure three times in one working day on 2026-09-06. `0048` landed twice. Two claims on `0049` were caught by a person who read other branches by hand, which is not a mechanism.

**Three forms of a counter were measured on real merges, in scratch repositories, rather than reasoned about.**

A bare watermark holding the highest number **fails silently**. Both branches write the same value, the version control system reads agreement, and the merge is clean with the duplicate invisible. Anyone who implements this option that way ships something that looks like a fix.

An append-only ledger, one line for each mint, **conflicts when nothing collided**. Two branches that mint two different identifiers in one namespace append at the same end of one file. The two lines land in one hunk, and the merge refuses. That is a false positive on every pair of concurrent mints, and the decision shelf saw three mints in one working day. The measurement that the ledger also refuses the innocent case is new. [#573](https://github.com/headwater-ai/headwater/issues/573) reads the ledger as a form that conflicts in both cases, and treats that as a virtue.

A single claimant-bearing line **cannot express what a resolver needs**. One line holds one claim. So a branch that holds a number the mainline skipped reads as a branch below the high-water mark. The obvious resolution discards a legitimate claim and forces a renumber.

## Decision

**The upper bound of a reconcile-first allocator is the corpus and a claim store together.** The store holds one file for each identifier, at `.headwater/ids/<scheme>/<identifier>`, and the file holds the path of the document that minted it. A claim is written once, at the mint, and nothing modifies one after that. The directory grows and no file in it does.

**The store does not report the collision. It makes the two branches meet.** Two branches that claim one value add one path with two different contents, which is an add-add conflict and nothing subtler. To resolve that conflict the second branch takes the mainline into its own tree. `identifier.claimed_twice` then reports the pair on the branch, before the merge, where the remedy is a rename rather than a renumber. So the file is what makes the read set of an existing rule reachable in time. Neither half answers alone.

**The path inside the file is the mechanism and not a label.** Two branches that add one claim path holding zero bytes merge at exit 0 with no conflict. The version control system compares content before it selects a merge strategy, and two identical empty blobs are one change. A claim file that holds nothing is the watermark failure at the grain of one file. So a claim is never empty, both writers refuse to make one that is, and `tools/repo/id-store-fixtures.sh` fails on an empty claim anywhere in the store.

**Both writers create and never overwrite.** `headwater new` and `headwater check --fix` open a claim with create-new semantics. The test for an occupied path and the creation are one system call, so an occupied path is a refusal. A claim file is the only record of which document minted an identifier. The tree cannot hold that record, and nothing repairs a claim that was written over. That is the one place here where a wrong write destroys a fact rather than reporting a wrong one.

**`.headwater/ids/**` takes no merge attribute, ever.** `merge=union` on that path concatenates two claimants into one file and exits 0, which is the same loss by another route.

**The claim comes first and the document second.** Nothing is written before the claim, so a claim that cannot be made refuses with an untouched tree. A document write that then fails leaves a spent number with no document, and [authoring and lifecycle](../spec/authoring-and-lifecycle.md) already declares that state legitimate.

**Two rules hold the store, and one direction of the pair is deliberately absent.** `identifier.claim.missing` is an error and it carries a patch, because the correction is one file whose content is the path of the document. `identifier.claim.stale` is advisory, because a decision about which of the two moved is a rewrite. A claim whose identifier no document of the corpus holds is **correct** under the rule that an identifier is never reused. No rule reports one. That warrant does not cover a rename, because a rename reuses nothing. Where one document holds the identifier at a path other than the claim's, `identifier.claim.stale` reports the claim and names the current path.

## Consequences

**Six schemes take a claim, not eight.** `decision_id`, `acceptance_criterion_id`, `obligation_record_id`, `process_decision_id`, `requirement_id` and `verification_id` declare `allocation: reconcile-first`. [#573](https://github.com/headwater-ai/headwater/issues/573) names `register_id` and `interface_contract_id` as well, and both allocate `minted-once`. Every reconcile-first scheme patterns a fixed-width sequence and every minted-once scheme patterns a slug. That correlation is exact today, and it says what the store is for: sequence allocation. Two branches that pick one slug write one file name, so the document itself is the conflict and the version control system reports it.

**One residual is named rather than claimed away.** `docs/taxonomies/design-spec/bundle.yml` gives the specification shelf a layout that opens with a sequence while `spec_id` patterns a slug. Two branches that add a part with one slug at two sequence prefixes produce two paths and one identifier, silently. The store keys on the identifier rather than on the sequence, so it extends to every scheme at no design cost. That extension is not this ruling.

**A scaffolder may read what a checker may not, and this store is not that case.** [HW-REQ-0001](../requirements/0001-the-engine-reaches-no-network-at-check-time.md) forbids a network read at check time, and the option of reading remote branches would have needed that boundary stated. The store needs no network and no input the check layer does not already take, so the question the issue raised does not arise here.

**The store is bootstrapped by the fixer rather than by a script.** `identifier.claim.missing` is fixable, so `headwater check --fix` writes what the corpus already spent. The same mechanism repairs a claim lost to a hand edit, and it reaches an adopter who runs `headwater init` over an existing corpus. A regenerator would rewrite claims, which the never-modify rule forbids. It would also be correct exactly once, because the store diverges from the corpus the first time a document is deleted.

**The bootstrap of this corpus is 216 files and it is not contiguous.** `docs/decisions/0049` is absent from the mainline and an open change claims it. So the decision store bootstraps to 52 files, covering 0001 to 0048 and 0050 to 0053.

**The store is the extreme decomposition of a rule that another change is landing.** An open change rules that a fold over a corpus is derived and never stored. It rules that a recorded artifact holds one record for each entity, in a fixed order, and holds no count of those records. This store is that rule taken as far as it goes: one record for each entity, one file for each record, and no count anywhere. This record states the relationship in prose rather than as an edge. The record that carries the general rule is not on the mainline today.

**Amended on 2026-11-23 by [#1972](https://github.com/headwater-ai/headwater/issues/1972): a run that cannot create its document removes its own claim.** The Decision above says that a failed document write leaves a spent number with no document. That state is legitimate, but since #1972 `headwater new` does not leave it. When the document write fails, the run removes the claim that it made. The permission is the result of the create-new call. That call made the file in this run, so the path held no record of another claimant. A removal of that file is not an overwrite, and the never-overwrite rule above still holds. The run names the removed claim in its refusal. A claim with no document stays only when the run stops between the two writes, or when the removal fails. Since [#2041](https://github.com/headwater-ai/headwater/issues/2041), a claim also stays when the run cannot remove the document it created. That document is still on the tree, and its claim stands behind it. The refusal names the document and the claim. When the removal fails, the refusal tells the author to delete the claim by hand. `engine/crates/cli/tests/new_withdraws_its_claim.rs` holds two failed writes: a title too long for a file name, and a shelf that refuses a new file.

**Amended on 2026-12-16 by [#2433](https://github.com/headwater-ai/headwater/issues/2433): the allocator also reads the claim stores of the refs in the local repository.** A claim reaches another branch only when that branch merges. In one run, three decision records took a value that a sibling branch had already committed. Each earlier claim was a commit on a ref of the same repository. So `headwater new` and `headwater split` now also read the store path of every ref under `refs/heads` and `refs/remotes`, and take the maximum over all of them. A corpus root in a subfolder reads the store below its own path on each ref. The read runs local git plumbing only. Every command sets `GIT_NO_LAZY_FETCH=1`, so a partial clone reports a missing tree and fetches nothing. The Consequences above say that a scaffolder may read what a checker may not. They also say that a read of other branches would need that boundary stated. That paragraph is still true of the store on the tree, and the read of the refs is the case it names. The statement is this: the scaffolder reads no network, and [HW-REQ-0001](../requirements/0001-the-engine-reaches-no-network-at-check-time.md) holds. The bound is only as fresh as the last `git fetch`, so a person who must see the pushes of another clone fetches first. A claim that another worktree wrote and did not commit is on no ref, and the add/add conflict still catches it at the merge. The result of the read raises the maximum and does nothing else. It never enters the store that the check layer reads, or the digest that keys its cache. A value that only a ref claims is not taken on this tree. Outside a git work tree, or where git cannot read the refs, the bound is the tree and its store. The report then says that it covered this tree only, and why. `engine/crates/cli/tests/new_reads_claims_on_refs.rs` holds five cases. They are a local branch, a remote-tracking ref alone, a corpus root in a subfolder, a root outside a work tree, and a partial clone.

**Amended on 2026-12-18 by [#2383](https://github.com/headwater-ai/headwater/issues/2383): `check --fix` re-points a claim after a folder move.** This amends the rule above that both writers create and never overwrite. It does not supersede the record. The owner ruled on #2383 that the fix may replace the path in a claim only when the document changed folder, and only when the claim still holds the old path. A mint still creates and never overwrites. `headwater new` and the `identifier.claim.missing` patch keep create-new semantics, because a mint writes a fact that nothing else records. The re-point writes no new fact. It replaces the old path P with the path Q of the one holder, and the store proves the move by five conditions. A claim names P and no file stands there. Exactly one document of the scheme holds the identifier, at Q. No other claim names P. P and Q have the same file name in two directories. No shelf names every file alike, and no other document of the scheme has that name. A slug rename and a number written by hand onto another file look alike in the tree, so neither gets a re-point. The writer is a compare-and-swap: it refuses an entry that is not a regular file of one line that reads P, and it never creates, empties or deletes a claim. **A claim waits for its links.** After a claim names Q, nothing says where P went, so the claim does not move while a link that rests on its move is refused or held back by `--path`. The claims and the links land together or not at all. This reopens when an adopter shows slug renames in bulk, because a rename that keeps no file name is the case this ruling leaves to a person. `engine/crates/cli/tests/fix_moved.rs` holds the folder move, the reuse and the claim that waits.
