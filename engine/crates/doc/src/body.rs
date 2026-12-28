// SPDX-License-Identifier: Apache-2.0
//! The CommonMark scan.
//!
//! [The check layer](../../../../docs/spec/check-layer.md#the-correctness-roots) names
//! the parser's spans a correctness root, and the reason is a silent pass: a
//! mis-parsed heading lets a section contract hold with no finding anywhere. A
//! scan by regular expression fails that way on the first `# heading` inside a
//! fenced code block, and this repository's own specification has several.
//!
//! So the scan is a real CommonMark parse, and it keeps three things:
//!
//! - **Blocks**, in document order, each with the span a finding points at.
//! - **Links**, with the destination a later milestone resolves to an
//!   identifier. Prose-link extraction is on the correctness-root list too.
//! - **Ownership**, per run of text. [The check layer](../../../../docs/spec/check-layer.md) puts the author-owned span there
//!   on measured grounds: over this repository's own specification, the
//!   remaining structural share of a lexical checker's errors came from text
//!   which quotes another author. A voice rule that reads a block quote as the
//!   document's own prose reports the quoted author's grammar as a defect, and
//!   no exemption written into the rule can fix that — the rule cannot see the
//!   quote. The parser can.

use crate::lines::Lines;
use headwater_yaml::{Position, Span};
use pulldown_cmark::{CodeBlockKind, Event, HeadingLevel, LinkType, Options, Parser, Tag, TagEnd};

/// Who wrote a run of text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ownership {
    /// The author of this document. Only this text answers to a voice rule.
    Authored,
    /// Another author, quoted. Structurally a block quote.
    Quoted,
    /// Not prose: a fenced or indented code block, an inline code span, or raw
    /// HTML. Nothing that reads sentences reads this.
    Code,
}

impl Ownership {
    pub fn name(self) -> &'static str {
        match self {
            Ownership::Authored => "authored",
            Ownership::Quoted => "quoted",
            Ownership::Code => "code",
        }
    }
}

/// A run of text inside a block, with the span it occupies in the file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Run {
    pub text: String,
    pub span: Span,
    pub ownership: Ownership,
    /// Whether a strikethrough holds it. The text does not carry the marks,
    /// and a tilde in the source is not always one, so only the parse can say.
    /// HTML such as `<del>` sets nothing here.
    pub struck: bool,
}

impl Run {
    /// Whether this run is inline HTML: a comment or a tag inside a block.
    ///
    /// Inline HTML and a code span both arrive as code. A code span's span
    /// also holds its backticks, so only HTML is as long as its span. The one
    /// reader of that difference, for the explicit id of `explicit_id`, the
    /// anchor text of `anchor_text` and the title of `title`.
    pub fn is_inline_html(&self) -> bool {
        self.ownership == Ownership::Code
            && self.text.len() == self.span.end.offset - self.span.start.offset
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlockKind {
    Paragraph,
    /// An ATX or a setext heading. Both reach here as the same thing, which is
    /// one reason the scan is a parse: `Title` over `-----` is a heading, and
    /// nothing that matches a leading `#` sees it.
    Heading(u8),
    /// A list item that holds its text directly, which is what a tight list
    /// produces. A loose list puts a paragraph inside the item, and that
    /// paragraph is the block.
    Item,
    TableCell,
    Code,
    /// Raw HTML at block level. Kept so that nothing counting the corpus loses
    /// it, and marked as code so that nothing reading prose finds it.
    Html,
}

impl BlockKind {
    pub fn name(self) -> &'static str {
        match self {
            BlockKind::Paragraph => "paragraph",
            BlockKind::Heading(_) => "heading",
            BlockKind::Item => "item",
            BlockKind::TableCell => "cell",
            BlockKind::Code => "code",
            BlockKind::Html => "html",
        }
    }
}

/// A block of the body that holds text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Block {
    pub kind: BlockKind,
    pub span: Span,
    /// How many block quotes enclose it. Zero is the document's own author.
    pub quote_depth: usize,
    pub runs: Vec<Run>,
    /// Where the source broke this block over a line without ending it: one
    /// span per CommonMark soft break, in document order.
    ///
    /// Every rule that reads prose reads a soft break as a space, and that is
    /// correct for prose. It is the whole of the fact for a rule about the
    /// source form, because a paragraph that a later commit reflows reads the
    /// same and is written differently. Nothing except the parser can tell a
    /// soft break from a backslash hard break, so the parser keeps the
    /// difference here rather than leaving each rule to guess it from a line
    /// count.
    pub soft_breaks: Vec<Span>,
    /// The first word of a fenced code block's info string, such as `sh` for
    /// a fence opened with "```sh". `None` on an untagged fence, on an indented
    /// code block and on every block that is not code. A rule that reads the
    /// commands of a page reads only a block its author tagged as a shell,
    /// because an untagged block is as often output as input (#1051).
    pub info: Option<String>,
    /// Whether a footnote definition holds it. Its text stands at the end of
    /// the page for a reader, and not where the source has it, so a reader of
    /// one place in a page passes over it (#2817).
    pub footnote: bool,
}

impl Block {
    /// The text a reader sees, with the inline markup removed.
    pub fn text(&self) -> String {
        self.runs.iter().map(|run| run.text.as_str()).collect()
    }

    /// The text that GitHub slugs for the anchor of a heading: `text` without
    /// its inline HTML. A comment goes with its text, and a tag goes while the
    /// text between two tags stays, because that text is a run of its own.
    /// The spaces around a dropped run stay too, so `## Links <!-- optional -->`
    /// gives `Links ` and GitHub's anchor `links-` (#2443). A code span is not
    /// HTML and keeps its text.
    pub fn anchor_text(&self) -> String {
        self.runs
            .iter()
            .filter(|run| !run.is_inline_html())
            .map(|run| run.text.as_str())
            .collect()
    }

    /// The heading level, for a heading.
    pub fn level(&self) -> Option<u8> {
        match self.kind {
            BlockKind::Heading(level) => Some(level),
            _ => None,
        }
    }

    /// The level of a heading that opens a section of the page. `None` on a
    /// heading in a block quote, which another author wrote, on one in a
    /// footnote, which stands at the end of the page (#2817), and on every
    /// other block.
    pub fn opens_section(&self) -> Option<u8> {
        self.level()
            .filter(|_| self.quote_depth == 0 && !self.footnote)
    }

    /// The explicit id at the end of a heading, and the heading text without
    /// it. `None` on a heading with no such id and on every other block.
    ///
    /// The one reader of the marker, so that the anchors of `fragment` and the
    /// sections of `sections` cannot disagree about which heading carries one
    /// (HW-DR-0167). It reads the three forms that Docusaurus documents, each
    /// at the end of the heading: `{#id}`, `{/* #id */}` and `<!-- #id -->`.
    /// The id has one or more characters and no white space, and a comment
    /// form gives the first word after its `#`.
    ///
    /// A marker in a code span is not read. Docusaurus flattens the code to
    /// text and reads one, and ``## Use `{#x}` `` documents the syntax rather
    /// than naming an anchor. So the brace forms are read only from the
    /// trailing runs that are not code, and the comment form only from a
    /// trailing run of inline HTML.
    pub fn explicit_id(&self) -> Option<ExplicitId> {
        let marker = self.marker()?;
        let mut text: String = self.runs[..marker.runs]
            .iter()
            .map(|run| run.text.as_str())
            .collect();
        text.push_str(&marker.head);
        Some(ExplicitId {
            id: marker.id,
            text: text.trim_end().to_string(),
            brace: marker.brace,
        })
    }

