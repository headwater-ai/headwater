---
id: HW-OBL-0038
title: "A corpus that never runs `generate --check` has no test of a generated-file marker"
status: discharged
status_since: 2026-11-29
waiting_on: build
last_verified: 2026-11-29
summary: "The census excuses a marked file from every document check, and only `generate --check` tests that claim."
provenance:
  warrant: accepted
  agency: mixed
  drafted_by: claude-opus-5
  activity: draft+revise
  accepted_by: j.baxter
  evidence_basis: evidenced
relations:
  traces_to:
    - HW-SPEC-engine-architecture
---

# A corpus that never runs `generate --check` has no test of a generated-file marker

## Context

The census excuses a marked file from every document check, and [`generate --check`](../interfaces/headwater-generate.md#the-generated-file-marker) tests the claim. The two verbs are separate, so a corpus can run `headwater check` alone and never reach that test.

## Obligation

A person there adds one line to a document, and no run reports the document again. This repository runs both verbs in CI, so the gap belongs to the design rather than to this corpus.

## Discharge

A rule inside `headwater check` would close it. This record once said that the generator's dependency on the check layer stopped one. That stopped being true at [#1137](https://github.com/headwater-ai/headwater/issues/1137): the binary reads the projections and injects what it derives into the check run.

**`generated.marker.unclaimed` discharges this record ([#2155](https://github.com/headwater-ai/headwater/pull/2155), for [#1491](https://github.com/headwater-ai/headwater/issues/1491)).** The rule is corpus-scoped, and `headwater_check::generated_unclaimed` implements it. It reports each marked file at a path that no projection declaration of the taxonomy can write. Each such file gets one error at line 1, so a strict run fails. The message names the kind that the marker names. The remedy is to delete the file or to restore the declaration. `headwater_generate::unclaimed` derives the set from the declarations, the census and the shelves, and it renders nothing. That covers the two causes that [the generate contract](../interfaces/headwater-generate.md#the-generated-file-marker) names. One is a declaration that was removed or repointed. The other is a marker that a person wrote on an ordinary document. `engine/crates/cli/tests/generated_unclaimed.rs` holds each case. `headwater/standard` 5.2.0 binds the rule to `OB-COV-2` through the control `CT-COV-5`.

**One case stays with `generate --check`.** A marked file can sit at a path that a declaration names, while the declaration declines that path on this run. An example is the index of a shelf that holds no document. The rule does not report that file, because only the rendered plan can tell the two states apart. `generate --check` still reports it as orphaned.

**The rule does not build the plan, and the reason is a measurement.** On this repository on 2026-11-28, a warm `headwater check --strict` took about 0.5 s of CPU, and `headwater generate --check` took about 3.4 s. A rule that built the plan on every run would make a warm check about seven times slower. That breaks the targets that [the engine architecture](../spec/engine-architecture.md) states for a warm check and for a commit hook.

**Note of 2026-12-24.** The rule does not report a marked file that the `delivered` block of the consumer declaration states, where the package in `by` is installed. `headwater generate` tests each entry against the tree, names each file that it accepts, and refuses each entry that the tree does not bear out ([HW-DR-0191](../decisions/0191-a-consumer-states-each-generated-file-that-a-hub-delivered-and-generate-accepts-a-stated-file.md)). A marked file that no entry names is an error, so this record stays discharged.
