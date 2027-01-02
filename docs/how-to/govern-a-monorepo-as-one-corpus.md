---
id: HW-HOW-govern-a-monorepo-as-one-corpus
status: current
status_since: 2026-12-02
summary: "Several documentation roots in one repository share one lock, one claim store and one check, and MkDocs publishes them through symbolic links."
last_verified: 2026-12-24
title: "Govern a monorepo as one corpus"
provenance:
  warrant: asserted
  agency: agent
  drafted_by: claude-opus-5-5
  activity: measure+draft
  evidence_basis: evidenced
relations:
  traces_to:
    - HW-DR-0125
    - HW-IFACE-headwater-site
    - HW-IFACE-headwater-check
---

# Govern a monorepo as one corpus

**Audience:** an adopter of Headwater, in a repository of their own that keeps a documentation set beside each service.

A monorepo often has one `docs` directory at the top and one beside each service. Headwater reads that repository as one corpus. The declaration lists each documentation directory as a root, and all the roots share one taxonomy, one lock, one claim store and one check. [HW-DR-0125](../decisions/0125-a-monorepo-is-one-corpus-whose-declaration-lists-several-roots-under-one-lock.md) says why. This guide uses two roots, `docs` and `services/billing/docs`. Use your own paths in their place.

## Before you start

