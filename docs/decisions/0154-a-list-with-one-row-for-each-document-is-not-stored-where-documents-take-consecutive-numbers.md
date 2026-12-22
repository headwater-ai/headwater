---
id: HW-DR-0154
status: current
status_since: 2026-12-14
summary: "Two pull requests that each add the next number of a shelf conflict on a stored list of its documents. The merge queue then ejects the second. Such a list is computed where it is read. The census and graph records read frozen fixture trees, and `corpus.json` and the lock record stay stored."
last_verified: 2026-12-16
title: "154 — A list with one row for each document is not stored where documents take consecutive numbers"
provenance:
  warrant: asserted
  agency: agent
  drafted_by: claude-opus-5-5
  activity: measure+draft
  evidence_basis: evidenced
relations:
  governs:
    - tools/site/export-site-src.sh
    - mkdocs/hooks/published_indexes.py
    - tools/site/build-site.sh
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

- **The tree obeys this record for the census, the graph, `docs/spec/open-questions.md`, the shelf indexes and the navigation.** The census and the graph follow it since #2406. Since the second slice of #2328, no projection writes `docs/spec/open-questions.md`. It is closed, with one heading for each anchor that a citation reaches. The shelf indexes of the numbered shelves and the navigation follow it since the amendment below.
- **Cost: the decisions folder on GitHub has no list of documents.** A reader there has the directory itself, the site, and `headwater explain`. This cost starts when the shelf index leaves the tree.
- **Cost: the records miss an engine change that only the live corpus shows.** A frozen tree holds the cases that somebody wrote down. The live corpus held 1,105 files, and some of them can hold a case that nobody wrote. CI still runs `headwater check --strict`, `headwater generate --check` and `headwater taxonomy resolve --check` over the live corpus. Each one reports a defect as a finding and not as a diff.
- **The condition that reopens this decision** is an engine regression that the frozen records passed. A recorded census or graph of the live corpus would have shown it. The first remedy is a case in the frozen tree. A stored list comes back only where no small case can show the defect.
- [HW-OBL-0273](../process/obligations/0273-no-queue-run-yet-shows-two-pull-requests-that-add-documents-land-in-consecutive-batches.md) still owes the evidence from the queue. It asks for two pull requests that each add a document and land one after the other with no hand update.

## Amendment of 2026-12-16: the shelf indexes and the navigation

**A `shelf_index` and a `site_nav` take `committed: false`.** Before this amendment, only a `graph_export` took the member. Now three kinds take it, and every other kind still refuses it, because a reader reads its file in the tree.

- **A shelf index declared so is two files at one path.** The tree holds a pointer page. The page names the shelf, says that the list is built when the site is published, and says how to build it. It names no document and no count, so a new document does not change its bytes, and `generate --check` holds it. A link to the index and the folder view on GitHub still reach a page.
- **A site navigation declared so writes nothing in the tree.** Only the site build reads it.
- **`headwater export --into <dir>` writes each projection declared `committed: false` in full, at its declared path under `<dir>`.** It writes nothing in the tree, so it cannot put the full list over the pointer page. Without `--into`, `headwater export` does what it did before.
- **The site build of this repository runs the export first.** `tools/site/export-site-src.sh` runs it into `.headwater/site-src/`, which git ignores. `mkdocs.yml` inherits the navigation from there. `mkdocs/hooks/published_indexes.py` serves each full list in place of its pointer page, at the same URL. No build step edits a tracked file.

**This repository declares seven indexes so**, one for each shelf whose files take consecutive numbers: `decisions`, `obligations`, `verified_requirements`, `acceptance_criteria`, `verifications`, `process_decisions` and `process_obligations`. The base package declares the decisions index with the specifications index, so the overlay removes that entry and declares the two again. No package version moves. `this_repository_stores_no_index_of_a_numbered_shelf_and_no_navigation` in `engine/crates/cli/tests/merge_driver.rs` reads the lock and fails when one of these comes back as a stored list.

**The decisive case is in the same file.** `two_decisions_with_consecutive_numbers_merge_with_no_attribute_and_no_driver` merges two branches that each add the next decision, with no merge attribute and no driver, and the merge is clean. Its control arm commits the two lists, and the same merge stops on exactly `.headwater/nav.yml` and `docs/decisions/README.md`.

**What still conflicts.** Each item below is a residual of this record. None of them is a list that grows by one row at the end of a numbered shelf.

- `docs/spec/README.md`, the reading order of the specification. The root README links it, and its shelf names files by slug.
- `docs/requirements/traceability.md`, one row for each requirement.
- `docs/spec/open-obligations.md`, the hand-kept register. Two new obligations in one section still conflict on it. No projection writes the file, and the ruling of 2026-12-14 does not cover it, so a process obligation records it.
- `.headwater/capture-cost.jsonl`, where git honors `merge=union` and GitHub may not. #2328 measures that in the queue.

**The default of the shipped packages still does not change.** An adopter who changes nothing keeps a stored index and a stored navigation. The member is an opt-in, and `docs/process/how-to/keep-derived-files-from-conflicting-in-parallel-pull-requests.md` names it. The overlay needs an engine that reads the member on these two kinds. So the next release of the engine is the first release that reads this repository's lock.

## Amendment of 2026-12-22: the corpus descriptor

**A repository may state that `.headwater/corpus.json` is not committed.** The engine fixes the path of the descriptor, so no `projections` entry can carry the member. The statement is `descriptor: {committed: false}` in `.headwater/taxonomy.yml` instead, and [HW-DR-0186](0186-a-repository-may-state-that-its-corpus-descriptor-is-not-committed.md) rules on it. In one point it departs from the three kinds above: `headwater generate` still writes the file in the tree. `headwater export --into <dir>` writes it under `<dir>`, as it writes every projection that states `committed: false`.

The row of the table above stands. This repository stores its own descriptor.
