// SPDX-License-Identifier: Apache-2.0
//! The header `headwater infer --headers` proposes for each file of a folder
//! that has none (#2785).
//!
//! It reads the facts a file already shows and composes a front matter block
//! from them, and it does no I/O: the caller hands it a reader and writes what
//! it returns. [`docs/interfaces/headwater-infer.md`](../../../../docs/interfaces/headwater-infer.md)
//! states the source of each value and each case that is left out.
//!
//! Two rules decide every case the contract does not name. A value is written
//! only where the file states it, so a doubtful reading is left out and named
//! in the report rather than guessed. And no value comes from git, from the
//! clock or from a second document, because none of those is the fact the
//! facet asks for (HW-OBL-0057).

use crate::write::{quoted, scalar};
use crate::Sources;
use headwater_census::census::{Outcome, Placement, Untyped};
use headwater_census::resolve::{shelf_for, ShelfMatch};
use headwater_census::shelves::Shelf;
use headwater_check::lifecycle_state::{Standing, StateFacet};
use headwater_check::shape::condition_holds_by;
use headwater_check::Date;
use headwater_doc::{Block, BlockKind, Body, Run, Span};
use headwater_meta::identifier::{Needs, Template};
use std::collections::BTreeMap;
use std::ops::Range;

const FROM_NAME: &str = "from the file name";
const FROM_HEADING: &str = "from the first heading";
const FROM_STATUS: &str = "from the status line";
const FROM_DATE: &str = "from the date line";
const FROM_SUMMARY: &str = "from the Summary section";
const FROM_ABSTRACT: &str = "from the Abstract section";

/// The letters a file name may write before its number. A closed list, because
/// `python-3-support.md` is not the third document of anything.
const PREFIXES: [&str; 4] = ["adr", "dr", "rfc", "decision"];

/// Words that say a record ended, in a taxonomy that may name no such state.
/// One of them beside `Accepted` means that the first word is history. The
/// contract of `infer` lists them. `WAS_REPLACED` in `survey` is a second list
/// because it compares parts of a line, and this one compares whole words.
const ENDED: [&str; 16] = [
    "superseded",
    "superceded",
    "replaced",
    "replacement",
    "replacements",
    "succeeded",
    "deprecated",
    "rejected",
    "withdrawn",
    "abandoned",
    "retired",
    "obsolete",
    "obsoleted",
    "reverted",
    "cancelled",
    "canceled",
];

/// The members of [`ENDED`] that say another record took over.
const REPLACED: [&str; 3] = ["superseded", "superceded", "replaced"];

/// One proposed line: the key, the value as YAML, and where the file shows it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Value {
    pub key: String,
    /// The value as a reader of the front matter gets it back.
    pub plain: String,
    yaml: String,
    source: &'static str,
}

/// The header of one file.
#[derive(Clone, Debug)]
pub struct Header {
    pub path: String,
    pub kind: String,
    pub values: Vec<Value>,
    /// Each value the kind owes that the file does not show, with the reason.
    pub left: Vec<(String, String)>,
    /// Whether the status line has a word for a replacement.
    pub replaced: bool,
    /// The block, both fences included, with `\n` line ends.
    pub block: String,
    /// The whole file with the block in it.
    pub text: String,
}

/// What a run over one folder proposes.
#[derive(Clone, Debug, Default)]
pub struct Plan {
    pub headers: Vec<Header>,
    /// Each file with no front matter that gets no header, with the reason.
    pub left: Vec<(String, String)>,
    /// Files with a front matter block, which no run changes.
    pub typed: usize,
    pub generated: usize,
    pub excluded: usize,
    pub unreadable: usize,
    /// Each owed value over the proposed headers: its name, how many headers
    /// carry it, and how many owe it.
    pub owed: Vec<(String, usize, usize)>,
}

impl Plan {
    /// Every file the run read or counted.
    pub fn files(&self) -> usize {
        self.headers.len()
            + self.left.len()
            + self.typed
            + self.generated
            + self.excluded
            + self.unreadable
    }

    /// How many owed values no header carries.
    pub fn missing(&self) -> usize {
        self.owed.iter().map(|(_, held, of)| of - held).sum()
    }
}

