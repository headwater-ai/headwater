---
name: headwater-engine
description: Build the engine of this repository and run its verbs. Use before the first cargo or CLI command of a session, when a build fails on the toolchain, when a test suite has to be named, and whenever a verb has to run against a corpus that is not the current directory. It carries the invocation and the toolchain floor, and it sends every rule about the taxonomy and the corpus to the skill that owns it.
---

# Headwater engine

The engine is a cargo workspace under `engine/`, and the corpus it reads is the repository above it. Two directories, so every command below states which one it means.

[engine/README.md](../../../engine/README.md) is the reference for the design of each crate and for what its tests hold. This file is the shorter thing: what to type, and the five mistakes that cost a session more than they should.

[DEVELOPING.md](../../../DEVELOPING.md) at the repository root is the contributor loop in full, and it is where a human reads the same material: the toolchain floor, which suite to name, how a recorded fixture is re-recorded, the whole list of what CI runs, and the two build failures that cost an afternoon. It is the source for that list, and this file cites it rather than carrying a second copy.

## The invocation

    cargo build --release -p headwater-cli --manifest-path engine/Cargo.toml --locked
    engine/target/release/headwater check --root .

Build from the repository root with `--manifest-path`, or from `engine/` with neither flag. Both write the same binary. Pick one form and keep it for the session, because a relative path that was right in one directory is a missing file in the other.

**Every verb takes `--root`.** It names the corpus to read, and it is what makes the binary runnable from anywhere. A verb with no `--root` reads the current directory, which is the engine workspace whenever the last command was a build. Pass it, and no command in a session needs a `cd` in front of it.

**This is the invocation for the binary itself, and not the default loop.** A session that is writing or checking a change stays on `cargo check` and `cargo test` — see the fifth mistake below.

**A hook or the commit gate is not a reason to build `--release`.** Both accept the binary either profile writes, `release` or `dev-release`, and they run whichever of the two is newer, so a session that wants a checked commit in its own worktree builds the cheap one:

    cargo build --profile dev-release -p headwater-cli --manifest-path engine/Cargo.toml --locked

[DEVELOPING.md](../../../DEVELOPING.md) says what the shipped profile's link costs and why the newer binary answers.

## The toolchain floor

Rust 1.91 or later, declared by `[workspace.package]` in `engine/Cargo.toml`. Check the toolchain first when a clean checkout will not build; [DEVELOPING.md](../../../DEVELOPING.md) says which of the two refusal messages names the crate that raised the floor and which one names nothing and reads like a corrupt tree.

A machine that installed Rust from its distribution usually has neither rustfmt nor clippy. `engine/README.md` carries the container that supplies both and pins the floor at the same time. Run it before a change to the engine is proposed: the format check and the lint are both blocking in CI, and [DEVELOPING.md](../../../DEVELOPING.md) is where every gate that blocks is named. That container runs the floor, and CI runs the version in `tools/ci/rust-version`, so a clean floor run is not a clean CI run. `sh tools/engine/clippy.sh` runs CI's clippy command on CI's version, and its exit status is evidence about CI.

It is two `docker run` commands there and not one. The first installs the components as root, which is the only user `rustup` can write for in that image. The second passes `--user` and runs `cargo test`, because three tests require a process that a `0444` file can stop and root is not one. Run both and read each exit status on its own, and never join them with a pipe. Do not add `-D warnings` to the container half: the workspace denies `clippy::manual_assert_eq`, which clippy in the pinned image does not know, so the flag turns `unknown lint` into an error in every crate there. `tools/engine/engine-readme-fixtures.sh` refuses that flag in either command, and it also refuses an image tag below the highest `rust-version` in the resolved lock.

## Which test suite to name

The workspace, from `engine/`. CI runs it with no filter, so the workspace is the bar. Name one crate, or one test file inside one crate, to shorten a loop, and run the workspace again before proposing the change. A recorded fixture is re-recorded rather than edited by hand, and a taxonomy change moves recorded files that the change itself never named.

[DEVELOPING.md](../../../DEVELOPING.md) carries the three invocations, the environment variable that re-records, and which files move.

