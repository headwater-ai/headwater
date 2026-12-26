---
id: HW-DR-0200
status: draft
status_since: 2026-12-26
summary: "A proposal that waits for the owner: `noindex` on the probe group, 313 of 904 sitemap URLs, and none on the obligation records. The Search Console figures of each shelf are not read yet, and nothing is carried out."
last_verified: 2026-12-26
title: "Which record shelves of the published site a search engine is asked to index"
provenance:
  warrant: asserted
  agency: agent
  drafted_by: claude-opus-5-6
  activity: measure+draft
relations:
  traces_to:
    - HW-DR-0016
    - HW-DR-0037
    - HW-DR-0048
    - HW-DR-0107
    - HW-DR-0197
---

# Which record shelves of the published site a search engine is asked to index

## Context

**This record is a draft that waits for the owner.** It proposes one answer, it sets out the others, and it carries nothing out. [#2795](https://github.com/headwater-ai/headwater/issues/2795) asks the question.

**The site offers four shelves of records to search engines.** The obligation records list the known gaps of Headwater. The probes, their runs and their results record the experiments of the project. The live sitemap listed 904 URLs on 2026-12-26, and 559 of them are on these four shelves. None of the four carries a robots `noindex`.

**[HW-DR-0107](0107-the-process-shelves-stay-published-in-a-labeled-section-of-the-site-that-a-search-engine-does-not-index.md) answered this question for the process shelves only.** They stay published, and each of their pages carries `noindex`. That record says nothing about the four shelves here, which are on the product side of the site.

**What the four shelves hold.** The sitemap column counts the live file of 2026-12-26, and includes the index page of each shelf. The other columns count the tree at commit `83cd2e0e8`, and leave the index pages out of the record count and the median. A link is an inline Markdown link outside code. A product document is a file under `docs/` that is not on one of the four shelves, under `docs/process/` or under `docs/reviews/`. The decisions shelf is there for comparison, and its row leaves out the links from one page of that shelf to another.

| Shelf | Sitemap URLs, of 904 | Records | Links in from product documents | Documents that link | Pages linked | Median words |
|---|---|---|---|---|---|---|
| Obligation records | 246 | 245 | 553 | 132 | 231 | 474 |
| Probe runs | 120 | 119 | 18 | 4 | 17 | 15,594 |
| Probe results | 120 | 119 | 24 | 6 | 23 | 2,281 |
| Probes | 73 | 72 | 8 | 4 | 6 | 503 |
| Decision records | 186 | 185 | 612 | 92 | 163 | 1,012 |

**What Search Console said about the whole site.** [The reading of 2026-12-26](https://github.com/headwater-ai/headwater/issues/2783#issuecomment-8089341043) is the source of each number in this paragraph. Google had 590 pages in its index and 448 outside it. Of the 448, Google had discovered 232 and not read them, and the ten examples shown are all decision records. It had read 75 more and not indexed them. Among the examples of those 75, most were probe runs, obligation records and similar records. From 25 September to 24 December 2026, the site had 498 impressions and 3 clicks. The reading lists five repairs in order of expected effect. Links from other sites come first, and this question comes fourth.

**What nobody has read yet.** The figures for each shelf are visible only in the Search Console account of the owner. No agent can read them, and nobody had read them when this draft was written. The ruling waits for them. "Not read" is not zero.

| Reading | Where, in Search Console | Value |
|---|---|---|
| 1 | Performance, page contains `headwater.tools/obligations/`: clicks, impressions, average position | not read |
| 2 | Performance, page contains `headwater.tools/probe-runs/`: the same three | not read |
| 3 | Performance, page contains `headwater.tools/probe-results/`: the same three | not read |
| 4 | Performance, page contains `headwater.tools/probes/`: the same three | not read |
| 5 | Indexing, export of "Discovered – currently not indexed": rows on each shelf, of the rows exported | not read |
| 6 | Indexing, export of "Crawled - currently not indexed": rows on each shelf, of the rows exported | not read |
| 7 | Indexing, export of the indexed pages: rows on each shelf, of the rows exported | not read |

Readings 1 to 4 use search type Web and the dates 2026-09-25 to 2026-12-24, the window of the site totals above. The host name stays in the filter, because `/obligations/` alone also matches `/process/obligations/`. In addition, 17 old `/obligations/` URLs now redirect to `/process/obligations/`, and `site/_redirects` lists them. Their figures do not belong to this shelf.

**Google advises against `noindex` as a way to save crawl time.** [Its guide to the crawl budget](https://developers.google.com/crawling/docs/crawl-budget), read on 2026-12-27, says:

> Don't use noindex, as Google will still request, but then drop the page when it sees a noindex meta tag or header in the HTTP response, wasting crawling time.

The guide is for sites of a million pages, and for sites of 10,000 pages that change daily. It is also for sites with a large portion of their URLs in the "Discovered - currently not indexed" state. So `noindex` decides which pages Google shows. No source read for this draft says that it brings the 232 waiting pages forward.

## Decision

**This section is a proposal, and the owner has not ruled.** The ruling is one letter, A, B, C or D, given after the readings. B, C and D also need a yes or no to the send that Consequences describes.

**The proposal is C: `noindex` on the probes, their runs and their results, and no change to the obligation records.** All of these pages stay published, and each link to them still lands. Three grounds hold without a figure from Search Console:

- **The obligation records are the public list of known gaps, and an adopter needs that list.** The footer of the hand-built pages and of the generated pages links to it. Product documents link to 231 of its 246 pages.
- **The probe runs are raw logs.** The 119 records hold about 4.0 million words, and the longest holds 137,617. The 185 decision records hold about 217,000 words. Product documents link to 17 of the 120 pages. No hand-built page links to any of the three probe shelves.
- **The three probe shelves are already one group in the shelf switcher.** So the split is one that a reader of the site already sees.

**The options.** In each option but E, every page stays at its URL.

| | Option | Sitemap URLs asked out of the index | What a reader who follows a link meets | Other cost |
|---|---|---|---|---|
| A | Keep all four shelves indexed | 0 | No change | A search can still take a new user to a raw log |
| B | `noindex` on all four | 559 | The page, below a notice that is false until the template changes | Asks search engines to drop the list of known gaps, and moves the obligation records out of their group |
| C | `noindex` on the probes, runs and results | 313 | The page, below the same notice until the template changes | Moves the Probes tab out of "Reference" into a section of its own |
| D | `noindex` on the obligation records, runs and results | 486 | As B | Splits the probe group, and leaves the probes indexed without their runs and results |
| E | Take the four shelves off the site | 559 | A dead link, or a page on GitHub, for the 603 links from product documents | Conflicts with [HW-DR-0016](0016-public-presence.md), which makes the site a projection of the corpus |
| F | Leave the shelves out of the sitemap, with no `noindex` | 0 | No change | Needs a typed list, which [HW-DR-0048](0048-the-served-sitemap-is-derived-from-the-served-directory.md) forbids, and the pages stay open to indexing |
| G | Refuse the shelves in `robots.txt` | 0 | No change | A blocked page can stay in an index through links to it, and a crawler never sees a `noindex` on it |

**E, F and G are refused in this proposal.** HW-DR-0107 refused E for the process shelves, where 17 product documents linked to them. Here 132 product documents link to the obligation records alone. F breaks the rule that the served pages decide the sitemap. G is the route that the Google guide gives for pages that Google must never crawl. The same guide says that Google does not shift the freed crawl time to other pages unless the site is already at its crawl limit.

**Which readings argue against C:**

- If reading 2, 3 or 4 shows a click, or a query that a new user types, C removes a page that somebody finds. That argues for A.
- If reading 1 shows that search brings nobody to the obligation records, search gives no ground to keep them indexed. The known-gaps ground then stands alone, and the owner weighs it against B and D.
- If readings 5 and 6 show few rows on the probe shelves, those shelves are not what fills the two lists. Then C has only its other ground, that a raw log is a poor first page for a new user.

This record states no threshold for any of these. The owner weighs the figures.

**The records this rests on.** [HW-DR-0037](0037-q37-which-parts-of-the-site-are-hand-built-and-which-are-a-projection-of-this-corpus.md) puts all four shelves in the generated half of the site, and no option moves that line. Option A amends no record. B, C and D amend two consequences of HW-DR-0107: the notice on each `noindex` page, and the layout with five group tabs in "Reference". This draft therefore declares no amendment yet, because the ruling decides whether there is one. [The ruling on the tone of the hand-built pages](0050-q50-where-the-visual-register-of-the-hand-built-pages-lives.md) was read for this draft and does not bear on it.

## Consequences

**Nothing changes when this draft is read.** The overlay, the template, the sitemap and each page stay as they are. A ruling moves this record to `current`, with the readings in place of each "not read".

**The gain from C is not proven.** The Search Console reading says that the benefit of this repair is less certain than that of the three repairs above it. A smaller index is a choice about which pages a new user meets. It is not a promise of more visitors.

**A change that carries out B, C or D touches four places:**

- `.headwater/overlay.yml`, where `noindex` is a property of a whole section of `site_nav`. The probe group can become a section as it stands. The obligation records are one shelf inside "Decisions and evidence", so B and D must take them out of that group.
- `mkdocs/overrides/main.html`, where the notice says "You do not need them to use Headwater" and the row has the tint of a process page. Both must be true of the shelf that carries them.
- `tools/site/check-site-noindex.py` and its fixtures, which require that notice on each page of a `noindex` section.
- `DEVELOPING.md`, which says that "Excluded by noindex tag" in Search Console names a page under `/process/`.

The robots meta, the sitemap and the engine need no change, because each one already reads the section.

**Carrying out B, C or D also sends URLs to search engines.** [HW-DR-0197](0197-the-sitemap-states-the-date-of-the-last-commit-to-the-source-of-a-page-and-a-deploy-tells-the-indexnow-engines-which-dates-moved.md) sends each URL that is gone from the sitemap to Bing and the other IndexNow engines at the next production deploy. That is up to 559 URLs for B, 313 for C and 486 for D. That record leaves a send of every URL to the owner. So the ruling must also say yes or no to this send, and no deploy carries the change before that answer.

**This opens again** after a ruling if a later reading shows that new users arrive on a shelf that carries `noindex`. It also opens again if the project publishes a new shelf of records, because no rule asks this question of a new shelf.
