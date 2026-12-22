---
id: HW-HOW-govern-a-monorepo-as-one-corpus
status: current
status_since: 2026-12-02
summary: "Several documentation roots in one repository share one lock, one claim store and one check, and MkDocs publishes them through symbolic links."
last_verified: 2026-12-02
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

**Audience:** an adopter of Headwater, in a repository of their own that keeps a documentation set beside each service. The consumer surface in `.headwater/overlay.yml` lists this guide, and `headwater check` holds it to that list.

A monorepo often has one `docs` directory at the top and one beside each service. [HW-DR-0125](../decisions/0125-a-monorepo-is-one-corpus-whose-declaration-lists-several-roots-under-one-lock.md) makes that repository one corpus. The declaration lists each documentation directory as a root, and all the roots share one taxonomy, one lock, one claim store and one check. This guide uses two roots, `docs` and `services/billing/docs`. Use your own paths in their place.

## Before you start

- A `headwater` engine later than 0.8.5. The 0.8.5 engine refuses `corpus.roots`. [The tutorial](../tutorials/your-first-governed-corpus.md#before-you-start) says how to install the binary.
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

Write each root as a path from the repository root. The census walks each root, and a directory that is not under a root is not part of the corpus. Code directories between the roots, such as `services/billing/src`, stay outside the corpus. For a repository that pins the taxonomy of a hub, read [Share one organization taxonomy across repositories without a composer](share-one-organization-taxonomy-across-repositories-without-a-composer.md).

The engine refuses a declaration that it cannot walk as one corpus. It refuses `root:` and `roots:` together, neither key, an empty list, a path with a wildcard, a path that goes out of the repository, and two roots where one is under the other. [The preconditions of `headwater check`](../interfaces/headwater-check.md#preconditions) state each refusal.

### Give the second root its shelves

A shelf of the standard package is a path under `docs`, such as `docs/decisions/**`. No shelf claims a path under `services/billing/docs` yet, so no document there has a kind. Declare a kind and a shelf for each type of document that the second root holds. These lines go under `add:` in `.headwater/overlay.yml`. They declare a decision record of the billing service, with the same sections and the same identifier scheme as the package's `decision` kind:

```yaml
add:
  identifier_schemes.decision_id.namespace: ACME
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

Keep the namespace line that your overlay already has, and do not write a second `add:` key. The recipe declares a new kind, so that `headwater new billing_decision` alone decides where a document goes. One kind can also sit on both shelves. Then each `headwater new` of that kind must name its shelf with `--shelf <name>` ([`headwater new`](../interfaces/headwater-new.md#preconditions)).

Run `headwater taxonomy resolve`. Then `headwater new billing_decision --title "<the title>"` writes a document under `services/billing/docs/decisions/`.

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

### Use `harvests` for separate taxonomies

All the roots of one corpus share one taxonomy. Two documentation sets that need different taxonomies are two corpora, each with its own lock. They meet only through `harvests`, as [distribution and federation](../spec/distribution-and-federation.md#the-tier-above-a-corpus-harvests-it) describes.

Where the two corpora are in one repository, the corpus that reads the other one names it live. The entry names the root of the other corpus, as a path from the top level of the git work tree. It also names one export that the other corpus declares. It carries no `at` and no `digest`, so you commit no export file and you update no pin. In this example the corpus at `services/billing` reads the corpus at `services/ledger`:

```yaml
# services/billing/.headwater/taxonomy.yml
harvests:
  ledger:
    corpus: services/ledger
    export: partner
    resolver: live-ledger
```

```yaml
# services/billing/.headwater/overlay.yml, under `add:`
  anchors.ledger_service: {resolver: live-ledger}

  relations.uses_service:
    family: association
    from: [design_spec]
    to:   [ledger_service]
    cardinality: many
    created_by: author
```

Do these steps:

1. Make sure that the other corpus has a current lock. Run `headwater taxonomy resolve --root services/ledger` if it does not.
2. Make sure that `services/ledger/.headwater/overlay.yml` declares a `graph_export` projection whose `profile` is the name you write under `export`.
3. Add the `harvests` entry, the anchor kind and the relation to the corpus that reads, and run `headwater taxonomy resolve --root services/billing`.
4. Write an identifier of the other corpus under the relation in a document, and run `headwater check --root services/billing --strict`.

An identifier binds when an identifier scheme of the other corpus admits it. `headwater check` then reads the other corpus and reports each identifier that the export does not carry, as `harvest.live.outside_export`. The message says whether the export withholds the document or no document holds the identifier. A change to a document of the other corpus changes the next run of `headwater check`, and you edit no file of the corpus that reads.

To read two corpora through one relation, declare one entry and one anchor kind for each, and list both anchor kinds under `to:`. Each identifier binds through the entry whose schemes admit it.

Use the live form only for a corpus in the same repository. A corpus in another repository keeps the pinned form, with `at` and `digest`, because its files are not on the disk that the check reads. One entry cannot mix the two forms, and the run refuses an entry that does. Two corpora cannot read each other, and `harvest.live.cycle` reports each entry on such a ring.

### Keep the identifiers of two corpora apart

`headwater check` finds every corpus in the repository, whichever corpus you run it in, and it compares the identifier schemes of each pair. You do not have to link two corpora first. Two schemes that can spell one identifier are the error `corpus.identifier.clash`, and the message names both corpora and both schemes. A different namespace is not always sufficient: `ACME` with the pattern `{namespace}-SVC-{slug}` and `ACME-SVC` with the pattern `{namespace}-{slug}` spell the same strings.

Do one of these steps for each finding:

1. Change the namespace or the pattern of one scheme so that no string fits both. Then run `headwater taxonomy resolve` in that corpus.
2. If one of the two is not a corpus that people read, such as a test fixture, add its path to the skip list.
3. If both schemes must stay for a time, write a dated exception.

The skip list and the exceptions are in one file, `.headwater/corpora.yml` at the top level of the git work tree. Every corpus of the repository reads the same file:

```yaml
skip:
  - tests/fixtures/
allow:
  - rule: corpus.identifier.clash
    between: [services/billing, services/legacy]
    until: 2027-06-30
    reason: accepted_deviation
    note: both keep ACME until the legacy corpus is retired
```

A `skip:` entry is a path from the top level, and it excludes each corpus at that path or under it. It is not a glob. An `allow:` entry names the two corpora by their paths from the top level. The report lists the finding under `not reported` until the `until` date.

A directory that holds `.headwater/taxonomy.yml` and no lock is the error `corpus.search.unread`, because the run cannot compare it. Run `headwater taxonomy resolve --root <that directory>`, or add the directory to the skip list.

The same rule compares a pinned export. An export states the identifier schemes of its corpus from export version 1.4. `headwater check` compares them with the schemes of your corpus, of every other pin and of every corpus that a live entry reads. In an `allow:` entry, name a pin by the path of its file from the top level. A pin whose export states no schemes is the error `harvest.pin.schemes_unstated`. Export the source again with a current engine, commit the file and pin the new digest.

When the schemes of your pins are apart, one relation can list the anchor kind of each pin under `to:`. It can list the anchor kind of a live entry there too. You then replace the one relation for each pinned source with one relation for all of them. The tagged form, with one relation for each pin, keeps working while you move. Move one pin at a time. Add its anchor kind under `to:` of the shared relation, and move the identifiers of your documents to that relation. Then remove the old relation. An identifier that a scheme of a pin spells belongs to that pin. If the pin does not hold it, the finding names the pin, and no other source binds the identifier.

## How to know it worked

- `headwater check --strict` exits 0, and it prints no `corpus.identifier.clash` and no `corpus.search.unread` finding.
- `headwater check --strict --path 'services/billing/docs/**'` prints no finding on a path under `docs`.
- `headwater generate --check` exits 0, and `.headwater/nav.yml` names documents of both roots, each by its path from the site root.
- Step 8 of the publish guide, which compares the built site with the corpus, exits 0.
