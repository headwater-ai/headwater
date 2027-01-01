---
id: HW-DR-0170
status: current
status_since: 2026-12-15
summary: "The engine names the address and the digest of the last released `headwater/standard`. `check`, `init`, `vendor` and `resolve` print the steps left in one order: `init`, `vendor`, one namespace line, `resolve`. A declared `taxonomy.location` makes the `vendor` step one command with no argument. `vendor` writes the installed version over `0.0.0`, and `init` never writes a digest."
last_verified: 2026-12-22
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

**The order is `init`, then `vendor`, then one edit, then `resolve`.** Every verb that gives setup advice prints the steps that are left for the tree, from one function. That function reads four facts off the tree. Is `.headwater/` there? Does the declaration read? Is the package installed? Does the declaration or its overlay state the corpus namespace, or does nothing wait for one? On a tree with no `.headwater/`, `check` prints four steps:

1. `headwater init`
2. `headwater taxonomy vendor <the address> --expect <the digest>`
3. In `.headwater/taxonomy.yml`, add the line `  namespace: ACME` below `corpus:`.
4. `headwater taxonomy resolve`

Step 3 edited the overlay until 2026-12-22. It edits the declaration now, because a corpus can have no overlay and every bound corpus has a declaration ([#2579](https://github.com/headwater-ai/headwater/issues/2579)). A tree whose overlay states the namespace gets no such step.

Since 2026-12-26, a tree where nothing waits for a corpus namespace gets no such step either ([#2789](https://github.com/headwater-ai/headwater/issues/2789)). There, the package is installed, every identifier scheme has a namespace of its own, and no shelf `path` or `layout` writes `{namespace}` or `{namespace_lower}`. The function reads this from the merged taxonomy and not from the overlay text. A bundle or a new package version can bring a scheme that the overlay does not name. Where one scheme is open, the step stays. It also stays where the package is not installed or its sources do not merge, because the schemes are then not known. A named overlay that does not read as a mapping is the exception. There, no step is printed, and `resolve` names the defect.

Since 2026-12-31, `vendor` adds one step that this function cannot know, the `digest:` line with the value that the reader gave with `--expect` ([#2820](https://github.com/headwater-ai/headwater/issues/2820)). It adds the step where it installed the declared package and the declared pin is another value. The function has only the installed record to read a digest from, and HW-DR-0022 refuses that source.

A line after the steps is for a reader with no network. It says to get the zip another way, unpack it outside the repository, and give `vendor` the directory.

**The engine names the last released `headwater/standard`.** The version, the address of its zip and its digest are constants in `engine/crates/resolve/src/first_run.rs`. They are text. A verb that prints them opens no socket, so HW-DR-0075 and HW-REQ-0001 hold. For another package, the steps print `<location>` and `<digest>` and say that the publisher prints both.

**A declaration that states its own location gets one command with no placeholder (2026-12-22, [#2577](https://github.com/headwater-ai/headwater/issues/2577)).** Where `.headwater/taxonomy.yml` states `taxonomy.location` and `taxonomy.digest`, the step is `headwater taxonomy vendor`, for `headwater/standard` too. The verb reads both values from the declaration. The step does not print the location, because a pull request can edit that value and a reader pastes the command into a shell. Where the declaration states a location and no digest, the step is `headwater taxonomy vendor --expect <digest>`. The pin stays the reader's to give ([HW-DR-0022](0022-q22-the-integrity-posture-of-a-published-package.md)). The paragraph above holds where the declaration states no location. Since 2027-01-01, it has one more limit ([#2598](https://github.com/headwater-ai/headwater/issues/2598)). The steps and the refusal for an absent package print the constants only where neither the declared version nor the declared digest names another release. Otherwise, both print `<location>` and `<digest>`.

**`vendor` writes the version.** Where the declaration names the package that `vendor` installed, and its version is the placeholder `0.0.0`, `vendor` writes the installed version over it. It touches no other version. The digest that the reader gave already fixes the version, so this asks for no new trust.

**`init` never writes a digest.** Where a package is already installed, `init` says that nothing is pinned. It prints the `digest:` line from the release record of the package. The reader compares that value with the digest that the publisher printed.

**The engine release that follows a taxonomy release moves the constants.** The taxonomy tag comes first, because the address and the digest exist only after it. The engine tag then goes on a commit whose constants name that release. The constants can lead the tutorial by one release, because the tutorial shows the output of a published engine. Until v0.16.1, one check held the constants and the tutorial to one version. So engine v0.16.0 named package 5.11.0 on the day that 5.12.0 was released. Group 8 of `tools/repo/readme-fixtures.sh` now holds the constants apart from the pages. The version is the newest taxonomy tag or the one before it (#2431), and it is not older than the version that the pages pin. The digest is the one that the tag of that version committed. A released engine keeps the package of its day. That asset stays published, and its engine range admits that engine.

**Refused alternatives.**

- **`vendor` first, then `init` copies the digest.** `init` then has only the installed release record to copy a digest from, and a package copied by hand carries that file too. The digest would be a pin against the artifact, which HW-DR-0022 refuses.
- **`init` downloads the package itself.** It would amend HW-DR-0022, HW-DR-0075 and HW-REQ-0001, and the contract of `init` says that it fetches no package. The adjudication put this question to the owner, with "no" as the recommended answer, and nothing in this decision waits on it.
- **`init --namespace <PREFIX>`.** It would remove the last edit. No Done-when of #2391 asks for it, and [#2395](https://github.com/headwater-ai/headwater/issues/2395) can choose its own surface.

## Consequences

`engine/crates/cli/tests/first_run.rs` runs the steps that `check` prints on a tree with one page, in the printed order, and then `check --strict`. A second case follows the next step that each verb prints, from `init` on, and requires that no step comes back. Each replaces only the address and the digest, with an artifact that it serves on 127.0.0.1.

A digest that the engine prints is as strong as the install of the engine, and no stronger. [HW-OBL-0115](../obligations/0115-a-pinned-digest-authenticates-the-pin-and-never-the-publisher.md) stays open.

An engine release has one more file to move, and [the release how-to](../process/how-to/cut-a-release.md) gives the order of the two tags.
