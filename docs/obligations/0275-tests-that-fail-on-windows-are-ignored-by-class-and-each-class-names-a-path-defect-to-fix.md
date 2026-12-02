---
id: HW-OBL-0275
status: current
status_since: 2026-12-01
summary: "On windows-2025 the engine passed 3,225 of 3,303 tests. Each test that failed carries a classed ignore, and most classes are a path the engine spells the Windows way."
last_verified: 2026-12-01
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

An adopter on Windows gets an engine that compiles and passes 3,225 of these tests. The failing tests show that the engine spells some paths the Windows way, and that some tests do the same. Until each class is fixed, an adopter on Windows can see `\` in a path that the engine writes. The lock, a refusal and `check --format json` each show it. A path that the engine reads through `canonicalize` can also be read as outside the repository.

| class | count | what fails | where the defect is |
|---|---|---|---|
| `separator` | 31 | A relative path is written with `\` where the reader expects `/`. The lock's source names, a file name in a refusal, the read set of `check --format json`, and the file of a comment-link finding all carry it. | The engine, for at least 28 of them. Two are the test: `placeholder_unwritten.rs` and `role_reading.rs` spell a path with `\` themselves. The walk in `doc/tests/fixtures.rs` can be a third. |
| `canonical-prefix` | 28 | A verbatim path, `\\?\C:\...`, from `canonicalize` reaches a comparison, a message or a child process. `explain` and the MCP tool `governing_docs_for_path` then read a path under the root as outside the repository, and `git` and `sh` cannot use the path. | The engine for `explain`, `show`, the MCP path tools and the cache message. The test for the hooks paths and the environments it hands to `git` and `sh`. |
| `file-name` | 5 | The case writes a file name that Windows refuses: `?`, `*` or `"`. In `fetch`, a member named `ab:c.bin` writes an NTFS stream of the file `ab`, so the member unpacks to 0 bytes. | The test for four of them. The `fetch` case is an engine defect. The unpack refuses a drive and a root, and it does not refuse a colon that opens a stream. |
| `json-escape` | 4 | The case puts a Windows path into a JSON request and does not escape its `\`. So the request is not JSON, and the server sends no response. | The test. |
| `posix-shell` | 3 | The case hands a Windows path to `sh` or `bash`, or plants a shell script where Windows runs only a program. | The test. |
| `undiagnosed` | 3 | The log names the symptom and not the cause. | Not known. Slice 2b reads each one on a Windows run. |
| `oracle` | 2 | The second implementation of the hash crate prefixes `\` to a digest, as `sha256sum` does for a file name that holds a `\`. | The test. |
| `crlf` | 1 | The export differential arrives with CRLF line ends. | Not known yet: the export, or the program that writes the differential. |
| `exe-suffix` | 1 | A refusal names `headwater.exe nosuch`, and the case expects `headwater nosuch`. | The test. |

The total is 78. One more test failed in run 1: the tab-path case in `engine/crates/vcs/src/lib.rs`. Windows refuses a tab in a file name, so that case is compiled out. One of the 78 came after run 1: the `explain` case in `engine/crates/cli/tests/corpus_roots.rs`, which [#2211](https://github.com/headwater-ai/headwater/pull/2211) added. It reads `explain` as the three `classify.rs` cases do, so it carries their class, and no run has shown it fail. Six of the 78 are in `engine/crates/query/tests/mcp.rs`, and they carry the `json-escape` and `canonical-prefix` classes.

`engine/crates/cli/tests/platform_spelling.rs` holds the two spellings on every platform. Its CRLF case passed on Windows. Its separator case failed there, on the five taxonomy sources that the read set names with `\`. It is one of the `separator` rows below.

Two cases reach the drop order of `Fetched` in `engine/crates/fetch/src/lib.rs`: the unit test at the end of that file and `engine/crates/fetch/tests/loopback.rs`. Each drops a `Fetched` and requires its directory to be gone, and both passed on Windows. No case exercises `File::lock` on Windows against a second process.

Three items are owed and are not ignores:

- **A Windows symlink case.** `engine/crates/check/tests/outside_root.rs` makes its symlinks with `std::os::unix::fs::symlink`, so its symlink case is compiled out on Windows. Windows has a file symlink and a directory symlink, and nothing tests that the engine refuses either one.
- **The Windows reading of a path that a reader types.** [HW-OBL-0061](0061-an-anchor-resolver-normalizes-and-nothing-states-how.md) states the POSIX reading, and its test runs on Unix only.
- **`walk::relative`** in `engine/crates/census/src/walk.rs` joins components with `/` and refuses a prefix. When one side is canonical and the other is not, it gives no path on Windows. It is the first place to look for the `canonical-prefix` class.

The tests, by class:

| class | file under `engine/crates/` | test | what run 1 showed |
|---|---|---|---|
| `separator` | `check/src/fragment.rs` | `a_comment_fragment_that_differs_only_in_case_is_named` | the finding names `engine\crates\check\src\sample.rs`, not the `/` path |
| `separator` | `check/src/fragment.rs` | `the_filter_chain_names_what_it_holds_and_passes_what_it_does_not` | the findings name each code file with `\`, not the `/` path |
| `separator` | `check/src/lock_stale.rs` | `a_reordered_selection_is_not_a_stale_lock` | the lock's source names carry `\`, so a reordered selection reads as a stale lock |
| `separator` | `cli/tests/conformance_lock.rs` | `a_bundle_edited_under_the_lock_is_a_gap_that_names_the_bundle` | the gap names the moved source with `\`, not the `/` path |
| `separator` | `cli/tests/diff.rs` | `a_version_bump_alone_moves_no_dimension` | the caveat names the base file with `\`, not the `/` path |
| `separator` | `cli/tests/diff.rs` | `an_overlay_address_the_new_base_takes_is_the_addressability_dimension` | the report names the base file with `\`, not the `/` path |
| `separator` | `cli/tests/lock_stale.rs` | `the_mcp_check_tool_names_the_stale_lock_on_an_overlay_edited_after_start` | the stale-lock answer names its sources with `\` and does not name the verb that repairs it |
| `separator` | `cli/tests/placeholder_unwritten.rs` | `check_names_a_document_that_new_wrote_and_strict_still_passes` | the case spells the expected path `docs/decisions\0001-...`, which the engine writes with `/` |
| `separator` | `cli/tests/platform_spelling.rs` | `every_path_in_the_json_report_is_root_relative_and_slash_separated` | the read set names the 5 taxonomy sources with `\` |
| `separator` | `cli/tests/publish.rs` | `an_assembly_whose_projection_the_generator_refuses_does_not_publish` | the refusal names the recipe with `\`, not the `/` path |
| `separator` | `cli/tests/validate.rs` | `resolve_names_the_base_for_a_base_projection_the_generator_refuses` | the refusal names the base with `\`, not the `/` path |
| `separator` | `conformance/tests/readings.rs` | `a_root_that_does_not_resolve_is_a_gap_and_not_a_met` | the lock resolved on Windows names its sources with `\`, so the committed lock reads as stale |
| `separator` | `doc/tests/fixtures.rs` | `the_corpus_parses_except_where_this_records_otherwise` | the walk names each document with `\`, and the recorded exceptions use `/` |
| `separator` | `generate/tests/role_reading.rs` | `the_role_lookup_functions_are_the_declared_ones` | the case walks the source tree and spells each file with `\`, and the table uses `/` |
| `separator` | `lock/tests/fixtures.rs` | `every_order_of_a_selection_writes_one_lock_with_dependencies_first_and_the_rest_in_name_order` | the lock's source names carry `\`, so a reordered selection reads as a stale lock |
| `separator` | `lock/tests/fixtures.rs` | `the_committed_lock_is_what_the_sources_resolve_to` | the lock resolved on Windows names its sources with `\`, and the committed lock uses `/` |
| `separator` | `probe/tests/corpus.rs` | `every_probe_on_the_shelf_states_one_task_one_target_and_one_key` | a probe's target outside `docs/` resolves to no id, though it equals an `examines` entry |
| `separator` | `probe/tests/corpus.rs` | `the_shape_refuses_each_way_a_probe_can_miss_it` | a probe's target outside `docs/` resolves to no id, though it equals an `examines` entry |
| `separator` | `resolve/tests/assembly.rs` | `an_assembly_resolves_the_base_bundles_then_its_glue_relation` | the source names carry `\`, so `ends_with("bundles/alpha/bundle.yml")` fails |
| `separator` | `resolve/tests/fixtures.rs` | `this_repository_resolves_to_the_recorded_taxonomy` | the lock resolved on Windows names its sources with `\`, and the recorded one uses `/` |
| `separator` | `resolve/tests/publish.rs` | `a_broken_manifest_under_packages_is_named_in_the_refusal` | the refusal names the manifest with `\`, not the `/` path |
| `separator` | `resolve/tests/publish.rs` | `a_directory_merely_named_with_the_reserved_suffix_is_a_real_collision_not_residue` | the refusal names the directory with `\`, not the `/` path |
| `separator` | `resolve/tests/publish.rs` | `a_package_that_states_two_names_of_itself_is_refused` | the refusal names the manifest with `\`, not the `/` path |
| `separator` | `resolve/tests/publish.rs` | `a_package_that_states_two_versions_of_itself_is_refused_on_either_pin` | the refusal names the manifest with `\`, not the `/` path |
| `separator` | `resolve/tests/publish.rs` | `two_directories_declaring_one_name_are_both_named_rather_than_resolved_silently` | the refusal names each directory with `\`, not the `/` path |
| `separator` | `resolve/tests/publish.rs` | `two_directories_declaring_one_name_are_caught_by_sources_too` | the refusal names each directory with `\`, not the `/` path |
| `separator` | `resolve/tests/requires.rs` | `the_shipped_set_applies_each_dependency_before_its_dependents` | the source names carry `\`, so a bundle is not found by its `/` path |
| `separator` | `resolve/tests/selection.rs` | `a_recipe_that_omits_a_bundle_another_bundle_needs_names_the_key_a_publisher_edits` | the remedy names the recipe file with `\`, not the `/` path |
| `separator` | `resolve/tests/templates.rs` | `a_facet_value_outside_the_declared_set_is_refused_at_publish` | the refusal names the template with `\`, not the `/` path |
| `separator` | `resolve/tests/templates.rs` | `a_relation_written_at_the_top_level_is_refused_at_publish` | the refusal names the template with `\`, not the `/` path |
| `separator` | `resolve/tests/templates.rs` | `every_bad_template_is_reported_rather_than_the_first` | the refusal names each template with `\`, not the `/` path |
| `canonical-prefix` | `census/tests/merge_driver.rs` | `a_clone_with_no_built_engine_is_not_gated_and_says_so` | the hooks path is a `\\?\` path, and git cannot spawn `.githooks/post-checkout` through it |
| `canonical-prefix` | `census/tests/merge_driver.rs` | `a_declared_page_refuses_the_merge_and_names_the_command` | the driver command carries a `\\?\` path, and `sh` reads its backslashes as escapes |
| `canonical-prefix` | `census/tests/merge_driver.rs` | `a_merge_of_one_byte_string_is_refused_by_the_merged_tree_gate` | the hooks path is a `\\?\` path, and git cannot spawn `.githooks/post-checkout` through it |
| `canonical-prefix` | `census/tests/merge_driver.rs` | `completing_a_refused_merge_by_hand_is_refused_by_the_same_gate` | the hooks path is a `\\?\` path, and git cannot spawn `.githooks/post-checkout` through it |
| `canonical-prefix` | `census/tests/merge_driver.rs` | `the_merged_tree_gate_is_silent_when_every_producer_agrees` | the hooks path is a `\\?\` path, and git cannot spawn `.githooks/post-checkout` through it |
| `canonical-prefix` | `cli/tests/classify.rs` | `a_path_four_segments_deep_is_corpus_content_under_the_segment_aware_matcher` | explain reads a path under the root as outside the repository |
| `canonical-prefix` | `cli/tests/classify.rs` | `a_path_one_segment_deep_is_excluded_under_either_matcher` | explain reads a path under the root as outside the repository |
| `canonical-prefix` | `cli/tests/classify.rs` | `a_path_shaped_target_with_no_document_still_reads_the_path_states` | explain reads a path under the root as outside the repository |
| `canonical-prefix` | `cli/tests/corpus_roots.rs` | `explain_classifies_a_path_under_each_root` | explain reads a path under the root as outside the repository |
| `canonical-prefix` | `cli/tests/explain_code_path.rs` | `a_code_file_that_a_document_governs_is_explained_by_naming_that_document` | explain reads a code file under the root as outside the repository |
| `canonical-prefix` | `cli/tests/explain_code_path.rs` | `a_code_file_that_nothing_governs_keeps_its_refusal` | explain reads a code file under the root as outside the repository |
| `canonical-prefix` | `cli/tests/explain_code_path.rs` | `a_path_with_no_file_keeps_its_refusal_even_where_a_pattern_reaches_it` | explain reads a code file under the root as outside the repository |
| `canonical-prefix` | `cli/tests/explain_code_path.rs` | `show_still_refuses_a_governed_code_file` | explain reads a code file under the root as outside the repository |
| `canonical-prefix` | `cli/tests/explain_code_path.rs` | `the_json_answer_for_a_code_file_is_the_structured_content_of_the_mcp_tool` | explain reads a code file under the root as outside the repository |
| `canonical-prefix` | `cli/tests/init_hooks.rs` | `a_hook_with_no_binary_on_the_path_does_nothing` | `sh` gets the hook by a `\\?\` path and finds no file |
| `canonical-prefix` | `cli/tests/init_hooks.rs` | `the_shipped_intent_hook_names_an_engine_outside_the_corpus_range` | `sh` gets the hook by a `\\?\` path and finds no file |
| `canonical-prefix` | `cli/tests/init_hooks.rs` | `the_shipped_intent_hook_routes_a_task_and_is_silent_on_a_notification` | `sh` gets the hook by a `\\?\` path and finds no file |
| `canonical-prefix` | `cli/tests/init_hooks.rs` | `the_shipped_read_hook_speaks_on_a_governed_path_and_is_silent_on_another` | `sh` gets the hook by a `\\?\` path and finds no file |
| `canonical-prefix` | `cli/tests/init_hooks.rs` | `the_shipped_review_hook_blocks_on_an_error_in_a_file_the_session_wrote_and_a_second_run_writes_nothing` | `sh` gets the hook by a `\\?\` path and finds no file |
| `canonical-prefix` | `cli/tests/init_hooks.rs` | `the_shipped_write_hook_names_the_resolve_on_a_source_of_the_lock` | `sh` gets the hook by a `\\?\` path and finds no file |
| `canonical-prefix` | `cli/tests/init_hooks.rs` | `the_shipped_write_hook_refuses_a_raw_document_and_names_what_an_edit_affects` | `sh` gets the hook by a `\\?\` path and finds no file |
| `canonical-prefix` | `cli/tests/json.rs` | `an_unwritable_cache_is_reported_by_path_and_moves_no_verdict` | standard error names the cache by a `\\?\` path, not as `.headwater/cache` |
| `canonical-prefix` | `cli/tests/printed.rs` | `a_line_runs_under_the_stated_environment_and_nothing_else` | the planted environment carries `\\?\` paths, and the expected environment does not |
| `canonical-prefix` | `cli/tests/printed.rs` | `every_command_line_prints_what_its_blessed_files_hold` | git refuses the `\\?\` path the line sets as its global config, so `git init` fails |
| `canonical-prefix` | `cli/tests/show.rs` | `a_dot_slash_spelling_of_an_identifier_is_a_path_and_is_refused_as_one` | explain reads `./HW-DR-0001` under an absolute root as outside the repository |
| `canonical-prefix` | `cli/tests/show.rs` | `an_absolute_path_with_no_file_under_a_relative_root_is_a_path_of_this_corpus` | explain reads an absolute path under a relative root as outside the repository |
| `canonical-prefix` | `query/tests/mcp.rs` | `a_route_answer_carries_its_pointers_as_structured_content` | `governing_docs_for_path` answers that `src/ingest/mod.rs` is outside this repository |
| `canonical-prefix` | `query/tests/mcp.rs` | `no_string_under_structured_content_is_folded` | `governing_docs_for_path` answers that `src/ingest/mod.rs` is outside this repository |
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
