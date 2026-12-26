// SPDX-License-Identifier: Apache-2.0
//! What one Markdown file says about a replacement: that it replaces another
//! file, or that another file replaced it (#2778).
//!
//! The words and the fields are the closed lists of
//! `docs/interfaces/headwater-survey.md`, and each doubt is silence. Prose is a
//! statement only when a line opens with the wording, or with this document as
//! the subject of it, and the other file follows at once. The same words
//! anywhere in a line were wrong in most cases over 30 repositories.

use headwater_doc::body::{Body, Ownership};
use headwater_doc::split::Split;
use headwater_doc::Link;
use headwater_yaml::{load_with, Mapping, Options, Value};

/// How many lines after the front matter can hold a statement.
const LINES: usize = 40;

/// Which of the two files the statement makes the new one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    /// This file replaces the other.
    Replaces,
    /// The other replaced this file.
    ReplacedBy,
}

/// How a statement names the other file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Other {
    /// The tracked path a link leads to.
    Path(String),
    /// The number of a decision record.
    Number(u64),
    /// The value of a front matter field: a path, an `id` or a number.
    Field(String),
}

/// What a page keeps of its text.
#[derive(Debug, Default)]
pub struct Said {
    pub id: Option<String>,
    /// The first heading and the `title` field.
    pub titles: Vec<String>,
    pub statements: Vec<(Way, Other)>,
}

/// The wordings, as the words that [`words`] gives.
const WORDINGS: [(&[&str], Way); 6] = [
    (&["supersedes"], Way::Replaces),
    (&["replaces"], Way::Replaces),
    (&["obsoletes"], Way::Replaces),
    (&["superseded", "by"], Way::ReplacedBy),
    (&["replaced", "by"], Way::ReplacedBy),
    (&["obsoleted", "by"], Way::ReplacedBy),
];

/// What a document calls itself, and what it calls the other.
const NOUNS: [&str; 10] = [
    "adr",
    "record",
    "decision",
    "document",
    "page",
    "design",
    "proposal",
    "rfc",
    "spec",
    "specification",
];

/// The words that can stand between the subject and the wording. Every other
/// word there, "no longer" and "explains what" included, is a doubt.
const BEFORE: [&str; 15] = [
    "is",
    "was",
    "has",
    "been",
    "now",
    "also",
    "already",
    "since",
    "in",
    "part",
    "partly",
    "partially",
    "fully",
    "completely",
    "entirely",
];

/// The words that can stand between the wording and the link, with [`NOUNS`].
const AFTER: [&str; 7] = [
    ":", "the", "previous", "earlier", "older", "old", "original",
];

/// The words that say a file was replaced. `replaced` says it unless
/// [`ACTIVE`] has the word before it.
const STATES: [&str; 5] = [
    "superseded",
    "superceded",
    "obsolete",
    "obsoleted",
    "replaced",
];

/// What follows one of [`STATES`] in a joined name, as in `supersededBy` and
/// `replacedOn`. A name such as `replacedName` says nothing.
const JOINED: [&str; 6] = ["by", "with", "on", "at", "in", "date"];

/// The phrases that say a file was replaced, in [`folded`] text.
const WAS_REPLACED: [&str; 6] = [
    "replaced by",
    "replaced with",
    "replacement is",
    "succeeded by",
    "deprecated in favor of",
    "deprecated in favour of",
];

/// The subjects that make `replaced` a statement about another thing.
const ACTIVE: [&str; 5] = ["it", "this", "i", "we", "they"];

