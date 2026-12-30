// SPDX-License-Identifier: Apache-2.0
//! Sentence segmentation, over the text this document's own author wrote.
//!
//! [The check layer](../../../../docs/spec/check-layer.md#the-correctness-roots)
//! puts segmentation on the correctness-root list, and
//! [Q5](../../../../docs/spec/decisions.md#q5--voice-checking-depth) says why
//! it is there rather than the pattern sets: over this repository's own
//! specification, most errors of a lexical checker came from the decision about
//! which text is a sentence, and 32 of 58 sentence-length errors on one landing
//! were defects in the splitter. So this module carries conformance fixtures
//! the way a check carries a failing one: each case under
//! `engine/crates/doc/fixtures/sentences/` records the sentences of one body,
//! and `segmented_documents_produce_the_recorded_sentences` in
//! `tests/fixtures.rs` holds them. Q5 recorded the count and not the 32 cases,
//! so they were not preserved. The set is rebuilt from the three rules below
//! and from each failure class the inline tests name.
//!
//! # What this splitter does not have to do
//!
//! `tools/ste-lint.py` is the same job on raw lines, and most of it is
//! Markdown removal: code spans to one token, link syntax to its text, emphasis
//! markers deleted, entities dropped. None of that is here, because
//! [`crate::body`] is a CommonMark parse and hands over the text a reader sees,
//! already split into runs that say who wrote each one. That is the whole of
//! the difference between the two, and it is the part Q5 measured as the larger
//! error source.
//!
//! # Three rules, and each one is a measured failure of the alternative
//!
//! **A sentence ends at a terminator that a new sentence follows.** A period,
//! a question mark or an exclamation mark, then space, then a character that
//! opens a sentence. A splitter that ends at every period merges nothing and
//! splits `cf. the projection` into two.
//!
//! **A terminator inside code is not a terminator.** `12.md` and `tools/x.py`
//! end no sentence, and the parser marks that run [`Ownership::Code`] without
//! any rule here knowing what a file name looks like.
//!
//! **A quoted block holds no sentence of this document.** [Authoring and lifecycle](../../../../docs/spec/authoring-and-lifecycle.md#what-a-lexical-rule-gets-wrong-and-where-posture-comes-from)
//! rules that a quotation is outside every voice rule by construction, and this
//! is that construction: a block another author wrote produces no sentence, so
//! no rule downstream declares an exemption for one.
//!
//! # An address or a file path is text and is not prose
//!
//! A reader sees `https://example.org/behaviour`, so it stays in
//! [`Sentence::text`] and [`Sentence::authored`]. Its letters are no words of
//! this author, and a correction of one breaks the address. So
//! [`Sentence::prose`] leaves it out for the rules that read words, and
//! [`Sentence::addresses`] says where it is, so that no patch goes into it
//! (#2861). A file path such as `docs/behaviour.md` is one of them, because a
//! correction breaks it the same way (#2891).
//! [`addresses`] holds what counts as one and where it ends. It reads
//! the joined text of a block, because the parser cuts an address into several
//! runs at a `_`, a `&`, an escape and an entity.

use crate::body::{Block, BlockKind, Body, Link, LinkForm, Ownership, Run};
use headwater_yaml::{Position, Span};

/// The abbreviations whose period ends no sentence.
///
/// The list is closed and short on purpose. Each entry is a string that a unit
/// test in this file holds, because the list serves every corpus the engine
/// reads and not only this one.
///
/// The dotted forms `U.S.`, `U.K.`, `a.m.`, `p.m.` and `Ph.D.` come from the
/// U.S. GPO Style Manual (2016), chapter 9, "Abbreviations and letter symbols"
/// (#1185). They are here because a name often follows them, and a name opens
/// with a capital or, since #1151, with a lower-case word such as `iPhone`.
/// The titles `Mr.`, `Mrs.`, `Dr.` and `St.` of that chapter are omitted on
/// purpose. `Dr.` and `St.` also end real sentences as `drive` and `street`,
/// and a title is not dotted, so it waits on its own evidence.
///
/// `U.S.C.` is the citation form of the United States Code in the same manual
/// and in the Bluebook, as in `12 U.S.C. 101` (#1228). No space follows its
/// inner periods, so they never reach this list. Its final period meets the
/// section number, and a digit opens a sentence, so without an entry one
/// citation split into three sentences.
///
/// A dotted entry matches in any case, so `u.s.` and `PH.D.` hold as well.
///
/// An entry matches prose letters only. A letter inside a code span is part
/// of a name, so the period after `` `--no` `` or `` `etc` `` ends the
/// sentence when a sentence opens after it (#1262).
///
/// The cost: an entry in prose suppresses the split without condition. A real sentence
/// end on an entry, as in `sold in the U.S. The next` or `set out in 5 U.S.C.
/// The next`, joins with the sentence after it. For `U.S.C.` the cost also
/// covers a next sentence that opens with a number, as in `set out in 5
/// U.S.C. 12 agencies read it`, because the section number that the entry
/// exists for is a number too. The dotted forms end a sentence less often than
/// a name or a number follows them, so the list takes that cost.
const ABBREVIATIONS: [&str; 14] = [
    "e.g.", "i.e.", "cf.", "etc.", "vs.", "al.", "approx.", "no.", "U.S.", "U.K.", "a.m.", "p.m.",
    "Ph.D.", "U.S.C.",
];

/// One sentence of one document.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sentence {
    /// The text a reader sees, code spans included. This is what a length rule
    /// counts, because a reader reads the code span too.
    pub text: String,
    /// The same sentence with every run that this document's author did not
    /// write as prose removed: code spans, and quoted text. This is what a
    /// voice rule reads, and the removal is the parser's rather than a rule's.
    pub authored: String,
    /// [`Sentence::authored`] with one space in place of each web address, mail
    /// address or file path. This is what a rule about single words reads, and
    /// the word it reports is one that a patch may change.
    pub prose: String,
    /// Where each address or path of the sentence is in the source, in order.
    pub addresses: Vec<Span>,
    /// The byte range of each of [`Sentence::addresses`] in
    /// [`Sentence::authored`], for a rule that looks for an address by name.
    pub authored_addresses: Vec<std::ops::Range<usize>>,
    /// The word count ASD-STE100 rule 6.3 limits.
    ///
    /// A token counts when it holds a letter or a digit, so a lone dash counts
    /// as nothing. A code span counts as one word however many words it holds,
    /// and so does a parenthetical: both are the help text of the rule itself,
    /// and `tools/ste-lint.py` already counts this corpus that way.
    pub words: usize,
    pub span: Span,
    /// The kind of block this sentence came from.
    ///
    /// A rule about running prose is not a rule about a heading or a table
    /// cell, and nothing downstream can tell the three apart from the text.
    /// The parser knows, so it says.
    pub kind: BlockKind,
}

/// A parenthetical counts as one word, however long it is.
fn collapse_parentheticals(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut depth = 0usize;
    for c in text.chars() {
        match c {
            '(' => {
                if depth == 0 {
                    out.push_str(" parenthetical ");
                }
                depth += 1;
            }
            ')' => depth = depth.saturating_sub(1),
            _ if depth == 0 => out.push(c),
            _ => {}
        }
    }
    out
}

/// Every sentence of a body, in document order.
pub fn of(body: &Body) -> Vec<Sentence> {
    let links = Links::of(&body.links);
    body.blocks
        .iter()
        .flat_map(|block| of_block(block, &links))
        .collect()
}

/// The links of a body, indexed so that whether an offset falls inside one is
/// a binary search rather than a scan of every link (#1968).
///
/// `starts` holds the start offset of each link, sorted, and `reach[i]` the
/// furthest end offset of the links `0..=i` in that order. An offset is inside
/// a link exactly when some link that starts at or before it ends after it,
/// which is when the reach of the last such link passes it. The answer is the
/// same as the scan's whatever order the parse gave the links in, and whether
/// or not one link holds another.
struct Links {
    starts: Vec<usize>,
    reach: Vec<usize>,
    /// The start and the end offset of every link, sorted. An address crosses
    /// none of them.
    edges: Vec<usize>,
    /// The links written `<…>`, as offsets, sorted. No two of them overlap.
    autolinks: Vec<(usize, usize)>,
}