**Rebase onto `main` before you bless, and treat that as part of blessing rather than as a courtesy.** An artifact that keeps a count over the whole corpus merges without a conflict and states a number true of neither branch, so a branch blessed against a stale `main` can be green on its own tip and turn `main` red once it merges. [HW-DR-0049](../../../docs/decisions/0049-a-corpus-wide-fold-is-derived-and-never-stored.md) rules why, and `.gitattributes` names the artifacts that still carry a fold. No merge queue tests the merged tree before it lands ([HW-PD-0030](../../../docs/process/decisions/0030-merges-are-direct-squash-merges-of-a-head-whose-required-checks-passed-with-no-merge-queue.md)), and nothing enforces the rebase before a push, so this paragraph is what keeps `main` green.

## The five mistakes

**`cargo test` from the repository root.** There is no manifest there. The workspace is under `engine/`, and the error names a missing `Cargo.toml` rather than the directory you are in.

**`--no-cache` on every run.** The cache is a correctness root: [The check layer](../../../docs/spec/check-layer.md) requires that `headwater check` and `headwater check --no-cache` write the same bytes, and three test suites hold that equality. So the flag buys nothing during authoring. Reach for it when the question is whether the cache itself is wrong, and let CI carry it the rest of the time.

**Reading the corpus to answer a question about one document.** `headwater explain` prints the kind, the purpose, the summary, the warrant, the required facets and every edge in and out. That is the orientation, and [headwater-orient](../headwater-orient/SKILL.md) is the skill for it.

**A green run read as a green corpus.** `headwater check` exits 0 with findings on standard output, because the posture is advisory. `--strict` is the gate, and it is what `.githooks/pre-commit` runs. Read the findings.

**A `--release` build as a verification step.** `.github/workflows/ci.yml` already runs every gate on the push run of `main`. On a pull request it runs every gate but four fixture suites, and it skips the engine steps on a change to documents that no engine source names, and fourteen script suites on a change with no tools path. [DEVELOPING.md](../../../DEVELOPING.md) names each gate, the four suites that run after the merge, the two run sets, and what the release link costs. A debug `cargo check` and a `cargo test` prove the same fix in seconds. `cargo test` builds with the `test` profile, the debug profile at `opt-level = 1`, because the tests spawn the binary often enough that the optimization pays for its compile ([DEVELOPING.md](../../../DEVELOPING.md) says by how much). Push and read CI rather than reproducing it locally, except for clippy, which `sh tools/engine/clippy.sh` reproduces, and for one of those four suites when the change could move what it reads. Such a change to documents runs no engine test before its merge, so run the tests of a crate that reads the corpus when the change could move what they read. Reach for `--release`, or `--profile dev-release` for a faster link at a smaller optimization cost, only when the session needs the binary itself: to hand it to somebody, to run it once by hand against a real corpus, or to measure a performance claim, which debug and release answer differently by roughly an order of magnitude.

`engine/.cargo/config.toml` names four aliases for the invocations on this page that cargo has no shorthand for, so a session reaches for the cheap one by name instead of retyping the flags that make it cheap: `test-crate <crate>` (`test -p <crate>`), `test-timings` (`test --workspace --timings`, an HTML report under `target/cargo-timings/`), `release-cli` and `dev-release-cli` (the two builds in the paragraph above). Each is a rename of a flag combination already explained here, not a new behavior, so nothing depends on a session using them. There is no alias for plain `check`/`test`: cargo already ships `c` and `t` for those, and this workspace has no `default-members`, so `cargo c`/`cargo t` from `engine/` already cover the whole workspace.

## Optional: a faster linker and compile cache

`tools/engine/dev-fast-build-setup.sh` wires `mold` (linker) and `sccache` (compile cache) into `~/.cargo/config.toml` — the user's own, not `engine/.cargo/config.toml`, and never checked into a repo, because CI and a fresh clone have neither binary and must not start depending on them. It is idempotent, installs nothing itself (it names the two binaries and stops if either is missing, rather than writing a config that would break every cargo invocation on a rustc-wrapper it can't find), and `--remove` undoes exactly the block it wrote. On a host that also runs a self-hosted CI runner as the same OS user, that runner reads the same file, so check there before suspecting the repo if a runner build starts behaving differently.

Read what [DEVELOPING.md](../../../DEVELOPING.md) says about sccache before you run it.

## What this skill does not decide

A change to `.headwater/packages/`, `docs/taxonomies/` or `.headwater/overlay.yml` is a taxonomy change, and [headwater-taxonomy](../headwater-taxonomy/SKILL.md) carries it. A new rule is declared there and implemented in `engine/crates/check/`, and the bar for a new check is stated there rather than here: a fixture that the check fails, and an input on which the check and a plausible neighboring rule disagree.
