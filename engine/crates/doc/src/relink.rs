// SPDX-License-Identifier: Apache-2.0
//! The links of a stretch of a parsed body, written again for a file that
//! stands somewhere else.
//!
//! Three writers copy authored text into another file: an `agent_rules`
//! projection, a `shelf_sections` region and `headwater split` (#2351). A
//! relative link counts from the directory of the file that holds it, so each
//! copy has to state a new destination. This module finds the links and writes
//! them again. It opens no file and decides no destination: the caller answers
//! [`Reach`] for each one, because the three writers do not agree about a
//! fragment alone or about a path that climbs above the root.
//!
//! What the rewrite cannot do it returns as a [`Left`], so that no caller
//! drops a link in silence.

use crate::body::{BlockKind, Body, LinkForm, Ownership};
use std::ops::Range;

/// What a caller says of one destination.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reach {
    /// It is right as it stands, so nothing is written and nothing is named.
    Kept,
    /// It stays as written, and the caller is told so.
    Left,
    /// It becomes this one.
    At(String),
}

/// A link that stays as the source writes it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Left {
    /// Where the link opens in the text.
    pub at: usize,
    /// The link as the source writes it, or the first line of a tag that
    /// cannot be read.
    pub shown: String,
    /// The destination as the parse read it, and nothing for a tag that cannot
    /// be read.
    pub destination: Option<String>,
}

/// Where the definition of a reference link stands.
#[derive(Clone, Debug)]
enum Definition {
    /// The text is not known to leave its definitions behind or to carry
    /// them: a link of [`Links::within`], with the span of its definition in
    /// the file. The link is written inline and whole. [`Links::part`] and
    /// [`Links::copied`] each settle it one way.
    Unread(Option<Range<usize>>),
    /// Inside the text, at this range, so the definition is rewritten and the
    /// link is not.
    Within(Range<usize>),
    /// Outside the text, or removed from it by [`Links::copied`], with this
    /// title as the source writes it. The link is written inline whatever its
    /// destination is, because the definition does not travel with it.
    Outside(String),
}

#[derive(Clone, Debug)]
struct Found {
    range: Range<usize>,
    destination: String,
    form: LinkForm,
    image: bool,
    definition: Definition,
    /// Whether the link stands in a cell of a pipe table, where a `|` that
    /// the rewrite writes is written `\\|`. [`Links::copied`] reads it.
    cell: bool,
}

/// The links of a text, with the range of each one in it, and each `href` of
/// an `<a>` tag in its raw HTML, or the range of a tag whose attributes cannot
/// be read.
#[derive(Clone, Debug, Default)]
pub struct Links {
    links: Vec<Found>,
    hrefs: Vec<Result<Href, Range<usize>>>,
    /// Each range of the text that [`Links::rewritten`] removes, and what it
    /// writes there: the reference definitions of a text that
    /// [`Links::copied`] read.
    removed: Vec<(Range<usize>, String)>,
}

impl Links {
    /// The links of `body` that stand inside `text`, which starts at the byte
    /// `opens` of the file the body was parsed from.
    pub fn within(body: &Body, text: &str, opens: usize) -> Links {
        let links = body
            .links
            .iter()
            .filter_map(|link| {
                let from = link.span.start.offset.checked_sub(opens)?;
                let to = link.span.end.offset.checked_sub(opens)?;
                (to <= text.len()).then(|| Found {
                    range: from..to,
                    destination: link.destination.clone(),
                    form: link.form,
                    image: link.image,
                    cell: false,
                    definition: Definition::Unread(
                        link.definition
                            .map(|span| span.start.offset..span.end.offset),
                    ),
                })
            })
            .collect();
        // Raw HTML arrives as an HTML block, or as a run of code inside another
        // block that is as long as its span, which a code span is not. A run of
        // a fence is code too, and holds no HTML. Each piece is the source's own
        // bytes, and pieces that meet are one stretch, so that a tag that runs
        // over a line end of an HTML block is read whole.
        let mut pieces: Vec<std::ops::Range<usize>> = Vec::new();
        for block in &body.blocks {
            if block.kind == BlockKind::Code {
                continue;
            }
            for run in &block.runs {
                let html = block.kind == BlockKind::Html
                    || (run.ownership == Ownership::Code
                        && run.text.len() == run.span.end.offset - run.span.start.offset);
                let (Some(from), Some(to)) = (
                    run.span.start.offset.checked_sub(opens),
                    run.span.end.offset.checked_sub(opens),
                ) else {
                    continue;
                };
                // An HTML block holds its line end, which the trimmed text
                // may not.
                if html && from < text.len() {
                    pieces.push(from..to.min(text.len()));
                }
            }
        }
        pieces.sort_by_key(|piece| piece.start);
        let mut stretches: Vec<std::ops::Range<usize>> = Vec::new();
        for piece in pieces {
            match stretches.last_mut() {
                Some(last)
                    if text[last.end.min(piece.start)..piece.start]
                        .trim()
                        .is_empty() =>
                {
                    last.end = last.end.max(piece.end);
                }
                _ => stretches.push(piece),
            }
        }
        let hrefs = stretches
            .into_iter()
            .flat_map(|stretch| {
                anchors(&text[stretch.clone()])
                    .into_iter()
                    .map(move |found| match found {
                        Ok(href) => Ok(Href {
                            range: stretch.start + href.range.start..stretch.start + href.range.end,
                            quote: href.quote,
                        }),
                        Err(tag) => Err(stretch.start + tag.start..stretch.start + tag.end),
                    })
            })
            .collect();
        Links {
            links,
            hrefs,
            removed: Vec::new(),
        }
    }

    /// The links of `part` of `source` for a copy that leaves every reference
    /// definition behind (#2552). `source` is a stretch of the file `body` was
    /// parsed from, and it starts at the byte `opens` of that file.
    ///
    /// A copy lands in a file that holds other text: the prose of its author,
    /// and other copies. A definition that went with the copy would count its
    /// path from the wrong directory, would meet a definition of the same
    /// label from another copy, and would make a link of any `[label]` the
    /// author wrote. So each reference link is written inline, with the title
    /// of its definition, whatever its destination is, and
    /// [`Links::rewritten`] removes each definition that stands inside the
    /// part, whether a link uses it or not.
    ///
    /// `None` where `part` is not a range of `source`.
    pub fn copied(body: &Body, source: &str, opens: usize, part: Range<usize>) -> Option<Links> {
        let text = source.get(part.clone())?;
        let mut links = Links::within(body, text, opens + part.start);
        let starts = opens + part.start;
        // A link in a cell of a pipe table: a title or a destination that
        // arrives from a definition can hold a `|`, which would end the cell.
        let cells: Vec<Range<usize>> = body
            .blocks
            .iter()
            .filter(|block| block.kind == BlockKind::TableCell)
            .map(|block| block.span.start.offset..block.span.end.offset)
            .collect();
        for link in &mut links.links {
            let at = starts + link.range.start;
            link.cell = cells.iter().any(|cell| cell.start <= at && at < cell.end);
        }
        for link in &mut links.links {
            let referenced = matches!(
                link.form,
                LinkForm::Reference | LinkForm::Collapsed | LinkForm::Shortcut
            );
            let Definition::Unread(at) = &link.definition else {
                continue;
            };
            if !referenced {
                continue;
            }
            let title = at
                .as_ref()
                .and_then(|at| Some(at.start.checked_sub(opens)?..at.end.checked_sub(opens)?))
                .map(|at| carried_title(source, at))
                .unwrap_or_default();
            link.definition = Definition::Outside(title);
        }
        let definitions = body.spans.definitions.iter().filter_map(|span| {
            let from = span.start.offset.checked_sub(starts)?;
            let to = span.end.offset.checked_sub(starts)?;
            (to <= text.len()).then_some(from..to)
        });
        // Each list that reaches into the part, cut to the part.
        let lists: Vec<Range<usize>> = body
            .spans
            .lists
            .iter()
            .map(|span| {
                span.start.offset.saturating_sub(starts)
                    ..span.end.offset.saturating_sub(starts).min(text.len())
            })
            .filter(|list| !list.is_empty())
            .collect();
        links.removed = removals(text, definitions, &lists);
        Some(links)
    }

