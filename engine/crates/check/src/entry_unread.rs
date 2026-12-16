// SPDX-License-Identifier: Apache-2.0
//! A census-origin check at corpus grain: an entry under the corpus root that
//! the census could not read, and that no exclusion names (#1737).
//!
//! # The finding an adopter asked for
//!
//! A front-matter block that does not load is a census row, `unreadable`, and
//! so is a file whose bytes are not text. A symlink, a named pipe, a socket, a
//! device, a directory the walk could not read and a corpus root that is not
//! there are rows too, `unwalkable`. Before this rule each was a row and no
//! finding, so `check --strict` exited 0 over a corpus whose documents had
//! not been read (the adopter's R23). The owner ruled on 2026-12-14 that one
//! rule covers both outcomes, and that the finding names the file and the
//! reason.
//!
//! # Which rows this rule reads, and which it does not
//!
//! Every `unreadable` row, and every `unwalkable` row but one: a link with a
//! regular file or a directory of this repository at its end. That file is in
//! the repository under its own path, and the census reads it there, so the
//! link is a row and no finding. A link that leads out of the repository is a
//! finding, because no clone carries the file at its end and the verdict would
//! otherwise depend on the host. The walk answers the question once, on the
//! entry, so this rule reads no disk (`walk::EntryKind::Symlink`).
//!
//! The rule matches on the census outcome and never on a file extension, and
//! it reads a row on a shelf and off one. It reads no file with no front
//! matter: that is an ordinary corpus state, and `census.document.untyped`
//! and the census row own it. It reads no excluded row: an exclusion is the
//! corpus's own statement that an entry is not corpus content, and since this
//! rule the census tests it before the walk's outcome, so an excluded link or
//! pipe is `excluded` and not `unwalkable`.
//!
//! # On for every corpus
//!
//! The rule is not in [`crate::OPT_IN`]. Its ground is the second ground of
//! HW-DR-0142 as HW-DR-0168 reads it: `corpus.root` requires the engine to
//! read each entry under the root, and `corpus.exclude` admits an unread entry
//! only where it names it. So an entry that is not read and that no exclusion
//! names is one the declaration does not admit, and that is an error. A
//! suppression directive is no exit, because the engine reads none from a
//! file that it cannot parse. The two exits are `corpus.exclude` and the
//! adoption block that `headwater infer --write` writes.
//!
//! # Why the grain is the corpus
//!
//! On [`crate::document_untyped`]'s terms: an unread row has no document, so
//! no document-grained instance reaches it. One instance, routed to the
//! corpus. The view hands this rule the rows, and they join the cache key,
//! because a row with no document is in no read set. See
//! [`crate::scope::CorpusCheck::NEEDS_UNREAD`].
//!
//! # Severity and position
//!
//! Error, with no patch: the remedy is a choice between repairing, moving,
//! deleting and excluding. The finding anchors at the first error of a header
//! that does not load, which is a coordinate of the file for a comment header
//! too, and at the first line for every other row, because the stop is about
//! the path and not a line.

use crate::finding::{Finding, Severity};
use crate::instance::Outcome;
use crate::scope::{CorpusCheck, CorpusView};
use headwater_census::census::{Census, Outcome as Row, Unreadable, Unwalkable};

pub const RULE: &str = "census.entry.unread";

const NO_ROWS: &str = "the view carries no unread entries for this corpus";

/// What the census could not read about one entry, which decides the remedy.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Class {
    /// A front-matter block, or a comment header, that did not load.
    Header,
    /// Bytes that are not UTF-8.
    NotText,
    /// A file that would not open.
    Io,
    /// A symlink that leads to no regular file or directory of this
    /// repository.
    Link,
    /// A named pipe, a socket or a device.
    Special,
    /// A directory the walk could not read.
    Directory,
    /// A corpus root that is not a directory.
    Root,
    /// A name that is not UTF-8, which no pattern can match.
    Name,
}

