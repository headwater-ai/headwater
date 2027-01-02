// SPDX-License-Identifier: Apache-2.0
//! What a change did to the files a suspect `source-tree` edge reaches, and
//! whether a blocking control may leave the finding out of its gate (#2100,
//! #2028).
//!
//! `relation.target.suspect` reports an edge whose digest moved, and the
//! digest is over raw bytes, so a change of line endings or trailing white
//! space moves it as a change of content does. Under a blocking control both
//! stop a strict run. This module reads the manifest's prior version of each
//! touched file beside the current bytes and gives the file one class. It
//! changes no digest and no stamp: the comparison is the same, and only the
//! gate may read the class.
//!
//! A re-indent is its own class, `leading_white_space`, because indentation
//! is syntax in some languages and not in others. No control spares it with
//! `white_space`. A control spares it only at the file patterns it names in a
//! `leading_white_space` spare, and [`crate::Run::blocked_by`] reads each
//! touched file's path against those patterns (#2278).
//!
//! # A run-level projection, read after the rules
//!
//! The classification is computed once over the run's live findings, as
//! [`crate::Run::blocked_by`] is, and never inside a rule. So the suspect
//! rule's version and its cache key do not move: a warm cache serves the same
//! finding, and this module classifies it again from the change and the tree.
//!
//! # The guard against earlier drift
//!
//! A white-space-only change, or a re-indent, is spared only where the value
//! the edge had before this change, rebuilt from the prior digests of the
//! touched files and the current digests of the rest, equals the recorded
//! stamp. A content edit
//! that landed earlier and was never re-read leaves the stamp behind the prior
//! value, and then the edge still blocks: this change did not move it, and an
//! earlier one did, unread.

use crate::change::{Change, Digests, Touched};
use crate::finding::{at, Finding};
use headwater_graph::{Edge, Graph, Target};
use std::path::Path;

/// The class of one touched file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Class {
    /// An `added` line names it.
    Added,
    /// A `prior` line names it and no file stands at it now.
    Removed,
    /// Its raw bytes moved, and the bytes with white space taken out did not.
    /// See [`crate::change::normalized`].
    WhiteSpace,
    /// Its bytes with white space taken out moved, and the same bytes with
    /// each line's indentation taken out as well did not: a re-indent. See
    /// [`crate::change::dedented`]. Only a control that names the file in a
    /// `leading_white_space` pattern spares it (#2278).
    LeadingWhiteSpace,
    /// Anything else: a change of content, or a prior version that did not
    /// open, or bytes this run could not read.
    Content,
}

impl Class {
    /// The value as a report writes it.
    pub fn name(self) -> &'static str {
        match self {
            Class::Added => "added",
            Class::Removed => "removed",
            Class::WhiteSpace => "white_space",
            Class::LeadingWhiteSpace => "leading_white_space",
            Class::Content => "content",
        }
    }
}

/// One suspect finding of a change-scoped run, and what the change did to the
/// files its edge reaches.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Classified {
    /// Where the finding stands, which is where its edge's entry stands.
    pub path: String,
    pub line: usize,
    pub column: usize,
    /// Every manifest path the edge reaches, in path order, with its class.
    pub touched: Vec<(String, Class)>,
    /// The entries the edge's patterns match, each once and without the
    /// document that declares the edge, which its digest leaves out (#2982).
    /// It is the count `touched` is read against.
    pub matched: usize,
    /// Every touched file is white space, there is at least one, and the value
    /// rebuilt from the prior digests equals the recorded stamp. Only then may
    /// a control that spares `white_space` leave the finding out of its gate.
    pub white_space: bool,
    /// The value rebuilt from the prior digests equals the recorded stamp, so
    /// this change, and no earlier unread one, moved the edge. A control that
    /// spares `leading_white_space` reads this beside each file's class and
    /// path, because whether it spares a file depends on its own patterns
    /// (#2278).
    pub rebuilds: bool,
}

impl Classified {
    /// Whether this is the classification of `finding`.
    pub fn of(&self, finding: &Finding) -> bool {
        finding.rule == crate::suspect::RULE
            && finding.path == self.path
            && finding.line == self.line
            && finding.column == self.column
    }
}

