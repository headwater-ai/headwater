// SPDX-License-Identifier: Apache-2.0
//! The corpus roots a consumer declaration lists.
//!
//! A repository is one corpus with one lock, and its declaration names one or
//! more directories that the census walks (#2105, the owner's ruling "one
//! corpus, many roots"). `corpus.root: <dir>` is the one-member spelling and
//! `corpus.roots: [<dir>, ...]` is the list. `corpus.roots: {<id>: <dir>, ...}`
//! gives each root an identifier too (HW-DR-0207, #2842). This reads each form
//! and refuses roots that the census cannot walk as one corpus.
//!
//! [`Named`] is the roots with their identifiers, and [`placeholder`] is the one
//! reading of `{root}` and `{root:<id>}` in a text, for a shelf path, for a
//! projection output and for a `governs` target alike.
//!
//! The census states that every file under the root yields exactly one entry.
//! Two roots where one is the other, or where one lies under the other, would
//! walk one file twice, so a duplicate and an overlap are refused here rather
//! than deduplicated later. The overlap test is lexical: it opens no file, so
//! two names for one directory through a symlink are not this test's to see.
//! A root that leads out of the repository through a symlink is refused by
//! the caller, [`crate::package::consumer`], which holds the repository root
//! (HW-DR-0141).

use headwater_yaml::core_schema::as_null;
use headwater_yaml::{Mapping, Value};

/// The key that names one root.
pub const ROOT: &str = "corpus.root";

/// The key that lists several roots.
pub const ROOTS: &str = "corpus.roots";

/// The roots one declaration names.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Read {
    /// Each root in its [`normal`] form, in the order written.
    pub paths: Vec<String>,
    /// The identifier of each root in the order of `paths`, and empty where
    /// the declaration gives none, which `corpus.root` and a list never do.
    pub ids: Vec<String>,
}

/// The corpus roots, and the identifier of each one where the declaration gives
/// identifiers. `ids` is empty or as long as `paths`, and in its order.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Named<'a> {
    pub paths: &'a [String],
    pub ids: &'a [String],
}

impl<'a> Named<'a> {
    /// The root that `id` names, or the sentence that refuses it. The sentence
    /// lists the identifiers, or says how to give one.
    pub fn root(self, id: &str) -> Result<&'a str, String> {
        if self.ids.is_empty() {
            return Err(format!(
                "no corpus root has an identifier, so `{id}` names none. {}",
                self.naming()
            ));
        }
        let mut pairs = self.ids.iter().zip(self.paths);
        match pairs.find(|(known, _)| *known == id) {
            Some((_, path)) => Ok(path),
            None => Err(format!(
                "no corpus root has the identifier `{id}`. The identifiers are {}",
                self.listed()
            )),
        }
    }

    /// Each root in backticks as a reader sees it, joined by commas, with its
    /// identifier in front where it has one: `` `planner: docs/a` ``.
    #[must_use]
    pub fn listed(self) -> String {
        let shown = self.paths.iter().enumerate().map(|(at, path)| {
            let path = shown(path);
            match self.ids.get(at) {
                Some(id) => format!("`{id}: {path}`"),
                None => format!("`{path}`"),
            }
        });
        shown.collect::<Vec<_>>().join(", ")
    }

    /// The sentence that says how to give these roots their identifiers.
    #[must_use]
    pub fn naming(self) -> String {
        let pairs: Vec<String> = self
            .paths
            .iter()
            .map(|path| format!("<id>: {}", shown(path)))
            .collect();
        format!(
            "To give each root an identifier, write `{ROOTS}` in `{}` as a mapping: \
             `roots: {{{}}}`",
            crate::package::CONSUMER,
            pairs.join(", ")
        )
    }
}

/// Whether `text` can be the identifier of a root: `[a-z][a-z0-9_-]*`.
#[must_use]
pub fn is_id(text: &str) -> bool {
    text.starts_with(|c: char| c.is_ascii_lowercase())
        && text
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '-')
}