/// Plan a header for each file below `folder`, which is relative to the root,
/// written with `/`, and empty for the root itself. `None` where no declared
/// shelf claims a file there.
pub fn plan(
    sources: &Sources<'_>,
    folder: &str,
    read: &dyn Fn(&str) -> Result<String, String>,
) -> Option<Plan> {
    let mut plan = Plan::default();
    let mut claimed = false;
    // The files a kind types and that have no front matter, with that kind.
    let mut candidates: Vec<(&str, &Shelf, &str)> = Vec::new();
    for row in &sources.census.rows {
        let path = row.path.as_str();
        if !within(path, folder) || (!path.ends_with(".md") && row.outcome.class() != "untyped") {
            continue;
        }
        let shelf = match shelf_for(path, sources.shelves) {
            ShelfMatch::Matched { shelf, .. } => Some(shelf),
            ShelfMatch::Stopped(_) => None,
        };
        let mut leave = |why: String| plan.left.push((path.to_string(), why));
        match &row.outcome {
            Outcome::Typed { .. } => plan.typed += 1,
            Outcome::Generated { .. } => plan.generated += 1,
            Outcome::Excluded { .. } => {
                plan.excluded += 1;
                continue;
            }
            Outcome::Unreadable(_) => plan.unreadable += 1,
            Outcome::NotADocument | Outcome::Unwalkable(_) => continue,
            Outcome::Untyped(Untyped::Unresolved { reason, .. }) => match &row.document {
                Some(document) if !document.facets.is_empty() => plan.typed += 1,
                _ => leave(reason.to_string()),
            },
            Outcome::Untyped(Untyped::NoFrontMatter {
                comment: Some(_), ..
            }) => leave("it is not Markdown, and this run writes no comment header".to_string()),
            Outcome::Untyped(Untyped::NoFrontMatter { placement, .. }) => match placement {
                Placement::Kind { kind, .. } => {
                    if let Some(shelf) = shelf {
                        candidates.push((path, shelf, kind));
                    }
                }
                Placement::Admits {
                    discriminator,
                    kinds,
                } => leave(format!(
                    "its shelf admits {}, and nothing in the file says which. Write `{discriminator}` by hand",
                    kinds
                        .iter()
                        .map(|kind| format!("`{kind}`"))
                        .collect::<Vec<_>>()
                        .join(", ")
                )),
            },
        }
        claimed |= shelf.is_some();
    }
    if !claimed {
        return None;
    }

    let ids = identifiers(sources, &candidates);
    for ((path, shelf, kind), id) in candidates.into_iter().zip(ids) {
        match read(path).and_then(|source| header(sources, path, shelf, kind, id, &source)) {
            Ok(header) => plan.headers.push(header),
            Err(why) => plan.left.push((path.to_string(), why)),
        }
    }
    plan.left.sort();
    for header in &plan.headers {
        let held = header
            .values
            .iter()
            .filter(|value| owes(sources, header, &value.key))
            .map(|value| (value.key.as_str(), 1));
        let left = header.left.iter().map(|(name, _)| (name.as_str(), 0));
        for (name, carried) in held.chain(left) {
            match plan.owed.iter_mut().find(|(known, ..)| known == name) {
                Some((_, held, of)) => {
                    *held += carried;
                    *of += 1;
                }
                None => plan.owed.push((name.to_string(), carried, 1)),
            }
        }
    }
    Some(plan)
}

fn within(path: &str, folder: &str) -> bool {
    folder.is_empty()
        || path
            .strip_prefix(folder)
            .is_some_and(|rest| rest.starts_with('/'))
}

/// Whether the kind of a header owes the value it carries under `key`.
fn owes(sources: &Sources<'_>, header: &Header, key: &str) -> bool {
    key == "id"
        || sources
            .shape
            .required_facets(&header.kind)
            .iter()
            .any(|name| name == key)
}

/// The number a file name opens with, and the letters before it.
///
/// `None` where a second number follows the first, because `2024-03-04-x.md`
/// opens with a date.
fn number(path: &str) -> Option<(Option<&str>, u64)> {
    let name = path.rsplit('/').next().unwrap_or(path);
    let stem = name.strip_suffix(".md").unwrap_or(name);
    let digits = |text: &str| text.bytes().take_while(u8::is_ascii_digit).count();
    let separated = |text: &str| text.is_empty() || text.starts_with(['-', '_', '.', ' ']);

    let letters = stem.bytes().take_while(u8::is_ascii_alphabetic).count();
    let (prefix, rest) = stem.split_at(letters);
    let prefix = (!prefix.is_empty()).then_some(prefix);
    if prefix.is_some_and(|prefix| !PREFIXES.contains(&prefix.to_lowercase().as_str())) {
        return None;
    }
    let rest = match prefix {
        Some(_) => rest.strip_prefix(['-', '_']).unwrap_or(rest),
        None => rest,
    };
    let (value, after) = rest.split_at(digits(rest));
    if !separated(after) {
        return None;
    }
    if let Some(next) = after.get(1..) {
        let second = digits(next);
        if second > 0 && separated(&next[second..]) {
            return None;
        }
    }
    Some((prefix, value.parse().ok()?))
}

