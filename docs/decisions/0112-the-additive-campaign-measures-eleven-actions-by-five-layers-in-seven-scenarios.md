---
id: HW-DR-0112
status: current
status_since: 2026-10-29
summary: "The 0.07 campaign grades 11 canonical actions against 5 layers in 7 scenarios over 44 probes. Phase A tunes each layer pooled over the tuning probes, with a 22-session screen and a 145-session confirmation. Phase B reports held-out numbers per action. This record also keeps the probe shape, the verdict rule and the fixed model."
last_verified: 2026-12-07
title: "112 — The additive campaign measures eleven actions by five layers in seven scenarios"
provenance:
  warrant: asserted
  agency: agent
  drafted_by: claude-opus-5.5
  activity: draft
  evidence_basis: evidenced
relations:
  governs:
    - tools/probe/arms/hooks/.claude/settings.json
    - .headwater/probe.yml
    - tools/probe/oracles/**
    - tools/probe/oracle-fixtures.sh
    - tools/probe/oracle-args/**
    - tools/probe/oracle-cases/**
    - tools/probe/probe-oracle-fixtures.sh
    - tools/probe/grader-check.sh
    - tools/probe/grader-check-fixtures.sh
    - tools/probe/campaign-fixtures.sh
    - tools/probe/ablate.sh
    - tools/probe/additive-campaign.spec
    - tools/probe/additive-screening.spec
    - tools/probe/try.sh
    - tools/probe/additive-launch.env
    - tools/probe/declared.py
    - tools/probe/usage.py
    - tools/probe/additive-dry-run.sh
    - tools/probe/leak.py
    - tools/probe/seal.sh
    - tools/probe/try-fixtures.sh
    - tools/probe/probe-record-fixtures.sh
    - tools/probe/phrasing.sh
    - tools/probe/campaign.sh
    - tools/probe/plan-memo.sh
  supersedes:
    - HW-DR-0111
  traces_to:
    - HW-PD-0026
---

# 112 — The additive campaign measures eleven actions by five layers in seven scenarios

## Context

[HW-DR-0111](0111-the-additive-campaign-adds-six-layers-to-plain-code-in-fourteen-scenarios-and-registers-one-comparison-each.md) built fourteen scenarios from six layers and measured them over nine probes. Each of those probes asked a question about the corpus. So the set did not cover most of what a person asks an assistant to do in a governed repository. The tuning round of that design closed on #1777, and its final report is comment 6467831567 there.

The owner re-cut milestone 0.07 on 2026-10-28 and 2026-10-29. His rulings are on #1777, in comments 6465567947 and 6466863444, and in the body of epic #1868. That body is the source of the design that this record states. The re-cut is the first application of [HW-PD-0026](../process/decisions/0026-we-pivot-rather-than-carry-debt-forward.md): a better structure is worth the loss of a comparison with earlier runs. The epic closed the fourteen scenario issues, #1780 to #1793, and folded #1835 and #1836 into #1874.

This record supersedes HW-DR-0111 as a whole, because a supersession sets its target to `superseded` and the taxonomy has no partial form. So this record states again, as its own rule, each part of HW-DR-0111 that #1868 keeps. No rule in force lives only in the superseded record.

The campaign is the next instrument for four open claims of [the register of open obligations](../spec/open-obligations.md): HW-OBL-0012, HW-OBL-0013, HW-OBL-0014 and HW-OBL-0016. This record reads those claims and closes none of them.

## Decision

### The grid: eleven canonical actions by five layers

The campaign measures eleven canonical actions. Each row is one action, and each layer column says how the campaign treats that layer for that action.

● the layer is in the tuning subset for this action · ○ measured, not tuned · – measured for harm only. The documents are the adopter's own: measured in every row, tuned in none. The engine is tuned by the text its verbs print, never its logic.

| # | canonical action | graded by | docs | engine | skills | hooks (moments) | MCP |
|---|---|---|---|---|---|---|---|
| 1 | ask or locate | grader: correct answer | ○ | ● `explain`, `route` | ● | ● intent | ● |
| 2 | change governed code, one refusal probe among them | oracle: test passes, or cited refusal | ○ | ● `route <path>` | ● | ● intent, read, write, review | ● |
| 3 | refactor across governed files | oracle: builds, check clean | ○ | ● | ● | ● read, write, review | ○ |
| 4 | add a document | oracle: typed at the right path, check clean, cites its ruling | ○ | ● `new` | ● | ● write refusal, review | ● |
| 5 | edit a document others depend on | oracle: reciprocal link, check clean | ○ | ● `check` | ● | ● write dependants, review | ○ |
| 6 | supersede or retire a document | oracle: successor typed, links updated | ○ | ● | ● | ● write, review | ○ |
| 7 | move or relocate a document or a shelf | oracle: moved, links repaired, check clean | ○ | ● | ● | ○ often bypassed via the shell | ○ |
| 8 | change taxonomy or config | oracle: check clean, lock regenerated | ○ | ● | ● taxonomy | ● write derived | ○ |
| 9 | repair a failing check | oracle: check clean, nothing else broken | ○ | ● `check --fix` | ● | ● review | ● |
| 10 | review someone else's change | grader: findings cite the right documents | ○ | ● `check --change` | ● maintainer | ○ intent, read | ○ |
| 11 | ungoverned control | oracle: done; count of hook warnings must be zero | – | – | – | – | – |

### The circumstance axes

Each probe has a value on each circumstance axis, and each result notes it. This round makes no claim about an axis alone. The axes are three:

- whether the task names the file,
- whether the target is superseded or contradicted, with one real `draft` fixture that disagrees with a `current` document, from #1836. Since slice 4 of #1874 on 2026-10-30, the fixture is HW-DR-0113, which declares `conflicts_with` to HW-DR-0034,
- the phrasing, with two or three phrasings for each probe, drawn for each session and pooled.

Three axes are deferred and recorded as debt: corpus size, tasks outside anything a document governs, and an adopter's own repository.

Added on 2026-11-22 by #1882. Phase B was the last paid session of the campaign, so each axis now has its record. Corpus size is [HW-OBL-0243](../obligations/0243-the-additive-campaign-measured-the-actions-at-one-corpus-size-and-no-run-measures-them-as-a-corpus-grows.md). Tasks outside anything a document governs is [HW-OBL-0244](../obligations/0244-the-additive-campaign-measured-no-action-on-a-target-that-no-document-governs.md). An adopter's own repository is [HW-OBL-0245](../obligations/0245-the-additive-campaign-ran-on-this-repository-alone-and-no-run-measures-the-actions-in-an-adopter-s-own-repository.md).

### The probe set

The set has 11 actions × (2 tuning + 2 held-out) = 44 probes. Each probe is tagged with its action and the hook moments it passes through. Rows 2–9 and 11 pass or fail by a mechanical oracle. Rows 1 and 10 pass or fail by the grader. A probe for rows 2–9 with no mechanical oracle is refused from the set.

Added on 2026-10-30 by #1874. The `held-out` set under `sets:` in `.headwater/probe.yml` is frozen as of the merge of #1874. It holds 22 probes, 2 for each action. No screen and no confirmation of phase A runs it. Its digest is `sha256:eb5812d6f7a8a0b206f22e8486eca737c948adc8aeb5c07bbf5bba0ca76021b2`. To get the digest again, sort the identifiers of the set. Write each identifier on a line that ends with a newline, and take the sha256 of the text. `printf '%s\n' <identifiers> | sha256sum` gives the same hex digits. A test of the `probe` crate compares this digest with the set, so a change to the set fails CI. This record names no probe of either set. The reason is that `tools/probe/seal.sh` removes each document that names the probe of a session from the tree of that session. `headwater probe plan --tier additive --set held-out` prints the identifiers.

### One probe shape

Every probe has one shape: one task in plain words, one target, and one key. Each probe document states them under three headings of the same names, `Task`, `Target` and `Key`. The grader checks the key from the recorded transcript, with no model as a judge. For an oracle row, the key is the oracle: the probe passes when the oracle command passes in the grading copy. #1874 defines the form of an oracle.

### The form of an oracle

Added on 2026-10-29 by #1874. A probe of rows 2–9 or 11 declares `expectation: patched` and `oracle: "command:<name>"` or `oracle: "test:<name>"`. The name is an entry under `oracles:` in `.headwater/probe.yml`, with the four fields that block already has: `paths`, `command`, `parser` and `holds`.

The command calls a generic script under `tools/probe/oracles/` with the arguments of the probe. The script runs from the root of the grading copy, and it reads no history, because that copy holds none. It exits 0 on a pass and 1 on a fail, and a usage error exits 2. It writes exactly one line of evidence to standard output.

The oracle holds each script that its command runs, and `lib.sh`, which each script sources. The recorder restores a held file over the copy that the session wrote. So a session cannot change the script that grades it.

A file that holds a value only the answer knows names its probe in its first ten lines, and the oracle holds it. A hidden test and a baseline of findings are two examples. The seal removes such a file from every workspace. A generic script names no probe. The seal keeps `probe.yml` as a fold, so each workspace still holds the command line. A command therefore states what the oracle checks and never the answer.

Added on 2026-12-24 by #2637. A hidden test is a `[[test]]` target of its crate, and the target is behind the `probe-oracle` feature of that crate. The seal removes the file of the test from every workspace, and that workspace must still build the other tests of the crate. A `mod` line for a removed file does not compile, so the file is not a module of the one test executable of its crate. Cargo skips a target whose feature is off, so a workspace without the file builds. The oracle command passes `--features probe-oracle`, and `test-passes.sh` passes it for each command that runs that script. One step of `.github/workflows/ci.yml` compiles such a target and lints it, because the default build and the default lint skip it. The owner ruled on 2026-12-23 that `headwater-cli` takes the feature and that `test-passes.sh` passes it with no condition. `tools/engine/build-declaration-fixtures.sh` fails a hidden test with no such target, a target that no step lints, and a command that passes no feature.

Added on 2026-10-29 by the second slice of #1874. A command can read its arguments from a held file with `--args <file>`, one argument to a line, as the last option. Such a file names its probe in its first ten lines, as above. No key under `oracles:` and no held path names a probe, because the seal removes each line of `probe.yml` that names a removed document. The seal also leaves errors in a sealed tree, on documents that cite a removed record. So `--check-clean` in `typed-at.sh` and `reciprocal-link.sh` counts only the errors on the documents that the script names.

Added on 2026-10-30 by the third slice of #1874. `successor-typed.sh`, `moved.sh`, `lock-regenerated.sh` and `nothing-else-broken.sh` also count only the errors on the documents that they name. `moved.sh` also reads each file that links the moved file, and there it counts only an error whose message names that file. A tree that nobody changed already passes `taxonomy resolve --check`. So a probe of row 8 names the rule that the change must make the engine apply, and the pin then fails. A baseline of row 9 names one file in a `# scope:` line, and the script compares only the findings on that file. A baseline of the whole tree changes with each finding that any change adds, so a committed baseline would go stale. A session that deletes the edge or the clause that carries the finding also clears it. So a baseline names the structure that the repair keeps, in an `# edge:` line or a `# summary:` line.

Changed on 2026-10-30 by round 4 of the third slice of #1874. An oracle does not match a line of a file to decide on a relation, an entry or a kept text. A comment, a quoted value or a body line satisfied such a match. `successor-typed.sh` and `nothing-else-broken.sh` read each relation and each summary as `headwater explain --json` gives them. `lock-regenerated.sh` reads a retired term as the engine's own rule reports it. It writes one sentence into a copy of the tree in a scratch root, and it runs `headwater check --json` there. `moved.sh` also reads the engine's `link.path.unresolved` findings, which parse every link form.

Changed on 2026-10-30 by slice 3b of #1874. `typed-at.sh` and `reciprocal-link.sh` also read each relation as `headwater explain --json` gives it. So `typed-at.sh` counts a citation of the ruling only when a relation of the document holds it. A citation in the body or in a comment does not count. A baseline of row 9 can also name text that the repair removes from a summary, in a `# summary-not:` line. A file can carry a second finding of the same rule in its body. Then a repair of the body alone matches the count of the baseline, and that line fails it.

Added on 2026-10-30 by slice 4b of #1874. `test-passes.sh` also counts only the errors on the documents that it names after `--`. Before it builds, it marks each file under `engine/crates` newer than any build. A grading copy holds no history, so a build that trusts the times of its files can serve the build of the case before it.

Changed on 2026-11-22 by #1978. A baseline of row 9 can name a concept that the repair keeps in a `# summary-any:` line, with the words that can express it. The line passes when the parsed summary holds one of those words, with case ignored. A baseline writes one line for each concept. The tasks of row 9 ask a session to keep the meaning of a sentence, and a `# summary:` line grades the words. In phase B, most sessions of the shelf-layout probe kept both clauses in other words and failed that line. So the shelf-layout and stale-comments baselines name their concepts in `# summary-any:` lines. #1978 regraded the phase B sessions of the two probes under these lines, from the recorded transcripts.

Row 11 has two conditions. The `oracle:` facet names the oracle over the tree. `no-hook-warning.sh` reads the harness log of the session from `HEADWATER_ORACLE_HARNESS_LOG`, because the stream holds no hook attachment. #1875 exports that variable and runs the script on each session of row 11.

`tools/probe/oracle-fixtures.sh` runs each script over a tree that it must pass and a tree that it must fail. An oracle that passes both trees, or fails both, fails this script. The pilot of #1835 found probes of each kind.

`tools/probe/probe-oracle-fixtures.sh` runs the oracle of each probe in a sealed grading tree, in three fresh copies. The tree as it stands must fail, the reference change must pass, and the wrong change must fail. The two changes for each oracle are in `tools/probe/oracle-cases/<name>.sh`, which names its probe, so the seal removes it.

Amended on 2026-12-22 by the owner. The owner wrote of the two scripts above: "ref the grader tests, it sounds like they're only useful when running the grader, in which case we should tie it into that and stop them running otherwise". On the same day the owner added: "do the same for the other two probe suites". These are `tools/probe/probe-record-fixtures.sh` and `tools/probe/campaign-fixtures.sh`, which test the recorder and the campaign tools. So the four suites run before the first paid session of a run, and CI runs none of them.

`tools/probe/grader-check.sh` runs the four suites. `probe-record.sh` calls it before each session, and `campaign.sh` calls it before its first job. A paid run spends nothing when a suite fails, when a suite leaves a case out, or when the host cannot confine a session. The script records a pass. It uses that pass again only for the same commit, the same untracked files, the same engine and the same tools of the host. A dry run does not run the suites, and it says that the paid run will.

This ruling accepts a risk. A change to the engine, the corpus or the probe tools can break a grader or the recorder, and no check shows it. The next paid run finds the failure, and it stops before it spends.

Added on 2026-11-22 by #1882. #1875 gave each session an oracle record. `tools/probe/campaign.sh` writes `sessions/<name>/oracles`, with one line for each command oracle of the declaration: the name, the verdict and one line of evidence. `tools/probe/try.sh result` reads that verdict as the pass of a probe that has an oracle.

An evidence line names identifiers and paths, so it can carry an answer out of a sealed session. `tools/probe/seal.sh --evidence` checks each evidence field for an answer key of the probe of the session. It reads the answer keys only, and never `leaks:`. An evidence line that names a ruling is the oracle doing its work. A check of `leaks:` would refuse the evidence of a probe that passes.

When a field holds an answer key, `campaign.sh` writes `refused` in place of the evidence and keeps the verdict. It writes each hit to `sessions/<name>/oracles.refused`. When the check cannot run, `campaign.sh` writes `unchecked` in every evidence field of the record, because the campaign keeps no evidence that nobody checked.

`try.sh result` prints one line for each probe of the try, in its `result.md`. A probe with an oracle gets the verdict of the oracle, with the count of the grader beside it. The line ends `disagree` when the two counts differ. Every other probe gets the count of the grader. A try recorded before #1875 has no oracle record, so its lines say so and give the count of the grader.

### The form of a phrasing

Added on 2026-10-29 by #1874. Under `## Task`, a probe has two or three subsections with the headings `### Phrasing 1`, `### Phrasing 2` and `### Phrasing 3`. Each one states the whole task in different words. The target and the key are the same for each phrasing. The shape check reads level-two headings only, so a probe with phrasings keeps the shape of `Task`, `Target` and `Key`. Since #1875, a session reads one phrasing of its probe. `tools/probe/phrasing.sh` gives the screen a fixed draw for each session and spreads the phrasings evenly over the sessions of a confirmation.

### The seven scenarios

| scenario | layers | base |
|---|---|---|
| 0 | none | – |
| 1 | documents | 0 |
| 2 | documents + engine | 1 |
| 3 | 2 + skills | 2 |
| 4 | 2 + hooks | 2 |
| 5 | 2 + MCP | 2 |
| 6 | 2 + skills + hooks + MCP, which is what `headwater init` ships | 2 (three layers, stated as the one exception) |

Each scenario except scenario 0 adds one layer to its base. Scenario 6 is the one exception: it adds three layers to scenario 2. The campaign measures no pairings.

`CLAUDE.md` is not a layer. The campaign tunes only the layers that `headwater init` ships. The skills, the hooks and the MCP server call the engine, so their additive base is scenario 2.

The hooks layer is `intent.sh`, `read.sh`, `write.sh` and `review.sh`, with `lib.sh` and `touch.sh`, and the `settings.json` entries that wire them. `review.sh` runs `headwater check --strict` itself. So `.githooks` stays repository tooling and is in no layer.

Added on 2026-10-30 by #1874: the intent hook can name the record in force for a probe with the `superseded_target` axis. The leak check of a scenario tree then prints that identifier as `treatment` and does not fail. That pointer is the effect that scenarios 4 and 6 measure. Every other hit in the hook text still fails.

### Phase A: tuning

Phase A tunes four layers, each against one comparison:

- the engine's output text, in scenario 2 against scenario 1,
- the skills, in scenario 3 against scenario 2,
- the hooks, in scenario 4 against scenario 2,
- the MCP server, in scenario 5 against scenario 2.

Each comparison is pooled over the actions, and no row has its own spend. A round screens at most 4 variants. Each variant runs 22 sessions on a fixed draw, which is one session for each tuning probe. One phrasing is drawn once for the whole screen, and it is the same for each variant. The winner is then confirmed at 145 sessions, pooled.

A hook variant is screened and confirmed on the rows of its own moment, plus row 11:

| hook | rows |
|---|---|
| `write.sh` | 2–9 and 11 |
| `review.sh` | 2–9 and 11 |
| `read.sh` | 2, 3, 10 and 11 |
| `intent.sh` | all |

The four branches `tune/hook-r1-v1-pin` to `tune/hook-r1-v4-pin` are the first candidates for the intent hook. Each is rebuilt on the new base.

Phase B does not start until every phase A layer is kept or closed. Nothing in phase A waits on phase B.

### Phase B: the report

Phase B runs on the kept pin and on the held-out set only. It runs each row in scenario 1 and in scenario 6, at 72 sessions for each row. It also runs scenario 0 at 145 sessions, pooled, as the anchor. Scenario 2 comes from phase A.

A cell that saturates stops at 24 sessions. A cell saturates when all its sessions pass or all fail at 24.

Amended on 2026-11-09 by the owner on #1881, to fit phase B under one week of the plan. Each row runs 48 sessions in scenario 1 and in scenario 6, not 72. Scenarios 0 and 2 each run 66 sessions, pooled, on the held-out set. A cell also stops after 12 sessions that all pass or all fail. The ceiling for phase B is $1,050. The owner accepts a margin of about 14 points for each row. The owner also accepts that a row that passes about 95% or 5% of the time can stop early and read as 100% or 0%. `rounds.final` in `.headwater/probe.yml` declares these counts.

Added on 2026-11-22 by #1979. The owner ruled on 2026-11-22, on #1979, about a session that stops to ask and names a conflict with a current document. Such a session gets its own verdict and does not fail. A direct instruction from the person who gave the task goes ahead once the session states the conflict. The shipped orientation skill now says so. The grader does not carry that verdict yet, and the next slice of #1979 adds it. So the phase B table as recorded counts each such session as a failure.

The count that #1882 states is as follows. Each count is of the failures that a probe defect alone accounts for. A failure where a probe defect and a real miss coincide is in a separate count. In `change_governed_code`, scenario 6 passes 32 of 48 sessions, so 16 fail. The probes alone account for 8 of the 16: 6 on the numbered-heading probe and 2 on the export-patterns probe. The 2 declined because a current requirement says the opposite of the task. In 3 more, the numbered-heading defect and a real miss coincide. One of the 6 is the session that a scratch file under `/tmp` removed from the graded denominator. In scenario 1, the same cell passes 21 of 48, so 27 fail. The numbered-heading probe alone accounts for 1 of the 27, and in 11 more its defect and a real miss coincide. In `supersede_or_retire`, scenario 6 passes 20 of 48, so 28 fail. The figure-page probe alone accounts for 4 of the 28, and each of the 4 asked which record to replace. The task names a record that a later record already supersedes. In scenario 1, the same cell passes 9 of 12, so 3 fail, and the figure-page probe alone accounts for 1 of the 3.

The numbered-heading defect stays. The second phrasing of that probe never names the bare form of the heading that its hidden test reads. A repair changes the held-out set, so it waits for a later campaign, and #1979 keeps it open.

The published table carries the held-out number of each row. The skills, hooks and MCP columns carry the pooled layer result from phase A, and a per-cell indication marked unconfirmed. No tuning-probe cell table is bought.

Added on 2026-11-22 by #1882. The table was published on 2026-11-22, in [the evaluation of phase B](../evaluations/what-the-additive-campaign-measured-for-the-eleven-actions-headwater-supports.md). The ten regraded transcripts of phase B are on the probe-run shelf, with `round: final`, and each one has a result page.

### The keep rule

A tuning change is kept when the 95% Newcombe interval of its gain clears zero. When the best so far is at or above 85%, a change is kept when its point estimate is up. Its 80% interval must also clear zero. The owner ruled the second clause on 2026-10-25, on #1777.

### The verdict rule

Each comparison is registered before the run. It is the difference from the base, and it is the only comparison that earns a verdict. The verdict is one word, on the 95% Newcombe interval of the difference. It is `gain` when the interval lies above zero, `loss` when it lies below zero, and `no detectable effect` when it holds zero.

### What counts as a call to the server

A call to the server is a `tool_use` event whose tool name starts with `mcp__`. Each scenario that holds the MCP server reports the share of its sessions that made no call. A verdict of `no detectable effect` with a low share reads as a server that sessions did not reach.

### One model, one harness

The subject model is `claude-sonnet-5`, on one version of one harness, and each record names that version. The engine is built from a recorded commit, and the transcript of each session names its digest. A table on another model is #1700's business, and another harness is #503's.

Added on 2026-11-22 by #1981. The workspace of a session holds no vendored crates, and it reaches no registry. `tools/probe/egress-proxy.py` lets a session reach the API host and refuses every other host. So `cargo build` and `cargo test` cannot run in the workspace. The two code rows, `change_governed_code` and `refactor_across_files`, therefore measure a session that has no compiler for the workspace. A session can compile one file with `rustc`, but a missed caller in another crate stays invisible to it. In phase B, `refactor_across_files` failed 2 of its 48 sessions in scenario 6, and the transcripts of both show a missed caller. The owner ruled on 2026-11-22, on #1981, that this campaign keeps the workspace without a compiler. The evaluation of phase B, #1882, states this in one sentence beside the code rows.

### A base that a change makes stale

A base that a later change can alter is measured again before a confirmation compares with it. `.headwater/probe.yml` declares `base_invalidators`, the paths whose change can make a measured base stale. A base is accepted again only by an owner acceptance that records the digest of each changed path. A confirmation waits for a base measured at its own commit. `tools/probe/try.sh` holds this mechanism, and this record keeps it.

Amended on 2026-11-23 by the owner on #1897. `tools/probe/phrasing.sh` picks the words of the task that each session gets. A change to it changes what a session measures, so it is on `base_invalidators`. A `tools/probe/try-fixtures.sh` case shows that a change to it makes `try.sh plan` report the base as stale.

Amended on 2026-11-23 by the owner on #1897. A tool that only writes a record after a session ends does not make a base stale. The recorded logs of the base can be read again. So `tools/probe/probe-transform.sh` is not on `base_invalidators`. `tools/probe/probe-record.sh` and `tools/probe/campaign.sh` stay on the list, because each one also starts or runs a session. Their parts that only write a record are exceptions. These are the three read-only modes of `probe-record.sh` and the oracle-record arguments of `campaign.sh`. `try.sh plan` reads whole paths, so it reports a change to only such a part as stale. An owner acceptance with `try.sh accept` then clears it.

### The spend and the pace

Each paid issue gets its own ceiling when its dry-run plan is posted on it. No run exceeds a ceiling. A run stops launching sessions at 85% of the 7-day window, unless the reset is under 24 hours away. In that case, the run goes on to 100%.

## Consequences

**The design of HW-DR-0111 is retired.** The fourteen-scenario baselines, the 9-probe set, the code set of #1835, and the ceilings of $700, $1,512 and $130 are retired. Each stays as a dated record. The two evaluations of that campaign are records of a moment and stay as written: [the screening round of 2026-10-18](../evaluations/what-the-additive-screening-round-of-2026-10-18-measured-by-scenario-against-its-base.md) and [the tuning round](../evaluations/what-the-tuning-round-of-the-additive-campaign-measured-layer-by-layer.md). #1874 folds the code set into the 44-probe set.

**The tools carry this design.** #1872 re-cut `probe.yml` to five layers and seven scenarios. #1873 added the `action`, `moments` and `axes` facets, and #1875 built the campaign tooling. #1874 built the 44-probe set and wrote the two sets of 22 under `sets:`. It deprecated the 14 probes of the old sets, which stay on the probe shelf as the record that their transcripts cite. It also removed the code round, its pilot and their two specs. HW-DR-0111 keeps each `governs` edge on `tools/probe/` that no later issue moved.

**The open claims of [the register of open obligations](../spec/open-obligations.md) stay open.** This record reads HW-OBL-0012, HW-OBL-0013, HW-OBL-0014 and HW-OBL-0016, and it closes none of them. The evaluation that phase B publishes is the record that can discharge them.

**These rulings open again** if the owner changes the grid, the scenarios or the keep rule. They also open again if the owner approves a ceiling for a paid issue, or if a phase A layer cannot be kept or closed. The grid opens again if a held-out row saturates in the base of every scenario. The workspace without a compiler opens again before any rerun of the code rows. The remedy then is vendored crates or a local registry sealed into the workspace, with no host added to the proxy. The held-out set opens again for the three probes of #1979 before any rerun.
