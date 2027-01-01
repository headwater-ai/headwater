// SPDX-License-Identifier: Apache-2.0
//! A Document-origin check: a page for an adopter that tells them to run a
//! program the consumer surface does not declare.
//!
//! # The decision this implements
//!
//! [HW-DR-0077](../../../../docs/decisions/0077-the-consumer-surface-is-what-an-adopter-receives-runs-and-must-have-installed-and-it-is-a-closed-and-declared-list.md)
//! rules that the consumer surface is a closed list, and clause 1 of its
//! Decision puts "Git, `sh` and the download and unpack tools of the operating
//! system" on it as platform prerequisites that "the surface declares each one
//! by name". The `commands` member of `surface` is that list, and this rule
//! holds the shell blocks of every page on `adopter_documents` against it.
//!
//! The engine names no program of its own. A second list here would be a
//! second copy of a rule, and a corpus with no `commands` member generates no
//! instance, for the reason [`crate::surface`] gives: a list the engine
//! supplies reports zero by construction.
//!
//! # Which blocks it reads
//!
//! A fenced code block whose info string has `sh`, `shell`, `bash` or
//! `console` as its first word, compared exactly, so `SH` and `shell-session`
//! are not read. Over this repository's adopter pages on the day
//! the rule landed, 67 of 70 fenced blocks carried no info string, and most of
//! those were program output, YAML or a file listing. A rule that read an
//! untagged block would report each of them, so the author states which blocks
//! are commands by tagging them, and an untagged or indented block is a stated
//! limit (#1051).
//!
//! # What a command is
//!
//! A line of the block, joined with every line that a trailing `\` continues it
//! onto. The rule reads the first word of the command, and the first word after
//! each `|`, `||`, `&&`, `&` and `;` that no quote encloses. It skips:
//!
//! - a blank line and a line that opens with `#`,
//! - a `$ ` prompt before the command, and in a `console` block every line
//!   that has no prompt, because that line is output,
//! - an assignment such as `NAME=value` before the program,
//! - a reserved word of the shell grammar, such as `if` or `then`, before the
//!   program, and a segment that opens with `for`, `case`, `fi`, `done` or
//!   `esac`, whose words are not a program,
//! - the body of a here-document.
//!
//! A program is compared by the last segment of its path, so `./headwater` and
//! `~/bin/headwater` are `headwater`. A path that opens with a variable or a
//! substitution is compared in the same way, so `$HOME/bin/vale` is `vale`,
//! and it names nothing where the shell reads it as data. A
//! program whose whole word is a variable, such as `$TOOL`, is not read,
//! because the text does not hold its name. A program that another program runs, as
//! `sed` is in `xargs sed`, is not read. The contract states both as limits.

use crate::finding::{Finding, Severity};
use crate::instance::Outcome;
use crate::scope::{DocumentCheck, DocumentView};
use crate::shape::Shape;
use crate::surface::adopter_patterns;
use headwater_doc::body::{BlockKind, Ownership};
use headwater_meta::Pattern;
use std::collections::BTreeMap;

pub const RULE: &str = "surface.command.undeclared";

/// The info strings that mark a block as commands to run. This is the syntax
/// of a Markdown fence, and not a list of programs.
pub(crate) const SHELLS: [&str; 4] = ["sh", "shell", "bash", "console"];

/// The check, generated from the `surface` block of the taxonomy.
pub struct Undeclared {
    adopter_documents: Vec<Pattern>,
    commands: Vec<String>,
}

impl Undeclared {
    /// The generation step. A surface that names no adopter document or no
    /// command generates no instance.
    pub fn over(shape: &Shape) -> Self {
        Undeclared {
            adopter_documents: adopter_patterns(shape),
            commands: shape.surface.commands.clone(),
        }
    }

    fn declared(&self) -> bool {
        !self.adopter_documents.is_empty() && !self.commands.is_empty()
    }

    fn for_an_adopter(&self, path: &str) -> bool {
        self.adopter_documents
            .iter()
            .any(|pattern| pattern.matches(path))
    }
}

impl DocumentCheck for Undeclared {
    const RULE: &'static str = self::RULE;
    /// 2 reports the rest of a block as unreadable once a line ends inside a
    /// quote, a pair of backticks, a `$(` or a `${` (#1135). The first edition read
    /// each line alone and could read a quoted chain as one program. 3 reads
    /// a here-document end word, `$(( ))`, a `\` before a CR and a closer of
    /// the other kind as the shell does, and names the first program inside
    /// `$( )`, backticks, `<( )` and `>( )` (#1135).
    ///
    /// **Edition four, on 2026-12-28 ([#2817](https://github.com/headwater-ai/headwater/issues/2817)).**
    /// The body scan reads the indented second paragraph of a footnote as prose, where it was a code block, and a code span that is the one word of a footnote as code, where it was in no block.
    /// The document, the lock and the rule are all unchanged, so a warm cache from the previous engine would serve the old verdict.
    /// No recorded corpus of `tests/editions.rs` holds a footnote, so this number alone holds the change (HW-OBL-0074).
    ///
    /// **Edition five, on 2027-01-01 ([#2682](https://github.com/headwater-ai/headwater/issues/2682)).**
    /// A path that opens with a variable or a substitution names its program, where the rule was silent.
    /// A blank inside quotes or after a `\` no longer cuts a word, and `>|` is a redirect.
    /// The document, the lock and the rule are all unchanged, so a warm cache from the previous engine would serve the old verdict.
    /// No recorded corpus reaches this rule, so this number alone holds the change (HW-OBL-0074).
    ///
    /// Raise the rule version when a rule's behavior changes.
    const VERSION: u32 = 5;
    const NEEDS_BODY: bool = true;

    fn instantiates(&self, _kind: &str) -> bool {
        self.declared()
    }

    fn selects(&self, path: &str) -> bool {
        self.for_an_adopter(path)
    }

    fn evaluate(&self, view: &DocumentView<'_>) -> Outcome {
        if !self.declared() || !self.for_an_adopter(view.path()) {
            return Outcome::Passed;
        }
        let mut findings = Vec::new();
        for block in view
            .body()
            .map(|body| body.blocks.as_slice())
            .unwrap_or(&[])
        {
            let Some(info) = block.info.as_deref() else {
                continue;
            };
            if block.kind != BlockKind::Code || !SHELLS.contains(&info) {
                continue;
            }
            let Some(first) = block.runs.first() else {
                continue;
            };
            let text: String = block
                .runs
                .iter()
                .filter(|run| run.ownership == Ownership::Code)
                .map(|run| run.text.as_str())
                .collect();
            for (line, read) in programs(&text, info == "console") {
                let (message, remediation) = match read {
                    Read::Unreadable => (
                        "a line of this shell block ends inside a quote, a `$'…'`, a pair of backticks, a `$(`, a `$((`, a `<(`, a `>(` or a `${`, so the rule cannot read the rest of the block (HW-DR-0077)".to_string(),
                        format!(
                            "close the quote, the `$'…'`, the backticks, the `$(`, the `$((`, the `<(`, the `>(` or the `${{` on the line that opens it, or mark the step as a deliberate exception with `<!-- headwater allow={} scope=block reason=accepted_deviation ... -->`",
                            self::RULE
                        ),
                    ),
                    Read::Program(name) => {
                        if self.commands.contains(&name) {
                            continue;
                        }
                        (
                            format!(
                                "a shell block runs `{name}`, and `commands` of the consumer surface does not declare it (HW-DR-0077)"
                            ),
                            format!(
                                "add `{name}` to `surface.commands` if an adopter must have it installed, name a declared command that does this, or mark the step as a deliberate exception with `<!-- headwater allow={} scope=block reason=accepted_deviation ... -->`",
                                self::RULE
                            ),
                        )
                    }
                };
                findings.push(Finding {
                    rule: self::RULE,
                    severity: Severity::Error,
                    obligation: None,
                    path: view.path().to_string(),
                    line: first.span.start.line + line,
                    column: 1,
                    message,
                    remediation,
                    patch: None,
                });
            }
        }
        findings.sort_by_key(|finding| (finding.line, finding.column));
        Outcome::failed(findings)
    }
}

/// What the rule reads at one line of a shell block.
#[derive(Debug, PartialEq, Eq)]
enum Read {
    /// A program that a command runs, by the last segment of its path.
    Program(String),
    /// The rest of the block, from a line that ends inside a quote or a span.
    /// The rule reads nothing after it.
    Unreadable,
}