    /// The links of `source`, a whole file, in the order they open, so that
    /// [`Links::part`] finds those of one part without a walk over all of them.
    pub fn of_file(body: &Body, source: &str) -> Links {
        let mut links = Links::within(body, source, 0);
        links.links.sort_by_key(|link| link.range.start);
        links.hrefs.sort_by_key(|found| match found {
            Ok(href) => href.range.start,
            Err(tag) => tag.start,
        });
        links
    }

    /// The links that open inside `part` of `source`, with their ranges
    /// counted from its start, for links that [`Links::of_file`] read.
    ///
    /// Each reference link learns here whether the part carries its
    /// definition. A link or a tag that runs past the end of the part is one
    /// that cannot be read.
    pub fn part(&self, source: &str, part: Range<usize>) -> Links {
        let mut hrefs = Vec::new();
        let mut links = Vec::new();
        let from = self
            .links
            .partition_point(|link| link.range.start < part.start);
        for link in self.links[from..]
            .iter()
            .take_while(|link| link.range.start < part.end)
        {
            let range = link.range.start - part.start..link.range.end.min(part.end) - part.start;
            if link.range.end > part.end {
                hrefs.push(Err(range));
                continue;
            }
            let definition = match (&link.definition, link.form) {
                (
                    Definition::Unread(at),
                    LinkForm::Reference | LinkForm::Collapsed | LinkForm::Shortcut,
                ) => match at {
                    Some(at) if at.start >= part.start && at.end <= part.end => {
                        Definition::Within(at.start - part.start..at.end - part.start)
                    }
                    at => Definition::Outside(
                        at.clone()
                            .and_then(|at| source.get(at))
                            .and_then(defined)
                            .map(|(_, _, title)| title.to_string())
                            .unwrap_or_default(),
                    ),
                },
                (other, _) => other.clone(),
            };
            links.push(Found {
                range,
                definition,
                ..link.clone()
            });
        }
        let start = |found: &Result<Href, Range<usize>>| match found {
            Ok(href) => href.range.start,
            Err(tag) => tag.start,
        };
        let from = self
            .hrefs
            .partition_point(|found| start(found) < part.start);
        for found in self.hrefs[from..]
            .iter()
            .take_while(|found| start(found) < part.end)
        {
            let clipped = |range: &Range<usize>| {
                range.start - part.start..range.end.min(part.end) - part.start
            };
            hrefs.push(match found {
                Ok(href) if href.range.end <= part.end => Ok(Href {
                    range: clipped(&href.range),
                    quote: href.quote,
                }),
                Ok(href) => Err(clipped(&href.range)),
                Err(tag) => Err(clipped(tag)),
            });
        }
        // A part keeps its definitions, which the rewrite writes in place.
        Links {
            links,
            hrefs,
            removed: Vec::new(),
        }
    }

    /// Whether there is nothing to rewrite.
    pub fn is_empty(&self) -> bool {
        self.links.is_empty() && self.hrefs.is_empty() && self.removed.is_empty()
    }

    /// The same links in a text whose every offset `to` moves, for a caller
    /// that edited the text between them.
    pub fn moved(&self, to: impl Fn(usize) -> usize) -> Links {
        let range = |range: &Range<usize>| to(range.start)..to(range.end);
        Links {
            links: self
                .links
                .iter()
                .map(|link| Found {
                    range: range(&link.range),
                    ..link.clone()
                })
                .collect(),
            hrefs: self
                .hrefs
                .iter()
                .map(|found| match found {
                    Ok(href) => Ok(Href {
                        range: range(&href.range),
                        quote: href.quote,
                    }),
                    Err(tag) => Err(range(tag)),
                })
                .collect(),
            // A removed range ends where the next line starts, and an edit
            // that puts bytes at the start of that line is not part of it.
            // So its end is one past where its last byte moves.
            removed: self
                .removed
                .iter()
                .map(|(removed, written)| {
                    let moved = match removed.is_empty() {
                        true => range(removed),
                        false => to(removed.start)..to(removed.end - 1) + 1,
                    };
                    (moved, written.clone())
                })
                .collect(),
        }
    }

