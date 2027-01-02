---
id: HW-SPEC-command-surface
status: current
status_since: 2026-10-01
summary: "A verb list that the help and the verb index read, a parser that dispatches, a load that prints nothing, folded help and one palette."
last_verified: 2026-11-23
title: "Command surface"
provenance:
  warrant: asserted
  agency: agent
  drafted_by: claude-opus-5-5
  activity: measure+draft+revise
  evidence_basis: evidenced
relations:
  governs:
    - engine/crates/cli/src/**
    - engine/crates/api/src/**
    - engine/crates/verbs/src/**
    - engine/crates/paint/src/**
  traces_to:
    - HW-SPEC-engine-architecture
    - HW-IFACE-headwater-help
    - HW-IFACE-headwater-completions
    - HW-IFACE-headwater-json
    - HW-IFACE-headwater-merge-driver
    - HW-IFACE-headwater-init
    - HW-DR-0029
    - HW-DR-0033
    - HW-DR-0042
    - HW-DR-0043
    - HW-DR-0045
    - HW-DR-0074
    - HW-DR-0082
    - HW-DR-0098
---

# Command surface

## Scope

This spec describes the inside of the command surface of [the engine architecture](../spec/engine-architecture.md#subsystems). Four crates under `engine/crates/` build it: `cli`, `api`, `verbs` and `paint`. The subsystem runs no stage of the pipeline. It reads a command line, selects one verb, calls the crates that do the work, and writes the result on the two standard streams.

The subsystem has four parts:

- `verbs` holds the list of every verb and every second word, with the words that a caller reads about each one.
- `cli` holds the parser, the help, the color and width of the text, the body of each verb, and the Mermaid renderer of `headwater taxonomy graph`.
- `paint` holds the palette and the pure functions that apply it.
- `api` holds one load of a corpus as a value, with no `clap` and no `headwater-fetch`. `cli` calls it for each verb whose body loads a corpus. It returns a refusal, an unmet engine range and an unmet build label as values, and `cli` prints them.

Other documents state what a caller gets, and this spec does not repeat them:

- The `### CLI` section of [the engine architecture](../spec/engine-architecture.md#cli) states the grammar of each verb. The [interface contract](../interfaces/README.md) of each verb states its exit status and the stream that it writes. The [verb index](../interfaces/headwater-generate.md#a-verb-index) section of the `headwater generate` contract states the artifact that `headwater generate` writes from the verb list.
- The interface contract of each verb under `docs/interfaces/` states the behavior of that verb. The contracts of [`headwater help`](../interfaces/headwater-help.md), [`headwater completions`](../interfaces/headwater-completions.md), [`headwater json`](../interfaces/headwater-json.md) and [`headwater merge-driver`](../interfaces/headwater-merge-driver.md) describe four verbs whose body is a function in `main.rs`. The `json` body calls `headwater_yaml::json`, and the `merge-driver` body reads `headwater_census::derived::LOCK`.
- [HW-DR-0033](../decisions/0033-q33-whether-the-command-line-is-derived-and-who-a-flag-belongs-to.md) rules that the command line is derived and that a flag belongs to the verb that reads it. [HW-DR-0042](../decisions/0042-q42-what-one-screen-means-for-the-first-help-screen.md) rules on the first help screen. [HW-DR-0043](../decisions/0043-q43-whether-a-refusal-under-json-is-a-json-document.md) rules that a refusal under `--json` is one English sentence. [HW-DR-0045](../decisions/0045-coloring-the-cli-and-where-the-banner-goes.md) rules on the palette and the masthead.

Most verbs have their body in `engine/crates/cli/src/main.rs`, and that body calls a library crate of another subsystem. `headwater split`, `headwater survey` and `headwater releases` have their body in a module of `engine/crates/cli/src/`, and `main.rs` holds one arm for each that prints what the module returns. This spec describes how a command line reaches that body. The other subsystem specs describe the library. The public Rust API of each crate is not in this spec ([HW-DR-0098](../decisions/0098-an-engine-subsystem-is-described-by-a-technical-design-spec-on-a-shelf-of-its-own-and-its-behavior-stays-where-it-is-already-written.md)). The doc comments of the crates state it.

## Design

### One list of verbs, and a parser that dispatches

`headwater_verbs::VERBS` is a constant array of `Verb`. Each `Verb` carries a name, a group, a summary, a description and a slice of `Word`. A `Word` carries the same three texts for a second word. A verb with second words names one command line for each word and no bare one, so `headwater sweep` is refused and `headwater sweep plan` runs. `Verb::forms` gives these command lines.

The help, the refusals and the verb index read the list from this array. `command_in` in `cli/src/lib.rs` puts its summaries and descriptions on the `clap` command tree. `first_screen` prints its groups in the order that `headwater_verbs::groups` reads off the array. The refusals in `main.rs` name the legal words through `headwater_verbs::listed` and `headwater_verbs::words_of`. The verb index of `headwater generate` takes the array as an argument. One edit to the array thus moves the first help screen, the page of one verb and a committed artifact together.

The array does not decide which verb runs. The `clap` derive in `cli/src/lib.rs` declares `Cli`, the `Verb` enum and four enums of second words: `JsonWord`, `SweepWord`, `ProbeWord` and `TaxonomyWord`. `clap` builds the command tree from that derive, and `dispatch` in `main.rs` matches the parsed `Verb` exhaustively. A variant with no arm does not compile. `engine/crates/cli/tests/verbs.rs` walks the tree to its leaves and holds it against the array in both directions. Thus the list and the parser are two declarations, and a test, not a lookup, keeps them equal.

The list is a crate of its own because three crates read it. `headwater-generate` writes the verb index, `headwater-api` gives the list to the plan of `headwater generate`, and `headwater-cli` depends on both. So the list cannot be in the binary, and a crate below all three is the one position that serves them. The `Cargo.toml` of `verbs` declares no dependency. The module comment of `verbs/src/lib.rs` records the four copies of the list that disagreed before this crate existed.

### The parse, and the words a caller reads

A summary or a description of a verb is not written in the derive. `command_in` walks `VERBS` and calls `mut_subcommand` for each name that the tree carries. A name that the tree does not carry is skipped rather than added, and `tests/verbs.rs` reports it. A doc comment on a derived item becomes help text, so the comments on the derive types are `//` comments.

A flag is the opposite case. HW-DR-0033 rules that a flag belongs to the verb that reads it. So the description of a flag is written at its declaration in the derive. The global flags are in `GLOBALS`, a table of `Global` entries. Each entry carries a one-line summary for the first screen and a description that `clap` prints on every verb page. `first_screen` prints the summaries in its own template, because `clap` would print the whole description of each flag.

`parsed` builds the tree through `command` and parses the process arguments with it. `Cli::parse` would build a second tree from the derive alone, with no words on it. One entry point keeps the tree that parses and the tree that prints help the same. `parsed` also refuses `--wide` on a run that lays out no text, because the flag would do nothing there.

Each level of the tree declares an external subcommand. These are `Verb::Other` at the root and an `Other` variant in each enum of second words. An unknown word thus reaches `dispatch`, and its refusal names every word that the binary carries. The refusal prints `[not shown]` in place of an unknown word that can be a signed address. A refusal from `clap` would name only the subcommands whose spelling is close to the word. `headwater help` is a variant of `Verb`, and the derive sets `disable_help_subcommand`. The subcommand that `clap` injects would add a copy of the whole tree under `help`, and `tests/verbs.rs` would report each copy.

`chosen` in `main.rs` turns `--json` into the value `json` of `--format`, so no verb body can tell which spelling a caller typed. `typed` carries the spelling past that substitution, for a refusal that names the flag.

### Two streams and one failing status

`main.rs` defines its own `print!`, `println!`, `eprint!` and `eprintln!`. Each of them calls `emit`, which writes and flushes one stream. The standard macros panic when a write fails, and the process then exits 101, which a caller cannot tell from a defect. When a write to standard output fails, `unwritten` writes one sentence to standard error and unwinds with the `Unwritten` payload. When a write to standard error fails, `emit_bytes` unwinds with that payload and writes nothing.

Each text that the `headwater-cli` crate writes to standard error goes through `without_addresses` in `vendor_argument.rs`. It puts `[not shown]` in place of each value of the command line that can be a signed address. It does the same for each run of eight or more letters and digits of the credential text. `entered` calls `read_the_line` before the verb runs or before it prints a refusal of the parser, and that call collects the values. `say` and `complain` are the two other writers, and each applies the same rule. [`headwater help`](../interfaces/headwater-help.md) states the rule for a caller.

`main` runs `entered` inside `catch_unwind`. An `Unwritten` payload becomes exit status 1. Any other payload is a real panic, and `main` resumes it, so it exits 101. The unwind drops each value between the failed write and `main`, and `std::process::exit` would drop none. A value such as the temporary directory of `headwater_fetch::Fetched` thus removes itself.

`clap` exits 2 on a parse error. `entered` uses `try_get_matches` through `parsed`, so `clap` never exits by itself. An error for which `clap::Error::use_stderr` is true goes to `fail`, which exits 1. The other errors are `--help` and the `clap` form of `--version`, and `clap` prints them to standard output with status 0. `headline` keeps the message of `clap` and drops its usage block, and `fail` adds the prefix and the pointer to the help.

### The width of the help, which no terminal decides

The workspace takes `clap` without its `wrap_help` feature, so `clap` folds no text. That feature measures the terminal, and a width that depends on the terminal makes a piped run and a terminal run write different bytes. Every recorded fixture would then read the terminal of whoever ran it.

`cli/src/paint.rs` folds every string before `clap` sees it. `painted` walks the whole tree, sets `next_line_help` on each command, and folds each string at the width that `width` gives. With `next_line_help`, the help of each argument starts at one indent, `INDENT`, at every node. One folded string is then correct wherever `clap` prints it. `reserved` measures the text that `clap` appends after a help string, such as `[possible values: …]`, so the fold keeps that suffix with the last word.

`width` gives `WIDTH`, which is 80, unless the raw arguments carry `--wide`. Only then does it read `COLUMNS`, and `width_of` holds the value in the band from `WIDTH` to `WIDEST`, which is 120. The scan reads the raw arguments, because the width is needed to build the tree that parses them. `WIDTH`, `WIDEST`, `fold` and `fold_at` are in `headwater_check::fill`, and `cli/src/paint.rs` re-exports them. The text report of `headwater check` is laid out by the same functions, so the report and the help have one layout.

`completions` builds the tree at `WIDTH` and in plain mode, and `flattened` puts each string back on one line. A completion script thus carries no fold and no escape byte, and its bytes do not change with the terminal.

### Color, which reads the terminal on purpose

HW-DR-0045 departs from the rule of the width on purpose. An escape sequence in a pipe or a log file harms the reader, and a fold never does. So `stdout_color` and `stderr_color` each read whether their own stream is a terminal, together with `--no-color` and `NO_COLOR`. They pass these three facts to `color_of`, which is a pure function in `paint`. `--no-color` and `--no-banner` are read from the raw arguments, as `--wide` is, because the tree is built before the parse.

The help gets its mode from `command_at`, which reads standard output. `command_in` takes the mode as a parameter, so a test and `completions` can state it. The masthead is printed by `entered` before the parse, and not in the template. `wants_root_help` scans the raw arguments for `-h` or `--help` with no word that names a verb. `banner` then writes the masthead in the mode of standard output.

`paint` is a leaf crate, and its `Cargo.toml` declares no dependency. `headwater-census`, `headwater-check`, `headwater-graph` and `headwater-resolve` depend on it directly. The `[dependencies]` of `headwater-check` hold `headwater-census` and `headwater-resolve`. Cargo refuses a cycle, so a palette in `headwater-check` was out of reach of a renderer in either crate. The module comment of `paint/src/lib.rs` records that move. `headwater-check` keeps the functions that read its `Severity` type and re-exports the rest as `headwater_check::paint`. `cli/src/paint.rs` re-exports the palette from `headwater_check::paint`, and `headwater-cli` declares no direct dependency on `headwater-paint`.

`paint` and `dim` take a `ColorMode` and return a `String`. `color_of` takes three booleans and returns a `ColorMode`. No function in `paint` opens a stream or reads an environment variable. `ColorMode::Plain` writes the text back with no escape sequence. This purity lets a case table test each renderer with no terminal. It also lets a call site pass `Plain` where it should pass the mode of its stream, and no headless test sees that defect. [HW-OBL-0180](../obligations/0180-a-renderer-s-color-mode-is-wired-at-a-call-site-that-no-type-forbids-from-being-wrong.md) records it. `tools/engine/color-fixtures.sh` attaches a pseudo-terminal and counts escape bytes. The module comment of `paint/src/lib.rs` names it as the one check that sees this defect.

### The drawing of the taxonomy

`cli/src/taxonomy_graph.rs` renders the resolved taxonomy as a Mermaid flowchart for `headwater taxonomy graph`. [HW-DR-0082](../decisions/0082-the-resolved-taxonomy-is-drawn-by-a-verb-that-prints-mermaid-and-writes-no-file.md) rules that a verb prints it and that no projection writes it. `render` takes the `resolved` block of the lock, and the package name and version of the lock for the title. The file names no kind, purpose or relation, so a release that adds a kind moves the drawing with no edit here.

`View` selects one of two drawings. The concrete view answers which kind can relate to which, and it draws no edge with an abstract kind at either end. The abstract view answers what an abstract kind gives to the kinds under it. `split_loops` takes each relation from a kind to itself out of the edges, and the view writes it on the node. Mermaid draws such an edge as a long detour. `PALETTE` holds eight stroke colors. The renderer gives them to the families in sorted order, and a ninth family takes the first color again. The output is sorted and carries no clock and no digest, so two runs over one lock write the same bytes.

The body of `headwater taxonomy kinds` is in `main.rs`, and it reads the lock alone, as `graph` does. It renders nothing itself. It calls the `kinds` module of `headwater-query`, which the MCP `kinds` tool also calls, so the two cannot disagree ([Queries and explain](queries-and-explain.md)).

### The harness set

`headwater init --harness` writes the skills and the agent that Headwater ships for an agent harness ([the harness step](../interfaces/headwater-init.md#the-harness-step)). Their texts are the files under `engine/crates/cli/harness/`. `include_str!` compiles each text into `SET` in `cli/src/harness.rs`, so a release of the binary and its set are one version. Where the declaration names a policy file, `Member::rendered` adds the path of that file to the `headwater-orient` text ([HW-DR-0188](../decisions/0188-the-consumer-declaration-names-one-policy-file-and-the-harness-step-writes-its-path-and-never-opens-it.md)). `files_for` gives each path that the step writes for one agent tool, or for all of them, and the bytes for it. Those bytes are the rendered text and a last line that records the digest of that text. The line is an HTML comment.

`classify` decides one path from the bytes already there: absent, this release, an earlier release, or a file that the step did not write. It reads each `\r\n` as `\n` before it decides, because git checks out a file with `\r\n` under `core.autocrlf=true`. The body of the step is `init_harness` in `main.rs`. It calls `classify` for every path before it writes one, and it writes no file of the set when one path is foreign. Under `--check` it writes nothing.

`cli/src/harness_selection.rs` holds the selection of one agent tool ([one agent tool](../interfaces/headwater-init.md#one-agent-tool)). `decide` reads the `harness` line, the `harness_policy` line and the `engine_source` line of the declaration and the `--for` flag, and it writes nothing. A value that it cannot read is an error and never "no selection" or "no policy". `source_line` reads `engine_source` with the steps of a hook entry, and `decide` refuses a value that an entry cannot print. `left_out` decides each copy on disk that the tool does not read. `remove` deletes one. `tool.rs` of `headwater-resolve` reads the `harness` line, because a resolve reads it too. The declaration parser there carries neither of the other two lines, because no other verb reads one. `owed` reads the lock and gives the line that a new selection owes.

Three JSON files hold no record line: `.claude/settings.json`, `.mcp.json` and `.github/hooks/headwater.json`. The third takes the place of the settings file for a repository that selects `copilot-cli`. `merge` adds the entries that the step owns to what each file already holds. It puts a hook entry of this release in the place of the one that an earlier release wrote, and it keeps every other entry. It refuses a file that is not a JSON object, and a `headwater` server that differs from the one the step writes. It also refuses a hook file of the Copilot CLI whose `version` is not 1. The hook registration of Codex is still owed ([HW-OBL-0232](../obligations/0232-headwater-init-harness-ships-no-hook-and-no-hook-configuration-for-any-harness.md)).

`cli/src/harness_retired.rs` decides what happens to the six hook scripts that a release from 0.7.0 to 0.16.1 wrote ([the hook scripts of an earlier release](../interfaces/headwater-init.md#the-hook-scripts-of-an-earlier-release)). `plan` returns the scripts to remove, the scripts to keep and the reasons to refuse, and it writes nothing. `init_harness` writes the settings file first and removes the scripts last, so no entry ever calls a script that is gone.

`cli/src/harness_plugin.rs` writes the same set as [one agent plugin](../interfaces/headwater-init.md#the-agent-plugin) ([#2576](https://github.com/headwater-ai/headwater/issues/2576)). `files` gives the folder for an engine version, and `recorded` adds the manifest with the digests. `Folder::read` decides each path before anything is written. `compare` answers `--check`, and `write` changes the folder and writes the manifest last. The five Markdown texts come from `SET`, and they make six files. `files` writes the agent once for Claude Code and once for the Copilot CLI. Each tool also has its own manifest ([#3007](https://github.com/headwater-ai/headwater/issues/3007)). The hook entries come from the `HookEntry` list that `merge` reads. `Place` in `cli/src/harness.rs` is the one difference between an entry of a repository and an entry of a plugin. `beside_the_plugin` in `cli/src/harness_selection.rs` decides what `--check` says in a repository that enables the plugin.

`cli/src/harness_engines.rs` holds how the plugin finds [the build that a repository pins](../interfaces/headwater-hook.md#the-folder-of-engine-builds). `SELECT` is the `sh` that lists the folder, and `PROGRAM` is the `awk` that reads the pin and compares it. Each hook entry of the plugin holds `SELECT`, and so does the line of `.mcp.json` that `server_line` gives. `PROGRAM` is the file `hooks/engine.awk` of the plugin, and `SELECT` reads it there. `PROGRAM` also compares the version of the plugin with the pin, and it holds the sentences about the plugin. `compared` puts the one line together for an engine, for a plugin, or for the two ([#2987](https://github.com/headwater-ai/headwater/issues/2987)). `PROGRAM` is the fourth evaluator of the range syntax, and `engine/crates/resolve/tests/engine-ranges.tsv` holds it.

### The hook verb

[`headwater hook`](../interfaces/headwater-hook.md) answers a moment of an agent harness. `cli/src/hook.rs` holds `LIB` and the five entries of `MOMENTS`, which `include_str!` reads from the `hooks` directory of `engine/crates/cli/harness/`. `text_of` puts the library before the moment and cuts each line that is a comment alone. `run` gives that text to `sh` in an environment variable, with the three streams of the process. The `sh` of Git for Windows changes a backslash in an argument and leaves a variable as it is. `status_of` turns every status other than 2 into 0.

The entry that calls the verb is `HookEntry::command_in` in `cli/src/harness.rs`, which gives one form for each file that holds an entry. It finds the engine and it holds the line for a session that has none, because an absent binary cannot print that line.

### The releases verb

[`headwater releases`](../interfaces/headwater-releases.md) reads a release index and answers one stream of it. `cli/src/releases.rs` holds its flags, the reading of the index and every refusal but one. `cli/src/vendor_argument.rs` holds the refusal of an absent `--index` value that can be a signed address. It also decides whether a refusal prints the package name and the range. `cli/src/strict_json.rs` parses the document as RFC 8259 writes JSON. The YAML loader that `headwater json` reads with refuses some JSON and reads some text that is not JSON. An index from a location thus does not go through it. `run` reads the index from a path, or from a location through `headwater_fetch::fetch_bytes`, which returns a body of bounded size. With no `--index` it reads the location that the constant `LOCATION` names, on the same path as a location that the caller names. `run` is also the one exit of every refusal, and it escapes there each character that a terminal obeys. No sentence of the module escapes for itself. `answer` is a pure function from the text of an index to the JSON document. It filters through `headwater_resolve::release::satisfies` and orders by `Version::precedence`, so the module reads no range and no version for itself. A binary built without the `fetch` feature refuses a location in `fetched` and still reads a path. [HW-DR-0187](../decisions/0187-a-second-verb-may-read-a-location-and-the-release-index-is-the-one-thing-it-reads.md) rules that this verb can fetch.

### The body of each verb

`dispatch` sends each `Verb` to a function in `main.rs`. That function calls the library crates that do the work and writes the result through `emit`.

A verb that loads a corpus does so through `headwater_api::Session::open`, or through `Session::against` when the verb already holds a taxonomy. Each one returns `Result<Session, LoadError>` and writes nothing to a stream. `headwater route` loads through `Session::open_front_matter`, which runs the same load at front-matter depth and returns `Result<FrontMatterSession, LoadError>` ([#2225](https://github.com/headwater-ai/headwater/issues/2225)). That type offers the query surface and no check context. A refusal is a value of `LoadError`. The unmet engine range is a value too, in the refusal or from `Session::engine_unmet`. The unmet build label is a second one, from `build_label_unmet` in the same two places. `cli/src/engine_line.rs` makes one line of the two. The shell prints them: `shown` in `main.rs` turns the result into a session or an exit status, and `print_refusal` writes the refusal.

Put the load and the body of a new verb in a library crate, and not in `main.rs`. The load goes in `headwater-api`. `MAIN_RS_LINES` in `engine/crates/cli/tests/verbs.rs` is the most lines that `main.rs` can hold. No change raises it. A change that moves code out of `main.rs` can lower it, but it does not have to lower it to the new count. The lines that the move frees are the space that the next verb needs. [HW-OBL-0138](../obligations/0138-the-rest-of-the-editorial-pass-with-cli-src-main-rs-at-the-head-of-the-distribution.md) records that `main.rs` is the file at the head of the editorial pass that the corpus still owes.

## Invariants

A change to these crates must keep each of these. A test holds each one that names a test.

- **The parser answers to exactly the command lines that the verb list carries** (`the_parser_answers_to_exactly_the_command_lines_the_table_carries` in `engine/crates/cli/tests/verbs.rs`).
- **The verb index names exactly the verbs that the binary dispatches** (`the_verb_index_names_exactly_the_verbs_this_binary_dispatches` in `engine/crates/cli/tests/verbs.rs`).
- **The verbs of one group are contiguous in the list** (`the_verbs_of_one_group_are_contiguous` in `engine/crates/verbs/src/lib.rs`), **and no two verbs carry one name** (`no_two_verbs_carry_one_name`).
- **Every argument that the parser admits says what it is** (`every_argument_the_parser_admits_says_what_it_is` in `engine/crates/cli/tests/help.rs`), **and every global flag is one line on the first screen** (`every_global_flag_is_one_line_on_the_first_screen`).
- **The long description of a verb is the same through `help <verb>`, `--help` and `-h`** (`the_long_description_of_a_verb_is_reachable_three_ways` in `engine/crates/cli/tests/help.rs`).
- **A failed write makes no verb panic** (`a_reader_that_closes_early_does_not_make_a_verb_panic` in `engine/crates/cli/tests/unwritable.rs`).
- **No line of the help is wider than 80 columns** (`no_line_of_the_help_surface_is_wider_than_eighty_columns` in `engine/crates/cli/tests/width.rs`).
- **A run that states `COLUMNS` writes the same bytes as one that does not** (`a_run_that_states_columns_and_one_that_does_not_write_the_same_bytes` in `engine/crates/cli/tests/width.rs`).
- **Stripping the escape bytes from the painted help gives the plain help byte for byte** (`stripping_the_painted_help_gives_the_plain_help_byte_for_byte` in `engine/crates/cli/tests/width.rs`), **and no escape byte reaches a machine format** (`no_escape_byte_reaches_a_machine_format`).
- **`Plain` writes no escape sequence for any role** (`plain_writes_no_escape_sequence_for_any_role` in `engine/crates/paint/src/lib.rs`).
- **A completion script does not move with the terminal of the caller** (`the_script_does_not_move_with_the_terminal_of_whoever_asked_for_it` in `engine/crates/cli/tests/completions.rs`).
- **Two runs of `taxonomy graph` over one lock write the same bytes** (`two_runs_over_one_lock_write_the_same_bytes` in `engine/crates/cli/tests/taxonomy_graph.rs`).
- **`init --harness --check` passes on this repository and fails on one changed byte** (`the_harness_check_passes_on_this_repository_and_fails_on_one_changed_byte` in `engine/crates/cli/tests/init_harness.rs`).
- **A selection of one tool leaves the files that the contract gives for that tool, and `--check` with no flag then passes** (`a_selection_over_a_full_install_leaves_the_set_of_that_tool_and_a_check_with_no_flag_passes` in `engine/crates/cli/tests/init_harness_for.rs`).
- **`init --harness` removes nothing through a symbolic link** (`nothing_is_removed_through_a_symbolic_link` in `engine/crates/cli/tests/init_harness_for.rs`).
- **`headwater hook` answers each payload as the scripts of release 0.16.1 did** (`the_verb_answers_every_payload_as_the_scripts_of_0_16_1_did` in `engine/crates/cli/tests/hook_verb.rs`).
- **An engine that has no `hook` verb blocks nothing** (`an_engine_that_is_older_than_the_verb_blocks_nothing_and_is_named_once` in `engine/crates/cli/tests/hook_verb.rs`).
- **An upgrade from release 0.16.1 gives the bytes of a fresh install** (`an_upgrade_from_0_16_1_gives_the_bytes_of_a_fresh_install_and_a_second_run_writes_nothing` in `engine/crates/cli/tests/init_harness_retired.rs`), **and a run that stops at the removal leaves no entry that calls a script** (`a_run_that_stops_at_the_removal_leaves_no_entry_that_calls_a_script`).
- **Each hook of the plugin prints nothing and exits 0 in a repository with no declaration, and runs no file of it** (`every_entry_answers_a_declared_project_and_is_silent_in_every_other_one` in `engine/crates/cli/tests/init_harness_plugin.rs`).
- **The server of the plugin offers no tool and does not fail where no declaration is there** (`the_server_of_the_plugin_has_no_tool_where_there_is_no_declaration_and_does_not_fail` in `engine/crates/cli/tests/init_harness_plugin.rs`).
- **Each hook of the plugin and its server run the build that the repository pins, and two repositories on one host get two builds** (`one_plugin_runs_the_build_that_each_of_two_repositories_pins` in `engine/crates/cli/tests/init_harness_plugin.rs`).
- **The plugin says at the start of a session when its own version does not fit the pin, also where the engine fits** (`the_start_of_a_session_names_a_plugin_that_the_pin_does_not_admit` in `engine/crates/cli/tests/init_harness_plugin.rs`).
- **A check of a repository that enables the plugin calls no file absent** (`a_check_of_a_repository_that_enables_the_plugin_calls_no_file_absent` in `engine/crates/cli/tests/init_harness_for.rs`).
- **A pin runs nothing outside the folder of engine builds** (`a_hostile_pin_runs_nothing_and_reaches_no_path_outside_the_folder` in `engine/crates/cli/tests/init_harness_plugin.rs`).
- **An edited file in a plugin folder stops every write, and a folder of another engine stops none** (`an_edited_folder_of_another_engine_stops_every_write` and `a_folder_of_another_engine_is_named_once_and_then_written_over` in `engine/crates/cli/tests/init_harness_plugin.rs`).
- **`main.rs` holds no more lines than `MAIN_RS_LINES`** (`main_rs_does_not_grow_past_its_recorded_line_count` in `engine/crates/cli/tests/verbs.rs`).
- **No file of `headwater-api` writes to a stream or decides an exit status** (`the_library_under_the_shell_prints_nothing_and_decides_no_exit_status` in `engine/crates/cli/tests/verbs.rs`).
- **The binary and the `headwater-api` that it links have one version** (`the_binary_and_the_library_it_links_are_built_at_one_version` in `engine/crates/cli/tests/wiring.rs`).
- **A copy of the harness set with `\r\n` line endings is the step's own, and one changed byte in it is not** (`a_copy_git_checked_out_with_crlf_line_endings_is_the_steps_own` in `engine/crates/cli/src/harness.rs`, and `a_set_git_checked_out_with_crlf_line_endings_passes_the_check_and_a_rerun_writes_nothing` in `engine/crates/cli/tests/init_harness.rs`).
