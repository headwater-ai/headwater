// SPDX-License-Identifier: Apache-2.0
//! The dispatch table and the parser, held against each other.
//!
//! [#257](https://github.com/headwater-ai/headwater/issues/257) measured four
//! hand-kept copies of the verb list and found three of them wrong. The message
//! a caller reads on an unknown verb listed fifteen names against seventeen
//! arms, and it omitted `probe` and `query`. The `USAGE` synopsis omitted
//! `query` and `taxonomy migrate`. [The engine architecture](../../../../docs/spec/engine-architecture.md) kept a fourth copy as the CLI grammar.
//!
//! [`headwater_verbs::VERBS`] ended the first of those. This file ends the
//! second, in both directions: a name in the table that the parser does not
//! answer to fails here, and a command line the parser answers to that the
//! table does not carry fails here, and each failure names the command line.
//!
//! # What replaced the source-text scrape, and why it is stronger
//!
//! Until
//! [HW-DR-0033](../../../../docs/decisions/0033-q33-whether-the-command-line-is-derived-and-who-a-flag-belongs-to.md)
//! four of the five cases in this file read `main.rs` as **text**: one function
//! scraped the `["word", …]` match arms out of it and another scraped the
//! `USAGE` literal. Both were parsers of Rust and of a string constant that
//! nothing held, and both went blind the moment either surface stopped being
//! written by hand — which is what the parser migration did to them.
//!
//! What they are replaced by is the command tree
//! [`headwater_cli::command`] hands back, walked to its leaves. That is the
//! parse itself
//! rather than a reading of the source that declares it, so a discrepancy this
//! file reports is one a caller would meet.
//!
//! # The third direction needs no case, because it does not compile
//!
//! A verb in the parser with no arm behind it was the direction the arm scrape
//! covered. It is now held by the compiler: `dispatch` in `main.rs` matches
//! `headwater_cli::Verb` exhaustively, so a variant added to the parser with no
//! arm is a build failure rather than a finding. **The wrong state is
//! unrepresentable**, which is why no case below looks for it.

use headwater_cli::command;
use std::collections::BTreeSet;
use std::path::Path;

/// Every command line the parser answers to, one per leaf of the command tree.
///
/// The walk is recursive rather than two levels deep. This surface is two deep
/// today, and a third level added under one of the three grouped verbs would be
/// reported by the same case rather than silently unread.
///
/// `build()` is called first, because the tree `clap` hands back before it is
/// built carries none of the commands `clap` adds on its own. A `help`
/// subcommand is the one this binary would meet, and the parser disables it —
/// with this call, re-enabling it fails here rather than passing unread. The
/// injected one is not the `headwater help` this binary carries: it brings a
/// copy of the whole tree under itself, and `headwater_cli::Verb::Help` is one
/// leaf with one positional.
fn parsed_forms() -> BTreeSet<String> {
    fn walk(prefix: &str, command: &clap::Command, found: &mut BTreeSet<String>) {
        let mut leaf = true;
        for word in command.get_subcommands() {
            leaf = false;
            walk(&format!("{prefix} {}", word.get_name()), word, found);
        }
        if leaf {
            found.insert(prefix.to_string());
        }
    }

    let mut command = command();
    command.build();
    let mut found = BTreeSet::new();
    walk(headwater_verbs::BINARY, &command, &mut found);
    found
}

/// The name the parser answers to is the name the table prints.
///
/// Every message of this binary opens with [`headwater_verbs::BINARY`], and so
/// does every form the verb index carries. A parser that called itself
/// something else would put a second name on the usage line alone, where
/// nothing reads it.
#[test]
fn the_parser_and_the_table_call_this_binary_the_same_thing() {
    assert_eq!(command().get_name(), headwater_verbs::BINARY);
}

