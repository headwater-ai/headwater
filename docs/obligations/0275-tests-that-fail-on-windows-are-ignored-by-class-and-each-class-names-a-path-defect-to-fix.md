---
id: HW-OBL-0275
status: current
status_since: 2026-12-01
summary: "On windows-2025 the engine passed 3,225 of 3,303 tests. Each test that still fails there carries a classed ignore, and most of the classes left are a defect in the test."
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

A test that cannot mean anything on Windows is compiled out with `#[cfg(unix)]`. Six tests are compiled out that way. Each uses `std::os::unix`, a named pipe, a Unix mode bit, a Unix symlink, or a tab in a file name. A test that fails on Windows and means something there carries an ignore. Its form is `#[cfg_attr(windows, ignore = "windows <class>: <what the run showed>")]`. This record is the list of those ignores. Each ignore is a defect, in the engine or in the test, and the class says which defect.

Count the ignores with `grep -rc 'ignore = "windows ' engine/crates` and add the counts. `rustfmt` writes each attribute on four lines, because the reason is longer than its width for one line. So a grep for the whole attribute on one line counts none of them.

## Obligation

An adopter on Windows gets an engine that compiles and passes 3,225 of these tests. The failing tests show that the engine spells some paths the Windows way, and that some tests do the same. Until each class is fixed, an adopter on Windows can meet one of these defects. In the `fetch` unpack, a member name with a colon writes an NTFS stream.