/// Read the page. `leads_to` gives the tracked path a link stands on, and
/// `record` says whether a number can name another record.
pub fn read(
    source: &str,
    split: Option<&Split>,
    body: &Body,
    record: bool,
    leads_to: impl Fn(&Link) -> Option<String>,
) -> Said {
    let mut said = Said::default();
    said.titles
        .extend(body.headings().next().map(|h| h.title()));
    if let Some(map) = split.and_then(front_matter) {
        said.id = map.get("id").and_then(|v| text_of(&v.value));
        said.titles
            .extend(map.get("title").and_then(|v| text_of(&v.value)));
        fields(&map, &mut said.statements);
        if let Some(Value::Map(relations)) = map.get("relations").map(|v| &v.value) {
            fields(relations, &mut said.statements);
        }
        for value in map.get("status").into_iter().flat_map(|v| texts(&v.value)) {
            said.statements.extend(status(&value));
        }
    }
    let mut start = split.map_or(0, |split| split.body_offset);
    let mut before = "";
    for line in source[start..].split_inclusive('\n').take(LINES) {
        let here = Line {
            text: line,
            start,
            before,
            body,
        };
        here.read(record, &leads_to, &mut said.statements);
        start += line.len();
        before = line;
    }
    said
}

/// One line of the body.
struct Line<'a> {
    text: &'a str,
    start: usize,
    before: &'a str,
    body: &'a Body,
}

impl Line<'_> {
    fn read(
        &self,
        record: bool,
        leads_to: &impl Fn(&Link) -> Option<String>,
        out: &mut Vec<(Way, Other)>,
    ) {
        let end = self.start + self.text.len();
        let links: Vec<&Link> = self
            .body
            .links
            .iter()
            .filter(|link| (self.start..end).contains(&link.span.start.offset))
            .collect();
        let first = links.first().map_or(end, |link| link.span.start.offset);
        let Some((way, rest)) = opening(&words(&self.text[..first - self.start])) else {
            return;
        };
        if self.is_about_another() {
            return;
        }
        let Some(first) = links.first() else {
            if record && !self.is_not_prose() {
                out.extend(number(&rest).map(|n| (way, Other::Number(n))));
            }
            return;
        };
        if first.quoted || !rest.iter().all(|word| is_after(word)) {
            return;
        }
        // The text after each link, up to the next link or the end of the line.
        let after = |at: usize| {
            let from = (links[at].span.end.offset - self.start).min(self.text.len());
            let to = links
                .get(at + 1)
                .map_or(self.text.len(), |next| next.span.start.offset - self.start);
            self.text.get(from..to).unwrap_or("")
        };
        // "Replaces [a tool](x.md) with a script" and "[A](a.md)'s first part"
        // do not say that this file replaces that one.
        let tail = after(0).trim_start_matches(['*', '_']);
        if way == Way::Replaces
            && [" with ", "'s", "\u{2019}s"]
                .iter()
                .any(|t| tail.starts_with(t))
        {
            return;
        }
        // A list of links is read whole only when nothing follows it.
        let listed = (0..links.len())
            .find(|at| {
                !words(after(*at))
                    .iter()
                    .all(|word| matches!(word.as_str(), "," | "and" | "&"))
            })
            .unwrap_or(links.len() - 1);
        let whole = !after(listed).contains(char::is_alphanumeric);
        for link in &links[..if whole { listed + 1 } else { 1 }] {
            if !link.image {
                out.extend(leads_to(link).map(|path| (way, Other::Path(path))));
            }
        }
    }

    /// Whether the line belongs to a sentence, an item or a section that
    /// something else opened, so that its subject can be another file.
    fn is_about_another(&self) -> bool {
        let indented = self.text.starts_with("  ") || self.text.starts_with('\t');
        let continues = !self.before.trim().is_empty()
            && self
                .text
                .trim_start_matches(['*', '_', ' '])
                .starts_with(|c: char| c.is_lowercase())
            && !self.text.starts_with("* ");
        let section = self
            .body
            .headings()
            .take_while(|heading| heading.span.start.offset < self.start)
            .last();
        let linked = section.is_some_and(|heading| {
            self.body.links.iter().any(|link| {
                !link.image
                    && (heading.span.start.offset..heading.span.end.offset)
                        .contains(&link.span.start.offset)
            })
        });
        indented || continues || linked
    }

    /// Whether the line opens in code, in raw HTML or in a block quote.
    fn is_not_prose(&self) -> bool {
        self.body.blocks.iter().any(|block| {
            let holds = |span: &headwater_yaml::Span| {
                (span.start.offset..span.end.offset).contains(&self.start)
            };
            (block.quote_depth > 0 && holds(&block.span))
                || block
                    .runs
                    .iter()
                    .any(|run| run.ownership == Ownership::Code && holds(&run.span))
        })
    }
}