/// The whole surface, both ways.
///
/// # This case was watched failing, in both directions and separately
///
/// A subcommand added to `headwater_cli::Verb` and not to
/// [`headwater_verbs::VERBS`] fails the second assertion, naming
/// `headwater <name>`. A [`headwater_verbs::Verb`] added to the table with no
/// variant behind it fails the first, naming the same form. Neither failure is
/// a count: each prints the command lines that are on one side and not the
/// other.
#[test]
fn the_parser_answers_to_exactly_the_command_lines_the_table_carries() {
    let parsed = parsed_forms();
    assert!(
        parsed.len() > 20,
        "the walk of the command tree found {} command lines, which is too few to be this surface",
        parsed.len()
    );
    let declared: BTreeSet<String> = headwater_verbs::VERBS
        .iter()
        .flat_map(|verb| verb.forms())
        .collect();

    let unparsed: Vec<&String> = declared.difference(&parsed).collect();
    assert!(
        unparsed.is_empty(),
        "the dispatch table carries {unparsed:?} and the parser answers to no such command line"
    );
    let undeclared: Vec<&String> = parsed.difference(&declared).collect();
    assert!(
        undeclared.is_empty(),
        "the parser answers to {undeclared:?} and the dispatch table carries no such command line"
    );
}

/// The second words of each grouped verb, held against the same tree.
///
/// The case above compares whole command lines, so a second word moved from one
/// verb to another fails there too. This one fails with the verb's name in the
/// message, which is what a reader of a failure wants first, and it is the
/// direct successor of the case that read the second element of each match arm.
#[test]
fn the_second_words_of_each_verb_are_the_second_words_the_parser_answers_to() {
    let mut command = command();
    command.build();
    for verb in headwater_verbs::VERBS {
        let found = command
            .get_subcommands()
            .find(|one| one.get_name() == verb.name);
        let parsed: BTreeSet<&str> = found
            .into_iter()
            .flat_map(|one| one.get_subcommands())
            .map(clap::Command::get_name)
            .collect();
        let declared: BTreeSet<&str> = verb.words.iter().map(|word| word.name).collect();
        assert_eq!(
            declared, parsed,
            "`{}` declares different second words from the ones the parser answers to",
            verb.name
        );
    }
}

/// [The engine architecture](../../../../docs/spec/engine-architecture.md)'s CLI grammar block, held against `VERBS` as a containment.
///
/// The paragraph under the block states its own rule: a name there either
/// runs or waits, so the block may carry a name `VERBS` does not (a wait) but
/// never the reverse — a name `VERBS` carries and the block does not is the
/// paragraph's completeness claim being false. This asserts both directions
/// separately so a failure names which one broke: a verb that ships with no
/// grammar line, or a name in the block that is neither shipped nor an
/// explained wait.
///
/// `GRAMMAR_MAY_WAIT` is a small hardcoded list rather than something read
/// out of a structure the engine keeps, because no such structure exists —
/// the only place a wait is declared today is this paragraph's own prose, by
/// name. Building a registry of not-yet-shipped verbs to serve one test case
/// is the larger, judgment-heavy comparison
/// [#327](https://github.com/headwater-ai/headwater/issues/327) explicitly
/// left out (the flags inside a grammar line). `coverage` is the one entry,
/// and the reason lives in the paragraph, not here.
const GRAMMAR_MAY_WAIT: &[&str] = &["coverage"];

/// Every first word after `headwater ` on a left-aligned line of [the engine architecture](../../../../docs/spec/engine-architecture.md)'s CLI
/// grammar block.
fn spec_six_grammar_verbs() -> BTreeSet<String> {
    let path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../docs/spec/engine-architecture.md");
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let (_, after_heading) = text
        .split_once("### CLI")
        .unwrap_or_else(|| panic!("{}: no '### CLI' heading", path.display()));
    let (_, after_open) = after_heading
        .split_once("```")
        .unwrap_or_else(|| panic!("{}: no fenced block after '### CLI'", path.display()));
    let (block, _) = after_open.split_once("```").unwrap_or_else(|| {
        panic!(
            "{}: unterminated fenced block after '### CLI'",
            path.display()
        )
    });
    block
        .lines()
        .filter_map(|line| line.strip_prefix("headwater "))
        .filter_map(|rest| rest.split_whitespace().next())
        .map(str::to_string)
        .collect()
}