impl Links {
    fn of(links: &[Link]) -> Links {
        let mut spans: Vec<(usize, usize)> = links
            .iter()
            .map(|link| (link.span.start.offset, link.span.end.offset))
            .collect();
        spans.sort_unstable();
        let mut reach = Vec::with_capacity(spans.len());
        let mut furthest = 0usize;
        for &(_, end) in &spans {
            furthest = furthest.max(end);
            reach.push(furthest);
        }
        let mut edges: Vec<usize> = spans.iter().flat_map(|&(a, b)| [a, b]).collect();
        edges.sort_unstable();
        let mut autolinks: Vec<(usize, usize)> = links
            .iter()
            .filter(|link| matches!(link.form, LinkForm::Autolink | LinkForm::Email))
            .map(|link| (link.span.start.offset, link.span.end.offset))
            .collect();
        autolinks.sort_unstable();
        Links {
            starts: spans.into_iter().map(|(start, _)| start).collect(),
            reach,
            edges,
            autolinks,
        }
    }

    /// Whether a link starts or ends in the source from `from` to `to`, both
    /// included.
    fn edge_between(&self, from: usize, to: usize) -> bool {
        let at = self.edges.partition_point(|&edge| edge < from);
        self.edges.get(at).is_some_and(|&edge| edge <= to)
    }

    /// Whether the source offset `at` is inside a link written `<…>`.
    fn autolink_holds(&self, at: usize) -> bool {
        let opened = self.autolinks.partition_point(|&(start, _)| start <= at);
        opened > 0 && self.autolinks[opened - 1].1 > at
    }

    fn hold(&self, at: usize) -> bool {
        let opened = self.starts.partition_point(|&start| start <= at);
        opened > 0 && self.reach[opened - 1] > at
    }
}

/// The text of one block with the tables that turn a character offset into a
/// run, a byte offset and a position in constant or logarithmic time.
///
/// The sentence reader asks for a character offset many times for each
/// sentence. Before #1968 each question walked the runs of the block from the
/// first and counted the characters of each, so a paragraph of many sentences,
/// or one long run, took time in proportion to its square.
struct Layout<'a> {
    block: &'a Block,
    /// The text a reader sees: the runs of the block, joined.
    text: String,
    chars: Vec<char>,
    /// The byte offset in `text` of each character, and of the end.
    bytes: Vec<usize>,
    /// The character offset where each run starts, and the end of the last.
    starts: Vec<usize>,
}

impl<'a> Layout<'a> {
    fn of(block: &'a Block) -> Layout<'a> {
        let text: String = block.runs.iter().map(|run| run.text.as_str()).collect();
        let mut chars = Vec::new();
        let mut bytes = Vec::new();
        for (byte, c) in text.char_indices() {
            chars.push(c);
            bytes.push(byte);
        }
        bytes.push(text.len());
        let mut starts = Vec::with_capacity(block.runs.len() + 1);
        let mut at = 0usize;
        for run in &block.runs {
            starts.push(at);
            at += run.text.chars().count();
        }
        starts.push(at);
        Layout {
            block,
            text,
            chars,
            bytes,
            starts,
        }
    }

    /// The run that holds the character at `index`, and none past the end.
    ///
    /// An empty run holds no character, so the run found is the last one that
    /// starts at or before `index`, which is the first run whose end passes it.
    fn run_at(&self, index: usize) -> Option<usize> {
        let runs = self.block.runs.len();
        if index >= self.starts[runs] {
            return None;
        }
        Some(self.starts[..runs].partition_point(|&start| start <= index) - 1)
    }

    /// The text between two character offsets.
    fn slice(&self, from: usize, to: usize) -> &str {
        &self.text[self.bytes[from]..self.bytes[to]]
    }
}

/// The sentences of one block, and none for a block that holds no prose.
fn of_block(block: &Block, links: &Links) -> Vec<Sentence> {
    if block.quote_depth > 0 || matches!(block.kind, BlockKind::Code | BlockKind::Html) {
        return Vec::new();
    }
    let layout = Layout::of(block);
    let chars = &layout.chars;
    let addresses = addresses(&layout, links);

    let mut sentences = Vec::new();
    let mut start = 0usize;
    let mut index = 0usize;
    while index < chars.len() {
        if ends_a_sentence(&layout, index, links) {
            // The break is after the terminator and any closing punctuation,
            // and the whitespace between the two sentences belongs to neither.
            let end = index + 1;
            push(&mut sentences, &layout, &addresses, start, end);
            start = skip_space(chars, end);
            index = start;
            continue;
        }
        index += 1;
    }
    push(&mut sentences, &layout, &addresses, start, chars.len());
    sentences
}

/// Whether the character at `index` closes a sentence.
fn ends_a_sentence(layout: &Layout, index: usize, links: &Links) -> bool {
    let chars = &layout.chars;
    let c = chars[index];
    if !matches!(c, '.' | '!' | '?') {
        return false;
    }
    // A period inside a code span is part of a name, and the parser is what
    // knows that. See the module comment.
    if ownership_at(layout, index) == Ownership::Code {
        return false;
    }
    // Closing quotation and brackets ride with the sentence that ends.
    let mut after = index + 1;
    while matches!(chars.get(after), Some('"' | '\'' | '”' | '’' | ')' | ']')) {
        after += 1;
    }
    // The end of the block ends the sentence in it.
    let Some(next) = chars.get(after) else {
        return true;
    };
    if !next.is_whitespace() {
        return false;
    }
    if c == '.' && closes_an_abbreviation(layout, index) {
        return false;
    }
    let opening = skip_space(chars, after);
    match chars.get(opening) {
        None => true,
        // A run of questions may continue in lower case, and a period may not:
        // splitting on `cf. the projection` is the failure that guard prevents.
        Some(_) if c != '.' => true,
        // A code span opens a sentence whatever letter it starts with. The
        // parser removed the backticks, so `\`scope()\` is a method` reaches
        // this rule as a lower-case `s`, and the case test alone would merge it
        // into the sentence before it. Found by differential against
        // `tools/ste-lint.py`, which stands a `CODE` token in its place and so
        // never met this.
        Some(_) if ownership_at(layout, opening) == Ownership::Code => true,
        // A link opens a sentence on the same terms and for the same reason.
        // The parser removed the brackets, so `[spec 1](…) explicitly forswears
        // that` reaches this rule as a lower-case `s`.
        Some(_) if opens_a_link(layout, opening, links) => true,
        // A name can open in lower case, and its shape says it is a name and
        // not the tail of an abbreviation the list misses: `n8n`, `macOS`, or
        // an issue reference such as `#791`. The case test alone merged each
        // of these into the sentence before it (#1151).
        Some(_) if opens_as_a_name(chars, opening) => true,
        Some(next) => opens_a_sentence(*next),
    }
}

/// Whether a character can open the next sentence.
///
/// A sentence of this corpus opens with a capital, a digit, a quotation, a
/// bracket, a code span or an emphasis marker. A plain word in lower case does
/// not open one, and that is the guard that keeps an abbreviation the list
/// below misses from splitting a sentence in two. The two exceptions are a name
/// whose shape says it is a name and an issue reference, and
/// [`opens_as_a_name`] holds both.
fn opens_a_sentence(c: char) -> bool {
    c.is_uppercase()
        || c.is_ascii_digit()
        || matches!(c, '"' | '“' | '(' | '[' | '`' | '*' | '_' | '§')
}

/// Whether the text at `opening` is a name or an issue reference that opens a
/// sentence in lower case.
///
/// Two shapes qualify. The first is `#` followed by a digit, because an issue
/// reference cannot be the tail of an abbreviation. The second is a token that
/// holds a lower-case letter and also holds a digit or a capital after its
/// first character: `n8n`, `macOS`, `artifactContext`. The token is the run of
/// letters and digits that starts at `opening`, so `n8n's` reads as `n8n`. A
/// plain lower-case word such as `and` or `npm` does not qualify, and that
/// keeps the guard in [`opens_a_sentence`] whole.
///
/// This is a shape rule and not a declared list of names (#1151). Add a list
/// beside `retired_terms` in the overlay if a corpus shows more than a handful
/// of plain lower-case names that open a sentence and join past the length
/// limit.
fn opens_as_a_name(chars: &[char], opening: usize) -> bool {
    if chars.get(opening) == Some(&'#') {
        return matches!(chars.get(opening + 1), Some(c) if c.is_ascii_digit());
    }
    let token: Vec<char> = chars[opening..]
        .iter()
        .copied()
        .take_while(|c| c.is_alphanumeric())
        .collect();
    token.iter().any(|c| c.is_lowercase())
        && token
            .iter()
            .skip(1)
            .any(|c| c.is_ascii_digit() || c.is_uppercase())
}

/// Whether the character at `index` is inside a prose link.
///
/// A link is the second construct whose markup the parse removed, and the two
/// have to be recognized here rather than by a rule that reads the text: a rule
/// downstream sees the link's text and nothing that says it was a link.
fn opens_a_link(layout: &Layout, index: usize, links: &Links) -> bool {
    links.hold(position(layout, index).offset)
}

fn closes_an_abbreviation(layout: &Layout, index: usize) -> bool {
    let chars = &layout.chars;
    ABBREVIATIONS.iter().any(|abbreviation| {
        let letters: Vec<char> = abbreviation.chars().collect();
        if letters.len() > index + 1 {
            return false;
        }
        let from = index + 1 - letters.len();
        // A word boundary in front, so that `St.` does not match inside
        // `cost.` and hide a real sentence end.
        if from > 0 && chars[from - 1].is_alphanumeric() {
            return false;
        }
        // Prose letters only. The parse removed the backticks, so the tail
        // of a code span such as `--no` reads as `no.` with the period after
        // it (#1262). The test is per character, because a span can hold
        // only part of an entry.
        letters.iter().enumerate().all(|(offset, letter)| {
            chars[from + offset].eq_ignore_ascii_case(letter)
                && ownership_at(layout, from + offset) != Ownership::Code
        })
    })
}

fn skip_space(chars: &[char], from: usize) -> usize {
    let mut at = from;
    while matches!(chars.get(at), Some(c) if c.is_whitespace()) {
        at += 1;
    }
    at
}

/// The ownership of the run that holds the character at `index`.
fn ownership_at(layout: &Layout, index: usize) -> Ownership {
    match layout.run_at(index) {
        Some(run) => layout.block.runs[run].ownership,
        None => Ownership::Authored,
    }
}

fn push(
    sentences: &mut Vec<Sentence>,
    layout: &Layout,
    addresses: &[Address],
    start: usize,
    end: usize,
) {
    let length = layout.chars.len();
    let text = layout.slice(start.min(length), end.min(length));
    if text.trim().is_empty() {
        return;
    }
    let addresses = clipped(addresses, start, end);
    let (authored, authored_addresses) = authored_between(layout, &addresses, start, end);
    sentences.push(Sentence {
        authored,
        authored_addresses,
        prose: prose_between(layout, &addresses, start, end),
        addresses: addresses
            .iter()
            .map(|&(from, to)| Span::new(position(layout, from), end_position(layout, to)))
            .collect(),
        words: words_between(layout, start, end),
        span: Span::new(position(layout, start), position(layout, end)),
        text: text.trim().to_string(),
        kind: layout.block.kind,
    });
}

/// The words of one sentence, with each code span counted as one.
fn words_between(layout: &Layout, start: usize, end: usize) -> usize {
    let mut countable = String::new();
    for (run, text) in overlapping(layout, start, end) {
        match run.ownership {
            Ownership::Code => countable.push_str(" code "),
            _ => countable.push_str(text),
        }
    }
    collapse_parentheticals(&countable)
        .split_whitespace()
        .filter(|token| token.chars().any(|c| c.is_alphanumeric()))
        .count()
}

/// Each run that overlaps a range, with the part of its text inside the range.
///
/// Only the runs from the one that holds `start` onward are visited, and the
/// walk stops at the first run that starts at or past `end`.
fn overlapping<'a>(layout: &'a Layout, start: usize, end: usize) -> Vec<(&'a Run, &'a str)> {
    let runs = &layout.block.runs;
    let first = layout.starts[..runs.len()]
        .partition_point(|&from| from <= start)
        .saturating_sub(1);
    let mut out = Vec::new();
    for (index, run) in runs.iter().enumerate().skip(first) {
        let (from, to) = (layout.starts[index], layout.starts[index + 1]);
        if from >= end {
            break;
        }
        let (lower, upper) = (from.max(start), to.min(end));
        if lower < upper {
            out.push((run, layout.slice(lower, upper)));
        }
    }
    out
}