| class | count | what fails | where the defect is |
|---|---|---|---|
| `file-name` | 5 | The case writes a file name that Windows refuses: `?`, `*` or `"`. In `fetch`, a member named `ab:c.bin` writes an NTFS stream of the file `ab`, so the member unpacks to 0 bytes. | The test for four of them. The `fetch` case is an engine defect. The unpack refuses a drive and a root, and it does not refuse a colon that opens a stream. |
| `json-escape` | 4 | The case puts a Windows path into a JSON request and does not escape its `\`. So the request is not JSON, and the server sends no response. | The test. |
| `posix-shell` | 3 | The case hands a Windows path to `sh` or `bash`, or plants a shell script where Windows runs only a program. | The test. |
| `undiagnosed` | 3 | The log names the symptom and not the cause. | Not known. Slice 2b reads each one on a Windows run. |
| `oracle` | 2 | The second implementation of the hash crate prefixes `\` to a digest, as `sha256sum` does for a file name that holds a `\`. | The test. |
| `crlf` | 1 | The export differential arrives with CRLF line ends. | Not known yet: the export, or the program that writes the differential. |
| `exe-suffix` | 1 | A refusal names `headwater.exe nosuch`, and the case expects `headwater nosuch`. | The test. |

The total is 19. Run 1 failed on 78 tests. The `separator` class held 31 of them, and slice 2b-1 fixed that class and removed its 31 ignores. The `canonical-prefix` class held 28 ignores, and slice 2b-2 fixed it and removed them (see below). One more test failed in run 1: the tab-path case in `engine/crates/vcs/src/lib.rs`. Windows refuses a tab in a file name, so that case is compiled out. Four of the 19 are in `engine/crates/query/tests/mcp.rs`, and they carry the `json-escape` class.

`engine/crates/cli/tests/platform_spelling.rs` holds the two spellings on every platform. Its CRLF case passed on Windows. Its separator case failed in run 1, on the five taxonomy sources that the read set named with `\`.

The `separator` class is fixed. The resolver wrote each name of a source, a manifest, a recipe and a template through `Path::display()`, which writes `\` on Windows. Now every such name goes through one helper, `slash` in `engine/crates/resolve/src/spelling.rs`, which writes `/` on every platform. Two messages of the CLI read a resolver name back and replace it, and they now match the `/` spelling too. Seven tests spelled a path with `\` themselves, and each of them now writes `/`. One probe case also named `/etc/hosts`, which is no file on Windows, so on Windows it writes its file beside the repository. The 31 tests of the class run on Windows with no ignore.

Two cases reach the drop order of `Fetched` in `engine/crates/fetch/src/lib.rs`: the unit test at the end of that file and `engine/crates/fetch/tests/loopback.rs`. Each drops a `Fetched` and requires its directory to be gone, and both passed on Windows. No case exercises `File::lock` on Windows against a second process.

The `canonical-prefix` class is fixed. `canonicalize` on Windows writes a verbatim path such as `\\?\C:\Users\runneradmin\x`. On a runner, `std::env::temp_dir()` writes the short name `C:\Users\RUNNER~1\x` for the same directory. A root given as `--root .` has neither spelling. `walk::within` asks whether a path leads out of the root through a symlink. It followed each link and compared the result with the canonical root. So under a root not spelled the canonical way, each path read as outside. That was the cause of 13 of the 28 ignores, in `explain`, `show` and the MCP path tools. The cause is not in `walk::relative`. The check now makes the part of the result that exists canonical before it compares. A new function, `walk::canonical`, makes a path canonical without the `\\?\` prefix where the plain spelling names the same file. The tests now use it for each path that they give to `git` or `sh`. Git cannot spawn a hook through a verbatim path, and `sh` reads its `?` as a pattern. The removed ignores also hid three defects that a user on Windows meets. Claude Code names a file `C:\a\b`, and git names the work tree `C:/a`. So no shipped hook found a file under the repository. A hook now writes `/` in a path that opens with a drive. The lock's two refusals and the path that `headwater change` prints used the Windows separator, and now they use `/`. Two rows were not this defect. In `printed.rs`, `env` on Windows is the MSYS2 program, which adds `TERM` to the environment, so the case ignores that one name on Windows. In `json.rs`, the cache line names its path with the Windows separator, so the case accepts that spelling too.

Three items are owed and are not ignores:

- **A Windows symlink case.** `engine/crates/check/tests/outside_root.rs` makes its symlinks with `std::os::unix::fs::symlink`, so its symlink case is compiled out on Windows. Windows has a file symlink and a directory symlink, and nothing tests that the engine refuses either one.
- **The Windows reading of a path that a reader types.** [HW-OBL-0061](0061-an-anchor-resolver-normalizes-and-nothing-states-how.md) states the POSIX reading, and its test runs on Unix only.
- **A lock on a Windows clone with CRLF line ends.** Git for Windows checks a file out with `core.autocrlf=true` by default, so the vendored package and the overlay arrive with CRLF. `taxonomy.lock.stale` in `engine/crates/check/src/lock_stale.rs` hashes the raw bytes of each source. So the lock of such a clone reads as stale until its line ends are LF again. The Windows job and the release smoke job both set `core.autocrlf=false`, so neither of them sees this. The remedy is a product choice. The hash can read every line end as LF, or `headwater init` can write a `.gitattributes` with `eol=lf` for `.headwater/`.

The tests, by class:

| class | file under `engine/crates/` | test | what run 1 showed |
|---|---|---|---|
| `file-name` | `census/tests/fixtures.rs` | `outside_a_git_repository_a_nested_file_under_a_glob_character_is_named` | Windows refuses `?` and `*` in a file name, so two of the three directories cannot be made |
| `file-name` | `cli/tests/agent_rules.rs` | `an_apply_to_whose_pattern_holds_a_quote_loads_to_the_declared_pattern` | Windows refuses a `"` in a file name, so the case cannot make its rule file |
| `file-name` | `cli/tests/merge_driver.rs` | `below_a_directory_with_a_special_name_the_git_step_probes_the_store_as_spelled` | Windows refuses a character of the special directory name |
| `file-name` | `cli/tests/wiring.rs` | `a_payload_this_verb_writes_loads_whatever_a_path_or_an_owner_holds` | Windows refuses a `"` in a file name, so the quotation mark case cannot copy its document |
| `file-name` | `fetch/src/lib.rs` | `a_member_that_names_a_root_or_a_drive_is_refused_and_not_written_inside` | a member named `ab:c.bin` writes a stream of `ab` on NTFS, so the two plain members unpack to 0 bytes |
| `json-escape` | `query/tests/mcp.rs` | `every_path_tool_describes_each_spelling_it_answers` | the absolute path goes into the request with each `\` unescaped, so the request takes no response |
| `json-escape` | `query/tests/mcp.rs` | `the_explain_tool_reads_an_absolute_path_under_a_relative_root` | the absolute path goes into the request with each `\` unescaped, so the request takes no response |
| `json-escape` | `query/tests/mcp.rs` | `the_explain_tool_reads_every_spelling_of_a_path_and_refuses_one_outside_the_repository` | the absolute path goes into the request with each `\` unescaped, so the request takes no response |
| `json-escape` | `query/tests/mcp.rs` | `the_related_and_governing_tools_read_every_spelling_of_a_path_as_explain_does` | the absolute path goes into the request with each `\` unescaped, so the request takes no response |
| `posix-shell` | `cli/tests/completions.rs` | `the_command_line_the_clause_states_loads_a_completion_into_a_bash` | bash sources the script by a Windows path, and reads its backslashes as escapes |
| `posix-shell` | `cli/tests/merge_driver.rs` | `a_probe_with_no_answer_exits_1_writes_no_store_line_and_says_so_again` | the planted probe is a shell script, which Windows does not run as a program |
| `posix-shell` | `cli/tests/width.rs` | `a_report_written_to_a_pipe_a_file_and_a_terminal_is_the_same_bytes` | `sh -c` gets the binary and the root as Windows paths, and the redirected run exits 1 |
| `undiagnosed` | `cli/tests/diff.rs` | `an_outside_root_path_where_no_tree_stands_is_not_a_movement` | the control run reports an outside path that matches no file where the case expects the skip |
| `undiagnosed` | `cli/tests/init_harness.rs` | `a_path_that_cannot_be_read_is_refused_and_not_read_as_absent` | a refused run wrote a file of the set, and the log names no cause |
| `undiagnosed` | `resolve/tests/killed_publish.rs` | `a_killed_publish_never_leaves_files_at_out` | a publish after the sweep is refused for a directory that no publish wrote |
| `oracle` | `hash/tests/oracle.rs` | `a_second_implementation_agrees_on_every_subject` | the second implementation prefixes a `\` to its digest, as `sha256sum` does for a name that holds a `\` |
| `oracle` | `hash/tests/oracle.rs` | `a_second_implementation_agrees_on_subjects_of_many_blocks` | the second implementation prefixes a `\` to its digest, as `sha256sum` does for a name that holds a `\` |
| `crlf` | `cli/tests/export.rs` | `stock_export_exposes_the_control_answer_and_the_filtered_tombstone` | the export differential arrives with CRLF line ends |
| `exe-suffix` | `cli/tests/printed.rs` | `a_setup_step_that_does_not_exit_0_stops_the_line_and_names_itself` | the refusal names `headwater.exe nosuch`, and the case expects `headwater nosuch` |

## Discharge

This record is discharged when no test of the engine carries a `windows` ignore. Slice 2b of [#1601](https://github.com/headwater-ai/headwater/issues/1601) fixes the engine defect behind each class and removes the ignores of that class. A test defect is fixed in the test, and its ignore goes in the same change. Each fix updates the table above. A class that turns out to be a property of Windows and not a defect moves to `#[cfg(unix)]`, with the reason in the source.