/// A name in the grammar block that `VERBS` does not carry must be a
/// declared wait, and a name `VERBS` carries must be in the grammar block.
///
/// # This case was watched failing in both directions, and a third way too
///
/// Deleting a shipped verb's grammar line reddens the first assertion,
/// naming the verb. Adding a `VERBS` entry with no grammar line reddens it
/// the same way, naming the new entry. Removing `"coverage"` from
/// `GRAMMAR_MAY_WAIT` reddens the second assertion, naming `coverage` —
/// which is what proves the second assertion reads the list rather than
/// passing regardless of it.
#[test]
fn the_cli_grammar_of_spec_6_names_every_verb_this_binary_ships() {
    let grammar = spec_six_grammar_verbs();
    let shipped: BTreeSet<String> = headwater_verbs::VERBS
        .iter()
        .map(|verb| verb.name.to_string())
        .collect();

    let missing: Vec<&String> = shipped.difference(&grammar).collect();
    assert!(
        missing.is_empty(),
        "docs/spec/engine-architecture.md's CLI grammar names no `headwater {missing:?}` \
         line, and the paragraph under the block claims every shipped verb is above"
    );

    let waiting: BTreeSet<String> = GRAMMAR_MAY_WAIT
        .iter()
        .map(|name| name.to_string())
        .collect();
    let unexplained: Vec<&String> = grammar
        .iter()
        .filter(|name| !shipped.contains(name.as_str()) && !waiting.contains(name.as_str()))
        .collect();
    assert!(
        unexplained.is_empty(),
        "docs/spec/engine-architecture.md's CLI grammar names {unexplained:?}, which the \
         binary does not ship and GRAMMAR_MAY_WAIT does not explain as a deliberate wait"
    );
}

/// The lines of [the engine architecture](../../../../docs/spec/engine-architecture.md)'s CLI grammar block that belong to one verb: from its
/// `headwater <verb>` line up to, but not including, the next line that opens
/// with `headwater `.
///
/// The case above holds the top-level word of every line. This is the second
/// level, over the one verb it is asked for, and it is a slice of the same
/// block rather than a second read of the file.
fn spec_six_grammar_block_for(verb: &str) -> String {
    let path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../docs/spec/engine-architecture.md");
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let (_, after_heading) = text
        .split_once("### CLI")
        .unwrap_or_else(|| panic!("{}: no '### CLI' heading", path.display()));
    let (_, after_open) = after_heading
        .split_once("```")
        .unwrap_or_else(|| panic!("{}: no fenced block after '### CLI'", path.display()));
    let (block, _) = after_open.split_once("```").unwrap_or_else(|| {
        panic!(
            "{}: unterminated fenced block after '### CLI'",
            path.display()
        )
    });

    let prefix = format!("headwater {verb}");
    let mut lines = String::new();
    let mut in_block = false;
    for line in block.lines() {
        if line.starts_with("headwater ") {
            if in_block {
                break;
            }
            in_block = line.starts_with(&prefix);
        }
        if in_block {
            lines.push_str(line);
            lines.push('\n');
        }
    }
    lines
}

/// The second words a multi-word grammar line names, read the way the block
/// itself is punctuated: a `|` outside a bracketed value list opens a new
/// word, and a `|` inside one (`[--tier regression|campaign]`) is a value
/// alternation and never a word boundary. Bracket depth is what tells the two
/// apart, because the block nests neither.
fn spec_six_grammar_sub_words(verb: &str) -> BTreeSet<String> {
    let block = spec_six_grammar_block_for(verb);
    let mut depth = 0i32;
    let mut segments: Vec<String> = vec![String::new()];
    for ch in block.chars() {
        match ch {
            '[' => {
                depth += 1;
                segments.last_mut().unwrap().push(ch);
            }
            ']' => {
                depth -= 1;
                segments.last_mut().unwrap().push(ch);
            }
            '|' if depth == 0 => segments.push(String::new()),
            _ => segments.last_mut().unwrap().push(ch),
        }
    }

    let prefix = format!("headwater {verb}");
    segments
        .iter()
        .enumerate()
        .filter_map(|(index, segment)| {
            let rest = if index == 0 {
                segment.strip_prefix(prefix.as_str()).unwrap_or(segment)
            } else {
                segment.as_str()
            };
            rest.split_whitespace().next().map(str::to_string)
        })
        .collect()
}

