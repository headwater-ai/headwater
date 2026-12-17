---
id: HW-DR-0170
status: current
status_since: 2026-12-15
summary: "The engine names the address and the digest of the last released `headwater/standard`. `check`, `init`, `vendor` and `resolve` print the steps left in one order: `init`, `vendor --expect`, one namespace line, `resolve`. `vendor` writes the installed version over `0.0.0`, and `init` never writes a digest."
last_verified: 2026-12-15
title: "The engine names the last released standard package and its digest, and its setup advice is one order"
provenance:
  warrant: asserted
  agency: agent
  drafted_by: claude-opus-5-5
  activity: measure+draft
  evidence_basis: evidenced
relations:
  governs:
    - engine/crates/resolve/src/first_run.rs
    - engine/crates/cli/src/setup.rs
  traces_to:
    - HW-IFACE-headwater-init
    - HW-IFACE-headwater-taxonomy
    - HW-DR-0022
    - HW-DR-0075
    - HW-DR-0135
    - HW-REQ-0001
    - HW-OBL-0115
---

# The engine names the last released standard package and its digest, and its setup advice is one order

## Context

[#2391](https://github.com/headwater-ai/headwater/issues/2391) is an adopter on a new tree who did what each message said, and came back to the start. The adjudication of the issue repeated it on 2026-12-14 with engine 0.9.0:

- `check` named `init`, then `resolve`.
- `init` wrote `version: 0.0.0` and named two routes, and it named no package.
- `resolve` failed with "cannot read .headwater/packages" and an operating system error.
- `check` then named `resolve` again.

No message gave the address or the digest of a package. So no text in the loop led out of it. With no network, the fetch printed `Connection refused` and no other route.

[HW-DR-0022](0022-q22-the-integrity-posture-of-a-published-package.md) requires that a pin comes from the reader and not from the artifact. "A digest that the engine copied out of the thing it had just received would be a pin against itself." [HW-DR-0075](0075-the-vendor-verb-may-take-a-location-and-the-fetch-lives-only-in-a-crate-the-checking-loop-never-links.md) keeps the network in one crate.

## Decision

**The order is `init`, then `vendor`, then one edit, then `resolve`.** Every verb that gives setup advice prints the steps that are left for the tree, from one function. That function reads four facts off the tree. Is `.headwater/` there? Does the declaration read? Is the package installed? Does the overlay state a top-level `namespace`? On a tree with no `.headwater/`, `check` prints four steps:

1. `headwater init`
2. `headwater taxonomy vendor <the address> --expect <the digest>`
3. In `.headwater/overlay.yml`, add the line `namespace: ACME` above `add:`.
4. `headwater taxonomy resolve`

A line after the steps is for a reader with no network. It says to get the zip another way, unpack it outside the repository, and give `vendor` the directory.

**The engine names the last released `headwater/standard`.** The version, the address of its zip and its digest are constants in `engine/crates/resolve/src/first_run.rs`. They are text. A verb that prints them opens no socket, so HW-DR-0075 and HW-REQ-0001 hold. For another package, the steps print `<location>` and `<digest>` and say that the publisher prints both.

**`vendor` writes the version.** Where the declaration names the package that `vendor` installed, and its version is the placeholder `0.0.0`, `vendor` writes the installed version over it. It touches no other version. The digest that the reader gave already fixes the version, so this asks for no new trust.

**`init` never writes a digest.** Where a package is already installed, `init` says that nothing is pinned. It prints the `digest:` line from the release record of the package. The reader compares that value with the digest that the publisher printed.

**A release of the taxonomy moves the constants.** The file is in `standard_pin_files` in `tools/repo/readme-fixtures.sh`, beside the tutorial. So CI is red when the version is two releases behind the newest taxonomy tag. One release behind is the window between the tag and the pull request that moves the pins (#2431). A unit test holds the address and the digest equal to the `vendor` line of the tutorial. A released engine keeps the package of its day. That asset stays published, and its engine range admits that engine.

**Refused alternatives.**

- **`vendor` first, then `init` copies the digest.** `init` then has only the installed release record to copy a digest from, and a package copied by hand carries that file too. The digest would be a pin against the artifact, which HW-DR-0022 refuses.
- **`init` downloads the package itself.** It would amend HW-DR-0022, HW-DR-0075 and HW-REQ-0001, and the contract of `init` says that it fetches no package. The adjudication put this question to the owner, with "no" as the recommended answer, and nothing in this decision waits on it.
- **`init --namespace <PREFIX>`.** It would remove the last edit. No Done-when of #2391 asks for it, and [#2395](https://github.com/headwater-ai/headwater/issues/2395) can choose its own surface.

## Consequences

`engine/crates/cli/tests/first_run.rs` runs the steps that `check` prints on a tree with one page, in the printed order, and then `check --strict`. A second case follows the next step that each verb prints, from `init` on, and requires that no step comes back. Each replaces only the address and the digest, with an artifact that it serves on 127.0.0.1.

A digest that the engine prints is as strong as the install of the engine, and no stronger. [HW-OBL-0115](../obligations/0115-a-pinned-digest-authenticates-the-pin-and-never-the-publisher.md) stays open.

The release of a taxonomy has one more file to move, and step 5 of [the release how-to](../process/how-to/cut-a-release.md) names it.
