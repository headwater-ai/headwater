---
id: HW-OBL-0275
status: discharged
status_since: 2026-12-03
summary: "Three slices fixed each class of the 77 tests that failed on windows-2025, and no test of the engine carries a Windows ignore now."
last_verified: 2026-12-03
title: "Tests that fail on Windows are ignored by class, and each class names a path defect to fix"
waiting_on: build
provenance:
  warrant: asserted
  agency: agent
  drafted_by: claude-opus-5-5
  activity: measure+draft
  evidence_basis: evidenced
relations:
  traces_to:
    - .github/workflows/engine-windows.yml
    - HW-OBL-0061
---

# Tests that fail on Windows are ignored by class, and each class names a path defect to fix

## Context

`.github/workflows/engine-windows.yml` runs the engine's test suite on a hosted `windows-2025` runner, on each pull request that touches `engine/**` ([#1601](https://github.com/headwater-ai/headwater/issues/1601), slice 2a). The job is not a required check. Its first run on that slice, [run 46715417776](https://github.com/headwater-ai/headwater/actions/runs/46715417776), compiled every test target and ran 3,303 tests. 3,225 passed and 78 failed, and 16 that were already ignored did not run. [Run 46733575469](https://github.com/headwater-ai/headwater/actions/runs/46733575469) ran with the first 71 ignores, and it failed on six tests in `query/tests/mcp.rs` alone. Those six are marked after the change to that file merged ([#2205](https://github.com/headwater-ai/headwater/pull/2205)).

A test that cannot mean anything on Windows is compiled out with `#[cfg(unix)]`. Slice 2a compiled out six tests that way. Each used `std::os::unix`, a named pipe, a Unix mode bit, a Unix symlink, or a tab in a file name. A test that failed on Windows and meant something there carried an ignore. Its form was `#[cfg_attr(windows, ignore = "windows <class>: <what the run showed>")]`. This record was the list of those ignores. Each ignore was a defect, in the engine or in the test, and the class said which defect.

Count the ignores with `grep -rc 'ignore = "windows ' engine/crates` and add the counts. `rustfmt` writes each attribute on four lines, because the reason is longer than its width for one line. So a grep for the whole attribute on one line counts none of them.

## Obligation

An adopter on Windows got an engine that compiled and passed 3,225 of these tests. The failing tests showed that the engine spelled some paths the Windows way, and that some tests did the same. Each failing test carried an ignore of a class until a slice fixed that class. No test of the engine carries a Windows ignore now.

