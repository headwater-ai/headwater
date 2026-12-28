// SPDX-License-Identifier: Apache-2.0
//! A shelf of the adopter's overlay whose `path` can match no file under a
//! corpus root (#2818).
//!
//! The census walks the corpus roots, so a page outside each of them is in no
//! report. A shelf that names such a folder looks like a declaration that the
//! folder is read, and it is not. This is the report of such a shelf.
//!
//! **Only a path that the overlay writes.** A package writes its shelf paths
//! before anybody knows the roots of the repository that installs it. So a
//! corpus with `root: wiki` inherits shelves under `docs/`, and its owner has
//! nothing to correct there. A shelf of the package, of a bundle or of a hub
//! layer is not reported.
//!
//! **"Can match", over two patterns.** The question is whether some path under
//! a root is one that the shelf admits, and [`Pattern::overlaps`] decides it
//! with no file in hand. So a shelf whose folder is empty or absent is no
//! subject here, and `docs-old` is not under `docs`. A `corpus.exclude` entry
//! that empties a shelf is not read.

use crate::operation::Operation;
use crate::package::{adopted, Adopted, Consumer, CONSUMER};
use crate::roots;
use crate::shelf_path::{NAMESPACE, NAMESPACE_LOWER, ROOT};
use headwater_meta::pattern::Pattern;
use headwater_yaml::{Mapping, Spanned, Value};
use std::collections::BTreeMap;
use std::path::Path;

/// One shelf that names no place under a corpus root.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnreadShelf {
    /// The file that declares the path: the overlay file as the declaration
    /// writes it, or the declaration where the overlay is a block of it.
    pub at: String,
    /// The name of the shelf.
    pub shelf: String,
    /// The path as the overlay writes it.
    pub path: String,
    /// Every corpus root, as a message lists them.
    pub roots: String,
}

/// Every such shelf of one tree, by name. An overlay that does not read gives
/// none, because the resolver and `taxonomy.lock.stale` report it.
pub fn read(root: &Path, consumer: &Consumer) -> Vec<UnreadShelf> {
    let Ok(Adopted::Declared { at, operations }) = adopted(root, consumer) else {
        return Vec::new();
    };
    let named = consumer.roots();
    paths(&operations)
        .into_iter()
        .filter(|(_, path)| !can_match(path, named.paths))
        .map(|(shelf, path)| UnreadShelf {
            at: at.clone(),
            shelf,
            path,
            roots: named.listed(),
        })
        .collect()
}

/// The `path` of each shelf that `operations` leave with one, by name.
///
/// The operations are in application order, so the last write of a path is the
/// one that holds. An operation can state the path alone, the shelf or the
/// whole `shelves` block. A `remove` carries no value, and it takes back what
/// the same overlay wrote.
fn paths(operations: &[Operation]) -> BTreeMap<String, String> {
    let mut paths = BTreeMap::new();
    for operation in operations {
        let value = operation.value.as_ref();
        let (shelf, path) = match operation.address.segments() {
            [block] if block == "shelves" => {
                let shelves = value.and_then(|value| value.value.as_map());
                paths = shelves
                    .into_iter()
                    .flat_map(Mapping::entries)
                    .filter_map(|entry| Some((entry.key.value.clone(), path_in(&entry.value)?)))
                    .collect();
                continue;
            }
            [block, shelf] if block == "shelves" => (shelf, value.and_then(path_in)),
            [block, shelf, member] if block == "shelves" && member == "path" => {
                (shelf, value.and_then(text))
            }
            _ => continue,
        };
        match path {
            Some(path) => paths.insert(shelf.clone(), path),
            None => paths.remove(shelf),
        };
    }
    paths
}

/// The `path` of one shelf declaration, where it states one.
fn path_in(shelf: &Spanned<Value>) -> Option<String> {
    text(shelf.value.as_map()?.get("path")?)
}

fn text(value: &Spanned<Value>) -> Option<String> {
    Some(value.value.as_scalar()?.text.clone())
}

/// Whether some file under one of `roots` has a path that `shelf` admits.
///
/// A path that opens with `{root}` is filled from the roots, so it is always
/// under one. A namespace placeholder reads as any text here. That can only
/// hide a report, and a lock that is stale over the namespace has its own.
fn can_match(shelf: &str, roots: &[String]) -> bool {
    if shelf.starts_with(&format!("{{{ROOT}}}/")) {
        return true;
    }
    let shelf = [NAMESPACE, NAMESPACE_LOWER]
        .iter()
        .fold(shelf.to_string(), |path, name| {
            path.replace(&format!("{{{name}}}"), "*")
        });
    let shelf = Pattern::shelf(&shelf);
    roots.iter().any(|root| {
        // `<root>/**` also admits the root itself, which is a folder and no
        // file, so one segment stands between the two.
        shelf.overlaps(&Pattern::new(&format!("{}/*/**", roots::normal(root))))
    })
}

