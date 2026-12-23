# Fixtures for the decision-record taxonomy

A miniature ADR log in the tradition, under `corpus/`, with the obligation register that this entry pairs with it. Beacon is invented, and it is the same invented system that the [design-spec fixtures](../../design-spec/fixtures/README.md) use, so the two entries are visibly two traditions over one project.

Everything here is invented, including the names. `warrant: accepted` requires an `accepted_by` that names a human, so the fixtures write `fixture-acceptor`.

## A runner reads these files now, and that changes what this file is

The design-spec fixtures state their expected findings in prose, and they say why: "No runner reads these files. There is no engine." An engine exists. So this file states what a run reports, and it states it because a run reported it rather than because a reader predicted it.

This tree sits inside a directory that this repository excludes from its own corpus, `docs/taxonomies/*/fixtures/**`, so `headwater check` does not read it here. So a run assembles a root first, by the recipe below. Case group 8 of `tools/repo/decision-record-fixtures.sh` reads the recipe from this file and runs it on every pull request. It holds no copy of the recipe, so a package release that breaks the recipe makes CI red.

The recipe is two copies and two files. Run each copy from the repository root. Write `{version}` and `{digest}` as the `version` and `digest` lines of your own `.headwater/taxonomy.yml`, so that the root binds the package your checkout vendors. The runner writes this repository's values there. Then run `headwater taxonomy resolve` and `headwater check --no-cache` in the root. The bundles come from the vendored package, so no library entry under `docs/taxonomies/` goes into the root. A copy of one would put its own fixtures into the corpus.

The runner also claims each identifier that the tree declares, as `headwater new` does for an adopter. It writes one claim file under `.headwater/ids/<scheme>/` for each `id:` that matches a scheme of the lock. Without the claims, a run reports `identifier.claim.missing` on each document that has an identifier. That finding is a defect of the assembly and not of the fixture.