    /// `text` with each link at the destination `reach` answers for it, and
    /// each link that stays as written and should not have.
    ///
    /// An inline link keeps its text and title and changes its destination
    /// alone. A reference link whose definition is not in the text becomes an
    /// inline one, with the title of the definition where [`Links::part`] read
    /// it. One whose definition is in the text keeps its bytes, and the
    /// definition is rewritten. A destination written with an escape is
    /// rewritten from what the parse read, and the `href` of an `<a>` tag is
    /// rewritten the way a destination is. An address in angle brackets always
    /// leaves the repository, so `reach` is not asked about one. For links
    /// that [`Links::copied`] read, every reference link becomes an inline one
    /// and each definition inside the text is removed.
    ///
    /// `cell` says that `text` is a row of a pipe table, where a `|` inside a
    /// cell is written `\|` and a line end would end the row.
    pub fn rewritten(
        &self,
        text: &str,
        cell: bool,
        reach: impl Fn(&str) -> Reach,
    ) -> (String, Vec<Left>) {
        let piped = |written: String, in_cell: bool| match cell || in_cell {
            true => written.replace('|', "\\|"),
            false => written,
        };
        // Each edit: the range it replaces, what it writes there, and the link
        // it belongs to.
        let mut edits: Vec<(Range<usize>, String, Left)> = Vec::new();
        let mut left = Vec::new();
        let mut defined_at = std::collections::HashSet::new();
        for found in &self.hrefs {
            let href = match found {
                Ok(href) => href,
                Err(tag) => {
                    left.push(Left {
                        at: tag.start,
                        shown: text[tag.clone()].lines().next().unwrap_or("").to_string(),
                        destination: None,
                    });
                    continue;
                }
            };
            let raw = &text[href.range.clone()];
            let written = match cell {
                true => raw.replace("\\|", "|"),
                false => raw.to_string(),
            };
            let shown = Left {
                at: href.range.start,
                shown: match href.quote {
                    Some(quote) => format!("href={quote}{raw}{quote}"),
                    None => format!("href={raw}"),
                },
                destination: Some(written.clone()),
            };
            let destination = match reach(&written) {
                Reach::Kept => continue,
                Reach::Left => {
                    left.push(shown);
                    continue;
                }
                Reach::At(destination) => destination,
            };
            // A character reference in an attribute is not read here, so a value
            // that holds one is named rather than guessed at. So is a value that
            // the source's own path would break out of its quotes, such as a
            // fragment alone under a path with a space.
            let breaks = match href.quote {
                Some(quote) => destination.contains([quote, '&']),
                None => destination
                    .contains(|c: char| c.is_ascii_whitespace() || "\"'=<>`&".contains(c)),
            };
            match breaks {
                true => left.push(shown),
                false => edits.push((href.range.clone(), piped(destination, false), shown)),
            }
        }
        for link in &self.links {
            if matches!(link.form, LinkForm::Autolink | LinkForm::Email) {
                continue;
            }
            // The parse ends a collapsed link before its `[]`.
            let mut range = link.range.clone();
            if link.form == LinkForm::Collapsed && text[range.end..].starts_with("[]") {
                range.end += 2;
            }
            let raw = &text[range.clone()];
            let shown = Left {
                at: range.start,
                shown: raw.to_string(),
                destination: Some(link.destination.clone()),
            };
            let destination = match (reach(&link.destination), &link.definition) {
                (Reach::At(destination), _) => destination,
                // The definition stays behind, so its destination has to
                // travel even where it is right as it stands.
                (Reach::Kept, Definition::Outside(_)) => link.destination.clone(),
                (Reach::Left, Definition::Outside(_)) => {
                    left.push(shown.clone());
                    link.destination.clone()
                }
                (Reach::Kept, _) => continue,
                (Reach::Left, _) => {
                    left.push(shown);
                    continue;
                }
            };
            if let Definition::Within(at) = &link.definition {
                let token = defined(&text[at.clone()])
                    .filter(|(token, _, _)| {
                        unescaped(&text[at.start + token.start..at.start + token.end]).as_ref()
                            == Some(&link.destination)
                    })
                    .map(|(token, angled, _)| {
                        (at.start + token.start..at.start + token.end, angled)
                    });
                match token {
                    // Several links can share one definition.
                    Some((token, _)) if !defined_at.insert(token.start) => {}
                    Some((token, angled)) => {
                        edits.push((
                            token,
                            piped(spelled(&destination, angled), link.cell),
                            shown,
                        ));
                    }
                    None => left.push(shown),
                }
                continue;
            }
            let title = match &link.definition {
                Definition::Outside(title) if cell => {
                    let lines: Vec<&str> = title.lines().map(str::trim).collect();
                    lines.join(" ")
                }
                Definition::Outside(title) => title.clone(),
                _ => String::new(),
            };
            match rewrite(raw, link, &destination, &title) {
                Some((within, replacement)) => edits.push((
                    range.start + within.start..range.start + within.end,
                    piped(replacement, link.cell),
                    shown,
                )),
                None => left.push(shown),
            }
        }
        for (range, written) in &self.removed {
            let shown = Left {
                at: range.start,
                shown: text[range.clone()]
                    .trim()
                    .lines()
                    .next()
                    .unwrap_or("")
                    .to_string(),
                destination: None,
            };
            edits.push((range.clone(), written.clone(), shown));
        }
        // Two edits meet only where a reference link is written whole, and an
        // edit inside it is left as written and named.
        edits.sort_by_key(|(range, _, _)| (range.start, std::cmp::Reverse(range.end)));
        let mut out = String::new();
        let mut at = 0;
        for (range, replacement, shown) in edits {
            if range.start < at {
                left.push(shown);
                continue;
            }
            out.push_str(&text[at..range.start]);
            out.push_str(&replacement);
            at = range.end;
        }
        out.push_str(&text[at..]);
        (out, left)
    }
}

/// The title of the definition at `at` of `source`, as a link on one line
/// writes it, or nothing where the definition has none.
///
/// A title can run over several lines, and a definition in a block quote
/// carries the `>` of the quote at the start of each of them. A link in a
/// heading or in a row of a table ends at a line end, and a `>` inside a
/// title is text. So each line loses the marks of the quote, and the lines
/// are joined with one space. A title that does not then open and close with
/// its own quotes is not carried, which is what a copy wrote before #2552.
fn carried_title(source: &str, at: Range<usize>) -> String {
    let Some((_, _, title)) = source.get(at.clone()).and_then(defined) else {
        return String::new();
    };
    let before = &source[..at.start];
    let prefix = &before[before.rfind('\n').map_or(0, |found| found + 1)..];
    let depth = prefix.matches('>').count();
    let unquoted = |line: &str| {
        let mut line = line.trim();
        for _ in 0..depth {
            match line.strip_prefix('>') {
                Some(rest) => line = rest.trim_start(),
                None => break,
            }
        }
        line.to_string()
    };
    let lines: Vec<String> = title.lines().map(unquoted).collect();
    let joined = lines.join(" ");
    let closes = match joined.chars().next() {
        Some('"') => '"',
        Some('\'') => '\'',
        Some('(') => ')',
        _ => return String::new(),
    };
    match joined.len() > 1 && joined.ends_with(closes) {
        true => joined,
        false => String::new(),
    }
}

/// Whether `line` opens an item of a list: a bullet or a number, and then
/// white space or the end of the line.
fn opens_an_item(line: &str) -> bool {
    let line = line.trim_start();
    let rest = match line.strip_prefix(['-', '*', '+']) {
        Some(rest) => rest,
        None => {
            let digits = line.bytes().take_while(u8::is_ascii_digit).count();
            match (1..=9).contains(&digits) {
                true => match line[digits..].strip_prefix(['.', ')']) {
                    Some(rest) => rest,
                    None => return false,
                },
                false => return false,
            }
        }
    };
    rest.is_empty() || rest.starts_with([' ', '\t', '\r', '\n'])
}

