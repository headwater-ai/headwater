---
id: HW-DR-0157
status: current
status_since: 2026-12-14
summary: "A package version is read as SemVer 2.0.0 in full, with its precedence. A pre-release such as `5.10.1-acme.1` satisfies a range only when a comparator names a pre-release of the same three numbers. Cargo and npm share that rule."
last_verified: 2026-12-14
title: "A package version is read as SemVer 2.0.0, and a pre-release satisfies only a range that names one"
provenance:
  warrant: asserted
  agency: agent
  drafted_by: claude-opus-5-5
  activity: measure+draft
  evidence_basis: evidenced
relations:
  constrains:
    - HW-DR-0130
  traces_to:
    - HW-SPEC-distribution-and-federation
---

# A package version is read as SemVer 2.0.0, and a pre-release satisfies only a range that names one

## Context

A hub publishes its own package over a release of `headwater/standard`. Its maintainer wants the version to show that release and the revision of the hub, such as `5.10.1-acme.1`. That text is a pre-release in [SemVer 2.0.0](https://semver.org/spec/v2.0.0.html).

Each verb that compares a version as text accepted it: `publish`, `vendor`, `resolve` and `check`. The range reader accepted one to three numbers and refused it. So a consumer could take the release, and `taxonomy diff --to 5.10.1-acme.1` then refused the same directory. `taxonomy migrate` refused each later release too. [#2371](https://github.com/headwater-ai/headwater/issues/2371) reports it and offers three answers: to support the form, to refuse it at publish, or to name another form.

SemVer states an order of versions and states no ranges. So an engine that reads the form must also choose what a range does with a pre-release.

## Decision

**A version is read as SemVer 2.0.0 in full.** The owner ruled on 2026-12-14, in a [comment on #2371](https://github.com/headwater-ai/headwater/issues/2371#issuecomment-7696132371):

> option (a), support SemVer 2.0.0 in full, with its precedence

A version of one to three plain numbers reads as it did before, and an absent number is zero. Every other version has three numbers with no leading zero, then a pre-release, build metadata or both. The order is the precedence that clause 11 of SemVer states. A pre-release sorts below its release, and `acme.10` sorts above `acme.2`.

**A pre-release satisfies a range when two conditions hold.** Every comparator holds by precedence, and at least one comparator carries a pre-release of the same three numbers. Cargo and npm share this rule, and no clause of SemVer requires it. [npm](https://github.com/npm/node-semver#prerelease-tags) compares "the same `[major, minor, patch]` tuple". [Cargo](https://doc.rust-lang.org/cargo/reference/specifying-dependencies.html#pre-releases) says that a requirement excludes a pre-release "unless specifically asked for".

The worked example is `5.10.1-acme.1`:

| range | `5.10.1-acme.1` | reason |
|---|---|---|
| `>=5.10 <6` | no | each comparator holds, and none names a pre-release of 5.10.1 |
| `>=5.10.1` | no | it sorts below 5.10.1 |
| `=5.10.1-acme.1` | yes | the comparator names it |
| `>=5.10.1-acme.1 <6` | yes | the first comparator names it |

The last range also takes `5.10.1-acme.2`, `5.10.1` and `5.11.0`. It does not take `5.11.0-acme.1`, because no comparator names a pre-release of 5.11.0.

**Precedence alone is refused as the range rule.** It lets `<6` take `6.0.0-acme.1`, which has the content of 6.0.0. A migration payload from `>=4 <5` would then run on a corpus that is already at 5.0.0.

**One version is the whole text, with its build metadata.** [HW-DR-0130](0130-every-change-to-a-published-package-takes-a-new-version-and-one-version-names-one-digest.md) rules that one version names one digest. `5.10.1+a` and `5.10.1+b` are two versions with two digests, and neither is the later one. A range does not read build metadata. When `--to` is one version with build metadata, the artifact must declare the same text, because the flag asserts which artifact the directory holds. A hub numbers its revisions with a pre-release or with a version line of its own, and never with `+`.

**A script that chooses an engine passes over each pre-release.** The install script and the two actions skip a tag that holds `-` or `+`, for a range that names it too. A person installs a pre-release of the engine by its tag.

## Consequences

**Each reader of a range holds one rule.** On the date of this record they were `release::satisfies`, `integrations/headwater-check/resolve-latest.py` and the `awk` function of `site/install.sh`. `engine/crates/resolve/tests/engine-ranges.tsv` is the case table for all of them. No row that stood before this record changed its answer. Since 2027-01-01 the agent plugin carries a fourth ([HW-DR-0209](0209-a-pin-of-the-engine-is-matched-with-the-names-in-one-folder-of-builds-and-is-never-a-path.md)).

**A refusal names this rule.** `--to`, `publish`, `migrate` and `diff` each say when a range passes over a pre-release, and each gives the range to write.

**A hub whose versions are pre-releases writes a narrow range for each upstream release.** A payload `from: ">=5.9.0-acme.1 <5.11.0"` takes the revisions of 5.9.0 and no revision of 5.10.1.

**A pre-release of the engine is outside a plain engine range.** `requires_engine: ">=0.9.0 <2"` does not take an engine at `0.11.0-rc.1`. No release of the engine is a pre-release today.

**Publish refuses a version that it cannot order.** `headwater taxonomy publish` reads the version of the package, or of the recipe with `--assembly`, in the two forms above. It refuses `banana` and `5.10.1-acme.01`, because no range can select them. [#2396](https://github.com/headwater-ai/headwater/issues/2396) built this refusal under the owner ruling of 2026-12-14, which chose a refusal and not a warning. Before #2396, publish read no form of the version, and a consumer met the refusal only at `--to`.

**What reopens this record.** A hub that must state one range over the pre-releases of several upstream releases reopens the range rule.
