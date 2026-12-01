// SPDX-License-Identifier: Apache-2.0
//! The comment bytes of a source file, and nothing else.
//!
//! [`engine/crates/check/src/fragment.rs`](../../../../engine/crates/check/src/fragment.rs)
//! carried the `//` walk first, as a `#[cfg(test)]`-only primitive that
//! resolves a comment's own Markdown links against the corpus slugger.
//! [`CommentScan`](crate::anchors::CommentScan) is the second reader, and it
//! does not resolve a link: it looks for an identifier-shaped token in the
//! same bytes. `CLAUDE.md`'s rule that no second copy of a rule lives in a
//! script applies to code as much as to prose, so the walk moved here, where
//! both readers can call it, rather than being hand-rolled a second time for
//! a resolver that ships in the binary.
//!
//! # Two syntaxes, and one classifier
//!
//! A file writes its comments in one of two forms, which [`Syntax`] names:
//! `//` and `/* */`, as Rust, C and JavaScript do, or `#`, as shell, Python
//! and YAML do. [`Syntax::of`] decides which from the path and the first
//! line, and [`comment_text`] reads the file in that syntax. The scaffolder
//! (`headwater_scaffold`) and [`CommentScan`](crate::anchors::CommentScan)
//! both call [`Syntax::of`], so one list of extensions decides for both
//! (#2023). Before #2023 the scaffolder held the list, and the resolver read
//! every file as Rust.
//!
//! Neither reader knows what an identifier is. Each gives one output line for
//! each input line, so a reported line number is the line of the source file
//! and needs no second mapping. A caller that looks for a token, or for a
//! marker that spans lines, reads that output.
//!
//! # What a comment is, here
//!
//! A `//` inside a string literal is not a comment, and a raw string's
//! terminator is decided by its own hash count rather than by the first `"`
//! after it. So the `//` reader walks the file byte by byte and tracks the
//! four states that can hide a `//`: a line comment, a block comment (which
//! nests, as Rust allows), a string that may span lines, and a raw string.
//!
//! A `#` opens a comment only at the start of a line or after white space,
//! and only outside a `'…'` or `"…"` string, so `${#x}` and `$#` in shell
//! and `"# X"` in Python are not comments. A `'…'` or `"…"` string ends at the
//! end of its line. A `"""…"""` or `'''…'''` string can span lines, and a
//! Python docstring is one of these, so a docstring is not a comment. The
//! `#` reader does not read a shell here-document or a shell string that
//! spans lines, and a `#` line inside one reads as a comment.

use std::path::Path;

/// The comment syntax of a source file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Syntax {
    /// `//` line comments and `/* */` block comments, read as Rust reads
    /// them. Every file that is not [`Syntax::Hash`] is read this way.
    Slash,
    /// `#` line comments, as shell, Python, Ruby, Perl, R, YAML and TOML
    /// write them.
    Hash,
}

/// The extensions of a file whose language writes its comments with `#`.
/// Compared without regard to case.
pub const HASH_COMMENTED: &[&str] = &[
    "sh", "bash", "zsh", "ksh", "fish", "py", "rb", "pl", "pm", "r", "yml", "yaml", "toml",
];

/// The interpreters, named on a `#!` line, whose language comments with `//`.
///
/// A script with no extension says what it is on its first line alone. Most
/// interpreters named there comment with `#`, and a JavaScript runtime does
/// not, so a `#!/usr/bin/env node` script comments with `//` (#1629).
pub const SLASH_INTERPRETERS: &[&str] = &["node", "nodejs", "deno", "bun", "tsx", "ts-node"];

impl Syntax {
    /// The syntax of the file at `path`, whose first line is `first_line`.
    ///
    /// A file with an extension is decided by the extension alone: one of
    /// [`HASH_COMMENTED`] comments with `#`, and every other does not. So a
    /// `.rs` file that opens `#![no_std]` and a `.js` file that opens with a
    /// `#!` line are both read as files that comment with `//`. A file with
    /// no extension is decided by its first line: a `#!` line that names an
    /// interpreter outside [`SLASH_INTERPRETERS`], or names none, comments
    /// with `#`. A first line that opens `#` and not `#!`, such as
    /// `#include`, decides nothing, and the file is [`Syntax::Slash`].
    ///
    /// This reads no file. The caller passes the first line, or `""` where it
    /// has none.
    pub fn of(path: &str, first_line: &str) -> Syntax {
        if let Some(extension) = Path::new(path).extension() {
            let hashed = extension.to_str().is_some_and(|extension| {
                HASH_COMMENTED
                    .iter()
                    .any(|hashed| hashed.eq_ignore_ascii_case(extension))
            });
            return if hashed { Syntax::Hash } else { Syntax::Slash };
        }
        match first_line.strip_prefix("#!") {
            Some(line)
                if interpreter(line).is_none_or(|name| !SLASH_INTERPRETERS.contains(&name)) =>
            {
                Syntax::Hash
            }
            _ => Syntax::Slash,
        }
    }
}

