---
id: HW-DR-0130
status: current
status_since: 2026-12-06
summary: "Every change to a published package takes a new version, and one version names one digest. The owner ruled it on 2026-09-29. `taxonomy.pin.diverged` and the divergence report of `vendor` show a breach, and neither `publish` nor `vendor` refuses one."
last_verified: 2026-12-06
title: "130 — Every change to a published package takes a new version, and one version names one digest"
provenance:
  warrant: accepted
  agency: agent
  drafted_by: claude-opus-5-5
  activity: draft
  accepted_by: j.baxter
  evidence_basis: evidenced
relations:
  constrains:
    - HW-DR-0022
  traces_to:
    - HW-SPEC-distribution-and-federation
---

# 130 — Every change to a published package takes a new version, and one version names one digest

## Context

A published package of document rules has a version and a digest. [HW-DR-0022](0022-q22-the-integrity-posture-of-a-published-package.md) rules that a consumer pins the digest, and that the digest checks a fetched artifact against that pin. It does not rule whether a publisher may republish different bytes under a version already published.

[Distribution and federation](../spec/distribution-and-federation.md#what-a-package-digest-proves-and-what-it-does-not) states the seam. A version number does not name an artifact, and only the digest does. Nothing refuses a second publication of different bytes under one version. `headwater taxonomy vendor` reports such a pair and exits 0. The `Divergence` comment in `engine/crates/resolve/src/package.rs` counted the last 14 changes to this repository's own `headwater-standard` package before the ruling below. 11 of them moved the digest and kept the version. [#1319](https://github.com/headwater-ai/headwater/issues/1319) asked the owner for the policy, and [#784](https://github.com/headwater-ai/headwater/issues/784) had left it open.

## Decision

**Every change to a published package takes a new version, and one version names one digest.** The owner ruled on 2026-09-29, in run 20260928-1109, and the ruling is a [comment on #1319](https://github.com/headwater-ai/headwater/issues/1319#issuecomment-5879774141):

> Every change bumps

The run recorded it in these words. Every change to a published package of document rules takes a new version. No republish keeps the same version with a new digest. A change to the documentation of a package is a change, so it takes a new version too.

**The pin-drift rule agrees with this policy.** `taxonomy.pin.diverged` (`engine/crates/check/src/pin.rs`, from [#1186](https://github.com/headwater-ai/headwater/issues/1186)) fails a vendored package whose bytes do not hash to its pin. A pin names one version and one digest. Under this policy, a digest that moves under the same version is a breach. The rule and the divergence report of `vendor` are where an adopter sees it. The rule fails a vendored copy that a person edited by hand. The report names a republish that arrives through `vendor`.

**What is not built.** This record states a policy for publishers, and the engine does not enforce it at publication.

- `headwater taxonomy publish` cannot refuse a reused version. It writes into an output directory that must be empty, so it never sees an earlier record.
- `headwater taxonomy vendor` still reports a divergence, installs the artifact and exits 0. Whether it refuses a version that names two digests is a separate product decision, and this ruling does not make it.

## Consequences

**This repository keeps the policy, with one exception.** From the ruling to 2026-12-06, 36 commits moved the digest in `.headwater/packages/headwater-standard/release.yml`. 35 of them moved the version too. The exception is `11c185a74` (2026-11-25, [#2086](https://github.com/headwater-ai/headwater/issues/2086)). It raised the engine floor of `headwater-standard` 4.27.0 and republished 4.27.0 with a new digest. That commit breaches this policy, and the policy did not stop it, because no check reads the version history of a package.

[Distribution and federation](../spec/distribution-and-federation.md#what-a-package-digest-proves-and-what-it-does-not) cites this record in its reopen condition.

**What reopens this record.** An adopter who reports two different artifacts of one version reopens the question of whether `vendor` refuses. A publisher who needs to republish under one version, for a reason that a new version cannot serve, reopens the policy.
