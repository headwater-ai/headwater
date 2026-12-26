// SPDX-License-Identifier: Apache-2.0
//! The corpus roots a consumer declaration lists.
//!
//! A repository is one corpus with one lock, and its declaration names one or
//! more directories that the census walks (#2105, the owner's ruling "one
//! corpus, many roots"). `corpus.root: <dir>` is the one-member spelling and
//! `corpus.roots: [<dir>, ...]` is the list. This reads either one and refuses
//! a list that the census cannot walk as one corpus.
//!
//! The census states that every file under the root yields exactly one entry.
//! Two roots where one is the other, or where one lies under the other, would
//! walk one file twice, so a duplicate and an overlap are refused here rather
//! than deduplicated later. The overlap test is lexical: it opens no file, so
//! two names for one directory through a symlink are not this test's to see.
//! A root that leads out of the repository through a symlink is refused by
//! the caller, [`crate::package::consumer`], which holds the repository root
//! (HW-DR-0141).

use headwater_yaml::Mapping;

/// The key that names one root.
pub const ROOT: &str = "corpus.root";

/// The key that lists several roots.
pub const ROOTS: &str = "corpus.roots";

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
pub fn read(
    corpus: &Mapping,
    leads_out: impl Fn(&str) -> Option<String>,
) -> Result<Vec<String>, String> {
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
            let Some(items) = node.value.as_seq() else {
                return Err(format!(
                    "`{ROOTS}` is a list of directories, and this value is not one"
                ));
            };
            let mut roots = Vec::with_capacity(items.len());
            for item in items {
                let Some(scalar) = item.value.as_scalar() else {
                    return Err(format!(
                        "`{ROOTS}` holds a member that is not one directory path; write each \
                         root as one path on its own line"
                    ));
                };
                roots.push(scalar.text.clone());
            }
            if roots.is_empty() {
                return Err(format!(
                    "`{ROOTS}` is an empty list, so the census would walk no directory; list \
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
    Ok(normal.iter().map(|segments| segments.join("/")).collect())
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

    fn corpus(text: &str) -> Result<Vec<String>, String> {
        let loaded = headwater_yaml::load(text).expect("the block loads");
        read(loaded.value.as_map().expect("a mapping"), |_| None)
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