/// The second words of every multi-word grammar line, held against the
/// second words `VERBS` carries for the same verb.
///
/// The case above holds [the engine architecture](../../../../docs/spec/engine-architecture.md)'s grammar block to the top-level verb names
/// `VERBS` carries. It reads only the first word of each line, so a second
/// word missing from a multi-word line — `probe`'s three-of-four before this
/// case existed — passes it. This is the direct successor of that gap, over
/// every multi-word line the block carries rather than `probe` alone, so a
/// future line in the same shape is caught the same way. It is the
/// spec-6-versus-`VERBS` counterpart of
/// `the_second_words_of_each_verb_are_the_second_words_the_parser_answers_to`,
/// which holds the same second words against the parser instead.
///
/// # This case was watched failing under each of `probe`, `sweep` and
/// `taxonomy` in turn
///
/// Removing one `Word` line at a time from each verb's entry in `VERBS`
/// reddened this assertion once per removal, naming the verb whose grammar
/// line now claimed a word the table did not carry.
#[test]
fn the_second_words_of_spec_6s_grammar_lines_are_the_second_words_verbs_carries() {
    for verb in headwater_verbs::VERBS {
        if verb.words.is_empty() {
            continue;
        }
        let grammar = spec_six_grammar_sub_words(verb.name);
        let declared: BTreeSet<String> = verb
            .words
            .iter()
            .map(|word| word.name.to_string())
            .collect();
        assert_eq!(
            declared, grammar,
            "`{}`'s the engine architecture grammar line names different second words from the ones \
             `headwater_verbs::VERBS` carries for it",
            verb.name
        );
    }
}

/// The verb index is what `.claude/skills/fixtures.sh` reads to decide which
/// verbs ship, so the column it reads is held here as well as by
/// `headwater generate --check`.
///
/// The two are not one guard twice. `generate --check` holds every byte of the
/// file and runs in CI; this holds the one column the suite parses and runs in
/// `cargo test`, where a contributor meets it before the push. The commit gate
/// runs neither.
#[test]
fn the_verb_index_names_exactly_the_verbs_this_binary_dispatches() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../docs/interfaces/README.md");
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let indexed: BTreeSet<&str> = text
        .lines()
        .filter_map(|line| line.strip_prefix("| `"))
        .filter_map(|rest| rest.split_once("` |"))
        .map(|(name, _)| name)
        .collect();
    let declared: BTreeSet<&str> = headwater_verbs::VERBS
        .iter()
        .map(|verb| verb.name)
        .collect();
    assert_eq!(
        declared, indexed,
        "the verb index and the dispatch table name different verbs; \
         `headwater generate` writes that file"
    );
}

/// The words an inline span of the specification may put after `headwater `
/// although `VERBS` carries no verb of that name, as (file name, word).
///
/// `hook` is the one entry. [AI integration](../../../../docs/spec/ai-integration.md)'s "**No hook introduces a verb.**"
/// paragraph names a `headwater hook <moment>` verb so that it can rule that
/// verb out: the span names the verb the paragraph refuses, not one it
/// promises. Every other word is a verb this binary carries, or it is a
/// stale name, which is what
/// [#1559](https://github.com/headwater-ai/headwater/issues/1559) found in
/// [the taxonomy model](../../../../docs/spec/taxonomy-model.md) (`headwater migrate`, where the verb is `headwater taxonomy
/// migrate`).
const SPEC_MAY_NAME_A_NON_VERB: &[(&str, &str)] = &[("ai-integration.md", "hook")];