/// The words of a line in lower case, with a colon and a comma as words of
/// their own and with no list, heading, table or emphasis mark. The mark of an
/// issue, as in `#2`, stays, because it numbers no record.
fn words(text: &str) -> Vec<String> {
    text.trim_start_matches('#')
        .to_lowercase()
        .replace(['*', '_', '|', '~', '+', '-'], " ")
        .replace(':', " : ")
        .replace(", ", " , ")
        .split_whitespace()
        .map(str::to_string)
        .collect()
}

/// The direction a line states, and the words after the wording.
fn opening(words: &[String]) -> Option<(Way, Vec<String>)> {
    let mut rest = words;
    let skip = |rest: &mut &[String], known: &dyn Fn(&str) -> bool| {
        while rest.first().is_some_and(|word| known(word)) {
            *rest = &rest[1..];
        }
    };
    if let [first, tail @ ..] = rest {
        let digits = first.trim_end_matches(['.', ')']);
        if digits.len() < first.len() && digits.bytes().all(|b| b.is_ascii_digit()) {
            rest = tail;
        }
    }
    if rest.first().is_some_and(|word| word == "status") {
        rest = &rest[1..];
        skip(&mut rest, &|word| word == ":");
    }
    match rest.first().map(String::as_str) {
        Some("this") => {
            rest = &rest[1..];
            skip(&mut rest, &|word| NOUNS.contains(&word));
        }
        Some("it") => rest = &rest[1..],
        _ => {}
    }
    skip(&mut rest, &|word| BEFORE.contains(&word));
    WORDINGS.iter().find_map(|(wording, way)| {
        let found = rest.len() >= wording.len() && rest.iter().zip(*wording).all(|(a, b)| a == b);
        found.then(|| (*way, rest[wording.len()..].to_vec()))
    })
}

fn is_after(word: &str) -> bool {
    AFTER.contains(&word) || NOUNS.contains(&word)
}

/// The number of a record, where the words are that number and at most the
/// identifier or the noun in front of it.
fn number(words: &[String]) -> Option<u64> {
    let at = words
        .iter()
        .position(|word| word.starts_with(|c: char| c.is_ascii_digit()))?;
    let front = &words[..at];
    let noun = |word: &String| {
        AFTER.contains(&word.as_str()) || ["adr", "record", "decision"].contains(&word.as_str())
    };
    // `HW-ADR-0004` and `HW-DR-0004`, and not `UTF-8` or `RFC 2`.
    let identifier = matches!(front, [_, last] if last == "adr" || last == "dr");
    if !front.iter().all(noun) && !identifier {
        return None;
    }
    let digits = words[at].trim_end_matches(['.', ';', ')']);
    let tail = words[at + 1..]
        .iter()
        .any(|w| w.contains(char::is_alphanumeric));
    let plain = digits.len() <= 8 && digits.bytes().all(|b| b.is_ascii_digit());
    (plain && !tail).then(|| digits.parse().ok()).flatten()
}

/// The number that a field value names.
pub fn number_in(value: &str) -> Option<u64> {
    number(&words(value))
}

/// The front matter, where it loads as a mapping.
fn front_matter(split: &Split) -> Option<Mapping> {
    let options = Options::front_matter(split.front_matter_origin);
    match load_with(split.front_matter, options).ok()?.value {
        Value::Map(map) => Some(map),
        _ => None,
    }
}

/// A key as `superseded_by`, whichever of `-`, `_` and case it is written in.
fn key(written: &str) -> String {
    written.to_lowercase().replace('-', "_")
}

