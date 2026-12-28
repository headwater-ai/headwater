---
id: HW-HOW-relocate-a-shelf
status: current
status_since: 2026-10-22
summary: "An overlay relocates a shelf with one override key, and check --fix re-points each claim. It rewrites each link that the claims prove moved, also to the shelf index."
last_verified: 2026-12-22
title: "Relocate a shelf"
provenance:
  warrant: asserted
  agency: agent
  drafted_by: claude-sonnet-5
  activity: measure+draft
  evidence_basis: evidenced
relations:
  traces_to:
    - HW-SPEC-taxonomy-model
---

# Relocate a shelf

**Audience:** an adopter of Headwater, in a repository of their own.

## Before you start

You need three things.

- A corpus that already passes `headwater check --strict`. This guide repairs no untyped document for you.
- A built engine. `cargo build --profile dev-release -p headwater-cli --manifest-path engine/Cargo.toml --locked` builds one.
- An overlay you can edit, and a shelf whose directory you want to move.

**Two things move in a shelf relocation, and they move in different steps.** The taxonomy moves first, at the `override`. The directory moves second, by hand. Between the two, every document on the shelf reads as untyped. After the second, every relative link that named the old path reads as broken. Both states are expected, and this guide shows you both.

This guide moves this repository's own `decisions` shelf, from `docs/decisions/**` to `docs/adr/**`. [The taxonomy model](../spec/taxonomy-model.md#the-immutable-core) names that exact move as its worked example of what an overlay may do without breaking the core. Every command below ran, for real, against a scratch copy of this repository, on 2026-09-16. The move and the repair ran again on 2026-12-22, and their output below is from that run. Replace `decisions` and `docs/adr/**` with your own shelf's name and the path you want.

## Steps

### Add the override

An overlay's `override` key replaces a value at a path that already exists. Add one line under it, naming your shelf and the new path. If your overlay is a block of `.headwater/taxonomy.yml`, write the key in that block, four spaces further in ([the two forms of the overlay](../spec/distribution-and-federation.md#consuming)).

```yaml
override:
  shelves.<your-shelf>.path: <your-new-path>/**
```

This repository's own overlay had no `override` key before this guide. It only added. Here is the concrete line this guide adds.

```yaml
override:
  shelves.decisions.path: docs/adr/**
```

**A shelf that your own overlay declares takes no `override`.** The `override` key replaces a value that a package declares. If your overlay declares the shelf itself, under its `add` key, edit the `path:` of that shelf in place, and add no `override` key. In this repository, `shelves.how_to` is a shelf of that type. A shelf that a library entry declares, such as `shelves.verified_requirements`, does take an `override`, because the entry and not your overlay declares it. Then do the other steps of this guide, from the resolve to the repair of the links.

### Resolve the override

```sh
headwater taxonomy resolve
```

```
wrote .headwater/taxonomy.lock
  from .headwater/packages/headwater-standard/taxonomy.yml
  from .headwater/packages/headwater-standard/bundles/design-spec/bundle.yml
  from .headwater/packages/headwater-standard/bundles/evidence-and-obligation/bundle.yml
  from .headwater/packages/headwater-standard/bundles/decision-record/bundle.yml
  from .headwater/overlay.yml
  carried the adoption block through, 1 task
```

`resolve` merges the override into the lock. It reads no document.

### Check before you move one file

```sh
headwater check
```

Trimmed to one line of the census.

```
  docs/decisions/0007-scope-of-the-mcp-surface.md
    untyped: no shelf pattern claims this path
```

Every document under `docs/decisions/` now reads as untyped, because the `decisions` shelf requires `docs/adr/**`, and nothing has moved to match it. Placement decides the kind. You just changed what placement means.

### Move the directory

```sh
git mv docs/decisions docs/adr
```

```sh
headwater check --strict
```

```
3277 findings
      733 ✗ error
     1055 ▲ warn
```

Every document types correctly again. The exit code is `1`, and 732 of the 733 errors are the same rule, `link.path.unresolved (OB-LINK-2)`. The other error is a pair of adoption debt that names the old path, and the next paragraph but one moves it. Each of the 168 claims under `.headwater/ids/decision_id/` also reads as stale. A document's own placement moved with the directory. A link written in another document's prose did not.

```
docs/spec/decisions.md:81:70 ✗ error
  link.path.unresolved (OB-LINK-2):
    `../decisions/0007-scope-of-the-mcp-surface.md` names no file of this
    repository: nothing stands at
    `docs/decisions/0007-scope-of-the-mcp-surface.md`
  fix: point it at a file that exists, or restore
    `docs/decisions/0007-scope-of-the-mcp-surface.md`. A document that moved
    keeps its identifier, so `headwater explain` finds where it went
```

After a move, the claim store proves where each record went. Each record that mints an identifier has a claim under `.headwater/ids/`, and the claim still names the old path. So `headwater check --fix` can repair a link to a moved record and a link from one. It also re-points each claim to the new path. The next section shows the run.

Where the `adoption` block of `.headwater/taxonomy.lock` holds debt on a document under the old directory, that pair now names a path where nothing stands. The `adoption` ledger of the report names each such pair and the command that moves it. Move every pair under the directory in one step, in the task that holds it:

```sh
headwater infer --move docs/decisions docs/adr
```

The command prints one line for each pair that it moved. Each pair keeps its owner and its end date ([HW-DR-0172](../decisions/0172-a-pair-of-adoption-debt-follows-a-moved-document-by-an-explicit-move-and-the-report-names-the-move.md)).

### Repair the broken links

```sh
headwater check --fix
```

```
headwater: fixed .headwater/ids/decision_id/HW-DR-0001 (1 patch)
headwater: fixed .headwater/ids/decision_id/HW-DR-0002 (1 patch)
headwater: fixed docs/spec/decisions.md (51 patches)
```

Trimmed to three of 377 lines. On 2026-12-22, this step ran against a scratch copy of this repository. It re-pointed 168 of the 168 claims under `.headwater/ids/decision_id/` and rewrote links in 209 files. Before the step, 732 links were unresolved and 168 claims were stale. After it, no link was unresolved and no claim was stale.

**The fix writes a link only where the move is proven.** A claim proves a move when its old path holds nothing and one record with its identifier stands in another directory. That record has the same file name, and no other record has it. Each new destination keeps the form that its author wrote: the `./` prefix, the angle brackets, the fragment and the title stay. A link in a generated file is not written, because `headwater generate` writes that file.

**A link to the shelf index moves with the shelf.** Four of the 732 links named `docs/decisions/README.md`, the generated index. The index mints no identifier and has no claim. The claims of the records beside it prove where it went. The fix writes such a link when each of these is true.

- Every claimed record on the shelf moved from one old root to the root of the shelf's new path.
- No shelf stands at the old root now, and no claimed record went from it to another place.
- The index stands at the new root, and `headwater generate` wrote it.
- Nothing stands at the old path of the index.

So move the index with the records, and run the fix before you add a record to the shelf. The claim of a new record names the new path. The fix then reads the shelf as one that did not move as a whole.

**Where one of these is false, a link to the index stays with you.** A link to a `README.md` that a person wrote is one example. A link to the index of a shelf whose kind takes no claim is another, because no claim proves that move. A third is a link to the index of a shelf from which a claimed record was deleted. Its claim still names the old root, and the fix cannot tell a deletion from a split. `headwater check --strict` names each such link. Point it at the new path, at the depth that the linking file needs.

**A claim waits for its links.** Where `--path` holds back a link that rests on a move, or the writer refuses the link, the claim keeps its old path. Standard error names the claim. Run `headwater check --fix` again with no `--path`.

**A claim also waits for a link that the fix cannot write.** The fix writes nothing where the destination has a query, such as `?plain=1`. It also writes nothing where a link can mean two files. The claim is the only record of where that link must go, so it keeps its old path. Standard error prints one line for the link, with its file, its line and its destination. This one is from a scratch copy with such a link added:

```
headwater: .headwater/ids/decision_id/HW-DR-0007 still names
docs/decisions/0007-scope-of-the-mcp-surface.md: the link
`../decisions/0007-scope-of-the-mcp-surface.md?plain=1` at
docs/spec/decisions.md:257 rests on its move and has no patch, so the claim
waits for it. Repair the link by hand, then run `headwater check --fix` again
```

Repair the link by hand, and run `headwater check --fix` again. The claim then moves. A link to the shelf index rests on every claim of the shelf. So one such link holds all of them, and the line gives their count. If the text must stay as it is, suppress the finding with a directive, and the claim does not wait for it.

```sh
headwater check --strict
```

**The fix does not see a file that the check does not read.** A path that the overlay excludes keeps every link into the old directory. In this repository, 10 links in 7 files under `docs/probe-runs/**` and `docs/taxonomies/*/fixtures/**` named `decisions/`, and no check reported them. A link checker outside Headwater found them. `headwater explain <path>` names the pattern that excludes a file. Search each excluded path for the old directory, and read each hit. A link from another shelf can name a different directory of the same name, such as `docs/process/decisions/`.

Repair each one by hand.

### Regenerate the shelf index

```sh
headwater generate
```

```
projections
  shelf_index docs/adr/README.md
    rewritten
```

The index of this shelf names its own path in one sentence, so the move changed that sentence. The command also rewrites each other generated file that names the old path, such as `.headwater/corpus.json`. Commit them with the move.

## How to know it worked

```sh
headwater check --strict
echo $?
```

```
0
```

```sh
headwater explain HW-DR-0054
```

```
docs/adr/0054-the-upper-bound-of-a-reconcile-first-allocator-is-the-corpus-and-a-claim-store.md
  HW-DR-0054
  kind decision
    shelf `decisions` matched on `docs/adr/**`
    `decisions` is homogeneous, so placement carries the kind `decision`
```

Three facts, together, say the relocation is complete. `headwater check --strict` exits `0`. The finding count reads the same as it did before you moved anything. `headwater explain` resolves the identifier you moved to its new path, under the shelf name you never changed. The core [the taxonomy model](../spec/taxonomy-model.md) names holds. You renamed a directory. Every identifier, edge, and rule that named a document by identifier, rather than by path, kept working through the move.