/// The identifier of each candidate, or why it has none. `None` for a kind
/// with no scheme, which owes no identifier.
fn identifiers(
    sources: &Sources<'_>,
    candidates: &[(&str, &Shelf, &str)],
) -> Vec<Option<Result<String, String>>> {
    // Every Markdown file with a number, whatever became of it: a number that
    // two files of one directory carry names neither of them.
    let mut numbered: BTreeMap<(&str, u64), Vec<&str>> = BTreeMap::new();
    for row in &sources.census.rows {
        let path = row.path.as_str();
        if let (true, Some((_, value))) = (path.ends_with(".md"), number(path)) {
            numbered
                .entry((directory(path), value))
                .or_default()
                .push(path);
        }
    }
    let mut ids: Vec<Option<Result<String, String>>> = candidates
        .iter()
        .map(|(path, _, kind)| {
            let scheme = sources.shape.identifier_scheme_of(kind)?;
            Some((|| {
                let template = Template::parse(&scheme.pattern, &scheme.namespace)
                    .map_err(|why| why.to_string())?;
                if !matches!(template.needs().as_slice(), [Needs::Sequence { .. }]) {
                    return Err(format!(
                        "the scheme `{}` needs more than a number",
                        scheme.name
                    ));
                }
                let (_, value) = number(path)
                    .ok_or_else(|| "the file name does not open with one number".to_string())?;
                if let Some(other) = numbered
                    .get(&(directory(path), value))
                    .and_then(|paths| paths.iter().find(|other| *other != path))
                {
                    return Err(format!("{} has the same number", shown(other)));
                }
                let id = template.mint(None, Some(value)).map_err(|_| {
                    format!("the number {value} does not fit `{}`", template.render())
                })?;
                match spent(sources, &scheme.name, &id) {
                    Some(why) => Err(format!("{id} is already used, {why}")),
                    None => Ok(id),
                }
            })())
        })
        .collect();

    let mut held: BTreeMap<String, usize> = BTreeMap::new();
    for id in ids.iter().flatten().flatten() {
        *held.entry(id.clone()).or_default() += 1;
    }
    for id in &mut ids {
        if let Some(Ok(value)) = id {
            if held[value.as_str()] > 1 {
                *id = Some(Err(format!("two files of this run get {value}")));
            }
        }
    }
    ids
}

/// Where an identifier is already used: a document, a claim on the tree, or a
/// claim on a ref of the local repository.
fn spent(sources: &Sources<'_>, scheme: &str, id: &str) -> Option<String> {
    let held = |node: &&headwater_graph::index::Node| {
        node.id == id || node.former.iter().any(|(former, _)| former == id)
    };
    if let Some(node) = sources
        .index
        .typed
        .iter()
        .chain(sources.index.untyped.iter())
        .find(held)
    {
        return Some(format!("by {}", shown(&node.path)));
    }
    if sources.claims.ids_of(scheme).any(|claimed| claimed == id) {
        return Some("by a claim file under `.headwater/ids/`".to_string());
    }
    sources
        .refs?
        .claims
        .iter()
        .find(|claim| claim.scheme == scheme && claim.id == id)
        .map(|claim| format!("by a claim on `{}`", shown(&claim.reference)))
}

fn directory(path: &str) -> &str {
    path.rsplit_once('/').map_or("", |(directory, _)| directory)
}

fn shown(text: &str) -> String {
    headwater_check::paint::visible(text).into_owned()
}

