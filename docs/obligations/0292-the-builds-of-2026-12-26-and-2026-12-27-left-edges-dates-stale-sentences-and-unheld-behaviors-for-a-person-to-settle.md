---
id: HW-OBL-0292
status: current
status_since: 2026-12-27
summary: "Thirty-eight intake items of run 20261223-0201 about this corpus, its site and its engine. None names an outside reader. Each names the file and the symbol to read."
last_verified: 2026-12-28
title: "The builds of 2026-12-26 and 2026-12-27 left edges, dates, stale sentences and unheld behaviors for a person to settle"
waiting_on: build
provenance:
  warrant: asserted
  drafted_by: claude-opus-5-6
---

# The builds of 2026-12-26 and 2026-12-27 left edges, dates, stale sentences and unheld behaviors for a person to settle

## Context

The product owner ruled the intake lines of run `20261223-0201` from 2026-12-26 to 2026-12-30. The items below come from the reports of the maintainer, the builders and the verifiers, and none names a reader outside this repository. [HW-OBL-0289](0289-the-builds-of-2026-12-18-to-2026-12-26-left-edges-dates-stale-sentences-unwritten-decisions-and-unheld-behaviors-for-a-person-to-settle.md) is the same kind of list for the days before.

Each item was checked on `main` by the file and the symbol that it names. Items 1 to 6 were checked at `71d3f46aa`, and items 1 to 19 at `159a336ac`. Items 20 and 21 were added later on 2026-12-27, and they were checked at `0d742d55d`. Items 22 to 28 were added on 2026-12-28, and they were checked at `c9a2f61e9`, except where an item says otherwise. Items 29 to 33 were added on 2026-12-29, and they were checked at `6d90f3acb`. Items 34 to 38 were added on 2026-12-30, and they were checked at `466f141c3`. That reading ran no fixture suite, no mutant and no timing again. The intake cites the numbers of this list, so a settled item keeps its number.

## Obligation