/// The part of one sentence that this document's own author wrote as prose, and
/// where each address is in it.
fn authored_between(
    layout: &Layout,
    addresses: &[Address],
    start: usize,
    end: usize,
) -> (String, Vec<std::ops::Range<usize>>) {
    let mut out = String::new();
    let mut ranges = Vec::new();
    let mut at = start;
    for &(from, to) in addresses {
        push_authored(&mut out, layout, at, from);
        let low = out.len();
        push_authored(&mut out, layout, from, to);
        ranges.push(low..out.len());
        at = to;
    }
    push_authored(&mut out, layout, at, end);
    // An address holds no white space at either end, so the trim cuts none.
    let cut = out.len() - out.trim_start().len();
    for range in &mut ranges {
        *range = range.start - cut..range.end - cut;
    }
    (out.trim().to_string(), ranges)
}

fn push_authored(out: &mut String, layout: &Layout, start: usize, end: usize) {
    for (run, text) in overlapping(layout, start, end) {
        if run.ownership == Ownership::Authored {
            out.push_str(text);
        }
    }
}

/// The part of one sentence that is prose: the text of [`authored_between`],
/// with one space in place of each address.
fn prose_between(layout: &Layout, addresses: &[Address], start: usize, end: usize) -> String {
    let mut out = String::new();
    let mut at = start;
    for &(from, to) in addresses {
        push_authored(&mut out, layout, at, from);
        out.push(' ');
        at = to;
    }
    push_authored(&mut out, layout, at, end);
    out.trim().to_string()
}

/// The character range of one address in the text of a block.
type Address = (usize, usize);

/// The part of each address that lies in one sentence.
///
/// An address can cross the end of a sentence, as in `https://a.org/x(y.) Next`:
/// the bracket after the period opens the text of the next one.
fn clipped(addresses: &[Address], start: usize, end: usize) -> Vec<Address> {
    let first = addresses.partition_point(|&(_, to)| to <= start);
    addresses[first..]
        .iter()
        .take_while(|&&(from, _)| from < end)
        .map(|&(from, to)| (from.max(start), to.min(end)))
        .collect()
}

/// The web addresses, mail addresses and file paths in the text that the author
/// of this block wrote, in order, and none that overlaps another.
///
/// A link written `<…>` is one address, whatever its scheme, and the parser
/// gives its end. Any other address is found in a stretch of authored text that
/// no code, HTML, quotation or edge of a link cuts, and [`bare`] reads it.
///
/// A file path is one of them, and [`is_path`] holds its form. `and/or` and
/// `docs/behaviour` have the same shape, so a separator alone makes no path. The
/// marks that do are ones that prose does not write: a file extension, a
/// separator at one end, a name that starts with one period, and a root. The cost
/// is a lost space before a small letter, as in `behaviour.then`, which reads as
/// a file name. A name with no separator is in because it is the usual way to
/// name a file in a sentence, and a correction breaks it in the same way (#2891).
///
/// `doi:` and `urn:` outside `<…>` are no address.
fn addresses(layout: &Layout, links: &Links) -> Vec<Address> {
    let runs = &layout.block.runs;
    let mut out = Vec::new();
    let mut at = 0usize;
    while at < runs.len() {
        let from = layout.starts[at];
        let first = &runs[at];
        at += 1;
        if first.ownership != Ownership::Authored {
            continue;
        }
        let autolink = links.autolink_holds(first.span.start.offset);
        while at < runs.len()
            && runs[at].ownership == Ownership::Authored
            && !links.edge_between(runs[at - 1].span.end.offset, runs[at].span.start.offset)
        {
            at += 1;
        }
        let to = layout.starts[at];
        if autolink {
            out.push((from, to));
        } else {
            bare(&layout.chars, from, to, &mut out);
        }
    }
    out
}

/// The addresses written without angle brackets between two character offsets,
/// and the paths in the text between two of them.
///
/// Each character is read a fixed number of times: the walk back from a `://`
/// or an `@` stops at the character that ended the last address, and the search
/// goes on from the end of the address it finds.
fn bare(chars: &[char], from: usize, to: usize, out: &mut Vec<Address>) {
    let chars = &chars[..to];
    let mut at = from;
    let mut gap = from;
    while at < to {
        match opening(chars, from, at) {
            Some(start) => {
                let end = ending(chars, start);
                paths(&chars[..start], from, gap, out);
                out.push((start, end));
                at = end;
                gap = end;
            }
            None => at += 1,
        }
    }
    paths(chars, from, gap, out);
}