/// Every inline code span of one Markdown text that opens with `headwater `,
/// as (file name, line number, the word after `headwater ` up to the span's
/// closing backtick). A line inside a fenced block is skipped: [the engine architecture](../../../../docs/spec/engine-architecture.md)'s
/// grammar block is held by
/// `the_cli_grammar_of_spec_6_names_every_verb_this_binary_ships`.
fn inline_headwater_words(file: &str, text: &str) -> Vec<(String, usize, String)> {
    let mut words = Vec::new();
    let mut fenced = false;
    for (index, line) in text.lines().enumerate() {
        let trimmed = line.trim_start();
        if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            fenced = !fenced;
            continue;
        }
        if fenced {
            continue;
        }
        for (at, opening) in line.match_indices("`headwater ") {
            if let Some(word) = line[at + opening.len()..].split_whitespace().next() {
                let word = word.split('`').next().unwrap_or(word);
                words.push((file.to_string(), index + 1, word.to_string()));
            }
        }
    }
    words
}

/// `inline_headwater_words` over every `docs/spec/*.md` file, in path order.
fn spec_inline_headwater_words() -> Vec<(String, usize, String)> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../docs/spec");
    let mut paths: Vec<_> = std::fs::read_dir(&dir)
        .unwrap_or_else(|e| panic!("{}: {e}", dir.display()))
        .map(|entry| {
            entry
                .unwrap_or_else(|e| panic!("{}: {e}", dir.display()))
                .path()
        })
        .filter(|path| path.extension().is_some_and(|ext| ext == "md"))
        .collect();
    paths.sort();
    let mut words = Vec::new();
    for path in paths {
        let text =
            std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        let file = path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default();
        words.extend(inline_headwater_words(&file, &text));
    }
    words
}

/// Each span whose word is not a shipped verb and is not explained for its
/// own file by `allowed`, as `<file>:<line> <word>`.
fn unexplained_spans(words: &[(String, usize, String)], allowed: &[(&str, &str)]) -> Vec<String> {
    let shipped: BTreeSet<&str> = headwater_verbs::VERBS
        .iter()
        .map(|verb| verb.name)
        .collect();
    words
        .iter()
        .filter(|(file, _, word)| {
            !shipped.contains(word.as_str()) && !allowed.iter().any(|(f, w)| f == file && w == word)
        })
        .map(|(file, line, word)| format!("{file}:{line} {word}"))
        .collect()
}

/// Every inline `headwater <word>` span under `docs/spec/` names a verb this
/// binary carries, or a word `SPEC_MAY_NAME_A_NON_VERB` explains, and every
/// entry of that list is still used by a span.
///
/// # This case was watched failing three ways
///
/// Before #1559 edited [the taxonomy model](../../../../docs/spec/taxonomy-model.md), it named `taxonomy-model.md:888 migrate`
/// and `taxonomy-model.md:890 migrate`: the spec quoted a top-level
/// `headwater migrate` verb, and `migrate` is a second word of `taxonomy`
/// only. Removing the `hook` entry from `SPEC_MAY_NAME_A_NON_VERB` names
/// `ai-integration.md:139 hook`, which proves the first assertion reads
/// the list. Adding an entry that no span uses reddens the second assertion,
/// naming that entry, so the list cannot go stale.
#[test]
fn every_headwater_code_span_in_the_specification_names_a_verb_this_binary_carries() {
    let words = spec_inline_headwater_words();

    let unexplained = unexplained_spans(&words, SPEC_MAY_NAME_A_NON_VERB);
    assert!(
        unexplained.is_empty(),
        "docs/spec/ names `headwater <word>` for a word that is not a verb this binary \
         carries and that SPEC_MAY_NAME_A_NON_VERB does not explain: {unexplained:?}"
    );

    let unused: Vec<&(&str, &str)> = SPEC_MAY_NAME_A_NON_VERB
        .iter()
        .filter(|(f, w)| !words.iter().any(|(file, _, word)| file == f && word == w))
        .collect();
    assert!(
        unused.is_empty(),
        "SPEC_MAY_NAME_A_NON_VERB lists {unused:?}, which no inline span under docs/spec/ \
         names any more; remove the entry"
    );
}