`engine/crates/cli/tests/platform_spelling.rs` holds the two spellings on every platform. Its CRLF case passed on Windows. Its separator case failed in run 1, on the five taxonomy sources that the read set named with `\`.

The `separator` class is fixed. The resolver wrote each name of a source, a manifest, a recipe and a template through `Path::display()`, which writes `\` on Windows. Now every such name goes through one helper, `slash` in `engine/crates/resolve/src/spelling.rs`, which writes `/` on every platform. Two messages of the CLI read a resolver name back and replace it, and they now match the `/` spelling too. Seven tests spelled a path with `\` themselves, and each of them now writes `/`. One probe case also named `/etc/hosts`, which is no file on Windows, so on Windows it writes its file beside the repository. The 31 tests of the class run on Windows with no ignore.

Two cases reach the drop order of `Fetched` in `engine/crates/fetch/src/lib.rs`: the unit test at the end of that file and `engine/crates/fetch/tests/loopback.rs`. Each drops a `Fetched` and requires its directory to be gone, and both passed on Windows. No case exercises `File::lock` on Windows against a second process.

The `canonical-prefix` class is fixed. `canonicalize` on Windows writes a verbatim path such as `\\?\C:\Users\runneradmin\x`. On a runner, `std::env::temp_dir()` writes the short name `C:\Users\RUNNER~1\x` for the same directory. A root given as `--root .` has neither spelling. `walk::within` asks whether a path leads out of the root through a symlink. It followed each link and compared the result with the canonical root. So under a root not spelled the canonical way, each path read as outside. That was the cause of 13 of the 28 ignores, in `explain`, `show` and the MCP path tools. The cause is not in `walk::relative`. The check now makes the part of the result that exists canonical before it compares. A new function, `walk::canonical`, makes a path canonical without the `\\?\` prefix where the plain spelling names the same file. The tests now use it for each path that they give to `git` or `sh`. Git cannot spawn a hook through a verbatim path, and `sh` reads its `?` as a pattern. The removed ignores also hid three defects that a user on Windows meets. Claude Code names a file `C:\a\b`, and git names the work tree `C:/a`. So no shipped hook found a file under the repository. A hook now writes `/` in a path that opens with a drive. The lock's two refusals and the path that `headwater change` prints used the Windows separator, and now they use `/`. Two rows were not this defect. In `printed.rs`, `env` on Windows is the MSYS2 program, which adds `TERM` to the environment, so the case ignores that one name on Windows. In `json.rs`, the cache line names its path with the Windows separator, so the case accepts that spelling too.

The last 19 ignores were a residue of seven classes, and slice 2b-3 fixed each one. Three were defects in the engine:

- **`fetch` and a colon.** On NTFS, a member named `ab:c.bin` writes the stream `c.bin` of the file `ab`. So the member unpacked to no file of its name. The unpack now refuses a member name that holds a `:`, on every platform.
- **`init --harness` and a path under a file.** Linux reads a path under a regular file as "not a directory". Windows reads it as "path not found", which Rust gives the kind of an absent file. So the step read `.agents/skills/…` under a file `.agents` as absent. It wrote `.claude/` first and then failed. The step now asks whether a leading part of the path is a file, and it refuses before it writes.
- **A killed publish and its marker.** A publish removes only a staging directory that holds its marker file. `remove_dir_all` removes entries in the order the directory lists them, and NTFS lists the marker first. So a publish killed while it cleared an old staging directory left the artifact there with no marker, and each later publish refused it. The clear now removes the marker last.

The other 16 were defects in the test:

- `json-escape` (4): the MCP cases now escape each `\` of a path in a JSON request.
- `oracle` (2): `sha256sum` escapes a name that holds a `\`. The case now names the file relative to the directory that holds it.
- `posix-shell` (3): the bash and `sh` cases write no path into the shell text. One case was not this class. It set `TMPDIR`, which Windows never reads, so it now sets `TMP` and `TEMP` too.
- `exe-suffix` (1): the case expects the binary name with the platform suffix.
- `crlf` (1): Python writes its standard output with CRLF on Windows. The differential is the words of the parser, so the case reads its line ends as LF. This is not the CRLF lock below.
- `file-name` (4): Windows refuses `?`, `*`, `"` and a newline in a file name. Three cases run their other names on Windows. The fourth case is about a `"` in a path, so it is compiled out with `#[cfg(unix)]`, and the reason is in the source.
- `undiagnosed` (1): the `diff` case expects no unmatched outside path where no tree stands. The read of the taxonomy directories splits each source name at `/`. Run 1 named the sources with `\`, so `docs` was not a taxonomy directory and read as a tree. That cause is inferred from the code and from run 1. Slice 2b-1 made those names `/`, and the case passes on Windows with no change to it.

The symlink case in `engine/crates/check/tests/outside_root.rs` now runs on Windows. It makes a file symlink and a directory symlink there, and the engine refuses both.

Two items stay owed, and neither is an ignore:

- **The Windows reading of a path that a reader types.** [HW-OBL-0061](0061-an-anchor-resolver-normalizes-and-nothing-states-how.md) owns it.
- **The `.headwater/** eol=lf` line on a Windows clone.** Git for Windows checks a file out with `core.autocrlf=true` by default. The owner ruled on 2026-12-03 on [#1601](https://github.com/headwater-ai/headwater/issues/1601) that the hash reads CRLF as LF and that `headwater init` writes `.headwater/** eol=lf`. The first half is done. `taxonomy.lock.stale` and the digest pin read each source and member in LF form. So the lock of such a clone is not stale ([#2224](https://github.com/headwater-ai/headwater/issues/2224), [#2277](https://github.com/headwater-ai/headwater/issues/2277)). The `init` line stays owed on [#2224](https://github.com/headwater-ai/headwater/issues/2224).

## Discharge

This record is discharged when no test of the engine carries a `windows` ignore. Slice 2b of [#1601](https://github.com/headwater-ai/headwater/issues/1601) fixed the defect behind each class and removed the ignores of that class. `grep -rc 'ignore = "windows ' engine/crates` now adds to 0, and the Windows job passed with no ignore on the commit that removed the last of them.
