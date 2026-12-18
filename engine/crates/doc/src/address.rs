// SPDX-License-Identifier: Apache-2.0
//! How a link destination reads, with no file opened.
//!
//! One reader of link destinations for every verb that judges a link: whether
//! a destination leaves the repository, where its path ends and its fragment
//! begins, what its percent escapes spell, and which anchors a page's headings
//! give. The link graph binds with it and `link.fragment.unresolved` compares
//! with it, and a verb that reads links in a repository with no setup calls
//! the same functions, so two verbs never disagree on what a link says
//! (#2395). Nothing here touches a disk: what stands at a path is the caller's
//! question.

use crate::LinkForm;
use std::collections::{HashMap, HashSet};

/// Whether a link leaves the repository, read off how it was written as well
/// as what it says.
///
/// An address in angle brackets reaches the parser with no `mailto:`, so no
/// scheme says it is mail and [`is_external`] alone reads `<a@b.c>` as a file.
/// Its form says so instead (#2395).
pub fn leaves(destination: &str, form: LinkForm) -> bool {
    form == LinkForm::Email || is_external(destination)
}

/// A destination with every `%XX` escape turned back into the byte it spells,
/// or nothing where the destination carries no escape and nothing where the
/// bytes are not text.
///
/// Written here rather than taken off a registry. This is the one place in the
/// engine that reads an escape, the rule is two hexadecimal digits, and a
/// dependency added for it reaches every corpus that vendors this engine.
pub fn percent_decoded(destination: &str) -> Option<String> {
    if !destination.contains('%') {
        return None;
    }
    let raw = destination.as_bytes();
    let mut bytes = Vec::with_capacity(raw.len());
    let mut at = 0;
    while at < raw.len() {
        match (raw[at], raw.get(at + 1), raw.get(at + 2)) {
            (b'%', Some(high), Some(low)) => match (digit(*high), digit(*low)) {
                (Some(high), Some(low)) => {
                    bytes.push((high << 4) | low);
                    at += 3;
                }
                // A `%` that two hexadecimal digits do not follow is a literal
                // one, which is what a filesystem calls it too.
                _ => {
                    bytes.push(b'%');
                    at += 1;
                }
            },
            _ => {
                bytes.push(raw[at]);
                at += 1;
            }
        }
    }
    // Bytes that are not text name no file this engine can open, and a
    // destination that decoded to itself is one reading rather than two.
    let decoded = String::from_utf8(bytes).ok()?;
    match decoded == destination {
        true => None,
        false => Some(decoded),
    }
}

/// One hexadecimal digit, in either case.
fn digit(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

/// Split a destination into its path, its query string and its fragment.
///
/// The order is the one every reader uses: the path first, then `?query`, then
/// `#fragment`. A `#` before a `?` therefore makes the `?` part of the
/// fragment rather than the start of a query, which is why the fragment comes
/// off first and the query is looked for in what is left.
pub fn split_fragment(destination: &str) -> (&str, Option<String>) {
    let (before, fragment) = match destination.split_once('#') {
        Some((before, fragment)) => (before, Some(fragment.to_string())),
        None => (destination, None),
    };
    let path = match before.split_once('?') {
        Some((path, _query)) => path,
        None => before,
    };
    (path, fragment)
}

/// Whether the destination leaves the repository.
///
/// A scheme is what decides it, rather than a list of known schemes: `mailto:`,
/// `https:` and a scheme nobody has invented yet all mean the same thing here,
/// which is that no file on this disk is the target.
pub fn is_external(destination: &str) -> bool {
    if destination.starts_with("//") {
        return true;
    }
    let Some((scheme, _)) = destination.split_once(':') else {
        return false;
    };
    !scheme.is_empty()
        && scheme
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '+' || c == '-' || c == '.')
        && scheme.starts_with(|c: char| c.is_ascii_alphabetic())
}

/// Every anchor a renderer gives this document, in heading order.
///
/// A repeated heading takes a numeric suffix, first occurrence bare. Two
/// `## Consequences` headings therefore give `consequences` and
/// `consequences-1`, and a link to the second resolves.
///
/// # Two rules, and either one alone gets a document of this corpus wrong
///
/// The suffix counts how many anchors this **exact** slug has already been the
/// base of. A longer heading whose slug merely begins with a shorter one is
/// not a repeat of it, so `## Edit sites, as spec 2 stands` standing above two
/// `## Edit sites` leaves them `edit-sites` and `edit-sites-1`.
/// `docs/evaluations/schema-format-walkthrough.md` is that document.
///
/// Then a candidate an earlier heading already took is stepped past, and the
/// counter resumes from where the search stopped. So `## One`, `## One` and
/// `## One-1` give `one`, `one-1` and `one-1-1`, and a fourth `## One` gives
/// `one-2` rather than colliding with the third heading.
///
/// That second half is what makes this function injective: two headings that
/// differ never receive one anchor, because an anchor is issued once. Counting
/// a prefix as a repeat was not injective, and the witness is short —
/// `## One-1` above two `## One` gave the first two headings the anchor
/// `one-1` each.
///
/// Both halves are settled against GitHub's own renderer rather than against a
/// second implementation of the rule, by posting headings to its `/markdown`
/// endpoint and reading the `user-content-` identifiers it returns. The tests
/// of `link.fragment.unresolved` in the check crate carry the cases that
/// endpoint answered.
///
/// # The text it slugs
///
/// GitHub slugs a heading without its inline HTML, and keeps the spaces the
/// HTML leaves, so this function slugs `Block::anchor_text` with no trim:
/// `## Links <!-- optional -->` gives `links-`, as GitHub does (#2443). The
/// parser has already removed the white space at each end of a heading, so a
/// heading with no HTML gives what `slug` gives.
pub fn anchors(body: &crate::Body) -> Vec<String> {
    let mut anchors: Vec<String> = Vec::new();
    let mut issued: HashSet<String> = HashSet::new();
    let mut repeats: HashMap<String, usize> = HashMap::new();
    for heading in body.headings() {
        let slug = slug_untrimmed(&heading.anchor_text());
        let mut n = repeats.get(&slug).copied().unwrap_or(0);
        let anchor = loop {
            let candidate = if n == 0 {
                slug.clone()
            } else {
                format!("{slug}-{n}")
            };
            n += 1;
            if !issued.contains(&candidate) {
                break candidate;
            }
        };
        repeats.insert(slug, n);
        issued.insert(anchor.clone());
        anchors.push(anchor);
    }
    // An explicit id is added beside the list, after it, and never enters
    // `issued` or `repeats`. Docusaurus takes the id as written and makes a
    // repeated one unique by nothing, and an id uses up no number of the
    // default anchors, so `## One {#two}` and then `## Two` still give `two`
    // (HW-DR-0167).
    for heading in body.headings() {
        if let Some(explicit) = heading.explicit_id() {
            if !anchors.contains(&explicit.id) {
                anchors.push(explicit.id);
            }
        }
    }
    anchors
}