fn fields(map: &Mapping, out: &mut Vec<(Way, Other)>) {
    for entry in map.entries() {
        let key = key(&entry.key.value);
        let Some((_, way)) = WORDINGS.iter().find(|(words, _)| words.join("_") == key) else {
            continue;
        };
        out.extend(
            texts(&entry.value.value)
                .into_iter()
                .map(|text| (*way, Other::Field(target(&text)))),
        );
    }
}

/// `superseded by <x>` in the `status` field, the form of MADR. Only a wording
/// of two words matches, so `supersedes <x>` there is no statement.
fn status(value: &str) -> Option<(Way, Other)> {
    let mut parts = value.trim().splitn(3, char::is_whitespace);
    let opening = [parts.next()?.to_lowercase(), parts.next()?.to_lowercase()];
    let (_, way) = WORDINGS.iter().find(|(words, _)| *words == opening)?;
    Some((*way, Other::Field(target(parts.next()?))))
}

/// The value of a field, or the destination of the link it holds.
fn target(value: &str) -> String {
    let link = value
        .split_once("](")
        .and_then(|(_, rest)| rest.split_once(')'))
        .map(|(destination, _)| destination);
    link.unwrap_or(value).trim().to_string()
}

/// The text of a scalar that is not empty and not null.
fn text_of(value: &Value) -> Option<String> {
    let scalar = value.as_scalar()?;
    let text = scalar.text.trim();
    let null = scalar.is_plain() && matches!(text, "~" | "null" | "Null" | "NULL");
    (!text.is_empty() && !null).then(|| text.to_string())
}

/// Every value of a scalar or a list.
fn texts(value: &Value) -> Vec<String> {
    match value {
        Value::Seq(items) => items.iter().filter_map(|i| text_of(&i.value)).collect(),
        value => text_of(value).into_iter().collect(),
    }
}

/// `text` in lower case, with one space for each run of other characters and
/// one at each end, so that a phrase in spaces is found as whole words.
pub fn folded(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push(' ');
    for c in text.chars().flat_map(char::to_lowercase) {
        match c.is_alphanumeric() {
            true => out.push(c),
            false if !out.ends_with(' ') => out.push(' '),
            false => {}
        }
    }
    if !out.ends_with(' ') {
        out.push(' ');
    }
    out
}

/// Whether a word in lower case is one of [`STATES`], or a joined name that
/// ends in one or that holds one with one of [`JOINED`] after it.
fn is_state(word: &str) -> bool {
    word.contains("succeededby")
        || STATES.iter().any(|state| {
            word.ends_with(state)
                || JOINED
                    .iter()
                    .any(|next| word.contains(&format!("{state}{next}")))
        })
}

