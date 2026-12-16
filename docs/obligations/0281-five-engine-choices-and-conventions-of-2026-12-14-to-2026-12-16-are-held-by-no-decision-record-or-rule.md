---
id: HW-OBL-0281
status: current
status_since: 2026-12-16
summary: "Five intake lines of run 20261214-2328s1 name a rationale, a cache edition, an enum size limit or an amendment convention that no decision record or rule states."
last_verified: 2026-12-16
title: "Five engine choices and conventions of 2026-12-14 to 2026-12-16 are held by no decision record or rule"
waiting_on: ruling
provenance:
  warrant: asserted
  drafted_by: claude-opus-5-5
---

# Five engine choices and conventions of 2026-12-14 to 2026-12-16 are held by no decision record or rule

## Context

The product owner ruled the intake of run `20261214-2328s1` on 2026-12-16. Five of its lines name a choice that the code or a contract makes, and no record says whether it was ruled. None names a reader outside this repository. [HW-OBL-0278](0278-eight-rulings-and-engine-choices-of-late-november-are-stated-in-contract-prose-and-held-by-no-decision-record.md) is the same kind of list for late November, and [HW-OBL-0280](0280-the-builds-of-2026-12-14-to-2026-12-16-left-edges-verification-dates-and-record-text-for-a-person-to-settle.md) lists the other lines of this pass.

The product owner checked each item on `main` at `6b956f829`. `names_agree` and `given_once` are in `engine/crates/scaffold/src/lib.rs`. `filter_on` and `filter_facets` are in `engine/crates/generate/src/lib.rs`. `pub enum Refusal` of the scaffold crate is in the same crate's `lib.rs`.

## Obligation

1. **Why `headwater new` compares a bound title folder with `--title` by "same words or the slug", and why two equal `--facet` values are refused** (#2385). The reason is in `docs/interfaces/headwater-new.md`, in `names_agree` and `given_once`, and in the owner's ruling on #2385. The maintainer proposed a decision record, and the adjudicator ruled none was needed. A person rules which stands.
2. **Whether the `governs` edge of HW-DR-0158 widens to `engine/crates/generate/src/lib.rs`,** where `Projections::read` enforces the refusals the record states (`filter_on`, `filter_facets`). Today it governs only `relation_view.rs`.
3. **How an amended sentence is marked.** `docs/decisions/0139-a-bound-facet-takes-its-value-from-its-folder.md` still says, under *Decision*, that the restated-value warning "carries no patch". The amendment paragraph of 2026-12-15 below it says it does. The amend-below pattern of HW-DR-0054 leaves the old sentence standing with no pointer to the amendment. A rule or convention for marking the amended sentence is owed.
4. **No edition names the Markdown parser.** A change to how `body::scan` in `engine/crates/doc/src/body.rs` parses moves what every document-scoped rule reads. PR A of #2395 changed it: a tab after a closing fence now closes it. No edition names the parser, so a warm cache can serve a verdict that a document-scoped rule reached over the old parse. Only the two link rules raised their `VERSION`. A rule or a parser edition that HW-OBL-0074 would read is owed.
5. **The scaffold `Refusal` enum is at the size limit that `clippy::result_large_err` reads** (build of #2385). The next variant with a large payload fails clippy. A ruling on boxing the payloads, or on another shape, is owed before that change and not during it.

## Discharge

Each item discharges when a decision record, an amendment or a rule that states it is merged and names this record, or when the owner rules that it needs none and the ruling is quoted here. This record discharges when all five have discharged.