/// Every program a shell block runs, with the line of the block, counted from
/// zero, that the command holding it starts on.
///
/// Only a trailing `\` outside quotes and comments joins a line to the next.
/// A `\` before a CR joins nothing, because the shell reads it as an escape of
/// the CR. A line that ends inside a quote or a span joins nothing (#1135):
/// the rule reads what the line runs, then reports the rest of the block as
/// unreadable and stops. A checker that joined such a line
/// would have to lex the shell, and each construct it misread would hide the
/// lines after it rather than flag them.
fn programs(text: &str, console: bool) -> Vec<(usize, Read)> {
    let mut found = Vec::new();
    // The joined command so far, and for each line joined into it the byte
    // offset it starts at and its line number.
    let mut command = String::new();
    let mut starts: Vec<(usize, usize)> = Vec::new();
    let mut heredoc: Option<String> = None;
    // What the commands before this one leave open.
    let mut grammar: Vec<Open> = Vec::new();
    // `lines` drops the CR of a CRLF line end. The shell does not: a `\`
    // before it escapes the CR, so it joins nothing.
    let carriage: Vec<bool> = text.split('\n').map(|line| line.ends_with('\r')).collect();
    let lines: Vec<&str> = text.lines().collect();
    for (number, &raw) in lines.iter().enumerate() {
        let later = &lines[number + 1..];
        if let Some(end) = &heredoc {
            if raw.trim() == end {
                heredoc = None;
            }
            continue;
        }
        let continuing = !starts.is_empty();
        let line = match (continuing, console) {
            (true, true) => raw.trim_start().strip_prefix("> ").unwrap_or(raw),
            (true, false) => raw,
            (false, _) => {
                let trimmed = raw.trim_start();
                match (trimmed.strip_prefix("$ "), console) {
                    (Some(rest), _) => {
                        // A prompt opens a command of its own.
                        grammar.clear();
                        rest
                    }
                    (None, true) => continue,
                    (None, false) => raw,
                }
            }
        };
        let trimmed = line.trim();
        if !continuing && (trimmed.is_empty() || trimmed.starts_with('#')) {
            continue;
        }
        starts.push((command.len(), number));
        command.push_str(trimmed);
        let scanned = scan(&command);
        match scanned.open {
            Some(open) if open != '#' => {
                read_command(
                    &scanned,
                    &command,
                    &starts,
                    number,
                    later,
                    &mut grammar,
                    &mut found,
                );
                found.push((number, Read::Unreadable));
                return found;
            }
            None if scanned.continued && !carriage.get(number).copied().unwrap_or(false) => {
                command.pop();
                command.push(' ');
                continue;
            }
            _ => {}
        }
        read_command(
            &scanned,
            &command,
            &starts,
            number,
            later,
            &mut grammar,
            &mut found,
        );
        heredoc = heredoc_end(&command);
        command.clear();
        starts.clear();
    }
    // A last trailing `\` leaves a command the block does not finish. It is
    // still read.
    if let Some(&(_, last)) = starts.last() {
        read_command(
            &scan(&command),
            &command,
            &starts,
            last,
            &[],
            &mut grammar,
            &mut found,
        );
    }
    found
}

/// Push every program of one joined command, each with the line it starts on.
/// `open` is what the block leaves open before the command, and after it.
fn read_command(
    scanned: &Scan,
    command: &str,
    starts: &[(usize, usize)],
    number: usize,
    later: &[&str],
    open: &mut Vec<Open>,
    found: &mut Vec<(usize, Read)>,
) {
    // A substitution is a command line of its own, so what is open around it
    // is not open in it. It never reaches the next line, because a line that
    // ends inside one leaves the rest of the block unreadable.
    let mut inner: BTreeMap<usize, Vec<Open>> = BTreeMap::new();
    for part in &scanned.parts {
        let open = match part.region {
            0 => &mut *open,
            region => inner.entry(region).or_default(),
        };
        if let Some(program) = program_of(command, scanned, part, later, open) {
            let line = starts
                .iter()
                .rev()
                .find(|(start, _)| *start <= part.from)
                .map_or(number, |(_, line)| *line);
            found.push((line, Read::Program(program)));
        }
    }
}

/// A part of a command between two operators that start a new program. An
/// operator inside quotes is part of an argument.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Part {
    from: usize,
    to: usize,
    /// The offset after the opener of the substitution that holds the part,
    /// or 0 where no substitution holds it.
    region: usize,
    /// Whether the operator before the part is inside a `${…}`, where it is
    /// text and starts no program.
    expansion: bool,
    /// Whether the operator before the part ends an arm of a `case`.
    arm: bool,
}

/// What a span of a command is, once it is closed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Span {
    /// `$( )`, `<( )`, `>( )`, `$(( ))`, `${ }` or a pair of backticks. A `/`
    /// in one is not a separator of the path that holds it.
    Substitution,
    /// `' '`, `" "` or `$' '`.
    Quote,
    /// A `\` outside quotes and the character it escapes.
    Escape,
}

impl Span {
    const ALL: [Span; 3] = [Span::Substitution, Span::Quote, Span::Escape];
}

/// A closed span, as a byte range from its opener to the end of its closer.
#[derive(Debug, Clone, Copy)]
struct Hole {
    from: usize,
    to: usize,
    span: Span,
}

/// What one pass over a command finds.
struct Scan {
    /// The parts between the operators that start a new program, in the order
    /// of the offsets.
    parts: Vec<Part>,
    /// Each closed span.
    holes: Vec<Hole>,
    /// Where each span that the command leaves open starts.
    unclosed: Vec<usize>,
    /// What stops the command from ending cleanly: the innermost span still
    /// open (`'`, `"`, `a` for `$'…'`, `` ` ``, `(` for `$(`, `<(` and `>(`,
    /// `m` for `$((`, `p` for a `(` inside `$((`, `{` for `${`), `#` for a
    /// comment, or nothing. Every value but `#` leaves the rest of the block
    /// unreadable.
    open: Option<char>,
    /// The byte offset of the first `<<` outside quotes, comments and
    /// `$(( ))`.
    heredoc: Option<usize>,
    /// Whether the command ends in a `\\` that escapes nothing, outside every
    /// span and comment: the one thing that joins the next line.
    continued: bool,
}