/// What the text of one file shows, before any declaration is read.
#[derive(Default)]
struct Facts {
    title: Option<String>,
    status: Status,
    dates: Vec<String>,
    summary: Option<(String, &'static str)>,
}

/// What the one region of a page that states its status holds: all above the
/// first section, and each `Status` section with its heading.
#[derive(Default)]
struct Status {
    /// The value of each status line.
    named: Vec<Line>,
    /// Every other line, whatever block holds it.
    near: Vec<Line>,
}

impl Status {
    /// Take one line, with the value it states where it is a status line.
    fn add(&mut self, value: Option<&str>, line: &Line) {
        match value.map(str::to_string) {
            Some(text) => self.named.push(Line {
                text,
                struck: line.struck,
            }),
            None => self.near.push(line.clone()),
        }
    }
}

/// The part of the page a block sits in.
enum Section {
    /// Above the first section, where a record writes its status and date.
    Head,
    Summary,
    Abstract,
    Other,
}

fn facts(source: &str, body: &Body) -> Facts {
    let mut facts = Facts::default();
    let mut section = Section::Head;
    // The level of the `Status` section that is open, and whether its first
    // line is still to come.
    let mut open: Option<(u8, bool)> = None;
    let markup = Markup::of(source, body);
    for block in &body.blocks {
        // A footnote is text near the status, as a block quote is, and neither
        // states a value of the page.
        let authored = block.quote_depth == 0 && !block.footnote;
        let mut head = matches!(section, Section::Head);
        if let (true, BlockKind::Heading(level)) = (authored, block.kind) {
            let text = collapsed(&block.title());
            let title = level == 1 && facts.title.is_none() && !text.is_empty();
            if !(title && head) {
                head = false;
                open = open.filter(|(opened, _)| level > *opened);
            }
            if title {
                facts.title = Some(text);
                continue;
            }
        }
        let prose = authored && matches!(block.kind, BlockKind::Paragraph | BlockKind::Item);
        let lines = markup.lines(source, block);
        if head || open.is_some() {
            for line in &lines {
                let date = keyed(&line.text, "date");
                if prose && !line.struck {
                    facts.dates.extend(date.map(str::to_string));
                }
                // Above the first section only a `Status:` line states one. In
                // the section its first line does.
                let value = match keyed(&line.text, "status") {
                    None if !head && date.is_none() => Some(line.text.as_str()),
                    value => value,
                };
                let states = prose && (head || open.is_some_and(|(_, first)| first));
                let value = value.filter(|value| states && !value.is_empty());
                facts.status.add(value, line);
                open = open.map(|(level, first)| (level, first && value.is_none()));
            }
        }
        if !authored {
            continue;
        }
        match block.kind {
            BlockKind::Heading(level) => {
                let text = collapsed(&block.title());
                section = match text.to_lowercase().as_str() {
                    "summary" => Section::Summary,
                    "abstract" => Section::Abstract,
                    _ => Section::Other,
                };
                let status = match text.eq_ignore_ascii_case("status") {
                    true => Some(""),
                    false => keyed(&text, "status"),
                };
                if let (Some(value), None) = (status, open) {
                    let struck = lines.iter().any(|line| line.struck);
                    let value = Some(value).filter(|value| !value.is_empty());
                    open = Some((level, value.is_none()));
                    let text = text.clone();
                    facts.status.add(value, &Line { text, struck });
                }
            }
            BlockKind::Paragraph | BlockKind::Item => match section {
                Section::Summary | Section::Abstract => {
                    let from = match section {
                        Section::Abstract => FROM_ABSTRACT,
                        _ => FROM_SUMMARY,
                    };
                    if block.kind == BlockKind::Paragraph && facts.summary.is_none() {
                        facts.summary = first_sentence(body, block).map(|text| (text, from));
                    }
                    section = Section::Other;
                }
                Section::Head | Section::Other => {}
            },
            // A template keeps its guidance in a comment, so a comment does
            // not stand between a heading and its paragraph.
            BlockKind::Html => {}
            BlockKind::Code | BlockKind::TableCell => {
                if let Section::Summary | Section::Abstract = section {
                    section = Section::Other;
                }
            }
        }
    }
    facts
}

/// One line of a block as a reader sees it, and whether the page strikes a
/// part of it through.
#[derive(Clone, Default)]
struct Line {
    text: String,
    struck: bool,
}

/// What the HTML and the strikethrough of a page do to the text around them.
struct Markup {
    /// What `<del>`, `<s>` or `<strike>` holds. [`Run::struck`] is the same
    /// for a strikethrough of the Markdown.
    struck: Vec<Range<usize>>,
    /// The comments, which no reader sees.
    comments: Vec<Range<usize>>,
}

impl Markup {
    fn of(source: &str, body: &Body) -> Markup {
        let mut markup = Markup {
            struck: Vec::new(),
            comments: Vec::new(),
        };
        let mut comment = false;
        let mut open = None;
        for run in body.blocks.iter().flat_map(html) {
            let Range { start: mut at, end } = range(&run.span);
            while let Some(rest) = source.get(at..end).filter(|rest| !rest.is_empty()) {
                if comment {
                    let closes = rest.find("-->").map(|found| at + found);
                    comment = closes.is_none();
                    markup.comments.push(at..closes.unwrap_or(end));
                    at = closes.unwrap_or(end);
                    continue;
                }
                let Some(tag) = rest.find('<') else { break };
                comment = rest[tag..].starts_with("<!--");
                at += tag;
                if comment {
                    continue;
                }
                let name = rest[tag + 1..].trim_start_matches('/');
                let name = name.split(|c: char| !c.is_ascii_alphanumeric()).next();
                let name = name.unwrap_or_default().to_ascii_lowercase();
                if ["del", "s", "strike"].contains(&name.as_str()) {
                    match rest[tag + 1..].starts_with('/') {
                        true => markup.struck.extend(open.take().map(|from| from..at)),
                        false => open = open.or(Some(at)),
                    }
                }
                at += 1;
            }
        }
        // A browser strikes to the end of the page where no tag closes it.
        markup.struck.extend(open.map(|from| from..source.len()));
        markup
    }

