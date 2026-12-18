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
    anchors_under(body, AnchorRule::Both)
}

/// The rule a site gives a heading its anchor by, which `corpus.sites`
/// declares as `anchors:` (HW-DR-0179).
///
/// HW-DR-0167 fixed the three states. [`AnchorRule::Both`] is the absent key
/// and the reading of every document under no site: the GitHub anchor and
/// each explicit id beside it, because the engine does not know which of the
/// two renderers publishes the tree. A declared rule reads one renderer.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum AnchorRule {
    /// The GitHub anchor of every heading, and each explicit id after the
    /// list (HW-DR-0167).
    #[default]
    Both,
    /// `anchors: github`. The GitHub anchor alone: a heading's explicit id is
    /// text, as GitHub renders it.
    Github,
    /// `anchors: vitepress`. The VitePress anchor ([`vitepress_slug`]), and a
    /// heading that ends in `{#id}` answers to `id` alone.
    Vitepress,
}

impl AnchorRule {
    /// The rule a written `anchors:` value names, and nothing for a value no
    /// rule has.
    pub fn named(value: &str) -> Option<AnchorRule> {
        match value {
            "github" => Some(AnchorRule::Github),
            "vitepress" => Some(AnchorRule::Vitepress),
            _ => None,
        }
    }

    /// The value as `corpus.sites` writes it, and `both` for the absent key.
    pub fn name(self) -> &'static str {
        match self {
            AnchorRule::Both => "both",
            AnchorRule::Github => "github",
            AnchorRule::Vitepress => "vitepress",
        }
    }
}