/// Read one command as a shell splits it, with one stack of open spans.
///
/// A single quote, `$'…'`, backticks, a double quote, `$(`, `<(`, `>(`,
/// `$((` and `${` each open a span, and each closes only the span of its own
/// kind at the top of the stack. A `)` inside `${…}` and a `}` inside `$( )`
/// are text, as the shell reads them. `$((` closes on `))`, and a `(` inside
/// it opens a span that a `)` closes. A `<<` inside `$(( ))` is a shift. The
/// first word after `$(`, `<(`, `>(` or an opening backtick names a program.
/// The command around a substitution reads on after its closer, and the
/// substitution is part of the word that holds it, so `FOO=$(pwd) npm ci`
/// runs `npm` as well as `pwd`. Inside single quotes nothing is special but
/// the closing quote. Inside `$'…'` and backticks a backslash escapes the
/// next character and no quote opens. Inside double quotes a backslash
/// escapes, and `$(`, `${` and backticks open. A `#` opens a comment only when
/// no span is open, at the start of the command or after a blank, `;`, `&` or
/// `|`. An operator starts a new program only when no quote is open.
fn scan(command: &str) -> Scan {
    let mut parts: Vec<Part> = Vec::new();
    let mut holes: Vec<Hole> = Vec::new();
    // The part that names the next program. Its end is not known yet.
    let mut part = Part {
        from: 0,
        to: 0,
        region: 0,
        expansion: false,
        arm: false,
    };
    // For each open substitution, the part of the command around it, which
    // resumes after the closer, and where the opener is.
    let mut saved: Vec<(Part, usize)> = Vec::new();
    let mut stack: Vec<char> = Vec::new();
    // Where each span on the stack opens.
    let mut opened: Vec<usize> = Vec::new();
    let mut heredoc = None;
    let mut escaped = false;
    let bytes = command.as_bytes();
    let mut at = 0;
    let mut comment = false;
    while at < bytes.len() {
        let c = bytes[at] as char;
        if escaped {
            escaped = false;
            if !stack.iter().any(|span| matches!(span, '"' | 'a')) {
                holes.push(Hole {
                    from: at - 1,
                    to: at + 1,
                    span: Span::Escape,
                });
            }
            at += 1;
            continue;
        }
        let top = stack.last().copied();
        let quoted = stack.iter().any(|span| matches!(span, '\'' | '"' | 'a'));
        // Inside `$(( ))` and no command inside it, a `<<` is a shift.
        let arithmetic = stack
            .iter()
            .rev()
            .find(|span| matches!(span, 'm' | '(' | '`'))
            == Some(&'m');
        let next = bytes.get(at + 1).copied();
        match (top, c) {
            (Some('\''), '\'') | (Some('a'), '\'') | (Some('"'), '"') => {
                stack.pop();
                holes.push(Hole {
                    from: opened.pop().unwrap_or(at),
                    to: at + 1,
                    span: Span::Quote,
                });
            }
            (Some('`'), '`') | (Some('('), ')') => {
                stack.pop();
                let opener = opened.pop().unwrap_or(at);
                parts.push(Part { to: at, ..part });
                if let Some((outer, _)) = saved.pop() {
                    part = outer;
                }
                holes.push(Hole {
                    from: opener,
                    to: at + 1,
                    span: Span::Substitution,
                });
            }
            (Some('\''), _) => {}
            (Some('a' | '`' | '"' | 'm' | 'p') | None | Some('(' | '{'), '\\') => escaped = true,
            (Some('a'), _) => {}
            (Some('`' | '"' | 'm' | 'p') | None | Some('(' | '{'), '$')
                if next == Some(b'(') && bytes.get(at + 2) == Some(&b'(') =>
            {
                stack.push('m');
                opened.push(at);
                at += 2;
            }
            (Some('`' | '"' | 'm' | 'p') | None | Some('(' | '{'), '$') if next == Some(b'(') => {
                stack.push('(');
                opened.push(at);
                saved.push((part, at));
                part = Part::inside(at + 2);
                at += 1;
            }
            (Some('`' | '"' | 'm' | 'p') | None | Some('(' | '{'), '$') if next == Some(b'{') => {
                stack.push('{');
                opened.push(at);
                at += 1;
            }
            (Some('"' | 'm' | 'p') | None | Some('(' | '{'), '`') => {
                stack.push('`');
                opened.push(at);
                saved.push((part, at));
                part = Part::inside(at + 1);
            }
            (Some('"'), _) => {}
            (None | Some('(' | '{'), '<' | '>') if !quoted && next == Some(b'(') => {
                stack.push('(');
                opened.push(at);
                saved.push((part, at));
                part = Part::inside(at + 2);
                at += 1;
            }
            (None | Some('(' | '{'), '$') if next == Some(b'\'') => {
                stack.push('a');
                opened.push(at);
                at += 1;
            }
            (None | Some('(' | '{' | 'm' | 'p'), '\'' | '"') => {
                stack.push(c);
                opened.push(at);
            }
            (Some('m' | 'p'), '(') => {
                stack.push('p');
                opened.push(at);
            }
            (Some('p'), ')') => {
                stack.pop();
                opened.pop();
            }
            (Some('m'), ')') if next == Some(b')') => {
                stack.pop();
                let opener = opened.pop().unwrap_or(at);
                holes.push(Hole {
                    from: opener,
                    to: at + 2,
                    span: Span::Substitution,
                });
                at += 1;
            }
            (Some('{'), '}') => {
                stack.pop();
                let opener = opened.pop().unwrap_or(at);
                holes.push(Hole {
                    from: opener,
                    to: at + 1,
                    span: Span::Substitution,
                });
            }
            (None, '#')
                if at == 0 || matches!(bytes[at - 1], b' ' | b'\t' | b';' | b'&' | b'|') =>
            {
                comment = true;
                break;
            }
            (None | Some('(' | '{'), '<')
                if !quoted && !arithmetic && heredoc.is_none() && next == Some(b'<') =>
            {
                heredoc = Some(at);
                at += 1;
            }
            (None | Some('(' | '{' | '`'), '|' | '&' | ';') if !quoted => {
                // `>&`, `&>` and `>|` redirect a stream and start no program.
                // The `>` of `\>|` is escaped, so the `|` there is a pipe.
                let after = at > 0 && bytes[at - 1] == b'>';
                let redirect = match c {
                    '&' => after || next == Some(b'>'),
                    '|' => {
                        after
                            && !holes
                                .last()
                                .is_some_and(|hole| hole.to == at && hole.span == Span::Escape)
                    }
                    _ => false,
                };
                if !redirect {
                    parts.push(Part { to: at, ..part });
                    let operator = at;
                    while at + 1 < bytes.len() && matches!(bytes[at + 1], b'|' | b'&' | b';') {
                        at += 1;
                    }
                    let operator = &command[operator..=at];
                    part = Part {
                        from: at + 1,
                        to: 0,
                        region: part.region,
                        expansion: top == Some('{'),
                        arm: operator.contains(";;") || operator.contains(";&"),
                    };
                }
            }
            _ => {}
        }
        at += 1;
    }
    let end = at.min(bytes.len());
    parts.push(Part { to: end, ..part });
    // A substitution left open ends each part around it at its opener.
    for (outer, opener) in saved {
        parts.push(Part {
            to: opener,
            ..outer
        });
    }
    parts.sort_unstable();
    Scan {
        parts,
        holes,
        unclosed: opened,
        open: if comment {
            Some('#')
        } else {
            stack.last().copied()
        },
        heredoc,
        continued: !comment && escaped && stack.is_empty(),
    }
}

impl Part {
    /// The first part of the substitution whose text starts at `from`.
    fn inside(from: usize) -> Part {
        Part {
            from,
            to: 0,
            region: from,
            expansion: false,
            arm: false,
        }
    }
}

impl Scan {
    /// Whether `at` is in a closed span of a kind that `kinds` names. A span
    /// that opens before `since` holds the text around it too, and does not
    /// count.
    fn held(&self, at: usize, since: usize, kinds: &[Span]) -> bool {
        self.holes.iter().any(|hole| {
            since <= hole.from && hole.from <= at && at < hole.to && kinds.contains(&hole.span)
        })
    }

    /// The next word of a part from `at` on, as a byte range. A blank inside a
    /// closed substitution is part of the word, so `FOO=$(pwd -P)` is one
    /// word. A blank in quotes or after a `\` is part of it too, unless `cut`.
    fn word(&self, command: &str, part: &Part, at: usize, cut: bool) -> Option<(usize, usize)> {
        let text = &command[at..part.to];
        let from = part.to - text.trim_start().len();
        if from == part.to {
            return None;
        }
        // The elements of an array on the line that opens it are data too.
        let cut = cut || array_opener(&command[from..part.to]).is_some();
        let blank = |c: char, at: usize| {
            c.is_whitespace()
                && !self.holes.iter().any(|hole| {
                    part.from <= hole.from
                        && hole.to <= part.to
                        && hole.from <= at
                        && at < hole.to
                        && (!cut || hole.span == Span::Substitution)
                })
        };
        let to = command[from..part.to]
            .char_indices()
            .find(|&(offset, c)| blank(c, from + offset))
            .map_or(part.to, |(offset, _)| from + offset);
        Some((from, to))
    }
}

/// A construct of the shell grammar that a command leaves open. The words in
/// most of them are data and name no program.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Open {
    /// `NAME=(`, to its `)`, with the count of `(` open inside it.
    Array(usize),
    /// `((`, to its `))`, with the count of `(` open after the first.
    Arithmetic(usize),
    /// `[[`, to `]]`.
    Test,
    /// Any other `(`. `group` is true for one that opens a subshell, after
    /// which a reserved word can stand, as in `if (a) then`.
    Paren { group: bool },
    /// `case`, to `esac`, where the pattern of an arm comes next. `fresh` is
    /// true before the first character of the pattern, where a `(` is not part
    /// of it.
    Pattern { fresh: bool, depth: usize },
    /// `case`, to `esac`, after the `)` of a pattern.
    Arm,
}

impl Open {
    /// The start of an arm.
    const PATTERN: Open = Open::Pattern {
        fresh: true,
        depth: 0,
    };
}

/// Whether a word that starts here is data, so that a path in it is not run.
fn is_data(open: &[Open]) -> bool {
    matches!(
        open.last(),
        Some(Open::Array(_) | Open::Arithmetic(_) | Open::Test | Open::Pattern { .. })
    )
}

/// What one word does to the grammar around it.
struct Step {
    /// Whether a reserved word can stand after it.
    first: bool,
    /// Whether the word itself is data: it opens a `((`, or it holds a `)`
    /// that closes nothing, as a pattern does in the part of a `case` that the
    /// block shows without its first line.
    data: bool,
}