    /// The lines of a block, one for each line of the source. [`Block::text`]
    /// joins them, and `Status:` over `Date:` with no blank line between is one
    /// paragraph.
    fn lines(&self, source: &str, block: &Block) -> Vec<Line> {
        let mut lines = vec![Line::default()];
        let mut end = block.runs.first().map_or(0, |run| range(&run.span).start);
        for run in &block.runs {
            let at = range(&run.span);
            // A fence or a rule inside a list item stands between two words.
            let between = source.get(end..at.start).unwrap_or_default();
            if let Some(line) = lines.last_mut().filter(|_| between.contains(['\n', '\r'])) {
                line.text.push(' ');
            }
            end = at.end;
            let within = |held: &Range<usize>| held.start < at.end && at.start < held.end;
            let struck = run.struck || self.struck.iter().any(within);
            if block.kind == BlockKind::Html {
                // A comment is all of its line or one end of it.
                let hidden = |i: usize| self.comments.iter().any(|held| held.contains(&i));
                let seen = run.text.char_indices();
                let seen = seen.filter(|(i, _)| !hidden(at.start + i));
                lines[0].text.extend(seen.map(|(_, c)| c));
                lines[0].struck |= struck;
                continue;
            }
            let markup = block.kind != BlockKind::Code && run.is_inline_html();
            let written = source.get(at.clone()).unwrap_or_default();
            if run.text == " " && written.contains(['\n', '\r']) {
                lines.push(Line::default());
            } else if let Some(line) = lines.last_mut() {
                // A `<br>` stands between two words, and no other tag joins two.
                line.text.push_str(if markup { " " } else { &run.text });
                line.struck |= struck && !markup;
            }
        }
        for line in &mut lines {
            line.text = collapsed(&line.text);
        }
        lines
    }
}

/// The runs of a block that are HTML. A code block is code to the same test.
fn html(block: &Block) -> impl Iterator<Item = &Run> {
    let code = block.kind == BlockKind::Code;
    let runs = block.runs.iter();
    runs.filter(move |run| !code && run.is_inline_html())
}

fn range(span: &Span) -> Range<usize> {
    span.start.offset..span.end.offset
}

fn collapsed(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The value of a `key: value` line, in any case of the key.
fn keyed<'a>(line: &'a str, key: &str) -> Option<&'a str> {
    let (name, value) = line.split_once(':')?;
    name.trim().eq_ignore_ascii_case(key).then(|| value.trim())
}

fn first_sentence(body: &Body, block: &Block) -> Option<String> {
    body.sentences()
        .iter()
        .find(|sentence| {
            sentence.span.start.offset >= block.span.start.offset
                && sentence.span.end.offset <= block.span.end.offset
        })
        .map(|sentence| collapsed(&sentence.text))
        .filter(|text| !text.is_empty())
}

/// A title without the number the file name already gives.
///
/// The number goes only where it is that number and a mark ends it, so
/// `1.5 times the load` and `2 queues are enough` keep theirs.
fn unnumbered(title: &str, path: &str) -> String {
    let stripped = || {
        let (prefix, value) = number(path)?;
        let letters = title.bytes().take_while(u8::is_ascii_alphabetic).count();
        let (word, rest) = title.split_at(letters);
        let named = word.is_empty()
            || word.eq_ignore_ascii_case("adr")
            || prefix.is_some_and(|prefix| word.eq_ignore_ascii_case(prefix));
        if !named {
            return None;
        }
        let rest = rest.trim_start_matches([' ', '-', '_', '#']);
        let digits = rest.bytes().take_while(u8::is_ascii_digit).count();
        if rest[..digits].parse() != Ok(value) {
            return None;
        }
        let after = &rest[digits..];
        let mark = after.trim_start();
        let text = mark.strip_prefix([':', '.', ')', '-', '\u{2013}', '\u{2014}'])?;
        let spaced = text.starts_with(' ');
        let dash = !mark.starts_with([':', '.', ')']);
        (spaced || (dash && after.starts_with(' ')))
            .then(|| text.trim().to_string())
            .filter(|text| !text.is_empty())
    };
    stripped().unwrap_or_else(|| title.to_string())
}

/// The words of a line, in lower case, split at every character that is not a
/// letter. A run of digits is kept, because a state such as `phase-2` holds one.
fn words(text: &str) -> Vec<String> {
    let mut words: Vec<String> = Vec::new();
    let mut last = None;
    for c in text.chars() {
        let kind = c.is_alphanumeric().then_some(c.is_numeric());
        match words.last_mut().filter(|_| kind == last) {
            Some(word) if kind.is_some() => word.extend(c.to_lowercase()),
            _ if kind.is_some() => words.push(c.to_lowercase().collect()),
            _ => {}
        }
        last = kind;
    }
    words
}

/// The states a kind permits, and which of them a word names.
struct States<'a> {
    permitted: Vec<&'a str>,
    initial: Option<&'a str>,
    live: Option<&'a str>,
}

impl<'a> States<'a> {
    fn of(sources: &Sources<'a>, kind: &str, facet: &str) -> States<'a> {
        let regime = sources.shape.lifecycle_of(kind);
        let mut permitted = sources
            .shape
            .admitted_values(kind, facet)
            .unwrap_or_default();
        if let Some(regime) = regime {
            permitted.retain(|state| regime.states().contains(state));
        }
        let roles = StateFacet::of(sources.shape);
        let mut live = permitted
            .iter()
            .filter(|state| roles.standing(state) == Standing::Live);
        let live = match (live.next(), live.next()) {
            (Some(one), None) => Some(*one),
            _ => None,
        };
        States {
            initial: regime
                .map(|regime| regime.initial.as_str())
                .filter(|initial| permitted.contains(initial)),
            live,
            permitted,
        }
    }

    /// The state that the first words name. The longest one is the state, so
    /// `accepted-late` is not `accepted` where the kind permits both.
    fn named(&self, said: &[String]) -> Option<&'a str> {
        let own = self.permitted.iter().map(|state| (words(state), *state));
        let own = own.filter(|(name, _)| !name.is_empty() && said.starts_with(name));
        let own = own.max_by_key(|(name, _)| name.len());
        match (own, said.first()?.as_str()) {
            (Some((_, state)), _) => Some(state),
            (None, "accepted" | "approved") => self.live,
            (None, "proposed") => self.initial,
            _ => None,
        }
    }

