// SPDX-License-Identifier: Apache-2.0
//! The decision records `headwater survey` counts, and the replacements that
//! only one of two files records (#2395, #2778).
//!
//! Every doubt ends in silence. A record is counted only by its name. Any page
//! states a replacement in the forms that `statements` reads, and a record also
//! where the words "superseded by" in its first 40 lines lead to one record by
//! a link or by a number unique in its directory. Each claim is a literal fact
//! about two files: the new one does not hold the name of the old one, or the
//! old one holds no words that say it was replaced.

use super::links::{joined, parent};
use super::statements::{self, Other, Said, Way};
use std::collections::{BTreeSet, HashMap};

/// The directories whose numbered files are records.
const DIRECTORIES: [&str; 9] = [
    "adr",
    "adrs",
    "decisions",
    "decision-records",
    "architecture-decisions",
    "architecture-decision-record",
    "architecture-decision-records",
    "architectural-decisions",
    "decision-log",
];

/// What the survey found among the records, and the replacements that only one
/// of two files records.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Records {
    pub seen: usize,
    /// Each `(record, replacement)` pair that the replaced record states.
    pub replaced: Vec<(String, String)>,
    /// Every one-sided pair, between records and between any other files.
    pub one_sided: Vec<OneSided>,
}

impl Records {
    /// How many records say that another record replaced them.
    pub fn replaced_records(&self) -> usize {
        let old: BTreeSet<&str> = self.replaced.iter().map(|(old, _)| old.as_str()).collect();
        old.len()
    }
}

/// A replacement that one of its two files records and the other does not.
#[derive(Debug, PartialEq, Eq)]
pub struct OneSided {
    pub old: String,
    pub new: String,
    /// The file that records it.
    pub said_by: Way,
    /// Whether both files are decision records.
    pub records: bool,
}

/// A page, as this module reads it.
pub struct Page<'a> {
    pub path: &'a str,
    /// The text, for a decision record.
    pub source: Option<&'a str>,
    pub said: &'a Said,
}

/// The number of a record, as written, where `path` names one.
pub fn number(path: &str) -> Option<&str> {
    let name = path.rsplit('/').next().unwrap_or(path);
    let stem = name.rsplit_once('.').map_or(name, |(stem, _)| stem);
    // By characters: a name such as `æøå` has no boundary at its third byte.
    if let Some((head, rest)) = stem.split_at_checked(3) {
        let rest = match head.eq_ignore_ascii_case("adr") {
            true => rest.trim_start_matches(['-', '_', ' ']),
            false => "",
        };
        let digits = leading_digits(rest);
        if !digits.is_empty() {
            return Some(digits);
        }
    }
    let digits = leading_digits(stem);
    let dir = parent(path)
        .rsplit('/')
        .next()
        .unwrap_or("")
        .to_ascii_lowercase();
    ((2..=8).contains(&digits.len()) && DIRECTORIES.contains(&dir.as_str())).then_some(digits)
}

fn leading_digits(text: &str) -> &str {
    let end = text
        .find(|c: char| !c.is_ascii_digit())
        .unwrap_or(text.len());
    &text[..end]
}

/// Read the replacements among `pages`. `ids` holds every `id` of the
/// repository with the pages that carry it, and `text` reads one page again.
pub fn read(
    pages: &[Page],
    ids: &HashMap<&str, Vec<&str>>,
    text: &dyn Fn(&str) -> Option<String>,
) -> Records {
    let page_of: HashMap<&str, &Page> = pages.iter().map(|page| (page.path, page)).collect();
    let records: Vec<(&str, &str, &str)> = pages
        .iter()
        .filter_map(|page| Some((page.path, page.source?, number(page.path)?)))
        .collect();
    let mut by_number: HashMap<(&str, u64), Vec<&str>> = HashMap::new();
    for (path, _, number) in &records {
        if let Ok(value) = number.parse::<u64>() {
            by_number
                .entry((parent(path), value))
                .or_default()
                .push(path);
        }
    }
    let source_of: HashMap<&str, &str> = records.iter().map(|(p, s, _)| (*p, *s)).collect();
    let numbered = |from: &str, value: u64| {
        let from = source_of.contains_key(from).then(|| parent(from))?;
        match by_number.get(&(from, value))?.as_slice() {
            [only] => Some(*only),
            _ => None,
        }
    };
    let field = |from: &str, value: &str| {
        let path = value.split('#').next().filter(|path| !path.is_empty());
        let page = |at: Option<String>| Some(page_of.get(at?.as_str())?.path);
        let at = path
            .and_then(|path| page(joined(parent(from), path)).or_else(|| page(joined("", path))));
        match (at, ids.get(value).map(Vec::as_slice)) {
            (Some(at), _) => Some(at),
            (None, Some([only])) => Some(*only),
            (None, Some(_)) => None,
            (None, None) => numbered(from, statements::number_in(value)?),
        }
    };

    // Each pair as `(old, new)`, by the file that states it.
    let mut old_says: BTreeSet<(&str, &str)> = BTreeSet::new();
    let mut new_says: BTreeSet<(&str, &str)> = BTreeSet::new();
    for page in pages {
        if let Some(source) = source_of.get(page.path) {
            let by = replacement(page.path, source, &source_of, &by_number);
            old_says.extend(by.map(|by| (page.path, by)));
        }
        for (way, other) in &page.said.statements {
            let other = match other {
                Other::Path(path) => Some(path.as_str()),
                Other::Number(value) => numbered(page.path, *value),
                Other::Field(value) => field(page.path, value),
            };
            // A page that was not read, or is a template, answers for nothing.
            let Some(other) = other.and_then(|other| page_of.get(other)) else {
                continue;
            };
            if other.path == page.path {
                continue;
            }
            match way {
                Way::Replaces => new_says.insert((other.path, page.path)),
                Way::ReplacedBy => old_says.insert((page.path, other.path)),
            };
        }
    }

    let both = |old: &str, new: &str| source_of.contains_key(old) && source_of.contains_key(new);
    let again = |path: &str| match source_of.get(path) {
        Some(source) => Some(source.to_string()),
        None => text(path),
    };
    let mut out = Records {
        seen: records.len(),
        ..Records::default()
    };
    for (old, new) in &old_says {
        let records = both(old, new);
        if records {
            out.replaced.push((old.to_string(), new.to_string()));
        }
        if new_says.contains(&(*old, *new)) {
            continue;
        }
        if again(new).is_some_and(|text| !mentions(&text, page_of[old], records)) {
            out.one_sided.push(OneSided {
                old: old.to_string(),
                new: new.to_string(),
                said_by: Way::ReplacedBy,
                records,
            });
        }
    }
    // An old file that states the pair holds one of the words the test reads.
    for (old, new) in &new_says {
        if again(old).is_some_and(|text| !statements::was_replaced(&text)) {
            out.one_sided.push(OneSided {
                old: old.to_string(),
                new: new.to_string(),
                said_by: Way::Replaces,
                records: both(old, new),
            });
        }
    }
    out.one_sided
        .sort_by(|a, b| (&a.old, &a.new).cmp(&(&b.old, &b.new)));
    out
}