**That a fixture corpus needs assembling is a finding rather than an inconvenience.** A package ships reference corpora, and [distribution and federation](../../../spec/distribution-and-federation.md#upgrading) measures compatibility against them. Nothing declares where such a corpus sits or how a run reaches one. The [doctrine](../doctrine.md#findings) does not carry this, because it is a fact about every entry rather than about this one.

### The Beacon root

| Copy | To |
|---|---|
| `.headwater/packages/` | `.headwater/packages/` |
| `docs/taxonomies/decision-record/fixtures/corpus/docs/` | `docs/` |

`.headwater/taxonomy.yml`:

```yaml
taxonomy:
  package: headwater/standard
  version: {version}
  digest: {digest}
  bundles: [evidence-and-obligation, decision-record]
  overlay: .headwater/overlay.yml

corpus:
  root: docs
```

`.headwater/overlay.yml`:

```yaml
add:
  identifier_schemes.decision_id.namespace: HW
  identifier_schemes.obligation_record_id.namespace: HW
```

## What each document exercises

| Document | Kind | What it is here for |
|---|---|---|
| `docs/decisions/0001-deliver-at-least-once.md` | `decision` | The superseded end of a succession pair, retained with its successor named |
| `docs/decisions/0002-store-attempts-in-postgres.md` | `decision` | `traces_to` an evaluation, and one half of the planted conflict |
| `docs/decisions/0003-refuse-a-dead-letter-queue.md` | `decision` | A refused proposal, which the state vocabulary cannot tell from an abandoned decision |
| `docs/decisions/0004-deliver-exactly-once-per-destination.md` | `decision` | The successor, and the source of two obligations |
| `docs/decisions/0005-partition-by-tenant.md` | `decision` | A proposal that nobody ruled on, in `draft` since January |
| `docs/decisions/0006-hold-attempt-state-in-redis.md` | `decision` | The other half of the planted conflict, and both are `current` |
| `docs/obligations/0001-window-length-is-unmeasured.md` | `obligation_record` | A discharged obligation, with both halves of `discharges` present |
| `docs/obligations/0002-redis-durability-waits-on-an-operator.md` | `obligation_record` | An obligation with no honest window, which is why no expectation is declared |
| `docs/obligations/0003-integration-guide-states-the-old-guarantee.md` | `obligation_record` | Two planted defects, below |
| `docs/evaluations/retry-ceiling-measurement.md` | `evaluation` | The evidence-and-obligation kind that `discharges` runs from, so the fixture exercises the dependency |

## What a run reports

`headwater check --no-cache` over the assembled root types and checks every document. The table under [The findings a run reports](#the-findings-a-run-reports) lists each finding that the run must report, as a rule and a document. Case group 8 fails when the run does not report one of them, and when it reports a rule that [the second table](#the-rules-a-run-reports-on-no-document) names. The runner prints the total and the count for each rule, and it asserts neither, so a new rule of the engine can add a finding without a red suite. Items 1, 2 and 4 below are planted. Item 3 no longer reports. Items 5 and 6 are not planted.

**1. `0003-integration-guide-states-the-old-guarantee.md` has no `Discharge` section.** `section.required.missing`, error, under `OB-SECT-1`. The kind requires `Context`, `Obligation` and `Discharge`, and the third is the one that makes a debt actionable. An obligation whose discharge nobody can state is a wish, and this is the fixture that proves the heading is enforced rather than suggested.

**2. The evaluation declares `discharges: HW-OBL-0003`, and that record does not name it back.** `relation.reciprocity.missing`, error, under `OB-REL-1`, with a mechanical fix. The relation this entry adds is the one under test, and the fixture proves that its `reciprocal: required` reaches the runner.

**3. The evaluation is cited by no register, and a run no longer reports it.** This was `relation.participation.overdue`, warning, under `OB-REL-3`, and it was not planted. The design-spec entry declared `evidence-cited` on `kinds.evaluation`, with `to_kind: decision_register`. This corpus keeps its decisions as documents and holds no `decision_register`, so no document in it could satisfy the expectation. That made the finding the [first doctrine finding](../doctrine.md#findings) arriving as a measurement, and design-spec's own [finding 4](../../design-spec/doctrine.md#findings) predicted it from the inside.

Two changes removed it. [HW-OBL-0039](../../../obligations/0039-a-participation-expectation-names-one-target-kind.md) is discharged: an expectation can now omit `to_kind` and admit every target kind of its relation, and its Discharge cites this fixture as the outside measurement of the cost. Then `evaluation` moved to the evidence-and-obligation entry, and the `evidence-cited` expectation did not move with it, as design-spec's [doctrine](../../design-spec/doctrine.md#what-hw-dr-0044-moved-out-and-why-the-rest-could-not-follow) records. The rule `relation.participation.overdue` is still in the run, and over this root it reports nothing. So the table below does not list the finding, and a change that restores it is a regression of the package and not a repair of this fixture.

**4. The two `current` decisions joined by `conflicts_with` are reported, once in each file.** `relation.pair.invalid`, warning, with no fix. `HW-DR-0002` and `HW-DR-0006` contradict each other, both are `current`, and both declare the edge. The base declares `conflicts_with` with `invalid_when: {both: {status: current}}`, and [the taxonomy model](../../../spec/taxonomy-model.md#the-decision-relation-vocabulary) lists that state first among the four checks that the decision-relation vocabulary brings. Until [#1491](https://github.com/headwater-ai/headwater/issues/1491), no rule read the declaration, and this pair passed in silence, so the conflict was planted before any rule could report it. The rule reads the condition as the taxonomy declares it, so each author learns of the conflict in the file that declares it. The fix supersedes one side, and only a person can choose the side. A current decision that overrides one side clears the finding when it is the other side, or when it links the other side (#1541). The overridden decision can stay `current`. The [doctrine](../doctrine.md#findings) carried the finding.

**5. The summary of `0004-deliver-exactly-once-per-destination.md` narrates a change.** `voice.forbidden_construction`, warning, under `OB-VOICE-1`. The summary writes "no longer", and the `declarative` voice that the base binds to `decision` forbids change narration. Nobody planted it. The table lists it so that the run holds it, and the prose stays as written, because a fixture rewritten to make a run quieter no longer tests the rule.

**6. `0005-partition-by-tenant.md` is at `draft` and says that a person accepted it.** `warrant.acceptance.at_initial`, warning, under `OB-WARRANT-5`. The record is at `draft`, the state that its regime opens at, and its summary says that nobody ruled on it. But its `provenance.warrant` is `accepted`, with an `accepted_by`. One of the two is false, and only a person can say which. Nobody planted it. The table lists it so that the run holds it, and the record stays as written for the reason that item 5 gives.

### The findings a run reports

| Rule | Document | Planted |
|---|---|---|
| `section.required.missing` | `docs/obligations/0003-integration-guide-states-the-old-guarantee.md` | yes |
| `relation.reciprocity.missing` | `docs/evaluations/retry-ceiling-measurement.md` | yes |
| `relation.pair.invalid` | `docs/decisions/0002-store-attempts-in-postgres.md` | yes |
| `relation.pair.invalid` | `docs/decisions/0006-hold-attempt-state-in-redis.md` | yes |
| `voice.forbidden_construction` | `docs/decisions/0004-deliver-exactly-once-per-destination.md` | no |
| `warrant.acceptance.at_initial` | `docs/decisions/0005-partition-by-tenant.md` | no |

### The rules a run reports on no document

Case group 8 fails when the run reports one of these rules on any document of the root.

| Rule | Why no document reports it |
|---|---|
| `identifier.claim.missing` | The runner claims each identifier that the tree declares |
| `identifier.claim.stale` | Each claim names the document that declares it |
| `facet.required.missing` | Each document carries every facet that its kind requires |
| `relation.participation.overdue` | Item 3 above: no expectation reaches the evaluation |

## What a run does not report, and should

**Neither obligation of this tradition reports anything.** `OB-DR-1` and `OB-DR-2` are declared with `gap` dispositions and no control, so the register prints them as gaps and no rule fires. `0005-partition-by-tenant.md` has stood in `draft` since 2026-01-05 and nothing says so. An accepted record edited after acceptance would be equally invisible, and no fixture can demonstrate an absence, so this file states it instead.

## What ages, and what does not

No finding in the table reads the clock. Item 3 was the one windowed finding, measured from `status_since: 2026-06-15`, and it no longer reports. So a run on any date must report the same table, and the runner passes no `--now`.

## The external corpus of criterion 4: `inspect_evals`

Everything above this line is invented. Everything below it was written by people who have never heard of Headwater, and that is the whole point of it.

`tools/repo/decision-record-fixtures.sh` runs every case in this section. The corpus is not in the tree as typed documents: the runner assembles it from the pinned files under `sources/` at each run, adding front matter and nothing else, so no typed copy can drift from its source. The Beacon record above stands, and this record is beside it rather than in place of it.

Admission criterion 4 asks for "at least one **external** real or realistic corpus, typed by the entry **and recorded with its source, revision, paths, and run**". This is the first external corpus for this entry, and the fourth in the library: `design-spec`, `standards-spec` and `diataxis-site` carry one each, and `diataxis`, `brd-prd` and `evidence-and-obligation` carry none.

### Source, revision and paths

| | |
|---|---|
| Upstream | [`UKGovernmentBEIS/inspect_evals`](https://github.com/UKGovernmentBEIS/inspect_evals) |
| License | MIT, so the vendored copy below is clean with attribution. `sources/inspect-evals/LICENSE` is the upstream file at the same pin |
| Fork | [`headwater-ai/inspect_evals`](https://github.com/headwater-ai/inspect_evals), created 2026-09-11 |
| Pin | `360484a06383f9260279938262d78ed646ddbca1`, committed 2026-09-11T14:42:16Z on `main` |
| Paths | the 10 files of `adr/` at that commit, unedited |
| SHA-256 of `sources/inspect-evals/LICENSE` | `c593c2afc81388521eaeb03f0d1a4b01bc3e5147ed9cb16c1f129e5be353b6af` |

The runner reads the table below. Each row names the kind, the shelf its documents stand on, the pinned file, the path the assembled document takes, and the SHA-256 of the pinned file. A file under `sources/inspect-evals/adr/` with no row here fails the run, and a row naming a file that is not there fails it too.

| Kind | Shelf | Pinned source | Assembled path | SHA-256 of the pinned file |
|---|---|---|---|---|
| `decision` | `decisions` | `sources/inspect-evals/adr/0001-eval-metadata-location.md` | `docs/decisions/0001-eval-metadata-location.md` | `731e1b25f334f4eb11d73c6a09cacc1a3fa87bf32e191d14158c119cde88a67e` |
| `decision` | `decisions` | `sources/inspect-evals/adr/0002-versioning-metadata.md` | `docs/decisions/0002-versioning-metadata.md` | `85b0d71f0f5ff26ccadd3df0d91bfd0325a2a9f0aad6f4b52596baeea26996c3` |
| `decision` | `decisions` | `sources/inspect-evals/adr/0003-use-huggingface-hub-for-asset-hosting.md` | `docs/decisions/0003-use-huggingface-hub-for-asset-hosting.md` | `d0a6b87a6191af9d5206c53c9910d9274f083fd77a02c4eb2d1617c2ea4659c4` |
| `decision` | `decisions` | `sources/inspect-evals/adr/0004-no-floating-refs-for-external-assets.md` | `docs/decisions/0004-no-floating-refs-for-external-assets.md` | `a4a1bba67f33580bd0a25ed935d2c54f5c2bc7aede1dbd20ca13654cbe9bc31a` |
| `decision` | `decisions` | `sources/inspect-evals/adr/0005-asset-manifest-in-per-eval-config.md` | `docs/decisions/0005-asset-manifest-in-per-eval-config.md` | `a7defd579ef81351d94db669b40ac8d39e2465f895a637745a127f6788e8e8a3` |
| `decision` | `decisions` | `sources/inspect-evals/adr/0006-manual-upload-workflow-before-automation.md` | `docs/decisions/0006-manual-upload-workflow-before-automation.md` | `1c79a5b5379b334f69957f917c3e67eff799eaa1796088eb4e1b3ca837719f0c` |
| `decision` | `decisions` | `sources/inspect-evals/adr/0007-dataset-hosting-escalation-policy.md` | `docs/decisions/0007-dataset-hosting-escalation-policy.md` | `57ffbee40f7be6d1baf06a0f3f9568b76e0a30536bfeb8f2506c56ae3aa7e433` |
| `decision` | `decisions` | `sources/inspect-evals/adr/0008-task-configurability-uses-standard-inspect-layers.md` | `docs/decisions/0008-task-configurability-uses-standard-inspect-layers.md` | `3c84dbb08977b9ea4764eff7d3cb99d392b9591775e901e7baee936f36d288bf` |
| `decision` | `decisions` | `sources/inspect-evals/adr/0009-dependency-isolation-for-conflict-heavy-evals.md` | `docs/decisions/0009-dependency-isolation-for-conflict-heavy-evals.md` | `bdc896e9d51376c5244784e49fb5503b62205dd1818f87ce59df9ed700e26745` |
| `decision` | `decisions` | `sources/inspect-evals/adr/0010-hardened-cross-repo-ci-for-fork-pr-tests.md` | `docs/decisions/0010-hardened-cross-repo-ci-for-fork-pr-tests.md` | `251cdebf704006baaf2f10f58cf451ab59440778fe2229ace4789a2dcd5bebee` |

The identifier of each assembled document comes from the `pattern` of `identifier_schemes.decision_id` in the base package, with the namespace `IE` and the sequence read off the file name. No identifier is written into the runner.

### The status map, which is where this corpus bites

Front matter must carry `status`, and the value set is the base `lifecycle_state` vocabulary. The corpus writes its own state in a `## Status` heading, in prose. The runner maps one to the other by longest matching prefix of the table below, which is the ladder the [doctrine](../doctrine.md#the-lifecycle-ladder-maps-and-two-of-its-rungs-do-not) already states. A `## Status` value matching no row fails the run, so a re-pin that brings a new state word reddens this suite instead of being mapped away.

| The prose the corpus writes | The state the front matter carries |
|---|---|
| `Proposed` | `draft` |
| `Accepted` | `current` |
| `Superseded` | `superseded` |
| `Deprecated` | `deprecated` |
| `Rejected` | `deprecated` |

**A map by prefix is a lossy map, and the runner counts what it drops.** Four of the ten `## Status` values carry a second clause that the enum has no cell for: `0003`, `0005` and `0006` read `Accepted — implementation deferred`, and `0007` reads `Accepted — Stage 0→1 active, Stage 2+ deferred`. Each maps to `current`, and the clause after the dash is gone. The run prints that count, and the [evaluation](../../../evaluations/inspect-evals-worked-example.md) states what the dropped clause means.

### The case table

| Case | Expected result |
|---|---|
| Population guard | the source table carries at least one row, and `sources/inspect-evals/adr/` holds at least one file |
| Source coverage | the source table and the vendored directory name the same files, in both directions |
| Kind coverage | every kind the source table names is a kind the resolved taxonomy declares |
| License | `sources/inspect-evals/LICENSE` is present and is the file its digest seals |
| Digest seal | each pinned file's SHA-256 is the one the source table records |
| Byte identity | each assembled document, below its front-matter block, is its pinned source byte for byte |
| Status map | every `## Status` value in the corpus matches a row of the status map |
| Resolution | a root that selects `decision-record` resolves over the assembled corpus |
| External corpus typing | every document of the assembled corpus is typed, and all of them at `decision` |
| Section contract | `section.required.missing` is reported for no document of the corpus |

**The last case is an assertion and the finding denominators below are not.** The section contract is the one property of this corpus that is a claim about the tradition rather than a property of one team's prose, and it is the claim the entry makes in its own doctrine: Nygard's three sections are a convention the tradition carries, so a real ADR log should satisfy a contract written from it. A run that started reporting a missing section would be evidence against the entry, and that is worth a red suite. Everything else the run reports is printed and asserted by nothing, because a warning count is a property of somebody else's prose and a suite that asserted it would redden the day a rule of the engine widened.

**Two cases hold the pinning, and each holds only half of it.** The byte-identity case strips the front matter the runner wrote and compares what is left against the pinned file with `cmp`. It cannot fail on the content of a pinned source, because the runner assembles the document out of the same file it compares back to: it holds the stripper and it says nothing about whether the vendored file is still what the cited commit holds. The digest case is the other half, and it is what catches an edit to a vendored file. The whole value of an external corpus is that its prose was not written to pass, so a run that is green because somebody quietly repaired a heading, a status line or a link has measured this repository against itself again. Nothing else here detects that.

**Neither case reaches the upstream commit, and nothing in this repository does.** A digest recorded beside the file it was computed from seals against local drift and proves no provenance. Confirming that `360484a0` still holds these bytes takes a network fetch that no fixture runner here performs.

### What the runner enumerates rather than lists

No file name, kind name, shelf path, identifier or expected finding count is written into `tools/repo/decision-record-fixtures.sh`. The source rows come from the table above, the kinds come from the resolved taxonomy of the scratch root, the identifier pattern comes from `identifier_schemes.decision_id`, the status map comes from the status table above, and `status_since` comes from each document's own `## Date` heading. Each group opens with a population floor of zero, because a judge whose population came back empty reports green for the wrong reason.

**The runner claims every identifier it mints.** An adopter that mints an identifier writes a claim file under `.headwater/ids/<scheme>/`, so the assembler does too. Without it the run reports one `identifier.claim.missing` per document, which is a defect of the assembly and not of anybody's prose: the first run of this suite reported 18 findings, of which 10 were that.

**One value is a constant the runner writes, and it is a finding.** `summary` is required on every `governed_document` and nothing in an ADR of this tradition supplies one. The tradition writes a title and then a Context section; it has no one-sentence scent line, and no mechanical rule derives one from the prose without inventing it. So the runner writes the same sentence into all ten documents, and the corpus cannot satisfy that facet honestly. The evaluation carries this as a finding rather than a defect in their writing.

### The run record that criterion 4 asks for

Criterion 4 asks for a recorded run. It does not ask for a clean one. Recorded on 2026-09-11 by `sh tools/repo/decision-record-fixtures.sh`, against engine 0.1.2 and `headwater/standard` 4.3.0:

| Denominator | Reading |
|---|---|
| Files under the corpus root | 10 |
| Typed | 10 of 10, all at `decision` |
| Findings | 8 |
| Errors | 4, all `link.path.unresolved` |
| Warnings | 4, all `voice.forbidden_construction` |
| Exit status | 0 from `headwater check`, 1 from `headwater check --strict` |
| `section.required.missing` | 0 findings, and the rule ran 10 times over the 10 documents |
| `## Status` values the enum has no cell for | 4 of 10 |
| Findings `headwater check --fix` repairs | 0 of 8: `no finding of this run carries a patch` |

**The section contract holds in 10 of 10, and that is the headline.** `diataxis-site` had to refuse all 4 of its 4 external documents on `section.required.missing`, and this corpus satisfies the contract with no edit to any body. The difference is that Nygard's three sections are a convention the ADR tradition carries, while Diátaxis constrains a reader's purpose and says nothing about headings. Every one of the ten also carries `Status` and `Date`, and seven carry `Considered Options`. That reading goes against the open finding in [Open obligations](../../../spec/open-obligations.md) that a kind of a library entry cannot decline to state a section contract. It does not close it: that finding is `diataxis-site`'s, and one counter-case is not a ruling.

**The 4 errors are all the same class, and they are a property of the trimmed root.** 8 of the 15 relative links in the corpus point out of `adr/`, so a root holding the 10 files alone cannot resolve them. The engine reports 4 of the 8, and the other 4 went unreported for a reason that is a defect of the engine rather than of the corpus. The [evaluation](../../../evaluations/inspect-evals-worked-example.md) carries the measurement.

**The 4 warnings are the first thing this run found in somebody else's prose that no linter of theirs reads.** `voice.forbidden_construction`, in 3 of the 10 documents: three sentences narrate a change (`previously` twice, `used to` once) and one states a future intent (`will eventually`). The `declarative` voice that the base binds to `decision` forbids both, on the reading that a decision record states the position that holds and leaves the change to the record that made it.


### What the two link populations are, and why they are counted apart

The fourth Done-when box of [#488](https://github.com/headwater-ai/headwater/issues/488) asks whether the cross-links resolve, because nothing in the upstream `ruff` / `mdformat` / `markdownlint` stack resolves a link. Measured at the pin over the 10 files, with fenced code stripped: **43 inline markdown links, 27 absolute and 16 relative.** One of the 16 is a pure fragment. Of the remaining 15, **15 resolve against the upstream tree at `360484a0`**, including the 5 links into `internal/implementation-plans/external-asset-hosting.md`, the 7 ADR-to-ADR links, the 2 into `../docs/task-configurability.md` and the 1 into `../.github/security/incident-response-runbook.md`. The one fragment, `#related-work` in `0009`, resolves against that file's own `## Related Work` heading. There are no reference-style links and no autolinks in the set.

**A run inside the assembled corpus answers a different question, and its answer is not a defect in their prose.** 8 of the 15 point out of `adr/`, so a corpus root that holds the 10 files alone cannot resolve them and `headwater check` reports `link.path.unresolved`. That is a property of lifting files out of a repository, recorded rather than repaired, and it is the same distinction the [`diataxis-site` run record](../../diataxis-site/fixtures/README.md#the-run-record-that-criterion-4-asks-for) draws. The question the issue asked is the upstream one, and the upstream answer is 15 of 15.

**The cross-reference convention the issue describes is mostly prose that no tool can follow.** No file carries a `## Related ADRs` heading; `0007` carries the literal words as a prose lead-in on one line. Across the set there are 21 textual `ADR-00NN` references, of which 10 are each file's own identifier in its `#` title. Of the 11 that point at another record, 7 are markdown links and 4 are bare text. A cross-reference written as bare text is invisible to a link checker on either side of the fence.

## The second external corpus of criterion 4: Sysl's `docs/ideas/root.md`

Everything above this line types at `decision`. This section is `obligation_record`'s, and it exists for a different reason than `inspect_evals` does. `obligation_record` requires the `waiting_on` facet on a `current` record, and a `Context`/`Obligation`/`Discharge` section contract, and no invented fixture can test whether a real tradition satisfies either, because one set of people wrote the rules and the prose. An ADR log is the wrong source to ask, because it already has a proposal convention of its own. Sysl's `docs/ideas/` is the corpus this library named for that reason: it has no proposal convention at all, and `root.md` is a bare bullet list under one heading with no status, no date and no section that Nygard or this entry would recognize. It is vendored unedited for exactly that reason, and the run below is what a real "we should build this someday" list looks like against a kind that asks it to be an obligation record.

### Source, revision and paths

| | |
|---|---|
| Upstream | [`anz-bank/sysl`](https://github.com/anz-bank/sysl) |
| License | Apache-2.0, so the vendored copy below is clean with attribution. `root.md` carries no per-file notice of its own, and this table cites the upstream repository rather than vendoring a second `LICENSE`: the two cases this population runs, the digest seal and the byte-identity check, both read the vendored file and neither reads a license file |
| Pin | `43c498362ce2951e7f7442430f52f780e8bb0b56`, committed 2020-03-16T23:49:31Z on `master` |
| Paths | `docs/ideas/root.md` at that commit, unedited |

The runner reads the table below the same way it reads the first population's. A file under `sources/sysl/` with no row here fails the run, and a row naming a file that is not there fails it too.

| Kind | Shelf | Pinned source | Assembled path | SHA-256 of the pinned file |
|---|---|---|---|---|
| `obligation_record` | `obligations` | `sources/sysl/root.md` | `docs/obligations/0001-sysl-root.md` | `929eb54ffcb176294558f037997a87f44aec84c22d0f4e74682b263d6502f3df` |

### What this source has none of, and what the runner writes in its place

`root.md` carries no `## Status` heading and no `## Date` heading, so it states no value the first population's status map could read even if this table pointed one at it. The runner writes `status: draft`, on the reading that nothing in this list has been proposed to anyone, let alone accepted, and it takes the pin date above as both `status_since` and `last_verified`, standing in for a date the source itself does not carry.

`obligation_record` also requires `waiting_on` on a `current` record, closed to `ruling`, `build`, `measurement` and `adopter`, and `root.md` names none of them: it is prose, not a taxonomy document. Three of its four bullets are literal, unimplemented syntax proposals ("allow for file name extension...", "specify paths relative to root...", "allow for filenames rather than modules..."), which is the textbook case the guidance on `build` describes — "the answer is known and somebody has to write the code or the prose." The runner writes `waiting_on: build`, the same treatment `summary` already gets on the first population: a value the kind requires and the tradition's own prose does not supply.

### The run record for this population, recorded and not repaired

Criterion 4 asks for a recorded run, not a clean one, and this population is the one this library's doctrine keeps for that reading rather than for a passing section contract. `root.md`'s single `### Future enhancement ideas` heading is not `Context`, `Obligation` or `Discharge`, and rewriting it to read as one would defeat the reason this source was chosen over an ADR log that already has a convention. The [case table](#the-case-table) below asserts the section contract only over the first population; this population's own section-contract result is printed by the runner and recorded here rather than asserted, on the same reading `diataxis-site` already established for a kind whose section contract a real source was never written to satisfy.

Recorded on 2026-09-21 by `sh tools/repo/decision-record-fixtures.sh`, against engine 0.2.0 and `headwater/standard` 4.4.0: 1 of 1 document typed at `obligation_record`, and 3 of 3 required sections (`Context`, `Obligation`, `Discharge`) reported missing — `section.required.missing` fires once per absent heading, and `root.md` carries none of the three. This is not a defect in the runner's assembly: it is the honest measurement of a source with no proposal convention, checked against a kind that expects one, and it is the answer the issue that named this source asked for.