    /// Whether a line is struck, names a state other than `held`, or says that
    /// the record ended where `held` does not.
    fn against(&self, line: &Line, held: &str, ended: bool) -> bool {
        let said = words(&line.text);
        line.struck
            || (0..said.len()).any(|at| {
                let named = self.named(&said[at..]);
                named.is_some_and(|state| state != held)
                    || (!ended && ENDED.contains(&said[at].as_str()))
            })
    }

    /// The one state that the status of the file names, or why there is none.
    /// A history of states and a sentence about one read alike from here, so
    /// any other state in the region leaves the value out.
    fn stated(&self, status: &Status) -> Result<&'a str, String> {
        let Some(first) = status.named.first() else {
            return Err("the file has no status line".to_string());
        };
        let quoted = |reason: &str, lines: Vec<&Line>| {
            let lines = lines.iter().take(3);
            let lines = lines.map(|line| format!("`{}`", shown(&shortened(&line.text))));
            Err(format!(
                "{reason}: {}",
                lines.collect::<Vec<_>>().join(", ")
            ))
        };
        let named: Vec<&Line> = status.named.iter().collect();
        if named.iter().any(|line| line.struck) {
            return quoted("a part of the status is struck through", named);
        }
        let said = words(&first.text);
        let ended = said
            .first()
            .is_some_and(|word| ENDED.contains(&word.as_str()));
        let state = self.named(&said).filter(|state| {
            let same = |line: &&Line| self.named(&words(&line.text)) == Some(*state);
            named.iter().all(same) && !named.iter().any(|line| self.against(line, state, ended))
        });
        let Some(state) = state else {
            return quoted("the status names no one state that the kind permits", named);
        };
        let mut near: Vec<&Line> = status.near.iter().collect();
        near.retain(|line| self.against(line, state, ended));
        if near.is_empty() {
            return Ok(state);
        }
        if near.iter().any(|line| line.struck) {
            near.retain(|line| line.struck);
            return quoted("a part of the text near the status is struck through", near);
        }
        quoted(
            "the text near the status names another state or a replacement",
            near,
        )
    }
}

