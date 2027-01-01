---
id: HW-DR-0179
status: current
status_since: 2026-12-18
summary: "corpus.sites declares how one directory reads a link: the root of a leading slash, the page extension the builder adds and the anchor rule (github or vitepress). With no sites key every reading is the reading before it, so a VitePress tree passes with no link rewritten and no other tree moves."
last_verified: 2026-12-18
title: "A team declares how its site reads links and anchors, one directory at a time"
provenance:
  warrant: asserted
  agency: agent
  drafted_by: claude-opus-5-5
  activity: measure+draft
  evidence_basis: evidenced
relations:
  traces_to:
    - HW-IFACE-headwater-check
    - HW-DR-0125
    - HW-DR-0146
    - HW-DR-0141
    - HW-DR-0167
    - HW-DR-0177
    - HW-DR-0173
  governs:
    - engine/crates/graph/src/links.rs
    - engine/crates/resolve/src/sites.rs
---

# A team declares how its site reads links and anchors, one directory at a time

## Context

The engine reads a link one way. A leading `/` is the repository root, and no page extension is added. A heading answers to the GitHub anchor and to its explicit id ([HW-DR-0167](0167-a-heading-that-ends-in-an-explicit-id-answers-to-that-id-and-to-the-anchor-it-had-before.md)). A tree that GitHub shows reads its links that way. A tree that a site builder publishes often does not.

A VitePress tree reads all three differently. Its source directory is the root of `/`, so `/guide/features` is `docs/guide/features.md`. The builder adds the page extension, and it serves `/guide/features.html` from the same page. Its slug turns `## build.lib` into `#build-lib`, and GitHub gives `#buildlib`.