    /// The title of a heading: its text without its inline HTML and without
    /// the explicit id at its end, with no space around it.
    ///
    /// The name a section contract compares, so `## Setup <!-- note -->` and
    /// `## Setup <!-- note --> {#x}` both give `Setup` (#2535). It shares the
    /// run filter of `anchor_text` and the marker of `explicit_id`, so the
    /// three cannot disagree about what a comment or a marker is. A code span
    /// keeps its text. A marker that is not at the end is not an explicit id,
    /// so `## Setup {#x} <!-- note -->` gives `Setup {#x}`. The space inside
    /// the title stays as written: `## Release <!-- n --> notes` gives
    /// `Release  notes`, and the reader that compares it collapses the space.
    pub fn title(&self) -> String {
        let marker = self.marker();
        let (runs, head) = marker
            .as_ref()
            .map_or((self.runs.len(), ""), |marker| (marker.runs, &marker.head));
        let mut text: String = self.runs[..runs]
            .iter()
            .filter(|run| !run.is_inline_html())
            .map(|run| run.text.as_str())
            .collect();
        text.push_str(head);
        text.trim().to_string()
    }

    /// The explicit id of a heading and where its marker starts: the heading
    /// text is the first `runs` runs and then `head`.
    fn marker(&self) -> Option<Marker> {
        if !matches!(self.kind, BlockKind::Heading(_)) {
            return None;
        }
        let joined =
            |runs: &[Run]| -> String { runs.iter().map(|run| run.text.as_str()).collect() };
        let last = self
            .runs
            .iter()
            .rposition(|run| !run.text.trim().is_empty())?;
        let tail = &self.runs[last];
        if tail.is_inline_html() {
            let comment = tail.text.trim().strip_prefix("<!--")?.strip_suffix("-->")?;
            let id = first_word(comment.trim_start().strip_prefix('#')?)?;
            return Some(Marker {
                id,
                runs: last,
                head: String::new(),
                brace: false,
            });
        }
        let first = self
            .runs
            .iter()
            .rposition(|run| run.ownership == Ownership::Code)
            .map_or(0, |at| at + 1);
        let suffix = joined(&self.runs[first..]);
        let suffix = suffix.trim_end();
        let (open, id, brace) = if let Some(inner) = suffix.strip_suffix("*/}") {
            let open = inner.rfind("{/*")?;
            (
                open,
                first_word(inner[open + 3..].trim_start().strip_prefix('#')?)?,
                false,
            )
        } else {
            let inner = suffix.strip_suffix('}')?;
            let open = inner.rfind("{#")?;
            let id = &inner[open + 2..];
            if id.is_empty()
                || id
                    .chars()
                    .any(|c| c.is_whitespace() || c == '{' || c == '}')
            {
                return None;
            }
            (open, id.to_string(), true)
        };
        Some(Marker {
            id,
            runs: first,
            head: suffix[..open].to_string(),
            brace,
        })
    }
}

/// Where [`Block::marker`] found the explicit id of a heading.
struct Marker {
    id: String,
    /// How many runs come before the run or the runs that hold the marker.
    runs: usize,
    /// The text of the marker's own runs that comes before the marker.
    head: String,
    brace: bool,
}

/// What [`Block::explicit_id`] reads off the end of a heading.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExplicitId {
    /// The id exactly as written: no slug, no change of case and no suffix.
    pub id: String,
    /// The heading text without the marker and the space before it.
    pub text: String,
    /// Whether the marker is the `{#id}` form, the one form VitePress reads
    /// through markdown-it-attrs (HW-DR-0179).
    pub brace: bool,
}

/// The first word of a comment form's id, which starts at once after the `#`.
fn first_word(after_hash: &str) -> Option<String> {
    let word: String = after_hash
        .chars()
        .take_while(|c| !c.is_whitespace())
        .collect();
    (!word.is_empty()).then_some(word)
}

/// How a link was written. A check that rewrites one has to put it back in the
/// form it found, and a check that counts prose links should not count an
/// autolink in a footer as one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LinkForm {
    Inline,
    Reference,
    Collapsed,
    Shortcut,
    Autolink,
    Email,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Link {
    /// The destination as written, before anything normalizes it. Normalization
    /// belongs to the external-anchor resolvers, which are their own
    /// correctness root and their own milestone.
    pub destination: String,
    /// The link text, with markup removed.
    pub text: String,
    /// The whole link, from its first bracket to its last parenthesis.
    pub span: Span,
    pub form: LinkForm,
    /// Whether the link is an image rather than a link.
    pub image: bool,
    /// Whether it sits inside a block quote, and so belongs to another author.
    pub quoted: bool,
    /// The reference definition a reference, collapsed or shortcut link or image takes
    /// its destination from, from its `[` to the end of its title, and nothing
    /// for any other form. The destination of such a link is written there and
    /// not inside [`Link::span`], so a writer that rewrites it edits this range
    /// (#2383). Several links can share one definition.
    pub definition: Option<Span>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Body {
    pub blocks: Vec<Block>,
    pub links: Vec<Link>,
}

impl Body {
    /// The headings, in document order.
    pub fn headings(&self) -> impl Iterator<Item = &Block> {
        self.blocks
            .iter()
            .filter(|block| matches!(block.kind, BlockKind::Heading(_)))
    }

    /// The blocks whose text this document's own author wrote.
    pub fn authored(&self) -> impl Iterator<Item = &Block> {
        self.blocks.iter().filter(|block| block.quote_depth == 0)
    }

    /// Every sentence this document's own author wrote, in document order.
    ///
    /// [The check layer](../../../../docs/spec/check-layer.md#the-correctness-roots)
    /// holds segmentation here rather than in a rule, with the spans and the
    /// author-owned text. See [`crate::sentences`].
    pub fn sentences(&self) -> Vec<crate::sentences::Sentence> {
        crate::sentences::of(self)
    }
}

/// The extensions the scan enables, and no others.
///
/// Tables are here because thirty-seven files in this corpus use them, and a
/// parser without the extension reads a table as a paragraph of pipes — one
/// paragraph where there are twenty cells, with every prose rule then reading
/// the whole table as one sentence. Strikethrough is here because the same
/// authors use it and a bare `~~` would otherwise survive into the text a voice
/// rule reads.
///
/// Footnotes are here because CommonMark alone reads `[^1]: Rejected.` as a
/// link reference definition. The marker was then a link to a file with the
/// name `Rejected.`, and the text of the note was in no block (#2817). This is
/// the form that GitHub reads. `ENABLE_OLD_FOOTNOTES` reads the indented second
/// paragraph of a note as code, and a marker with no definition as a footnote.
///
/// Nothing else is enabled. An extension changes what a source *means*, so
/// turning one on for a corpus that does not use it can only reinterpret text
/// that already parsed.
fn options() -> Options {
    Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH | Options::ENABLE_FOOTNOTES
}

/// The body with each tab that ends a fence-only line turned into a space.
///
/// CommonMark lets spaces or tabs follow a closing fence, and the parser this
/// engine uses (pulldown-cmark 0.13.4) reads only spaces there. A tab after a
/// closing fence leaves the block open, so every heading after it is read as
/// code, and a live link to one of them reads as dead (#2395). One byte stands
/// for one byte, so every offset the parser reports is still an offset into
/// the file.
///
/// A fence-only line is a run of three or more of one fence character, after
/// whatever spaces and `>` marks a block quotation or a list puts before it,
/// with nothing but spaces and tabs after the run. Such a line inside a block
/// of another fence is code, and the repair turns its trailing tab into a space
/// there too. That changes a character of code that no rule reads, and it is
/// the price of a rule that does not track which fence is open.
fn fences_mended(body: &str) -> std::borrow::Cow<'_, str> {
    if !body.contains('\t') {
        return std::borrow::Cow::Borrowed(body);
    }
    let mut bytes = body.as_bytes().to_vec();
    let mut start = 0;
    for line in body.split_inclusive('\n') {
        let end = start + line.len();
        let content = line.trim_end_matches(['\n', '\r']);
        let lead = content.trim_start_matches([' ', '>']);
        let fence = lead.chars().next().filter(|c| *c == '`' || *c == '~');
        if let Some(fence) = fence {
            let run = lead.len() - lead.trim_start_matches(fence).len();
            let rest = &lead[run..];
            if run >= 3 && rest.contains('\t') && rest.chars().all(|c| c == ' ' || c == '\t') {
                let at = start + (content.len() - rest.len());
                for byte in &mut bytes[at..start + content.len()] {
                    if *byte == b'\t' {
                        *byte = b' ';
                    }
                }
            }
        }
        start = end;
    }
    // Only an ASCII tab became an ASCII space, so the bytes are still text.
    std::borrow::Cow::Owned(String::from_utf8(bytes).expect("a tab replaced by a space stays text"))
}