/// What a copy removes of `text` for the reference definitions at
/// `definitions`, each a range of `text`, in the order they stand, and what
/// it writes in place of each.
///
/// A definition that is alone on its lines goes with those lines and their
/// line ends. Where a blank line or the start of the text stands before such
/// a run of lines, the blank lines after it go too, and a run at the end of
/// the text takes the white space before it. So the copy holds one blank line
/// where the source held a definition between two, and it does not end in
/// one. A definition that shares a line with other bytes, such as the `>` of
/// a block quote, loses its own bytes alone.
///
/// A definition outside every list ends the list before it. Where the text
/// before the removed lines is the end of a list, and the line after them
/// opens an item or is indented, the two would join once the definitions are
/// gone: two lists would be one, and code or a paragraph would be part of the
/// last item. There the last run before that line becomes the line
/// `<!-- -->`, an HTML comment that holds nothing, at the indent of the
/// definition, which ends the list as the definition did. Runs of
/// definitions with blank lines alone between them count as one. `lists`
/// holds each list of the text as the parse read it. A definition inside an
/// item ends no list that goes on after it, and it can end a list inside
/// that item. A definition in a block quote is read the same way, after the
/// marks of the quote, and the comment takes the place of its own bytes.
fn removals(
    text: &str,
    definitions: impl Iterator<Item = Range<usize>>,
    lists: &[Range<usize>],
) -> Vec<(Range<usize>, String)> {
    // The start of the line that holds `at`, and its end after its line end.
    let line_start = |at: usize| text[..at].rfind('\n').map_or(0, |found| found + 1);
    let line_end = |at: usize| {
        text[at..]
            .find('\n')
            .map_or(text.len(), |found| at + found + 1)
    };
    let blank = |range: Range<usize>| text[range].trim().is_empty();
    // Whether `range` holds nothing but white space and the marks of a block
    // quote.
    let quiet = |range: Range<usize>| text[range].chars().all(|c| c.is_whitespace() || c == '>');
    let definitions: Vec<Range<usize>> = definitions.collect();
    // Whether text that is no definition stands in `range`. The definitions
    // are in the order they stand.
    let holds_text = |range: Range<usize>| {
        let mut at = range.start;
        for definition in &definitions {
            let from = definition.start.clamp(at, range.end);
            if !quiet(at..from) {
                return true;
            }
            at = definition.end.clamp(at, range.end);
        }
        !quiet(at..range.end)
    };
    // A definition is inside a list where the list goes on after it. The
    // parse can end a list after a definition that follows it, or after the
    // first of several, and such a list holds no text after the definition.
    let inside = |list: &Range<usize>, found: &Range<usize>| {
        list.start <= found.start && found.end <= list.end && holds_text(found.end..list.end)
    };
    struct Run {
        range: Range<usize>,
        /// Whether the run is whole lines.
        whole: bool,
        /// Whether the run is one definition alone on its line after the
        /// marks of a block quote, and how many marks.
        quoted: bool,
        depth: usize,
        /// Whether a blank line or the start of the text stands before it.
        opens: bool,
        /// Its first definition, and the white space before it on its line.
        first: Range<usize>,
        indent: Range<usize>,
        line_break: &'static str,
    }
    let mut runs: Vec<Run> = Vec::new();
    for found in &definitions {
        let Some(written) = text.get(found.clone()) else {
            continue;
        };
        let end = found.start + written.trim_end().len();
        let from = line_start(found.start);
        let to = line_end(end);
        let whole = blank(from..found.start) && blank(end..to);
        let range = match whole {
            true => from..to,
            false => found.start..end,
        };
        let depth = text[from..found.start].matches('>').count();
        match runs.last_mut() {
            Some(last) if last.whole && whole && last.range.end >= range.start => {
                last.range.end = range.end;
            }
            _ => runs.push(Run {
                range,
                whole,
                quoted: depth > 0 && quiet(from..found.start),
                depth: match whole {
                    true => 0,
                    false => depth,
                },
                opens: false,
                first: found.clone(),
                indent: from..found.start,
                line_break: "\n",
            }),
        }
    }
    for run in &mut runs {
        if !run.whole {
            continue;
        }
        let before = &text[..run.range.start];
        run.opens = before
            .strip_suffix('\n')
            .is_none_or(|lines| blank(lines.rfind('\n').map_or(0, |at| at + 1)..lines.len()));
        if text[run.range.clone()].contains("\r\n") {
            run.line_break = "\r\n";
        }
        while run.opens
            && run.range.end < text.len()
            && blank(run.range.end..line_end(run.range.end))
        {
            run.range.end = line_end(run.range.end);
        }
    }
    // The comment that keeps a list apart from what follows it.
    let mut separators = vec![String::new(); runs.len()];
    for (at, run) in runs.iter().enumerate() {
        if !run.whole && !run.quoted {
            continue;
        }
        // The first line with text after the run. A later run on that line
        // decides in place of this one.
        let mut below = match run.whole {
            true => run.range.end,
            false => line_end(run.range.end),
        };
        while below < text.len() && quiet(below..line_end(below)) {
            below = line_end(below);
        }
        if below >= text.len() {
            continue;
        }
        let line = below..line_end(below);
        let later = runs[at + 1..]
            .iter()
            .any(|next| next.range.start < line.end && next.range.end > line.start);
        if later {
            continue;
        }
        let mut rest = &text[line];
        for _ in 0..run.depth {
            match rest.trim_start().strip_prefix('>') {
                Some(after) => rest = after.strip_prefix(' ').unwrap_or(after),
                None => break,
            }
        }
        let joins = opens_an_item(rest) || rest.starts_with([' ', '\t']);
        // The end of the last line of text before the run, back over each
        // earlier run that only blank lines part from this one.
        let mut cursor = line_start(run.range.start);
        let mut above = 0;
        while cursor > 0 {
            let line = line_start(cursor - 1)..cursor;
            let earlier = runs[..at].iter().any(|run| {
                (run.whole || run.quoted)
                    && run.range.start < line.end
                    && run.range.end > line.start
            });
            if earlier || quiet(line.clone()) {
                cursor = line.start;
                continue;
            }
            above = line.start + text[line].trim_end().len();
            break;
        }
        // A list that holds the text before the run and does not go on
        // after the definition is a list that the definition ended. The
        // comment stands at the indent of the definition, so inside an item
        // it ends a list of that item and not the item.
        let ended = lists
            .iter()
            .any(|list| list.start < above && above <= list.end && !inside(list, &run.first));
        if joins && ended {
            // The run took the blank lines after it where one stood before
            // it, and the comment gives one back.
            let after = match run.opens {
                true => run.line_break,
                false => "",
            };
            separators[at] = match run.whole {
                true => format!(
                    "{}<!-- -->{}{after}",
                    &text[run.indent.clone()],
                    run.line_break
                ),
                false => "<!-- -->".to_string(),
            };
        }
    }
    // A run of whole lines that reaches the end takes the white space before
    // it, and then each run of whole lines that this leaves at the end does
    // the same. So a copy that ends in two runs ends where its text ends.
    let mut end = text.len();
    for (run, separator) in runs.iter_mut().zip(&mut separators).rev() {
        if !run.whole || run.range.end < end {
            break;
        }
        run.range.end = run.range.end.max(end);
        run.range.start = text[..run.range.start].trim_end().len();
        separator.clear();
        end = run.range.start;
    }
    // Two runs that now meet or cross are cut where the first one ends.
    let mut taken = 0;
    runs.into_iter()
        .zip(separators)
        .map(|(run, separator)| {
            let range = run.range.start.max(taken).min(run.range.end)..run.range.end;
            taken = range.end;
            (range, separator)
        })
        .collect()
}

/// The path a relative `path` names from the directory `directory`, both from
/// the root and with `/` separators, and nothing for the root itself. `None`
/// where it climbs above the root.
pub fn reached(directory: &str, path: &str) -> Option<String> {
    let mut parts: Vec<&str> = directory
        .split('/')
        .filter(|part| !part.is_empty())
        .collect();
    for part in path.split('/') {
        match part {
            ".." => {
                parts.pop()?;
            }
            "." | "" => {}
            other => parts.push(other),
        }
    }
    Some(parts.join("/"))
}

/// A link from the output to a document, relative to the output's own
/// directory.
///
/// Both arguments are repository-relative and both are known, so the `../` hops
/// are counted rather than guessed. That matters to a file that lands outside
/// the directory of its target, such as a `shelf_sections` region or a document
/// that `headwater split` writes. A shelf index lands on the shelf it indexes,
/// so there the walk up never runs.
///
/// A leading `/` was the earlier answer and it is not one. Markdown has no
/// repository root, so a renderer reads `/docs/x.md` as a path on the host and
/// leaves the corpus entirely.
pub fn relative(base: &str, path: &str) -> String {
    if base.is_empty() {
        return path.to_string();
    }
    let from: Vec<&str> = base.split('/').collect();
    let to: Vec<&str> = path.split('/').collect();
    // The file name is never part of the common directory prefix, so the walk
    // stops one short of the end of `to`.
    let shared = from
        .iter()
        .zip(&to[..to.len() - 1])
        .take_while(|(a, b)| a == b)
        .count();
    let mut out = String::new();
    for _ in shared..from.len() {
        out.push_str("../");
    }
    out.push_str(&to[shared..].join("/"));
    out
}

/// The `href` value of an `<a>` tag in raw HTML: its range, without the quote
/// around it, and that quote.
#[derive(Clone, Debug)]
struct Href {
    range: Range<usize>,
    quote: Option<char>,
}