/// The anchor a renderer derives from a heading.
///
/// Lower case; every character that is not a letter, a digit, a space or a
/// hyphen removed; then each space becomes a hyphen. An em dash therefore
/// leaves the two spaces around it, and `Q5 — Voice checking depth` resolves as
/// `q5--voice-checking-depth`, which is what this corpus writes.
///
/// It trims its input first. `anchors` does not trim, and removes inline HTML
/// before it slugs, because GitHub does both (#2443).
pub fn slug(text: &str) -> String {
    slug_untrimmed(text.trim())
}

/// `slug` without the trim, for a text whose ends GitHub keeps.
fn slug_untrimmed(text: &str) -> String {
    text.to_lowercase()
        .chars()
        .filter(|c| c.is_alphanumeric() || *c == ' ' || *c == '-' || *c == '_')
        .map(|c| if c == ' ' { '-' } else { c })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_fragment_is_split_off_and_kept() {
        assert_eq!(
            split_fragment("09-decisions.md#q4--relation-storage"),
            ("09-decisions.md", Some("q4--relation-storage".to_string()))
        );
        assert_eq!(split_fragment("#scope"), ("", Some("scope".to_string())));
    }

    /// A query string is not part of the path, and the order decides which of
    /// `?` and `#` opens what.
    #[test]
    fn a_query_string_comes_off_the_path_in_reading_order() {
        assert_eq!(
            split_fragment("09-decisions.md?v=2"),
            ("09-decisions.md", None)
        );
        assert_eq!(
            split_fragment("09-decisions.md?v=2#q4"),
            ("09-decisions.md", Some("q4".to_string()))
        );
        // A `#` before a `?` makes the `?` part of the fragment, because the
        // fragment is last and runs to the end of the destination.
        assert_eq!(
            split_fragment("09-decisions.md#q4?v=2"),
            ("09-decisions.md", Some("q4?v=2".to_string()))
        );
        // A destination that is a query string and nothing else names this
        // document, which is what an empty path already means.
        assert_eq!(split_fragment("?v=2"), ("", None));
    }

    /// The escape is read back, and a destination that writes none is one
    /// reading rather than two.
    #[test]
    fn an_escape_is_read_back_into_the_byte_it_spells() {
        assert_eq!(
            percent_decoded("Design%20Notes.md"),
            Some("Design Notes.md".to_string())
        );
        assert_eq!(percent_decoded("a%2Fb.md"), Some("a/b.md".to_string()));
        // Either case of hexadecimal, and a character outside ASCII written as
        // the bytes of its encoding.
        assert_eq!(
            percent_decoded("caf%C3%A9.md"),
            Some("caf\u{e9}.md".to_string())
        );
        assert_eq!(percent_decoded("plain.md"), None);
        // A `%` that two hexadecimal digits do not follow is a literal one, so
        // these two destinations are one reading each.
        assert_eq!(percent_decoded("100%25.md"), Some("100%.md".to_string()));
        assert_eq!(percent_decoded("50%off.md"), None);
        assert_eq!(percent_decoded("ends-with-%"), None);
        // Bytes that are not text name no file this engine can open.
        assert_eq!(percent_decoded("%FF%FE.md"), None);
    }

    #[test]
    fn a_scheme_is_what_makes_a_destination_external() {
        assert!(is_external("https://w3id.org/headwater/"));
        assert!(is_external("mailto:security@example.com"));
        assert!(is_external("//example.com/x"));
        assert!(!is_external("09-decisions.md"));
        assert!(!is_external("../evaluations/relation-storage.md"));
        // A Windows drive letter is one character, and a one-letter scheme is
        // legal, so this is the case where the rule is a judgment call. A path
        // is the reading that a corpus of Markdown wants.
        assert!(!is_external("./c:/x"));
    }

    /// The form decides where no scheme does. A mail address in angle brackets
    /// leaves, and the same text in an inline link is a path.
    #[test]
    fn an_email_in_angle_brackets_leaves_the_repository() {
        assert!(leaves("a@b.c", LinkForm::Email));
        assert!(!leaves("a@b.c", LinkForm::Inline));
        assert!(leaves("https://example.com", LinkForm::Autolink));
        assert!(!leaves("docs/a.md", LinkForm::Inline));
    }
}
