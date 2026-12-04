---
id: HW-OBL-0276
status: current
status_since: 2026-12-04
summary: "By the owner's ruling on #2227, the census excludes every probe transcript and result, so `generate` regrades no transcript and writes no new result page."
last_verified: 2026-12-04
title: "The probe transcripts and results of this repository are outside its corpus, so nothing regrades a transcript or writes a new result here"
waiting_on: build
provenance:
  warrant: asserted
  agency: agent
  drafted_by: claude-opus-5-5
  activity: measure+draft
  evidence_basis: evidenced
relations:
  traces_to:
    - HW-OBL-0124
    - .headwater/taxonomy.yml
    - engine/crates/generate/src/probe_result.rs
---

# The probe transcripts and results of this repository are outside its corpus, so nothing regrades a transcript or writes a new result here

## Context

`docs/probe-runs/` holds the recorded sessions of every probe run of this repository. Each file was typed `probe_transcript`, so each verb that walked the corpus read, hashed and parsed it. No rule of this corpus reads what is in a transcript. An evaluation or an obligation cites one as evidence, and nothing else reads one.

The owner ruled on [#2227](https://github.com/headwater-ai/headwater/issues/2227) on 2026-12-04: "Add an exclusion for that probe output folder." The transcripts stay in the repository and leave the corpus. A second ruling on the same day excluded `docs/probe-results/` with them. `corpus.exclude` in `.headwater/taxonomy.yml` now names both folders, with a reason for each. The census lists an excluded file and never opens it.

Each `traces_to` edge that named a transcript by its `HW-RUN-` identifier now names the path of the file. A path to a file that has no kind binds as a `code_path` anchor, so each edge still resolves.

[HW-OBL-0124](0124-a-probe-result-is-printed-and-never-committed-so-nothing-regenerates-one.md) asked for a committed result that `generate --check` holds against its transcript. The `probe_result` projection discharged it. The emitter, `emit` in `engine/crates/generate/src/probe_result.rs`, reads its transcripts from the census, and it reads only a typed row. An excluded transcript is not a typed row.

## Obligation

Three things stopped in this repository when the two exclusions merged.

- **The result pages are frozen.** Each page under `docs/probe-results/` stays on disk as `generate` last wrote it. Its marker says that `headwater generate --check` holds it, and here that is false. The two shelf indexes, `docs/probe-runs/README.md` and `docs/probe-results/README.md`, are frozen in the same way.
- **Nothing regrades a transcript.** `generate --check` derives no result from a transcript of this repository, so it compares no page with its transcript. The `probe stale` section of `generate --check` reads no transcript, so it names no result. [The check layer](../spec/check-layer.md#the-correctness-roots) names the probe grader as a correctness root. Its standing test over this corpus stopped, and its fixture tests under `engine/crates/generate/tests/` still run.
- **A new transcript gets no result page.** A transcript recorded after the exclusion is a file in an excluded folder. `generate` writes no page for it, and a reader gets its grade only from `headwater probe grade`.

One reader still names the frozen pages as output. `population` in `engine/crates/census/src/derived.rs` reads the generated marker of each file and not the corpus exclusions. So it names each frozen page as an output of `generate`, which writes nothing there. `engine/crates/cli/tests/merge_provocation.rs` asks the census which members a declared exclusion holds, and it does not require those members to move.

This reopens, in this repository only, what HW-OBL-0124 discharged. HW-OBL-0124 stays discharged, because the projection still works for a corpus that types its transcripts.

`.headwater/overlay.yml` still declares the `probe_result` kind, the `probe_runs` and `probe_results` shelves, the `probe_result` projection and the site navigation that names those shelves. Each declaration has no input now. A strict check passes with them in place. They stay until a change that moves the overlay removes them or gives them an input again.

## Discharge

This record closes when one of these becomes true:

- The `probe_result` emitter, and the `probe stale` section of `generate`, read transcripts from a declared source outside the census. Then `generate --check` holds each result page against its transcript again, and a new transcript gets a page. The census stays cheap, because only `generate` reads that source.
- The owner reverses the ruling on #2227. Then the two entries leave `corpus.exclude`, each `traces_to` path goes back to its `HW-RUN-` identifier, and `generate` writes the result pages again.
- The owner rules that this repository keeps no result pages. Then a change removes the pages under `docs/probe-results/` and the dormant declarations of the overlay, and this record states that ruling.
