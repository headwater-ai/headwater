---
id: HW-DR-0130
status: current
status_since: 2026-12-06
summary: "Every change to a published package takes a new version, and one version names one digest. The owner ruled it on 2026-09-29. The owner ruled on 2026-12-07 that `vendor` refuses different bytes under an installed version. `publish` cannot refuse a reused version."
last_verified: 2026-12-22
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

[Distribution and federation](../spec/distribution-and-federation.md#what-a-package-digest-proves-and-what-it-does-not) states the seam. A version number does not name an artifact, and only the digest does. Before the first ruling below, nothing refused a second publication of different bytes under one version. `headwater taxonomy vendor` reported such a pair and exited 0. [#784](https://github.com/headwater-ai/headwater/issues/784) counted the last 14 changes to this repository's own `headwater-standard` package before that ruling. 11 of them moved the digest and kept the version. [#1319](https://github.com/headwater-ai/headwater/issues/1319) asked the owner for the policy, and [#784](https://github.com/headwater-ai/headwater/issues/784) had left it open.

## Decision

**Every change to a published package takes a new version, and one version names one digest.** The owner ruled on 2026-09-29, in run 20260928-1109, and the ruling is a [comment on #1319](https://github.com/headwater-ai/headwater/issues/1319#issuecomment-5879774141):

> Every change bumps

The run recorded it in these words. Every change to a published package of document rules takes a new version. No republish keeps the same version with a new digest. A change to the documentation of a package is a change, so it takes a new version too.

**The pin-drift rule agrees with this policy.** `taxonomy.pin.diverged` (`engine/crates/check/src/pin.rs`, from [#1186](https://github.com/headwater-ai/headwater/issues/1186)) fails a vendored package whose bytes do not hash to its pin. A pin names one version and one digest. Under this policy, a digest that moves under the same version is a breach. The rule and the refusal of `vendor` are where an adopter sees it. The rule fails a vendored copy that a person edited by hand. The refusal stops a republish that arrives through `vendor`.

**`vendor` refuses different bytes under an installed version (amended 2026-12-22, [#2306](https://github.com/headwater-ai/headwater/issues/2306)).** The first text of this record left that question open. The owner ruled on it on 2026-12-07:

> Refuse different bytes.

Where the installed record and the record that arrives state one version and two digests, the run exits 1 and installs nothing. It names both digests and both member counts, and it says that a change ships as a new version. The same bytes under the same version pass. The run compares the two records and not the files on disk. So an adopter can still vendor the pinned artifact again to repair a vendored file that a person edited by hand.

**What is not built.** This record states a policy for publishers, and the engine does not enforce it at publication. `headwater taxonomy publish` cannot refuse a reused version. It writes into an output directory that must be empty, so it never sees an earlier record. So two adopters who each install a different artifact of one version for the first time meet no refusal.

## Consequences

**This repository did not keep the policy in full, and `vendor` now holds it to the policy.** From the ruling to 2026-12-06, 36 commits moved the digest in `.headwater/packages/headwater-standard/release.yml`. 35 of them moved the version too. The other one is `11c185a74` (2026-11-25, [#2086](https://github.com/headwater-ai/headwater/issues/2086)). It raised the engine floor of `headwater-standard` 4.27.0 and republished 4.27.0 with a new digest. That commit breaches this policy, and the policy did not stop it, because no check reads the version history of a package. From 2026-12-07 to 2026-12-22, 9 more commits moved the digest, and 5 of them kept the version. 3 of those 5 are release commits that raised the engine floor of the package. So a floor raise at a release now takes a new package version too, and [Cut a release](../process/how-to/cut-a-release.md#the-taxonomy-release) gives the steps.

[Distribution and federation](../spec/distribution-and-federation.md#what-a-package-digest-proves-and-what-it-does-not) cites this record in its reopen condition.

**What reopens this record.** An adopter who must install different bytes under an installed version, for a reason that a new version cannot serve, reopens the refusal of `vendor`. A publisher who needs to republish under one version, for a reason that a new version cannot serve, reopens the policy.