impl Class {
    /// The word the cache key writes for this class.
    fn key(self) -> &'static str {
        match self {
            Class::Header => "header",
            Class::NotText => "not-text",
            Class::Io => "io",
            Class::Link => "link",
            Class::Special => "special",
            Class::Directory => "directory",
            Class::Root => "root",
            Class::Name => "name",
        }
    }
}

/// One census row this rule reports: the path, the class, the position and
/// the census row's own reason.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NotRead<'a> {
    pub path: &'a str,
    pub class: Class,
    pub line: usize,
    pub column: usize,
    /// `Outcome::detail()`, so that the census row and the finding cannot
    /// say two different things about one entry.
    pub reason: String,
}

impl NotRead<'_> {
    /// The line this row writes into the cache key.
    pub fn key_line(&self) -> String {
        format!(
            "{}\t{}\t{}:{}\t{}\n",
            self.path,
            self.class.key(),
            self.line,
            self.column,
            self.reason
        )
    }
}

/// Every row of `census` this rule reports, in census order. A link with a
/// regular file or a directory of this repository at its end is not here.
/// Nor is a missing corpus root where `tree_absent` says that the root holds
/// a taxonomy and no tree, such as a package published as its own repository
/// (#2117): that root has no corpus on disk, and that is not a defect.
pub fn rows(census: &Census, tree_absent: bool) -> Vec<NotRead<'_>> {
    census
        .rows
        .iter()
        .filter_map(|row| {
            let class = match &row.outcome {
                Row::Unreadable(Unreadable::FrontMatter(_)) => Class::Header,
                Row::Unreadable(Unreadable::NotText) => Class::NotText,
                Row::Unreadable(Unreadable::Io(_)) => Class::Io,
                Row::Unwalkable(Unwalkable::Symlink { inside: true, .. }) => return None,
                Row::Unwalkable(Unwalkable::Symlink { inside: false, .. }) => Class::Link,
                Row::Unwalkable(Unwalkable::Special) => Class::Special,
                Row::Unwalkable(Unwalkable::UnreadableDirectory { root: true, .. }) => {
                    if tree_absent {
                        return None;
                    }
                    Class::Root
                }
                Row::Unwalkable(Unwalkable::UnreadableDirectory { root: false, .. }) => {
                    Class::Directory
                }
                Row::Unwalkable(Unwalkable::UnreadableName) => Class::Name,
                _ => return None,
            };
            let (line, column) = match &row.outcome {
                Row::Unreadable(Unreadable::FrontMatter(errors)) => errors
                    .first()
                    .map(|error| (error.span.start.line, error.span.start.col))
                    .unwrap_or((1, 1)),
                _ => (1, 1),
            };
            Some(NotRead {
                path: &row.path,
                class,
                line,
                column,
                reason: row.outcome.detail(),
            })
        })
        .collect()
}

/// The check. It reads no declaration of its own: the census already decided
/// every outcome, and the walk already decided where each link leads.
pub struct EntryUnread;

impl CorpusCheck for EntryUnread {
    const RULE: &'static str = self::RULE;
    /// The first edition of this rule.
    ///
    /// Raise the rule version when a rule's behavior changes.
    const VERSION: u32 = 1;
    const NEEDS_UNREAD: bool = true;

    fn evaluate(&self, view: &CorpusView<'_>) -> Outcome {
        let Some(rows) = view.not_read() else {
            return Outcome::Skipped(NO_ROWS.to_string());
        };
        Outcome::failed(rows.iter().map(finding).collect())
    }
}