/// Move `open` over one word of a part. `first` says whether a reserved word
/// can stand there. A character in a closed span moves nothing.
fn step(
    command: &str,
    scanned: &Scan,
    part: &Part,
    (from, to): (usize, usize),
    first: bool,
    later: &[&str],
    open: &mut Vec<Open>,
) -> Step {
    let word = &command[from..to];
    let was_data = is_data(open);
    let mut data = false;
    // Whether a construct or the pattern of an arm ends in this word.
    let mut closed = false;
    // Whether only a `(` of a subshell is before `at` in the word.
    let mut begins = true;
    let mut at = from;
    while let Some(c) = command[at..to].chars().next() {
        let held = scanned.held(at, part.region, &Span::ALL);
        if begins && !held {
            let rest = &command[at..to];
            let first = first || closed;
            // A `)` or a redirect ends a reserved word with no blank before
            // it, as in `(… esac)` and `esac>log`.
            let name = rest.split([')', '<', '>']).next().unwrap_or(rest);
            let mut length = 0;
            match open.last() {
                Some(Open::Test) if name == "]]" => {
                    open.pop();
                    closed = true;
                    length = 2;
                }
                Some(Open::Pattern { fresh: true, .. } | Open::Arm) if first && name == "esac" => {
                    open.pop();
                    closed = true;
                    length = 4;
                }
                Some(Open::Pattern { .. }) if rest == "in" => {
                    open.pop();
                    open.push(Open::PATTERN);
                    return Step { first: true, data };
                }
                _ if is_data(open) => {}
                _ if rest.starts_with("((") && is_arithmetic(&command[at + 2..], later) => {
                    open.push(Open::Arithmetic(1));
                    data = true;
                    length = 2;
                }
                _ if first && name == "[[" => {
                    open.push(Open::Test);
                    length = 2;
                }
                _ if first && name == "case" => {
                    open.push(Open::Pattern {
                        fresh: false,
                        depth: 0,
                    });
                    length = 4;
                }
                _ => {
                    if let Some(opener) = array_opener(rest) {
                        open.push(Open::Array(0));
                        length = opener;
                    }
                }
            }
            if length > 0 {
                begins = false;
                at += length;
                continue;
            }
        }
        at += c.len_utf8();
        if held {
            begins = false;
            if let Some(Open::Pattern { fresh, .. }) = open.last_mut() {
                *fresh = false;
            }
            continue;
        }
        match (open.last_mut(), c) {
            (Some(Open::Array(depth) | Open::Arithmetic(depth)), '(') => *depth += 1,
            (Some(Open::Array(depth) | Open::Arithmetic(depth)), ')') if *depth > 0 => *depth -= 1,
            (Some(Open::Array(_)), ')') => {
                open.pop();
            }
            (Some(Open::Arithmetic(_) | Open::Paren { group: true }), ')') => {
                open.pop();
                closed = true;
            }
            (Some(Open::Paren { group: false }), ')') => {
                open.pop();
                // A function definition: its body can follow in the word.
                if command[..at].ends_with("()") {
                    closed = true;
                    begins = true;
                    continue;
                }
            }
            (Some(Open::Array(_) | Open::Arithmetic(_) | Open::Test), _) => {}
            (Some(Open::Pattern { depth: 0, .. }), ')') => {
                open.pop();
                open.push(Open::Arm);
                closed = true;
            }
            (Some(Open::Pattern { fresh, depth }), _) => {
                match c {
                    '(' if !*fresh => *depth += 1,
                    ')' => *depth -= 1,
                    _ => {}
                }
                *fresh = false;
            }
            (_, '(') => {
                open.push(Open::Paren {
                    group: begins && (first || closed),
                });
                continue;
            }
            (_, ')') => data = true,
            _ => {}
        }
        begins = false;
    }
    let bare = word.trim_start_matches(['(', '{']);
    Step {
        first: closed
            || (!was_data
                && (word == "{"
                    || (first
                        && (is_prefix(bare)
                            || matches!(
                                bare,
                                // `-p` and `--` are the options of `time`.
                                "-p" | "--" | "function" | "coproc" | "fi" | "done" | "}"
                            ))))),
        data,
    }
}

/// Whether the `((` before `text` opens arithmetic. As the shell does, it finds
/// the `)` that closes the second `(` and asks whether a `)` is next to it. With
/// none there, the two open two subshells. `later` holds the lines after the
/// command. A `((` that nothing closes is read as arithmetic, so that no path
/// after it names a program.
fn is_arithmetic(text: &str, later: &[&str]) -> bool {
    let mut chars = text.chars().chain(
        later
            .iter()
            .flat_map(|line| "\n".chars().chain(line.chars())),
    );
    let mut quote = None;
    let mut depth = 0_usize;
    while let Some(c) = chars.next() {
        match (quote, c) {
            (Some(open), _) if c == open => quote = None,
            (Some('\''), _) => {}
            (_, '\\') => {
                chars.next();
            }
            (None, '\'' | '"' | '`') => quote = Some(c),
            (None, '(') => depth += 1,
            (None, ')') if depth == 0 => return chars.next() == Some(')'),
            (None, ')') => depth -= 1,
            _ => {}
        }
    }
    true
}

/// The program a part runs, by the last segment of its path, if it names one.
/// It moves `open` over every word of the part.
fn program_of(
    command: &str,
    scanned: &Scan,
    part: &Part,
    later: &[&str],
    open: &mut Vec<Open>,
) -> Option<String> {
    if part.arm && open.last() == Some(&Open::Arm) {
        open.pop();
        open.push(Open::PATTERN);
    }
    // `Some` once a word settles what the part runs.
    let mut program: Option<Option<String>> = None;
    let mut first = true;
    // Whether the word before is `function` or `coproc`, so this one can be a
    // name with a compound command after it.
    let mut names = false;
    let mut at = part.from;
    while let Some((from, to)) = scanned.word(command, part, at, is_data(open)) {
        let data = is_data(open);
        let step = step(command, scanned, part, (from, to), first, later, open);
        first = step.first || names;
        names = matches!(&command[from..to], "function" | "coproc");
        at = to;
        if program.is_some() {
            continue;
        }
        let word = command[from..to].trim_start_matches(['(', '{']);
        if is_prefix(word) || is_assignment(word) {
            continue;
        }
        program = Some(match word {
            "for" | "case" | "select" | "fi" | "done" | "esac" | "}" | ")" | "in" => None,
            _ => name_of(command, scanned, part, (from, to), data || step.data),
        });
    }
    program.flatten()
}

/// A word that can stand before the program of a command.
fn is_prefix(word: &str) -> bool {
    matches!(
        word,
        "" | "!" | "if" | "then" | "else" | "elif" | "while" | "until" | "do" | "time"
    )
}

/// The name of the program that a word runs: the text after the last `/` that
/// no substitution holds. A word that opens with `$` names a program only when
/// it has such a `/` and it is not `data`.
fn name_of(
    command: &str,
    scanned: &Scan,
    part: &Part,
    (from, to): (usize, usize),
    data: bool,
) -> Option<String> {
    let substitution = |at: usize| scanned.held(at, part.from, &[Span::Substitution]);
    // The word without the quotes and the closers of a group around it.
    let trim = |mut from: usize, mut to: usize| {
        while from < to && command[from..].starts_with(['"', '\'', ')', '}']) {
            from += 1;
        }
        while from < to
            && (command[..to].ends_with(['"', '\''])
                || (command[..to].ends_with([')', '}']) && !substitution(to - 1)))
        {
            to -= 1;
        }
        (from, to)
    };
    let grouped = command[from..to].trim_start_matches(['(', '{']).len();
    let (from, mut to) = trim(to - grouped, to);
    // A word that opens with `#` is text inside a span, where no comment
    // opens, and it names no program.
    if from == to || command[from..].starts_with(['<', '>', '#']) {
        return None;
    }
    let variable = command[from..].starts_with('$');
    if variable {
        // A span that the line leaves open in the word hides where it ends.
        let cut = scanned.unclosed.iter().any(|&at| {
            // The quote before the `$` opens the word.
            part.from <= at && at <= to && from <= at + 1
        });
        if data || part.expansion || cut {
            return None;
        }
        // A redirect ends the word with no blank before it.
        to = command[from..to]
            .char_indices()
            .map(|(offset, c)| (from + offset, c))
            .find(|&(at, c)| matches!(c, '<' | '>') && !scanned.held(at, part.from, &Span::ALL))
            .map_or(to, |(at, _)| at);
    }
    let slash = command[from..to]
        .char_indices()
        .map(|(offset, c)| (from + offset, c))
        .rfind(|&(at, c)| c == '/' && !substitution(at));
    if variable && slash.is_none() {
        return None;
    }
    let (from, to) = trim(slash.map_or(from, |(at, _)| at + 1), to);
    if variable && from == to {
        return None;
    }
    // The name without the `\` before each blank in it.
    let mut name = String::new();
    let mut rest = command[from..to].char_indices().peekable();
    while let Some((offset, c)) = rest.next() {
        let escapes = c == '\\'
            && rest.peek().is_some_and(|(_, next)| next.is_whitespace())
            && scanned.held(from + offset, part.from, &[Span::Escape]);
        if !escapes {
            name.push(c);
        }
    }
    Some(name)
}

/// The length of the `NAME=(` or `NAME+=(` that a word opens with.
fn array_opener(word: &str) -> Option<usize> {
    let (name, _) = word.split_once("=(")?;
    is_name(name.strip_suffix('+').unwrap_or(name)).then_some(name.len() + 2)
}

fn is_assignment(word: &str) -> bool {
    word.split_once('=').is_some_and(|(name, _)| is_name(name))
}

fn is_name(name: &str) -> bool {
    let mut chars = name.chars();
    chars
        .next()
        .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
}