/// Compose the header of one file, or say why it gets none.
fn header(
    sources: &Sources<'_>,
    path: &str,
    shelf: &Shelf,
    kind: &str,
    id: Option<Result<String, String>>,
    source: &str,
) -> Result<Header, String> {
    let shape = sources.shape;
    let (mark, content) = match source.strip_prefix('\u{feff}') {
        Some(rest) => ("\u{feff}", rest),
        None => ("", source),
    };
    // A `---` after a blank line, a `--- ` with a space and a TOML `+++` are
    // headers to the tool that wrote them. A second header above one hides it.
    let opening = content.lines().find(|line| !line.trim().is_empty());
    if let Some(fence @ ("---" | "+++")) = opening.map(str::trim) {
        return Err(format!(
            "it opens with a `{fence}` line that this engine does not read as front matter"
        ));
    }
    let document = headwater_doc::parse_prose(source)
        .map_err(|_| "its text does not parse as Markdown with a header".to_string())?;
    let facts = facts(source, &document.body);

    // What the folder and the corpus root give, which the header does not state.
    let given = sources.shelves.supplied_at(shelf, path);
    let supplied = |facet: &str| given.iter().any(|(name, _)| name == facet);
    let required: Vec<String> = shape
        .required_facets(kind)
        .into_iter()
        .filter(|facet| !supplied(facet))
        .collect();
    let role = |name: &str| shape.facet_in_role(name).map(|facet| facet.name.as_str());
    let owed = |facet: &&str| required.iter().any(|name| name == facet);

    let mut values: Vec<Value> = Vec::new();
    let mut why: BTreeMap<String, String> = BTreeMap::new();
    let mut left: Vec<(String, String)> = Vec::new();
    match id {
        Some(Ok(id)) => values.push(Value {
            key: "id".to_string(),
            yaml: scalar(&id),
            plain: id,
            source: FROM_NAME,
        }),
        Some(Err(reason)) => left.push(("id".to_string(), reason)),
        None => {}
    }

    // Prose from the file, refused where a control character would reach a
    // terminal or a YAML reader through it.
    let mut prose = |key: &str, text: Option<(String, &'static str)>, absent: &str| match text {
        None => {
            why.insert(key.to_string(), absent.to_string());
        }
        Some((text, _)) if text.chars().any(char::is_control) => {
            why.insert(
                key.to_string(),
                "its text holds a control character".to_string(),
            );
        }
        Some((text, source)) => values.push(Value {
            key: key.to_string(),
            yaml: quoted(&text),
            plain: text,
            source,
        }),
    };
    let name = role("name").filter(|facet| {
        let forbidden =
            |step: &&headwater_check::shape::Kind| step.forbid.iter().any(|f| f == facet);
        !supplied(facet) && !shape.ancestry(kind).iter().any(forbidden)
    });
    if let Some(facet) = name {
        let title = facts
            .title
            .as_deref()
            .map(|title| (unnumbered(title, path), FROM_HEADING));
        prose(facet, title, "the file has no level-1 heading with text");
    }
    if let Some(facet) = role("scent").filter(owed) {
        prose(
            facet,
            facts.summary,
            "no `Summary` or `Abstract` heading has a paragraph under it",
        );
    }

    let mut state = None;
    if let Some(facet) = role("state").filter(owed) {
        match States::of(sources, kind, facet).stated(&facts.status) {
            Ok(named) => {
                state = Some(named);
                values.push(Value {
                    key: facet.to_string(),
                    yaml: scalar(named),
                    plain: named.to_string(),
                    source: FROM_STATUS,
                });
            }
            Err(reason) => {
                why.insert(facet.to_string(), reason);
            }
        }
    }
    if let Some(facet) = role("state_entered").filter(owed) {
        let terminal = |state: &str| StateFacet::of(shape).standing(state) == Standing::Terminal;
        let agree = facts.dates.windows(2).all(|pair| pair[0] == pair[1]);
        let date = facts.dates.first();
        let reason = match (date, state) {
            (None, _) => "the file has no `Date:` line",
            (_, None) => "no state is proposed, so the date has nothing to date",
            (_, Some(state)) if terminal(state) => {
                "the record ended, and its `Date:` line is usually the date of the first decision"
            }
            _ if !agree => "the file has two `Date:` lines that disagree",
            (Some(date), _) if Date::parse(date).is_none() => {
                "the `Date:` line is not one `YYYY-MM-DD` date"
            }
            (Some(date), _) => {
                values.push(Value {
                    key: facet.to_string(),
                    yaml: date.clone(),
                    plain: date.clone(),
                    source: FROM_DATE,
                });
                ""
            }
        };
        if !reason.is_empty() {
            why.insert(facet.to_string(), reason.to_string());
        }
    }
    if values.is_empty() {
        return Err("it shows none of the values that a header takes from a file".to_string());
    }
    // `id`, the name, the state and its date, then the summary.
    let order = [
        role("name"),
        role("state"),
        role("state_entered"),
        role("scent"),
    ];
    values.sort_by_key(|value| {
        order
            .iter()
            .position(|key| *key == Some(value.key.as_str()))
    });

    // What the kind still owes, at the values this header states and those that
    // the place of the file gives.
    let value_of = |facet: &str| {
        let stated = values.iter().find(|value| value.key == facet);
        let placed = given.iter().find(|(name, _)| name == facet);
        stated
            .map(|value| value.plain.as_str())
            .or(placed.map(|(_, value)| value.as_str()))
    };
    for facet in &required {
        let applies = shape
            .requirement_condition(kind, facet)
            .is_none_or(|condition| condition_holds_by(condition, value_of));
        if applies && value_of(facet).is_none() {
            let reason = why
                .remove(facet)
                .unwrap_or_else(|| "no line of a file states it".to_string());
            left.push((facet.clone(), reason));
        }
    }
    for member in shape.required_provenance(kind) {
        left.push((
            format!("provenance.{member}"),
            "only a person can state it".to_string(),
        ));
    }

    let mut block = String::from("---\n");
    for value in &values {
        block.push_str(&format!(
            "{}: {} # proposed, {}\n",
            value.key, value.yaml, value.source
        ));
    }
    block.push_str("provenance:\n  warrant: asserted\n---\n");
    let ends = match content.split_inclusive('\n').next() {
        Some(line) if line.ends_with("\r\n") => "\r\n",
        _ => "\n",
    };
    let text = format!("{mark}{}{ends}{content}", block.replace('\n', ends));
    let named = facts.status.named.iter();
    let replaced = named
        .flat_map(|line| words(&line.text))
        .any(|word| REPLACED.contains(&word.as_str()));
    let header = Header {
        path: path.to_string(),
        kind: kind.to_string(),
        values,
        left,
        replaced,
        block,
        text,
    };
    match reads_back(&header, ends, content) {
        true => Ok(header),
        false => Err("the header composed for it did not read back as written".to_string()),
    }
}

