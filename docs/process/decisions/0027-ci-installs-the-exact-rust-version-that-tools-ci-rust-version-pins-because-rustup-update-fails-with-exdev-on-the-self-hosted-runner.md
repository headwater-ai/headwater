---
id: HW-PD-0027
status: current
status_since: 2026-12-07
summary: "A CI job that judges a branch installs the one Rust version that `tools/ci/rust-version` names. So a new stable release cannot change the verdict on a branch that nobody touched. It installs that version by name, because `rustup update` fails with EXDEV in the container of the self-hosted runner."
last_verified: 2026-12-07
title: "CI installs the exact Rust version that tools/ci/rust-version pins, because rustup update fails with EXDEV on the self-hosted runner"
provenance:
  warrant: asserted
  agency: agent
  drafted_by: claude-opus-5-5
  activity: draft
  evidence_basis: evidenced
relations:
  governs:
    - tools/ci/toolchain.sh
    - tools/ci/rust-version
---

# CI installs the exact Rust version that tools/ci/rust-version pins, because rustup update fails with EXDEV on the self-hosted runner

## Context

The CI jobs of this repository run on a self-hosted runner. Each job starts in a fresh container, and the image of that container already carries a Rust toolchain in a read-only overlayfs layer.

On 2026-10-01, Rust 1.99.0 replaced the 1.98.1 that the image carried. `rustup update` then renamed the old component directories into `~/.rustup/tmp`. Overlayfs refuses to rename a directory from a lower layer, and the update failed with EXDEV ("Invalid cross-device link", os error 18). No job could build. PR [#1556](https://github.com/headwater-ai/headwater/pull/1556) (`4ed43ac7e`, 2026-10-01) added a fallback that installed stable again when the update failed.

The jobs also installed the current stable release on each run. A new stable release then changed the verdict on a branch that nobody had touched. Its clippy knew lints that the previous one did not. No host could reproduce that verdict, because no host ran the version that CI picked on that day. PR [#1655](https://github.com/headwater-ai/headwater/pull/1655) (`1b12d20c9`, 2026-10-03) pinned the version in `tools/ci/rust-version`.

[HW-OBL-0231](../obligations/0231-five-run-tooling-gaps-from-run-20261001-1107-filed-together.md) found, as its first bullet, that the EXDEV measurement was written only in the header of `tools/ci/toolchain.sh` and in a commit message. No document governed the script.

## Decision

**A CI job that judges a branch installs the one Rust version that `tools/ci/rust-version` names.** A change to the version is one reviewed edit to that file. The same pull request repairs what the new version reports. `tools/engine/clippy.sh` reads the same file, so a clippy run on a host is the clippy run of CI. That follows the rule of [HW-PD-0001](0001-orchestration-prose-has-one-owner-per-sentence.md) that one file owns the number.

**`tools/ci/toolchain.sh` installs that version by name with `rustup toolchain install`, and it never runs `rustup update`.** An install of a named version writes a new directory into the writable layer and renames nothing. So the EXDEV failure cannot occur. The script skips the install when the default toolchain already is the pinned version.

**The floor that the crates declare is a separate number.** `[workspace.package]` in `engine/Cargo.toml` states the oldest Rust that builds the engine, and `engine/README.md` owns it. The pin states the version that CI runs.

## Consequences

When the stable release of the runner image moves past the pin, each job downloads the pinned version into its fresh container. That cost ends when the pin moves, or when the image carries the pinned version. An install that fails for another reason, such as the network, makes the step red.

The jobs that check out the commit of the workflow run this script. Five steps check out a tag, an input ref or the head of a pull request, and that ref can be older than the script. Those steps carry their own inline install of the current stable release, and they build a release rather than judge a branch. No check holds those five copies against the script. The second bullet of HW-OBL-0231 records that gap, and this record does not discharge it.

**What reopens this record.** Two events reopen the choice of install method. One is a runner whose toolchain is in a writable layer. The other is a `rustup` that updates across overlayfs layers with no rename. A need to judge a branch on more than one Rust version reopens the single pin.
