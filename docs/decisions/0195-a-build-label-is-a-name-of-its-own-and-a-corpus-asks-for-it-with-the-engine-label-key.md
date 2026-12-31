---
id: HW-DR-0195
status: current
status_since: 2026-12-26
summary: "`HEADWATER_BUILD_LABEL` names one build of the engine, `headwater --build-label` prints it, and `engine_label` in `.headwater/taxonomy.yml` asks for it. The label never joins the version, and a `+` in the `engine:` range is refused."
last_verified: 2026-12-26
title: "A build label is a name of its own, and a corpus asks for it with the engine_label key"
provenance:
  warrant: asserted
  agency: agent
  drafted_by: claude-opus-5-6
  activity: measure+draft
  evidence_basis: evidenced
relations:
  traces_to:
    - HW-DR-0042
    - HW-DR-0060
    - HW-DR-0157
    - HW-DR-0189
  governs:
    - engine/crates/cli/src/engine_line.rs
    - engine/crates/cli/tests/build_label.rs
---

# A build label is a name of its own, and a corpus asks for it with the engine_label key

## Context

An organization can build the engine from its own source. Two such builds can carry one version and hold different fixes. [#2734](https://github.com/headwater-ai/headwater/issues/2734) reports that nothing tells them apart. `headwater --version` prints the version alone. The `engine:` line of `.headwater/taxonomy.yml` compares versions, so a gate passes on the wrong build.

A corpus could also believe that it named a build. Measured on engine 0.18.0, `engine: "=0.18.0+acme"` reported nothing and passed. SemVer gives the text after a `+` no part in an order, and [HW-DR-0157](0157-a-package-version-is-read-as-semver-2-0-0-and-a-pre-release-satisfies-only-a-range-that-names-one.md) takes that rule.

[HW-DR-0060](0060-the-engine-s-version-stays-one-number-and-a-build-s-exact-commit-is-a-separate-unwired-fact.md) keeps the version one number and keeps the commit of a build a separate fact, which no command prints. This record follows it.

## Decision

**The label is a third fact, beside the version and the commit.** No string joins two of the three. `headwater --version` still prints the version alone, and no command prints the commit.

**The variable `HEADWATER_BUILD_LABEL` of the build sets the label.** It is 1 to 64 characters, and each one is an ASCII letter, a digit, `-` or `.`. No such character needs a quote in a shell or in JSON. A value outside that grammar fails the build, and so does the empty string. A script whose variable expanded to nothing must not produce an engine with no label in silence.

**`headwater --build-label` prints the label.** An engine with no label writes nothing on standard output and one sentence on standard error. Both exit 0. An engine before this flag refuses it with exit 1, so a script tells the three apart. The flag takes one line of the first screen, and [HW-DR-0042](0042-q42-what-one-screen-means-for-the-first-help-screen.md) moves its ceiling by that line. A verb takes the same line and needs a contract of its own. A flag that the help does not show is not documented.

**The top-level key `engine_label` states the label that a corpus asks for.** The comparison is exact, with the case. An engine with another label or none is reported as an engine outside the range is, and `headwater check --strict` fails. The two facts go into one line of standard error. Each hook, the commit gate and the editor client forward the first line that holds the words `this corpus asks for engine`, and nothing after it. [HW-DR-0189](0189-the-consumer-declaration-states-where-the-engine-comes-from-and-a-hook-entry-reads-that-one-line-with-no-engine.md) made `engine_source` one top-level line for the same readers.

**A `+` in the `engine:` range is refused and not compared.** To compare it puts the label into the version, which HW-DR-0060 refuses. The refusal is for the `engine` key of a corpus. Since 2027-01-01 `taxonomy publish` refuses a `+` in the `requires_engine` range of a package for the same reason ([#2761](https://github.com/headwater-ai/headwater/issues/2761)). `taxonomy diff --to` takes a package version with a `+`, and HW-DR-0157 gives it a meaning there.

**A label is a name that a builder chose, and not a proof of the bytes.** Any person can build any source with any label. The checksum of the executable stays the job of the distributor.

**What opens this again.** A builder who needs a character outside the grammar opens the grammar. A corpus that must accept two labels at one time opens the comparison, because the key holds one label.

## Consequences

- An organization that builds the engine can hold its gate to one build.
- Every output of an engine with no label keeps its bytes, for a corpus that has no `engine_label` and no `+` in its range. The help and the shell completions are the exception, because they name the new flag.
- Engine 0.19.0 is the first release that reads the key. An engine before it ignores the key with no message, so the `engine` range of such a corpus begins at 0.19.
- The installers do not read the key. They install the public release for the range, and a strict check of that engine then fails.
- A package that was published before that refusal can still carry a `+` in its `requires_engine` range, and no comparison reads it. `resolve` and `vendor` read a range such as `=0.21.0+acme` as they read `=0.21.0`. A package has no key that asks for a label.
- The compiler tracks the variable, so a build with another label compiles again with no source edit. Do not add `cargo:rerun-if-env-changed` to `build.rs` for it. One such line stops the rerun on a changed file, and the commit fact then goes stale.
- The compile cache `sccache` 0.13.0 reads an empty variable and an unset one as the same input. On a host that uses it, a build with the empty string can therefore take a cached crate and succeed with no label. `headwater --build-label` after the build shows it. A label with characters in it does not have this problem.
- `engine/crates/cli/tests/build_label.rs` holds both builds. CI runs it once with no label and once with one.
