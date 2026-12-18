---
id: HW-HOW-relocate-a-shelf
status: current
status_since: 2026-10-22
summary: "An overlay relocates a shelf with one override key, and check --fix re-points each claim and rewrites each link that the claim store proves moved."
last_verified: 2026-12-18
title: "Relocate a shelf"
provenance:
  warrant: accepted
  agency: agent
  drafted_by: claude-sonnet-5
  activity: measure+draft
  accepted_by: j.baxter
  evidence_basis: evidenced
relations:
  traces_to:
    - HW-SPEC-taxonomy-model
---

# Relocate a shelf

**Audience:** an adopter of Headwater, in a repository of their own. The consumer surface in `.headwater/overlay.yml` lists this guide, and `headwater check` holds it to that list.

## Before you start

You need three things.

- A corpus that already passes `headwater check --strict`. This guide repairs no untyped document for you.
- A built engine. `cargo build --profile dev-release -p headwater-cli --manifest-path engine/Cargo.toml --locked` builds one.
- An overlay you can edit, and a shelf whose directory you want to move.

**Two things move in a shelf relocation, and they move in different steps.** The taxonomy moves first, at the `override`. The directory moves second, by hand. Between the two, every document on the shelf reads as untyped. After the second, every relative link that named the old path reads as broken. Both states are expected, and this guide shows you both.

This guide moves this repository's own `decisions` shelf, from `docs/decisions/**` to `docs/adr/**`. [The taxonomy model](../spec/taxonomy-model.md#the-immutable-core) names that exact move as its worked example of what an overlay may do without breaking the core. Every command below ran, for real, against a scratch copy of this repository, on 2026-09-16. The move and the repair ran again on 2026-12-18, and their output below is from that run. Replace `decisions` and `docs/adr/**` with your own shelf's name and the path you want.

## Steps

### Add the override

An overlay's `override` key replaces a value at a path that already exists. Add one line under it, naming your shelf and the new path.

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
3010 findings
      699 ✗ error
      873 ▲ warn
```

Every document types correctly again. The exit code is `1`, and 698 of the 699 errors are the same rule, `link.path.unresolved (OB-LINK-2)`. The other error is a pair of adoption debt that names the old path, and the next paragraph but one moves it. Each of the 162 claims under `.headwater/ids/decision_id/` also reads as stale. A document's own placement moved with the directory. A link written in another document's prose did not.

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
headwater: fixed docs/spec/decisions.md (14 patches)
```

Trimmed to three of 370 lines. On 2026-12-18, this step ran against a scratch copy of this repository. It re-pointed 162 of the 162 claims under `.headwater/ids/decision_id/` and rewrote links in 208 files. Before the step, 698 links were unresolved and 162 claims were stale. After it, 4 links were unresolved and no claim was stale.

**The fix writes a link only where the move is proven.** A claim proves a move when its old path holds nothing and one record with its identifier stands in another directory. That record has the same file name, and no other record has it. Each new destination keeps the form that its author wrote: the `./` prefix, the angle brackets, the fragment and the title stay. A link in a generated file is not written, because `headwater generate` writes that file.

**The fix leaves four links to you.** Each one names `docs/decisions/README.md`, the shelf index. The index mints no identifier and has no claim, so nothing proves where it went. `headwater check --strict` names each one. Point each at `docs/adr/README.md`, at the depth that the linking file needs.

**A claim waits for its links.** Where `--path` holds back a link that rests on a move, or the writer refuses the link, the claim keeps its old path. Standard error names the claim. Run `headwater check --fix` again with no `--path`.

```sh
headwater check --strict
```

**The fix does not see a file that the check does not read.** A path that the overlay excludes keeps every link into the old directory. In this repository, 10 links in 7 files under `docs/probe-runs/**` and `docs/taxonomies/*/fixtures/**` named `decisions/`, and no check reported them. A link checker outside Headwater found them. `headwater explain <path>` names the pattern that excludes a file. Search each excluded path for the old directory, and read each hit. A link from another shelf can name a different directory of the same name, such as `docs/process/decisions/`.

Repair each one by hand. When you repair them and the four links, the count of errors is the count before the move.

### Regenerate the shelf index

```sh
headwater generate
```

```
projections
  shelf_index docs/adr/README.md
    unchanged
```

The shelf index lists documents by their own filename, not by the shelf's path, so the move changed nothing it writes. A shelf with a document that had never been indexed before this move would print `wrote docs/adr/README.md` here instead.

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