- Engine 0.17.0 or later. Run `headwater --version` to read yours. [The tutorial](../tutorials/your-first-governed-corpus.md#before-you-start) says how to install the binary.
- A corpus that `headwater check --strict` passes, with one root. The tutorial [Your first governed corpus](../tutorials/your-first-governed-corpus.md) ends with one.
- A second directory of documentation, such as `services/billing/docs`.

## Steps

### Declare the roots

In `.headwater/taxonomy.yml`, replace the `root:` line under `corpus:` with a `roots:` list:

```yaml
corpus:
  roots:
    - docs
    - services/billing/docs
```

Write each root as a path from the repository root. The census walks each root, and a directory that is not under a root is not part of the corpus. Code directories between the roots, such as `services/billing/src`, stay outside the corpus.

The engine refuses a declaration that it cannot walk as one corpus. It refuses `root:` and `roots:` together, neither key, an empty list, a path with a wildcard, a path that goes out of the repository, and two roots where one is under the other. [The preconditions of `headwater check`](../interfaces/headwater-check.md#preconditions) state each refusal.

### Give the second root its shelves

A shelf of the standard package is a path under `docs`, such as `docs/decisions/**`. No shelf claims a path under `services/billing/docs` yet, so no document there has a kind. Declare a kind and a shelf for each type of document that the second root holds. These lines go under `add:` in `.headwater/overlay.yml`. If your overlay is a block of `.headwater/taxonomy.yml`, write them under the `add:` of that block, four spaces further in ([the two forms of the overlay](../spec/distribution-and-federation.md#consuming)). They declare a decision record of the billing service, with the same sections and the same identifier scheme as the package's `decision` kind:

```yaml
add:
  kinds.billing_decision:
    is_a: governed_document
    purpose: rationale
    write_when: a choice about the billing service was made, and a later reader would otherwise question it or undo it
    identifier: {scheme: decision_id}
    voice: declarative
    lifecycle: standard
    sections: {require: [Context, Decision, Consequences]}
  shelves.billing_decisions:
    title: Billing decision records
    path: "services/billing/docs/decisions/**"
    homogeneous: true
    kind: billing_decision
    layout: "{seq:04d}-{slug}.md"
```

Both kinds take the namespace that you set under `corpus:` in step 4 of [the tutorial](../tutorials/your-first-governed-corpus.md), so the block sets none. If your overlay already has an `add:` key, put these lines under it, and do not write a second `add:` key. The recipe declares a new kind, so that `headwater new billing_decision` alone decides where a document goes. One kind can also sit on both shelves. Then each `headwater new` of that kind must name its shelf with `--shelf <name>` ([`headwater new`](../interfaces/headwater-new.md#preconditions)).

Run `headwater taxonomy resolve`. Then `headwater new billing_decision --title "<the title>"` writes a document under `services/billing/docs/decisions/`.

### Name a root and put a file in it

This step is optional, and it needs engine 0.21.0 or later. To put one generated file into one of the roots, give each root an identifier. Write `roots:` as a mapping in place of the list:

```yaml
corpus:
  roots:
    main: docs
    billing: services/billing/docs
```

An identifier opens with a lower-case letter and holds only lower-case letters, digits, `_` and `-`. The mapping changes nothing else. A projection output can then open with `{root:<id>}`. These lines in the overlay write an index of the billing decisions at the top of the billing root. If your overlay already has an `add_to:` key, put the entry in the list under it:

```yaml
add_to:
  projections:
    - {kind: shelf_index, for: [billing_decisions], output: "{root:billing}/INDEX.md"}
```

Run `headwater taxonomy resolve`, and then `headwater generate`. The index lists the whole shelf. To list the documents of one root alone, [read the root as a facet](#read-the-root-as-a-facet). A `governs` target takes the same form, such as `{root:billing}/schemas/**`. When you rename an identifier or move a root, resolve again. `headwater check` reports the lock as stale until you do.

### Read the root as a facet

This step is optional, and it needs the named roots of the step before. A facet with `value_from: root` has the identifier of the root of each document as its value. No document states it. Put these lines under `add:` in the overlay:

```yaml
  facets.service: {type: string, volatility: stable, value_from: root}
  kinds.decision.facets: {require: [service]}
```

Run `headwater taxonomy resolve`. Then `headwater explain docs/decisions/<file>` prints the line "the corpus root `docs` gives `service: main`". The second line of the block is there because the engine refuses a facet that nothing reads. Any other reader does the same work:

- A filter on a projection, such as `filter: {include: {service: [billing]}}`. It narrows an index of a shelf that stands under several roots to the documents of one root. Give that projection a `profile` of its own, such as `profile: billing`. With no `profile`, its filter also applies to the default `headwater export`, which then leaves out the documents of the other roots. With one, `headwater export --profile default --format json` gives them all. An `agent_rules` is the exception: its filter joins no profile, and it takes no `profile` beside a `filter` ([HW-DR-0169](../decisions/0169-a-filter-on-a-relation-view-chooses-its-start-documents-and-a-kind-that-cannot-apply-a-filter-refuses-one.md)).
- A condition, such as `require_when: {reviewer: {service: billing}}` under the `facets` of a kind. Then only the documents under that root owe the facet.

Do not write the facet in a document. `headwater check` reports a different value as an error, and it reports the same value as a line to remove.

### Link from one root to the other

A relative link from a document under one root to a document under the other root is an ordinary link. `headwater check` resolves it and reports a missing path or a missing heading, as it does for every link. Where each root is its own site, declare one entry under `corpus.sites` for each root. Each document then reads its links as its own site does ([HW-DR-0179](../decisions/0179-a-team-declares-how-its-site-reads-links-and-anchors-one-directory-at-a-time.md)). Both kinds above take their identifiers from `decision_id`, and one claim store under `.headwater/ids/` holds each identifier. So no two documents of the repository get the same identifier.

### Report one team's root in CI

A team that owns one service can report the findings under its root alone. Give the root as a pattern to `--path`:

```sh
headwater check --strict --path 'services/billing/docs/**'
```

The pattern narrows the report and not the run. The run reads the whole corpus, so a link from the billing root into `docs` still resolves. [The description of `headwater check`](../interfaces/headwater-check.md#description) states what the filter holds back.

### Publish the roots as one site

`headwater generate` writes each path of the navigation from the site root. The site root is the deepest directory that holds every root ([the site root](../interfaces/headwater-site.md#the-site-root)). With `docs` and `services/billing/docs`, the site root is the repository root. With `contexts/a/docs` and `contexts/b/docs`, it is `contexts`.

When the site root is a directory below the repository root, set `docs_dir` to it, and follow [the publish guide](publish-your-corpus-as-a-site.md) as it is written.

When the site root is the repository root, MkDocs refuses it as `docs_dir`, because `mkdocs.yml` is in that directory. Make a staging directory, and in it put one symbolic link for each root, at the path of that root:

```sh
mkdir -p site-source/services/billing
ln -s ../docs site-source/docs
ln -s ../../../services/billing/docs site-source/services/billing/docs
printf '# My corpus\n' > site-source/index.md
```

Then follow [the publish guide](publish-your-corpus-as-a-site.md), and at step 3 set `docs_dir: site-source` in `mkdocs.yml`. The last line above writes the home page of step 4, so do not run the command of step 4. At step 7, commit the links and the home page too. On Windows, Git writes a symbolic link as a plain file unless `core.symlinks` is on, so set it before you clone.

Use a staging directory, and not a parent directory that holds both roots. MkDocs copies each file under `docs_dir` into the site, and a parent directory such as `contexts` also holds code.

### Know when two documentation sets are two corpora

All the roots of one corpus share one taxonomy. Two documentation sets that need different taxonomies are two corpora, and each corpus has its own `.headwater` directory and its own lock. One root list cannot hold them. [Read another corpus in the same repository](read-another-corpus-in-the-same-repository.md) shows how one of them cites the documents of the other, and how to keep their identifiers apart.

## How to know it worked

- `headwater check --strict` exits 0.
- `headwater check --strict --path 'services/billing/docs/**'` prints no finding on a path under `docs`.
- `headwater generate --check` exits 0, and `.headwater/nav.yml` names documents of both roots, each by its path from the site root.
- Step 8 of the publish guide, which compares the built site with the corpus, exits 0.

## See also

- [Share one organization taxonomy across repositories without a composer](share-one-organization-taxonomy-across-repositories-without-a-composer.md), for a repository that pins the taxonomy of a hub.
