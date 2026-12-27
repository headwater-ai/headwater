---
id: HW-OBL-0293
status: current
status_since: 2026-12-27
summary: "Twelve intake items of run 20261223-0201 about the build order, CI and the release guide. None names an outside reader. Each names the file and the symbol to read."
last_verified: 2026-12-27
title: "The run of 2026-12-26 and 2026-12-27 found run tooling, CI and release guide gaps that no outside reader meets"
waiting_on: build
provenance:
  warrant: asserted
  drafted_by: claude-opus-5-6
---

# The run of 2026-12-26 and 2026-12-27 found run tooling, CI and release guide gaps that no outside reader meets

## Context

The product owner ruled the intake lines of run `20261223-0201` on 2026-12-26 and 2026-12-27. The items below come from the reports of the maintainer, the builders and the verifiers, and none names a reader outside this repository. [HW-OBL-0290](0290-the-runs-of-2026-12-18-to-2026-12-26-found-run-tooling-ci-and-build-order-record-gaps-that-no-outside-reader-meets.md) is the same kind of list for the days before.

Each item was checked on `main` by the file and the symbol that it names. Items 1 to 4 were checked at `71d3f46aa`, and every item at `159a336ac`. That reading ran no fixture suite, no mutant and no timing again. The intake cites the numbers of this list, so a settled item keeps its number.

## Obligation

1. **Edges that read suspect after the run-lessons pull request (#2765).** They are HW-PD-0023, HW-PD-0031, HW-PD-0032, HW-PD-0033 and the orchestration architecture. HW-PD-0032 lists what `hold` records and does not name the attacks.
2. **No text says who applies the label `prioritise`.** `.claude/agents/hw-queue.md` sorts on it. HW-PD-0008 lists the labels that the product owner applies, and this one is not there.
3. **`tools/probe/probe-oracle-fixtures.sh` failed 1 of 176 cases on `main` at `887098177` (#2633).** The case `r9-shelf-layout` expects its reference change to pass. `voice.forbidden_construction` now reports the summary of HW-OBL-0106, and the pin of the probe did not carry that rule (#2688).
4. **`tools/hw-cargo` can link the crates of another tree (#2633).** It touches the sources only where `git rev-parse` gives a root. A tree from `git archive` has none, and its files have old dates. A 0.19.0 build then accepted a package that a clean 0.19.0 refuses. Item 4 of HW-OBL-0290 is next to this one.
5. **Four edges of HW-PD-0036 have no `verified_revision` (#2788).** They are `publish-crates.yml`, `engine-windows.yml`, `tools/ci/release-gate.sh` and `tools/ci/release-gate-fixtures.sh`. Read the four files against the record, then stamp the edges.
6. **HW-PD-0012 lists what a fixture reads in a release workflow, and one step is absent (#2788).** Under *Text that a fixture can read*, the list omits the notes step of `release-taxonomy.yml`. A fixture also finds that step by its name and runs it. Item 71 of HW-OBL-0290 is on the same list.
7. **`tools/engine/clippy.sh` waits on one host lock with no bound (#2775).** The script says that it waits, and it names no limit. A stage that caps its own call reads exit 124 and has no result.
8. **The Site job of CI can fail because an analytics script of a third party does not load (#2790).** It did on #2804, which touched no page. The hand-built pages carry the script, and `tools/site/check-site-console.py` has no exception for its host. The question on #2388, whether the site keeps the script, can settle this item. Settled on 2026-12-27 by the pull request that wrote HW-DR-0205. The script stays, no browser check reaches its host, and `check-site-console.py` passes over that one load and counts it.
9. **`cut-a-release.md` leaves out two facts, and two of its edges read suspect (release 0.20.0).** Engine step 5 lists the classes of file in the release pull request and omits `.headwater/taxonomy.yml`, which step 1 moves. The guide does not name the case where a package needs an engine floor that is not released. In that case the version moves in a pull request of its own first (#2811). The two edges are on `engine/Cargo.toml` and `engine/crates/cli/tests/publish_order.rs`.
10. **The fixture suites remove their own scratch directory with a recursive delete on a variable (#2782).** `trap 'rm -rf "$scratch"'` in `tools/repo/readme-fixtures.sh` is the form, and most suites under `tools/site/` have it. The variable comes from `mktemp -d`. The owner asked the agents of the run for no recursive delete on a variable, so the owner rules whether that covers these scripts.
11. **Two groups of `tools/repo/readme-fixtures.sh` read four pages (#2784).** Groups 11k and 11l hold the explanation of project words and the quoted package lines. The home page, `/proof/`, `/decision-records/`, `/front-matter/` and `/outdated-docs/` are in neither group.
12. **`run-dir.sh rulings` marked a new question as answered when its issue had an older answer.** `answered_issues` in `tools/run/run-dir.sh` reads the issue numbers of the `OWNER` lines, and `render_rulings` compared numbers alone. A second question on #2782 or #2785 therefore read "answered: yes" on the day that it was asked. Settled on 2026-12-27 by the pull request that discharged [HW-OBL-0255](0255-a-ruling-block-reads-as-answered-when-any-owner-line-of-any-date-names-its-issue.md).

## Discharge

An item on a tool, a workflow or a fixture discharges when a merged change settles it, with a case where one can exist. An item on a record or an edge discharges when a merged change corrects it, or when a person records that it stands. Item 10 waits on the owner. This record discharges when every item has discharged.