/// The interpreter a `#!` line names: the file name of its first word, or,
/// where that word is `env`, of the first word after it that is not an
/// option or an assignment.
fn interpreter(line: &str) -> Option<&str> {
    let mut words = line.split_whitespace();
    let program = words.next()?;
    let program = program.rsplit('/').next().unwrap_or(program);
    match program {
        "env" => words
            .find(|word| !word.starts_with('-') && !word.contains('='))
            .map(|word| word.rsplit('/').next().unwrap_or(word)),
        _ => Some(program),
    }
}

/// The comment text of a file in `syntax`, one output line per input line.
///
/// Every non-comment byte becomes nothing, and so do the comment marker and
/// the white space after it. See [`rust_comment_text`] for the `//` reader.
pub fn comment_text(syntax: Syntax, src: &str) -> String {
    match syntax {
        Syntax::Slash => rust_comment_text(src),
        Syntax::Hash => hash_comment_text(src),
    }
}

/// Whether the quote at `chars[at]` opens a string.
///
/// A quote after a letter or a digit is an apostrophe, as in `don't`, and
/// opens nothing, unless the word in front of it is a Python string prefix
/// such as `f`, `r`, `b` or `rb`.
fn opens_string(chars: &[char], at: usize) -> bool {
    let word = chars[..at]
        .iter()
        .rev()
        .take_while(|c| c.is_alphanumeric() || **c == '_')
        .count();
    word == 0
        || (word <= 2
            && chars[at - word..at]
                .iter()
                .all(|c| matches!(c.to_ascii_lowercase(), 'f' | 'r' | 'b' | 'u')))
}

/// The `#` comment text of a file, one output line per input line.
///
/// The module documentation says what a `#` comment is here.
fn hash_comment_text(src: &str) -> String {
    let mut out = String::new();
    let mut triple: Option<char> = None;
    for line in src.lines() {
        let chars: Vec<char> = line.chars().collect();
        let mut quote: Option<char> = None;
        let mut comment: Option<usize> = None;
        let mut i = 0;
        while i < chars.len() {
            let c = chars[i];
            if let Some(q) = triple {
                if c == '\\' {
                    i += 2;
                } else if chars[i..].starts_with(&[q, q, q]) {
                    triple = None;
                    i += 3;
                } else {
                    i += 1;
                }
            } else if let Some(q) = quote {
                if c == '\\' {
                    i += 2;
                } else {
                    if c == q {
                        quote = None;
                    }
                    i += 1;
                }
            } else if c == '#' && (i == 0 || chars[i - 1].is_whitespace()) {
                comment = Some(i);
                break;
            } else if (c == '"' || c == '\'') && opens_string(&chars, i) {
                if chars[i..].starts_with(&[c, c, c]) {
                    triple = Some(c);
                    i += 3;
                } else {
                    quote = Some(c);
                    i += 1;
                }
            } else {
                i += 1;
            }
        }
        if let Some(at) = comment {
            let text: String = chars[at..].iter().collect();
            out.push_str(text.trim_start_matches('#').trim_start());
        }
        out.push('\n');
    }
    out
}

/// Where a comment sits in a Rust source file.
enum State {
    Code,
    Block(usize),
    Str,
    Raw(usize),
}