/// A text that opens with the placeholder of a corpus root.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Opening<'a> {
    /// `{root}` or `{root:<id>}`, as written.
    pub placeholder: &'a str,
    /// The identifier, and `None` for `{root}`.
    pub id: Option<&'a str>,
    /// What stands under the root, with at least one segment that is not empty.
    pub rest: &'a str,
}

/// Why a text that holds the placeholder of a corpus root cannot be read. Each
/// one holds the placeholder as written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fault<'a> {
    /// `{root:` with no identifier that [`is_id`] admits, or with no `}`.
    Malformed(&'a str),
    /// The placeholder is not the whole first segment.
    Misplaced(&'a str),
    /// The placeholder has no segment after it.
    Bare(&'a str),
}

impl<'a> Fault<'a> {
    #[must_use]
    pub fn placeholder(self) -> &'a str {
        match self {
            Fault::Malformed(text) | Fault::Misplaced(text) | Fault::Bare(text) => text,
        }
    }
}

/// How `text`, a path with `/` between its segments, writes the corpus root:
/// `None` where it holds neither `{root}` nor `{root:`. The first fault from the
/// left is the one reported.
pub fn placeholder(text: &str) -> Result<Option<Opening<'_>>, Fault<'_>> {
    const OPEN: &str = "{root";
    let mut opening = None;
    let mut from = 0;
    while let Some(at) = text[from..].find(OPEN).map(|at| from + at) {
        let after = at + OPEN.len();
        from = after;
        let id = match text[after..].chars().next() {
            Some('}') => None,
            Some(':') => {
                let Some(close) = text[after..].find('}') else {
                    return Err(Fault::Malformed(&text[at..]));
                };
                let id = &text[after + 1..after + close];
                if !is_id(id) {
                    return Err(Fault::Malformed(&text[at..=after + close]));
                }
                Some(id)
            }
            _ => continue,
        };
        let end = after + id.map_or(1, |id| id.len() + 2);
        let written = &text[at..end];
        let rest = match &text[end..] {
            "" => "",
            rest => match rest.strip_prefix('/') {
                Some(rest) => rest,
                None => return Err(Fault::Misplaced(written)),
            },
        };
        if at > 0 {
            return Err(Fault::Misplaced(written));
        }
        if rest.split('/').all(str::is_empty) {
            return Err(Fault::Bare(written));
        }
        opening = Some(Opening {
            placeholder: written,
            id,
            rest,
        });
    }
    Ok(opening)
}

/// `rest` under `root`, as one path in the normal form of the root.
#[must_use]
pub fn under(root: &str, rest: &str) -> String {
    let mut out = segments(root);
    out.push(rest);
    out.join("/")
}

/// The roots that the `corpus` block of a consumer declaration names, each in
/// its [`normal`] form, in the order written, or the sentence that refuses
/// them.
///
/// This is the one place a declared root is normalized (#2528). `.`, `./` and
/// `./.` are one root, the repository root, and it is the empty string here,
/// so that a path under it is `decisions/x.md` and never `./decisions/x.md`.
/// `docs/` and `./docs` are `docs`. Every reader downstream takes the normal
/// form and joins nothing to a root that it has not tested for the empty
/// string. A place that shows a root to a reader prints [`shown`].
///
/// `leads_out` is the caller's own refusal of one root, asked with the root
/// as written: the caller holds the repository on disk and this module opens
/// no file. Every refusal quotes the root as the author wrote it, which is why
/// the normal form is taken after the last of them.
pub fn read(corpus: &Mapping, leads_out: impl Fn(&str) -> Option<String>) -> Result<Read, String> {
    let mut ids = Vec::new();
    let roots = match (corpus.get("root"), corpus.get("roots")) {
        (Some(_), Some(_)) => {
            return Err(format!(
                "`{ROOT}` and `{ROOTS}` are both declared, and one declaration names its roots \
                 once; keep `{ROOTS}` and add the one root to it"
            ));
        }
        (None, None) => {
            return Err(format!(
                "`{ROOT}` or `{ROOTS}` names the directory the census walks, and this \
                 declaration has neither"
            ));
        }
        (Some(node), None) => match node.value.as_scalar() {
            Some(scalar) => vec![scalar.text.clone()],
            None => return Err(format!("`{ROOT}` names the directory the census walks")),
        },
        (None, Some(node)) => {
            let items: Vec<&Value> = match &node.value {
                Value::Seq(items) => items.iter().map(|item| &item.value).collect(),
                Value::Map(named) => {
                    ids = named.iter().map(|entry| entry.key.value.clone()).collect();
                    named.iter().map(|entry| &entry.value.value).collect()
                }
                Value::Scalar(_) => {
                    return Err(format!(
                        "`{ROOTS}` is a list of directories, or a mapping from an identifier to \
                         a directory, and this value is neither"
                    ));
                }
            };
            if let Some(id) = ids.iter().find(|id| !is_id(id)) {
                return Err(format!(
                    "`{ROOTS}` gives a root the identifier `{id}`, and an identifier opens with \
                     a lower-case letter and holds only lower-case letters, digits, `_` and `-`"
                ));
            }
            let mut roots = Vec::with_capacity(items.len());
            for item in items {
                let Some(scalar) = item.as_scalar() else {
                    return Err(format!(
                        "`{ROOTS}` holds a member that is not one directory path; write each \
                         root as one path on its own line"
                    ));
                };
                // An identifier with nothing after it reads as an unfinished
                // line, and its refusal names the identifier. The list form
                // keeps what it read before there were identifiers. A quoted
                // `""` is text, and the loop over every root refuses it.
                if let Some(id) = ids.get(roots.len()).filter(|_| as_null(scalar)) {
                    return Err(format!(
                        "`{ROOTS}` gives the root `{id}` no directory; write the path after the \
                         identifier, and `.` for the repository root"
                    ));
                }
                roots.push(scalar.text.clone());
            }
            if roots.is_empty() {
                return Err(format!(
                    "`{ROOTS}` is empty, so the census would walk no directory; list \
                     at least one root"
                ));
            }
            roots
        }
    };
    let key = match roots.len() {
        1 if corpus.get("root").is_some() => ROOT,
        _ => ROOTS,
    };
    for root in &roots {
        // First, because `""` would read as the repository root and then be
        // refused as an overlap that quotes nothing (#2850).
        if root.trim().is_empty() {
            return Err(format!(
                "`{key}` holds a root with no text; write `.` for the repository root"
            ));
        }
        if let Some(escape) = crate::containment::escapes(root) {
            return Err(format!("`{key}` names `{root}`, {}", escape.reason()));
        }
        if root.contains(['*', '?', '[', '{']) {
            return Err(format!(
                "`{key}` names `{root}`, which holds a wildcard, and a root is one literal \
                 directory (#2105)"
            ));
        }
    }
    let normal: Vec<Vec<&str>> = roots.iter().map(|root| segments(root)).collect();
    for (at, one) in normal.iter().enumerate() {
        for (other_at, other) in normal.iter().enumerate().skip(at + 1) {
            let (first, second) = (&roots[at], &roots[other_at]);
            if one == other {
                return Err(format!(
                    "`{ROOTS}` names one directory twice, as `{first}` and `{second}`, and a \
                     duplicate root would walk each file under it twice"
                ));
            }
            let (outer, inner) = match (other.starts_with(one), one.starts_with(other)) {
                (true, _) => (first, second),
                (_, true) => (second, first),
                _ => continue,
            };
            return Err(format!(
                "`{ROOTS}` names `{inner}` under `{outer}`, and two roots that overlap would \
                 walk each file under `{inner}` twice"
            ));
        }
    }
    for root in &roots {
        if let Some(reason) = leads_out(root) {
            return Err(format!("`{key}` names `{root}`, {reason}"));
        }
    }
    Ok(Read {
        paths: normal.iter().map(|segments| segments.join("/")).collect(),
        ids,
    })
}

/// `root` as a reader sees it: the repository root is `.`, because an empty
/// string in a message, in `corpus.json` or in the lock reads as a value that
/// is missing. Every other root is its [`normal`] form already.
#[must_use]
pub fn shown(root: &str) -> &str {
    match root {
        "" => ".",
        other => other,
    }
}

/// `root` written in its normal form: its [`segments`] joined by `/`, so
/// `./docs/` is `docs` and `.` is the empty string. Two roots with one normal
/// form fill a `{root}` shelf path to one path ([`crate::shelf_path`]).
#[must_use]
pub fn normal(root: &str) -> String {
    segments(root).join("/")
}

/// The directories of `root` from the repository root down, read lexically:
/// an empty segment and `.` are dropped and `..` takes one back. The caller has
/// already refused a root that climbs out, so a `..` here always has a segment
/// to take. `.` reads as no segments, which every other root lies under.
pub(crate) fn segments(root: &str) -> Vec<&str> {
    let mut out = Vec::new();
    for segment in root.split(['/', '\\']) {
        match segment {
            "" | "." => {}
            ".." => {
                out.pop();
            }
            other => out.push(other),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn declared(text: &str) -> Result<Read, String> {
        let loaded = headwater_yaml::load(text).expect("the block loads");
        read(loaded.value.as_map().expect("a mapping"), |_| None)
    }

    fn corpus(text: &str) -> Result<Vec<String>, String> {
        declared(text).map(|read| read.paths)
    }

    /// Done-when 3 of #2528: `.`, `./` and `./.` name one root, the
    /// repository root, and it is the empty string after the read.
    #[test]
    fn every_spelling_of_the_repository_root_reads_as_one_root() {
        for spelling in [".", "./", "./.", "\"./\"", "\".//\""] {
            assert_eq!(
                corpus(&format!("root: {spelling}\n")),
                Ok(vec![String::new()]),
                "`{spelling}`"
            );
        }
        assert_eq!(corpus("roots:\n  - .\n"), Ok(vec![String::new()]));
        assert_eq!(shown(""), ".");
        assert_eq!(shown("docs"), "docs");
    }

    /// #2252: a root is its directories joined by `/`, whatever the author
    /// wrote around them.
    #[test]
    fn a_root_reads_in_its_normal_form() {
        for spelling in ["docs", "docs/", "./docs", "./docs/", "docs/."] {
            assert_eq!(
                corpus(&format!("root: {spelling}\n")),
                Ok(vec!["docs".to_string()]),
                "`{spelling}`"
            );
        }
        assert_eq!(
            corpus("roots:\n  - ./docs/\n  - svc//b/./docs\n"),
            Ok(vec!["docs".to_string(), "svc/b/docs".to_string()])
        );
    }

    /// A refusal quotes the root as the author wrote it, so the normal form
    /// is taken after the last refusal, and the caller's own refusal is asked
    /// with the written root.
    #[test]
    fn a_refusal_quotes_the_root_as_written() {
        let refused = corpus("roots:\n  - ./docs/\n  - docs\n").expect_err("a duplicate");
        assert!(refused.contains("as `./docs/` and `docs`"), "{refused}");
        let refused = corpus("roots: {a: ./docs/, b: docs}\n").expect_err("a duplicate");
        assert!(refused.contains("as `./docs/` and `docs`"), "{refused}");
        let refused = corpus("root: ./docs/*\n").expect_err("a wildcard");
        assert!(refused.contains("names `./docs/*`"), "{refused}");
        let loaded = headwater_yaml::load("root: ./docs/\n").expect("the block loads");
        let refused = read(loaded.value.as_map().expect("a mapping"), |root| {
            Some(format!("which the caller refuses as `{root}`"))
        })
        .expect_err("the caller refuses it");
        assert_eq!(
            refused,
            "`corpus.root` names `./docs/`, which the caller refuses as `./docs/`"
        );
    }

    /// The repository root holds every other root, so the two together are
    /// an overlap, in either order.
    #[test]
    fn the_repository_root_overlaps_every_other_root() {
        for roots in ["roots:\n  - .\n  - docs\n", "roots:\n  - docs\n  - ./\n"] {
            let refused = corpus(roots).expect_err("an overlap");
            assert!(refused.contains("overlap"), "{refused}");
        }
    }

    #[test]
    fn one_root_and_a_list_both_read() {
        assert_eq!(corpus("root: docs\n"), Ok(vec!["docs".to_string()]));
        assert_eq!(
            corpus("roots:\n  - docs\n  - svc/b/docs\n"),
            Ok(vec!["docs".to_string(), "svc/b/docs".to_string()])
        );
    }

    /// A mapping gives each root an identifier, in the order written and beside
    /// the paths of the same list. A mapping of one root is valid, and no list
    /// and no `corpus.root` has an identifier (HW-DR-0207).
    #[test]
    fn a_mapping_gives_the_roots_of_the_list_and_an_identifier_each() {
        let mapping = declared("roots: {planner: ./docs/a/, b-2_x: svc/b/docs}\n").unwrap();
        let list = declared("roots: [docs/a, svc/b/docs]\n").unwrap();
        assert_eq!(mapping.paths, list.paths);
        assert_eq!(mapping.ids, ["planner", "b-2_x"]);
        assert_eq!(list.ids, Vec::<String>::new());
        let one = declared("roots: {planner: .}\n").unwrap();
        assert_eq!((one.paths, one.ids.len()), (vec![String::new()], 1));
        assert!(declared("root: docs\n").unwrap().ids.is_empty());
    }

    /// Every refusal of the list form holds for the mapping, and an identifier
    /// that is not one is refused by name.
    #[test]
    fn a_mapping_is_refused_as_its_list_is() {
        for (list, mapping) in [
            ("[]", "{}"),
            ("[docs, docs/]", "{a: docs, b: docs/}"),
            ("[docs, docs/a]", "{a: docs, b: docs/a}"),
            ("[docs/*]", "{a: docs/*}"),
            ("[../docs]", "{a: ../docs}"),
            ("[/docs]", "{a: /docs}"),
            ("[[docs]]", "{a: [docs]}"),
        ] {
            let refused = corpus(&format!("roots: {list}\n")).expect_err(list);
            assert_eq!(
                corpus(&format!("roots: {mapping}\n")).expect_err(mapping),
                refused
            );
        }
        for nothing in ["", "~", "null"] {
            let refused = declared(&format!("roots: {{main: docs, planner: {nothing}}}\n"));
            assert!(
                refused
                    .as_ref()
                    .is_err_and(|why| why.contains("gives the root `planner` no directory")),
                "{nothing:?}: {refused:?}"
            );
        }
        for id in ["Planner", "2b", "-a", "a.b", "a b", "\"\"", "\"a}\""] {
            let refused = corpus(&format!("roots: {{ok: a, {id}: docs}}\n")).expect_err(id);
            let named = format!("the identifier `{}`,", id.trim_matches('"'));
            assert!(refused.contains(&named), "{refused}");
        }
        let refused = corpus("roots: docs\n").expect_err("one scalar");
        assert!(refused.contains("a list of directories, or a mapping"));
    }

    /// A root with no text is refused under the key that holds it, before it
    /// can read as the repository root, which is written `.` (#2850).
    #[test]
    fn a_root_with_no_text_is_refused_and_a_dot_is_the_repository_root() {
        for blank in ["\"\"", "''", "\" \"", "\"\\t\""] {
            for (key, text) in [
                (ROOT, format!("root: {blank}\n")),
                (ROOTS, format!("roots: [{blank}]\n")),
                (ROOTS, format!("roots: {{a: {blank}}}\n")),
                (ROOTS, format!("roots: [{blank}, docs]\n")),
                (ROOTS, format!("roots: [docs, {blank}]\n")),
            ] {
                assert_eq!(
                    declared(&text).map(|read| read.paths),
                    Err(format!(
                        "`{key}` holds a root with no text; write `.` for the repository root"
                    )),
                    "{text}"
                );
            }
        }
        for text in ["root: .\n", "roots: [.]\n", "roots: {a: \".\"}\n"] {
            assert_eq!(declared(text).unwrap().paths, [""], "{text}");
        }
    }

    /// The one reading of the placeholder. The first fault from the left is the
    /// one reported, and a text that only resembles the placeholder holds none.
    #[test]
    fn the_placeholder_is_the_whole_first_segment_with_a_segment_after_it() {
        for text in [
            "",
            "docs/a.md",
            "{rooted}/a.md",
            "{root",
            "{ root}/a",
            "{roots:a}/b",
        ] {
            assert_eq!(placeholder(text), Ok(None), "{text}");
        }
        for (text, id, rest) in [
            ("{root}/a/b.md", None, "a/b.md"),
            ("{root:a-1_b}/x", Some("a-1_b"), "x"),
            ("{root}//x", None, "/x"),
        ] {
            let read = placeholder(text).unwrap().unwrap();
            assert_eq!((read.id, read.rest), (id, rest), "{text}");
            assert_eq!(format!("{}/{rest}", read.placeholder), text);
        }
        for (text, fault) in [
            ("{root:}/x", Fault::Malformed("{root:}")),
            ("{root:Planner}/x", Fault::Malformed("{root:Planner}")),
            ("{root: planner}/x", Fault::Malformed("{root: planner}")),
            ("{root:a/b}/x", Fault::Malformed("{root:a/b}")),
            ("a/{root:a", Fault::Malformed("{root:a")),
            ("a/{root}/x", Fault::Misplaced("{root}")),
            ("a{root:a}/x", Fault::Misplaced("{root:a}")),
            ("{root:a}x/y", Fault::Misplaced("{root:a}")),
            ("{root}/x/{root:b}", Fault::Misplaced("{root:b}")),
            ("{root}/x/{root:B}", Fault::Malformed("{root:B}")),
            ("{root}", Fault::Bare("{root}")),
            ("{root:a}//", Fault::Bare("{root:a}")),
        ] {
            assert_eq!(placeholder(text), Err(fault), "{text}");
        }
    }

    /// An identifier names its own path, whatever the order, and each refusal
    /// lists what there is.
    #[test]
    fn an_identifier_names_its_root_and_an_unknown_one_lists_the_identifiers() {
        let read = declared("roots: {b: docs/x, a: docs/a}\n").unwrap();
        let named = Named {
            paths: &read.paths,
            ids: &read.ids,
        };
        assert_eq!(
            (named.root("b"), named.root("a")),
            (Ok("docs/x"), Ok("docs/a"))
        );
        let refused = named.root("c").unwrap_err();
        assert!(
            refused.contains("the identifier `c`") && refused.contains("`b: docs/x`, `a: docs/a`"),
            "{refused}"
        );
        let refused = Named { ids: &[], ..named }.root("b").unwrap_err();
        assert!(
            refused.contains("has an identifier")
                && refused.contains("`roots: {<id>: docs/x, <id>: docs/a}`"),
            "{refused}"
        );
    }

    #[test]
    fn a_sibling_whose_name_extends_another_is_not_an_overlap() {
        assert!(corpus("roots:\n  - docs\n  - docs-b\n").is_ok());
    }

    #[test]
    fn a_root_that_walks_back_is_compared_where_it_lands() {
        let refused = corpus("roots:\n  - docs\n  - svc/../docs/a\n").expect_err("an overlap");
        assert!(refused.contains("overlap"), "{refused}");
    }
}