/// The word that ends a here-document this command opens, if it opens one.
/// A `<<` inside quotes or in a comment opens none.
fn heredoc_end(command: &str) -> Option<String> {
    let at = scan(command).heredoc?;
    let rest = &command[at + 2..];
    if rest.starts_with('<') {
        return None;
    }
    let rest = rest.strip_prefix('-').unwrap_or(rest).trim_start();
    // The shell removes quotes and each backslash from the word. A `$'…'`
    // quotes as `'…'` does, and an unquoted blank or operator ends the word.
    let mut word = String::new();
    let mut quote: Option<char> = None;
    let mut chars = rest.chars().peekable();
    while let Some(c) = chars.next() {
        match (quote, c) {
            (Some(q), _) if c == q => quote = None,
            (Some('"'), '\\') => {
                if let Some(escaped) = chars.next() {
                    word.push(escaped);
                }
            }
            (Some(_), _) => word.push(c),
            (None, '\'' | '"') => quote = Some(c),
            (None, '$') if chars.peek() == Some(&'\'') => {}
            (None, '\\') => {
                if let Some(escaped) = chars.next() {
                    word.push(escaped);
                }
            }
            (None, _)
                if c.is_whitespace() || matches!(c, ';' | '|' | '&' | '(' | ')' | '<' | '>') =>
            {
                break;
            }
            (None, _) => word.push(c),
        }
    }
    (!word.is_empty()).then_some(word)
}

#[cfg(test)]
mod tests {
    use super::{is_arithmetic, programs, Read, Undeclared};
    use headwater_meta::Pattern;

    // The second rule that selects a page through `adopter_documents` (#2010).
    // It selects through the same memoized matcher as the first, so a hostile
    // glob returns in bounded time here too.
    #[test]
    fn an_adopter_glob_selects_a_page_and_a_hostile_one_returns_in_bounded_time() {
        let check = Undeclared {
            adopter_documents: [
                "docs/tutorials/**".to_string(),
                format!("docs/{}nomatch", "**/x/".repeat(20)),
            ]
            .iter()
            .map(|glob| Pattern::new(glob))
            .collect(),
            commands: vec!["headwater".into()],
        };
        let started = std::time::Instant::now();
        assert!(check.for_an_adopter("docs/tutorials/a/b.md"));
        assert!(!check.for_an_adopter("docs/how-to/b.md"));
        assert!(!check.for_an_adopter(&format!("docs/{}file.md", "x/".repeat(39))));
        assert!(started.elapsed() < std::time::Duration::from_secs(1));
    }

    fn names(text: &str, console: bool) -> Vec<(usize, String)> {
        programs(text, console)
            .into_iter()
            .map(|(line, read)| match read {
                Read::Program(name) => (line, name),
                Read::Unreadable => (line, UNREADABLE.to_string()),
            })
            .collect()
    }

    /// What `names` writes for a remainder the rule cannot read.
    const UNREADABLE: &str = "<unreadable>";

    fn pairs(list: &[(usize, &str)]) -> Vec<(usize, String)> {
        list.iter().map(|(l, n)| (*l, n.to_string())).collect()
    }

    #[test]
    fn a_prompt_a_comment_and_a_blank_line_are_skipped() {
        assert_eq!(
            names("# set up\n\n$ headwater check\nFOO=1 git init\n", false),
            pairs(&[(2, "headwater"), (3, "git")])
        );
    }

    #[test]
    fn every_program_of_a_pipeline_is_read_and_a_quoted_bar_is_not_an_operator() {
        let block = "grep -rlZ -E 'a|b' docs \\\n  | xargs -0 sed -i \\\n      -e 's#a#b#g'\n";
        assert_eq!(names(block, false), pairs(&[(0, "grep"), (1, "xargs")]));
        assert_eq!(
            names("cd x && make; ls | wc -l 2>&1\n", false),
            pairs(&[(0, "cd"), (0, "make"), (0, "ls"), (0, "wc")])
        );
    }

    #[test]
    fn a_console_block_reads_only_prompted_lines() {
        assert_eq!(
            names("$ headwater check\nwrote x\n0 findings\n", true),
            pairs(&[(0, "headwater")])
        );
    }

    #[test]
    fn grammar_and_a_heredoc_body_are_not_programs() {
        let block = "if headwater check; then\n  echo ok\nfi\ncat > x <<'EOF'\nrm -rf /\nEOF\nfor f in a b; do tar x; done\n";
        assert_eq!(
            names(block, false),
            pairs(&[(0, "headwater"), (1, "echo"), (3, "cat"), (6, "tar")])
        );
    }

    /// Rule 1 (#1135): a line that ends inside a quote joins nothing. The
    /// rule reads what the line runs before the quote and reports the rest of
    /// the block as unreadable, so the chain after the quote is flagged rather
    /// than hidden.
    #[test]
    fn a_quote_open_at_the_end_of_a_line_leaves_the_rest_of_the_block_unreadable() {
        let block = "printf 'a\nheadwater check' && echo RAN-2 && printf 'b'\n";
        assert_eq!(
            names(block, false),
            pairs(&[(0, "printf"), (0, UNREADABLE)])
        );
        assert_eq!(
            names("echo ok\nprintf \"a\nnpm install\n", false),
            pairs(&[(0, "echo"), (1, "printf"), (1, UNREADABLE)])
        );
    }

    /// Rule 1: an open `$'…'`, an open pair of backticks and an unclosed `$(`
    /// leave the rest of the block unreadable in the same way.
    #[test]
    fn every_open_span_leaves_the_rest_of_the_block_unreadable() {
        assert_eq!(
            names("printf $'a\nheadwater check' && echo RAN\n", false),
            pairs(&[(0, "printf"), (0, UNREADABLE)])
        );
        assert_eq!(
            names("echo `date\nnpm install\n", false),
            pairs(&[(0, "echo"), (0, "date"), (0, UNREADABLE)])
        );
        assert_eq!(
            names("echo $(date\nnpm install\n", false),
            pairs(&[(0, "echo"), (0, "date"), (0, UNREADABLE)])
        );
    }

    /// Rule 1: a quote the block never closes is flagged.
    #[test]
    fn a_quote_the_block_never_closes_is_flagged() {
        assert_eq!(
            names("echo ok && npm install '\n", false),
            pairs(&[(0, "echo"), (0, "npm"), (0, UNREADABLE)])
        );
    }

    /// Rule 2: a trailing `\` joins the next line, and one in a comment does
    /// not.
    #[test]
    fn a_trailing_backslash_joins_and_one_in_a_comment_does_not() {
        assert_eq!(
            names("headwater check \\\n  && npm install\n", false),
            pairs(&[(0, "headwater"), (1, "npm")])
        );
        assert_eq!(
            names("headwater check # note \\\nnpm install\n", false),
            pairs(&[(0, "headwater"), (1, "npm")])
        );
        // An escaped backslash at the end of a line is a literal backslash,
        // and it joins nothing (X4 of the third verify).
        assert_eq!(
            names("echo a\\\\\nnpm ci\n", false),
            pairs(&[(0, "echo"), (1, "npm")])
        );
    }

    /// Rule 3 (#1135): inside `$'…'` a backslash escapes the next character,
    /// so `\'` does not close the quote.
    #[test]
    fn a_backslash_escapes_a_quote_inside_an_ansi_c_quote() {
        assert_eq!(
            names("printf $'\\'' && echo RAN-3\n", false),
            pairs(&[(0, "printf"), (0, "echo")])
        );
    }

    /// Rule 3: a quote inside backticks on one line opens nothing.
    #[test]
    fn a_quote_inside_backticks_opens_nothing() {
        assert_eq!(
            names("echo `echo it's` && npm install\nnpm ci\n", false),
            pairs(&[(0, "echo"), (0, "echo"), (0, "npm"), (1, "npm")])
        );
    }

    /// Rule 4: a `#` after a blank, `;`, `&` or `|` opens a comment, so an
    /// apostrophe in it opens nothing and the comment is no program.
    #[test]
    fn a_hash_after_a_blank_or_an_operator_opens_a_comment() {
        assert_eq!(
            names("headwater check # it's here\nnpm install\n", false),
            pairs(&[(0, "headwater"), (1, "npm")])
        );
        assert_eq!(
            names("echo a &&# it's\nnpm install\n", false),
            pairs(&[(0, "echo"), (1, "npm")])
        );
    }

    /// Rule 4: a `#` after `)`, `<` or `>` is part of a word. So the chain
    /// after `$(date)#x` is read, and an apostrophe after `)#` is flagged.
    #[test]
    fn a_hash_after_a_parenthesis_or_a_redirect_is_part_of_a_word() {
        assert_eq!(
            names("echo $(date)#x && npm install\n", false),
            pairs(&[(0, "echo"), (0, "date"), (0, "npm")])
        );
        assert_eq!(
            names("(echo a)#'\nnpm install\n", false),
            pairs(&[(0, "echo"), (0, UNREADABLE)])
        );
        assert_eq!(
            names("echo hi >#it's\nnpm install\n", false),
            pairs(&[(0, "echo"), (0, UNREADABLE)])
        );
    }

    /// Rule 5: a `<<` inside quotes or in a comment opens no here-document,
    /// and an apostrophe in a here-document body is not read.
    #[test]
    fn a_heredoc_opens_only_outside_quotes_and_comments() {
        assert_eq!(
            names("printf '<<EOF' && echo hi\nnpm install\n", false),
            pairs(&[(0, "printf"), (0, "echo"), (1, "npm")])
        );
        assert_eq!(
            names("echo hi # see <<EOF\nnpm install\n", false),
            pairs(&[(0, "echo"), (1, "npm")])
        );
        assert_eq!(
            names("cat <<'EOF'\ndon't\nEOF\nnpm install && echo RAN\n", false),
            pairs(&[(0, "cat"), (3, "npm"), (3, "echo")])
        );
    }