impl UnreadShelf {
    /// What is wrong.
    pub fn why(&self) -> String {
        format!(
            "the shelf `{}` declares `{}`, which matches no file under a corpus root ({}), so no \
             file there is part of the corpus",
            self.shelf, self.path, self.roots
        )
    }

    /// What a reader does about it.
    pub fn remedy(&self) -> String {
        format!(
            "add the folder to `corpus.roots` in `{CONSUMER}`, or correct the shelf's `path`, or \
             remove the shelf"
        )
    }

    /// The report on one line, for a verb that prints no finding.
    pub fn line(&self) -> String {
        let said = format!(
            "{}: {}. To correct it, {}",
            self.at,
            self.why(),
            self.remedy()
        );
        headwater_paint::visible(&said).into_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::{can_match, paths};

    /// Each form of an operation that states the path of a shelf, and the
    /// forms that take it back.
    #[test]
    fn the_last_operation_on_a_path_is_the_one_that_holds() {
        for (overlay, expected) in [
            ("add: {shelves.w: {path: wiki/*}}", &[("w", "wiki/*")][..]),
            ("override: {shelves.w.path: wiki/*}", &[("w", "wiki/*")]),
            (
                "override: {shelves: {w: {path: wiki/*}, x: {path: docs/x}, y: {kind: k}}}",
                &[("w", "wiki/*"), ("x", "docs/x")],
            ),
            (
                "add: {shelves.w: {path: wiki/*}}\noverride: {shelves.w.path: docs/w/*}",
                &[("w", "docs/w/*")],
            ),
            (
                "add: {shelves.w: {path: wiki/*}, shelves.x: {path: docs/x}}\nremove: [shelves.w]",
                &[("x", "docs/x")],
            ),
            // Another member of a shelf, and a `path` that is no shelf's.
            ("override: {shelves.w.title: wiki/*}", &[]),
            (
                "override: {sources.w.path: wiki/*, sources.w: {path: a}}",
                &[],
            ),
            ("override: {sources: {w: {path: wiki/*}}}", &[]),
        ] {
            let root = headwater_yaml::load(overlay).expect("the overlay loads");
            let operations = crate::operation::read(0, "overlay", &root).expect("it reads");
            let expected: Vec<(String, String)> = expected
                .iter()
                .map(|(shelf, path)| (shelf.to_string(), path.to_string()))
                .collect();
            assert_eq!(
                paths(&operations).into_iter().collect::<Vec<_>>(),
                expected,
                "{overlay}"
            );
        }
    }

    /// Each edge of "can match", over the text of a path and the roots.
    #[test]
    fn a_path_is_under_a_root_by_segments_and_by_what_it_can_match() {
        for (path, roots, expected) in [
            ("wiki/*.md", &["docs"][..], false),
            ("wiki/*.md", &["docs", "wiki"], true),
            ("wiki/*.md", &["."], true),
            ("wiki/*.md", &["./"], true),
            ("wiki/*.md", &["./wiki/"], true),
            ("wiki/*.md", &["docs/../wiki"], true),
            // A folder whose name opens with the name of the root.
            ("docs-old/*.md", &["docs"], false),
            // The root itself is a folder, and no file is there.
            ("docs", &["docs"], false),
            ("docs/a.md", &["docs"], true),
            // A pattern that can reach below the root.
            ("*/decisions/**", &["docs"], true),
            ("**/x.md", &["docs"], true),
            ("wiki/**", &["wiki/sub"], true),
            ("wiki/*.md", &["wiki/sub"], false),
            // A placeholder. The root is deeper than the text of the path.
            ("{root}/*.md", &["docs/a/b"], true),
            ("{domain}/notes/**", &["docs"], true),
            ("{namespace}/x.md", &["acme"], true),
            ("{namespace_lower}-docs/**", &["acme-docs"], true),
            ("wiki/{namespace_lower}-*.md", &["docs"], false),
        ] {
            let roots: Vec<String> = roots.iter().map(|root| root.to_string()).collect();
            assert_eq!(
                can_match(path, &roots),
                expected,
                "`{path}` under {roots:?}"
            );
        }
    }
}
