---
id: HW-DR-0205
status: current
status_since: 2026-12-27
summary: "The owner ruled that Google Analytics stays and must work. Each hand-built page carries one tag, and its content policy admits the tag by a hash and two host names. A visitor in Europe gets no cookie and is not in the reports. The generated half carries no tag."
last_verified: 2026-12-27
title: "The hand-built pages count visits with Google Analytics, and a visitor in the EEA, the United Kingdom or Switzerland gets no cookie"
provenance:
  warrant: asserted
  drafted_by: claude-opus-5-6
relations:
  constrains:
    - HW-DR-0037
    - HW-DR-0047
  governs:
    - site/_headers
    - tools/site/site-footer.html
    - tools/site/check-site-analytics.py
    - tools/site/site-analytics-fixtures.sh
---

# The hand-built pages count visits with Google Analytics, and a visitor in the EEA, the United Kingdom or Switzerland gets no cookie

## Context

**The hand-built pages asked for a Google Analytics tag that no browser ran.** [#535](https://github.com/headwater-ai/headwater/pull/535) put the tag on them on 2026-09-06, and no record named it. The content policy in `site/_headers` refused the script of Google and the inline block beside it. So the property received no visit from the live site.

**No check could see the defect.** `tools/site/check-site-console.py` and `tools/site/review-site.py` serve the pages with no content policy. In both, the tag ran, so each run sent false visits from the address of a test host. That was measured on 2026-12-27 with the hosts of Google redirected to the test host. One run of the first tool over 12 pages sent 13 events, and one run of the second sent 24.

**The owner ruled on 2026-12-27 that the tag stays and must work: "fix it".** The owner then chose between two forms, and the words were "Yes do A". Form A stores a cookie for a visitor outside the EEA, the United Kingdom and Switzerland. It stores none inside them, it shows no banner, and it keeps the advertising signals off. The other form stores a cookie for nobody. Google models the visits of that form for a property that also has 1,000 daily users who accept the cookie. This property has fewer, so its reports would stay empty.

## Decision

**Each hand-built page carries one tag, for the property `G-4DJ9K52SWZ`.** The tag is the script that Google serves and one inline block, marked `data-headwater="analytics"`. The bytes of the block are the same on every page, because one hash admits them all.

**The block sets consent before it counts anything.** Three advertising answers are `denied` everywhere: `ad_storage`, `ad_user_data` and `ad_personalization`. The answer `analytics_storage` is `granted`, and it is `denied` for the 30 countries of the EEA, for the United Kingdom and for Switzerland. The list also names `GP`, `GF`, `MQ`, `YT`, `RE`, `MF` and `AX`, because these territories of France and Finland are in the EU and have country codes of their own. Google decides which country a visitor is in. The two advertising options of the configuration are `false`.

**A visitor who is granted gets the cookies `_ga` and `_ga_4DJ9K52SWZ` for up to two years.** A visitor who is denied gets no cookie. That visitor's browser still sends one request to Google with no cookie in it, and the reports do not show the visit.

**Only `headwater.tools` counts.** The block tests the host name, so a preview of a pull request, a local copy and a CI run send nothing.

**The content policy admits two hosts and one hash.** The [guide of Google](https://developers.google.com/tag-platform/security/guides/csp) is the source of the hosts, read on 2026-12-27:

| Directive | Admits | Why |
|---|---|---|
| `script-src` | `https://www.googletagmanager.com`, and the hash of the block | the script, and the block that configures it |
| `connect-src` | `https://www.googletagmanager.com` and `https://*.google-analytics.com` | the visit, whose host Google chooses at the time of the visit |
| `img-src` | `https://www.googletagmanager.com` | a diagnostic that the script sends on some loads |

The guide also lists `https://*.google.com`, and 400 loads of the real script never used it. So the policy leaves it out.

**The wide policy of `/*` admits the same hosts and never a hash.** The live site sends both policies for a hand-built page, and a browser enforces both. A hash in the wide policy makes a browser ignore `'unsafe-inline'`, and search on each generated page then stops.

**The generated half carries no tag.** The ruling is about the tag that was there, and no generated page had one.

**The shared footer tells a visitor.** It names Google Analytics, says that a cookie stays after the visit, and says where none is stored. It gives no length of time, because [HW-DR-0037](0037-q37-which-parts-of-the-site-are-hand-built-and-which-are-a-projection-of-this-corpus.md) admits no typed figure on a hand-built page. It links the text of Google on how Google uses the data. The generated pages show the same footer, so the sentence names the pages it is about.

**Two checks hold this.** `tools/site/check-site-analytics.py` opens each page in a browser under the committed policies. It fails when a policy refuses something, or when the page does not send exactly one visit. It answers for every host name on the test host, so no run reaches Google. Case 11o of `tools/repo/readme-fixtures.sh` reads the same facts from the files, with no browser.

## Consequences

**A hand-built page now reaches a third party at read time.** [HW-DR-0037](0037-q37-which-parts-of-the-site-are-hand-built-and-which-are-a-projection-of-this-corpus.md) measured that such a page reaches no data file, and that stays true: `connect-src` does not name this site. Every other part of a page is still inline, so a page is whole when Google does not answer.

**This project cannot name the bytes of the script.** Google changes them, so no integrity attribute can hold them. [HW-DR-0047](0047-how-the-two-halves-of-the-site-share-one-host.md) says that a third party serves script to the generated half. That stopped on 2026-09-08, and the third party is now on the hand-built half alone. [HW-OBL-0160](../obligations/0160-the-generated-half-of-the-site-loads-highlight-js-from-a-third-party-with-no-subresource-integrity.md) records the debt of the first case, and the owner takes this one with the ruling.

**The reports count no visitor from Europe.** A figure from them is a count of the rest, and a reader of the figure says so.

**The two older browser checks reach no third party.** Each one tells its browser to find no host name. So a slow answer from Google cannot fail a build, and a test is not a visit. `check-site-console.py` passes over one failed load, the script of the tag, and prints how many it passed over.

**A strict reading of the European rules also covers a request with no cookie.** This record is not legal advice, and it states the point so that nobody finds it later. A static page cannot know the region of a visitor before the script of Google runs.

**A setting of the property is outside this repository.** The served script has the automatic collection of an email address, a telephone number and an address from a form switched on. The site has no form, and `ad_user_data` is denied. Only the owner can switch the setting off, in Google Analytics.

**Four events reopen this decision.** The owner wants to see visits from Europe, which needs a consent banner. The owner wants visits to the generated pages. Google changes the hosts, and a browser then refuses the new one. Or the owner removes the tag.
