// SPDX-License-Identifier: Apache-2.0
//! The decision records `headwater survey` counts, and the one claim it makes
//! about them: a record says another record replaced it, and the replacement
//! does not mention it (#2395).
//!
//! Every doubt ends in silence. A record is counted only by its name, a
//! replacement only where the words "superseded by" in the first 40 lines lead
//! to one record by a link or by a number unique in its directory, and the
//! claim is a literal fact about two files: the replacement holds neither the
//! old record's file name stem nor its number.

use super::links::{joined, parent};
use std::collections::HashMap;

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

/// What the survey found among the records.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Records {
    pub seen: usize,
    /// Each `(record, replacement)` pair.
    pub replaced: Vec<(String, String)>,
    /// The pairs whose replacement mentions neither the stem nor the number.
    pub unmentioned: Vec<(String, String)>,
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

/// Read the records among `pages`, each `(path, source)`.
pub fn read(pages: &[(&str, &str)]) -> Records {
    let records: Vec<(&str, &str, &str)> = pages
        .iter()
        .filter_map(|(path, source)| Some((*path, *source, number(path)?)))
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
    let mut out = Records {
        seen: records.len(),
        ..Records::default()
    };
    for (path, source, number) in &records {
        let Some(by) = replacement(path, source, &source_of, &by_number) else {
            continue;
        };
        out.replaced.push((path.to_string(), by.to_string()));
        let stem = {
            let name = path.rsplit('/').next().unwrap_or(path);
            name.rsplit_once('.').map_or(name, |(stem, _)| stem)
        };
        let text = source_of[by];
        if !text.contains(stem) && !text.contains(number) {
            out.unmentioned.push((path.to_string(), by.to_string()));
        }
    }
    out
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
        let pages = [
            ("adr/0001-a.md", "# A\n\nSuperseded by [two](0002-b.md)\n"),
            ("adr/0002-b.md", "# B\n\nReplaces nothing it names.\n"),
            ("adr/0003-c.md", "# C\n\nStatus: superseded by 4\n"),
            ("adr/0004-d.md", "# D\n\nThis replaces 0003-c.\n"),
            ("adr/0005-e.md", "# E\n\nSuperseded by the team.\n"),
        ];
        let records = read(&pages);
        assert_eq!(records.seen, 5);
        assert_eq!(
            records.replaced,
            vec![
                ("adr/0001-a.md".to_string(), "adr/0002-b.md".to_string()),
                ("adr/0003-c.md".to_string(), "adr/0004-d.md".to_string()),
            ]
        );
        assert_eq!(
            records.unmentioned,
            vec![("adr/0001-a.md".to_string(), "adr/0002-b.md".to_string())]
        );
    }
}