/// The classification of every live suspect finding on a `source-tree` edge,
/// in finding order. Empty where the run carried no change, or named no base
/// to read the current bytes from.
pub fn classify(
    findings: &[Finding],
    graph: &Graph,
    change: Option<&Change>,
    base: Option<&Path>,
) -> Vec<Classified> {
    let (Some(change), Some(base)) = (change, base) else {
        return Vec::new();
    };
    let touched: Vec<(&str, Touched<'_>)> = change.touched().collect();
    findings
        .iter()
        .filter(|finding| finding.rule == crate::suspect::RULE)
        .filter_map(|finding| {
            let edge = graph.edges.iter().find(|edge| {
                edge.source.path == finding.path
                    && at(Some(edge.span)) == (finding.line, finding.column)
                    && edge.suspect_revisions().is_some()
            })?;
            one(finding, edge, &touched, base)
        })
        .collect()
}

fn one(
    finding: &Finding,
    edge: &Edge,
    touched: &[(&str, Touched<'_>)],
    base: &Path,
) -> Option<Classified> {
    let Target::Anchor {
        resolver, patterns, ..
    } = &edge.target
    else {
        return None;
    };
    if resolver != "source-tree" {
        return None;
    }
    let (verified, _) = edge.suspect_revisions()?;
    // An edge onto a region is classified and rebuilt over that region, and
    // the graph refuses a region inside a list, so it is the one member
    // (HW-DR-0126).
    let region = match patterns.as_slice() {
        [member] => member
            .region
            .as_deref()
            .map(|name| (member.pattern.as_str(), name)),
        _ => None,
    };
    let mut union: Vec<String> = patterns
        .iter()
        .flat_map(|member| member.matched.iter())
        .filter(|path| edge.left_out() != Some(path.as_str()))
        .cloned()
        .collect();
    union.sort();
    union.dedup();
    let reached: Vec<(&str, Touched<'_>)> = touched
        .iter()
        .filter(|(path, _)| {
            edge.left_out() != Some(*path) && crate::scope::reaches_edge(edge, path)
        })
        .copied()
        .collect();
    let classes: Vec<(String, Class)> = reached
        .iter()
        .map(|(path, line)| {
            let class = match region {
                Some((_, name)) => region_class(base, path, *line, name),
                None => class(base, path, *line),
            };
            ((*path).to_string(), class)
        })
        .collect();
    let prior = match region {
        Some((path, name)) => rebuilt_region(path, name, &reached),
        None => rebuilt(base, &union, &reached),
    };
    let rebuilds = prior.as_deref() == Some(verified);
    let white_space = !classes.is_empty()
        && classes.iter().all(|(_, class)| *class == Class::WhiteSpace)
        && rebuilds;
    Some(Classified {
        path: finding.path.clone(),
        line: finding.line,
        column: finding.column,
        touched: classes,
        matched: union.len(),
        white_space,
        rebuilds,
    })
}

/// The class of the file at `path`, given what its manifest line said.
fn class(base: &Path, path: &str, line: Touched<'_>) -> Class {
    let prior = match line {
        Touched::Added => return Class::Added,
        Touched::Prior(prior) => prior,
    };
    let current = match std::fs::read(base.join(path)) {
        Ok(bytes) => Digests::of(&bytes),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return match prior {
                Some(_) => Class::Removed,
                None => Class::Content,
            }
        }
        Err(_) => return Class::Content,
    };
    // A file whose only move is CRLF to LF has equal digests and reads as
    // `content`, which makes no edge suspect, because its revision did not move (#2277).
    compared(prior, &current)
}

/// The class of a file whose prior digests are `prior` and current digests
/// are `current`: `white_space` where only the raw digest moved,
/// `leading_white_space` where the normalized one moved too and the dedented
/// one did not, and `content` otherwise, a missing prior included.
fn compared(prior: Option<&Digests>, current: &Digests) -> Class {
    match prior {
        Some(prior) if prior.raw != current.raw && prior.normalized == current.normalized => {
            Class::WhiteSpace
        }
        Some(prior)
            if prior.normalized != current.normalized && prior.dedented == current.dedented =>
        {
            Class::LeadingWhiteSpace
        }
        _ => Class::Content,
    }
}

/// The class of the file at `path` for an edge onto its region `name`: read
/// as [`class`] reads the file, over the region's bytes. A prior version or a
/// current file that holds no region `name` well formed is `content`.
fn region_class(base: &Path, path: &str, line: Touched<'_>, name: &str) -> Class {
    let prior = match line {
        Touched::Added => return Class::Added,
        Touched::Prior(prior) => prior,
    };
    let bytes = match std::fs::read(base.join(path)) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return match prior {
                Some(_) => Class::Removed,
                None => Class::Content,
            }
        }
        Err(_) => return Class::Content,
    };
    let Ok(region) = headwater_graph::anchors::region_of(&bytes, path, name) else {
        return Class::Content;
    };
    let current = Digests::of(region);
    compared(prior.and_then(|prior| prior.region(name)), &current)
}

/// The value an edge onto region `name` of `path` had before this change:
/// the region manifest over the prior version's region digest. `None` where
/// the change carries no prior version of `path` that holds the region.
fn rebuilt_region(path: &str, name: &str, reached: &[(&str, Touched<'_>)]) -> Option<String> {
    let prior = reached.iter().find_map(|(known, line)| match line {
        Touched::Prior(Some(prior)) if *known == path => prior.region(name),
        _ => None,
    })?;
    Some(headwater_graph::anchors::region_manifest(
        path, name, &prior.raw,
    ))
}

/// The value the edge had before this change: the manifest digest over its
/// matched union, with each touched file's prior raw digest in place of the
/// current one. A gate reads it only where every touched file is white space
/// or leading white space, so no file was added or removed and the prior
/// matched set is the current one.
fn rebuilt(base: &Path, union: &[String], reached: &[(&str, Touched<'_>)]) -> Option<String> {
    let given = |path: &str| {
        reached.iter().find_map(|(known, line)| match line {
            Touched::Prior(Some(prior)) if *known == path => Some(prior.raw.clone()),
            _ => None,
        })
    };
    headwater_graph::anchors::tree_revision_given(base, union, &given)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A scratch path that is removed when this value is dropped, so a test that
    /// panics leaves no tree in the temporary directory (#2164).
    struct Scratch(std::path::PathBuf);

    impl std::ops::Deref for Scratch {
        type Target = std::path::Path;
        fn deref(&self) -> &std::path::Path {
            &self.0
        }
    }

    impl AsRef<std::path::Path> for Scratch {
        fn as_ref(&self) -> &std::path::Path {
            &self.0
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    /// A directory nothing else in this process writes into: cargo runs a
    /// target's cases as threads of one process, so the pid alone is no key.
    fn scratch(name: &str) -> Scratch {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("a clock later than the epoch")
            .as_nanos();
        let dir = Scratch(std::env::temp_dir().join(format!(
            "headwater-spare-{name}-{}-{nanos}",
            std::process::id()
        )));
        std::fs::create_dir_all(&dir).expect("a scratch directory");
        dir
    }

    /// Each of the five classes, from what the line said, the prior digests
    /// and the bytes at the path now (#2100, #2278).
    #[test]
    fn a_touched_file_takes_one_of_five_classes() {
        let base = scratch("class");
        std::fs::write(base.join("a.sh"), "echo a  \r\n").expect("a file");
        let prior = Digests::of(b"echo a\n");
        let other = Digests::of(b"echo b\n");
        assert_eq!(class(&base, "a.sh", Touched::Added), Class::Added);
        assert_eq!(
            class(&base, "a.sh", Touched::Prior(Some(&prior))),
            Class::WhiteSpace
        );
        assert_eq!(
            class(&base, "a.sh", Touched::Prior(Some(&other))),
            Class::Content
        );
        // A prior that did not open is content, never white space.
        assert_eq!(class(&base, "a.sh", Touched::Prior(None)), Class::Content);
        // The same bytes moved nothing, so they are not white space either.
        let same = Digests::of(b"echo a  \r\n");
        assert_eq!(
            class(&base, "a.sh", Touched::Prior(Some(&same))),
            Class::Content
        );
        assert_eq!(
            class(&base, "gone.sh", Touched::Prior(Some(&prior))),
            Class::Removed
        );
        assert_eq!(
            class(&base, "gone.sh", Touched::Prior(None)),
            Class::Content
        );
        // A re-indent is leading white space, a re-indent with trailing
        // white space as well still is, and a re-indent that changes a token
        // is content (#2278).
        std::fs::write(base.join("A.java"), "class A {\n  b();\n}\n").expect("a file");
        let indented = Digests::of(b"class A {\n    b();\n}\n");
        assert_eq!(
            class(&base, "A.java", Touched::Prior(Some(&indented))),
            Class::LeadingWhiteSpace
        );
        let trailing = Digests::of(b"class A {  \r\n\tb();\r\n}\r\n");
        assert_eq!(
            class(&base, "A.java", Touched::Prior(Some(&trailing))),
            Class::LeadingWhiteSpace
        );
        let token = Digests::of(b"class A {\n    c();\n}\n");
        assert_eq!(
            class(&base, "A.java", Touched::Prior(Some(&token))),
            Class::Content
        );
        // An edge onto a region reads the same three classes over the
        // region's bytes: a re-indent inside it is leading white space, and a
        // changed token inside it is content (HW-DR-0126, #2278).
        std::fs::write(
            base.join("r.java"),
            "x();\n// headwater:region r\nclass A {\n  b();\n}\n// headwater:endregion r\n",
        )
        .expect("a file");
        let inside = Digests::of(
            b"x();\n// headwater:region r\nclass A {\n    b();\n}\n// headwater:endregion r\n",
        );
        assert_eq!(
            region_class(&base, "r.java", Touched::Prior(Some(&inside)), "r"),
            Class::LeadingWhiteSpace
        );
        let edited = Digests::of(
            b"x();\n// headwater:region r\nclass A {\n    c();\n}\n// headwater:endregion r\n",
        );
        assert_eq!(
            region_class(&base, "r.java", Touched::Prior(Some(&edited)), "r"),
            Class::Content
        );
        let _ = std::fs::remove_dir_all(&base);
    }
}
