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
use headwater_doc::{Block, BlockKind, Body, Run};
use headwater_meta::identifier::{Needs, Template};
use std::collections::BTreeMap;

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
/// One of them beside `Accepted` means that the first word is history.
const ENDED: [&str; 12] = [
    "superseded",
    "superceded",
    "replaced",
    "deprecated",
    "rejected",
    "withdrawn",
    "abandoned",
    "retired",
    "obsolete",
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
    /// Whether the status line says that another record replaced this one.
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
#[derive(Debug, Default, PartialEq, Eq)]
struct Facts {
    title: Option<String>,
    /// Each status line, with the later lines of its section.
    statuses: Vec<(String, Vec<String>)>,
    dates: Vec<String>,
    summary: Option<(String, &'static str)>,
}

/// The part of the page a block sits in.
enum Section {
    /// Above the first section, where a record writes its status and date.
    Head,
    /// Under a `Status` heading, and whether it has given its line.
    Status(bool),
    Summary,
    Abstract,
    Other,
}

fn facts(source: &str, body: &Body) -> Facts {
    let mut facts = Facts::default();
    let mut section = Section::Head;
    for block in body.authored() {
        match block.kind {
            BlockKind::Heading(level) => {
                let text = collapsed(&block.title());
                if level == 1 && facts.title.is_none() && !text.is_empty() {
                    facts.title = Some(text);
                    continue;
                }
                let status = keyed(&text, "status").map(str::to_string);
                section = match text.to_lowercase().as_str() {
                    "status" => Section::Status(false),
                    "summary" => Section::Summary,
                    "abstract" => Section::Abstract,
                    _ => match status {
                        Some(value) if value.is_empty() => Section::Status(false),
                        Some(mut value) => {
                            if block.runs.iter().any(|run| struck(source, run)) {
                                value.push_str(STRUCK);
                            }
                            facts.statuses.push((value, Vec::new()));
                            Section::Status(true)
                        }
                        None => Section::Other,
                    },
                };
            }
            BlockKind::Paragraph | BlockKind::Item => match &mut section {
                Section::Head => {
                    for line in lines(source, block) {
                        if let Some(value) = keyed(&line, "status").filter(|v| !v.is_empty()) {
                            facts.statuses.push((value.to_string(), Vec::new()));
                        } else if let Some(value) = keyed(&line, "date") {
                            facts.dates.push(value.to_string());
                        }
                    }
                }
                Section::Status(given) => {
                    for line in lines(source, block) {
                        if let Some(value) = keyed(&line, "date") {
                            facts.dates.push(value.to_string());
                            continue;
                        }
                        let value = keyed(&line, "status").unwrap_or(&line).to_string();
                        match (value.is_empty(), *given, facts.statuses.last_mut()) {
                            (true, ..) => {}
                            (false, true, Some((_, later))) => later.push(value),
                            (false, ..) => {
                                facts.statuses.push((value, Vec::new()));
                                *given = true;
                            }
                        }
                    }
                }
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
                Section::Other => {}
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

/// What a line holds where the page strikes text through, because the parse
/// drops the mark and struck text no longer states anything.
const STRUCK: &str = "~~";

/// Whether a strikethrough opens just before a run or closes just after it.
fn struck(source: &str, run: &Run) -> bool {
    let marks = ['*', '_', '[', '`'];
    let before = source.get(..run.span.start.offset).unwrap_or_default();
    let after = source.get(run.span.end.offset..).unwrap_or_default();
    before.trim_end_matches(marks).ends_with('~')
        || after.trim_start_matches(marks).starts_with('~')
}

/// The lines of a block as a reader sees them, one for each line of the
/// source. [`Block::text`] joins them, and `Status:` over `Date:` with no
/// blank line between is one paragraph.
fn lines(source: &str, block: &Block) -> Vec<String> {
    let mut lines = vec![String::new()];
    for run in block.runs.iter().filter(|run| !run.is_inline_html()) {
        let written = source.get(run.span.start.offset..run.span.end.offset);
        match run.text == " " && written.is_some_and(|text| text.contains(['\n', '\r'])) {
            true => lines.push(String::new()),
            false => {
                if let Some(line) = lines.last_mut() {
                    if struck(source, run) {
                        line.push_str(STRUCK);
                    }
                    line.push_str(&run.text);
                }
            }
        }
    }
    lines.iter().map(|line| collapsed(line)).collect()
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

/// The words of a status line, in lower case. A hyphen joins, so
/// `accepted-with-changes` is one word and not `accepted`.
fn words(text: &str) -> Vec<String> {
    text.split(|c: char| !c.is_alphanumeric() && c != '-' && c != '_')
        .map(|word| word.trim_matches(['-', '_']).to_lowercase())
        .filter(|word| !word.is_empty())
        .collect()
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

    fn named(&self, word: &str) -> Option<&'a str> {
        let own = self
            .permitted
            .iter()
            .find(|state| state.to_lowercase() == word);
        match (own, word) {
            (Some(state), _) => Some(state),
            (None, "accepted" | "approved") => self.live,
            (None, "proposed") => self.initial,
            _ => None,
        }
    }

    /// The one state every status line of the file names, or `None`.
    fn stated(&self, statuses: &[(String, Vec<String>)]) -> Option<&'a str> {
        let mut agreed = None;
        for (first, later) in statuses {
            let named = words(first);
            let state = self.named(named.first()?)?;
            let ended = ENDED.contains(&named[0].as_str());
            // Any other state in the section leaves the value out. A history
            // of states and a sentence about one read alike from here.
            let against = |word: &String| {
                self.named(word).is_some_and(|other| other != state)
                    || (!ended && ENDED.contains(&word.as_str()))
            };
            let struck = std::iter::once(first)
                .chain(later)
                .any(|l| l.contains(STRUCK));
            let other = named[1..].iter().any(against)
                || later.iter().any(|line| words(line).iter().any(against));
            if struck || other || agreed.is_some_and(|held| held != state) {
                return None;
            }
            agreed = Some(state);
        }
        agreed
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

    let bound = shelf.pattern.bound();
    let supplied = |facet: &str| bound.iter().any(|(_, name)| *name == facet);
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
        state = States::of(sources, kind, facet).stated(&facts.statuses);
        match (state, facts.statuses.first()) {
            (Some(state), _) => values.push(Value {
                key: facet.to_string(),
                yaml: scalar(state),
                plain: state.to_string(),
                source: FROM_STATUS,
            }),
            (None, None) => {
                why.insert(facet.to_string(), "the file has no status line".to_string());
            }
            (None, Some(_)) => {
                let lines = facts
                    .statuses
                    .iter()
                    .flat_map(|(first, later)| std::iter::once(first).chain(later))
                    .take(3)
                    .map(|line| format!("`{}`", shown(&shortened(line))))
                    .collect::<Vec<_>>()
                    .join(", ");
                why.insert(
                    facet.to_string(),
                    format!("the status names no one state that the kind permits: {lines}"),
                );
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

    // What the kind still owes, at the values this header states.
    let value_of = |facet: &str| {
        values
            .iter()
            .find(|value| value.key == facet)
            .map(|value| value.plain.as_str())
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
    let replaced = facts.statuses.iter().any(|(first, later)| {
        std::iter::once(first)
            .chain(later)
            .flat_map(|line| words(line))
            .any(|word| REPLACED.contains(&word.as_str()))
    });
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
