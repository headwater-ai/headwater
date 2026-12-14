---
id: HW-REV-the-home-page-of-headwater-tools-read-cold-by-nine-model-readers
status: current
status_since: 2026-12-14
summary: "Nine model readers of the live home page all said what the tool is, none chose to install or run it, and all nine doubted the headline number. Every reader named the superseded-decision example as their own pain. A first run on outside repositories reached no finding without setup."
last_verified: 2026-12-14
doc_type: review_record
title: "The home page of headwater.tools, read cold by nine model readers"
provenance:
  warrant: asserted
  agency: agent
  drafted_by: claude-fable-5-2
  activity: measure+draft
  evidence_basis: evidenced
relations:
  traces_to:
    - HW-DR-0037
    - HW-DR-0050
    - site/index.html
---

# The home page of headwater.tools, read cold by nine model readers

## What this is

[Issue #2388](https://github.com/headwater-ai/headwater/issues/2388) asks what stops a new reader of https://headwater.tools/ from understanding the tool in a minute and wanting to try it. This record holds what the investigation found on 2026-12-14, before any page changed. It is the base that three prototype home pages are scored against.

The owner set the terms on 2026-12-14, and the issue body carries them in full. The reader is an engineer whose team runs AI coding agents on a repository with many Markdown documents. The page succeeds when that reader, within 60 seconds, says back what the tool does, names a pain of their own that it removes, and wants to run it on their own repository.

**No person read a page for this record.** Every reading below is a language model given a persona. The record says what those readers did, and the three human readings the issue asks for come later.

## How the page was read

The text of the home page as served on 2026-12-14 went to nine fresh model sessions. Each session got one of three personas and no other material: an engineer who runs agents on a documentation-heavy repository, a skeptical staff engineer who has watched documentation tools get abandoned, and a documentation lead who runs a prose linter. Each persona was read by three model tiers. Each session may have loaded this repository's instruction file, which states house rules and does not describe the product.

Each reader answered six items. The rubric is in the issue body and was frozen after this baseline.

## What the nine readers did

| Item | Engineer running agents | Skeptical staff engineer | Documentation lead | All |
|---|---|---|---|---|
| From the first screen, says it is a command-line check of documentation on every commit | 3 of 3 | 3 of 3 | 3 of 3 | 9 of 9 |
| Say-back of what it does and who it is for matches the key | 3 of 3 | 3 of 3 | 3 of 3 | 9 of 9 |
| Names a pain of their own: yes, partly, none | 2, 1, 0 | 0, 3, 0 | 0, 3, 0 | 2, 7, 0 |
| Terms not understood on the first two screens | 10, 11, 11 | 12, 12, 14 | 14, 14, 16 | median 12 |
| Next action is to run it on their own repository | 0 of 3 | 0 of 3 | 0 of 3 | 0 of 9 |
| Installs, or starts the tutorial | 0 of 3 | 0 of 3 | 0 of 3 | 0 of 9 |
| Reads another page | 2 of 3 | 2 of 3 | 3 of 3 | 7 of 9 |
| Leaves | 1 of 3 | 1 of 3 | 0 of 3 | 2 of 9 |

Of the seven who read on, four chose `/how-it-works/` and three chose `/compare/`.

## Findings, most consequential first

**1. The page is understood and it does not move anyone.** All nine readers said what the tool is. None chose to install it, run it or start the tutorial. The loss is between understanding and wanting, and a clearer description of the tool will not close it.

**2. The superseded-decision example is the strongest thing on the page.** All nine readers cited it when they named their pain. One wrote that it was "my incident almost word for word". It sits below the install line, in output that carries a rule identifier and four undefined terms.

**3. The headline number is the main doubt of every reader.** All nine saw that 20% against 85% compares a repository with neither the documents nor the engine against one with both, on this project's repository, with one model. One reader left at the number. One nearly left at "AI agents get more tasks right" in the headline. The caveats are on the page, lower down, and the readers found them and used them against the claim.

**4. The census block works against the page.** Six of nine read "1988 findings" on this project's own documents as noise, or as proof that the upkeep beats its own authors. The page says later that 7 of the 1988 are errors. Only one reader repeated that.

**5. The cost of adoption is the question the page does not answer.** Six of nine asked what it costs per file to add and keep the front matter. Four noted that a check of declared links cannot see a link that nobody declared.

**6. Nobody runs the install line on a one-minute visit.** Four readers refused `curl | sh` outright. The readers who stayed went to find "what Headwater does not check" and "the arguments against Headwater". The candor of those two pages is what kept them.

**7. The documentation lead reads the page as written for someone else.** All three took the headline for a problem they do not have.

**8. The first two screens carry a median of 12 terms the reader did not understand.** The terms named most often: held-out tasks, sessions, the engine, unclassified file, `relation.reciprocity.missing (OB-REL-1)`, census, typed and untyped, unaccounted for, suppressed by dated directive, corpus root, and the taxonomy version line.

## What a first run gives a stranger

The action the owner wants from the page is one command on the reader's own repository. Two runs on 2026-12-14 measured what that reader gets today. Both used a local build that reports 0.10.0, and neither used the released engine or the install script.

**With no setup, on three public repositories:** a bare `headwater check` refuses in each. The documented path is six commands and two hand edits. Two repositories then report zero findings, because nothing is classified. The third reports 263 errors, and none is a real defect: 230 come from reading a site generator's per-directory `id:` as a global identifier, and the unresolved-fragment errors that were read by hand name headings that exist.

**With one shelf adopted, on 60 decision records of a fourth public repository:** eight commands, three hand edits and 60 scripted front-matter insertions reach a true finding. The final run reports 427 findings. About 48 are true and useful as they stand, including a one-sided supersession of the same shape as the home page's example. 60 are identifier bookkeeping that the adoption added. 298 come from house rules that the repository never chose. 21 are false: each names a path that the repository's site build copies into place. Two anchor findings first counted as false are true, because the heading they name is inside an HTML comment. The check does not report that two records are superseded by a record that is itself abandoned.

The page cannot promise the one-command first run today. The owner ruled on 2026-12-14 that it will be a separate command, `headwater survey`, that writes nothing to the repository. It is not built, and this investigation does not wait for it.

## What six other tools do

Six home pages were read through a summarizing fetcher: Ruff, uv, Biome, Vale, lychee and Oxc.

- Four or more share these: one sentence under the headline that names the job, at most two coined terms on the first screen, and a statement of what the tool replaces or resembles.
- Vale and lychee are the nearest in kind. They lead with an outcome and with real terminal output.
- Biome and uv put a command that needs no configuration on the first screen.
- Logos, testimonials and download counts are the proof that the other pages lean on, and this project has none to cite.

## What stands in the way of a rewrite

HW-DR-0050 rules that the hand-built pages read as a document and not as a product page. Its warrant is asserted, nothing checks its register sentence, and no other decision depends on it. The owner ruled on 2026-12-14 that it is open to amendment for all hand-built pages on register and layout. Three of its parts stay: no invented social proof, terminal output as text, and the shared design tokens. HW-DR-0037 stays as it is: no figure that a person typed without a linked evaluation, and no figure about a third party.

No person outside this project has a recorded reaction to the site or the README. The analytics tag on the hand-built pages is probably refused by the Content-Security-Policy in `site/_headers`, which was read and not confirmed in a browser.

## What the prototypes are asked to do

Three home pages are drafted from this record, each by a separate author: one that opens on the reader's problem, one that opens on the example finding with plain annotations, and one that keeps the present structure and edits it. Each keeps every caveat, moves the headline number out of the opening or sets its caveat beside it, answers the cost question, and brings the undefined terms on the first two screens to three or fewer. The same nine readers score each one.

## Limits of this record

- The readers are models. A model reads every word, does not skim, and has no afternoon to lose, so the readings overstate attention and may understate impatience.
- The five-second item was answered by a reader who had the whole page, told to use the first screen only.
- Nine readings cannot separate two pages that score close together.
- The page was read as text. Layout, type and color were not seen.
- The first-run measurements used an unreleased build.
