---
id: HW-DR-0200
status: current
status_since: 2026-12-27
summary: "`noindex` goes on the probes, their runs and their results, 313 of the 904 URLs in the sitemap of 2026-12-26. The obligation records stay listed as the public list of known gaps. IndexNow is not told about a page that is still served with `noindex`."
last_verified: 2026-12-27
title: "The probes, their runs and their results stay published and carry noindex, and the obligation records stay listed in search"
provenance:
  warrant: accepted
  agency: agent
  drafted_by: claude-opus-5-6
  activity: measure+draft
  accepted_by: j.baxter
relations:
  constrains:
    - HW-DR-0107
    - HW-DR-0197
  traces_to:
    - HW-DR-0016
    - HW-DR-0037
    - HW-DR-0048
---

# The probes, their runs and their results stay published and carry noindex, and the obligation records stay listed in search

## Context

**[#2795](https://github.com/headwater-ai/headwater/issues/2795) asks which record shelves of the site a search engine is asked to index.** This record gives the ruling of the owner on 2026-12-27, the options, and the measurements behind them.

**The site offers four shelves of records to search engines.** The obligation records list the known gaps of Headwater. The probes, their runs and their results record the experiments of the project. The live sitemap listed 904 URLs on 2026-12-26, and 559 of them were on these four shelves. None of the four carried a robots `noindex` on that day.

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

**What nobody had read at the ruling.** The figures for each shelf are visible only in the Search Console account of the owner, and no agent can read them. The owner ruled on 2026-12-27 on the grounds in this record, and nobody had read these seven at that time. The owner asked whether they can come after the ruling, and they do. The table shows the state at the ruling. "Not read" is not zero.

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

**A later reading is still useful, and its date matters.** The window of readings 1 to 4 ends on 2026-12-24, before the change. So a later reading of that window still shows the time before it. Readings 5 to 7 show the state on the day of the export. An export after the deploy does not show the time before the change, so each of the three needs its date beside it.

**Google advises against `noindex` as a way to save crawl time.** [Its guide to the crawl budget](https://developers.google.com/crawling/docs/crawl-budget), read on 2026-12-27, says:

> Don't use noindex, as Google will still request, but then drop the page when it sees a noindex meta tag or header in the HTTP response, wasting crawling time.

The guide is for sites of a million pages, and for sites of 10,000 pages that change daily. It is also for sites with a large portion of their URLs in the "Discovered - currently not indexed" state. So `noindex` decides which pages Google shows. No source read for this record says that it brings the 232 waiting pages forward.

## Decision

**The probes, their runs and their results carry `noindex`, and the obligation records do not.** The owner ruled option C on 2026-12-27, and ruled on IndexNow as the text below quotes. An agent wrote the rest of this record from those two answers. All of these pages stay published, and each link to them still lands. Three grounds hold without a figure from Search Console:

- **The obligation records are the public list of known gaps, and an adopter needs that list.** The footer of the hand-built pages and of the generated pages links to it. Product documents link to 231 of its 246 pages.
- **The probe runs are raw logs.** The 119 records hold about 4.0 million words, and the longest holds 137,617. The 185 decision records hold about 217,000 words. Product documents link to 17 of the 120 pages. No hand-built page links to any of the three probe shelves.
- **The overlay already declared the three probe shelves as one group.** The nav shows a link to the probes alone, because the runs and the results are outside the corpus. This ruling splits no group.

**IndexNow is not told about the pages that this ruling hides.** The words of the owner are "I assume not unless there is some online guidance about it". The [FAQ of IndexNow](https://www.indexnow.org/faq), read on 2026-12-27, names `noindex` once. It lists "404 errors, robots.txt blocks, or noindex tags" among the reasons that a submitted URL may not be indexed. It gives no instruction to submit a live page that gained the tag. It does say "You should submit redirected URLs and pages that return HTTP 404 or HTTP 410 status codes". The protocol page does not contain the word. The help pages of Bing were not read. So no guidance to send was found, and the condition of the owner is not met.

**The rule covers every such page, and not only these shelves.** `tools/site/indexnow.py` sends a URL that is gone from the sitemap, unless the deploy still serves a page there and that page carries `noindex`. It reads the served page, so it holds no list of shelves. A deleted, moved or redirected page has no page there, and it is still sent.

**The options.** In each option but E, every page stays at its URL.

| | Option | Sitemap URLs asked out of the index | What a reader who follows a link meets | Other cost |
|---|---|---|---|---|
| A | Keep all four shelves indexed | 0 | No change | A search can still take a new user to a raw log |
| B | `noindex` on all four | 559 | The page, below a notice that must be true for each shelf | Asks search engines to drop the list of known gaps, and moves the obligation records out of their group |
| C | `noindex` on the probes, runs and results | 313 | The page, below a notice of its own | Moves the Probes tab out of "Reference" into a section of its own |
| D | `noindex` on the obligation records, runs and results | 486 | As B | Splits the probe group, and leaves the probes indexed without their runs and results |
| E | Take the four shelves off the site | 559 | A dead link, or a page on GitHub, for the 603 links from product documents | Conflicts with [HW-DR-0016](0016-public-presence.md), which makes the site a projection of the corpus |
| F | Leave the shelves out of the sitemap, with no `noindex` | 0 | No change | Needs a typed list, which [HW-DR-0048](0048-the-served-sitemap-is-derived-from-the-served-directory.md) forbids, and the pages stay open to indexing |
| G | Refuse the shelves in `robots.txt` | 0 | No change | A blocked page can stay in an index through links to it, and a crawler never sees a `noindex` on it |

**E, F and G were refused.** HW-DR-0107 refused E for the process shelves, where 17 product documents linked to them. Here 132 product documents link to the obligation records alone. F breaks the rule that the served pages decide the sitemap. G is the route that the Google guide gives for pages that Google must never crawl. The same guide says that Google does not shift the freed crawl time to other pages unless the site is already at its crawl limit. So `robots.txt` still allows every page, because a crawler must fetch a page to see its `noindex`.

**This amends HW-DR-0107 in two places.** The switcher has one more `noindex` row, "Experiments", and "Reference" has four group tabs and not five. The notice on a `noindex` page now depends on the shelf. The ruling on the process shelves stands.

**This narrows one clause of [HW-DR-0197](0197-the-sitemap-states-the-date-of-the-last-commit-to-the-source-of-a-page-and-a-deploy-tells-the-indexnow-engines-which-dates-moved.md).** That clause sends every URL that is gone from the sitemap. The exception is the rule above. Each of the two records has a dated note that names this one.

**[HW-DR-0037](0037-q37-which-parts-of-the-site-are-hand-built-and-which-are-a-projection-of-this-corpus.md) is not amended.** It puts all four shelves in the generated half of the site, and this ruling does not move that line.

## Consequences

**The served sitemap lists 313 fewer URLs than the same commit without this change.** Two builds of the site on 2026-12-27, without the change and with it, gave 910 URLs and 597. Each build has 1,008 pages. The pages that carry `noindex` rose from 98 to 411. The 313 are 73 pages of probes, 120 of runs and 120 of results, with the index page of each shelf.

**The gain is not proven.** The Search Console reading says that the benefit of this repair is less certain than that of the three repairs above it. A smaller index is a choice about which pages a new user meets. It is not a promise of more visitors.

**Each page of the three shelves opens with a notice of its own.** It says what the records are and that search engines are asked not to list them. It links to the three shelves, because no nav entry leads to the runs or the results. The template knows two texts, one for the process shelves and one for these. A `noindex` page of any other shelf gets no notice, and `tools/site/check-site-noindex.py` then fails the build. So the author of a third section must write a sentence that is true for it. The same check refuses a page that carries the notice of another shelf.

**A `noindex` page that is deleted later is not sent to IndexNow.** The sitemap before that deploy does not list it, so the comparison cannot see it.

**A reversal is a change to the declaration, and it sends URLs.** Remove `noindex: true` from the section in `.headwater/overlay.yml`, and resolve. The robots meta and the notice then go together, because the template writes both under one condition. The sitemap lists the pages again with no other edit. The next deploy sends them to IndexNow as new URLs, up to 313, because HW-DR-0197 sends each new URL. A ruling to reverse must also say whether that send is wanted. Google must fetch each page again, and this record states no time for that.

**What puts option A back to the owner.** A click in reading 2, 3 or 4 does it, and so does a query there that a new user types. Reading 1 alone does not, because the obligation records stay listed on the known-gaps ground. Readings 5 to 7 measure the size of the effect and do not reopen the ruling. This record states no threshold.

**This also opens again** if a later reading shows that new users arrive on a shelf that carries `noindex`. It opens again if the project publishes a new shelf of records, because no rule asks this question of a new shelf.