/// Whether `term` holds an address or a path, or a separator between two names.
///
/// A list that names such a term means the address or the path itself, so its
/// rule looks for it in [`Sentence::authored`] (#2891). `docs/old` alone is no
/// path, but it is the folder of one in `docs/old/a.md`.
pub fn names_an_address(term: &str) -> bool {
    let chars: Vec<char> = term.chars().collect();
    let mut found = Vec::new();
    bare(&chars, 0, chars.len(), &mut found);
    !found.is_empty() || names(&chars).count() > 1
}

/// How many starts inside one token are read again after a start that is no
/// path. Only an opening bracket or a single quotation mark gives such a start,
/// because every other mark also ends the part that [`is_path`] reads. Without a
/// limit, `a(a(a(…` takes time in proportion to its square.
const NESTED: usize = 8;

/// The file paths between `gap` and the end of `chars`, in a stretch of text that
/// starts at `from`.
fn paths(chars: &[char], from: usize, gap: usize, out: &mut Vec<Address>) {
    let mut at = gap;
    let mut nested = 0;
    while at < chars.len() {
        let starts = at == from
            || match chars[at - 1] {
                '(' | '[' | '{' | '\'' | '\u{2018}' | '\u{2019}' => {
                    nested += 1;
                    nested <= NESTED
                }
                '>' | '#' | '?' => false,
                c => ends_form(c),
            };
        if ends_form(chars[at]) {
            nested = 0;
        }
        if starts && is_path(chars, at) {
            let end = ending(chars, at);
            out.push((at, end));
            at = end;
        } else {
            at += 1;
        }
    }
}

/// Whether the form of a path is read no further than `c`: a character that ends
/// an address whatever is before it, or a mark that puts a line number, a
/// fragment or another item after the path.
fn ends_form(c: char) -> bool {
    c.is_whitespace()
        || matches!(
            c,
            '<' | '>'
                | '"'
                | '\u{201C}'
                | '\u{201D}'
                | '\u{2014}'
                | ':'
                | ','
                | ';'
                | '='
                | '|'
                | '#'
                | '?'
        )
}

/// Whether the token at `start` has the form of a file path: a root and a name,
/// a last name with a file extension, or two names or more with a separator at
/// one end or one period, and no more, at the start of one.
fn is_path(chars: &[char], start: usize) -> bool {
    let drive = matches!(chars[start..], [letter, ':', next, ..]
        if letter.is_ascii_alphabetic() && separator(next));
    let start = if drive { start + 2 } else { start };
    let length = chars[start..]
        .iter()
        .take_while(|c| !ends_form(**c))
        .count();
    let token = &chars[start..ending(&chars[..start + length], start)];
    if wrapped(token) {
        return false;
    }
    let count = names(token).count();
    let root = token.split(|c| separator(*c)).next().unwrap_or_default();
    let rooted = drive || matches!(root, ['.'] | ['.', '.'] | ['~']);
    let ended = |c: Option<&char>| c.is_some_and(|c| separator(*c));
    let marked = ended(token.first())
        || ended(token.last())
        || names(token).any(|name| name[0] == '.' && name[1] != '.');
    (rooted && count > 0) || (marked && count > 1) || has_extension(token)
}

/// Whether a token opens with a mark around a path and not with its first name:
/// a single quotation mark, or a bracket that the token closes at its end or not
/// at all. `(docs/a.md)` and `(docs/a.md` do, and `(a)/b.md` does not.
fn wrapped(token: &[char]) -> bool {
    let (open, close) = match token.first() {
        Some('\'' | '\u{2018}' | '\u{2019}') => return true,
        Some('(') => ('(', ')'),
        Some('[') => ('[', ']'),
        Some('{') => ('{', '}'),
        _ => return false,
    };
    let mut depth = 0usize;
    let closed = token.iter().position(|&c| {
        if c == open {
            depth += 1;
        } else if c == close {
            depth -= 1;
        }
        depth == 0
    });
    closed.is_none_or(|at| at + 1 == token.len())
}

/// `\` divides the names of a path as `/` does.
fn separator(c: char) -> bool {
    matches!(c, '/' | '\\')
}

/// The names of a token: each part between separators that holds a letter or a
/// digit, so `..` is none.
fn names(token: &[char]) -> impl Iterator<Item = &[char]> {
    token
        .split(|c| separator(*c))
        .filter(|name| name.iter().any(|c| c.is_alphanumeric()))
}

/// Whether the last name of a token ends in a file extension: a period with a
/// letter or a digit before it, and lower-case ASCII letters and digits after
/// it, one letter or more, up to the end or a mark. A token of single letters,
/// such as `e.g`, is an abbreviation.
fn has_extension(token: &[char]) -> bool {
    let name = token.rsplit(|c| separator(*c)).next().unwrap_or_default();
    let Some(period) = name.iter().rposition(|c| *c == '.') else {
        return false;
    };
    let extension: Vec<char> = name[period + 1..]
        .iter()
        .copied()
        .take_while(|c| c.is_alphanumeric())
        .collect();
    let abbreviation = token
        .split(|c| *c == '.')
        .all(|part| matches!(part, [c] if c.is_alphabetic()));
    name[..period].last().is_some_and(|c| c.is_alphanumeric())
        && extension.iter().all(|c| matches!(c, 'a'..='z' | '0'..='9'))
        && extension.iter().any(|c| c.is_ascii_lowercase())
        && !abbreviation
}

/// Where the address starts that the character at `at` shows, and nothing where
/// it shows none.
///
/// Three things show one: the `:` of a scheme with `://`, the first letter of
/// `www.` before a letter or a digit, and the `@` of a mail address whose domain
/// holds a period between two letters or digits.
fn opening(chars: &[char], from: usize, at: usize) -> Option<usize> {
    let back = |holds: fn(char) -> bool| {
        let length = chars[from..at]
            .iter()
            .rev()
            .take_while(|c| holds(**c))
            .count();
        (length > 0).then_some(at - length)
    };
    match chars[at] {
        ':' if chars[at..].starts_with(&[':', '/', '/']) => {
            back(|c| c.is_ascii_alphanumeric() || c == '+')
        }
        'w' | 'W' => {
            let host = chars.get(at..at + 5)?;
            let named = host[..3].iter().all(|c| c.eq_ignore_ascii_case(&'w'))
                && host[3] == '.'
                && host[4].is_alphanumeric();
            let bounded = at == from || !chars[at - 1].is_alphanumeric();
            (named && bounded).then_some(at)
        }
        '@' => {
            let domain: Vec<char> = chars[at + 1..]
                .iter()
                .copied()
                .take_while(|c| c.is_alphanumeric() || matches!(c, '.' | '-'))
                .collect();
            domain
                .windows(3)
                .any(|w| w[0].is_alphanumeric() && w[1] == '.' && w[2].is_alphanumeric())
                .then(|| back(|c| c.is_alphanumeric() || matches!(c, '.' | '_' | '+' | '-')))
                .flatten()
        }
        _ => None,
    }
}

/// Where the address that starts at `start` ends.
///
/// It runs to white space, an angle bracket, a double quotation mark, an em
/// dash or a closing bracket that it did not open. The punctuation and the
/// marks at its end belong to the sentence around it.
fn ending(chars: &[char], start: usize) -> usize {
    let mut open = [0usize; 3];
    let mut end = start;
    while let Some(&c) = chars.get(end) {
        if c.is_whitespace() || matches!(c, '<' | '>' | '"' | '\u{201C}' | '\u{201D}' | '\u{2014}')
        {
            break;
        }
        if let Some(kind) = "([{".find(c) {
            open[kind] += 1;
        } else if let Some(kind) = ")]}".find(c) {
            if open[kind] == 0 {
                break;
            }
            open[kind] -= 1;
        }
        end += 1;
    }
    while end > start
        && matches!(
            chars[end - 1],
            '.' | ',' | ':' | ';' | '!' | '?' | '\'' | '\u{2019}' | '\u{2026}' | '*' | '_' | '~'
        )
    {
        end -= 1;
    }
    end
}

/// The position of a character offset inside the text of one block.
///
/// A `Text` event of the CommonMark parse never spans a line: a break inside a
/// paragraph arrives as its own run. So a position inside a run is its start
/// advanced along one line, and no newline can be crossed without the run
/// changing.
fn position(layout: &Layout, index: usize) -> Position {
    let block = layout.block;
    match layout.run_at(index) {
        Some(run) => advanced(layout, run, index),
        None => block
            .runs
            .last()
            .map_or(block.span.start, |run| run.span.end),
    }
}