    /// A `$(` inside double quotes opens a span of its own, so a double quote
    /// inside it is a quote of its own and the apostrophe in that quote opens
    /// nothing. The line closes cleanly and the chain after it is read (M4).
    #[test]
    fn a_double_quote_inside_a_quoted_substitution_is_a_quote_of_its_own() {
        assert_eq!(
            names("echo \"$(echo \"it's\")\" && npm install\nnpm ci\n", false),
            pairs(&[(0, "echo"), (0, "echo"), (0, "npm"), (1, "npm")])
        );
    }

    /// Inside `${…}` a `#` is literal and opens no comment, so the chain
    /// after the expansion is read (P1e, X1, X2 of the third verify).
    #[test]
    fn a_hash_inside_a_parameter_expansion_opens_no_comment() {
        assert_eq!(
            names("echo ${x:-a #b} && npm ci\n", false),
            pairs(&[(0, "echo"), (0, "npm")])
        );
        assert_eq!(
            names("git log ${x:-a #b} && npm ci\n", false),
            pairs(&[(0, "git"), (0, "npm")])
        );
        assert_eq!(
            names("echo ${x// #/-} && npm ci\n", false),
            pairs(&[(0, "echo"), (0, "npm")])
        );
    }

    /// Rule 1: a line that ends with a `${` still open leaves the rest of
    /// the block unreadable, and so does a comment inside an open `$(`.
    #[test]
    fn an_open_expansion_or_a_comment_inside_an_open_substitution_is_flagged() {
        assert_eq!(
            names("echo ${x:-a\nnpm ci\n", false),
            pairs(&[(0, "echo"), (0, UNREADABLE)])
        );
        assert_eq!(
            names("x=$(ls # c\nnpm ci\n", false),
            pairs(&[(0, "ls"), (0, UNREADABLE)])
        );
    }

    /// The open spans are one stack. A `}` inside a `$( )` does not close the
    /// `${` around it, and a `)` inside `${…}` does not close a `$(` around
    /// it: each is text (W1 of the fourth verify of #1195).
    #[test]
    fn a_closer_that_does_not_match_the_innermost_span_is_text() {
        assert_eq!(
            names("echo ${x:-$(echo }) #c} && npm ci\nnpm i\n", false),
            pairs(&[(0, "echo"), (0, "echo"), (0, "npm"), (1, "npm")])
        );
        assert_eq!(
            names("echo $(echo ${x:-a)}) #c && npm ci\nnpm i\n", false),
            pairs(&[(0, "echo"), (0, "echo"), (1, "npm")])
        );
    }

    /// A span closed by its own kind is read through: after `$(echo a)` the
    /// `${` is still open, so ` #c` is part of the word and the chain is read.
    #[test]
    fn a_span_closed_by_its_own_kind_reads_on() {
        assert_eq!(
            names("echo ${x:-$(echo a) #c} && npm ci\n", false),
            pairs(&[(0, "echo"), (0, "echo"), (0, "npm")])
        );
        assert_eq!(
            names("echo \"a)\" && npm ci\n", false),
            pairs(&[(0, "echo"), (0, "npm")])
        );
        assert_eq!(
            names("{ echo a; } #c && npm ci\nnpm i\n", false),
            pairs(&[(0, "echo"), (1, "npm")])
        );
    }

    /// An operator inside backticks starts a new program, as it does on
    /// `main`, so the rule reads it.
    #[test]
    fn an_operator_inside_backticks_starts_a_program() {
        assert_eq!(
            names("echo `a && npm ci`\n", false),
            pairs(&[(0, "echo"), (0, "a"), (0, "npm")])
        );
    }

    /// The decisive case of #1135: a backslash in the end word is removed, as
    /// the shell removes it, so the body ends at `EOF` and the command after it
    /// is read. Before the fix the end word was `\EOF`, and every later line of
    /// the block was skipped as body.
    #[test]
    fn a_backslash_in_a_heredoc_end_word_is_removed() {
        assert_eq!(
            names("cat <<\\EOF\nbody\nEOF\nnpm ci\n", false),
            pairs(&[(0, "cat"), (3, "npm")])
        );
        assert_eq!(
            names("cat <<E\\OF\nx\nEOF\nnpm ci\n", false),
            pairs(&[(0, "cat"), (3, "npm")])
        );
    }

    /// A redirect attached to the end word is not part of it, and `$'…'`
    /// quotes the end word as `'…'` does.
    #[test]
    fn a_heredoc_end_word_stops_at_a_redirect_and_reads_an_ansi_c_quote() {
        assert_eq!(
            names("cat <<EOF>out.yml\nbody\nEOF\nnpm ci\n", false),
            pairs(&[(0, "cat"), (3, "npm")])
        );
        assert_eq!(
            names("cat <<$'EOF'\nx\nEOF\nnpm ci\n", false),
            pairs(&[(0, "cat"), (3, "npm")])
        );
    }

    /// A `<<` inside `$(( ))` is a shift and opens no here-document, and
    /// `$(( ))` closes on its own `))`.
    #[test]
    fn a_shift_inside_arithmetic_opens_no_heredoc() {
        assert_eq!(
            names("echo $((1<<2))\nnpm ci\n", false),
            pairs(&[(0, "echo"), (1, "npm")])
        );
        assert_eq!(
            names("echo $(( (1<<2) | 3 )) && npm ci\n", false),
            pairs(&[(0, "echo"), (0, "npm")])
        );
        assert_eq!(
            names("echo $((1\nnpm ci\n", false),
            pairs(&[(0, "echo"), (0, UNREADABLE)])
        );
    }

    /// A `\` before a CR does not join the next line: the shell reads the
    /// backslash as an escape of the CR. So in a block with CRLF line ends the
    /// next line is a command of its own.
    #[test]
    fn a_backslash_before_a_carriage_return_joins_nothing() {
        assert_eq!(
            names("echo a \\\r\nnpm ci\r\n", false),
            pairs(&[(0, "echo"), (1, "npm")])
        );
        assert_eq!(names("echo a \\\nnpm ci\n", false), pairs(&[(0, "echo")]));
    }

    /// A `)` inside `${…}` and a `}` inside `$( )` are text, as the shell reads
    /// them, so each of the four shapes the fifth verify of #1195 found reads
    /// on.
    #[test]
    fn a_closer_of_the_other_kind_is_text() {
        assert_eq!(
            names("echo ${x:-)} && npm ci\nnpm i\n", false),
            pairs(&[(0, "echo"), (0, "npm"), (1, "npm")])
        );
        assert_eq!(
            names("echo \"$(echo })\" && npm ci\nnpm i\n", false),
            pairs(&[(0, "echo"), (0, "echo"), (0, "npm"), (1, "npm")])
        );
        assert_eq!(
            names("echo ${x:-$((1))} && npm ci\nnpm i\n", false),
            pairs(&[(0, "echo"), (0, "npm"), (1, "npm")])
        );
        assert_eq!(
            names("echo $(echo \"$(echo })\") && npm ci\nnpm i\n", false),
            pairs(&[
                (0, "echo"),
                (0, "echo"),
                (0, "echo"),
                (0, "npm"),
                (1, "npm")
            ])
        );
    }

    /// A `}` does not close a `$(`. If any closer closed any span, the `}`
    /// would close the `$(`, the `)` would close the `${`, and ` #c} && npm
    /// ci` would be a comment that hides `npm`.
    #[test]
    fn a_brace_does_not_close_a_substitution() {
        assert_eq!(
            names("echo ${x:-$(echo }) #c} && npm ci\n", false),
            pairs(&[(0, "echo"), (0, "echo"), (0, "npm")])
        );
        assert_eq!(
            names("echo $(echo }) && npm ci\n", false),
            pairs(&[(0, "echo"), (0, "echo"), (0, "npm")])
        );
        // The program after an assignment that holds the substitution is read
        // only if the `}` leaves the `$(` open (second veto of PR #1217).
        assert_eq!(
            names("FOO=$(echo }) npm ci\n", false),
            pairs(&[(0, "npm"), (0, "echo")])
        );
        assert_eq!(
            names("FOO=${x:-$(echo })} npm ci\n", false),
            pairs(&[(0, "npm"), (0, "echo")])
        );
    }

    /// A substitution inside an assignment before a program leaves the program
    /// read: the command around the substitution reads on after its closer
    /// (first veto of PR #1217). A substitution with a blank in it stays
    /// part of one word.
    #[test]
    fn a_substitution_in_an_assignment_does_not_hide_the_program() {
        assert_eq!(
            names("FOO=$(pwd) npm ci\n", false),
            pairs(&[(0, "npm"), (0, "pwd")])
        );
        assert_eq!(
            names("FOO=`pwd` npm ci\n", false),
            pairs(&[(0, "npm"), (0, "pwd")])
        );
        assert_eq!(
            names("PATH=$(pwd)/bin:$PATH headwater check\n", false),
            pairs(&[(0, "headwater"), (0, "pwd")])
        );
        assert_eq!(
            names("FOO=$(echo a b) BAR=${x:-c d} npm ci\n", false),
            pairs(&[(0, "npm"), (0, "echo")])
        );
    }

