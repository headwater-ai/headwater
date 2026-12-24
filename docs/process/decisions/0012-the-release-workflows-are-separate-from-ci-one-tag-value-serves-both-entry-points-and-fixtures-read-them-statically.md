---
id: HW-PD-0012
status: current
status_since: 2026-09-27
summary: "Release workflows are files apart from ci.yml and read the tag from one output of a tag job. No pull request runs them, so fixtures read their text."
last_verified: 2026-12-23
title: "The release workflows are separate from CI, one tag value serves both entry points, and fixtures read them statically"
provenance:
  warrant: asserted
  agency: agent
  drafted_by: claude-opus-5.5
  activity: draft
  evidence_basis: reconstructed
  reconstructed_from: "comments of the three release workflows: `release.yml`, `release-taxonomy.yml` and `publish-crates.yml`"
relations:
  governs:
    - to: .github/workflows/release.yml
      verified_revision: sha256:85f8b3e1633295e4a237306636a19025d9c3be7671e8285a5efc92a9ccad7f85
    - to: .github/workflows/release-taxonomy.yml
      verified_revision: sha256:cc62f8db1425466922c618475983155ec51572a77c846a4634a730e18a804ae4
    - to: .github/workflows/publish-crates.yml
      verified_revision: sha256:7cd391c5765c05030db6ff23f9957c6f7b9bbca73a0c8a2c8faed3651a0cad52
---

# The release workflows are separate from CI, one tag value serves both entry points, and fixtures read them statically

## Context

Before this record, the reasons lived in comments of the three release workflows on 2026-09-27:

- `.github/workflows/release.yml`: the header (lines 3 to 35), the tag step (lines 83 to 85) and the build matrix (lines 98 to 102). Also the archive step (lines 178 to 182), the publish job (lines 330 to 340) and the step that attaches the archives (lines 396 to 399).
- `.github/workflows/release-taxonomy.yml`: the header (lines 15 to 19), the tag step (lines 69 to 70), and the archive step (lines 127 to 130).
- `.github/workflows/publish-crates.yml`: the header (lines 8 to 16), and the tag step (lines 87 to 90).

`ci.yml` runs on a push to a branch and on a pull request. Neither event starts a run for a tag. A tag trigger in `ci.yml` would run each corpus gate and each fixture suite again, on a commit that passed all of them on `main`.

## Decision

**Separate files.** Each release workflow is a file of its own and is not a job in `ci.yml`. The taxonomy release is also not a job in `release.yml`.

**Two entry points, one value.** A pushed tag starts each release workflow. `workflow_dispatch` also starts each one, with a required `tag` input that has no default. The one step of a `tag` job resolves the tag from the input, or from `github.ref_name` when there is no input. The job gives the tag as an output. Every later job reads that output, and no later step reads `github.ref_name`. So the two entry points cannot diverge.

**A dry run.** A hand run of `release.yml` with `publish: false` builds every archive, runs every smoke job, and creates no release. It is the only run that a change to `release.yml` gets before a tag. The run can use a branch and a tag that already exists. The job that creates the release asks for `contents: write` itself. The workflow default is `contents: read`, so a job added later must ask for the permission.

**Text that a fixture can read.** No pull request runs these files. So fixtures that run on every pull request read their text:

- Each asset name is written in full, on its matrix row and again as an operand of `gh release create`. Those operands use variable names that no other step assigns. No name is assembled from `matrix.target` or by shell concatenation. Group 7 of `tools/repo/readme-fixtures.sh` compares these names with the names in `README.md`.
- The step of `release.yml` that writes the release notes has a fixed name. `tools/repo/readme-fixtures.sh` finds the step by that name and runs it.
- `tools/repo/release-guide-fixtures.sh` reads the `on:` block of each workflow against [Cut a release](../how-to/cut-a-release.md). It also holds each workflow header against the records that govern the workflow.

## Consequences

A typo in a trigger, a missing permission, or an asset name that nobody offers a reader shows itself only at a tag. A fixture that reads the text is the exception. So the fixtures above are the only run these files get between two releases.

A hand run repairs a tag that has no release yet, with no new tag. It cannot repair a tag that has a release ([HW-PD-0009](0009-a-release-gets-all-its-assets-in-one-create-call-and-a-person-deletes-it-to-run-again.md)).

**Amended 2026-12-23: a hand run that publishes needs the release gate.** The `gate` job of `release.yml` refuses a tag whose commit does not have the two green runs that [HW-PD-0036](0036-a-release-is-cut-from-a-commit-whose-full-suite-is-green-on-main-and-a-gate-script-refuses-any-other.md) names. So a hand run repairs a tag only when its commit passes that gate. A hand run with `publish` set to `false` does not run the job.

The fixtures are red on a new name for a step that a fixture finds by name. They are also red on an asset name built from parts.