1. **Task `AD-1` of `.headwater/taxonomy.lock` holds a pair with no finding left (#2633).** The pair is `docs/spec/taxonomy-model.md` with `language.retired_term.used`. It hides each new finding of a retired term in that document. Remove the pair.
2. **Settled on 2026-12-27: the first option of HW-OBL-0166 did not name the 39 shipped terms (#2633).** HW-DR-0203 discharged that record.
3. **Two texts on retired terms are behind the tree (#2633).** `docs/spec/glossary.md`, under *Retired term*, does not name `not_after`. `DEVELOPING.md`, at *What declares them*, says that the list holds the stock phrasing alone.
4. **`.headwater/notes/website-design-brief.md` says that section 7 is ruled (#2780).** The row of its ruling table reads "Ruled. HW-DR-0050." That record now leaves tone and layout open.
5. **HW-DR-0050 states rules for every page under `site/` and governs none of them (#2780).** Its `governs` list names four files and no `index.html`. An agent that edits a page is served HW-DR-0037 and not this record.
6. **The docstring of `mkdocs/hooks/site_tokens.py` says that `refresh-site-tokens.sh --check` walks `site/` alone (#2780).** The script also reads `mkdocs/overrides/`.
7. **Edges that a person declares or refuses.** HW-DR-0197 decides what `tools/site/sitemap.py`, `tools/site/assemble-site.sh` and `.github/workflows/deploy-site.yml` do, and it governs `tools/site/indexnow.py` alone (#2388). HW-DR-0170 has no edge to `engine/crates/resolve/src/namespace.rs`, whose `awaited` answers its fourth fact, and none to HW-DR-0185 (#2789). HW-DR-0198 has no edge to `engine/crates/cli/harness/hooks/lib.sh`, which writes the same mark as the file that it governs (#2790). HW-DR-0090 names HW-PD-0009 with no relation (#2788). HW-DR-0203 has no edge to `taxonomy-source/headwater-standard/taxonomy.yml` (#2794).
8. **HW-DR-0056 stays `current` after HW-DR-0203 reversed a part of it (#2794).** HW-DR-0203 declares `constrains` on it. A person rules whether that is enough, or whether HW-DR-0056 carries a dated note.
9. **Dates and stamps that wait on a reading.** HW-DR-0088 reads suspect on `.github/workflows/publish-crates.yml` (#2788). HW-DR-0097 reads suspect on four files, and the dated example in the header of `tools/site/refresh-figures.sh` does not reproduce (#2388, #2784). `docs/interfaces/headwater-infer.md` has `last_verified: 2026-08-25`, which is before its section on proposed headers (#2785).
10. **HW-DR-0197 names four cases with no `<lastmod>`, and the script has more (#2388).** `lastmod` in `tools/site/sitemap.py` also writes none outside a git checkout and where git fails. The owner accepted the text, so the owner amends it.
11. **`tools/site/indexnow.py` says to replace the key file, and the commit hook refuses the deletion (#2388).** `.githooks/pre-commit` asks for `HEADWATER_ALLOW_SITE_DELETE=1`. The docstring does not name it.
12. **HW-DR-0037 contradicts its own edge list (#2388, #2782).** Its text says that no edge names a directory, and its `governs` list holds `site/**`.
13. **HW-DR-0037 admits no typed figure on a hand-built page, and four pages quote command output with counts (#2779, #2782).** The home page and `site/outdated-docs/index.html` hold a quoted survey run that `tools/site/site-figures-fixtures.sh` checks. The owner rules whether the record admits quoted output that a fixture holds.
14. **Texts that count the hand-built pages are behind (#2782).** `site/` has 13 pages. The title of HW-DR-0110 and the comment above `review-site.py` in `.github/workflows/ci.yml` say nine. `tools/site/assemble-site.sh` and `tools/site/refresh-site-tokens.sh` say eight. The page list of `.headwater/notes/website-design-brief.md` stops at the ninth. HW-DR-0110 also names the quoted survey run of the home page alone, and the fixture now holds two, and the rule files of `/docs-for-ai-agents/` too.
15. **Two facts in `docs/evaluations/adjacent-work.md` disagree with what a builder read (#2784).** It says that LeanCTX defines the Open Knowledge Format, and the builder read that Google Cloud published it. It gives the author of Vale two hosted products, and the builder found one on the page of Vale. This record did not fetch either page again.
16. **A sentence of HW-DR-0188 needs a dated note (#2791).** Its Context says that the `harness` key "changes no byte of a file". Since HW-DR-0202 the key also selects which rule files `generate` writes.
17. **Two test helpers read two copies of one package (#2794).** `Corpus::new` in `engine/crates/cli/tests/declared_namespace.rs` copies the vendored package under `.headwater/packages/`. `Root` in `engine/crates/cli/tests/common/mod.rs` copies `taxonomy-source/`. A mutant of the source alone moves no case of the first.
18. **A test fails in a tree that holds a local site build (#2795).** `the_redirect_map_is_authored_and_keeps_every_anchor_that_this_corpus_cites_into_it` in `engine/crates/generate/tests/fixtures.rs` walks all of `.headwater/`. That includes `.headwater/site-build`, which git ignores.
19. **The write moment of `headwater hook` is close to its bound (#2790).** The builder measured 25,501 bytes, and the test in `engine/crates/cli/src/hook.rs` allows fewer than 26,000. `lib.sh` goes into all five moments. `hw_review_advisory` serves `review` alone, so it can move to `review.sh`.
20. **HW-DR-0096 rests on an evaluation and declares no edge to it (#2785).** Its Context links `docs/evaluations/harper-spike-results.md`. Its `traces_to` list names three decisions and not HW-EVAL-harper-spike-results.
21. **Two edges of HW-DR-0204 wait on a reading (#2404).** It declares `constrains: HW-DR-0142`, and its body applies that record and narrows nothing in it. `traces_to` can be the correct relation. The record also rules that the check and the bracket call one function, `StateFacet::retires` in `engine/crates/check/src/lifecycle_state.rs`. It declares no `governs` edge to that file.
22. **HW-OBL-0074 counts twelve rules that reach a finding through a direct call, and the list is behind (#2759).** `headwater_check::run` in `engine/crates/check/src/lib.rs` also calls `overlay_unread::findings`. The record does not name `taxonomy.overlay.unread`. Since #2818, `run` also calls `shelf_unread`, and the record does not name `taxonomy.shelf.unread` either.
23. **Edges of two contracts are suspect and wait on a reading (#2759, #2842).** `docs/interfaces/headwater-json.md` and `docs/interfaces/headwater-show.md` are suspect on `engine/crates/cli/src/lib.rs` and `main.rs`. The second is also suspect on `engine/crates/census/src/walk.rs`, which has the new field `Corpus.root_ids`, and on two files of `engine/crates/query/src/`.
24. **`docs/spec/taxonomy-model.md` names HW-DR-0206 and declares no `traces_to` to it (#2843).** `relation.mention.undeclared` reports it as information.
25. **The summary and the Obligation section of HW-OBL-0045 are behind its discharge (#2842).** Both say that no document states what `{shelf}` holds. The note of 2026-12-28 in the same record says where the statement is. A person accepts the rewrite.
26. **Documents name HW-DR-0207 and declare no relation to it (#2842).** Among them are the contracts of `check`, `export` and `generate`. HW-DR-0207 also takes two `warrant.evidence.unsupported` warnings, for its `traces_to` to HW-DR-0125 and to HW-DR-0139, which nobody has accepted.
27. **HW-DR-0207 governs three files, and named roots are in three more (#2842).** They are `engine/crates/resolve/src/roots.rs`, `engine/crates/graph/src/anchors.rs` and `engine/crates/lock/src/lib.rs`. A person declares or refuses each edge.
28. **A case of `engine/crates/cli/tests/printed.rs` failed one time and then passed (#2842).** The builder saw the row `check-untyped-existing` fail with "./.headwater is not there". The next full run passed. The case exists in the tree, and this record did not reproduce the failure.
29. **Two contracts state what files do, and declare no `governs` edge to them (#2755, #2548, #2818).** `docs/interfaces/headwater-taxonomy.md` does not name `engine/crates/resolve/src/flatten.rs` or `engine/crates/resolve/src/unread_shelf.rs`. `docs/interfaces/headwater-check.md` does not name `engine/crates/cli/src/refusals.rs` or `unread_shelf.rs`. A person declares or refuses each edge.
30. **A test comment counts the exit reasons wrongly (#2548).** The comment of `the_report_survives_a_standard_error_that_cannot_be_written` in `engine/crates/cli/tests/json.rs` calls the unwritable stream the twelfth reason. The section *Exit status* of the contract of `headwater check` calls it the eighth row.
31. **HW-DR-0120 states a `--fix` that now has an exception (#2849).** Its bullet on `relation.attribute.diverged` says that `--fix` writes the value of the source onto the back-link. `engine/crates/check/src/attribute_diverged.rs` offers no patch where the source has a blank `id`.
32. **HW-DR-0192 traces to test files alone (#2757).** `engine/crates/cli/src/harness.rs` holds the behavior that it rules. A person declares or refuses the edge.
33. **The authoring subsystem page does not name one refusal (#2842).** `docs/subsystems/authoring.md` governs `engine/crates/scaffold/src/lib.rs`. It does not say that `new` and `split` refuse a facet that the corpus root gives, which is `Refusal::FacetFromRoot`. No sentence of the page is false.
34. **Settled on 2026-12-30: HW-DR-0196 said that the rule reads every occurrence in the sentence (#2861).** The owner ruled for a dated note, and the note of 2026-12-30 on that record says that the rule skips web and mail addresses (#2891).
35. **The contract of `check` governs one scale test and not the address test (#2861).** `docs/interfaces/headwater-check.md` declares `governs` to `engine/crates/cli/tests/linear_scale.rs`. It has no edge to `engine/crates/cli/tests/web_address.rs`, which holds the behavior that the page states.
36. **No decision record says why these forms count as an address (#2861).** The contract of `check` lists the forms, and says that a word after a comma is missed. The comments of `engine/crates/doc/src/sentences.rs` give the forms alone.
37. **The changelog text of PR #2866 says that no page that passed now fails, and one form does (#2861).** With the retired term "white list", an address in angle brackets between the two words now makes the term. The verifier planted the page, and no real page is known.
38. **`check --fix --change` with one `--verified-edge` also stamped five other edges (#2874).** It ran on a merge that was not committed. The edges were in `docs/process/specs/orchestration-architecture.md`, and nobody had read two of the files. The probable cause is the `last_verified` date that `main` had moved. No one tested that cause. If a test confirms it, the defect has an outside reader and goes to the tracker.

## Discharge

An item on an edge discharges when the edge is declared or a person records that it is not wanted. An item on a date or a stamp discharges when a person reads the document again. An item on a sentence discharges when a merged change corrects it. An item on a test discharges when the test reads what the item names. Items 8, 10 and 13 wait on the owner. This record discharges when every item has discharged.