    /// The text after the closer of a substitution is an argument of the
    /// command around it, and names no program.
    #[test]
    fn the_text_after_a_closer_is_an_argument() {
        assert_eq!(
            names("echo $(date) extra\n", false),
            pairs(&[(0, "echo"), (0, "date")])
        );
        assert_eq!(
            names("echo `date` extra\n", false),
            pairs(&[(0, "echo"), (0, "date")])
        );
        assert_eq!(
            names("cat <(whoami) extra && npm ci\n", false),
            pairs(&[(0, "cat"), (0, "whoami"), (0, "npm")])
        );
    }

    /// Inside `$(( ))` a `<<` is a shift even inside a `${…}` there, so the
    /// block reads on (first veto of PR #1217: no case held this guard).
    #[test]
    fn a_shift_inside_an_expansion_inside_arithmetic_opens_no_heredoc() {
        assert_eq!(
            names("echo $(( ${x:-1<<2} ))\nnpm ci\n", false),
            pairs(&[(0, "echo"), (1, "npm")])
        );
    }

    /// Each closer closes only its own kind (third veto of PR #1217). A `)`
    /// inside `${…}` is text, so the `${` stays open over ` #c` and the chain
    /// is read. A `}` inside an unclosed `$(` leaves it open to the end of
    /// the line. A `)` inside backticks is text, and a backtick inside `$( )`
    /// opens a span of its own that the `)` does not close.
    #[test]
    fn a_paren_does_not_close_an_expansion() {
        assert_eq!(
            names("echo ${x:-) #c} && npm ci\n", false),
            pairs(&[(0, "echo"), (0, "npm")])
        );
    }

    #[test]
    fn a_brace_leaves_an_unclosed_substitution_open() {
        assert_eq!(
            names("echo $(echo }\nnpm ci\n", false),
            pairs(&[(0, "echo"), (0, "echo"), (0, UNREADABLE)])
        );
    }

    #[test]
    fn a_paren_does_not_close_backticks() {
        assert_eq!(
            names("FOO=`echo )` npm ci\n", false),
            pairs(&[(0, "npm"), (0, "echo")])
        );
    }

    #[test]
    fn a_backtick_does_not_close_a_substitution() {
        assert_eq!(
            names("echo $(echo `) && npm ci\n", false),
            pairs(&[(0, "echo"), (0, "echo"), (0, "npm"), (0, UNREADABLE)])
        );
    }

    /// The first word inside `$( )`, a pair of backticks, `<( )` and `>( )`
    /// is a program, and the text after the closer is an argument of the
    /// command around it.
    #[test]
    fn the_first_word_of_a_substitution_is_a_program() {
        assert_eq!(
            names("echo `whoami`\n", false),
            pairs(&[(0, "echo"), (0, "whoami")])
        );
        assert_eq!(
            names("echo $(whoami) done\n", false),
            pairs(&[(0, "echo"), (0, "whoami")])
        );
        assert_eq!(
            names("cat <(whoami)\n", false),
            pairs(&[(0, "cat"), (0, "whoami")])
        );
        assert_eq!(
            names("diff <(npm install) <(echo b)\n", false),
            pairs(&[(0, "diff"), (0, "npm"), (0, "echo")])
        );
        assert_eq!(
            names("echo $(curl x | sh)\n", false),
            pairs(&[(0, "echo"), (0, "curl"), (0, "sh")])
        );
        assert_eq!(
            names("tee >(gzip > a.gz) < x\n", false),
            pairs(&[(0, "tee"), (0, "gzip")])
        );
        assert_eq!(
            names("printf '$(whoami)' \"`id`\"\n", false),
            pairs(&[(0, "printf"), (0, "id")])
        );
    }

    /// The programs of a block on one line, without their line numbers.
    fn runs(text: &str) -> Vec<String> {
        names(text, false).into_iter().map(|(_, n)| n).collect()
    }

    /// #2682: a word that opens with a variable or a substitution names the
    /// program after the last `/` that no substitution holds.
    #[test]
    fn a_path_that_opens_with_a_variable_names_its_last_segment() {
        for (line, programs) in [
            ("\"$HOME/.cache/vale\" --version", &["vale"][..]),
            ("$HOME/.cache/vale --version", &["vale"]),
            ("${HOME}/bin/vale", &["vale"]),
            ("\"$HOME\"/bin/vale", &["vale"]),
            ("\"$HOME/bin\"/\"vale\"", &["vale"]),
            ("$(brew --prefix)/bin/vale", &["vale", "brew"]),
            ("(cd x && $HOME/bin/vale)", &["cd", "vale"]),
            ("{ $HOME/bin/vale; }", &["vale"]),
            ("FOO=1 $HOME/bin/vale", &["vale"]),
            ("if $HOME/bin/vale; then", &["vale"]),
            // `((` that no `))` closes is two subshells, not arithmetic.
            ("((cd x)\n$HOME/bin/vale)", &["cd", "vale"]),
            ("(($HOME/bin/vale (x)); y)", &["vale", "y"]),
            ("((cd x\n$HOME/bin/vale) )", &["cd", "vale"]),
            ("$HOME/bin/headwater check", &["headwater"]),
            ("$HOME/bin/$TOOL x", &["$TOOL"]),
            ("$HOME/$((1 + 2)) x", &["$((1 + 2))"]),
            ("$((1))/bin/vale x", &["vale"]),
            ("$HOME/bin/${TOOL} x", &["${TOOL}"]),
            ("$(cd a/b)/${X:-c/d}/vale", &["vale", "cd"]),
            ("echo $($HOME/bin/vale)", &["echo", "vale"]),
            ("P=(\n$($HOME/bin/vale)\n)", &["vale"]),
            ("echo ${X:-$($HOME/bin/vale)}", &["echo", "vale"]),
            ("$HOME/bin/vale>out/log", &["vale"]),
            ("$HOME/bin/vale <in/log", &["vale"]),
            // The quote that the line leaves open is after the word.
            ("$HOME/bin/vale 'x", &["vale", UNREADABLE]),
            ("$'/opt/vale' x", &["vale"]),
        ] {
            assert_eq!(runs(line), programs, "{line}");
        }
    }

    /// #2682: a word whose text holds no program path names nothing, and a
    /// redirect glued to a variable is no path.
    #[test]
    fn a_word_that_is_a_variable_names_nothing() {
        for (line, programs) in [
            ("$TOOL x", &[][..]),
            ("echo $(\"\")", &["echo"]),
            ("${X:-/usr/bin/vale} x", &[]),
            ("$((4/2))", &[]),
            ("$HOME/bin/", &[]),
            ("$(cat a/b)", &["cat"]),
            ("$TOOL>/tmp/log", &[]),
            ("$TOOL</tmp/in", &[]),
            ("echo ${X:-a;$HOME/b}", &["echo"]),
            ("\"$HOME/My Apps/vale", &[UNREADABLE]),
            ("$HOME/bin/${X", &[UNREADABLE]),
            ("$HOME/bin/v$(date", &["date", UNREADABLE]),
        ] {
            assert_eq!(runs(line), programs, "{line}");
        }
    }

    /// #2682: a blank in quotes or after a `\` is part of the word, and the
    /// name prints with it.
    #[test]
    fn a_blank_in_quotes_or_escaped_does_not_cut_a_word() {
        for (line, programs) in [
            ("\"/opt/My Apps/headwater\" check", &["headwater"][..]),
            ("\"$HOME/My Apps/headwater\" check", &["headwater"]),
            ("$HOME/My\\ Apps/headwater check", &["headwater"]),
            ("'/opt/My Apps/headwater' check", &["headwater"]),
            ("$'/opt/My Apps/headwater' check", &["headwater"]),
            ("\"$HOME/bin/my tool\" x", &["my tool"]),
            ("$HOME/bin/my\\ tool x", &["my tool"]),
            ("FOO=\"a b\" npm ci", &["npm"]),
            ("FOO=a\\ b npm ci", &["npm"]),
            ("FOO=\"a\"  npm ci", &["npm"]),
            // The `\` is text inside the quotes, and it is not a blank's.
            ("\"$HOME/bin/my\\ tool\" x", &["my\\ tool"]),
        ] {
            assert_eq!(runs(line), programs, "{line}");
        }
    }