/// Scan a body.
///
/// `offset` is where the body begins in the file, because the CommonMark
/// dependency reports offsets into the text it was handed and a finding has to
/// name a line of the file.
///
/// A body that starts at byte 0 of the file, which is a file with no front
/// matter, skips one byte order mark there before the CommonMark scan, and
/// scans the rest at an offset of three, so every span stays in the
/// coordinates of the file. CommonMark reads U+FEFF as text, so a fence, a
/// heading, a list or a block quote on line 1 of a marked file was read as a
/// paragraph, and a closing fence then opened a code block that ran to the end
/// of the file (#2441). [`split::split`](crate::split::split) skips the same
/// mark on the path with front matter, so a body at a nonzero offset never
/// starts with one. A U+FEFF anywhere else is a zero-width no-break space,
/// which is content, and stays.
pub fn scan(source: &str, body: &str, offset: usize) -> Body {
    let (body, offset) = match body.strip_prefix('\u{feff}') {
        Some(rest) if offset == 0 => (rest, '\u{feff}'.len_utf8()),
        _ => (body, offset),
    };
    let lines = Lines::new(source);
    let span_of = |range: std::ops::Range<usize>| {
        lines.span(source, (range.start + offset)..(range.end + offset))
    };

    let mut out = Body::default();
    // The block that text runs attach to. Only the innermost open block that
    // can hold text is ever the target, so a paragraph inside a list item
    // inside a block quote collects into the paragraph.
    let mut open: Vec<Block> = Vec::new();
    let mut quote_depth = 0usize;
    // How many footnote definitions hold the block. A definition can hold another
    // through a list, so this is a count and not a switch.
    let mut footnotes = 0usize;
    // How many strikethroughs hold the text, in a cell because `push_text`
    // reads it between the events that move it.
    let struck = std::cell::Cell::new(0usize);
    // A link can nest inside emphasis and emphasis inside a link, so the text
    // of a link is collected on a stack of its own rather than from the block.
    let mut links: Vec<Link> = Vec::new();

    let push_text = |open: &mut Vec<Block>,
                     links: &mut Vec<Link>,
                     text: &str,
                     range: std::ops::Range<usize>,
                     ownership: Ownership| {
        for link in links.iter_mut() {
            link.text.push_str(text);
        }
        if let Some(block) = open.last_mut() {
            block.runs.push(Run {
                text: text.to_string(),
                span: span_of(range),
                ownership,
                struck: struck.get() > 0,
            });
        }
    };

    let mended = fences_mended(body);
    let parser = Parser::new_ext(&mended, options()).into_offset_iter();
    // Each reference definition and the bytes it spans, read before the walk
    // because the walk takes the parser. The label is compared without case,
    // which is how CommonMark matches one; a label the parser normalized in
    // some other way finds no entry here, and its link carries no definition.
    let definitions: Vec<(String, std::ops::Range<usize>)> = parser
        .reference_definitions()
        .iter()
        .map(|(label, definition)| (label.to_lowercase(), definition.span.clone()))
        .collect();
    let definition_of = |form: LinkForm, label: &str| {
        if !matches!(
            form,
            LinkForm::Reference | LinkForm::Collapsed | LinkForm::Shortcut
        ) {
            return None;
        }
        let label = label.to_lowercase();
        definitions
            .iter()
            .find(|(known, _)| *known == label)
            .map(|(_, range)| span_of(range.clone()))
    };
    for (event, range) in parser {
        match event {
            Event::Start(tag) => match tag {
                Tag::BlockQuote(_) => quote_depth += 1,
                Tag::FootnoteDefinition(_) => footnotes += 1,
                Tag::Paragraph => {
                    open.push(block(BlockKind::Paragraph, span_of(range), quote_depth));
                }
                Tag::Heading { level, .. } => open.push(block(
                    BlockKind::Heading(level_of(level)),
                    span_of(range),
                    quote_depth,
                )),
                Tag::Item => open.push(block(BlockKind::Item, span_of(range), quote_depth)),
                Tag::Strikethrough => struck.set(struck.get() + 1),
                Tag::TableCell => {
                    open.push(block(BlockKind::TableCell, span_of(range), quote_depth));
                }
                Tag::CodeBlock(kind) => {
                    let mut code = block(BlockKind::Code, span_of(range), quote_depth);
                    if let CodeBlockKind::Fenced(info) = kind {
                        code.info = info.split_whitespace().next().map(str::to_string);
                    }
                    open.push(code);
                }
                Tag::Link {
                    link_type,
                    dest_url,
                    id,
                    ..
                } => links.push(Link {
                    destination: dest_url.to_string(),
                    text: String::new(),
                    span: span_of(range),
                    form: form_of(link_type),
                    image: false,
                    quoted: quote_depth > 0,
                    definition: definition_of(form_of(link_type), &id),
                }),
                Tag::Image {
                    link_type,
                    dest_url,
                    id,
                    ..
                } => links.push(Link {
                    destination: dest_url.to_string(),
                    text: String::new(),
                    span: span_of(range),
                    form: form_of(link_type),
                    image: true,
                    quoted: quote_depth > 0,
                    definition: definition_of(form_of(link_type), &id),
                }),
                _ => {}
            },
            Event::End(tag) => match tag {
                TagEnd::BlockQuote(_) => quote_depth = quote_depth.saturating_sub(1),
                TagEnd::FootnoteDefinition => footnotes = footnotes.saturating_sub(1),
                TagEnd::Strikethrough => struck.set(struck.get().saturating_sub(1)),
                TagEnd::Paragraph
                | TagEnd::Heading(_)
                | TagEnd::Item
                | TagEnd::TableCell
                | TagEnd::CodeBlock => close(source, &mut open, &mut out, footnotes > 0),
                TagEnd::Link | TagEnd::Image => {
                    if let Some(link) = links.pop() {
                        out.links.push(link);
                    }
                }
                _ => {}
            },
            Event::Text(text) => {
                let ownership = ownership(&open, quote_depth);
                push_text(&mut open, &mut links, &text, range, ownership);
            }
            // An inline code span is not prose, whoever it sits inside.
            Event::Code(text) => {
                push_text(&mut open, &mut links, &text, range, Ownership::Code);
            }
            Event::Html(text) | Event::InlineHtml(text) => {
                if open.is_empty() {
                    let mut html = block(BlockKind::Html, span_of(range.clone()), quote_depth);
                    html.runs.push(Run {
                        text: text.to_string(),
                        span: span_of(range),
                        ownership: Ownership::Code,
                        struck: false,
                    });
                    html.footnote = footnotes > 0;
                    out.blocks.push(html);
                } else {
                    push_text(&mut open, &mut links, &text, range, Ownership::Code);
                }
            }
            // The marker stays in the text as its author wrote it, so the
            // anchor of a heading and a `Status[^1]:` line keep theirs.
            Event::FootnoteReference(_) => {
                let ownership = ownership(&open, quote_depth);
                let marker = &mended[range.clone()];
                push_text(&mut open, &mut links, marker, range, ownership);
            }
            // A break inside a paragraph is whitespace to every rule that reads
            // the paragraph as prose, so it arrives as a space rather than as a
            // newline that a sentence splitter would have to know about. The
            // soft break is also recorded, because a rule about the source form
            // reads the break itself and a backslash hard break is deliberate.
            Event::SoftBreak => {
                let ownership = ownership(&open, quote_depth);
                let span = span_of(range.clone());
                if let Some(block) = open.last_mut() {
                    block.soft_breaks.push(span);
                }
                push_text(&mut open, &mut links, " ", range, ownership);
            }
            Event::HardBreak => {
                let ownership = ownership(&open, quote_depth);
                push_text(&mut open, &mut links, " ", range, ownership);
            }
            _ => {}
        }
    }

    // A source that ends inside an unclosed construct cannot arrive from this
    // parser, which balances its own events. Draining is cheap insurance
    // against a future extension that does not.
    while !open.is_empty() {
        close(source, &mut open, &mut out, false);
    }

    out.blocks
        .sort_by_key(|block| (block.span.start, block.span.end));
    out.links
        .sort_by_key(|link| (link.span.start, link.span.end));
    out
}

