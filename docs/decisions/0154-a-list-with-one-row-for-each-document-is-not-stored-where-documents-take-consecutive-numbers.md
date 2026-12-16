---
id: HW-DR-0154
status: current
status_since: 2026-12-14
summary: "Two pull requests that each add the next number of a shelf conflict on a stored list of its documents. The merge queue then ejects the second. Such a list is computed where it is read. The census and graph records read frozen fixture trees, and `corpus.json` and the lock record stay stored."
last_verified: 2026-12-14
title: "154 — A list with one row for each document is not stored where documents take consecutive numbers"
provenance:
  warrant: asserted
  agency: agent
  drafted_by: claude-opus-5-5
  activity: measure+draft
  evidence_basis: evidenced
relations:
  traces_to:
    - HW-DR-0049
    - HW-PD-0020
    - engine/crates/census/tests/fixtures.rs
    - engine/crates/graph/tests/fixtures.rs
---

# 154 — A list with one row for each document is not stored where documents take consecutive numbers

## Context

[HW-DR-0049](0049-a-corpus-wide-fold-is-derived-and-never-stored.md) rules that a stored artifact holds one record for each entity and no total. That rule stops a merge that is wrong and reports nothing. It does not stop a merge that reports a conflict. Two branches that each add the next decision write two different rows at one position, and git cannot order them.

A clone can resolve that conflict with `headwater generate`. The merge queue cannot, because GitHub merges on the server and runs no producer ([HW-PD-0020](../process/decisions/0020-merges-go-through-the-github-merge-queue-one-squash-commit-per-pull-request.md)). So the queue ejects the second pull request. A person then merges `main` into it and waits for each check again. [#2328](https://github.com/headwater-ai/headwater/issues/2328) records the ejections of 2026-12-07 and 2026-12-08.

**The lists move for every document.** From 2026-11-14 to 2026-12-14, 43 of the 235 commits on `main` added a governed document. The recorded census and `.headwater/nav.yml` moved in 43 of those 43. The recorded graph moved in 24, and `docs/decisions/README.md` moved in 31.

The issue gave the owner three options: do not store the lists, store one file for each row, or accept the ejections with a script. On 2026-12-14 [the owner chose the first one](https://github.com/headwater-ai/headwater/issues/2328#issuecomment-7696119068). The owner accepted the two costs that this record states below.

## Decision

**A file with one row for each document is not stored where two of those documents can take consecutive numbers.** The list is computed where a reader needs it. This extends HW-DR-0049. That record lets an artifact keep one record for each entity. This record removes that permission where the entities are the documents of a numbered shelf.

| file | what this record rules |
|---|---|
| the recorded census and the recorded graph of this repository, `corpus.census` and `corpus.graph` | not stored |
| the index of a shelf whose documents take consecutive numbers | not stored as a list |
| `.headwater/nav.yml`, the site navigation | not stored |
| `docs/spec/open-questions.md`, one heading for each decision | not stored as a list that grows with the shelf |
| `.headwater/corpus.json`, the corpus descriptor | **stored** |
| `engine/crates/lock/fixtures/corpus.lock`, the recorded lock | **stored** |

**The two stored files are not lists of documents.** The descriptor holds one entry point for each shelf, the projections and the digest of the lock. The recorded lock holds the digests of the taxonomy sources. A new document moves neither file. Both move with a taxonomy change, and two taxonomy changes conflict on `.headwater/taxonomy.lock` in any case. The issue named both files, so this departs from its list and keeps its purpose. To remove the descriptor also costs an agent in a cold clone the one file that names each shelf.

**The census and graph records read frozen trees.** `walk.census` records each outcome of the census over `engine/crates/census/fixtures/walk/`. `graph.report` and `graph.rows` record each class of edge and each resolver of the graph crate over `engine/crates/graph/fixtures/graph/`. The live corpus still runs through both crates in their tests. Those tests assert floors and properties: the size of the corpus, the order of the rows, and one class for each edge half. `no_recorded_fixture_lists_the_documents_of_this_repository` fails when a recorded file names the documents of this repository one by one.

**The default of the shipped packages does not change.** An adopter's index stays stored. A shelf that names its documents by a slug keeps its stored index here, because two slugs are rarely neighbors.

## Consequences

- **This record rules on more files than the tree obeys.** The census and the graph follow it. Since the second slice of #2328, `docs/spec/open-questions.md` follows it too. No projection writes that page now. It is closed, with one heading for each anchor that a citation reaches. The shelf indexes and the navigation are still stored, and #2328 holds that work. Two pull requests that each add a decision still conflict on those files.
- **Cost: the decisions folder on GitHub has no list of documents.** A reader there has the directory itself, the site, and `headwater explain`. This cost starts when the shelf index leaves the tree.
- **Cost: the records miss an engine change that only the live corpus shows.** A frozen tree holds the cases that somebody wrote down. The live corpus held 1,105 files, and some of them can hold a case that nobody wrote. CI still runs `headwater check --strict`, `headwater generate --check` and `headwater taxonomy resolve --check` over the live corpus. Each one reports a defect as a finding and not as a diff.
- **The condition that reopens this decision** is an engine regression that the frozen records passed. A recorded census or graph of the live corpus would have shown it. The first remedy is a case in the frozen tree. A stored list comes back only where no small case can show the defect.
- [HW-OBL-0273](../process/obligations/0273-no-queue-run-yet-shows-two-pull-requests-that-add-documents-land-in-consecutive-batches.md) still owes the evidence from the queue. It asks for two pull requests that each add a document and land one after the other with no hand update.