An adopter trial over the Vite repository at `c732677` measured the cost. Of 430 links with no scheme in `docs/`, 336 were broken paths for the engine, and each one works on the site. The trial rewrote 231 links by hand, and 103 dead fragments stayed after that. The owner ruled on 2026-12-14, on [#1982](https://github.com/headwater-ai/headwater/issues/1982), that a team declares a site root, an implied extension and an anchor rule.

## Decision

**A consumer declaration lists sites under `corpus.sites`, and each site reads the links of one directory.** A site writes three keys:

- `root`, which is required. A link that opens with `/` is read from this directory.
- `page_extension`, such as `.md`. Where it is absent, no extension is added.
- `anchors`, which is `github` or `vitepress`. Where it is absent, a heading answers to the anchors of [HW-DR-0167](0167-a-heading-that-ends-in-an-explicit-id-answers-to-that-id-and-to-the-anchor-it-had-before.md).

**The site that holds the citing document decides how a path is read.** Under a site, a leading `/` is the site root, and it replaces the repository root. So under `root: docs`, `/docs/guide/x.md` is broken, as it is on the site. A relative path joins the directory of the citing document under any site.

Where the site declares a page extension, each reading tries the page form first and the path as written second. A path that ends in `/` tries `index` with the extension. A path that ends in `.html` tries the extension in its place. Any other path that does not end in the extension tries the path with the extension added. The page form is first because `guide.md` can stand beside a directory `guide/`. The directory would bind first, and the fragment of the link would go unread. The percent-decoded reading takes the same forms, and either reading still binds a link (the module comment of `engine/crates/graph/src/links.rs` states the two readings).

**The site that holds the target document decides its anchors**, because an anchor is an `id` on the target's page. A document under no site keeps the default reading for its paths and for its anchors. So a link from a plain directory into a VitePress site resolves against VitePress anchors, and a link back resolves against the default ones.

The three states of `anchors` are the ones that [HW-DR-0167](0167-a-heading-that-ends-in-an-explicit-id-answers-to-that-id-and-to-the-anchor-it-had-before.md) fixed:

- Absent: the GitHub anchor, and each explicit id added after the list.
- `github`: the GitHub anchor alone. A link to `#install` under `## Setup {#install}` is reported, and `#setup-install` resolves.
- `vitepress`: the slug of `@mdit-vue/shared` 2.1.3, which VitePress 1.6 passes to markdown-it-anchor 9.2.0. A heading that ends in `{#id}` answers to `id` alone.

The VitePress id takes a place in heading order, as markdown-it-anchor gives it. So `## A {#x}` and then `## X` give `x` and `x-1`. That is not the order of HW-DR-0167, where an id is added after the list and takes no number. Only the brace form is an id under `vitepress`, because markdown-it-attrs reads it. VitePress shows `{/* #id */}` as text and drops `<!-- #id -->` as a comment.

**The engine refuses a declaration it cannot read, and it stops at load.** Each refusal names the key and the value. The engine refuses:

- a `sites` value that is not a list of mappings, or an empty list
- an unknown key in a site
- a site with no `root`
- a root that is absolute, climbs out or holds a wildcard
- a root that leads out through a symbolic link ([HW-DR-0141](0141-a-configured-path-is-judged-by-where-its-symbolic-links-lead-and-one-that-leads-out-of-the-repository-is-refused.md))
- two sites that are equal or nested
- a site that neither holds nor lies under a corpus root
- a page extension that is not `.` and letters or digits, or that is `.html`
- an anchor rule other than `github` and `vitepress`

**With no `sites` key, the engine reads as it read before.** The findings, their text, the `compared` counts, the cache keys and the rule editions do not change. So no rule edition goes up. A rule that reads links or anchors adds a `sites` line to its cache key where a site is declared, and only there. No key of an earlier engine has that line, so a warm cache never serves a verdict from before the declaration. The line also follows a change of `anchors`, which moves no binding.

`check --fix` after a folder move reads a destination through the same sites. It asks the claim store about each page form, and it writes a rooted destination from the site root. Its self-check binds the result as the bind does.

**Refused alternatives.**

- **One sentence on the first finding and in the tutorial, and no key.** This costs fewer engine lines. It leaves an adopter the 231 rewrites, and 103 dead fragments after them. It also raises `link.path.unresolved` to a new edition, which moves every recorded fixture of that rule.
- **A key in the taxonomy.** Which builder publishes a tree is a fact about the repository, and a hub cannot know it. That is the reason [HW-DR-0146](0146-a-shelf-path-that-opens-with-root-is-read-from-the-corpus-root.md) gives for a shelf path. The declaration is read from the consumer declaration, and it is not a source of the lock.
- **One mapping for the whole corpus.** [HW-DR-0125](0125-a-monorepo-is-one-corpus-whose-declaration-lists-several-roots-under-one-lock.md) makes a monorepo one corpus with several roots, and two roots can be two sites.
- **A site root and an extension, with no anchor rule.** A simulation over the Vite `docs/` tree took the dead fragments from 24 to 127 with GitHub anchors. With VitePress anchors, it took them to 18.

## Consequences

An adopter on VitePress declares one site and rewrites no link. The 2026-12-14 simulation over Vite `docs/` gives 0 broken paths of 430 links, and 18 dead fragments of 294 compared. The 18 are in two old blog posts that cite headings a later guide removed. The simulation is a regular expression over all Markdown, and it is not the engine, so it is evidence and not a gate.

`headwater site` does not read `corpus.sites`. Its own site root is the corpus root. `headwater survey` reads no declaration by design ([HW-DR-0173](0173-a-repository-with-no-setup-gets-its-broken-links-from-one-verb-that-writes-nothing.md)), so on a VitePress tree it still reports the links that a declared site passes. Since 2027-01-01, the `.headwater/corpus.json` descriptor states each declared site in its `sites` member (#2550).

An engine older than this one ignores an unknown key under `corpus:`, so it reads a `sites` block as nothing. An adopter who declares a site raises `engine:` to the release that reads it.

These readings are limits that no key expresses:

- VitePress `rewrites`, `base`, a `public/` directory and a custom `markdown.anchor.slugify`.
- A page that a script copies into the site before the build. Run the copy step before `headwater check`.
- Two headings with one `{#id}`, which fail a VitePress build. The engine gives no finding and no suffix for them.
- The routing of other builders, such as Docusaurus.

**The condition that reopens the first refused alternative.** A site passes on its own builder. Under a declared site it still shows `link.path.unresolved` or `link.fragment.unresolved` findings, from a reading that the three keys cannot express. Then the remediation of that finding names the limit in one sentence.