/// Every anchor a renderer gives this document under `rule`, in heading order.
/// [`anchors`] is this function under [`AnchorRule::Both`], and its comment
/// states the repeat rule all three share.
///
/// Under [`AnchorRule::Vitepress`] the repeat rule is markdown-it-anchor
/// 9.2.0's, which gives the same answers: a repeated slug takes `-1`, `-2`
/// and so on, stepping past each anchor already issued. A heading that ends in
/// `{#id}` takes `id` in its own place in heading order, so `## A {#x}` and
/// then `## X` give `x` and `x-1`. That differs from [`AnchorRule::Both`],
/// where an id is added after the list and uses up no number. Only the brace
/// form counts, because markdown-it-attrs reads `{#id}`, and VitePress reads
/// `{/* #id */}` as text and `<!-- #id -->` as a comment. Two headings with
/// one id fail a VitePress build, so the second is not given a suffix here.
pub fn anchors_under(body: &crate::Body, rule: AnchorRule) -> Vec<String> {
    let mut anchors: Vec<String> = Vec::new();
    let mut issued: HashSet<String> = HashSet::new();
    let mut repeats: HashMap<String, usize> = HashMap::new();
    for heading in body.headings() {
        if rule == AnchorRule::Vitepress {
            if let Some(explicit) = heading.explicit_id().filter(|explicit| explicit.brace) {
                issued.insert(explicit.id.clone());
                anchors.push(explicit.id);
                continue;
            }
        }
        let slug = match rule {
            AnchorRule::Vitepress => vitepress_slug(&heading.anchor_text()),
            AnchorRule::Both | AnchorRule::Github => slug_untrimmed(&heading.anchor_text()),
        };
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
    if rule != AnchorRule::Both {
        return anchors;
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

/// The anchor VitePress 1.6 gives a heading: `@mdit-vue/shared` 2.1.3
/// `slugify`, which VitePress hands to markdown-it-anchor (HW-DR-0179).
///
/// The steps, in its order: a compatibility decomposition (NFKD); each
/// combining mark of U+0300 to U+036F removed, so `café` gives `cafe`; each
/// control character of U+0000 to U+001F removed; each run of white space and
/// of the punctuation `` ~`!@#$%^&*()-_+=[]{}|\;:"'“”‘’<>,.?/ `` made one
/// hyphen; hyphens trimmed at both ends; an `_` put before a leading ASCII
/// digit; and lower case last. So `build.lib` gives `build-lib`, and
/// `2.0 Release` gives `_2-0-release`.
///
/// White space is JavaScript's `\s`, written out, because it holds U+FEFF and
/// `char::is_whitespace` does not.
pub fn vitepress_slug(text: &str) -> String {
    use unicode_normalization::UnicodeNormalization;
    let mut out = String::new();
    let mut separator = false;
    for c in text.nfkd() {
        if ('\u{0300}'..='\u{036F}').contains(&c) || ('\u{0000}'..='\u{001F}').contains(&c) {
            continue;
        }
        if is_vitepress_separator(c) {
            separator = true;
            continue;
        }
        if separator && !out.is_empty() {
            out.push('-');
        }
        separator = false;
        out.push(c);
    }
    if out.starts_with(|c: char| c.is_ascii_digit()) {
        out.insert(0, '_');
    }
    out.to_lowercase()
}

/// A character that `@mdit-vue/shared`'s `rSpecial` replaces: JavaScript's
/// `\s`, and its list of punctuation.
fn is_vitepress_separator(c: char) -> bool {
    matches!(
        c,
        '\t' | '\n' | '\u{000B}' | '\u{000C}' | '\r' | ' ' | '\u{00A0}' | '\u{1680}' | '\u{2000}'
            ..='\u{200A}'
                | '\u{2028}'
                | '\u{2029}'
                | '\u{202F}'
                | '\u{205F}'
                | '\u{3000}'
                | '\u{FEFF}'
    ) || "~`!@#$%^&*()-_+=[]{}|\\;:\"'\u{201C}\u{201D}\u{2018}\u{2019}<>,.?/".contains(c)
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

    /// The VitePress anchor of a heading, each case run through the published
    /// `@mdit-vue/shared` 2.1.3 `slugify` on Node 22 on 2026-12-14, then the
    /// rows of its own `slugify.spec.ts` (MIT).
    #[test]
    fn the_vitepress_slug_is_the_published_function() {
        for (text, expected) in [
            ("build.lib", "build-lib"),
            ("build.rollupOptions", "build-rollupoptions"),
            ("Q4 — Relation storage", "q4-—-relation-storage"),
            ("index.html and Project Root", "index-html-and-project-root"),
            ("2.0 Release", "_2-0-release"),
            ("café", "cafe"),
            // Each end of the two ranges the function strips.
            ("a\u{0300}b", "ab"),
            ("a\u{036F}b", "ab"),
            ("a\u{0000}b", "ab"),
            ("a\u{001F}b", "ab"),
            ("snake_case name", "snake-case-name"),
            (
                "Array Format (`Array<{ find: string | RegExp }>`)",
                "array-format-array-find-string-regexp",
            ),
            ("C++", "c"),
            ("x…y", "x-y"),
            ("???", ""),
            ("input ", "input"),
            ("a\u{FEFF}b", "a-b"),
            ("a\u{0001}b", "ab"),
            ("--a--b--", "a-b"),
            // `slugify.spec.ts`.
            ("Привет", "привет"),
            ("Лед üäöß", "лед-uaoß"),
            ("hangul 가", "hangul-\u{1100}\u{1161}"),
            ("ع", "ع"),
            ("ǆℍΩ", "dzhω"),
            ("ｶi⁹", "カi9"),
            ("㌀", "\u{30A2}\u{30CF}\u{309A}\u{30FC}\u{30C8}"),
            ("¼", "_1⁄4"),
            ("ǆℍΩｶi⁹¼", "dzhωカi91⁄4"),
            ("Iлｔèｒｎåｔïｏｎɑｌíƶａｔï߀ԉ", "iлternationɑliƶati߀ԉ"),
            (
                "Båｃòл íｐѕùｍ ðｏɭ߀ｒ ѕïｔ ａϻèｔ âùþê ａԉᏧ߀üïｌɭê ƃëéｆ ｃｕｌρá ｆïｌèｔ ϻｉǥｎòｎ ｃｕρｉᏧａｔａｔ ｕｔ êлｉｍ ｔòлɢùê.",
                "bacoл-ipѕum-ðoɭ߀r-ѕit-aϻet-auþe-aԉꮷ߀uilɭe-ƃeef-culρa-filet-ϻiǥnon-cuρiꮷatat-ut-eлim-toлɢue",
            ),
            ("ᴎᴑᴅᴇȷʂ", "ᴎᴑᴅᴇȷʂ"),
            ("hambúrguer", "hamburguer"),
            ("hŒllœ", "hœllœ"),
            ("Fußball", "fußball"),
            ("ABCDEFGHIJKLMNOPQRSTUVWXYZé", "abcdefghijklmnopqrstuvwxyze"),
            ("1a", "_1a"),
            ("123456", "_123456"),
        ] {
            assert_eq!(vitepress_slug(text), expected, "the anchor of `{text}`");
        }
    }

    fn under(source: &str, rule: AnchorRule) -> Vec<String> {
        anchors_under(&crate::body::scan(source, source, 0), rule)
    }

    /// The three states of `anchors` (HW-DR-0167, HW-DR-0179). Absent reads
    /// the GitHub anchor and adds each explicit id after the list. `github`
    /// reads the GitHub anchor alone. `vitepress` gives a `{#id}` heading its
    /// id alone, in its place in heading order, and reads the two comment
    /// forms as no id.
    #[test]
    fn an_explicit_id_is_read_by_each_anchor_rule_as_its_renderer_reads_it() {
        let source = "## A {#x}\n\n## X\n\n## build.lib\n\n## Same\n\n## Same\n";
        assert_eq!(
            under(source, AnchorRule::Both),
            ["a-x", "x", "buildlib", "same", "same-1"]
        );
        assert_eq!(
            under(source, AnchorRule::Both),
            anchors(&crate::body::scan(source, source, 0))
        );
        assert_eq!(
            under(source, AnchorRule::Github),
            ["a-x", "x", "buildlib", "same", "same-1"]
        );
        assert_eq!(
            under(source, AnchorRule::Vitepress),
            ["x", "x-1", "build-lib", "same", "same-1"]
        );
        // An id that only the explicit form gives is the difference between
        // absent and `github`.
        let setup = "## Setup {#install}\n";
        assert_eq!(under(setup, AnchorRule::Both), ["setup-install", "install"]);
        assert_eq!(under(setup, AnchorRule::Github), ["setup-install"]);
        assert_eq!(under(setup, AnchorRule::Vitepress), ["install"]);
        // VitePress reads neither comment form as an id.
        assert_eq!(
            under("## Setup {/* #install */}\n", AnchorRule::Vitepress),
            ["setup-install"]
        );
        assert_eq!(
            under("## Setup <!-- #install -->\n", AnchorRule::Vitepress),
            ["setup"]
        );
        // Inline HTML drops out of the text the slug reads, as
        // markdown-it-anchor's `getTokensText` keeps text and code alone.
        assert_eq!(
            under("## input <NonInheritBadge />\n", AnchorRule::Vitepress),
            ["input"]
        );
        // A repeated id is not made unique: VitePress refuses to build it.
        assert_eq!(
            under("## A {#x}\n\n## B {#x}\n", AnchorRule::Vitepress),
            ["x", "x"]
        );
    }

    #[test]
    fn an_anchor_rule_is_named_by_its_value() {
        assert_eq!(AnchorRule::named("github"), Some(AnchorRule::Github));
        assert_eq!(AnchorRule::named("vitepress"), Some(AnchorRule::Vitepress));
        assert_eq!(AnchorRule::named("both"), None);
        assert_eq!(AnchorRule::named("GitHub"), None);
        assert_eq!(AnchorRule::default(), AnchorRule::Both);
    }
}
