---
id: HW-DR-0193
status: current
status_since: 2026-12-25
summary: "`taxonomy.overlay` takes a path or a mapping of overlay operations. The lock lists the mapping under `.headwater/taxonomy.yml`, with a digest of the block and not of the file."
last_verified: 2026-12-25
title: "An adopter writes its overlay as a block of the declaration, and the lock holds a digest of the block alone"
provenance:
  warrant: asserted
  agency: agent
  drafted_by: claude-opus-5-6
  activity: draft
  evidence_basis: evidenced
relations:
  traces_to:
    - HW-DR-0185
    - HW-DR-0145
  governs:
    - engine/crates/resolve/src/declared_overlay.rs
---

# An adopter writes its overlay as a block of the declaration, and the lock holds a digest of the block alone

## Context

An adopter that takes a shared package often changes one or two values of it. Those changes need an overlay, and an overlay was a file of its own beside `.headwater/taxonomy.yml`. [HW-DR-0185](0185-the-consumer-declaration-states-the-corpus-namespace-and-an-x-key-belongs-to-the-adopter.md) removed that file for a repository that changes nothing. A repository that changes one shelf path still had two Headwater files, and one of them held three lines. [#2731](https://github.com/headwater-ai/headwater/issues/2731) reports it.

The same record refused to make the declaration a source of the lock. Each edit of an exclusion, or of a key that belongs to the adopter, would then make the lock stale. An overlay in the declaration must be held to the lock, because an edit that nobody resolved changes what every check reads. So the form and the digest are one question.

## Decision

**`taxonomy.overlay` takes the path of a file, or a mapping.** The mapping is what an overlay file holds at its top level. The same meta-schema reads it, and it may hold whatever the file may, `namespace` included. HW-DR-0185 has a refusal of two namespaces name both files. With a block there is one file, so the message names the two keys in it. A list stays refused, and the message names both forms.

**One key holds both forms, so a declaration cannot state the two.** The loader refuses a second `overlay` key as a duplicate. A `path` key in the block is refused, because it is not an overlay operation. Nothing states how a block and a file combine, because they never do.

**The lock lists the block under `.headwater/taxonomy.yml`, and its digest is over the block alone.** An edit in the block with no resolve is a stale lock, as an edit of the file is. An edit of `corpus.exclude`, of `taxonomy.location` or of an `x-` key is no stale lock, as HW-DR-0185 requires. A lock of a corpus with an overlay file does not change by one byte. The path is not ambiguous. The declaration as a whole can never be an overlay file, because its `corpus` key is no operation.

**The digest is over a canonical text of the values, and not over a slice of the file.** The parser puts the end of a block at the next key or after a comment. So a slice changes with text that is not in the block. The canonical text holds each key, each value, the order, and whether a scalar is plain. It holds no comment, no indentation and no line ending. So a comment in the block is not an edit, where a comment in an overlay file is one.

Four alternatives were refused:

- **A separate key, such as `taxonomy.operations`.** A declaration could then state both a path and a block. Each reader needs a rule for that state, and an adopter gains nothing from it.
- **The whole declaration as a source.** HW-DR-0185 gives the reason above.
- **The declaration names itself, as in `overlay: .headwater/taxonomy.yml`.** The overlay reader takes operations at the top of a file, so it refuses the `corpus` key. To admit it, the reader must skip keys that it does not know, and it then misses a misspelled operation.
- **No digest for the block.** Then `check --strict` passes over a taxonomy that nobody resolved.

**What opens this again.** The form opens when an adopter needs to divide one overlay over several files. The digest opens when the lock format changes for another reason, because each lock of a block is then written again. A block longer than a page is a reason to advise the file, and not a reason to refuse the block.

## Consequences

- A repository that takes a shared package and changes one value keeps one Headwater file of its own.
- Engine 0.19.0 is the first release that reads the block. Each engine before it reads the block as an absent overlay with no message, and its `resolve` writes a lock with none of the operations. The `engine` range of the declaration is the guard, and [Consuming](../spec/distribution-and-federation.md#consuming) shows it.
- The `check` of an engine before 0.19.0 hashes the whole declaration. It reports the lock that a later engine wrote as stale, so it does not pass in silence.
- `headwater taxonomy migrate --apply` writes the declaration where the overlay is a block. It reads the file back, and it refuses a result in which a key beside the block changed.
- `headwater init` still writes an overlay file. A person who wants the block moves the operations into it.
- Every reader of a digest that the lock records must read the bytes through `source_bytes` in `declared_overlay.rs`. A reader that hashes the path directly reports each edit of the declaration.
- A change of the canonical text makes each lock of a block stale. A test in that module records the form.