fn block(kind: BlockKind, span: Span, quote_depth: usize) -> Block {
    Block {
        kind,
        span,
        quote_depth,
        runs: Vec::new(),
        soft_breaks: Vec::new(),
        info: None,
        footnote: false,
    }
}

/// Close the innermost block, and keep it only if it holds something.
///
/// A loose list produces an `Item` that holds a paragraph and no text of its
/// own. Emitting that empty item would give every prose rule a block with no
/// prose in it, and every count over the corpus a denominator that depends on
/// which list style an author used.
///
/// `footnote` is whether a definition holds the block. Blocks and definitions
/// nest, so the answer at the end of a block is the answer at its start.
fn close(source: &str, open: &mut Vec<Block>, out: &mut Body, footnote: bool) {
    if let Some(mut block) = open.pop() {
        if !block.runs.is_empty() {
            block.footnote = footnote;
            mark_footnote_address(source, &mut block);
            mark_inline_quotations(&mut block);
            out.blocks.push(block);
        }
    }
}

/// Mark a footnote that holds addresses and nothing else as code.
///
/// `[^1]: https://example.org/behaviour` is a common footnote, and its text is
/// an address and no prose. So is `behaviour.md` or `www.example.org/behaviour`.
/// A language rule that reads it reports the spelling of the address, and
/// `check --fix` then writes a different address (#2817). An address among
/// other words stays prose, in a footnote as in a paragraph. A heading keeps
/// its runs, because its anchor is made from them.
fn mark_footnote_address(source: &str, block: &mut Block) {
    if !block.footnote || matches!(block.kind, BlockKind::Heading(_)) {
        return;
    }
    if holds_addresses_alone(&as_written(source, block)) {
        for run in &mut block.runs {
            run.ownership = Ownership::Code;
        }
    }
}

/// The text of a block with each escape, character reference and line end as
/// the source has it, and without the marks of a link or an emphasis.
fn as_written(source: &str, block: &Block) -> String {
    let mut text = String::new();
    let mut end = block.span.start.offset;
    for run in &block.runs {
        let span = run.span.start.offset..run.span.end.offset;
        // The parser leaves the backslash of an escape between two runs.
        if source[end..span.start].ends_with('\\') {
            text.push('\\');
        }
        end = span.end;
        text.push_str(&source[span]);
    }
    text
}

/// Whether `text` is one or more addresses, each with the title that a link
/// can have after its address, and holds nothing else.
///
/// The parser answers it. CommonMark alone reads such a note as link reference
/// definitions, `[^1]: x.md "A title"`, and no rule read their text before the
/// scan read footnotes. A second reading of a title here would take prose for
/// one, as in `x.md (old) is not here (it moved)`.
fn holds_addresses_alone(text: &str) -> bool {
    const LABEL: &str = "[x]: ";
    let mut rest = text.trim();
    while !rest.is_empty() {
        let line = format!("{LABEL}{rest}");
        let parser = Parser::new_ext(&line, Options::empty());
        let end = match parser.reference_definitions().get("x") {
            Some(definition) if is_address(&definition.dest) => definition.span.end,
            _ => return false,
        };
        rest = rest[end - LABEL.len()..].trim_start();
    }
    true
}

/// Whether a destination is an address, a path, a file name or a fragment: it holds
/// `/` or `@`, it opens with `#`, or a `:` or a `.` inside it joins two parts.
/// The `.` that ends a sentence and the `:` that ends a word join nothing. A
/// tag after the word, as in `Rejected.<br/>`, is no part of it.
fn is_address(destination: &str) -> bool {
    let destination = destination.split('<').next().unwrap_or_default();
    destination.starts_with('#')
        || destination.contains(['/', '@'])
        || destination
            .split([':', '.'])
            .skip(1)
            .any(|part| part.starts_with(char::is_alphanumeric))
}

