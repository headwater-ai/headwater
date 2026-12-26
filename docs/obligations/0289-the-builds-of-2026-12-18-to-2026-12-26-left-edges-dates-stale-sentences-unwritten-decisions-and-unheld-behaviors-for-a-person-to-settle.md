---
id: HW-OBL-0289
status: current
status_since: 2026-12-26
summary: "Fifty-five intake items of run 20261223-0201 about this corpus and its engine. None names an outside reader. Each names the file and the symbol to read."
last_verified: 2026-12-26
title: "The builds of 2026-12-18 to 2026-12-26 left edges, dates, stale sentences, unwritten decisions and unheld behaviors for a person to settle"
waiting_on: build
provenance:
  warrant: asserted
  drafted_by: claude-opus-5-6
---

# The builds of 2026-12-18 to 2026-12-26 left edges, dates, stale sentences, unwritten decisions and unheld behaviors for a person to settle

## Context

The product owner ruled the intake lines of run `20261223-0201` between 2026-12-22 and 2026-12-26. Lines carried from run `20261214-2328s1` are among them. The items below come from the reports of the maintainer, the builders and the verifiers, and none names a reader outside this repository. [HW-OBL-0286](0286-the-builds-of-2026-12-16-to-2026-12-18-left-edges-verification-dates-record-text-and-two-unheld-behaviors-for-a-person-to-settle.md) is the same kind of list for the days before.

Each item was checked on `main` when its line was ruled, by the file and the symbol that it names. The product owner read the quoted sentences again on 2026-12-26, on `main` at `d44763638`, and marked each item that a later change had settled. That reading did not run a mutant, a timing or a race again. The intake cites the numbers of this list, so a settled item keeps its number.

## Obligation