/// Whether the composed file parses to exactly the proposed values over
/// exactly the bytes the file held.
fn reads_back(header: &Header, ends: &str, content: &str) -> bool {
    let Ok(document) = headwater_doc::parse(&header.text) else {
        return false;
    };
    document.facets.len() == header.values.len() + 1
        && header.values.iter().all(|value| {
            document
                .facets
                .get(&value.key)
                .and_then(|node| node.value.as_scalar())
                .is_some_and(|scalar| scalar.text == value.plain)
        })
        && document
            .body_source()
            .is_some_and(|(body, _)| body.strip_prefix(ends) == Some(content))
}

/// At most 80 characters of a line, for a report.
fn shortened(line: &str) -> String {
    match line.char_indices().nth(80) {
        Some((at, _)) => format!("{}...", &line[..at]),
        None => line.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_number_of_a_file_name_is_one_number_at_its_start() {
        for (path, expected) in [
            ("docs/0001-use-git.md", Some((None, 1))),
            ("docs/12_hosts.md", Some((None, 12))),
            ("0007.md", Some((None, 7))),
            ("0007--x.md", Some((None, 7))),
            ("adr-010-queues.md", Some((Some("adr"), 10))),
            ("ADR010-queues.md", Some((Some("ADR"), 10))),
            ("rfc_3_x.md", Some((Some("rfc"), 3))),
            ("0001-2fa-login.md", Some((None, 1))),
            ("0001-\u{e9}t\u{e9}.md", Some((None, 1))),
            ("2024-03-04-x.md", None),
            ("1.2-release.md", None),
            ("2fa.md", None),
            ("python-3-support.md", None),
            ("README.md", None),
            ("\u{e9}-1-x.md", None),
            ("99999999999999999999-x.md", None),
        ] {
            assert_eq!(number(path), expected, "{path}");
        }
    }

    #[test]
    fn a_title_loses_the_number_its_file_name_gives_and_no_other() {
        for (path, title, expected) in [
            ("0002-x.md", "ADR 002: Keep it", "Keep it"),
            ("0002-x.md", "2. Keep it", "Keep it"),
            ("0002-x.md", "0002 - Keep it", "Keep it"),
            ("0002-x.md", "ADR-2 \u{2014} Keep it", "Keep it"),
            ("rfc-2-x.md", "RFC 2) Keep it", "Keep it"),
            ("0002-x.md", "Phase 2: Keep it", "Phase 2: Keep it"),
            ("0002-x.md", "3. Keep it", "3. Keep it"),
            ("0002-x.md", "2 queues are enough", "2 queues are enough"),
            ("0002-x.md", "2.5 times the load", "2.5 times the load"),
            ("0002-x.md", "2-factor login", "2-factor login"),
            ("0002-x.md", "2.", "2."),
            ("0002-x.md", "2 \u{2013}Keep it", "Keep it"),
            ("0002-x.md", "2 :keep: it", "2 :keep: it"),
            ("x.md", "1. Keep it", "1. Keep it"),
        ] {
            assert_eq!(unnumbered(title, path), expected, "{path} {title}");
        }
    }

    #[test]
    fn a_state_of_more_than_one_word_is_named_whole() {
        let states = States {
            permitted: vec![
                "accepted",
                "accepted-late",
                "In-Review",
                "phase-1",
                "phase-2",
                "--",
            ],
            initial: Some("In-Review"),
            live: Some("accepted"),
        };
        for (text, expected) in [
            ("Accepted in March", Some("accepted")),
            ("Accepted-late", Some("accepted-late")),
            ("approved", Some("accepted")),
            ("in review", Some("In-Review")),
            ("**PROPOSED**", Some("In-Review")),
            ("Phase 2", Some("phase-2")),
            ("phase1", Some("phase-1")),
            ("phase-12", None),
            ("phase", None),
            ("review", None),
            ("\u{2014}", None),
        ] {
            assert_eq!(states.named(&words(text)), expected, "{text}");
        }
    }

    #[test]
    fn a_header_reads_back_only_as_the_values_over_the_bytes_the_file_held() {
        let block = "---\ntitle: \"A\"\nprovenance:\n  warrant: asserted\n---\n";
        let written = |text: String| Header {
            path: "a.md".to_string(),
            kind: "decision".to_string(),
            values: vec![Value {
                key: "title".to_string(),
                plain: "A".to_string(),
                yaml: "\"A\"".to_string(),
                source: "the heading",
            }],
            left: Vec::new(),
            replaced: false,
            block: block.to_string(),
            text,
        };
        for (text, expected) in [
            (format!("{block}\n# A\n"), true),
            // Another value, one key more, other bytes below, and no block.
            (format!("{}\n# A\n", block.replace("\"A\"", "\"B\"")), false),
            (
                format!("{}\n# A\n", block.replace("title", "id: X\ntitle")),
                false,
            ),
            (format!("{block}\n# B\n"), false),
            ("# A\n".to_string(), false),
        ] {
            assert_eq!(
                reads_back(&written(text.clone()), "\n", "# A\n"),
                expected,
                "{text}"
            );
        }
    }
}
