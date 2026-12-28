---
id: HW-HOW-read-another-corpus-in-the-same-repository
status: current
status_since: 2026-12-24
summary: "One corpus cites the documents of a second corpus in the same git repository, with no committed file to update. `headwater check` reports two corpora that can spell one identifier."
last_verified: 2026-12-24
title: "Read another corpus in the same repository"
provenance:
  warrant: asserted
  agency: agent
  drafted_by: claude-fable-5-2
  activity: measure+draft
  evidence_basis: evidenced
relations:
  traces_to:
    - HW-DR-0127
    - HW-IFACE-headwater-check
---

# Read another corpus in the same repository

**Audience:** an adopter of Headwater whose repository holds two corpora, each with its own `.headwater` directory. Documents of one corpus cite documents of the other.

A **harvest** is one entry under `harvests:` in `.headwater/taxonomy.yml`. It names another corpus, and your documents can then cite the documents of that corpus by their identifiers. A **pin** is a harvest that reads a committed copy of the other corpus. It carries `at` and `digest`, the two values that identify that copy.

This guide is for two corpora in one git repository. There a harvest needs no pin, because `headwater check` reads the files of the other corpus on the disk. The guide uses a corpus at `services/billing` that reads a corpus at `services/ledger`. Use your own paths in their place.

## Before you start

- Engine 0.8.7 or later. Run `headwater --version` to read yours.
- Two corpora in one git repository, each with its own `.headwater/taxonomy.yml`. Two documentation sets that can share one taxonomy are one corpus, and [Govern a monorepo as one corpus](govern-a-monorepo-as-one-corpus.md) is the guide for them.
- A document kind in the corpus that reads, such as `design_spec`, whose documents cite the other corpus.

## Steps

### Read the other corpus live

An **export** is the set of documents that a corpus lets other corpora read. The corpus declares it as a `graph_export` projection in its overlay, and the `profile` of the projection is the name of the export. In this guide, each overlay is the file `.headwater/overlay.yml` of its corpus. If an overlay is a block of `.headwater/taxonomy.yml`, write its lines in that block, four spaces further in ([the two forms of the overlay](../spec/distribution-and-federation.md#consuming)).

The corpus that reads the other one names it in a harvest. The entry names the root of the other corpus, as a path from the top level of the git work tree. It also names one export that the other corpus declares. It carries no `at` and no `digest`, so you commit no export file and you update no pin. This guide calls such a harvest a **live entry**. In this example the corpus at `services/billing` reads the corpus at `services/ledger`:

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

The second block declares an **anchor kind**, `ledger_service`. An anchor kind is a type of target outside your corpus that a relation can name. Here the target is a document of the ledger corpus. A **resolver** is the part of the engine that finds the targets of one anchor kind. You choose the name under `resolver`. Write the same name in the harvest and in the anchor kind, because that name connects them.

Do these steps:

1. Make sure that the other corpus has a current lock. Run `headwater taxonomy resolve --root services/ledger` if it does not.
2. Make sure that `services/ledger/.headwater/overlay.yml` declares a `graph_export` projection whose `profile` is the name you write under `export`.
3. Add the `harvests` entry, the anchor kind and the relation to the corpus that reads, and run `headwater taxonomy resolve --root services/billing`.
4. Write an identifier of the other corpus under the relation in a document, and run `headwater check --root services/billing --strict`.

An identifier binds when an identifier scheme of the other corpus admits it. `headwater check` then reads the other corpus and reports each identifier that the export does not carry, as `harvest.live.outside_export`. The message says whether the export withholds the document or no document holds the identifier. A change to a document of the other corpus changes the next run of `headwater check`, and you edit no file of the corpus that reads.

To read two corpora through one relation, declare one entry and one anchor kind for each, and list both anchor kinds under `to:`. Each identifier binds through the entry whose schemes admit it.

Use a live entry only for a corpus in the same repository. A corpus in another repository keeps its pin, with `at` and `digest`, because its files are not on the disk that the check reads. One entry cannot mix the two forms, and the run refuses an entry that does. Two corpora cannot read each other, and `harvest.live.cycle` reports each entry on such a ring.

### Keep the identifiers of two corpora apart

`headwater check` finds every corpus in the repository, whichever corpus you run it in, and it compares the identifier schemes of each pair. You do not have to link two corpora first. Two schemes that can spell one identifier are the error `corpus.identifier.clash`. The message names both corpora and both schemes. A different namespace is not always sufficient: `ACME` with the pattern `{namespace}-SVC-{slug}` and `ACME-SVC` with the pattern `{namespace}-{slug}` spell the same strings.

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

### Keep the identifiers of a pin apart too

The same rule compares the committed export file of a pin. An export file states the identifier schemes of its corpus from export version 1.4. `headwater check` compares them with the schemes of your corpus, of every other pin and of every corpus that a live entry reads. In an `allow:` entry, name a pin by the path of its file from the top level. A pin whose export file states no schemes is the error `harvest.pin.schemes_unstated`. Export the source again with a current engine, commit the file and pin the new digest.

When the schemes of your pins are apart, one relation can list the anchor kind of each pin under `to:`. It can list the anchor kind of a live entry there too. You then replace the one relation for each pinned source with one relation for all of them. The older arrangement, with one relation for each pin, keeps working while you move. Move one pin at a time. Add its anchor kind under `to:` of the shared relation, and move the identifiers of your documents to that relation. Then remove the old relation. An identifier that a scheme of a pin spells belongs to that pin. If the pin does not hold it, the finding names the pin, and no other source binds the identifier.

## How to know it worked

- `headwater check --root services/billing --strict` exits 0.
- That run prints no `harvest.live.outside_export`, no `harvest.live.unread` and no `harvest.live.cycle` finding.
- That run prints no `corpus.identifier.clash` and no `corpus.search.unread` finding.
- After you change a document of `services/ledger`, the next run of `headwater check --root services/billing` reads the change, and you committed no file under `services/billing` for it.
