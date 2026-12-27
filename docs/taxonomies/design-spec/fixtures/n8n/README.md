# Fixtures for the design-spec taxonomy — the n8n corpus

Four real architecture documents from [`n8n-io/n8n`](https://github.com/n8n-io/n8n), typed against this entry. Nothing here is invented. The [other fixtures of this entry](../README.md) hold a miniature corpus for an imaginary system called Beacon, which is what criterion 4 calls a *realistic* corpus. This one is what criterion 4 calls a *real* one.

The [standards-spec fixture](../../../standards-spec/fixtures/n8n/README.md) types a second corpus of the same repository at the same pin: the rule files n8n's AI code reviewer loads. It is a separate tree rather than a wider one, because `corpus.root` is a single scalar string and one root cannot reach both `packages/` and `.agents/`. Several results below read differently beside it, and that README says which. Since 2026-12-02, a declaration can list several roots under `corpus.roots` ([HW-DR-0125](../../../../decisions/0125-a-monorepo-is-one-corpus-whose-declaration-lists-several-roots-under-one-lock.md)). The two fixtures stay two corpora because each takes a different bundle, design-spec or standards-spec, and all the roots of one corpus share one taxonomy.

Every number below came from the run this file quotes. Nothing here is predicted.

## Modification notice

**These four files are modified copies of n8n software.** The modification is the addition of one Headwater front-matter block at the top of each file, and nothing else. **The body of every copy, from the blank line after the closing `---` to the last byte, is identical to the pinned upstream file.** No word, no heading, no link, no spelling, no contraction and no line break was changed.

n8n's [Sustainable Use License](LICENSE.md) requires a prominent notice on a modified copy, and this section is it. The same license requires that anyone who receives any part of the software also receives a copy of the terms, so [`LICENSE.md`](LICENSE.md) beside this file is a verbatim copy of n8n's own, and not a link to it.

## The pin

| | |
|---|---|
| Fork | https://github.com/headwater-ai/n8n (forked 2026-09-01, default branch only) |
| Upstream | https://github.com/n8n-io/n8n |
| Branch | `master`. n8n's license states that content of branches other than `master` is not licensed, so every citation here names `master` and nothing else |
| Commit | `b0550cb3cb4d1752546a69056c55eccfb9111a12`, committed 2026-09-01T16:27:59Z |

The fork carries `LICENSE.md` and `LICENSE_EE.md` untouched and holds no commit of this project's. It is a mirror, and its only job is to keep the pin readable after upstream moves.

**The pin is not caution, and there is evidence for that.** Between a survey of this repository on 2026-08-31 and an adjudication of it on 2026-09-01, n8n's `.agents/review-rules/` corpus gained a whole category. One day, one new directory of five governing documents.

## The four files

Each row names the upstream path, which is also the path the copy sits at under `corpus/`.

| Upstream path at the pin | Bytes | Kind |
|---|---|---|
| `packages/@n8n/instance-ai/docs/architecture.md` | 23,914 | `design_spec` |
| `packages/@n8n/expression-runtime/ARCHITECTURE.md` | 16,796 | `design_spec` |
| `packages/@n8n/instance-ai/evaluations/ARCHITECTURE.md` | 5,454 | `design_spec` |
| `packages/@n8n/local-gateway/docs/ARCHITECTURE_CONNECTION_VS_SETTINGS.md` | 1,692 | `design_spec` |

The byte counts are of the upstream body, and the copies carry that many bytes plus their front-matter block.

**None of the four is under the Enterprise License.** n8n excludes a file with `.ee.` in its name and a file under a directory with `.ee` in its name from the Sustainable Use License. The tree at the pin holds 196 paths of the first form and 1,064 of the second. None of them is one of these four, and none of them is anywhere under `packages/@n8n/instance-ai/`, `packages/@n8n/expression-runtime/` or `packages/@n8n/local-gateway/`, which are the three directories this fixture read.

## How to run this corpus

This tree sits inside a directory that this repository excludes from its own corpus, `docs/taxonomies/*/fixtures/**`, so `headwater check` does not read it here. Assemble a scratch root out of three committed things and run the engine over it:

    ROOT=$(mktemp -d)
    cp -R docs/taxonomies/design-spec/fixtures/n8n/.headwater "$ROOT/.headwater"
    cp -R .headwater/packages "$ROOT/.headwater/packages"
    mkdir -p "$ROOT/packages"
    cp -R docs/taxonomies/design-spec/fixtures/n8n/corpus/packages/@n8n "$ROOT/packages/@n8n"
    headwater taxonomy resolve --root "$ROOT"
    headwater check --root "$ROOT" --no-cache --now 2026-09-01

Unlike the [Beacon fixtures](../../../brd-prd/fixtures/README.md#how-to-run-this-corpus), this one commits its own `.headwater/taxonomy.yml` and `.headwater/overlay.yml` rather than describing them in prose, because the shelf declaration is the measurement rather than a detail of the harness.

`sh tools/taxonomy/n8n-fixtures.sh` runs that block verbatim in CI and diffs the *What a run reports* section against what it prints. The entry sits outside the corpus root on purpose, the same reason the Beacon fixtures give.

### What that job holds, and what it does not

It holds the fourteen figures of *What a run reports* on all three n8n corpora, and it holds the version pin, which is the scalar that broke every one of these recipes for four minor versions of `headwater/standard`. It holds none of the probe arms below: the shelf-removed run, the narrow-pattern run, the three homogeneity rows and the house-regime probe each change a declaration before running, and no job reassembles them. So the job holds one more thing: none of the three pages states a check-instance count outside *What a run reports*. That count moves with every rule a release adds, so a probe arm below states its other figures and leaves that one out. **It holds no figure outside these three pages, and there are two such copies.** [The evaluation](../../../../evaluations/n8n-worked-example.md) restates the finding totals of all three n8n corpora in its own prose, and is the copy a reader outside this repository is most likely to meet. The job reads it for one thing only: it must state no check-instance count, because it has no section that the job diffs. [The diataxis-site fixtures index](../../../diataxis-site/fixtures/README.md#a-second-external-corpus-n8ns-skills) carries a seven-row table of that corpus's readings. The job reads this page and the two beside it, and nothing re-derives either of those two. Every figure in this paragraph is hand-measured, each is stated with the release that produced it, and a reader should re-run one rather than cite it.

## What the taxonomy needed before it could read one file

**The design-spec entry, exactly as it ships, types none of these documents.** Its one shelf is `spec_series` at `docs/spec/**`. Not one file of this corpus is under `docs/`. Run the assembly above with the shelf removed from `overlay.yml` and the run reports **4 files under the corpus root, 4 untyped, 0 excluded, 0 checked**, and `headwater check --strict` exits **0** with **0 findings**. The first and third of those read 42 and 38 until [HW-DR-0067](../../../../decisions/0067-the-vendored-package-root-moves-under-headwater-and-the-old-root-is-named-in-a-refusal.md) moved the vendored package out of this corpus root.

**That arm is green, which is the shape of failure the census crate names *systematically green*: four real governing documents that no rule read, and a passing run.** Until 4.2.0 the arm reported 0 findings and exited 0. From 4.3.0 `link.path.unresolved` ran over every file with front matter rather than over the typed set, so the broken prose link below was reported whether or not a shelf claimed the file that carries it, and the strict exit was 1 for a reason that had nothing to do with the four documents going unchecked. Since [HW-DR-0177](../../../../decisions/0177-a-rule-reads-the-links-and-the-directives-of-a-classified-document-only.md) the link rules read classified documents only, so the arm is green again, and that is the cost the decision accepted. The engine still reports the four as rows saying `no shelf pattern claims this path`. What did not exist when this arm was first recorded is the remedy: an overlay control that names `census.document.untyped` makes each of the four a warning, and one with `posture: blocking` fails the strict run on them ([HW-DR-0148](../../../../decisions/0148-an-engine-rule-can-run-only-where-a-control-names-it.md)).

**n8n does have a `docs/` directory, and it is not a counter-example.** It holds 272 files at the pin. 271 of them sit under `docs/generated/` and are `tbls` output produced from the database migrations. The 272nd is `docs/db.md`, an authored page whose subject is how that output is generated and where to read it. No architecture document, no review rule and no skill is under `docs/`. The governed prose is elsewhere, one document per package, which is the claim this fixture tests.

**A path pattern is the wrong instrument for a corpus that carries its signal in the filename.** The four documents share no directory. What they share is a name: `architecture.md`, `ARCHITECTURE.md`, `ARCHITECTURE.md`, `ARCHITECTURE_CONNECTION_VS_SETTINGS.md`. The pattern language admits `**` as a whole segment, so `packages/**/ARCHITECTURE.md` is legal. It claims **2 of the 4**: the run reports 2 typed and 2 untyped, and the two it misses report nothing a rule of the entry can see. The pattern that reaches all four is `packages/**`, which fixes one segment out of a corpus of 27,688 files and would claim every Markdown file in the monorepo if the corpus held them.

**The shelf has to be heterogeneous with one admitted kind, and that reads as a contradiction.** `kinds.design_spec` requires the facet `doc_type`, because this entry's own shelf is heterogeneous and needs a discriminator. A homogeneous shelf refuses a document that restates the kind its placement already states. So a `design_spec` on a homogeneous shelf reports an error whichever way the front matter is written, and both arms were run:

| The shelf, and the front matter | Findings |
|---|---|
| `homogeneous: true`, `doc_type: design_spec` declared | 13: `shelf.placement_is_primary` on all four, plus the nine below |
| `homogeneous: true`, `doc_type` removed | 13: `facet.required.missing` for `doc_type` on all four, plus the nine below |
| `homogeneous: false`, `discriminator: doc_type`, `kinds: [design_spec]` | 9 |

The three rows count errors, before [HW-DR-0183](../../../../decisions/0183-a-kind-with-no-identifier-scheme-is-reported-once-at-the-taxonomy.md) made the four `identifier.unusable` errors one. Measured on 2026-12-22, on this repository's build after engine 0.16.0, the rows read 10, 10 and 6.

The third row is what this fixture commits. A one-kind heterogeneous shelf makes the discriminator carry no information: every document writes the one value the shelf admits, and the front-matter key exists to satisfy a facet requirement rather than to tell two kinds apart.

## What a run reports

`headwater taxonomy resolve` then `headwater check --no-cache --now 2026-09-01` over the assembled root, with the committed `.headwater/`: **4 files under the corpus root, 4 typed, 0 excluded, 4 checked, 92 check instances, 13 findings, 6 of them errors and 7 warnings.** Four of the warnings are `warrant.evidence.absent`: the front matter added here states `evidence_basis: evidenced` on each document, and no document declares an evidence edge (#2376). The other three are `voice.forbidden_construction`, since headwater/standard 5.13.0. The census reads 4 `design_spec`. The graph reads 0 nodes, 0 declared edge halves, and 1 prose link that did not resolve. `headwater check --strict` exits 1.

**Nothing is excluded now, and the zero is this fixture's own finding closing.** The corpus root is `packages` and the vendored taxonomy package used to sit under `packages/` too, so this run had to be told that the package it resolves is not corpus content. The excluded count was the size of that package rather than anything about n8n: 101 files at `headwater/standard` 4.0.0, and 38 at 4.3.0. [HW-DR-0067](../../../../decisions/0067-the-vendored-package-root-moves-under-headwater-and-the-old-root-is-named-in-a-refusal.md) moved the package root to `.headwater/packages/`, which no corpus root an adopter can name reaches, so the exclusion is gone and the files under the corpus root are the four this page is about. The other counts move only when this corpus moves.

**This run reported 8 findings until headwater/standard 4.0.0 and 12 from it, 13 at 4.3.0, and 9 at 5.0.0. It reports 6 errors since [HW-DR-0183](../../../../decisions/0183-a-kind-with-no-identifier-scheme-is-reported-once-at-the-taxonomy.md). Each move is the fixture doing its job.** 4.0.0 requires the facet `title` on `design_spec`, and none of these four upstream files declares one. Giving them titles would falsify the corpus, because the value of this fixture is that nobody here wrote a word of it, so the four errors stand and the number moved. 5.0.0 deletes the `sequence` facet ([HW-DR-0117](../../../../decisions/0117-the-specification-series-names-a-part-by-its-slug-and-carries-no-sequence.md)), so the four findings that named it went. HW-DR-0183 reports a kind with no identifier scheme once and not once for each document, so four `identifier.unusable` errors became one.

Two findings on every document, a third on one of them, and one on the lock.

**The finding that 5.0.0 removed, four times until then.** `facet.required.missing`, an error, under `OB-FACET-1`:

    `design_spec` requires the facet `sequence`, and it is not declared

`sequence` was an integer, and the shelf layout through 4.x was `{sequence:02d}-{slug}.md`. n8n's architecture documents are one per package, and a package is not a position in a series. There was no number to write, and no fixture here invented one to make the run pass. The entry assumed that a design specification belongs to a numbered series, and this corpus was the first measurement that the assumption is false. 5.0.0 removed the requirement, and `headwater taxonomy diff` over this assembly reports the move as `consequence` BROKEN, 4 failed, because each of the four documents fails one requirement fewer.

**Finding 1, four times.** `facet.required.missing`, an error, under `OB-FACET-1`:

    `design_spec` requires the facet `title`, and it is not declared

`title` carries the `name` role, and headwater/standard requires it on this kind from 4.0.0. Every one of these four files opens with a first heading, and a heading is body text that no facet reads. The four documents were copied in byte for byte and no front-matter key was added to them beyond the block the modification notice names, so the requirement meets a corpus that answers it nowhere. **The remedy here would be to write four titles, and writing them would end the property that makes this fixture worth keeping.** A worked instance is evidence about somebody else's corpus, and a corpus that this repository edits until it passes is evidence about this repository.

**Finding 2, once, on `.headwater/taxonomy.lock`.** `identifier.unusable`, an error, under `OB-ID-2`:

    the kind `design_spec` declares no identifier scheme, and 4 of the 4 documents of the kind write no `id`, so no edge can name them

Until [HW-DR-0183](../../../../decisions/0183-a-kind-with-no-identifier-scheme-is-reported-once-at-the-taxonomy.md) the rule reported it four times, once on each document.

The design-spec entry declares five kinds and no identifier scheme for any of them. This repository's own overlay mints `spec_id` for its own use, and an overlay is not an admitted library entry. So a corpus that takes the entry alone gets four documents that cannot stand at either end of a relation. The `diataxis` fixture reported the same rule six times for the same reason, and the two together are one finding about the library rather than two about two corpora.

## The prose link that no rule reported until 4.3.0

`packages/@n8n/expression-runtime/ARCHITECTURE.md:426` writes the link `[n8n workflow package]` with the target `../workflow/`. From that document's directory that resolves to `packages/@n8n/workflow/`, and the tree at the pin holds no such path. The package it means is `packages/workflow/`, which holds 244 files, and the link would have to be `../../workflow/`. **The link is broken upstream, and this was checked against the whole tree at the pin rather than against the four-file slice.**

`headwater check` sees it twice now. It appears in the graph section as `1 prose links that did not resolve`, with the file, the line and the reason, and **from headwater/standard 4.3.0 `link.path.unresolved` also turns it into an error** under `OB-LINK-2`:

    `../workflow/` names no file of this repository: nothing stands at `packages/@n8n/workflow`

**Until 4.3.0 no rule did.** This section used to record that the run stated the fact and the report said 12 findings, none of which was this one, and that `link.fragment.unresolved` reads a fragment inside a document rather than a path. That is still true of `link.fragment.unresolved`, which ran four instances here and reported nothing. What changed is that a second rule reads the path. The count moved 12 to 13, and the thirteenth is this link.

**Neither of n8n's own two tools reports it.** This is the one defect in these four files that a reader would call a defect, and it went unreported by three tools when this fixture was first recorded. One of the three now reports it, which is the thing a fixture is for.

## What the entry reports nothing about

**Three advisory findings are about n8n's writing, and no error is.** From headwater/standard 6.0.0 the base binds a language regime by default, and the overlay of this fixture takes that binding out. So no admitted entry of this library holds prose to a controlled language, a source form, a sentence length or a retired term. `voice.forbidden_construction` ran four instances. No sentence in these four documents states a future intent, narrates a change, or announces a phase. Three sentences write a passive and name the agent after "by": "are guided by", "is ingested by" and "are invoked by". The `declarative` regime forbids that shape since headwater/standard 5.13.0, and each one is a warning. `section.required.missing` never instantiated, because this entry's `design_spec` declares no required sections.

Five of the six errors are about the metadata the typing added and the metadata it could not add, and the sixth is the broken link below. Through 4.x the counts in this table were 17, 17 and 13, and the four `sequence` findings were the difference. That is worth stating plainly, because a large finding count over somebody else's corpus is easy to mistake for a result.

## What this repository's own house regime would have reported

The measurement below is a probe and not a declaration, on the precedent the [brd-prd fixtures](../../../brd-prd/fixtures/README.md#what-the-bases-voice-regime-would-have-reported) set. Append `regimes.language.ste_house` from `.headwater/overlay.yml` of this repository to the fixture overlay, add `kinds.design_spec.language: ste_house`, and change nothing else. That is one regime and one line, and no line of any document.

This page states no count for this probe. The probe reads this repository's own `.headwater/overlay.yml`, so its counts move each time this repository edits its house regime, and no job assembles the probe to hold them. Run it to read them. The findings it adds come from these rules:

| Rule | Severity |
|---|---|
| `language.source_form.not_met` | error |
| `language.controlled.not_met`, a contraction (`doesn't`) | error |
| `language.controlled.not_met`, a semicolon in running prose | warn |
| `language.controlled.not_met`, a sentence past 25 words | warn |

`language.retired_term.used` runs and reports nothing.

**Three things in that run are worth more than the total.**

**Nearly all the hard-wrap findings come from two documents and not four.** `instance-ai/docs/architecture.md` and `instance-ai/evaluations/ARCHITECTURE.md` carry them. The other two documents carry almost none, because they are written one line per paragraph already. A house rule that reads as a verdict on a project turns out to be a verdict on the editor two of its authors used.

**There is no British spelling anywhere in the four documents.** The rule that catches one ran on every document and found nothing. n8n writes `organisation` and `behavioural` elsewhere in the repository, and not here. **The [standards-spec corpus](../../../standards-spec/fixtures/n8n/README.md#what-this-repositorys-own-house-regime-would-have-reported) at the same pin carries four of them, and the rule reports only `behaviour`**, because the engine's spelling table is a closed list. Read the two together: this sentence is a fact about four documents, and that one separates a corpus count from a rule count.

**The contraction is the one finding that is mechanically fixable.** `headwater check --fix` writes a British spelling, a contraction whose expansion is one word, a retired term that names a replacement, and a missing reciprocal link. The contraction alone is in that set, and the report marks it: it is the only line that reads `fix (mechanical)`. The hard wraps are mechanical to a reader and carry no patch, and `engine/crates/check/src/source_form.rs` states why in its own comment. Nothing here was ever run with `--fix`.

## What ages, and what does not

**The pin does not move and the upstream does.** Every count above is of the four blobs at `b0550cb`. Re-run the assembly at a later commit of `master` and every number is a different measurement.

**The excluded count used to move with the vendored package, and there is none to move.** It was 101 at 4.0.0 and 38 at 4.3.0, and every one of those files was the package rather than anything this corpus describes. The move of the package root took the whole count to 0, and the four typed rows are now the whole census.

**Two of the three findings are about declarations rather than about documents.** `facet.required.missing` on `sequence` stopped at 5.0.0, the day the entry stopped requiring it, and that was no change to n8n. The same rule on `title` stops the day the entry stops requiring it or the day somebody writes a title, and the second is the one this fixture refuses. `identifier.unusable` stops the day each document writes an `id`. A scheme alone moves it from the lock to the four documents. All of them are recorded in [the evaluation](../../../../evaluations/n8n-worked-example.md) as findings against the library. The third, `link.path.unresolved`, is about the document and moves the day somebody fixes the link upstream.