/// Mark the inline quotations inside one closed block.
///
/// [Authoring and lifecycle](../../../../docs/spec/authoring-and-lifecycle.md#what-a-lexical-rule-gets-wrong-and-where-posture-comes-from)
/// rules that a quotation is outside every voice rule "by construction", and
/// that this is "not an exemption that a rule declares". A block quotation
/// already arrives marked, because CommonMark has a token for it. A quotation
/// inside a sentence has no token, so this pass reads the quotation marks out
/// of the text the parse produced and splits the runs at them. No rule in the
/// check layer learns what a quotation mark is.
///
/// It runs over a closed block rather than inside the event loop, because a
/// quotation opens and closes across events. A quotation that holds a code
/// span arrives as three events, and this corpus has one.
///
/// **The rules. Each is a case in `mod tests` below, and together they are the
/// open half of HW-OBL-0086.**
///
/// - A pair marks the text between its two marks, and the marks with it.
/// - Straight `"` pairs in order of appearance. Nothing in the source says
///   which of two straight marks opens, so a straight quotation does not nest:
///   the second mark closes the first.
/// - Curly `“` and `”` pair by direction, and they do nest.
/// - An apostrophe marks nothing, straight or curly. `'` is a possessive at
///   least as often as a quotation here and the parse cannot tell the two
///   apart.
/// - A quotation may open in one run and close in a later run of the same
///   block, so a code span, a soft break and a wrapped source line are all
///   inside it. A code span between the marks stays `Code`, because a code
///   span is not prose whoever wrote it.
/// - **An unclosed mark suppresses nothing.** At the end of the block every
///   run marked since the last unmatched opening goes back to `Authored`, and
///   the runs it split are put back together. A stray mark therefore leaves
///   the block exactly as the parse produced it.
/// - A quotation never crosses a block boundary, because the state is per
///   block and is dropped with it.
///
/// A run whose span does not measure one line of the same length as its text
/// is left alone. That is the entity reference case: `&amp;` is five source
/// columns and one character, so no offset inside it can be derived by
/// counting characters, and marking nothing is the safe answer.
fn mark_inline_quotations(block: &mut Block) {
    /// A quotation that has opened and not yet closed.
    struct Open {
        /// `None` for a straight mark, which does not nest. `Some(depth)` for
        /// a curly one, which does.
        curly: Option<usize>,
        /// Where in `out` the marked runs of this quotation begin.
        from: usize,
    }

    const STRAIGHT: char = '"';
    const CURLY_OPEN: char = '\u{201C}';
    const CURLY_CLOSE: char = '\u{201D}';

    if !block
        .runs
        .iter()
        .any(|run| run.ownership == Ownership::Authored && run.text.contains(marks))
    {
        return;
    }

    // Each entry is the run it came from, so that sub-runs of one original run
    // can be put back together and sub-runs of two never are. Merging two runs
    // the parse emitted separately would change what every recorded parse says
    // about a soft break.
    let mut out: Vec<(usize, Run)> = Vec::new();
    let mut open: Option<Open> = None;

    for (origin, run) in block.runs.iter().enumerate() {
        if run.ownership != Ownership::Authored {
            out.push((origin, run.clone()));
            continue;
        }
        // A run with no mark in it needs no offset, so it takes the state
        // whole. This is the soft break and the wrapped source line: the run
        // between two marks carries no mark of its own.
        if !run.text.contains(marks) {
            let mut run = run.clone();
            if open.is_some() {
                run.ownership = Ownership::Quoted;
            }
            out.push((origin, run));
            continue;
        }
        // A run that holds a mark and cannot be measured is left alone, which
        // marks nothing rather than marking the wrong span.
        if !splittable(run) {
            out.push((origin, run.clone()));
            continue;
        }
        let chars: Vec<char> = run.text.chars().collect();
        let mut cut = 0usize;
        let push = |out: &mut Vec<(usize, Run)>, from: usize, to: usize, quoted: bool| {
            if from < to {
                out.push((origin, sub_run(run, &chars, from, to, quoted)));
            }
        };
        for (index, &c) in chars.iter().enumerate() {
            match open.as_mut() {
                None if c == STRAIGHT || c == CURLY_OPEN => {
                    push(&mut out, cut, index, false);
                    cut = index;
                    open = Some(Open {
                        curly: (c == CURLY_OPEN).then_some(1),
                        from: out.len(),
                    });
                }
                None => {}
                Some(state) => match state.curly.as_mut() {
                    None if c == STRAIGHT => {
                        push(&mut out, cut, index + 1, true);
                        cut = index + 1;
                        open = None;
                    }
                    Some(depth) if c == CURLY_OPEN => *depth += 1,
                    Some(depth) if c == CURLY_CLOSE => {
                        *depth -= 1;
                        if *depth == 0 {
                            push(&mut out, cut, index + 1, true);
                            cut = index + 1;
                            open = None;
                        }
                    }
                    _ => {}
                },
            }
        }
        push(&mut out, cut, chars.len(), open.is_some());
    }

    // An unclosed mark suppresses nothing.
    if let Some(state) = open {
        for (_, run) in out.iter_mut().skip(state.from) {
            if run.ownership == Ownership::Quoted {
                run.ownership = Ownership::Authored;
            }
        }
    }

    block.runs = coalesce(out);
}

/// Whether a character can open or close an inline quotation.
fn marks(c: char) -> bool {
    matches!(c, '"' | '\u{201C}' | '\u{201D}')
}

/// Whether an offset inside a run can be turned into a position by counting
/// characters. A `Text` event never spans a line, so a run that does, or one
/// whose text is shorter than the columns it covers, is a decoded entity
/// reference and no character count locates anything inside it.
fn splittable(run: &Run) -> bool {
    run.span.start.line == run.span.end.line
        && run.span.end.col.saturating_sub(run.span.start.col) == run.text.chars().count()
}

fn sub_run(run: &Run, chars: &[char], from: usize, to: usize, quoted: bool) -> Run {
    Run {
        text: chars[from..to].iter().collect(),
        span: Span::new(advanced(run, chars, from), advanced(run, chars, to)),
        ownership: if quoted {
            Ownership::Quoted
        } else {
            run.ownership
        },
        struck: run.struck,
    }
}

fn advanced(run: &Run, chars: &[char], characters: usize) -> Position {
    let bytes: usize = chars[..characters].iter().map(|c| c.len_utf8()).sum();
    Position::new(
        run.span.start.line,
        run.span.start.col + characters,
        run.span.start.offset + bytes,
    )
}

/// Put back together the sub-runs of one original run that ended up with the
/// same ownership, so that a block this pass changed nothing in comes out
/// byte for byte as the parse produced it.
fn coalesce(parts: Vec<(usize, Run)>) -> Vec<Run> {
    let mut out: Vec<(usize, Run)> = Vec::with_capacity(parts.len());
    for (origin, run) in parts {
        match out.last_mut() {
            Some((last_origin, last))
                if *last_origin == origin && last.ownership == run.ownership =>
            {
                last.text.push_str(&run.text);
                last.span.end = run.span.end;
            }
            _ => out.push((origin, run)),
        }
    }
    out.into_iter().map(|(_, run)| run).collect()
}