/// The comment text of a Rust file, one output line per input line. This is
/// the [`Syntax::Slash`] reader, and it reads a C or JavaScript file the same
/// way.
///
/// Every non-comment byte becomes nothing, so a reported line number is the
/// line of the `.rs` file and needs no second mapping. The comment marker and
/// the indentation in front of it go too: a doc comment inside an `impl`
/// block is indented, and a Markdown reader takes four spaces for a code
/// block and stops parsing the links inside it. A resolver that instead scans
/// for a bare identifier token cares about neither, and reads the same output.
pub fn rust_comment_text(src: &str) -> String {
    let mut out = String::new();
    let mut state = State::Code;
    for line in src.lines() {
        let mut comment = String::new();
        let bytes: Vec<char> = line.chars().collect();
        let mut i = 0;
        while i < bytes.len() {
            match state {
                State::Block(depth) => {
                    if bytes[i..].starts_with(&['*', '/']) {
                        state = if depth == 1 {
                            State::Code
                        } else {
                            State::Block(depth - 1)
                        };
                        i += 2;
                    } else if bytes[i..].starts_with(&['/', '*']) {
                        state = State::Block(depth + 1);
                        comment.push_str("/*");
                        i += 2;
                    } else {
                        comment.push(bytes[i]);
                        i += 1;
                    }
                }
                State::Str => {
                    if bytes[i] == '\\' {
                        i += 2;
                    } else if bytes[i] == '"' {
                        state = State::Code;
                        i += 1;
                    } else {
                        i += 1;
                    }
                }
                State::Raw(hashes) => {
                    if bytes[i] == '"'
                        && bytes[i + 1..]
                            .iter()
                            .take(hashes)
                            .filter(|c| **c == '#')
                            .count()
                            == hashes
                    {
                        state = State::Code;
                        i += 1 + hashes;
                    } else {
                        i += 1;
                    }
                }
                State::Code => {
                    if bytes[i..].starts_with(&['/', '/']) {
                        comment.push_str(&bytes[i..].iter().collect::<String>());
                        break;
                    } else if bytes[i..].starts_with(&['/', '*']) {
                        state = State::Block(1);
                        i += 2;
                    } else if bytes[i] == '"' {
                        state = State::Str;
                        i += 1;
                    } else if bytes[i] == 'r'
                        && bytes[i + 1..]
                            .first()
                            .is_some_and(|c| *c == '"' || *c == '#')
                    {
                        let hashes = bytes[i + 1..].iter().take_while(|c| **c == '#').count();
                        if bytes.get(i + 1 + hashes) == Some(&'"') {
                            state = State::Raw(hashes);
                            i += 2 + hashes;
                        } else {
                            i += 1;
                        }
                    } else if bytes[i] == '\'' {
                        // A char literal, or a lifetime. Only the first can
                        // hold a quote, so only the first is consumed.
                        let closes = match bytes.get(i + 1) {
                            Some('\\') => bytes.get(i + 3) == Some(&'\''),
                            Some(_) => bytes.get(i + 2) == Some(&'\''),
                            None => false,
                        };
                        i += if closes {
                            if bytes.get(i + 1) == Some(&'\\') {
                                4
                            } else {
                                3
                            }
                        } else {
                            1
                        };
                    } else {
                        i += 1;
                    }
                }
            }
        }
        let text = comment.trim_start();
        let text = text
            .strip_prefix("///")
            .or_else(|| text.strip_prefix("//!"))
            .or_else(|| text.strip_prefix("//"))
            .unwrap_or(text);
        out.push_str(text.trim_start());
        out.push('\n');
    }
    out
}

#[cfg(test)]
mod tests {
    use super::{comment_text, rust_comment_text, Syntax};

    /// A string literal is not a comment, even where it holds `//`.
    ///
    /// `engine/crates/check/src/fragment.rs`'s `comment_links` module carries
    /// the rest of this walk's behavior, over the corpus this repository
    /// ships and over trees it writes for the purpose, and that coverage
    /// moved with the function rather than being repeated here.
    #[test]
    fn a_string_literal_hides_a_comment_marker() {
        let out = rust_comment_text("let s = \"[a](../../../docs/nope.md)\"; // and\n");
        assert_eq!(out, "and\n");
    }