/// Whether `text` holds the name of the old file: its `id`, and for a record
/// the file name stem or the number, or for another file the stem or a title.
fn mentions(text: &str, old: &Page, records: bool) -> bool {
    let name = old.path.rsplit('/').next().unwrap_or(old.path);
    let stem = name.rsplit_once('.').map_or(name, |(stem, _)| stem);
    let id = old.said.id.as_deref();
    if records {
        let number = number(old.path);
        return [Some(stem), number, id]
            .into_iter()
            .flatten()
            .any(|name| text.contains(name));
    }
    let text = statements::folded(text);
    let titles = old.said.titles.iter().map(String::as_str);
    titles.chain([stem]).chain(id).any(|name| {
        let name = statements::folded(name);
        name != " " && text.contains(&name)
    })
}

/// The record that `path` says replaced it, where the words lead to one.
fn replacement<'a>(
    path: &str,
    source: &str,
    source_of: &HashMap<&'a str, &str>,
    by_number: &HashMap<(&str, u64), Vec<&'a str>>,
) -> Option<&'a str> {
    let line = source
        .lines()
        .take(40)
        .find(|line| line.to_ascii_lowercase().contains("superseded by"))?;
    let at = line.to_ascii_lowercase().find("superseded by")? + "superseded by".len();
    let rest = &line[at..];
    let found = if let Some(open) = rest.find("](") {
        let target = &rest[open + 2..];
        let target = &target[..target.find(')')?];
        let target = target.split(['#', '?']).next().unwrap_or("");
        let at = joined(parent(path), target)?;
        source_of.get_key_value(at.as_str()).map(|(key, _)| *key)
    } else {
        let start = rest.find(|c: char| c.is_ascii_digit())?;
        let value = leading_digits(&rest[start..]).parse::<u64>().ok()?;
        match by_number.get(&(parent(path), value)).map(Vec::as_slice) {
            Some([only]) => Some(*only),
            _ => None,
        }
    };
    found.filter(|by| *by != path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_record_is_known_by_its_name() {
        assert_eq!(number("docs/adr/0004-use-x.md"), Some("0004"));
        assert_eq!(number("docs/ADR014-name.md"), Some("014"));
        assert_eq!(number("docs/adr-007.md"), Some("007"));
        assert_eq!(number("docs/notes/0004-use-x.md"), None);
        assert_eq!(number("docs/adr/1-x.md"), None);
        assert_eq!(number("docs/adr/README.md"), None);
    }

    #[test]
    fn a_replacement_is_named_by_a_link_or_a_unique_number() {
        let sources = [
            ("adr/0001-a.md", "# A\n\nSuperseded by [two](0002-b.md)\n"),
            ("adr/0002-b.md", "# B\n\nReplaces nothing it names.\n"),
            ("adr/0003-c.md", "# C\n\nStatus: superseded by 4\n"),
            ("adr/0004-d.md", "# D\n\nThis replaces 0003-c.\n"),
            ("adr/0005-e.md", "# E\n\nSuperseded by the team.\n"),
        ];
        // The loose form alone: no page carries a statement.
        let said = Said::default();
        let pages = sources.map(|(path, source)| Page {
            path,
            source: Some(source),
            said: &said,
        });
        let records = read(&pages, &HashMap::new(), &|_| None);
        assert_eq!(records.seen, 5);
        assert_eq!(
            records.replaced,
            vec![
                ("adr/0001-a.md".to_string(), "adr/0002-b.md".to_string()),
                ("adr/0003-c.md".to_string(), "adr/0004-d.md".to_string()),
            ]
        );
        assert_eq!(
            records.one_sided,
            vec![OneSided {
                old: "adr/0001-a.md".to_string(),
                new: "adr/0002-b.md".to_string(),
                said_by: Way::ReplacedBy,
                records: true,
            }]
        );
    }
}