/// The position after the last character of a range that ends at `end`.
///
/// [`position`] of the same offset can be the start of the next run, which is
/// past a mark or a bracket that the range does not hold.
fn end_position(layout: &Layout, end: usize) -> Position {
    match end.checked_sub(1).and_then(|last| layout.run_at(last)) {
        Some(run) => advanced(layout, run, end),
        None => position(layout, end),
    }
}

/// The position of the character at `index`, inside the run `at`.
fn advanced(layout: &Layout, at: usize, index: usize) -> Position {
    let run = &layout.block.runs[at];
    let characters = index - layout.starts[at];
    let bytes = layout.bytes[index] - layout.bytes[layout.starts[at]];
    // The run's own end is the ceiling. A source that escapes an entity holds
    // more bytes than the text does, and a position past the run would name a
    // line that is not the one the reader wants.
    if run.span.start.offset + bytes > run.span.end.offset {
        return run.span.end;
    }
    Position::new(
        run.span.start.line,
        run.span.start.col + characters,
        run.span.start.offset + bytes,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::body::scan;

    fn sentences(source: &str) -> Vec<Sentence> {
        of(&scan(source, source, 0))
    }

    /// The second half of the same defect: a link's text is usually lower case,
    /// and the brackets that would have said so are gone by the time a rule
    /// reads it.
    #[test]
    fn a_link_opens_a_sentence() {
        let texts = texts("It reasons about prose. [spec 1](01.md) forswears that.\n");
        assert_eq!(texts.len(), 2);
        assert_eq!(texts[1], "spec 1 forswears that.");
    }

    fn texts(source: &str) -> Vec<String> {
        sentences(source)
            .into_iter()
            .map(|sentence| sentence.text)
            .collect()
    }

    #[test]
    fn a_paragraph_splits_at_a_terminator_that_a_sentence_follows() {
        assert_eq!(
            texts("One thing holds. Another follows it.\n"),
            ["One thing holds.", "Another follows it."]
        );
    }

    /// The failure the abbreviation list exists for. `cf. the projection` is
    /// one sentence, and a splitter that ends at every period reports two.
    #[test]
    fn an_abbreviation_ends_no_sentence() {
        assert_eq!(
            texts("The loss set covers it, cf. the projection census of spec 6.\n").len(),
            1
        );
        assert_eq!(texts("A shelf collects them, e.g. a decision.\n").len(), 1);
    }

    /// A dotted abbreviation before a name (#1185). `U.S. iPhone` split through
    /// the lower-case name guard, and `U.S. Federal` through the capital that
    /// opens a sentence. The list is read before either opener, so one entry
    /// holds both shapes. One line for each dotted entry of the list.
    #[test]
    fn a_dotted_abbreviation_ends_no_sentence_before_a_name() {
        assert_eq!(texts("The U.S. iPhone ships it.\n").len(), 1);
        assert_eq!(texts("The U.S. Federal court read it.\n").len(), 1);
        assert_eq!(texts("The U.K. Parliament read it.\n").len(), 1);
        assert_eq!(texts("It opens at 9 a.m. Monday.\n").len(), 1);
        assert_eq!(texts("It closes at 5 p.m. Friday.\n").len(), 1);
        assert_eq!(texts("She holds a Ph.D. in it.\n").len(), 1);
        assert_eq!(texts("She holds a Ph.D. From Leeds.\n").len(), 1);
        assert_eq!(texts("Read 12 U.S.C. Section 101 first.\n").len(), 1);
    }

    /// A statute citation before a section number (#1228). The period after
    /// `U.S.C.` met the digit of `101`, and a digit opens a sentence, so one
    /// sentence split into three.
    #[test]
    fn a_statute_citation_before_a_number_ends_no_sentence() {
        assert_eq!(
            texts("Read 12 U.S.C. 101. Then stop.\n"),
            ["Read 12 U.S.C. 101.", "Then stop."]
        );
    }

    /// A dotted entry matches in any case (#1228). Each case is followed by a
    /// word that opens a sentence, a capital or a name such as `iPhone`, so a
    /// case-sensitive match splits it. After a plain lower-case word the
    /// lower-case guard joins the two anyway, and the case would prove nothing.
    #[test]
    fn a_dotted_abbreviation_matches_in_any_case() {
        assert_eq!(texts("The u.s. iPhone ships it.\n").len(), 1);
        assert_eq!(texts("It opens at 9 A.M. Monday.\n").len(), 1);
        assert_eq!(texts("She holds a PH.D. From Leeds.\n").len(), 1);
        assert_eq!(texts("Read 12 u.s.c. 101 first.\n").len(), 1);
    }

    /// The cost of the dotted entries, held so that nobody reads it as a bug:
    /// the list suppresses without condition, so a real sentence end on one of
    /// them joins with the next sentence.
    #[test]
    fn a_sentence_that_ends_on_a_dotted_abbreviation_joins_the_next() {
        assert_eq!(
            texts("It is sold in the U.S. The next one is not.\n").len(),
            1
        );
        assert_eq!(
            texts("It is set out in 5 U.S.C. The next one is not.\n").len(),
            1
        );
        assert_eq!(
            texts("It is set out in 5 U.S.C. 12 agencies read it.\n").len(),
            1
        );
    }

    /// The guard that catches every abbreviation the list misses: a sentence of
    /// this corpus never opens in lower case.
    #[test]
    fn a_period_before_lower_case_ends_no_sentence() {
        assert_eq!(texts("It reads spec 12. and stops there.\n").len(), 1);
    }

    /// #1151. A name whose own shape is lower case opens a sentence, and the
    /// guard above merged it into the sentence before it.
    #[test]
    fn a_name_that_opens_in_lower_case_opens_a_sentence() {
        assert_eq!(
            texts("It was done. n8n accepts it.\n"),
            ["It was done.", "n8n accepts it."]
        );
    }

    /// #1151. An issue reference cannot be the tail of an abbreviation.
    #[test]
    fn an_issue_reference_opens_a_sentence() {
        assert_eq!(
            texts("It was done. #791 took the rest.\n"),
            ["It was done.", "#791 took the rest."]
        );
    }

    /// #1151. A capital after the first letter marks a name, not a word.
    #[test]
    fn an_internal_capital_opens_a_sentence() {
        assert_eq!(
            texts("It builds. macOS runs it.\n"),
            ["It builds.", "macOS runs it."]
        );
    }

    /// #1151. The token ends at the first character that is not a letter or a
    /// digit, so the possessive does not hide the name.
    #[test]
    fn a_possessive_name_opens_a_sentence() {
        assert_eq!(
            texts("It was decided. n8n's guide gates it.\n"),
            ["It was decided.", "n8n's guide gates it."]
        );
    }

    /// #1151. The shape rule did not widen into plain lower-case words, which
    /// are what an abbreviation the list misses leaves behind.
    #[test]
    fn a_plain_lower_case_word_after_a_period_still_joins() {
        assert_eq!(texts("It reads spec 12. npm and stops there.\n").len(), 1);
    }

    /// A question may be followed by another in lower case, and that is the one
    /// place the rule above is relaxed.
    #[test]
    fn a_question_may_continue_in_lower_case() {
        assert_eq!(
            texts("Is it the same kind? does every check still pass?\n").len(),
            2
        );
    }

    /// The measured reason the scan is a parse. A file name inside a code span
    /// carries a period, and no rule here knows what a file name looks like.
    #[test]
    fn a_period_inside_a_code_span_ends_no_sentence() {
        assert_eq!(
            texts("The linter is `tools/ste-lint.py` today and it blocks at commit.\n").len(),
            1
        );
    }

    /// The defect the differential against `tools/ste-lint.py` found. The
    /// parser removes the backticks, so a sentence that opens with a code span
    /// opens in whatever case the code is written in.
    #[test]
    fn a_code_span_opens_a_sentence() {
        assert_eq!(
            texts("The reasoning binds it. `scope()` is a method it declares.\n"),
            [
                "The reasoning binds it.",
                "scope() is a method it declares."
            ]
        );
    }

    /// [Authoring and lifecycle](../../../../docs/spec/authoring-and-lifecycle.md) puts a quotation outside every prose rule by construction, and
    /// the construction is here rather than in a rule.
    #[test]
    fn a_quoted_block_holds_no_sentence_of_this_document() {
        let sentences = sentences("This one is ours.\n\n> This one is somebody else's.\n");
        assert_eq!(sentences.len(), 1);
        assert_eq!(sentences[0].text, "This one is ours.");
    }

    /// A code span is text a reader reads, so it counts toward the length, and
    /// it is not text the author wrote as prose, so a voice rule never sees it.
    #[test]
    fn a_code_span_counts_as_a_word_and_is_not_authored_prose() {
        let sentences = sentences("The rule is `will be` in this line.\n");
        assert_eq!(sentences.len(), 1);
        assert_eq!(sentences[0].words, 7);
        assert_eq!(sentences[0].authored, "The rule is  in this line.");
    }

    #[test]
    fn a_parenthetical_counts_as_one_word() {
        let one = &sentences("A rule holds (for every kind that declares it).\n")[0];
        assert_eq!(one.words, 4);
    }

    /// A finding anchors to a line, so the span has to be the sentence's own
    /// and not the block's.
    #[test]
    fn a_sentence_carries_the_position_it_starts_at() {
        let source = "First line here.\n\nOne holds. Two follows.\n";
        let sentences = sentences(source);
        assert_eq!(sentences[1].span.start.line, 3);
        assert_eq!(sentences[1].span.start.col, 1);
        assert_eq!(sentences[2].span.start.line, 3);
        assert_eq!(sentences[2].span.start.col, 12);
    }

    /// A break inside a paragraph is a run of its own, so the sentence after it
    /// reports the line it is really on.
    #[test]
    fn a_sentence_after_a_soft_break_reports_the_next_line() {
        let source = "One holds.\nTwo follows on the next line.\n";
        let second = &sentences(source)[1];
        assert_eq!(second.span.start.line, 2);
    }

    /// A list item is prose, and a heading is prose. Both answer to a length
    /// rule and to a voice rule, and neither ends in a period.
    #[test]
    fn a_heading_and_an_item_are_sentences() {
        let texts = texts("# The heading\n\n- one item\n- another item\n");
        assert_eq!(texts, ["The heading", "one item", "another item"]);
    }

    #[test]
    fn a_fenced_block_holds_no_sentence() {
        assert_eq!(
            texts("```\nfn main() { one(); two(); }\n```\n"),
            Vec::<String>::new()
        );
    }

    /// #1262. The parse removes the backticks, so the last letters of a code
    /// span and the prose period after it read as `no.` or `etc.`. An
    /// abbreviation matches prose letters only, so this period ends the
    /// sentence whatever the span ends on.
    #[test]
    fn a_period_after_a_code_span_ends_the_sentence_whatever_the_span_ends_on() {
        assert_eq!(
            texts("Pass `--no`. Then stop.\n"),
            ["Pass --no.", "Then stop."]
        );
        assert_eq!(texts("Write `a, b, etc`. Then stop.\n").len(), 2);
        assert_eq!(texts("Compare `x-vs`. Then stop.\n").len(), 2);
        assert_eq!(texts("Name `x.al`. Then stop.\n").len(), 2);
        // The next sentence opens with a code span.
        assert_eq!(texts("Write `etc`. `x` opens the next.\n").len(), 2);
        // A dotted entry whose letters the span holds up to the last period.
        assert_eq!(texts("Read `x.e.g`. Then stop.\n").len(), 2);
    }

    /// A span can hold only the tail of an entry, so the ownership test reads
    /// every letter of the entry and not only its first.
    #[test]
    fn a_span_that_holds_only_the_tail_of_an_entry_ends_the_sentence() {
        assert_eq!(texts("Use e.`g`. Then stop.\n").len(), 2);
    }

    #[test]
    fn a_span_that_holds_only_the_tail_of_a_dotted_name_ends_the_sentence() {
        assert_eq!(texts("Sold in the U.`S`. The next one.\n").len(), 2);
    }

    /// The control for the case above: a prose abbreviation after a code span
    /// still ends no sentence.
    #[test]
    fn a_prose_abbreviation_after_a_code_span_still_ends_no_sentence() {
        assert_eq!(texts("Use `x` e.g. Foo holds.\n").len(), 1);
        assert_eq!(texts("Set `x` to no. Five holds it.\n").len(), 1);
    }

    /// Where an address starts and where it ends (#2861): the source, the prose
    /// of its one block, and the source of each address.
    #[test]
    fn an_address_is_no_prose_and_the_words_around_it_are() {
        const CASES: &[(&str, &str, &[&str])] = &[
            // The two forms, and the schemes.
            (
                "See https://e.org/behaviour now.",
                "See   now.",
                &["https://e.org/behaviour"],
            ),
            (
                "See <https://e.org/behaviour> now.",
                "See   now.",
                &["https://e.org/behaviour"],
            ),
            (
                "See <urn:example:behaviour> now.",
                "See   now.",
                &["urn:example:behaviour"],
            ),
            (
                "See <behaviour@e.org> now.",
                "See   now.",
                &["behaviour@e.org"],
            ),
            (
                "See <https://e.org/\"a\"behaviour> now.",
                "See    now.",
                &["https://e.org/", "behaviour"],
            ),
            ("a git+https://e.org/x b", "a   b", &["git+https://e.org/x"]),
            ("a FTP://e.org/x b", "a   b", &["FTP://e.org/x"]),
            ("a_https://e.org/x b", "a_  b", &["https://e.org/x"]),
            ("a x2://e.org b", "a   b", &["x2://e.org"]),
            ("a :// b", "a :// b", &[]),
            ("a https:/e.org b", "a https:  b", &["/e.org"]),
            // `www.` needs a boundary before it and a name after it.
            ("a www.e.org/behaviour b", "a   b", &["www.e.org/behaviour"]),
            ("a (WWW.e.org) b", "a ( ) b", &["WWW.e.org"]),
            ("a 1www.e.org/x b", "a 1www.e.org/x b", &[]),
            ("a www. b", "a www. b", &[]),
            ("a www.-x b", "a www.-x b", &[]),
            ("a www-e.org/x b", "a www-e.org/x b", &[]),
            ("www.e.org", "", &["www.e.org"]),
            // A mail address needs a name and a domain with an inner period.
            ("a behaviour@e.org b", "a   b", &["behaviour@e.org"]),
            (
                "a <behaviour@localhost> b",
                "a   b",
                &["behaviour@localhost"],
            ),
            ("a mailto:x@e.org b", "a mailto:  b", &["x@e.org"]),
            ("a my.x_y+z-1@e-f.org b", "a   b", &["my.x_y+z-1@e-f.org"]),
            ("a @e.org/x b", "a @e.org/x b", &[]),
            ("a x@behaviour b", "a x@behaviour b", &[]),
            ("a x@behaviour. b", "a x@behaviour. b", &[]),
            ("a x@.org b", "a x@.org b", &[]),
            // The end: white space, a bracket it did not open, a mark.
            (
                "(https://e.org/a), behaviour",
                "( ), behaviour",
                &["https://e.org/a"],
            ),
            (
                "(https://e.org/a)behaviour",
                "( )behaviour",
                &["https://e.org/a"],
            ),
            (
                "[https://e.org/a]behaviour",
                "[ ]behaviour",
                &["https://e.org/a"],
            ),
            (
                "{https://e.org/a}behaviour",
                "{ }behaviour",
                &["https://e.org/a"],
            ),
            (
                "https://e.org/a_(behaviour) b",
                "b",
                &["https://e.org/a_(behaviour)"],
            ),
            (
                "https://e.org/(a[b]{c}))behaviour",
                ")behaviour",
                &["https://e.org/(a[b]{c})"],
            ),
            (
                "https://e.org/(a]behaviour",
                "]behaviour",
                &["https://e.org/(a"],
            ),
            (
                "https://e.org/a\u{2014}behaviour",
                "\u{2014}behaviour",
                &["https://e.org/a"],
            ),
            (
                "https://e.org/a>behaviour",
                ">behaviour",
                &["https://e.org/a"],
            ),
            (
                "https://e.org/a\\<behaviour",
                "<behaviour",
                &["https://e.org/a"],
            ),
            (
                "https://e.org/a\"behaviour",
                "\"behaviour",
                &["https://e.org/a"],
            ),
            (
                "https://e.org/a\u{201C}behaviour",
                "\u{201C}behaviour",
                &["https://e.org/a"],
            ),
            (
                "https://e.org/a\u{201D}behaviour",
                "\u{201D}behaviour",
                &["https://e.org/a"],
            ),
            (
                "https://e.org/a\nbehaviour",
                "behaviour",
                &["https://e.org/a"],
            ),
            ("https://e.org/a \"behaviour\" b", "b", &["https://e.org/a"]),
            (
                "https://e.org/a (we don't) b",
                "(we don't) b",
                &["https://e.org/a"],
            ),
            ("https://e.org/a 'we' b", "'we' b", &["https://e.org/a"]),
            // The marks at its end go back to the sentence, however many.
            (
                "https://e.org/a.,:;!?'\u{2019}\u{2026}~ b",
                ".,:;!?'\u{2019}\u{2026}~ b",
                &["https://e.org/a"],
            ),
            ("https://e.org/a\\*\\_ b", "*_ b", &["https://e.org/a"]),
            ("https://e.org/a/ b", "b", &["https://e.org/a/"]),
            // The parser cuts these into runs, and the marks are no text.
            (
                "**https://e.org/a**, behaviour",
                ", behaviour",
                &["https://e.org/a"],
            ),
            (
                "https://e.org/a*behaviour*c d",
                "d",
                &["https://e.org/a*behaviour*c"],
            ),
            (
                "https://e.org/my_behaviour_page b",
                "b",
                &["https://e.org/my_behaviour_page"],
            ),
            (
                "https://e.org/?a=1&amp;behaviour=2 b",
                "b",
                &["https://e.org/?a=1&amp;behaviour=2"],
            ),
            // Code, HTML and the edge of a link end one.
            (
                "https://e.org/a`x`behaviour",
                "behaviour",
                &["https://e.org/a"],
            ),
            (
                "https://e.org/a<br>behaviour",
                "behaviour",
                &["https://e.org/a"],
            ),
            (
                "<https://e.org/a>behaviour",
                "behaviour",
                &["https://e.org/a"],
            ),
            (
                "https://e.org/a[behaviour](x.md)",
                "behaviour",
                &["https://e.org/a"],
            ),
            (
                "[https://e.org/a](x.md)behaviour",
                "behaviour",
                &["https://e.org/a"],
            ),
            ("[behaviour](https://e.org/behaviour) b", "behaviour b", &[]),
            // More than one, and an address after the end of another.
            (
                "a https://e.org/x b x@e.org c",
                "a   b   c",
                &["https://e.org/x", "x@e.org"],
            ),
            (
                "https://e.org/a)www.e.org b",
                ")  b",
                &["https://e.org/a", "www.e.org"],
            ),
            // A comma is legal in an address, so the word after it is missed.
            (
                "https://e.org/a,behaviour b",
                "b",
                &["https://e.org/a,behaviour"],
            ),
            // The forms that are no address.
            ("a doi:10.1/behaviour b", "a doi:10.1/behaviour b", &[]),
            (
                "a urn:x:behaviour #behaviour b",
                "a urn:x:behaviour #behaviour b",
                &[],
            ),
            // A file path: a last name with an extension (#2891).
            ("a docs/behaviour.md b", "a   b", &["docs/behaviour.md"]),
            ("a behaviour.md b", "a   b", &["behaviour.md"]),
            ("a docs\\behaviour.md b", "a   b", &["docs\\behaviour.md"]),
            ("a @x/behaviour.md b", "a   b", &["@x/behaviour.md"]),
            (
                "a docs/behaviour.md:12 b",
                "a   b",
                &["docs/behaviour.md:12"],
            ),
            ("a docs/a.md#behaviour b", "a   b", &["docs/a.md#behaviour"]),
            ("a src/a.rs::behaviour b", "a   b", &["src/a.rs::behaviour"]),
            ("a docs/a.md's b", "a   b", &["docs/a.md's"]),
            ("a docs/a.md-behaviour b", "a   b", &["docs/a.md-behaviour"]),
            ("a docs/behaviour.mp3 b", "a   b", &["docs/behaviour.mp3"]),
            ("a docs/behaviour.7z b", "a   b", &["docs/behaviour.7z"]),
            (
                "a app/(behaviour)/[id]/page.tsx b",
                "a   b",
                &["app/(behaviour)/[id]/page.tsx"],
            ),
            ("a .behaviour.yml b", "a   b", &[".behaviour.yml"]),
            ("a src/behaviour.c b", "a   b", &["src/behaviour.c"]),
            ("a behaviour.then b", "a   b", &["behaviour.then"]),
            ("a a/behaviour.md,b b", "a   b", &["a/behaviour.md,b"]),
            ("a docs/behaviour.md.", "a  .", &["docs/behaviour.md"]),
            (
                "a (docs/behaviour.md), behaviour",
                "a ( ), behaviour",
                &["docs/behaviour.md"],
            ),
            ("docs/behaviour.md", "", &["docs/behaviour.md"]),
            // A mark around a path is not part of it, and one inside it is.
            ("a (docs/behaviour.md b)", "a (  b)", &["docs/behaviour.md"]),
            (
                "a ((docs/a)/behaviour.md) b",
                "a ( ) b",
                &["(docs/a)/behaviour.md"],
            ),
            (
                "a (docs)/(behaviour.md) b",
                "a   b",
                &["(docs)/(behaviour.md)"],
            ),
            ("a [docs/behaviour.md] b", "a [ ] b", &["docs/behaviour.md"]),
            ("a [id]/behaviour.md b", "a   b", &["[id]/behaviour.md"]),
            ("a {docs/behaviour.md} b", "a { } b", &["docs/behaviour.md"]),
            ("a {id}/behaviour.md b", "a   b", &["{id}/behaviour.md"]),
            ("a 'docs/behaviour.md' b", "a ' ' b", &["docs/behaviour.md"]),
            (
                "a \u{2018}docs/behaviour.md\u{2019} b",
                "a \u{2018} \u{2019} b",
                &["docs/behaviour.md"],
            ),
            (
                "a \u{2019}docs/behaviour.md b",
                "a \u{2019}  b",
                &["docs/behaviour.md"],
            ),
            (
                "a ('docs/behaviour.md') b",
                "a (' ') b",
                &["docs/behaviour.md"],
            ),
            // A separator at one end, or a name that starts with a period.
            ("a /etc/behaviour b", "a   b", &["/etc/behaviour"]),
            ("a src/behaviour/ b", "a   b", &["src/behaviour/"]),
            ("a .config/behaviour b", "a   b", &[".config/behaviour"]),
            ("a docs/.behaviour b", "a   b", &["docs/.behaviour"]),
            // A root and a name.
            ("a ./behaviour b", "a   b", &["./behaviour"]),
            ("a ../behaviour b", "a   b", &["../behaviour"]),
            ("a ../../behaviour b", "a   b", &["../../behaviour"]),
            ("a ~/behaviour b", "a   b", &["~/behaviour"]),
            ("a ~/.behaviour b", "a   b", &["~/.behaviour"]),
            (
                "a C:\\docs\\behaviour.md b",
                "a   b",
                &["C:\\docs\\behaviour.md"],
            ),
            (
                "a long way from here to C:/behaviour b",
                "a long way from here to   b",
                &["C:/behaviour"],
            ),
            ("a C:/docs/behaviour b", "a   b", &["C:/docs/behaviour"]),
            ("a c:/behaviour b", "a   b", &["c:/behaviour"]),
            // Where a path starts: after each of these marks, and not after others.
            ("a x(/etc/behaviour b", "a x(  b", &["/etc/behaviour"]),
            ("a x[/etc/behaviour b", "a x[  b", &["/etc/behaviour"]),
            ("a x{/etc/behaviour b", "a x{  b", &["/etc/behaviour"]),
            ("a x'/etc/behaviour b", "a x'  b", &["/etc/behaviour"]),
            ("a x“/etc/behaviour b", "a x“  b", &["/etc/behaviour"]),
            ("a x”/etc/behaviour b", "a x”  b", &["/etc/behaviour"]),
            ("a x‘/etc/behaviour b", "a x‘  b", &["/etc/behaviour"]),
            ("a x’/etc/behaviour b", "a x’  b", &["/etc/behaviour"]),
            ("a x—/etc/behaviour b", "a x—  b", &["/etc/behaviour"]),
            ("a xy:/etc/behaviour b", "a xy:  b", &["/etc/behaviour"]),
            ("a x,/etc/behaviour b", "a x,  b", &["/etc/behaviour"]),
            ("a x;/etc/behaviour b", "a x;  b", &["/etc/behaviour"]),
            ("a x=/etc/behaviour b", "a x=  b", &["/etc/behaviour"]),
            ("a x|/etc/behaviour b", "a x|  b", &["/etc/behaviour"]),
            ("a x\"/etc/behaviour b", "a x\"  b", &["/etc/behaviour"]),
            ("a x\\</etc/behaviour b", "a x<  b", &["/etc/behaviour"]),
            ("a x>/etc/behaviour b", "a x>/etc/behaviour b", &[]),
            ("a x#/etc/behaviour b", "a x#/etc/behaviour b", &[]),
            ("a x?/etc/behaviour b", "a x?/etc/behaviour b", &[]),
            ("a x+/etc/behaviour b", "a x+/etc/behaviour b", &[]),
            // The form is read up to a mark, and each part after one again.
            (
                "a and/or:docs/behaviour.md b",
                "a and/or:  b",
                &["docs/behaviour.md"],
            ),
            ("a and/or,behaviour.md b", "a and/or,  b", &["behaviour.md"]),
            ("a he/she#x.md b", "a he/she#x.md b", &[]),
            ("a he/she?x.md b", "a he/she?x.md b", &[]),
            (
                "a x'x'x'x'x'x'x'x'/etc/behaviour b",
                "a x'x'x'x'x'x'x'x'  b",
                &["/etc/behaviour"],
            ),
            (
                "a x'x'x'x'x'x'x'x'x'/etc/behaviour b",
                "a x'x'x'x'x'x'x'x'x'/etc/behaviour b",
                &[],
            ),
            (
                "a x'x'x'x'x'x'x'x'x' x'/etc/behaviour b",
                "a x'x'x'x'x'x'x'x'x' x'  b",
                &["/etc/behaviour"],
            ),
            (
                "a x'x'x'x'x'x'x'x'x:x'/etc/behaviour b",
                "a x'x'x'x'x'x'x'x'x:x'  b",
                &["/etc/behaviour"],
            ),
            // Between two addresses, and inside other marks.
            (
                "a.md https://e.org/x b.md x@e.org c.md",
                "",
                &["a.md", "https://e.org/x", "b.md", "x@e.org", "c.md"],
            ),
            (
                "a docs/b.md,https://e.org/x c",
                "a  ,  c",
                &["docs/b.md", "https://e.org/x"],
            ),
            (
                "a https://e.org/x)/etc/behaviour b",
                "a  )/etc/behaviour b",
                &["https://e.org/x"],
            ),
            ("`x` docs/behaviour.md b", "b", &["docs/behaviour.md"]),
            ("a **docs/behaviour.md** b", "a   b", &["docs/behaviour.md"]),
            (
                "a docs/my_behaviour_page.md b",
                "a   b",
                &["docs/my_behaviour_page.md"],
            ),
            (
                "a [docs/behaviour.md](x.md) b",
                "a   b",
                &["docs/behaviour.md"],
            ),
            // The same shapes with no mark are prose.
            ("a and/or b", "a and/or b", &[]),
            ("a he/she b", "a he/she b", &[]),
            ("a 24/7 b", "a 24/7 b", &[]),
            ("a km/h b", "a km/h b", &[]),
            ("a n/a b", "a n/a b", &[]),
            ("a 1/2 b", "a 1/2 b", &[]),
            ("a 2026/12/30 b", "a 2026/12/30 b", &[]),
            ("a 30/12/2026 b", "a 30/12/2026 b", &[]),
            ("a HTTP/1.1 b", "a HTTP/1.1 b", &[]),
            ("a docs/behaviour b", "a docs/behaviour b", &[]),
            ("a red/behaviour/blue b", "a red/behaviour/blue b", &[]),
            ("a src\\behaviour b", "a src\\behaviour b", &[]),
            ("a behaviour/ b", "a behaviour/ b", &[]),
            ("a /behaviour b", "a /behaviour b", &[]),
            ("a /behaviour/ b", "a /behaviour/ b", &[]),
            ("a docs/behaviour.MD b", "a docs/behaviour.MD b", &[]),
            ("a docs/behaviour.Md b", "a docs/behaviour.Md b", &[]),
            ("a docs/behaviour.mdé b", "a docs/behaviour.mdé b", &[]),
            ("a behaviour.\u{fc}ber b", "a behaviour.\u{fc}ber b", &[]),
            ("a behaviour.\u{e9} b", "a behaviour.\u{e9} b", &[]),
            ("a ..data/behaviour b", "a ..data/behaviour b", &[]),
            (
                "a ((((((((docs/behaviour.md)))))))) b",
                "a (((((((( )))))))) b",
                &["docs/behaviour.md"],
            ),
            (
                "a (((((((((docs/behaviour.md))))))))) b",
                "a (((((((((docs/behaviour.md))))))))) b",
                &[],
            ),
            ("a behaviour.The b", "a behaviour.The b", &[]),
            ("a behaviour.1 b", "a behaviour.1 b", &[]),
            ("a docs/behaviour/*.md b", "a docs/behaviour/*.md b", &[]),
            ("a .behaviour b", "a .behaviour b", &[]),
            ("a x/...behaviour b", "a x/...behaviour b", &[]),
            ("a x/..behaviour b", "a x/..behaviour b", &[]),
            ("a x/../behaviour b", "a x/../behaviour b", &[]),
            ("a e.g b", "a e.g b", &[]),
            ("a i.e b", "a i.e b", &[]),
            ("a ./ b", "a ./ b", &[]),
            ("a ~/ b", "a ~/ b", &[]),
            ("a ../.. b", "a ../.. b", &[]),
            ("a C:/ b", "a C:/ b", &[]),
            ("a C:behaviour b", "a C:behaviour b", &[]),
            ("a é:/behaviour b", "a é:/behaviour b", &[]),
            ("a ~behaviour/x b", "a ~behaviour/x b", &[]),
            ("a .../behaviour b", "a .../behaviour b", &[]),
            ("a and/or.", "a and/or.", &[]),
            ("a e.g., b", "a e.g., b", &[]),
            ("a / behaviour b", "a / behaviour b", &[]),
        ];
        for (source, prose, addresses) in CASES {
            let read = sentences(source);
            assert_eq!(read.len(), 1, "`{source}`: {read:#?}");
            assert_eq!(read[0].prose, *prose, "`{source}`");
            let found: Vec<&str> = read[0]
                .addresses
                .iter()
                .map(|span| &source[span.start.offset..span.end.offset])
                .collect();
            assert_eq!(found, *addresses, "`{source}`");
            // The ranges in the authored text are the parts that `prose` has not.
            let mut left = read[0].authored.clone();
            for range in read[0].authored_addresses.iter().rev() {
                left.replace_range(range.clone(), " ");
            }
            assert_eq!(left.trim(), *prose, "`{source}`");
        }
    }

    /// A term that is an address or a path, or that has a separator between two
    /// names, is looked for inside addresses and paths. No other term is.
    #[test]
    fn a_term_that_is_an_address_or_a_path_says_so() {
        for (term, wanted) in [
            ("www.old.example", true),
            ("https://old.example", true),
            ("x@old.example", true),
            ("old.example", true),
            ("docs/old.md", true),
            ("node.js", true),
            ("the docs/old.md page", true),
            ("docs/old", true),
            ("docs\\old", true),
            ("and/or", true),
            ("e.g.", false),
            ("etc.", false),
            ("old/", false),
            ("whitelist", false),
            ("white list", false),
        ] {
            assert_eq!(names_an_address(term), wanted, "`{term}`");
        }
    }

    /// Each sentence of a block gets its own addresses and no other's, and an
    /// address that crosses the end of a sentence gives each one its part.
    #[test]
    fn each_sentence_gets_its_own_addresses() {
        let read = |source: &str| -> Vec<(String, Vec<String>)> {
            sentences(source)
                .into_iter()
                .map(|sentence| {
                    let addresses = sentence.addresses.iter();
                    (
                        sentence.prose.clone(),
                        addresses
                            .map(|span| source[span.start.offset..span.end.offset].to_string())
                            .collect(),
                    )
                })
                .collect()
        };
        let row = |prose: &str, address: &str| (prose.to_string(), vec![address.to_string()]);
        assert_eq!(
            read("See https://e.org/a. Behaviour is at www.e.org/b. Then stop."),
            [
                row("See  .", "https://e.org/a"),
                row("Behaviour is at  .", "www.e.org/b"),
                ("Then stop.".to_string(), Vec::new()),
            ]
        );
        let crossed = read("See https://e.org/(behaviour.) Behaviour is next.");
        assert_eq!(crossed[0], row("See", "https://e.org/(behaviour."));
        assert_eq!(crossed[1], row("Behaviour is next.", ")"));
    }

    /// An address stays in the text and in the length of a sentence, so only
    /// the rules that read `prose` changed.
    #[test]
    fn an_address_stays_in_the_text_and_in_the_word_count() {
        let read = sentences("See https://e.org/a now.");
        assert_eq!(read[0].text, "See https://e.org/a now.");
        assert_eq!(read[0].authored, read[0].text);
        assert_eq!(read[0].words, 3);
    }
}
