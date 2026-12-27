---
id: HW-DR-0050
status: current
status_since: 2026-09-06
summary: "The register, which is the tone, and the layout of every hand-built page are open. Three rules stay: no invented social proof, terminal output as text a reader can copy, and the shared design tokens. One file holds the color tokens and type stacks, and a script writes it into each hand-built page before the commit. The content policy of those pages admits no linked stylesheet. The generated half links the same file, because its own policy admits one."
last_verified: 2026-12-26
title: "50 — Where the visual register of the hand-built pages lives"
provenance:
  warrant: accepted
  agency: agent
  drafted_by: claude-opus-5
  activity: measure+draft
  accepted_by: j.baxter
  evidence_basis: evidenced
relations:
  constrains:
    - HW-DR-0037
  governs:
    - tools/site/site-tokens.css
    - tools/site/refresh-site-tokens.sh
    - mkdocs/hooks/site_tokens.py
    - mkdocs/overrides/css/headwater.css
  traces_to:
    - .headwater/notes/website-design-brief.md
---

# 50 — Where the visual register of the hand-built pages lives

## Context

**Eight hand-built pages carry one visual register, and each of them carried its own copy of it.** [HW-DR-0037](0037-q37-which-parts-of-the-site-are-hand-built-and-which-are-a-projection-of-this-corpus.md) governs the eight by name. Every one of them opened its `<style>` element with the same six color tokens and the same dark-scheme override. Four of the eight declared a seventh token, `--accent-on-ink`, that the other four did not. The three type stacks were written out in full at each use, forty times across the eight files.

