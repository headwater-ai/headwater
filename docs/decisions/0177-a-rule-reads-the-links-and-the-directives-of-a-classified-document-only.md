---
id: HW-DR-0177
status: current
status_since: 2026-12-18
summary: "The three link rules and the suppression directives read classified documents only. An untyped or generated file under the root has no link read and no directive honored, with or without front matter. The owner accepted the cost: a broken link in an unclassified file goes unreported."
last_verified: 2026-12-18
title: "A rule reads the links and the directives of a classified document only"
provenance:
  warrant: asserted
  agency: agent
  drafted_by: claude-opus-5-5
  activity: measure+draft
  evidence_basis: evidenced
relations:
  governs:
    - engine/crates/graph/src/links.rs
    - engine/crates/check/src/suppression.rs
  traces_to:
    - HW-IFACE-headwater-check
    - HW-DR-0148
    - HW-DR-0168
    - HW-DR-0173
    - HW-OBL-0129
---

# A rule reads the links and the directives of a classified document only

## Context

The census parses the body of a file only where a front-matter block loads. Before this decision, the link binder and the directive reader then took every row with a parsed body, typed or not. So the set of files that the link rules read was the set of files with front matter, and not the set of classified documents.

On 2026-12-14 this was measured on a scratch corpus with two untyped files that had one body. The file with foreign front matter (`layout: home`, from a site generator) got a `link.path.unresolved` and a `link.fragment.unresolved` finding. Its twin with no front matter got none. The coverage line said `2 seen, 0 classified, 0 checked` for both. A directive in the first file hid a finding, and the same directive in the second file was never read ([#1983](https://github.com/headwater-ai/headwater/issues/1983)).

The comment on the binder said that this was on purpose: "a link in an untyped file still points somewhere". But the result depended on a detail that no adopter controls, and "0 checked" was false for the files with front matter.

The owner ruled on the issue on 2026-12-14 ("all as recommended"). Links are read only in classified documents, and the owner accepted the cost. On 2026-12-16 the issue took a second clause: directives are read in the same set of files as the link rules.

## Decision

`link.path.unresolved`, `link.fragment.unresolved` and `link.identifier.mismatch` read the links of each classified document, and of no other file. A classified document is a census row whose outcome is `typed`, which is the set that the coverage line counts as classified. The engine reads no link in an untyped file, with or without front matter, and no link in a generated file.

The engine reads a suppression directive in the same set: each classified document, and each path that a language regime lists outside the corpus root. A directive in an untyped or generated file under the root suppresses nothing. The engine does not report it as refused, because the engine does not read it.

The targets do not change. A link from a classified document to an untyped file, to a file that is not Markdown or to a file outside the root binds as before. A fragment is compared where the engine holds the headings of the target, so a dead fragment into an untyped file with front matter is still a finding on the classified document that holds the link.

The filter is in one place for the links, `links::bind`, so the three rules, the `compared` counts, the cache key of the links and the graph section's count of unresolved links move together.

**The refused alternative** was to read every Markdown file under the root, with or without front matter. That gives one population too, but an adopter with an untyped tree gets hundreds of errors on files that nobody brought into the corpus.

## Consequences

A broken link in an unclassified file goes unreported, and a directive in an unclassified file does nothing. The census row of such a file is the whole report on it. The remedies are four:

- Type the file.
- Run `headwater survey`, which reads the links of every tracked Markdown file and needs no corpus ([HW-DR-0173](0173-a-repository-with-no-setup-gets-its-broken-links-from-one-verb-that-writes-nothing.md)).
- Name a control for `census.document.untyped` or `census.front_matter.missing`, so that the file itself is a finding ([HW-DR-0148](0148-an-engine-rule-can-run-only-where-a-control-names-it.md), [HW-DR-0168](0168-an-entry-the-census-could-not-read-is-an-error-on-the-second-ground-and-an-exclusion-wins-over-what-the-walk-found.md)).
- Name the file under `corpus.exclude`, where nobody means to read it.

The three link rules took a new edition: `link.path.unresolved` 4, `link.identifier.mismatch` 3 and `link.fragment.unresolved` 8. On this repository no figure moved, because neither of its two untyped files has front matter and no generated file has a parsed body.

The n8n worked example had a no-shelf arm that reported one `link.path.unresolved` finding and exited 1. That arm now reports nothing and exits 0. It is the accepted cost on a real corpus, and the census controls above are its remedy.

`HW-OBL-0129` stays open. An untyped file stays a census row, and this decision does not make it a finding.

A probe result's readers come from the bound links, so an untyped page with front matter no longer counts as a reader of a probe result. No such page is in this repository.