/// One error for one entry the census could not read.
fn finding(row: &NotRead<'_>) -> Finding {
    let path = row.path;
    let message = match row.class {
        Class::Link => format!(
            "`{path}` is not read: {}, and it leads to no file in this repository",
            row.reason
        ),
        _ => format!("`{path}` is not read: {}", row.reason),
    };
    let exclude = format!("name `{path}` under `corpus.exclude` with a reason");
    let remediation = match row.class {
        // "Front matter" and no fence: a comment header on a comment shelf
        // has none of its own (HW-DR-0149).
        Class::Header | Class::NotText | Class::Io => format!(
            "repair the front matter of `{path}` so that it loads, or, if the file is not a \
             document, {exclude}"
        ),
        Class::Link => format!(
            "repoint the link at `{path}` to a file in this repository, delete it, or {exclude}"
        ),
        Class::Special => format!("move it out of the corpus root, or {exclude}"),
        Class::Directory => format!(
            "make `{path}` readable, or, if nothing under it is corpus content, name \
             `{path}/**` under `corpus.exclude` with a reason"
        ),
        Class::Root => format!(
            "create the directory `{path}`, or correct `corpus.root` in \
             `.headwater/taxonomy.yml` to the directory the corpus is in"
        ),
        // No pattern can match a name that is not UTF-8, so no exclusion is
        // offered.
        Class::Name => "rename it to a name that is UTF-8".to_string(),
    };
    Finding {
        rule: self::RULE,
        severity: Severity::Error,
        obligation: None,
        path: path.to_string(),
        line: row.line,
        column: row.column,
        message,
        remediation,
        patch: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(path: &'static str, class: Class) -> NotRead<'static> {
        NotRead {
            path,
            class,
            line: 1,
            column: 1,
            reason: "a reason".to_string(),
        }
    }

    fn evaluate(rows: Vec<NotRead<'static>>) -> Vec<Finding> {
        match EntryUnread.evaluate(&CorpusView::only_not_read(Some(rows))) {
            Outcome::Failed(findings) => findings,
            Outcome::Passed => Vec::new(),
            other => panic!("{other:?}"),
        }
    }

    /// One error for each row, at its position, with its reason, and no fix.
    #[test]
    fn each_row_is_one_error_at_its_position() {
        let mut header = row("docs/a.md", Class::Header);
        header.line = 4;
        header.column = 7;
        let found = evaluate(vec![header, row("docs/b.md", Class::Link)]);
        assert_eq!(found.len(), 2, "{found:#?}");
        assert_eq!(found[0].severity, Severity::Error);
        assert_eq!((found[0].line, found[0].column), (4, 7));
        assert!(found[0].message.contains("a reason"));
        assert!(!found[0].fixable());
        assert!(found[1]
            .message
            .contains("leads to no file in this repository"));
    }

    /// The remedy follows the class, and a name that no pattern can match is
    /// offered no exclusion.
    #[test]
    fn the_remedy_follows_the_class() {
        let remedy = |class| evaluate(vec![row("docs/x", class)])[0].remediation.clone();
        assert!(remedy(Class::Header).contains("front matter"));
        assert!(!remedy(Class::Header).contains("---"));
        assert!(remedy(Class::Link).contains("repoint"));
        assert!(remedy(Class::Special).contains("move it out of the corpus root"));
        assert!(remedy(Class::Directory).contains("docs/x/**"));
        assert!(remedy(Class::Root).contains("corpus.root"));
        assert!(!remedy(Class::Root).contains("corpus.exclude"));
        assert!(!remedy(Class::Name).contains("corpus.exclude"));
    }

    /// No row is a pass, not a skip.
    #[test]
    fn no_row_passes() {
        assert!(evaluate(Vec::new()).is_empty());
    }

    /// A view built without the set skips rather than passing.
    #[test]
    fn a_view_without_the_set_skips() {
        assert!(matches!(
            EntryUnread.evaluate(&CorpusView::only_not_read(None)),
            Outcome::Skipped(_)
        ));
    }

    /// The key line carries every field the finding prints, so a row that
    /// moves in any of them moves the key.
    #[test]
    fn the_key_line_carries_every_field_the_finding_prints() {
        let base = row("docs/a.md", Class::Header);
        let mut moved = vec![
            NotRead {
                path: "docs/b.md",
                ..base.clone()
            },
            NotRead {
                class: Class::NotText,
                ..base.clone()
            },
            NotRead {
                line: 2,
                ..base.clone()
            },
            NotRead {
                column: 2,
                ..base.clone()
            },
            NotRead {
                reason: "another".to_string(),
                ..base.clone()
            },
        ];
        for other in moved.drain(..) {
            assert_ne!(base.key_line(), other.key_line(), "{other:?}");
        }
    }
}
