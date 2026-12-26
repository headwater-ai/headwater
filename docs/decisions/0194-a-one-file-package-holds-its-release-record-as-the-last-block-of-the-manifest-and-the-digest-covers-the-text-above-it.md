---
id: HW-DR-0194
status: current
status_since: 2026-12-25
summary: "A package can be one `package.yml` that ends in a `release:` block. The digest covers the text above that block, and the reader refuses any other spelling of it."
last_verified: 2026-12-25
title: "A one-file package holds its release record as the last block of the manifest, and the digest covers the text above it"
provenance:
  warrant: asserted
  agency: agent
  drafted_by: claude-opus-5-6
  activity: draft
  evidence_basis: evidenced
relations:
  traces_to:
    - HW-SPEC-distribution-and-federation
  constrains:
    - HW-DR-0022
  governs:
    - engine/crates/resolve/src/one_file.rs
---

# A one-file package holds its release record as the last block of the manifest, and the digest covers the text above it

## Context

A repository that takes a shared package commits it under `.headwater/packages/`. A small package is four files there: the manifest, the taxonomy, the conformance rules and `release.yml`. The rules can already be a block of the manifest. An adopter asks for a package that is one file ([#2732](https://github.com/headwater-ai/headwater/issues/2732)).

The release record is what makes this hard. It holds the digest that a consumer pins, and that digest is over every file of the package. A digest cannot cover the bytes that state it. `release.yml` answers this by leaving itself out of the digest, and its header is then covered by nothing. In one file, the record is inside a file that the digest must cover.

## Decision

**The manifest selects the form for a plain publish, and no flag does.** `contents.taxonomy` names `package.yml`, with each `.` in the path left out, and the directory holds no `release.yml`. The taxonomy is then the top-level `taxonomy:` block of the manifest, as `contents.conformance: package.yml` makes the rules the `conformance:` block. The rule for `release.yml` applies to a directory that holds one, whatever its manifest says.

**The record is the top-level `release:` block, and it is the last block of the file.** A plain `headwater taxonomy publish` appends it to the text of the source. A publish of an assembly appends it to the manifest that it generates. It holds `format: 2`, the release digest, and the path and digest of each member. It does not repeat the package, the version or the engine range. A reader takes those from the manifest, so no header can disagree with them.

**The member digest of `package.yml` is over the text above the line `release:`.** Every other file is hashed whole, as in the form with a `release.yml`. The release digest is over the member list, by the function that a `release.yml` uses. Each digest reads a CRLF line ending as LF.

**The reader holds every byte of the block, because the digest does not.** It reads the values, renders the block again, and refuses the package when the two texts differ. So it refuses a comment, a space, a quotation mark or a key that somebody adds to the block, and a key that follows it. It refuses a release digest that is not the digest of the member list. A line ending of CRLF for LF is the one difference that it accepts. Each byte of the file is therefore held by the member digest or by the block that states it, and the pin holds both.

**A person can compute the digest without the engine.** For a package of one file with LF line endings:

```
sed '/^release:$/,$d' package.yml | sha256sum
printf 'package.yml\tsha256:%s\n' <the first result> | sha256sum
```

**A publish in this form states its engine floor.** An engine before 0.19.0 cannot read the form. So a plain publish refuses a source in this form when `requires_engine` is absent, or when it admits an engine before 0.19.0. An engine that can read the form under a lower version number asks for its own version. That is the state of a build from the main branch before the release.

**The lock lists `package.yml` as the source of the taxonomy, with a digest of the whole file.** A position in a message is then a line of the file that a person opens. The cost falls on a repository that maintains such a package in place, with no pin. An edit of a conformance rule there makes its lock stale, although no declaration moved.

**The recipe selects the form for a publish of an assembly, with `one_file: true`.** A recipe has no `contents` block that could name the manifest. The manifest of upstream has one, but the hub does not write that file. A flag on the command line would let two runs of one recipe write two artifacts. The values are `true` and `false`, and any other value is refused. With `false`, or with no such key, the artifact has a `taxonomy.yml` and a `release.yml`, also where the source is a one-file package. The key selects a layout and no declaration, so it does not touch what [HW-DR-0053](0053-a-package-manifest-declares-no-selection-a-recipe-declares-one-and-a-flattened-manifest-records-provenance.md) lets a recipe say. An engine before 0.19.0 refuses the recipe and names the key.

**The generated manifest takes the conformance rules too.** `contents.conformance` becomes `package.yml`. The `conformance:` block of the file that upstream names becomes a block of the manifest. No verb reads anything else of that file, so nothing else of it is carried. Its comments are not carried either, as in a flattened taxonomy. Doctrine and templates stay files, so a hub over `headwater/standard` publishes two files.

**A publish of an assembly raises the engine range.** The hub cannot edit the `requires_engine` of upstream. So where that range admits an engine that cannot read the form, the generated manifest states the range with ` >=<floor>` after it. Where upstream states no range, the manifest states `>=<floor>`. The floor is the one that a plain publish asks for. An engine must meet every comparator of a range, so the result admits no engine that upstream refuses.

Four alternatives were refused:

- **A placeholder for the digest, with a digest over the whole file.** The record then lists no digest that one file can be compared with, so no message can name what moved. An edit anywhere in an installed manifest also makes its record unreadable. `headwater taxonomy vendor` reads that record before it installs the pinned bytes again, so the repair stops.
- **A block outside the digest that nothing holds.** One byte of it then changes in silence. That is the seam that the header of `release.yml` has.
- **A digest over a canonical text of the values.** [HW-DR-0193](0193-an-adopter-writes-its-overlay-as-a-block-of-the-declaration-and-the-lock-holds-a-digest-of-the-block-alone.md) uses one for a block that an adopter writes. A package comes from somebody else. A person cannot compute that digest with a common tool, and a comment in the package could change unseen.
- **The record in a second file.** The request is for one file.

**What opens this again.** Until the release that carries this form, a change costs nothing. After that release, a change to what the digest covers takes a new `format` number, because published packages state the old one.

## Consequences

- A package with no doctrine, template, bundle or migration payload is one file in the repository that installs it. Each of those stays a file or a directory of its own.
- The bytes of a package that keeps `release.yml` do not move.
- An edit above the block leaves the record readable. So `headwater taxonomy vendor` over the pinned artifact repairs an installed manifest that a person edited there. An edit in the block makes the record unreadable, and a cut of the block removes it. In both cases, `vendor` refuses the installed directory by name. The adopter deletes that directory and runs `vendor` again.
- `headwater check` reports an edited block as `taxonomy.pin.diverged`, although the digest of the members is still the pin. `headwater conformance` reads no rule out of such a file. Where a pin is declared, a manifest that lost its block is the same refusal. So is one whose `contents.taxonomy` line somebody edited, because that line is what tells a reader to look for the block. A manifest that somebody edited in several places can lose every mark of the form. `headwater conformance` then reads it as a package with no release record, and it reports the pin as a gap. `headwater check` still refuses it.
- An engine before 0.19.0 refuses the form at `vendor` with the message that the artifact carries no `release.yml`. It does not name the floor, because it looks for the record first. Its `resolve` reads the manifest first, and it names the floor.
- An assembly with no `one_file: true` publishes a `release.yml` and a `taxonomy.yml`, whichever form its source has. The flattened manifest never carries the `taxonomy:` or the `release:` block of its source.
- A recipe with `one_file: true` refuses a source that declares a member at `release.yml`. An artifact with that file is read as one that has its record there.
- The digest still authenticates the pin and not the publisher ([HW-OBL-0115](../obligations/0115-a-pinned-digest-authenticates-the-pin-and-never-the-publisher.md)).
