---
id: HW-DR-0197
status: current
status_since: 2026-12-26
summary: "The assembled sitemap carries a lastmod that git states for the source of each page, and none where git states no true date. After a production deploy, one script sends the URLs whose date moved to the IndexNow engines, with a committed public key file."
last_verified: 2026-12-26
title: "197 — The sitemap states the date of the last commit to the source of a page, and a deploy tells IndexNow which dates moved"
provenance:
  warrant: accepted
  agency: agent
  drafted_by: claude-fable-5-2
  activity: measure+draft
  accepted_by: j.baxter
relations:
  constrains:
    - HW-DR-0048
  governs:
    - tools/site/indexnow.py
    - tools/site/site-indexnow-fixtures.sh
  traces_to:
    - HW-DR-0048
---

# 197 — The sitemap states the date of the last commit to the source of a page, and a deploy tells IndexNow which dates moved

## Context

**Google has the site in its index and shows it to almost nobody.** [A reading of Search Console on 2026-12-26](https://github.com/headwater-ai/headwater/issues/2783#issuecomment-8089341043) is the source of each number in this paragraph. Google had 590 pages in its index and 448 pages outside it. The sitemap was submitted on 6 September 2026 and had the status Success. From 25 September to 24 December 2026, the site had 498 impressions and 3 clicks. Bing held at least two pages. The reading puts links from other sites first in its list of repairs. This decision does not repair the ranking.

**Nothing told a search engine that a page changed.** [#2388](https://github.com/headwater-ai/headwater/issues/2388) is the issue. On 2026-12-26 `robots.txt` allowed every crawler and named the sitemap. The sitemap listed 900 URLs and gave no date for any page. The home page carried no `noindex`, and each page carried a canonical link. So nothing refused a crawler, and nothing told one what to read again.

**[HW-DR-0048](0048-the-served-sitemap-is-derived-from-the-served-directory.md) rules that the sitemap carries `<loc>` and nothing else.** Its ground is that two dates were available. One is a file modification time, which a fresh clone resets. The other is a date a person types. That record did not weigh a third date: the committer date of the last commit to the source of a page. Every full clone of one commit states the same date, and nobody types it.

**IndexNow is the one submission that needs no account.** The protocol at https://www.indexnow.org/documentation was read on 2026-12-26. A site proves its submissions with a key file at the root of the host, named `<key>.txt`, whose content is the key. One POST carries `host`, `key`, `keyLocation` and `urlList`, with at most 10,000 URLs. Bing, Yandex, Seznam and Naver read it, and each engine shares a submission with the others. Google does not read it. The protocol asks a site not to submit too often, and it answers 429 to a site that does.

## Decision

**The assembled sitemap carries a `<lastmod>` where git states a true date, and none elsewhere.** `tools/site/assemble-site.sh` calls `tools/site/sitemap.py` with `--lastmod`. The date of a hand-built page is the last commit to `site/<path>/index.html`. The date of a generated page is the last commit to the Markdown file under `docs/` that MkDocs renders at that URL. This narrows the `<loc>` clause of HW-DR-0048, and every other clause of that record stands.

**Four cases carry no date.** A shallow clone shows the date of its one commit on every file, so the script writes no date there. A page with no tracked source has no date. A source with an uncommitted change has no date. A pointer page has no date, because `headwater export` writes its served text from the whole shelf. A missing date is the true answer in each case, and the date of the run is never written.

**The committed `site/sitemap.xml` carries no date.** A committed file cannot state the date of the commit that commits it. `tools/site/refresh-crawler-files.sh` therefore calls the same module with no `--lastmod`. The assembly overwrites that copy, so no reader is served it.

**The IndexNow key is a committed file under `site/`.** The key is public by design, because the protocol requires every reader to fetch it. A repository secret would hide nothing. `tools/site/indexnow.py` reads the key from that file and holds no second copy.

**After a production deploy, one step sends the URLs whose date moved.** `.github/workflows/deploy-site.yml` saves the live sitemap before the deploy. Its last step compares that copy with the sitemap that the deploy serves. `tools/site/indexnow.py` sends a URL that is new, a URL that is gone, and a URL whose `<lastmod>` differs on the two sides. It sends no URL that lacks a date on either side, and it sends no request when no URL qualifies. The comparison needs no record of the commit that was deployed before.

**On 2026-12-27 [HW-DR-0200](0200-which-record-shelves-of-the-published-site-a-search-engine-is-asked-to-index.md) narrows the clause above.** A URL that is gone from the sitemap is not sent when the deploy still serves a page there and that page carries `noindex`. The script reads the page in the directory that `--served` names. A page that is deleted, moved or redirected is still sent.

**A submission that fails does not fail the deploy.** The script prints one line and exits 0, because the site is live when the step runs. `preview-site.yml` has no such step, so a preview tells no engine anything.

## Consequences

**The date is the date of the source and not of the served bytes.** A deploy measures figures into the hand-built pages, and a template change moves every generated page. Neither moves a `<lastmod>`. So an engine is told of a change to what a page says, and not of a change to a number on it.

**On 2027-01-01 [#2835](https://github.com/headwater-ai/headwater/issues/2835) adds one exception to the paragraph above.** The site build holds a changelog entry back until its release exists. The merge of the entry moves the `<lastmod>` of `/changelog/`, and an engine is told then. The deploy after the release serves the entry with the same date, so no engine is told that the entry arrived.

**The deploy job clones the whole history.** `fetch-depth: 0` is set on its checkout, because a shallow clone dates nothing.

**The first deploy with dates sends few URLs.** The live sitemap of that day has no date, so only a new page or a removed page qualifies. `python3 tools/site/indexnow.py --after <sitemap> --all` sends every URL once, and the owner decides whether to run it.

**Google is outside this decision.** Google reads the sitemap, which was submitted in Search Console on 6 September 2026, and it does not read IndexNow.

**`tools/site/site-indexnow-fixtures.sh` holds each rule.** It provokes a shallow clone, a pointer page and an uncommitted change. It also provokes a key file with a line end, two key files and a page with no change. Each call of the script there is a dry run or stops before the request, so the suite sends nothing to any host.