fn ownership(open: &[Block], quote_depth: usize) -> Ownership {
    if matches!(open.last().map(|b| b.kind), Some(BlockKind::Code)) {
        Ownership::Code
    } else if quote_depth > 0 {
        Ownership::Quoted
    } else {
        Ownership::Authored
    }
}

fn level_of(level: HeadingLevel) -> u8 {
    match level {
        HeadingLevel::H1 => 1,
        HeadingLevel::H2 => 2,
        HeadingLevel::H3 => 3,
        HeadingLevel::H4 => 4,
        HeadingLevel::H5 => 5,
        HeadingLevel::H6 => 6,
    }
}

fn form_of(link_type: LinkType) -> LinkForm {
    match link_type {
        LinkType::Inline => LinkForm::Inline,
        LinkType::Reference | LinkType::ReferenceUnknown => LinkForm::Reference,
        LinkType::Collapsed | LinkType::CollapsedUnknown => LinkForm::Collapsed,
        LinkType::Shortcut | LinkType::ShortcutUnknown => LinkForm::Shortcut,
        LinkType::Autolink => LinkForm::Autolink,
        LinkType::Email => LinkForm::Email,
        LinkType::WikiLink { .. } => LinkForm::Reference,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every run of the first block, as `ownership:text`. The shape the
    /// inline-quotation rules are stated in.
    fn marked(source: &str) -> Vec<String> {
        body_of(source).blocks[0]
            .runs
            .iter()
            .map(|run| format!("{}:{}", run.ownership.name(), run.text))
            .collect()
    }

    /// The case the issue exists for. The words between the marks are another
    /// author's, and `Sentence::authored` drops a `Quoted` run, so no voice
    /// rule and no lexical rule reads them.
    #[test]
    fn a_pair_of_straight_marks_marks_what_is_between_them() {
        assert_eq!(
            marked("The judgment \"we no longer describe it\" was prose.\n"),
            [
                "authored:The judgment ",
                "quoted:\"we no longer describe it\"",
                "authored: was prose."
            ]
        );
    }

    /// The other half of the pair. A fix that dropped the whole sentence would
    /// pass the case above and fail this one.
    #[test]
    fn the_same_words_outside_the_marks_stay_this_authors() {
        assert_eq!(
            marked("We no longer describe it that way, and \"so\" is short.\n"),
            [
                "authored:We no longer describe it that way, and ",
                "quoted:\"so\"",
                "authored: is short."
            ]
        );
    }

    /// An unclosed mark suppresses nothing, and it leaves the block exactly as
    /// the parse produced it rather than split at the mark. This is the rule
    /// HW-OBL-0086 asked for by name, and the conservative half of it: a stray
    /// mark can never hide prose from a rule.
    #[test]
    fn an_unclosed_mark_suppresses_nothing() {
        assert_eq!(
            marked("The width is 3\" and nothing closes it here.\n"),
            ["authored:The width is 3\" and nothing closes it here."]
        );
    }

    /// A straight mark does not nest, because nothing in the source says which
    /// of two straight marks opens. The second mark closes the first, and the
    /// third opens again.
    #[test]
    fn straight_marks_pair_in_order_and_do_not_nest() {
        assert_eq!(
            marked("He said \"she said \"yes\" to it\" once.\n"),
            [
                "authored:He said ",
                "quoted:\"she said \"",
                "authored:yes",
                "quoted:\" to it\"",
                "authored: once."
            ]
        );
    }

    /// A curly mark says which end it is, so a curly quotation nests and the
    /// whole of it is marked once.
    #[test]
    fn curly_marks_nest_by_direction() {
        assert_eq!(
            marked("He said \u{201C}she said \u{201C}yes\u{201D} to it\u{201D} once.\n"),
            [
                "authored:He said ",
                "quoted:\u{201C}she said \u{201C}yes\u{201D} to it\u{201D}",
                "authored: once."
            ]
        );
    }

    /// An apostrophe marks nothing. `'` is a possessive here at least as often
    /// as it is a quotation, and the parse cannot tell the two apart, so a rule
    /// that read it would suppress the rest of every sentence that owns
    /// something.
    #[test]
    fn an_apostrophe_marks_nothing() {
        assert_eq!(
            marked("The author's own sentence, and 'this' as well.\n"),
            ["authored:The author's own sentence, and 'this' as well."]
        );
    }

    /// A quotation opens in one run and closes in another. A code span inside
    /// it stays code, because a code span is not prose whoever wrote it, and
    /// the text on either side of the span is the quoted author's.
    ///
    /// This is not hypothetical. `docs/evaluations/n8n-worked-example.md:427`
    /// quotes a sentence of another project that holds a code span, and it
    /// carried a `language.controlled.not_met` suppression for that reason.
    #[test]
    fn a_quotation_closes_in_a_later_run_and_keeps_a_code_span_as_code() {
        assert_eq!(
            marked("It reads \"do not link `testing/`\", which is wrong.\n"),
            [
                "authored:It reads ",
                "quoted:\"do not link ",
                "code:testing/",
                "quoted:\"",
                "authored:, which is wrong."
            ]
        );
    }

    /// A `Text` event never spans a line, so a quotation over a wrapped source
    /// line arrives as three runs and the soft break between them is inside the
    /// quotation.
    #[test]
    fn a_quotation_survives_a_wrapped_source_line() {
        assert_eq!(
            marked("It reads \"one phrase\nand another\" here.\n"),
            [
                "authored:It reads ",
                "quoted:\"one phrase",
                "quoted: ",
                "quoted:and another\"",
                "authored: here."
            ]
        );
    }

    /// A quotation never crosses a block boundary. The state is per block, so
    /// an unclosed mark in one paragraph cannot reach into the next.
    #[test]
    fn a_mark_does_not_reach_the_next_block() {
        let body = body_of("An open \" mark here.\n\nAnd the next paragraph.\n");
        assert_eq!(body.blocks[1].runs[0].ownership, Ownership::Authored);
        assert_eq!(body.blocks[1].runs[0].text, "And the next paragraph.");
    }

    /// Inside a block quotation every run is already another author's, so this
    /// pass has nothing to mark and does not split the block at a mark.
    #[test]
    fn a_mark_inside_a_block_quotation_splits_nothing() {
        assert_eq!(
            marked("> He said \"yes\" to it.\n"),
            ["quoted:He said \"yes\" to it."]
        );
    }

    /// The title of a heading drops its inline HTML and the explicit id at
    /// its end, and it leaves what `explicit_id` and `anchor_text` return
    /// alone (#2535).
    #[test]
    fn the_title_of_a_heading_drops_its_inline_html_and_its_explicit_id() {
        let heading = |source: &str| {
            body_of(source)
                .headings()
                .next()
                .expect("a heading")
                .clone()
        };
        for (source, title) in [
            ("## Setup\n", "Setup"),
            ("## Setup <!-- note -->\n", "Setup"),
            ("## <!-- note --> Setup\n", "Setup"),
            ("## Setup {#x}\n", "Setup"),
            ("## Setup <!-- note --> {#x}\n", "Setup"),
            ("## Setup <!-- note --> {/* #x */}\n", "Setup"),
            ("## Setup <!-- note --> <!-- #x -->\n", "Setup"),
            ("## Set<!-- n -->up\n", "Setup"),
            ("## <b>Setup</b> now\n", "Setup now"),
            // The space inside stays as written.
            ("## Release <!-- n --> notes\n", "Release  notes"),
            // A code span is not HTML.
            ("## Setup `<!-- note -->`\n", "Setup <!-- note -->"),
            ("## Use `code` here {#x}\n", "Use code here"),
            // A marker that is not at the end is text.
            ("## Setup {#x} <!-- note -->\n", "Setup {#x}"),
        ] {
            assert_eq!(heading(source).title(), title, "{source}");
        }
        // The two older readers return what they did.
        let both = heading("## Setup <!-- note --> {#x}\n");
        let explicit = both.explicit_id().expect("an explicit id");
        assert_eq!(explicit.id, "x");
        assert_eq!(explicit.text, "Setup <!-- note -->");
        assert!(explicit.brace);
        assert_eq!(both.anchor_text(), "Setup  {#x}");
        // A marker in the run of the text leaves the text in front of it.
        let plain = heading("## Use `code` here {#x}\n");
        let explicit = plain.explicit_id().expect("an explicit id");
        assert_eq!(explicit.text, "Use code here");
        // A paragraph has no marker, and its title is its text without HTML.
        let body = body_of("Setup <!-- note --> {#x}\n");
        assert_eq!(body.blocks[0].title(), "Setup  {#x}");
    }

    fn body_of(source: &str) -> Body {
        scan(source, source, 0)
    }

    /// The fact a source-form rule reads. A paragraph written over two lines
    /// holds one soft break, and the break points at the line the source wrapped
    /// onto.
    /// The fact a source-form rule reads. A paragraph written over two lines
    /// holds one soft break, and the break ends where the source wrapped onto.
    ///
    /// The block span is no substitute. It ends on the line after the last one
    /// the paragraph writes, because the range the parser reports runs to the
    /// start of the next block, and a rule that compared its two line numbers
    /// would report every paragraph in the corpus.
    #[test]
    fn a_wrapped_paragraph_records_the_break() {
        let body = body_of("One sentence that the source\nbroke over two lines.\n");
        let paragraph = &body.blocks[0];
        assert_eq!(paragraph.kind, BlockKind::Paragraph);
        assert_eq!(paragraph.soft_breaks.len(), 1);
        assert_eq!(paragraph.soft_breaks[0].end.line, 2);
        assert_eq!(paragraph.soft_breaks[0].end.col, 1);
        assert_eq!((paragraph.span.start.line, paragraph.span.end.line), (1, 3));
    }

    /// The distinction the parser exists to make here. A trailing backslash is a
    /// break the author asked for, and `CLAUDE.md` allows it. Nothing that counts
    /// lines can tell the two apart, and this can.
    #[test]
    fn a_backslash_break_is_not_a_soft_break() {
        let body = body_of("One line the author broke\\\non purpose.\n");
        let paragraph = &body.blocks[0];
        assert_eq!((paragraph.span.start.line, paragraph.span.end.line), (1, 3));
        assert!(paragraph.soft_breaks.is_empty());
    }

    /// One line is one block with nothing recorded, which is the shape of every
    /// paragraph this repository writes.
    #[test]
    fn a_paragraph_on_one_line_records_nothing() {
        let body = body_of("One sentence on one line.\n");
        assert!(body.blocks[0].soft_breaks.is_empty());
    }

    /// A fenced block is verbatim, and a rule about the source form has no
    /// business inside it. The scan keeps its breaks on the code block, where the
    /// rule that skips code never reads them.
    #[test]
    fn a_code_block_keeps_its_breaks_on_the_code_block() {
        let body = body_of("```\nfirst\nsecond\n```\n");
        assert_eq!(body.blocks[0].kind, BlockKind::Code);
    }

    /// The first word of a fence's info string is kept, because a rule that
    /// reads commands reads only a block its author tagged as a shell (#1051).
    /// An untagged fence and an indented block carry none.
    #[test]
    fn a_fenced_block_keeps_the_first_word_of_its_info_string() {
        let tagged = body_of("```sh title=x\nx\n```\n");
        assert_eq!(tagged.blocks[0].info.as_deref(), Some("sh"));
        let untagged = body_of("```\nx\n```\n");
        assert_eq!(untagged.blocks[0].info, None);
        let indented = body_of("Text.\n\n    x\n");
        assert_eq!(indented.blocks[1].kind, BlockKind::Code);
        assert_eq!(indented.blocks[1].info, None);
    }

    /// A closing fence that a tab follows still closes the block. CommonMark
    /// allows any spaces or tabs after a closing fence, and the parser this
    /// engine uses reads only spaces there. Without the repair every heading
    /// after such a fence is code, and a live link to one reads as dead: 20
    /// such findings in one file of kubernetes/enhancements (#2395).
    #[test]
    fn a_closing_fence_that_a_tab_follows_closes_the_block() {
        for source in [
            "```\ncode\n```\t\n\n## After\n",
            "~~~\ncode\n~~~\t\n\n## After\n",
            "```sh\ncode\n  ```` \t\t\n\n## After\n",
            "> ```\n> code\n> ```\t\n>\n> ## After\n",
            "- item\n\n  ```\n  code\n  ```\t\n## After\n",
            "```\r\ncode \u{e9}\r\n```\t\r\n\r\n## After\r\n",
        ] {
            let body = body_of(source);
            let headings: Vec<String> = body.headings().map(Block::text).collect();
            assert_eq!(headings, ["After"], "{source:?}");
            // One byte for one byte, so the heading keeps its own line.
            let after = body.headings().next().unwrap();
            let line = source
                .lines()
                .position(|l| l.ends_with("## After"))
                .unwrap()
                + 1;
            assert_eq!(after.span.start.line, line, "{source:?}");
        }
    }

    /// The repair reaches a fence line and nothing else. A tab that ends a
    /// line of code is the author's, and the block keeps it.
    #[test]
    fn a_tab_that_ends_a_line_of_code_is_kept() {
        let body = body_of("```\nlet x = 1;\t\n```\n");
        assert_eq!(body.blocks[0].text(), "let x = 1;\t\n");
        // A line that opens with three backticks and goes on past its tab is
        // a paragraph with a code span in it, and not a fence.
        let body = body_of("```a\tb``` and more\n");
        assert_eq!(body.blocks[0].text(), "a\tb and more");
    }

    /// A reference, collapsed or shortcut link carries the span of the
    /// definition its destination is written in, whatever the case of its
    /// label, and an inline link carries none. A writer that rewrites the
    /// destination edits that range (#2383).
    #[test]
    fn a_reference_link_carries_the_span_of_its_definition() {
        let source =
            "See [one][First], [first][] and [first].\n\nAnd [two](b.md).\n\n[first]: a.md \"A\"\n";
        let body = body_of(source);
        let definition = "[first]: a.md \"A\"";
        let at = source
            .find(definition)
            .expect("the definition is in the source");
        assert_eq!(body.links.len(), 4);
        for link in &body.links[..3] {
            let span = link
                .definition
                .expect("a reference link carries its definition");
            assert_eq!(
                &source[span.start.offset..span.end.offset].trim_end(),
                &definition
            );
            assert_eq!(span.start.offset, at);
        }
        assert_eq!(body.links[3].definition, None);
    }

    /// What the scan makes of a footnote (#2817). The marker is the text its
    /// author wrote and no link. Each block of a definition is a block of its
    /// own kind with its own span, and it says that a footnote holds it.
    #[test]
    fn a_footnote_is_blocks_that_say_so() {
        let source = "## One[^1]\n\nA[^2] b [^u].\n[^1]: Rejected.\n[^2]: See [x](x.md).\n\n    \
                      More.\n\n    - Item.\n\n      [^3]: Inner.\n\n    End.\n\n    <div></div>\n\nAfter.\n\n<p></p>\n";
        let body = body_of(source);
        let read: Vec<(&str, String, &str, bool)> = body
            .blocks
            .iter()
            .map(|block| {
                let span = &source[block.span.start.offset..block.span.end.offset];
                (block.kind.name(), block.text(), span.trim(), block.footnote)
            })
            .collect();
        let row = |kind, text: &str, span, footnote| (kind, text.to_string(), span, footnote);
        assert_eq!(
            read,
            [
                row("heading", "One[^1]", "## One[^1]", false),
                row("paragraph", "A[^2] b [^u].", "A[^2] b [^u].", false),
                row("paragraph", "Rejected.", "Rejected.", true),
                row("paragraph", "See x.", "See [x](x.md).", true),
                row("paragraph", "More.", "More.", true),
                row("paragraph", "Item.", "Item.", true),
                row("paragraph", "Inner.", "Inner.", true),
                row("paragraph", "End.", "End.", true),
                row("html", "<div></div>\n", "<div></div>", true),
                row("paragraph", "After.", "After.", false),
                row("html", "<p></p>\n", "<p></p>", false),
            ]
        );
        let links: Vec<&str> = body.links.iter().map(|l| l.destination.as_str()).collect();
        assert_eq!(links, ["x.md"]);
        let marker = &body.blocks[0].runs[1];
        assert_eq!(marker.ownership, Ownership::Authored);
        assert_eq!(
            &source[marker.span.start.offset..marker.span.end.offset],
            "[^1]"
        );
        // A marker in a block quote belongs to the author of the quotation.
        let body = body_of("> q[^1]\n>\n> [^1]: Quoted.\n");
        for run in body.blocks.iter().flat_map(|block| &block.runs) {
            assert_eq!(run.ownership, Ownership::Quoted, "{run:?}");
        }
        assert_eq!(body.blocks[1].quote_depth, 1);
        assert!(body.blocks[1].footnote);
    }

    /// The `/` of a tag makes no path of the word beside it.
    #[test]
    fn a_tag_beside_a_word_makes_no_address() {
        let body = body_of("[^1]: Behaviour.<br/>\n");
        assert_eq!(body.blocks[0].runs[0].ownership, Ownership::Authored);
        let body = body_of("[^1]: behaviour.md<br/>\n");
        assert_eq!(body.blocks[0].runs[0].ownership, Ownership::Code);
    }

    /// A heading opens a section on the page and nowhere else.
    #[test]
    fn a_heading_in_a_quote_or_a_footnote_opens_no_section() {
        let body = body_of("## A\n\n> ## B\n\nText.\n\n[^1]: ## C\n\n### D\n");
        let levels: Vec<_> = body.blocks.iter().map(Block::opens_section).collect();
        assert_eq!(levels, [Some(2), None, None, None, Some(3)]);
        assert_eq!(body.headings().count(), 4);
    }

    /// A footnote that holds addresses alone is code, so that no rule spells it and
    /// no fix writes it. An address among words, one outside a footnote and
    /// one that is a heading are what they were.
    #[test]
    fn a_footnote_that_is_one_address_is_code() {
        for (source, code) in [
            ("[^1]: https://example.org/behaviour\n", true),
            ("[^1]: <https://example.org/behaviour>\n", true),
            ("[^1]: https://example.org/a_b_c&amp;d\n", true),
            ("[^1]: www.example.org/behaviour\n", true),
            ("[^1]: mailto:behaviour@example.org\n", true),
            ("[^1]: <mailto:behaviour@example.org>\n", true),
            ("[^1]: behaviour@localhost\n", true),
            ("[^1]: urn:example:behaviour\n", true),
            ("[^1]: doi:10.1000/behaviour\n", true),
            ("[^1]: behaviour.md\n", true),
            ("[^1]: <behaviour.md>\n", true),
            ("[^1]: src/behaviour\n", true),
            ("[^1]: #behaviour\n", true),
            ("[^1]: behaviour.md \"One title\"\n", true),
            ("[^1]: behaviour.md 'One title'\n", true),
            ("[^1]: behaviour.md (One title)\n", true),
            ("[^1]: behaviour.md\n    colour.md\n", true),
            ("[^1]: behaviour.md\t\"One title\"\n", true),
            (
                "[^1]: behaviour.md\n    \"One title\"\n    colour.md 'Two'\n",
                true,
            ),
            ("[^1]: behaviour.md \"One \\\" title\"\n", true),
            ("[^1]: behaviour.md \"One &quot; title\"\n", true),
            ("[^1]: <my behaviour.md>\n", true),
            ("[^1]: <my behaviour.md> (One title)\n", true),
            ("[^1]: [behaviour.md](x.md)\n", true),
            ("[^1]: behaviour.md (one) is not (two)\n", false),
            ("[^1]: behaviour.md \"One\" is not \"two\"\n", false),
            ("[^1]: behaviour.md 'One' is not 'two'\n", false),
            ("[^1]: behaviour.md \"One\"\n    Two.\n", false),
            ("[^1]: behaviour.md and colour.md\n", false),
            ("[^1]: <the 2 behaviours>\n", false),
            ("[^1]: Behaviour.\n", false),
            ("[^1]: Behaviour:\n", false),
            ("[^1]: Behaviour...\n", false),
            ("[^1]: Behaviour \"One title\"\n", false),
            ("[^1]: behaviour.md \"One\" more\n", false),
            ("[^1]: behaviour.md is (one)\n", false),
            ("[^1]: See https://example.org/behaviour\n", false),
            ("[^1]: [Behaviour](https://example.org/)\n", false),
            ("[^1]: # https://example.org/behaviour\n", false),
            ("https://example.org/behaviour\n", false),
        ] {
            let body = body_of(source);
            assert_eq!(body.blocks.len(), 1, "{source}");
            for run in &body.blocks[0].runs {
                assert_eq!(run.ownership == Ownership::Code, code, "{source}{run:?}");
            }
        }
    }
}