**No document of this corpus stated those values.** Section 7 of [the design brief](https://github.com/headwater-ai/headwater/blob/main/.headwater/notes/website-design-brief.md) named the ground and the accent in prose. It named neither the four other color tokens nor any type stack. The same section states a measure of 40rem. The eight pages set `max-width` at eleven distinct values, and 40rem is not one of them. So the one description of the register was partial where it was right and wrong where it was specific.

**A linked stylesheet is what the content policy of these pages refuses.** `site/_headers` gives every hand-built path `default-src 'none'` with `style-src 'unsafe-inline'` and no `'self'`. HW-DR-0037 states as a measurement that a hand-built page inlines what it uses and reaches nothing at read time. [HW-DR-0039](0039-q39-how-a-figure-reaches-a-hand-built-page.md) reads the same header and relies on the same property. A served stylesheet needs `'self'` added to `style-src` at all eight paths.

**Amended 2026-12-27: a hand-built page now asks for one thing at read time, the analytics tag.** [HW-DR-0205](0205-the-hand-built-pages-count-visits-with-google-analytics-and-a-visitor-in-the-eea-the-united-kingdom-or-switzerland-gets-no-cookie.md) rules it. Such a page still reads no file of this site, and `style-src` still has no `'self'`. So these pages still refuse a linked stylesheet, and every ruling of this record stands.

## Decision

**The register and the layout of every hand-built page are open, and three rules stay.** In this clause and its amendment, the register is the tone of a page. The clauses after the amendment also call the shared tokens the register, and those tokens are not open. Open means that this record rules no tone and no layout, and it does not choose a replacement for the ones it first ruled. The three rules bind every `index.html` under `site/`:

- A page carries no invented social proof, such as the logo of a customer that this project does not have.
- A page sets terminal output as real text that a reader can copy, and never as an image.
- A page uses the shared design tokens, as the rest of this decision rules them.

`tools/site/refresh-site-tokens.sh --check` holds one part of the third rule: each page carries the shared token block unchanged. Nothing checks that a page uses those tokens, or that it sets no color or typeface of its own. Nothing checks any other sentence of this clause either, and the reader of a pull request holds them all. HW-DR-0037 still governs each figure on these pages, and nothing here relaxes it.

**Amended 2026-12-26: the owner reopened the tone and the layout.** The first text ruled that the pages read as a document rather than as a product page. It ruled a serif face for body prose and a sans face for structure alone. It preferred a table to a card, and it refused stock illustration. The owner ruled on 2026-12-14: "I would go further for HW-DR-0050 and treat that ruling as open for all hand-build pages in the website." The same exchange kept the three rules above. So a promotional page, or a page of cards, does not break this record. This record is not superseded, and the other clauses of this decision do not change.

**The owner added a clause on 2026-12-26 for the home page alone, and this paragraph paraphrases it.** The home page is a promotional entry point. It may be more positive than the other pages, and it may give the negatives less prominence. The caveats still exist, and the page makes no claim that is unmeasured.

**Cold readings on [#2388](https://github.com/headwater-ai/headwater/issues/2388) were the method for the home page that shipped under this ruling.** Each reader was a language model, and most readers took one persona. A reader of a full page got the rendered text of one version, and it answered a fixed set of questions. One later round compared only the first screens of many versions. That issue holds the scores and the limits of the method. No person did a cold reading. The owner read the result and chose the version that [#2772](https://github.com/headwater-ai/headwater/pull/2772) merged.

**One file holds the values that carry it, and a script writes that file into each page before the commit.** `tools/site/site-tokens.css` is the copy a person edits. `tools/site/refresh-site-tokens.sh` writes the block between the two `headwater:tokens` markers of every `index.html` under `site/`. This is the form HW-DR-0039 ruled for a figure on these same pages, applied to a declaration instead of to a measurement. The interpolation runs on the machine of the person who writes the page, so the committed bytes are the served bytes.

**The register is the seven color tokens, the three type stacks, and the two classes that name the stacks.** Each value was identical in every page that declared it, so no page loses a declaration it had. A page that uses none of `--accent-on-ink`, `.sans` or `.mono` carries them anyway. An unused custom property and an unmatched class rule change no rendering.

**The measure stays out of the file.** `max-width` differs by page for a reason a reader can see, because a comparison table is not set to the width of a prose column. A shared value here would be a figure with no source, which is what HW-DR-0037 forbids on these pages.

**A page under `site/` with no marker pair fails the check.** The script walks the directory rather than reading a list of paths. A ninth page is therefore covered by the commit that adds it. A page that opts out of the register is refused rather than skipped.

**The generated half links the same file, and it never restates a value from it.** The title above names the question as it was asked, and this clause widens the answer to the other half of the site. `mkdocs/hooks/site_tokens.py` registers `tools/site/site-tokens.css` as a generated file at `css/site-tokens.css`, and `mkdocs/overrides/main.html` links it. The served copy is the source bytes rather than a copy of them. `mkdocs/overrides/css/headwater.css` reads every color and every type stack through `var()`, and it declares none.

**It links where the hand-built half inlines, because the two halves are served under different policies.** `site/_headers` gives each hand-built path `style-src 'unsafe-inline'` with no `'self'`, which is the property HW-DR-0037 states as a measurement. The generated half is served from `/*`, and that policy carries `style-src 'self'`. So the generated half can reach a stylesheet at read time and the hand-built half cannot. Neither policy moves for this record.

**A second copy under `mkdocs/overrides/` fails `tools/site/refresh-site-tokens.sh --check`.** Before this clause, that script walked `site/` alone. So a theme stylesheet could write out a color of the register, and no reader in this repository would report it. The script now reads each `.css`, `.html` and `.js` file under `mkdocs/overrides/`. It fails on a file that carries a value that `tools/site/site-tokens.css` declares. It reads the values out of the file rather than from a list, so a new token is covered by the commit that adds it. The first run of this arm failed on a comment that quoted a color to explain the rule.

## Consequences

**The check runs at two places, and a person is neither of them.** `.githooks/pre-commit` refuses a commit whose page disagrees with the file, under `HEADWATER_SKIP_TOKEN_CHECK`. The CI step named "Every hand-built page carries the same visual register" reads the committed tree, which is the half that holds. Five cases of `.githooks/fixtures.sh` drive the stale block, the missing marker pair, the two lines the refusal prints, and the escape hatch.

**No page keeps a literal type stack today.** When this record was written, `site/index.html` drew a small corpus as a diagram. Four of its `<text>` elements set `font-family` as a presentation attribute, which takes no `var()`, so this decision did not reach them. [#1953](https://github.com/headwater-ai/headwater/pull/1953) removed that diagram.

**A change to the register is one edit and one command.** The cost that moves is the cost of disagreement, which was eight files that nothing compared.

**This is the second check that reads `site/`, and no engine rule is either of them.** `.headwater/corpus.json` names `docs` as the one corpus root, so `headwater check` reads no byte under `site/`. A hand-built page can therefore state something this corpus has falsified while every gate stays green. `tools/site/refresh-crawler-files.sh --check` was the first shell check written to cover that gap, and this is the second. Both had to be written by hand for the same reason.

**This record states no value that a reader can see on the page.** It names where the values live. It does not say what the pages should look like, because the first clause of the decision leaves the tone and the layout open. That clause states the three rules that stay.