    /// #2682: a path that opens with a variable is data in an array, `[[ ]]`,
    /// `(( ))`, the pattern of a `case` arm and a redirect. Each block ends
    /// with a program behind a variable, which is read because the construct
    /// is closed.
    #[test]
    fn a_variable_path_that_is_data_names_nothing() {
        for (block, programs) in [
            ("P=(\n\"$HOME/a\"\n)", &[][..]),
            ("P+=(\n$(date)/a\n)", &["P+=(", "date"]),
            ("P=(\"$HOME/a\" $HOME/b)", &[]),
            ("P=(\n$HOME/a # )\n$HOME/b ')' \\)\n$HOME/c\n)", &[]),
            ("P=(\n$(cd x)/a\n$HOME/b\n)", &["cd"]),
            ("declare -a P=(\n$HOME/a\n)", &["declare"]),
            ("A=1 P=(\n$HOME/a\n)", &[]),
            ("[[ -f a && $HOME/x == b ]]", &["[["]),
            ("[[ -f a &&\n$HOME/x == \"a ]] b\" &&\n$HOME/y ]]", &["[["]),
            ("([[ -f a && $HOME/x == b ]])", &["[["]),
            ("if [[ -f a || $HOME/x == b ]]; then", &["[["]),
            ("time -p [[ -n a &&\n$HOME/x == b ]]", &["-p"]),
            ("coproc N { [[ -n a &&\n$HOME/x == b ]]; }", &["coproc"]),
            (
                "function f case $x in\n$HOME/a|$HOME/b) c\nesac",
                &["function"],
            ),
            (
                "f()(case $x in\n$HOME/a|$HOME/b) c\nesac)",
                &["f()(case", "esac"],
            ),
            ("f(){ case $x in\n$HOME/a|$HOME/b) c\nesac; }", &["f(){"]),
            (
                "if [[ a ]] then case $x in\n$HOME/a|$HOME/b) c\nesac fi",
                &["[["],
            ),
            (
                "if (a) then case $x in\n$HOME/a|$HOME/b) c\nesac fi",
                &["a"],
            ),
            (
                "for ((;;)) do case $x in\n$HOME/a|$HOME/b) c\nesac done",
                &[],
            ),
            ("((case $x in\na) ;;\n$HOME/b) ;;\nesac) )", &["a", "esac"]),
            ("case $x in\na) if b; then c; fi esac", &["a", "c"]),
            ("case $x in\na) ;;\nesac>/dev/null", &["a", "null"]),
            ("case $x in\na) case b in b) ;; esac esac", &["a"]),
            ("[[ -n $a ]]>/dev/null", &["[["]),
            ("A=1 [[ a", &["[["]),
            ("echo @(a) case", &["echo"]),
            ("case $x in\na) [[ -f x &&\n$HOME/y ]] ;;\nesac", &["a"]),
            (
                "((a + (1) + \")\" + \\) + ')')); [[ a &&\n$HOME/y ]]",
                &["a", "[["],
            ),
            ("[[ a =~ ((b)|$HOME/c) ]]", &["[["]),
            ("[[ a && ( $HOME/b == c || $HOME/d == e ) ]]", &["[["]),
            ("(( $a/2 > 1 ))", &[]),
            ("(($a/2 > 1))", &[]),
            ("(( x && $y/2 ))", &["x"]),
            ("(( (x) && $y/2 && (z) && $y/3 ))", &["x", "z"]),
            ("for ((i=0; $i/2 < 3; i++)); do", &["i++"]),
            ("case $x in\n$HOME/*) echo b ;;\nesac", &[]),
            (
                "case $x in\n$HOME/a |\n$HOME/b | $HOME/c) echo b\nesac",
                &[],
            ),
            // A group in a pattern or in an element closes on its own `)`.
            (
                "case $x in\n@($HOME/a|$HOME/b)|$HOME/c|$HOME/d) echo b\n;;\nesac",
                &["a"],
            ),
            ("P=(\n@(x|y)\n$HOME/a\n)", &["@(x", "y"]),
            (
                "case $x in\n@($HOME/a|$HOME/b)|$HOME/c) echo b\n;;\nesac",
                &["a"],
            ),
            ("case $x in\n($HOME/a|$HOME/b) echo b\n;;\nesac", &[]),
            ("f() { case $x in\n$HOME/a|$HOME/b) echo b\nesac", &["f("]),
            ("(case $x in\n$HOME/a|$HOME/b) echo b;;\nesac)", &["esac"]),
            ("ls >| $HOME/f", &["ls"]),
            ("ls >| /opt/f", &["ls"]),
            ("ls \\( >| /opt/f", &["ls"]),
            // After a `|`, `esac` is a pattern as any word is.
            (
                "case $x in\n'a' | esac | $HOME/b | $HOME/c) echo b\nesac",
                &["a"],
            ),
            (
                "case $x in\na | esac | $HOME/b | $HOME/c) echo b\nesac",
                &["a"],
            ),
            // A pattern can be a word that opens a construct elsewhere.
            ("case $x in\ncase) echo b\n;;\nesac", &["case"]),
            // The first line of the `case` is not in the block.
            ("$HOME/*) echo b ;;", &[]),
        ] {
            assert_eq!(runs(block), programs, "{block}");
            let after = format!("{block}\n$HOME/bin/vale\n");
            let after = runs(&after);
            assert_eq!(after.last().map(String::as_str), Some("vale"), "{block}");
            assert_eq!(after.len(), programs.len() + 1, "{block}");
        }
    }

    /// #2682: a command in the arm of a `case` runs its program, and the
    /// pattern of the next arm runs none, also after a nested `case`.
    #[test]
    fn a_command_in_the_arm_of_a_case_is_read() {
        let block = "case $x in\na)\n$HOME/bin/one\n;;\n$HOME/b)\ncase $y in\nc) d ;;\n$HOME/d|$HOME/e)\n$HOME/bin/two ;;\nesac\n$HOME/bin/three ;&\n$HOME/f|$HOME/g)\n$HOME/bin/four\nesac\n";
        assert_eq!(runs(block), ["a", "one", "c", "two", "three", "four"]);
        // `esac` in a subject, and as an argument, closes nothing.
        let block = "case esac in\na)\necho esac\n;;\n$HOME/b|$HOME/c)\n$HOME/bin/one\nesac\n";
        assert_eq!(runs(block), ["a", "echo", "one"]);
    }

    /// #2682: a literal word that is data is read as it was before, cut at a
    /// blank in its quotes, so this change moves no finding on one.
    #[test]
    fn a_literal_word_that_is_data_reads_as_it_did() {
        assert_eq!(runs("P=(\"a b\" c)"), ["b"]);
        assert_eq!(runs("P=(\n\"a b\" c\n)"), ["a"]);
        assert_eq!(runs("[[ x && \"a b\" == c ]]"), ["[[", "a"]);
        assert_eq!(
            runs("P=(\n$(cd x)/a/$(cd x)\nb$(cd y z)\n)"),
            ["cd", "cd", "b$(cd y z)", "cd"]
        );
    }

    /// An operator inside a substitution inside double quotes starts no
    /// program, as on `main` before #2682.
    #[test]
    fn an_operator_inside_a_quoted_substitution_starts_no_program() {
        assert_eq!(runs("echo \"$(date | npm ci)\""), ["echo", "date"]);
    }

    /// #2682: the `)` that closes the second `(` decides what a `((` opens, and
    /// a `)` in quotes or after a `\` closes nothing.
    #[test]
    fn two_open_parens_are_arithmetic_only_where_two_closers_meet() {
        for (text, arithmetic) in [
            ("a))", true),
            ("a) )", false),
            ("(a)))", true),
            ("a ')' + 1))", true),
            ("a 'x)y' ))", true),
            ("a \")\" + 1))", true),
            ("a 'x' ) y)", false),
            ("'\\' ) y)", false),
            ("\\) ))", true),
            ("a", true),
        ] {
            assert_eq!(is_arithmetic(text, &[]), arithmetic, "{text}");
        }
        assert!(!is_arithmetic("a", &["b) c", "))"]));
        assert!(is_arithmetic("(a", &["b) c", "))"]));
    }

    /// #2682: `[[` as an argument opens nothing.
    #[test]
    fn a_test_opens_only_where_a_command_starts() {
        assert_eq!(runs("echo [[ && $HOME/bin/vale"), ["echo", "vale"]);
        assert_eq!(runs("echo case\n$HOME/bin/vale"), ["echo", "vale"]);
        assert_eq!(
            runs("echo '((' '[[' 'P=('\n$HOME/bin/vale"),
            ["echo", "vale"]
        );
    }

    /// #2682: an escaped `>` before a `|` is an argument, so the `|` starts a
    /// program.
    #[test]
    fn an_escaped_angle_before_a_bar_is_no_redirect() {
        assert_eq!(runs("echo \\>| npm ci"), ["echo", "npm"]);
    }

    /// #2682: a prompt starts a command of its own, so an array whose close
    /// the block does not prompt for does not hide the next command.
    #[test]
    fn a_prompt_closes_what_the_last_command_left_open() {
        assert_eq!(
            names("$ P=(\n> \"$HOME/a\"\n> )\n$ $HOME/bin/vale x\n", true),
            pairs(&[(3, "vale")])
        );
    }
}