/// Each `href` of an `<a>` tag in `html`, or the range of a tag whose
/// attributes cannot be read, such as one whose quote is never closed. A
/// comment is skipped. Each range is in `html`.
fn anchors(html: &str) -> Vec<Result<Href, Range<usize>>> {
    let bytes = html.as_bytes();
    let len = bytes.len();
    let mut out = Vec::new();
    let mut at = 0;
    while let Some(open) = html[at..].find('<').map(|found| at + found) {
        if html[open..].starts_with("<!--") {
            at = html[open + 4..]
                .find("-->")
                .map_or(len, |found| open + 4 + found + 3);
            continue;
        }
        at = open + 1;
        let name_end = html[open + 1..]
            .find(|c: char| !c.is_ascii_alphanumeric())
            .map_or(len, |found| open + 1 + found);
        if !html[open + 1..name_end].eq_ignore_ascii_case("a") {
            continue;
        }
        let mut i = name_end;
        loop {
            while i < len && bytes[i].is_ascii_whitespace() {
                i += 1;
            }
            match bytes.get(i) {
                None => break,
                Some(b'>') => {
                    i += 1;
                    break;
                }
                Some(b'/') => {
                    i += 1;
                    continue;
                }
                Some(_) => {}
            }
            let name_start = i;
            while i < len
                && !bytes[i].is_ascii_whitespace()
                && !matches!(bytes[i], b'=' | b'>' | b'/')
            {
                i += 1;
            }
            let name = &html[name_start..i];
            let mut j = i;
            while j < len && bytes[j].is_ascii_whitespace() {
                j += 1;
            }
            if bytes.get(j) != Some(&b'=') {
                continue;
            }
            j += 1;
            while j < len && bytes[j].is_ascii_whitespace() {
                j += 1;
            }
            let (range, quote) = match bytes.get(j) {
                Some(&quote @ (b'"' | b'\'')) => match html[j + 1..].find(char::from(quote)) {
                    Some(found) => (j + 1..j + 1 + found, Some(char::from(quote))),
                    None => {
                        out.push(Err(open..len));
                        i = len;
                        break;
                    }
                },
                _ => {
                    let from = j;
                    while j < len && !bytes[j].is_ascii_whitespace() && bytes[j] != b'>' {
                        j += 1;
                    }
                    (from..j, None)
                }
            };
            i = range.end + usize::from(quote.is_some());
            if name.eq_ignore_ascii_case("href") {
                out.push(Ok(Href { range, quote }));
            }
        }
        at = at.max(i);
    }
    out
}

/// Where in `raw`, the whole text of one link, the rewrite goes, and what it
/// writes. An inline link keeps its text and title and changes its
/// destination, which is matched as written, escapes and character
/// references included. A reference link is written inline, with `title`. A
/// character that a destination must escape is escaped again. `None` where
/// `raw` does not hold the destination as the parse read it, which the caller
/// names.
fn rewrite(
    raw: &str,
    link: &Found,
    destination: &str,
    title: &str,
) -> Option<(Range<usize>, String)> {
    if link.form == LinkForm::Inline {
        let opens = raw.rfind("](")? + 2;
        let after = &raw[opens..];
        let skip = after.len() - after.trim_start().len();
        let after = &after[skip..];
        let (skip, after) = match after.strip_prefix('<') {
            Some(inner) => (skip + 1, inner),
            None => (skip, after),
        };
        let angled = raw[opens..opens + skip].ends_with('<');
        let token = &after[..token_length(after, angled)?];
        return (unescaped(token)? == link.destination).then(|| {
            let start = opens + skip;
            (start..start + token.len(), spelled(destination, angled))
        });
    }
    // What follows the text of the link and its closing bracket.
    let tail = match link.form {
        LinkForm::Reference => raw.rfind("][")? + 1,
        LinkForm::Collapsed => raw.strip_suffix("[]").unwrap_or(raw).len(),
        _ => raw.len(),
    };
    let shown = &raw[..tail];
    let bang = usize::from(link.image);
    if !(shown.get(bang..)?.starts_with('[') && shown.ends_with(']')) {
        return None;
    }
    let spelled = match (destination.is_empty(), title.is_empty()) {
        (true, false) => format!("<> {title}"),
        (_, true) => spelled(destination, false),
        (_, false) => format!("{} {title}", spelled(destination, false)),
    };
    Some(match link.definition {
        // The text of the link is not touched, so a link inside it is an edit
        // of its own.
        Definition::Outside(_) => (tail..raw.len(), format!("({spelled})")),
        _ => (0..raw.len(), format!("{shown}({spelled})")),
    })
}

/// `destination` as a link writes it: escaped, and in angle brackets where a
/// bare one would end early. `angled` says that the brackets already stand.
fn spelled(destination: &str, angled: bool) -> String {
    let escaped = escaped(destination);
    match !angled && escaped.contains([' ', '(', ')']) {
        true => format!("<{escaped}>"),
        false => escaped,
    }
}

/// The destination token of a reference definition `raw`, whether angle
/// brackets stand around it, and the title after it as written.
fn defined(raw: &str) -> Option<(Range<usize>, bool, &str)> {
    let bytes = raw.as_bytes();
    let mut close = 1;
    while *bytes.get(close)? != b']' {
        close += match bytes[close] {
            b'\\' => 2,
            _ => 1,
        };
    }
    let after = raw.get(close + 1..)?.strip_prefix(':')?.trim_start();
    let (after, angled) = match after.strip_prefix('<') {
        Some(inner) => (inner, true),
        None => (after, false),
    };
    let start = raw.len() - after.len();
    let token = start..start + token_length(after, angled)?;
    let title = raw[token.end + usize::from(angled)..].trim();
    Some((token, angled, title))
}

/// The length of the destination token that opens `after`, the text after
/// `](` and its white space, and after `<` where `angled`: to the `>` that
/// closes an angled one, or to the white space or the unmatched `)` that ends
/// a bare one. A backslash escapes the punctuation after it. `None` where an
/// angled destination does not close on its line.
fn token_length(after: &str, angled: bool) -> Option<usize> {
    let bytes = after.as_bytes();
    let mut depth = 0usize;
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'\\' if bytes.get(i + 1).is_some_and(u8::is_ascii_punctuation) => {
                i += 2;
                continue;
            }
            b'>' if angled => return Some(i),
            b'<' | b'\n' | b'\r' if angled => return None,
            b'(' if !angled => depth += 1,
            b')' if !angled => match depth.checked_sub(1) {
                Some(less) => depth = less,
                None => return Some(i),
            },
            byte if !angled && (byte.is_ascii_whitespace() || byte.is_ascii_control()) => {
                return Some(i)
            }
            _ => {}
        }
        i += 1;
    }
    (!angled).then_some(bytes.len())
}

/// `token` as the parse reads it: each backslash escape and each numeric or
/// common named character reference replaced by its character. `None` where
/// it holds a named reference this does not know, so the link is named rather
/// than guessed at.
fn unescaped(token: &str) -> Option<String> {
    let mut out = String::new();
    let mut rest = token;
    while let Some(c) = rest.chars().next() {
        if c == '\\' {
            if let Some(next) = rest[1..].chars().next().filter(char::is_ascii_punctuation) {
                out.push(next);
                rest = &rest[1 + next.len_utf8()..];
                continue;
            }
        }
        if c == '&' {
            if let Some(end) = rest.find(';').filter(|&end| {
                end > 1
                    && rest[1..end]
                        .bytes()
                        .all(|b| b.is_ascii_alphanumeric() || b == b'#')
            }) {
                let name = &rest[1..end];
                let decoded = match name {
                    "amp" => Some('&'),
                    "lt" => Some('<'),
                    "gt" => Some('>'),
                    "quot" => Some('"'),
                    "apos" => Some('\''),
                    _ => {
                        let number = name.strip_prefix('#')?;
                        match number.strip_prefix(['x', 'X']) {
                            Some(hex) => u32::from_str_radix(hex, 16).ok(),
                            None => number.parse().ok(),
                        }
                        .and_then(char::from_u32)
                    }
                };
                out.push(decoded?);
                rest = &rest[end + 1..];
                continue;
            }
        }
        out.push(c);
        rest = &rest[c.len_utf8()..];
    }
    Some(out)
}