1. **The refusal of two shelves on one index path has no record (#2445).** `docs/subsystems/projections-and-export.md` does not name the refusal. No decision record says why the engine refuses the two shelves when it reads the taxonomy, and does not merge or rename them.
2. **Two dates.** `docs/interfaces/headwater-generate.md` gained a paragraph in #2445 and keeps `last_verified: 2026-11-25`. HW-DR-0087 reads suspect on `engine/crates/check/src/language.rs` (#2441).
3. **Three obligation records are behind the tree.** `docs/interfaces/headwater-generate.md` states what `{shelf}` expands to, and HW-OBL-0045 records no partial discharge (#2445). HW-OBL-0106 keeps a title that HW-DR-0178 made partly false, because the probe `r9-shelf-layout` edits that exact title. A person rules whether the probe retires, and accepts the narrowed record again (#2372). `docs/spec/open-obligations.md`, under *A human maintains this list by hand*, names a condition that reopens it, and HW-DR-0181 may meet that condition (#2370).
4. **Edges of the rules built from 2026-12-18 to 2026-12-20.** `engine/crates/check/tests/outside_root.rs` has no governing document, and HW-DR-0084 is the decision that it holds (#2441). `docs/spec/check-layer.md` and `docs/subsystems/checks-and-cache.md` declare no relation to HW-DR-0177 (#1983). HW-DR-0178 names HW-DR-0057 with no relation (#2372). `docs/subsystems/projections-and-export.md` claims `evidenced` through HW-DR-0063, which is `asserted` (#2378). HW-DR-0174 does not govern `engine/crates/generate/src/copy.rs`, which holds its copy rules, and HW-DR-0126 declares no edge to HW-DR-0181 (#2370). Four pages name HW-DR-0182 with no edge: `headwater-check.md`, `headwater-new.md`, `headwater-split.md` and `docs/spec/taxonomy-model.md`. HW-DR-0182 governs `sections.rs` and `placeholder.rs` of the check crate alone (#2374).
5. **No test holds the byte order mark for three callers of `body::scan` (#2441).** The callers are `sections.rs` and `frontmatter.rs` of the check crate and `engine/crates/cli/src/survey.rs`. The text that they pass starts at offset 0.
6. **One sentence of 30 words** stands in `docs/interfaces/headwater-generate.md` (`language.controlled.not_met`, #2378).
7. **Edges of the builds from 2026-12-20 to 2026-12-23.** `docs/how-to/govern-a-monorepo-as-one-corpus.md` links the `headwater new` contract with no `traces_to` (#2349). `docs/interfaces/headwater-split.md` does not govern `engine/crates/doc/src/relink.rs` (#2351). Six pages name HW-DR-0183 with no edge: the n8n worked example, the how-to that brings an existing tree, the contracts of `check`, `infer` and `taxonomy`, and `docs/spec/check-layer.md` (#2352). `docs/interfaces/headwater-taxonomy.md` and `docs/subsystems/taxonomy-distribution-and-audit.md` name HW-DR-0184 with no edge (#2577). `docs/interfaces/headwater-gate.md` does not govern `engine/crates/check/src/readset.rs` (#2437). HW-DR-0180 states how a `shelf_sections` file marks a state, and does not govern `engine/crates/generate/src/shelf_sections.rs` (#2551). HW-DR-0088 and HW-DR-0094 read suspect on the release workflows, and `docs/interfaces/headwater-show.md` on the two files of the command line (#2526, #2630).
8. **Sentences and comments that a build left false.** Each one needs a corrected clause.
   - The comment on `kinds` with no scheme in `.headwater/overlay.yml` says that each page raises `identifier.unusable`. HW-DR-0166 reasons from the same count. Since #2352 it is one finding on the lock.
   - The *Discharge* of HW-OBL-0107 says that HW-OBL-0067 holds a gap, and HW-OBL-0067 is discharged.
   - Two sentences on a query string in the comment of `redirected`, `engine/crates/graph/src/links.rs`, contradict each other (#2526).
   - HW-AC-0001 says that its command returns four lines, and it returned ten on 2026-12-23. The criterion fails on its own terms (#2577, #1607).
   - The *Discharge* of HW-OBL-0120 has no item for a waiver date that `headwater gate` must act on. Only the comment on `Verdict::waivers` says so (#2437).
   - `docs/subsystems/checks-and-cache.md` omits where the `expires` lines of a read set come from (#2437).
   - HW-OBL-0286 item 1 says that no document governs `engine/crates/generate/src/shelf_index.rs`, and HW-DR-0180 governs it.
   - HW-OBL-0275 says that the Windows job runs on pull requests. It also runs on each push to `main` (#2630).
   - `docs/subsystems/command-surface.md` names four enums of second words and omits `HookWord` (#1607).
9. **Acceptances that a person gives again or leaves.** `docs/how-to/relocate-a-shelf.md` is at `warrant: asserted` after a rewrite (#2526). `docs/spec/harness-support.md` is `accepted` with `last_verified: 2026-09-09`, and #2575 and #2576 changed it. `docs/spec/distribution-and-federation.md` is `accepted`, and #2530 changed one sentence. HW-PD-0023 is `asserted` after #1275 rewrote its *Consequences*.
10. **Rulings that no decision record holds.** They are the rulings on `taxonomy.location` and on `--expect` with a wrong package (#2577, #2595), and the choice of one name for the `harness` selection (#2575). They stand in the interface contracts alone. HW-DR-0125 says "No root holds code", and the root of a code repository does (#2528).
11. **Regressions that no test catches, each found by a verifier's mutant.** `holds_no_other_bytes` in `engine/crates/resolve/src/package.rs` can accept an artifact with one member too few (#2306). `one_shelf` in `engine/crates/scaffold/src/lib.rs` can match a prefix or ignore case (#2349). Six mutants of `sections.require_when` are in the verify report on PR #2546 (#2374). HW-OBL-0074 does not say that a skipped raise of `EMITTER_SET` is caught by nothing (#2551).
12. **No report names an exception that is about to lapse (#2437).** The directive in HW-OBL-0216 holds through 2026-12-31. A strict run with an earlier date in that directive still passed on 2026-12-26, so the lapse turns nothing red today.
13. **`Show::any` in `engine/crates/generate/src/lib.rs` has no caller (#2551).** Remove it, or keep it for a reader outside the crate.
14. **`LIMIT` in `engine/crates/fetch/src/lib.rs` is not the largest body that the crate reads (#1607).** The client refuses a body that reaches the limit, so a zip of exactly 64 MiB is refused.
15. **One failure of a loopback case on Windows.** `a_loopback_zip_unpacks_with_its_members_at_the_root` failed on run 51281469805 and passed on the parent commit (#2630). A second failure makes it a defect.
16. **HW-AC-0004 and HW-AC-0005 each carry `warrant.evidence.unsupported`** (#2637).
17. **HW-DR-0055 says that the review position "calls no verb of the engine"**, and it calls `check` and `route` (#2611).
18. **`release::satisfies` parses the range again for each version (#1607).** 119,952 entries under 2,000 comparators took 5.4 s. A public reader of a parsed range makes it one parse.
19. **HW-OBL-0042 contradicts itself since #1541.** It says that an `overrides` edge does not clear the finding and that the verdict reads no state facet (#1763).
20. **`docs/taxonomies/diataxis-site/fixtures/n8n/README.md` gives the version of the package as `4.3.0`**, and the pin beside it is newer (#1763).
21. **Ten comments say that the corpus excludes `docs/taxonomies/**`** or that the library README has no kind (#1763). They are in `.github/workflows/ci.yml`, `.headwater/overlay.yml`, `tools/repo/diataxis-facet-fixtures.sh`, `tools/repo/diataxis-fixtures.sh`, `tools/taxonomy/n8n-fixtures.sh` and `engine/crates/cli/tests/interface_contract.rs`.
22. **"Its name" points at the wrong subject** in the paragraph on `scratch` of `docs/subsystems/taxonomy-distribution-and-audit.md`, after the sentence on `fetch_bytes` (#1607).
23. **The cost of `--range` has no bound (#1607).** This is the finding of item 18, and one change settles both.
24. **A comment of `.headwater/overlay.yml` uses "the model of this system"** in the sense that #2621 removed from the tutorial.
25. **HW-OBL-0264 says that the tutorial keeps `last_verified: 2026-10-20`**, and the tutorial has a later date (#2621).
26. **HW-AC-0002, HW-AC-0003, HW-VER-0001 and HW-VER-0002 kept `last_verified`** when the command that each one states changed (#2637).
27. **HW-DR-0188 claims `evidenced` through HW-DR-0185, which is `asserted`** (#2612). A person reads HW-DR-0185, or the edge goes.
28. **`docs/subsystems/command-surface.md` names HW-DR-0188 with no `traces_to`** (#2612).
29. **Edges of the builds of 2026-12-24.** HW-DR-0188 declares none to `engine/crates/cli/src/harness_selection.rs` (#2661). `docs/interfaces/headwater-json.md` declares none to `engine/crates/cli/src/refusals.rs` (#2651). HW-DR-0112 does not govern the `probe_oracle_*` tests (#2637). HW-IFACE-headwater-check does not govern `engine/crates/adapter/tests/interface_page.rs` (#2625). HW-DR-0174 and HW-DR-0181 declare none to `engine/crates/doc/src/relink.rs`, which matters once PR #2678 merges (#2552). `docs/spec/authoring-and-lifecycle.md` and the n8n worked example name HW-DR-0190 with no edge (#2632).
30. **`docs/interfaces/headwater-check.md` says that `commands` lists each program that an adopter page may run.** The Vale how-to runs two others under a directive. The paragraph states that exception later, so a person rules whether an edit is owed (#2634).
31. **Three comments of the engine tests and the JSON reader are stale.** They are "the two targets would then measure two of them" in `engine/crates/cli/tests/common/hooked.rs` (#2637), the run counts and seconds in the header of `merge_provocation.rs` (#2664), and "a backslash and six characters" at `join_pairs` in `engine/crates/yaml/src/json.rs`, where it is five (#2651).
32. **HW-OBL-0038 says that a plan on each run makes a warm check about seven times slower.** The maintainer measured `generate --check` at 0.21 to 0.24 s after #2664, against 0.47 to 0.50 s for `check --strict`.
33. **HW-OBL-0030, HW-OBL-0168 and HW-OBL-0171 link `headwater-check.md#description`** for facts that stand under *Preconditions* (#2625).
34. **The text on a filled region in `docs/subsystems/projections-and-export.md`** must say that the body goes without its reference definitions, once PR #2678 merges (#2552).
35. **HW-DR-0135 says that the how-to gives the four messages in the order that an adopter meets them.** The guide holds two of them as topics with no fixed order (#2623).
36. **HW-OBL-0002 counts three voice categories.** `agent_passive` is a fourth, and it has a sample (HW-DR-0190, #2632).
37. **`docs/interfaces/headwater-json.md` reads suspect on `engine/crates/cli/src/lib.rs` and `main.rs`** (#2649).
38. **Settled.** The count of loopback routes in `docs/subsystems/taxonomy-distribution-and-audit.md` is correct now (#2596).
39. **No test of `headwater-api` reads `Session::projections`** (#2557).
40. **`docs/subsystems/taxonomy-resolution.md` names neither `descriptor.rs` nor `delivered.rs`** of the resolve crate, which hold two statements that stay out of the lock (#2557).
41. **HW-OBL-0061 counts two readers that normalize a path.** `whole` in `engine/crates/query/src/route.rs` is a third (#2649). The record is `accepted`, so a person edits it.
42. **A drive path is read as a relative path on Windows (#2649).** `whole` and `anchors::normalize` refuse an absolute path by a first `/` alone. Nobody ran it on Windows.
43. **Line 58 of `.github/assets/headwater-demo.tape` replaces a text that `init` no longer writes** (#2654).
44. **No test holds `visible()` on three lines of the `delivered` report** in `engine/crates/generate/src/lib.rs`. The cases are in the verify report of PR #2695 (#2557).
45. **`docs/interfaces/headwater-init.md` keeps `last_verified: 2026-09-25`** after the edits of 2026-12-24 and 2026-12-25 (#2692).
46. **Edges of the builds of 2026-12-24 and 2026-12-25.** Each line names a document, and then what it declares no edge to.
   - `docs/interfaces/headwater-taxonomy.md`: `setup.rs` and `vendor_argument.rs` of the command line crate (#2595, #2701).
   - `docs/interfaces/headwater-releases.md`: `vendor_argument.rs` and `tools/site/release-index.py` (#2719, #1607).
   - `docs/interfaces/headwater-generate.md`: `engine/crates/cli/tests/generate_unreadable.rs` (#2603).
   - `docs/interfaces/headwater-hook.md`: HW-DR-0192 (#2692).
   - HW-DR-0077: `.claude/tutorial/adopter_interface.py` (#2620).
   - HW-DR-0187: `tools/site/build-site.sh` and the two release workflows (#1607).
   - `tools/repo/release-guide-fixtures.sh` has no governing document, and HW-DR-0090 does not say that the digest is on the first line of the notes (#1607).
47. **Readings that a person owes for the builds of 2026-12-25.** HW-DR-0074 does not say that a query answers for an edge that binds nothing (#2652). HW-DR-0077 and `docs/spec/harness-support.md` keep `accepted` after edits by an agent, and the second claims `evidenced` through HW-DR-0192, which is `asserted` (#2692). `docs/interfaces/headwater-taxonomy.md` keeps `last_verified: 2026-12-22` (#2595).
48. **Four sentences that a build left false or incomplete.** The comment on `digest` in `engine/crates/resolve/src/package.rs` omits that the run must also install the artifact (#2595). HW-DR-0097 says that the deploy runs after "the two gating jobs", and it needs five (#2680). HW-DR-0094 names the wrong job for the local APT repositories, by a report that nobody confirmed (#1607). HW-DR-0091 says "the musl archive", and there are two (#1607).
49. **Two regressions of `taxonomy vendor` survive the cases of `engine/crates/cli/tests/publish.rs`** (#2595). They are V4 and V5 of the verify report of #2595.
50. **Edges of the last builds of the run.** Each line names a document, and then what it declares no edge to.
   - `docs/interfaces/headwater-hook.md`: `engine/crates/cli/src/harness.rs`, which holds the entry text (#2605).
   - HW-DR-0187: `integrations/headwater-check/resolve-version.sh`, `resolve-latest.py` and `site/install.sh`, which read the index that it governs (#1607).
   - `docs/subsystems/command-surface.md` and `docs/subsystems/taxonomy-distribution-and-audit.md`: HW-DR-0187 (#1607).
   - `docs/spec/distribution-and-federation.md` and `docs/subsystems/taxonomy-resolution.md`: HW-DR-0193. That record declares none to `engine/crates/check/src/lock_stale.rs` (#2731).
   - `docs/interfaces/headwater-check.md`: `engine/crates/check/src/voice.rs` (#2666).
   - HW-DR-0194: `flatten.rs`, `assembly.rs` and `release.rs` of the resolve crate, and HW-DR-0053 (#2732).
   - The contracts of `taxonomy`, `releases` and `help`: `engine/crates/cli/src/vendor_argument.rs` (#2735).
51. **Dates, stamps and one acceptance.** HW-DR-0187 reads suspect on `tools/site/release-index.py` and its fixtures (#1607). HW-IFACE-headwater-json and HW-IFACE-headwater-show read suspect on `engine/crates/cli/src/lib.rs` (#2614). `docs/spec/distribution-and-federation.md` is `accepted` with `last_verified: 2026-08-17`, and #2732 added three paragraphs. HW-DR-0042 is `accepted`, and #2734 moved its ceiling from 69 to 70 with no ruling of the owner. That question is recorded for the owner.
52. **Five records are behind the tree.** HW-DR-0033 says that `headwater-fetch` serves `taxonomy vendor`, and `releases` fetches too (#1607). HW-REQ-0001 cites a sentence that `CLAUDE.md` does not hold (#1607). HW-OBL-0078 says that an instance that meets an unknown name skips, and HW-OBL-0071 says one instance for each target. A voice regime that is read in part gives a verdict and a skip for one document (#2666). HW-OBL-0158 counts five global flags, and `GLOBALS` has seven entries (#2734).
53. **One choice with no decision record, and one optional text.** No record says that `headwater init` makes git ignore the capture-cost log by default (#2733). The *Invariants* of `docs/subsystems/taxonomy-resolution.md` name no case for the manifest arm of `flatten` (#2732).
54. **Three limits that a later change can meet.** `site/install.sh` starts one `awk` process for each version of the index, so a very long index holds it for minutes (#1607). The text of the write moment is 23,972 bytes under a bound of 24,000 in `engine/crates/cli/src/hook.rs` (#2715). `printed::every_command_line_prints_what_its_blessed_files_hold` failed once under parallel load and passed on the next run (#2614).
55. **A measurement: whether two builds of one engine version share a cached verdict (#2734).** The key of `.headwater/cache` holds no identity of the build. Two builds that differ in one rule can then answer for each other. The instrument is one corpus, two builds with one changed rule, and two runs over one cache.

## Discharge

An item on an edge discharges when the edge is declared or a person records that it is not wanted. An item on a date or an acceptance discharges when a person reads the document again. An item on a sentence discharges when a merged change corrects it. An item on a choice discharges by a dated note or a decision record. An item on a behavior discharges by a test that the named mutant fails, and item 55 by the measurement. This record discharges when every item has discharged.
