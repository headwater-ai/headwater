---
id: HW-DR-0167
status: current
status_since: 2026-12-15
summary: "A heading that ends in `{#id}`, `{/* #id */}` or `<!-- #id -->` answers to that id as written, as on Docusaurus. It also answers to the GitHub anchor of its whole text. It does not answer to the slug of the text without the marker, because no renderer serves it."
last_verified: 2026-12-15
title: "A heading that ends in an explicit id answers to that id and to the anchor it had before"
provenance:
  warrant: asserted
  agency: agent
  drafted_by: claude-opus-5-5
  activity: measure+draft
  evidence_basis: evidenced
relations:
  traces_to:
    - HW-IFACE-headwater-check
---

# A heading that ends in an explicit id answers to that id and to the anchor it had before

## Context

`link.fragment.unresolved` compares the fragment of a link with the anchors of the target document. The engine derived each anchor with the rule of GitHub, from the whole heading text. Docusaurus lets an author write an explicit id at the end of a heading, as `## Setup {#install}`. A Docusaurus site serves that heading at `#install`. The engine gave it `#setup-install` alone, so each working link to `#install` was an error. [#2394](https://github.com/headwater-ai/headwater/issues/2394) reports it. The backstage trial had three such headings, and they gave all seven findings of the rule there.

`section.required.missing` had the same defect. It compared the whole heading text with the section that a kind requires, so `## Setup {#setup}` did not satisfy a contract that requires `Setup`.

Two renderers give different answers for one heading. The adjudication of #2394 read both on 2026-12-14:

- **Docusaurus**, at `v3.10.2`. Its page on heading ids documents three forms: `{#id}`, `{/* #id */}` and `<!-- #id -->`. The marker is at the end of the heading, and the renderer removes it. The id is used as written, with no slug, no change of case and no suffix for a repeat. The source agrees: `packages/docusaurus-utils/src/markdownHeadingIdUtils.ts` and `packages/docusaurus-mdx-loader/src/remark/headings/index.ts`.
- **GitHub**, through its `/markdown` endpoint. It shows the braces as text, and it serves the slug of the whole text. `## Setup {#install}` gets `setup-install`.

So for `## Setup {#install}`, `#install` works on Docusaurus, `#setup-install` works on GitHub, and `#setup` works on neither.

## Decision

**A heading that ends in an explicit id answers to that id, exactly as written, and also to the anchor it had before.** It does not answer to the slug of the text without the marker. [The contract of `headwater check`](../interfaces/headwater-check.md) states the three forms and what the engine does not read.

The engine does not know which renderer publishes a tree. Each of the two anchors works for a group of readers, and the third anchor works for no reader. Also, no link that passed before this decision fails after it, so the change needs no declaration from an adopter.

One function in `headwater-doc` reads the marker, and each reader of headings uses it. The anchor list of `fragment` adds the explicit id beside the default anchors. The id does not take a number from the default anchors, so `## One {#two}` and then `## Two` still give `#two`. `sections` accepts the whole text or the text without the marker, because a contract that `headwater infer` wrote before this decision can name the braces. `headwater infer` now proposes the text without the marker.

The engine does not read a marker in a code span, although Docusaurus does. A heading such as ``## Use `{#x}` `` shows the syntax, and an id there would be an accident of the renderer.

The edition of `link.fragment.unresolved` goes from 4 to 5, and the edition of `section.required.missing` goes from 1 to 2. Each is a change of behavior, and a warm cache must not serve a verdict of the earlier edition.

**Refused alternatives.**

- **The explicit id alone.** This is what Docusaurus does. A repository that only github.com shows would then get an error on each link to `#setup-install`, which is the anchor that works there.
- **A declaration first.** An adopter would declare the renderer, and the engine would read one rule. This is the right last state, and [#1982](https://github.com/headwater-ai/headwater/issues/1982) builds it. To wait for it leaves each Docusaurus adopter with false errors until then.
- **A note in the report for each explicit id.** The note would show on each correct Docusaurus site, and that noise is the fault that #2394 removes.

## Consequences

A link to an explicit id is not reported in a repository that only github.com shows, and there that link is dead. This is a real loss. It is bounded, because it needs an author to write a marker that GitHub shows as visible braces. The contract states it, and so does the changelog text of the change.

The way back is [#1982](https://github.com/headwater-ai/headwater/issues/1982), where an adopter declares how links are read. When it builds, an absent `anchors:` reads both forms, as this decision does. A written `anchors: github` reads the rule of GitHub alone, so the engine reports a link to an explicit id again. A written VitePress rule gives a heading its explicit id alone.

GitHub removes an HTML comment from the slug of a heading. When this decision was made, the engine kept the text of the comment, so `## Links <!-- optional -->` had a different default anchor on each side. [#2443](https://github.com/headwater-ai/headwater/issues/2443) removed that difference. The engine now removes inline HTML from the default anchor as GitHub does, so `## Links <!-- optional -->` answers to `links-`. A link to the slug of the comment's text, such as `#links----optional---`, is now reported, as it is dead on GitHub. [#2535](https://github.com/headwater-ai/headwater/issues/2535) made the same change for the section name: `section.required.missing` now reads the heading without its inline HTML, so `## Context <!-- note -->` names the section `Context`.