/// `destination` written so that a Markdown parse reads it back: a backslash,
/// an angle bracket, and an `&` that would open a character reference are
/// escaped.
fn escaped(destination: &str) -> String {
    let mut out = String::new();
    for (at, c) in destination.char_indices() {
        let reference = c == '&' && {
            let rest = &destination[at + 1..];
            rest.find(';').is_some_and(|end| {
                end > 0
                    && rest[..end]
                        .bytes()
                        .all(|b| b.is_ascii_alphanumeric() || b == b'#')
            })
        };
        if matches!(c, '\\' | '<' | '>') || reference {
            out.push('\\');
        }
        out.push(c);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `part` of `source` rewritten with every relative destination under
    /// `up/`, and what it left.
    fn moved(source: &str, part: &str, cell: bool) -> (String, Vec<String>) {
        let body = crate::body::scan(source, source, 0);
        let from = source.find(part).expect("the part is in the source");
        let links = Links::of_file(&body, source).part(source, from..from + part.len());
        let (text, left) = links.rewritten(part, cell, |written| {
            match written.starts_with(['/', '#']) || crate::address::is_external(written) {
                true => Reach::Kept,
                false => Reach::At(format!("up/{written}")),
            }
        });
        (text, left.into_iter().map(|left| left.shown).collect())
    }

    /// A reference link whose definition stands outside the part becomes an
    /// inline link with the title, whatever its destination is, and a link or
    /// an image inside its text is an edit of its own.
    #[test]
    fn a_reference_link_takes_its_destination_from_a_definition_outside_the_part() {
        let source = "ONE [a][r] [r][] [r] ![i][r] [w][web] [h][own] [![p](p.png)][r] [![q][r]][web] END\n\n[r]: c.md \"T\"\n[web]: https://x.example/a_(b) (W)\n[own]: #own\n";
        let part = &source[..source.find(" END").expect("the end is there")];
        assert_eq!(
            moved(source, part, false),
            (
                "ONE [a](up/c.md \"T\") [r](up/c.md \"T\") [r](up/c.md \"T\") ![i](up/c.md \"T\") [w](<https://x.example/a_(b)> (W)) [h](#own) [![p](up/p.png)](up/c.md \"T\") [![q](up/c.md \"T\")](<https://x.example/a_(b)> (W))".to_string(),
                Vec::new()
            )
        );
    }

    /// A reference link whose definition is inside the part keeps its bytes,
    /// and the definition is rewritten once however many links share it.
    #[test]
    fn a_definition_inside_the_part_is_rewritten_once() {
        let source = "[a][r] and [b][r] and [c][s].\n\n[r]: <c d.md> 'T'\n[s]: c\\_d.md\n";
        assert_eq!(
            moved(source, source, false),
            (
                "[a][r] and [b][r] and [c][s].\n\n[r]: <up/c d.md> 'T'\n[s]: up/c_d.md\n"
                    .to_string(),
                Vec::new()
            )
        );
    }

    /// `part` of `source` as a copy writes it, with every relative
    /// destination under `up/`, and what it left.
    fn copied(source: &str, part: &str) -> (String, Vec<String>) {
        let body = crate::body::scan(source, source, 0);
        let from = source.find(part).expect("the part is in the source");
        let links = Links::copied(&body, source, 0, from..from + part.len())
            .expect("the part is a range of the source");
        let (text, left) = links.rewritten(part, false, |written| {
            match written.starts_with(['/', '#']) || crate::address::is_external(written) {
                true => Reach::Kept,
                false => Reach::At(format!("up/{written}")),
            }
        });
        (text, left.into_iter().map(|left| left.shown).collect())
    }

    /// A copy leaves no definition (#2552). Each reference link is inline
    /// with the title of its definition, a kept destination included, and a
    /// definition goes with its line whether a link uses it or not. The same
    /// source through [`Links::part`] keeps each definition, which is what
    /// `headwater split` writes.
    #[test]
    fn a_copy_writes_each_reference_link_inline_and_removes_each_definition() {
        let source = "[a][r] and [b][r] and [w][web], [web][] and [web].\n\n[r]: <c d.md> 'T'\n[web]: https://x.example/a \"W\"\n[unused]: d.md\n\nLast [![p](p.png)][r].\n";
        let part = source.trim_end();
        assert_eq!(
            copied(source, part),
            (
                "[a](<up/c d.md> 'T') and [b](<up/c d.md> 'T') and [w](https://x.example/a \"W\"), [web](https://x.example/a \"W\") and [web](https://x.example/a \"W\").\n\nLast [![p](up/p.png)](<up/c d.md> 'T')."
                    .to_string(),
                Vec::new()
            )
        );
        assert_eq!(
            moved(source, part, false).0,
            "[a][r] and [b][r] and [w][web], [web][] and [web].\n\n[r]: <up/c d.md> 'T'\n[web]: https://x.example/a \"W\"\n[unused]: d.md\n\nLast [![p](up/p.png)][r]."
        );
    }

    /// Where a definition stood, the copy holds the blank lines a reader
    /// expects and no more: one between two blocks, none at either end. Each
    /// line end that stays is the one the source wrote.
    #[test]
    fn a_removed_definition_leaves_no_run_of_blank_lines() {
        for (source, expected) in [
            // Between two blocks, with a blank line on each side.
            ("One.\n\n[r]: c.md\n\nTwo [r].", "One.\n\nTwo [r](up/c.md)."),
            // Two runs of definitions with a blank line between them.
            (
                "One [s].\n\n[r]: c.md\n\n[s]: d.md\n\nTwo.",
                "One [s](up/d.md).\n\nTwo.",
            ),
            // At the start and at the end of the copy.
            ("[r]: c.md\n\nOne [r].", "One [r](up/c.md)."),
            ("One [r].\n\n[r]: c.md", "One [r](up/c.md)."),
            ("[r]: c.md\n\n[s]: d.md", ""),
            // Under a heading with no blank line, the line alone goes.
            ("# H\n[r]: c.md\n\nOne [r].", "# H\n\nOne [r](up/c.md)."),
            // CRLF line ends, and a definition indented three spaces.
            (
                "One.\r\n\r\n   [r]: c.md\r\n\r\nTwo [r].",
                "One.\r\n\r\nTwo [r](up/c.md).",
            ),
            // A title on the line after the destination goes with it.
            (
                "One [r].\n\n[r]: c.md\n  \"T\"\n\nTwo.",
                "One [r](up/c.md \"T\").\n\nTwo.",
            ),
            // A definition in a block quote loses its own bytes alone.
            (
                "> One [r].\n>\n> [r]: c.md\n\nTwo.",
                "> One [r](up/c.md).\n>\n> \n\nTwo.",
            ),
            // Two runs with a paragraph between them: the paragraph stays.
            (
                "[r]: c.md\n\nOne [r] [s].\n\n[s]: d.md",
                "One [r](up/c.md) [s](up/d.md).",
            ),
            // A whole line and then a definition in a block quote: the mark
            // of the quote is not between two lines that go together.
            (
                "One [r] [s].\n\n[r]: c.md\n> [s]: d.md",
                "One [r](up/c.md) [s](up/d.md).\n\n> ",
            ),
            // Between two lists, and between a list and indented code, the
            // definition ended the list, and a comment that holds nothing
            // ends it in the copy.
            (
                "1. a [r]\n\n[r]: c.md\n\n1. again",
                "1. a [r](up/c.md)\n\n<!-- -->\n\n1. again",
            ),
            (
                "- a\n  more\n\n[r]: c.md\n[s]: d.md\n\n    code",
                "- a\n  more\n\n<!-- -->\n\n    code",
            ),
            ("- a\n\n[r]: c.md\n\n\tcode", "- a\n\n<!-- -->\n\n\tcode"),
            // Two runs with a blank line between them stand between two
            // lists as one does, and so does a label defined twice.
            (
                "1. one [a]\n\n[a]: c.md\n\n[b]: d.md\n\n1. again",
                "1. one [a](up/c.md)\n\n<!-- -->\n\n1. again",
            ),
            (
                "- one\n\n[a]: c.md\n\n[A]: d.md\n\n    code",
                "- one\n\n<!-- -->\n\n    code",
            ),
            // A definition indented one space is outside the list. So is one
            // after an item that ends in a line at the left margin.
            (
                "- one\n\n [a]: c.md\n\n- two",
                "- one\n\n <!-- -->\n\n- two",
            ),
            (
                "- one\nlazy\n\n[a]: c.md\n\n- two",
                "- one\nlazy\n\n<!-- -->\n\n- two",
            ),
            // A paragraph indented two spaces would be part of the item.
            (
                "- one\n\n[a]: c.md\n\n  para",
                "- one\n\n<!-- -->\n\n  para",
            ),
            // A list inside a list ends with it.
            (
                "- a\n  - b\n\n[a]: c.md\n\n- c",
                "- a\n  - b\n\n<!-- -->\n\n- c",
            ),
            // A definition inside an item ends a list of that item. The
            // comment stands at its indent, so the code stays in the item.
            (
                "- a\n  - b\n\n   [r]: c.md\n\n    code",
                "- a\n  - b\n\n   <!-- -->\n\n    code",
            ),
            // In a block quote the comment takes the place of the
            // definition, after the marks of the quote.
            (
                "> - one [a]\n>\n> [a]: c.md\n>\n> - two",
                "> - one [a](up/c.md)\n>\n> <!-- -->\n>\n> - two",
            ),
            (
                "> 1. one\n>\n> [a]: c.md\n>\n> [b]: d.md\n>\n>     code",
                "> 1. one\n>\n> \n>\n> <!-- -->\n>\n>     code",
            ),
            (
                "> - one\n>\n> [a]: c.md\n>\n> Two.",
                "> - one\n>\n> \n>\n> Two.",
            ),
            // Two groups, the second indented: one comment and not two.
            (
                "- one\n\n[a]: c.md\n\n [b]: d.md\n\n- two",
                "- one\n\n <!-- -->\n\n- two",
            ),
            // Three definitions on three lines, and then code.
            (
                "- a\n\n[r]: c.md\n[s]: d.md\n[t]: e.md\n\n    code",
                "- a\n\n<!-- -->\n\n    code",
            ),
            // A definition right under code that is part of an item, with no
            // blank line before it.
            (
                "- a\n\n      code\n[r]: c.md\n\n- b",
                "- a\n\n      code\n<!-- -->\n\n- b",
            ),
            // A later definition right under the code that follows: the
            // first run still decides for the code.
            (
                "- one\n\n[a]: c.md\n\n    code\n[b]: d.md",
                "- one\n\n<!-- -->\n\n    code",
            ),
            // The text above a run is the nearest line that is no
            // definition: a heading here, and no list.
            (
                "- x\n\n# H\n[r]: c.md\n\n[s]: d.md\n\n- b",
                "- x\n\n# H\n\n- b",
            ),
            // And a list item right under an earlier definition is that
            // text.
            (
                "[r]: c.md\n- a\n\n[s]: d.md\n\n- b",
                "- a\n\n<!-- -->\n\n- b",
            ),
            // A definition after the marker of an item in a block quote is
            // not alone on its line, and no comment takes its place.
            (
                "> - one\n> - [a]: c.md\n>\n> 1. two",
                "> - one\n> - \n>\n> 1. two",
            ),
            // An indented paragraph above is no list.
            ("  One.\n\n[r]: c.md\n\n- b", "  One.\n\n- b"),
            (
                "- a\r\n\r\n[r]: c.md\r\n\r\n- b",
                "- a\r\n\r\n<!-- -->\r\n\r\n- b",
            ),
            // A definition inside an item of the list ends nothing, and a
            // paragraph before the definition is no list.
            ("- a\n\n  [r]: c.md\n\n- b", "- a\n\n- b"),
            ("One.\n\n[r]: c.md\n\n- b", "One.\n\n- b"),
            ("- a\n\n[r]: c.md\n\nTwo.", "- a\n\nTwo."),
            // A line in a fence is code and not a definition.
            ("One.\n\n```\n[r]: c.md\n```", "One.\n\n```\n[r]: c.md\n```"),
        ] {
            assert_eq!(
                copied(source, source),
                (expected.to_string(), Vec::new()),
                "{source:?}"
            );
        }
    }

    /// A definition outside the copied part is not removed from it and is not
    /// in it, and its title still travels to each link.
    #[test]
    fn a_copy_of_a_part_reads_a_definition_outside_it_and_removes_none() {
        let source = "ONE [a][r] [x][web] END\n\n[r]: c.md \"T\"\n[web]: /abs.md\n";
        let part = &source[..source.find(" END").expect("the end is there")];
        assert_eq!(
            copied(source, part),
            (
                "ONE [a](up/c.md \"T\") [x](/abs.md)".to_string(),
                Vec::new()
            )
        );
        // A range that is not one of the source is no copy.
        let body = crate::body::scan(source, source, 0);
        assert!(Links::copied(&body, source, 0, 0..source.len() + 1).is_none());
    }

    /// A copy of a part of a body that opens after front matter: every offset
    /// of the parse counts from the start of the file, and the part does not
    /// open the body.
    #[test]
    fn a_copy_counts_its_ranges_from_where_the_body_and_the_part_open() {
        let file = "---\nid: X\n---\n\n# One\n\n[k][r]\n\n# Two\n\nSee [a][r] and [s].\n\n[s]: d.md 'S'\n\nEnd.\n\n[r]: c.md \"T\"\n";
        let opens = file.find("# One").expect("the body opens");
        let source = &file[opens..];
        let body = crate::body::scan(file, source, opens);
        let from = source.find("# Two").expect("the part opens");
        let to = source.find("\n\n[r]:").expect("the part ends");
        let links = Links::copied(&body, source, opens, from..to).expect("a range of the source");
        let (text, left) = links.rewritten(&source[from..to], false, |written| {
            Reach::At(format!("up/{written}"))
        });
        assert_eq!(
            (text.as_str(), left.len()),
            (
                "# Two\n\nSee [a](up/c.md \"T\") and [s](up/d.md 'S').\n\nEnd.",
                0
            )
        );
    }

    /// A text with a definition and no link is not empty, because the
    /// definition is removed, and a text with neither is.
    #[test]
    fn links_are_empty_where_nothing_is_rewritten_or_removed() {
        let read = |source: &str| {
            let body = crate::body::scan(source, source, 0);
            Links::copied(&body, source, 0, 0..source.len()).expect("a range of the source")
        };
        assert!(read("Plain text.").is_empty());
        assert!(!read("Plain text.\n\n[r]: c.md").is_empty());
        assert!(!read("A [link](c.md).").is_empty());
        assert!(!read("<a href=\"c.md\">a</a>").is_empty());
    }

    /// A caller that put bytes before the text moves each link and each
    /// removed definition with it.
    #[test]
    fn a_moved_copy_removes_the_definition_where_it_now_stands() {
        let source = "One [r].\n\n[r]: c.md\n\nTwo [r].";
        let body = crate::body::scan(source, source, 0);
        let links = Links::copied(&body, source, 0, 0..source.len())
            .expect("a range of the source")
            .moved(|at| at + 3);
        let (text, left) = links.rewritten(&format!(">> {source}"), false, |written| {
            Reach::At(format!("up/{written}"))
        });
        assert_eq!(
            (text.as_str(), left.len()),
            (">> One [r](up/c.md).\n\nTwo [r](up/c.md).", 0)
        );
    }

    /// A second definition of a label goes with the first (#2552), whatever
    /// the case of its label. Left in a copy, it would be the first definition
    /// of that label in the file the copy lands in.
    #[test]
    fn each_definition_of_one_label_is_removed_from_a_copy() {
        for (source, expected) in [
            ("One [r].\n\n[r]: c.md\n\n[r]: d.md", "One [r](up/c.md)."),
            (
                "One [r].\n\n[r]: c.md\n[R]: d.md\n[r]: e.md\n\nTwo.",
                "One [r](up/c.md).\n\nTwo.",
            ),
            (
                "[R]: d.md\n\nOne [r].\n\n> [r]: c.md\n\nTwo.",
                "One [r](up/d.md).\n\n> \n\nTwo.",
            ),
        ] {
            assert_eq!(
                copied(source, source),
                (expected.to_string(), Vec::new()),
                "{source:?}"
            );
        }
    }

    /// A label defined twenty times leaves no definition in a copy: the
    /// scan reads on until a parse reports none.
    #[test]
    fn a_label_defined_twenty_times_leaves_no_definition() {
        let source = format!("One [r].\n\n{}\nTwo.", "[r]: c.md\n\n".repeat(20));
        assert_eq!(
            copied(&source, &source),
            ("One [r](up/c.md).\n\nTwo.".to_string(), Vec::new())
        );
    }

    /// A title or a destination that arrives from a definition is written for
    /// the place its link stands in. In a cell of a table a `|` is escaped. A
    /// title over two lines is written on one, so a row and a heading do not
    /// end inside it. A definition in a block quote leaves the marks of the
    /// quote out of the title.
    #[test]
    fn a_title_from_a_definition_is_written_for_a_cell_a_heading_and_a_quote() {
        for (source, part, expected) in [
            (
                "| A | B |\n|---|---|\n| [x][r] | two |\n\n[r]: c.md \"Pump | Docs\"\n",
                "| A | B |\n|---|---|\n| [x][r] | two |",
                "| A | B |\n|---|---|\n| [x](up/c.md \"Pump \\| Docs\") | two |",
            ),
            (
                "| A | B |\n|---|---|\n| [x][r] [y](e\\|f.md) | two |\n\nOut [x][r].\n\n[r]: https://x.example/?q=a|b\n",
                "| A | B |\n|---|---|\n| [x][r] [y](e\\|f.md) | two |\n\nOut [x][r].",
                "| A | B |\n|---|---|\n| [x](https://x.example/?q=a\\|b) [y](up/e\\|f.md) | two |\n\nOut [x](https://x.example/?q=a|b).",
            ),
            (
                "# Head [x][r]\n\n| A |\n|---|\n| [x][r] |\n\n[r]: c.md\n  \"Pump\n  docs\"\n",
                "# Head [x][r]\n\n| A |\n|---|\n| [x][r] |",
                "# Head [x](up/c.md \"Pump docs\")\n\n| A |\n|---|\n| [x](up/c.md \"Pump docs\") |",
            ),
            // A link before the table is in no cell, and one in the last
            // cell of the table is in one.
            (
                "Lead [x][r].\n\n| A |\n|---|\n| [x][r] |\n\n[r]: c.md \"P | D\"\n",
                "Lead [x][r].\n\n| A |\n|---|\n| [x][r] |",
                "Lead [x](up/c.md \"P | D\").\n\n| A |\n|---|\n| [x](up/c.md \"P \\| D\") |",
            ),
            (
                "One [y][s].\n\n> [s]: c.md\n> \"T\n> U\"\n\nTwo.",
                "One [y][s].",
                "One [y](up/c.md \"T U\").",
            ),
            (
                "One [y][s] and [z][t].\n\n> > [s]: c.md '> T'\n> > [t]: d.md\n> > (a\n> > b)\n\nTwo.",
                "One [y][s] and [z][t].",
                "One [y](up/c.md '> T') and [z](up/d.md (a b)).",
            ),
        ] {
            assert_eq!(
                copied(source, part),
                (expected.to_string(), Vec::new()),
                "{source:?}"
            );
        }
    }

    /// In a table row a `|` of a new destination is escaped, one the row
    /// already escapes in the text of a link stays as it is, and a title over
    /// two lines is written on one.
    #[test]
    fn a_row_of_a_table_stays_one_row_of_the_same_cells() {
        let source = "| A | B |\n|---|---|\n| [x\\|y][r] | [z](c\\|d.md) <a href=\"e\\|f.md\">e</a> |\n\n[r]: g|h.md \"T|\nU\"\n";
        let row = source.lines().nth(2).expect("the row");
        assert_eq!(
            moved(source, row, true),
            (
                "| [x\\|y](up/g\\|h.md \"T\\| U\") | [z](up/c\\|d.md) <a href=\"up/e\\|f.md\">e</a> |"
                    .to_string(),
                Vec::new()
            )
        );
    }

    /// A link or a tag that runs past the end of the part is named and stays,
    /// and one that opens before it belongs to the part before.
    #[test]
    fn a_link_across_the_end_of_a_part_is_named() {
        let source =
            "one [a\nb](c.md) two\n\n<p><a href=\"d.md\">d</a>\n<a href=\"e.md\">e</a></p>\n";
        assert_eq!(
            moved(source, "one [a\n", false),
            ("one [a\n".to_string(), vec!["[a".to_string()])
        );
        assert_eq!(
            moved(source, "b](c.md) two\n", false),
            ("b](c.md) two\n".to_string(), Vec::new())
        );
        assert_eq!(
            moved(source, "<p><a href=\"d.", false),
            ("<p><a href=\"d.".to_string(), vec!["d.".to_string()])
        );
    }

    /// An address in angle brackets leaves the repository, with a scheme or
    /// as mail with none, so neither is rewritten or named.
    #[test]
    fn an_address_in_angle_brackets_is_never_asked_about() {
        let source = "<a@b.example> and <https://x.example> and [c](c.md)\n";
        assert_eq!(
            moved(source, source, false),
            (
                "<a@b.example> and <https://x.example> and [c](up/c.md)\n".to_string(),
                Vec::new()
            )
        );
    }

    #[test]
    fn a_path_is_counted_from_its_directory_and_written_from_another() {
        assert_eq!(
            reached("docs/a", "../b/./c.md").as_deref(),
            Some("docs/b/c.md")
        );
        assert_eq!(reached("docs/a", "../..").as_deref(), Some(""));
        assert_eq!(reached("docs/a", "../../../c.md"), None);
        assert_eq!(reached("", "c.md").as_deref(), Some("c.md"));
        assert_eq!(relative("docs/a", ""), "../../");
        assert_eq!(relative("docs/a", "docs"), "../../docs");
    }
}