/// Whether the file says in any words that it was replaced. A field left blank
/// says nothing, and front matter that does not load is read as text.
pub fn was_replaced(source: &str) -> bool {
    let says = |text: &str| {
        // A subject counts only in the same run of words, so a mark, a line
        // end or a cell bar before `replaced` makes the word a statement.
        let lower = text.to_lowercase();
        let alone = lower
            .split(|c: char| !c.is_alphanumeric() && c != ' ')
            .any(|run| {
                let mut before = "";
                run.split_whitespace().any(|word| {
                    let active = word == "replaced" && ACTIVE.contains(&before);
                    before = word;
                    !active && is_state(word)
                })
            });
        let text = folded(text);
        alone
            || WAS_REPLACED
                .iter()
                .any(|phrase| text.contains(&format!(" {phrase} ")))
    };
    fn filled(map: &Mapping, says: &dyn Fn(&str) -> bool) -> bool {
        map.iter().any(|entry| {
            let values = |value: &Value| match value {
                Value::Map(inner) => filled(inner, says),
                value => texts(value)
                    .iter()
                    .any(|text| says(&format!("{}: {text}", entry.key.value))),
            };
            match &entry.value.value {
                Value::Seq(items) => items.iter().any(|item| values(&item.value)),
                value => values(value),
            }
        })
    }
    match headwater_doc::split::split(source) {
        Ok(split) => match front_matter(&split) {
            Some(map) => filled(&map, &says) || says(split.body),
            None => says(source),
        },
        Err(_) => says(source),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn opens(line: &str) -> Option<Way> {
        opening(&words(line)).map(|(way, _)| way)
    }

    #[test]
    fn a_line_opens_with_the_wording_or_with_this_document_as_its_subject() {
        for line in [
            "Supersedes ",
            "## Replaces: ",
            "- **Status:** supersedes ",
            "1. Obsoletes ",
            "| Supersedes | ",
            "This design document also replaces ",
            "It in part supersedes ",
        ] {
            assert_eq!(opens(line), Some(Way::Replaces), "{line}");
        }
        for line in [
            "Superseded by ",
            "This ADR has been replaced by ",
            "*Obsoleted by* ",
        ] {
            assert_eq!(opens(line), Some(Way::ReplacedBy), "{line}");
        }
        for line in [
            "This will be replaced by ",
            "The ADR supersedes ",
            "It never replaces ",
            "Superseded ",
            "2024 replaces ",
        ] {
            assert_eq!(opens(line), None, "{line}");
        }
    }

    #[test]
    fn each_word_of_the_contract_is_read() {
        let nouns = "ADR record decision document page design proposal RFC spec specification";
        let before = "is was has been now also already since in part partly partially fully \
                      completely entirely";
        for noun in nouns.split_whitespace() {
            assert_eq!(
                opens(&format!("This {noun} replaces ")),
                Some(Way::Replaces),
                "{noun}"
            );
            assert!(is_after(&noun.to_lowercase()), "{noun}");
        }
        for word in before.split_whitespace() {
            assert_eq!(
                opens(&format!("It {word} replaces ")),
                Some(Way::Replaces),
                "{word}"
            );
        }
        for word in ": the previous earlier older old original".split_whitespace() {
            assert!(is_after(word), "{word}");
        }
        for phrase in [
            "Superseded",
            "superceded",
            "obsolete",
            "obsoleted",
            "replaced by",
            "replaced with",
            "is replaced",
            "was replaced",
            "has been replaced",
            "replacement is",
            "succeeded by",
            "deprecated in favor of",
            "deprecated in favour of",
        ] {
            assert!(
                was_replaced(&format!("# A\n\nIt {phrase} x.\n")),
                "{phrase}"
            );
        }
        for other in [
            "supersedes",
            "obsoletes",
            "deprecated",
            "replaced",
            "in favor of",
        ] {
            assert!(!was_replaced(&format!("# A\n\nIt {other} x.\n")), "{other}");
        }
        for subject in ["It", "This", "I", "We", "They"] {
            let active = format!("# A\n\n{subject} replaced x.\n");
            assert!(!was_replaced(&active), "{subject}");
        }
        assert!(was_replaced("# A\n\nADR 2 replaced x.\n"));
        for state in [
            "Superseded",
            "Superceded",
            "Obsolete",
            "Obsoleted",
            "Replaced",
        ] {
            assert!(is_state(&format!("is{state}").to_lowercase()), "{state}");
            for next in ["By", "With", "On", "At", "In", "Date", "ByAdr"] {
                let name = format!("{state}{next}");
                assert!(is_state(&name.to_lowercase()), "{name}");
            }
        }
        assert!(is_state("succeededby"));
        for name in [
            "replacedname",
            "succeeded",
            "supersedes",
            "obsoletes",
            "replaces",
        ] {
            assert!(!is_state(name), "{name}");
        }
    }

    #[test]
    fn a_number_stands_alone_after_an_identifier() {
        for (text, expected) in [
            ("0003", Some(3)),
            ("ADR-0003.", Some(3)),
            ("the decision 3", Some(3)),
            ("HW-DR-0003", Some(3)),
            ("20201016", Some(20201016)),
            ("202010161", None),
            ("UTF-8", None),
            ("RFC 3", None),
            ("3.5", None),
            ("3 services", None),
            ("none", None),
        ] {
            assert_eq!(number_in(text), expected, "{text}");
        }
    }
}