    /// The `#` reader, one row for each place a `#` can sit. Each row is one
    /// input line and the one output line it gives (#2023).
    #[test]
    fn the_hash_reader_reads_a_hash_comment_and_nothing_else() {
        let rows = [
            // At the start of a line, indented or not.
            ("# X-VER-1", "X-VER-1"),
            ("    # X-VER-1", "X-VER-1"),
            ("## X-VER-1", "X-VER-1"),
            // After code and white space.
            ("x = 1  # X-VER-1", "X-VER-1"),
            ("echo done # X-VER-1", "X-VER-1"),
            // Shell parameter forms, which are not comments.
            ("n=${#x}", ""),
            ("echo $# args", ""),
            ("n=${#x} # X-VER-1", "X-VER-1"),
            // After code with no white space, which shell reads as a word.
            ("echo a#b", ""),
            // Inside a string, which is not a comment.
            ("x = '# X-VER-1'", ""),
            ("x = \"# X-VER-1\"", ""),
            ("x = \"a \\\" # X-VER-1\"", ""),
            ("x = f\"# X-VER-1\"", ""),
            ("x = rb'# X-VER-1'", ""),
            ("x = u\"a # X-VER-1\"", ""),
            // A triple-quoted string closes only on three quotes of its own
            // kind, so one inner quote does not close it.
            ("x = \"\"\"say \"hi\" # X-VER-1\"\"\"", ""),
            ("x = '''it's # X-VER-1'''", ""),
            // After a string closes on the same line.
            ("x = \"# not\" # X-VER-1", "X-VER-1"),
            // An apostrophe in a word opens no string.
            ("echo don't # X-VER-1", "X-VER-1"),
            // A line with no `#` at all.
            ("plain code", ""),
        ];
        for (line, expected) in rows {
            assert_eq!(
                comment_text(Syntax::Hash, &format!("{line}\n")),
                format!("{expected}\n"),
                "{line:?}"
            );
        }
    }

    /// A triple-quoted string spans lines, and a Python docstring is one, so
    /// a `#` line inside it is not a comment. A `'…'` string ends at the end
    /// of its line, so it hides nothing on the next one. Each input line is
    /// one output line, whatever it holds.
    #[test]
    fn the_hash_reader_keeps_one_line_for_each_line() {
        let src = "def f():\n    \"\"\"A docstring.\n    # X-VER-1\n    say \"hi\" # X-VER-4\n    \"\"\"\n    # X-VER-2\nx = 'open\n# X-VER-3\n";
        assert_eq!(
            comment_text(Syntax::Hash, src),
            "\n\n\n\n\nX-VER-2\n\nX-VER-3\n"
        );
        assert_eq!(
            comment_text(Syntax::Hash, src).lines().count(),
            src.lines().count()
        );
    }

    /// The `//` reader is the [`Syntax::Slash`] member, and reads no `#`.
    #[test]
    fn the_slash_syntax_is_the_rust_reader() {
        let src = "# X-VER-1\nfn f() {} // X-VER-2\n";
        assert_eq!(comment_text(Syntax::Slash, src), rust_comment_text(src));
        assert_eq!(comment_text(Syntax::Slash, src), "\nX-VER-2\n");
    }

    /// The classifier: the extension decides first, without regard to case,
    /// and the first line decides for a file with no extension.
    #[test]
    fn the_extension_decides_and_then_the_first_line() {
        let rows = [
            ("tools/probe.sh", "", Syntax::Hash),
            ("tools/config.YAML", "", Syntax::Hash),
            ("tests/test_a.py", "", Syntax::Hash),
            ("Cargo.toml", "", Syntax::Hash),
            ("src/lib.rs", "#![no_std]", Syntax::Slash),
            ("tools/run.js", "#!/usr/bin/env node", Syntax::Slash),
            ("src/widget.c", "", Syntax::Slash),
            ("tools/probe", "#!/bin/sh", Syntax::Hash),
            ("tools/report", "#!/usr/bin/env -S python3 -u", Syntax::Hash),
            ("tools/bare", "#!", Syntax::Hash),
            (
                "tools/serve",
                "#!/usr/bin/env -S node --no-warnings",
                Syntax::Slash,
            ),
            (
                "tools/start",
                "#!/usr/bin/env NODE_ENV=production node",
                Syntax::Slash,
            ),
            ("tools/launch", "#!/opt/bin/deno run", Syntax::Slash),
            ("src/widget", "#include <stdio.h>", Syntax::Slash),
            ("tools/notes", "# A title", Syntax::Slash),
            ("tools/empty", "", Syntax::Slash),
        ];
        for (path, first, expected) in rows {
            assert_eq!(Syntax::of(path, first), expected, "{path} {first:?}");
        }
    }
}