/// The reader and the list on a text the specification does not hold today:
/// a span that closes on its word, a span inside a fenced block, an explained
/// word in a file the explanation does not name, a second span on one line,
/// and the defect of #1559 itself, `headwater migrate`.
///
/// No file under `docs/spec/` carries a span inside a fence or an explained
/// word outside its file today, so the case above stays green when the fence
/// skip or the file half of the list's match is removed. This case goes red
/// for each of the two, and for a removed closing-backtick cut as well.
/// Line 6 keeps the red run of #1559 after [the taxonomy model](../../../../docs/spec/taxonomy-model.md) was fixed: `migrate` is a
/// second word of `taxonomy`, so a reader that took only the first span of a
/// line, or that accepted a second word as a top-level name, would pass it.
#[test]
fn the_spec_span_reader_cuts_at_the_backtick_skips_a_fence_and_scopes_the_list_to_its_file() {
    let text =
        "Run `headwater check`.\n```\n`headwater nothing`\n```\nA `headwater hook x` verb.\n\
                `headwater check` then `headwater migrate --apply`.\n";
    let words = inline_headwater_words("a.md", text);
    let read: Vec<(usize, &str)> = words
        .iter()
        .map(|(_, line, word)| (*line, word.as_str()))
        .collect();
    assert_eq!(
        read,
        vec![(1, "check"), (5, "hook"), (6, "check"), (6, "migrate")]
    );
    assert_eq!(
        unexplained_spans(&words, &[("ai-integration.md", "hook")]),
        vec!["a.md:5 hook".to_string(), "a.md:6 migrate".to_string()]
    );
    assert_eq!(
        unexplained_spans(&words, &[("a.md", "hook")]),
        vec!["a.md:6 migrate".to_string()]
    );
}

/// The most lines `src/main.rs` may hold (#1959).
///
/// The shell moves into libraries one step at a time. No step raises this
/// number. A step can lower it, but it does not have to lower it to the count
/// it leaves, because the lines it frees are the space the next verb needs
/// (#2434). A new verb body goes
/// into a library and not into `main.rs`, and a change that adds lines here
/// without moving as many out fails the case below. 9,227 lines before the
/// corpus load moved into `headwater-api`.
const MAIN_RS_LINES: usize = 7864;

/// `src/main.rs` holds no more lines than [`MAIN_RS_LINES`].
#[test]
fn main_rs_does_not_grow_past_its_recorded_line_count() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/main.rs");
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let lines = text.lines().count();
    assert!(
        lines <= MAIN_RS_LINES,
        "src/main.rs has {lines} lines and the ratchet allows {MAIN_RS_LINES}. Put the new code \
         in a library crate, or move as many lines out of main.rs as this change adds"
    );
}

/// No file of `headwater-api` writes to a stream or decides an exit status
/// (#1959).
///
/// The library hands back a refusal and the unmet engine range as values, and
/// the binary prints them. A print in the library would reach the standard
/// error of an editor or an MCP host, where no reader expects it.
#[test]
fn the_library_under_the_shell_prints_nothing_and_decides_no_exit_status() {
    let mut files = Vec::new();
    let mut directories = vec![Path::new(env!("CARGO_MANIFEST_DIR")).join("../api/src")];
    while let Some(directory) = directories.pop() {
        for entry in
            std::fs::read_dir(&directory).unwrap_or_else(|e| panic!("{}: {e}", directory.display()))
        {
            let path = entry.expect("the entry reads").path();
            match path.is_dir() {
                true => directories.push(path),
                false => files.push(path),
            }
        }
    }
    files.sort();
    assert!(!files.is_empty(), "headwater-api has source files");
    let mut found = Vec::new();
    for path in files {
        let text =
            std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        for (index, line) in text.lines().enumerate() {
            if line.trim_start().starts_with("//") {
                continue;
            }
            for word in [
                "print!",
                "println!",
                "ExitCode",
                "io::stdout",
                "io::stderr",
                "dbg!",
                "process::exit",
                "process::abort",
            ] {
                if line.contains(word) {
                    found.push(format!("{}:{} {word}", path.display(), index + 1));
                }
            }
        }
    }
    assert_eq!(found, Vec::<String>::new());
}
