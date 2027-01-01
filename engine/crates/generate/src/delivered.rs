// SPDX-License-Identifier: Apache-2.0
//! The marked files that another repository generated and delivered to this
//! one (#2557).
//!
//! A hub generates a rule file from one of its pages and a tool of the
//! organization delivers it to each consumer. No declaration of the consumer
//! writes the path, so the file was [`crate::Orphaned`] there. The consumer
//! states each such file and the package of the hub in the `delivered` block
//! of its declaration, which `headwater_resolve::delivered` reads.
//!
//! # The statement is a claim, and this is what tests it
//!
//! The marker names no writer, so the consumer vouches. A statement that
//! nothing tested would be the self-service exemption that HW-OBL-0038 closed,
//! one file further away. So [`held`] accepts an entry only where three things
//! are true of the tree, and it reports every other entry as [`Refused`]:
//!
//! - a package of the stated name is installed under `.headwater/packages/`
//! - the census read a marked file at the path
//! - no declaration of this repository names the path
//!
//! An accepted file is not an orphan, and no run writes it, compares it or
//! deletes it. The report of each run names it and its hub, because an
//! acceptance that prints nothing is a silent pass. A file that no entry
//! names is an orphan as before, in the same run.
//!
//! The engine does not compare the bytes with what the hub wrote. That needs
//! the hub to carry its generated files inside its package, and an adopter
//! delivers them with a tool of its own.

use crate::{article, Output, Unwritten};
use headwater_census::census::{Census, Outcome};
use headwater_resolve::delivered::{Delivered, DELIVERED};

/// The heading of the report over the accepted files.
pub const ACCEPTED: &str = "delivered by another repository, and not written here";

/// The heading of the report over the refused entries.
pub const REFUSED: &str = "stated as delivered, and refused";

/// A stated file that this run accepted.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Accepted {
    pub path: String,
    /// The package of the hub that the declaration states wrote the file.
    pub by: String,
    /// The projection kind the marker names, where it names one.
    pub kind: Option<String>,
}

impl Accepted {
    pub(crate) fn line(&self) -> String {
        let claim = match &self.kind {
            Some(kind) => format!("carries {} `{kind}` generated-file marker", article(kind)),
            None => "carries a generated-file marker that names no kind".to_string(),
        };
        format!(
            "{claim}, and `{DELIVERED}` in `.headwater/taxonomy.yml` states that `{}` wrote it. \
             This run did not write this file and did not compare it",
            self.by
        )
    }
}

/// A stated entry that this run refused, and why.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refused {
    pub path: String,
    pub by: String,
    pub why: Why,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Why {
    /// No package of the stated name is installed.
    NoPackage,
    /// A declaration of this repository names the path. The text names the
    /// kind of that declaration.
    Declared(String),
    /// The census read no marked file at the path.
    NoMarkedFile,
}

impl Refused {
    pub(crate) fn line(&self) -> String {
        let entry = format!(
            "`{DELIVERED}` in `.headwater/taxonomy.yml` has the entry `path: {}`, `by: {}`",
            self.path, self.by
        );
        match &self.why {
            Why::NoPackage => format!(
                "{entry}, and no package named `{}` is installed under `.headwater/packages/`. \
                 Write in `by` the name of the installed package of the hub that wrote the \
                 file, or remove the entry",
                self.by
            ),
            Why::Declared(kind) => format!(
                "{entry}, and {} `{kind}` declaration of this repository names the same path. \
                 One file has one writer. Remove the entry, or remove the declaration",
                article(kind)
            ),
            Why::NoMarkedFile => format!(
                "{entry}, and this run read no file with a generated-file marker at that path. \
                 Deliver the file that `{}` generated, or remove the entry",
                self.by
            ),
        }
    }
}

/// Each stated entry, held to the tree: the accepted ones, and the refused
/// ones with the reason. Both in the order the declaration lists them.
///
/// `outputs`, `unwritten` and `pruned` are the complete plan, because a path
/// that a declaration names is refused here whether this run wrote it,
/// declined it or withheld it under a budget or a filter.
pub(crate) fn held(
    census: &Census,
    stated: &[Delivered],
    outputs: &[Output],
    unwritten: &[Unwritten],
    pruned: &[String],
) -> (Vec<Accepted>, Vec<Refused>) {
    let mut accepted = Vec::new();
    let mut refused = Vec::new();
    for entry in stated {
        let refuse = |why| Refused {
            path: entry.path.clone(),
            by: entry.by.clone(),
            why,
        };
        if !entry.installed {
            refused.push(refuse(Why::NoPackage));
            continue;
        }
        let declared = outputs
            .iter()
            .find(|output| output.path == entry.path)
            .map(|output| output.kind)
            .or_else(|| {
                unwritten
                    .iter()
                    .find(|unwritten| unwritten.at == entry.path)
                    .map(|unwritten| unwritten.kind)
            });
        if let Some(kind) = declared {
            refused.push(refuse(Why::Declared(kind.name().to_string())));
            continue;
        }
        if pruned.contains(&entry.path) {
            refused.push(refuse(Why::Declared(
                crate::Kind::AgentRules.name().to_string(),
            )));
            continue;
        }
        match marked(census, &entry.path) {
            Some(kind) => accepted.push(Accepted {
                path: entry.path.clone(),
                by: entry.by.clone(),
                kind,
            }),
            None => refused.push(refuse(Why::NoMarkedFile)),
        }
    }
    (accepted, refused)
}

/// The kind the marker of the file at `path` names, where the census read a
/// marked file there: inside a corpus root, or in a directory outside it that
/// the census reads for the orphan rule.
fn marked(census: &Census, path: &str) -> Option<Option<String>> {
    census
        .rows
        .iter()
        .find_map(|row| match &row.outcome {
            Outcome::Generated { projection, .. } if row.path == path => Some(projection.clone()),
            _ => None,
        })
        .or_else(|| {
            census
                .marked_outside
                .iter()
                .find(|marked| marked.path == path)
                .map(|marked| marked.projection.clone())
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Kind;

    const PATH: &str = ".github/instructions/python.instructions.md";

    fn entry(installed: bool) -> Vec<Delivered> {
        vec![Delivered {
            path: PATH.to_string(),
            by: "acme/hub".to_string(),
            installed,
        }]
    }

    fn census() -> Census {
        Census {
            outside: Default::default(),
            marked_outside: Vec::new(),
            rows: Vec::new(),
        }
    }

    fn why(refused: &[Refused]) -> Vec<Why> {
        refused.iter().map(|one| one.why.clone()).collect()
    }

    /// A declaration that names the path and declined it on this run still
    /// names it, so the entry is refused for the declaration and not for the
    /// file.
    #[test]
    fn a_path_that_a_declaration_declined_is_refused_as_declared() {
        let unwritten = [Unwritten {
            at: PATH.to_string(),
            kind: Kind::ShelfIndex,
            reason: "the shelf holds no document".to_string(),
        }];
        let (accepted, refused) = held(&census(), &entry(true), &[], &unwritten, &[]);
        assert!(accepted.is_empty());
        assert_eq!(why(&refused), [Why::Declared("shelf_index".to_string())]);
        let line = refused[0].line();
        assert!(line.contains("`shelf_index` declaration"), "{line}");
        assert!(
            line.contains(PATH) && line.contains("by: acme/hub"),
            "{line}"
        );
    }

    /// The article before the kind of the declaration follows the kind.
    #[test]
    fn a_refused_entry_names_the_declaration_with_its_article() {
        for (kind, article) in [("agent_rules", "an"), ("shelf_index", "a")] {
            let line = Refused {
                path: PATH.to_string(),
                by: "acme/hub".to_string(),
                why: Why::Declared(kind.to_string()),
            }
            .line();
            let wanted = format!("and {article} `{kind}` declaration of this repository");
            assert!(line.contains(&wanted), "{line}");
        }
    }

    /// A rule file that a budget withholds is a path an `agent_rules`
    /// declaration names.
    #[test]
    fn a_path_that_a_budget_withholds_is_refused_as_declared() {
        let pruned = [PATH.to_string()];
        let (accepted, refused) = held(&census(), &entry(true), &[], &[], &pruned);
        assert!(accepted.is_empty());
        assert_eq!(why(&refused), [Why::Declared("agent_rules".to_string())]);
    }

    /// The package is asked first, so an entry with no package says so
    /// whatever is at the path.
    #[test]
    fn an_entry_with_no_installed_package_is_refused_for_the_package() {
        let pruned = [PATH.to_string()];
        let (accepted, refused) = held(&census(), &entry(false), &[], &[], &pruned);
        assert!(accepted.is_empty());
        assert_eq!(why(&refused), [Why::NoPackage]);
    }

    fn outside(path: &str) -> Census {
        Census {
            marked_outside: vec![headwater_census::harness::MarkedOutside {
                path: path.to_string(),
                projection: Some("agent_rules".to_string()),
            }],
            ..census()
        }
    }

    fn inside(path: &str) -> Census {
        Census {
            rows: vec![headwater_census::census::Row {
                path: path.to_string(),
                outcome: Outcome::Generated {
                    projection: Some("shelf_index".to_string()),
                    kind: None,
                    derivation: None,
                },
                document: None,
                digest: None,
                resolved: None,
            }],
            ..census()
        }
    }

    /// A marked file at the stated path is accepted, with the kind its marker
    /// names, whether the census read it outside the corpus root or as a row.
    /// An output at another path does not refuse it.
    #[test]
    fn a_marked_file_at_the_stated_path_is_accepted_with_its_kind() {
        let elsewhere = [Output {
            path: "docs/other.md".to_string(),
            kind: Kind::ShelfIndex,
            bytes: String::new(),
            committed: true,
            declared: None,
        }];
        for (census, kind) in [
            (outside(PATH), "agent_rules"),
            (inside(PATH), "shelf_index"),
        ] {
            let (accepted, refused) = held(&census, &entry(true), &elsewhere, &[], &[]);
            assert_eq!(refused, []);
            assert_eq!(
                accepted,
                [Accepted {
                    path: PATH.to_string(),
                    by: "acme/hub".to_string(),
                    kind: Some(kind.to_string()),
                }]
            );
            let line = accepted[0].line();
            let article = if kind == "agent_rules" { "an" } else { "a" };
            assert!(
                line.starts_with(&format!("carries {article} `{kind}` generated-file marker"))
                    && line.contains("states that `acme/hub` wrote it")
                    && line.contains("did not write this file"),
                "{line}"
            );
        }
    }

    /// A marked file at another path does not bear out the entry.
    #[test]
    fn a_marked_file_at_another_path_is_not_the_stated_file() {
        for census in [outside("docs/other.md"), inside("docs/other.md")] {
            let (accepted, refused) = held(&census, &entry(true), &[], &[], &[]);
            assert_eq!(accepted, []);
            assert_eq!(why(&refused), [Why::NoMarkedFile]);
        }
    }

    /// A marked page in the corpus root does not satisfy an entry for another
    /// path in the same root, and it stays an orphan.
    #[test]
    fn a_marked_page_in_the_root_does_not_satisfy_an_entry_for_another_page() {
        let census = inside("docs/z.md");
        let stated = vec![Delivered {
            path: "docs/nope.md".to_string(),
            by: "acme/hub".to_string(),
            installed: true,
        }];
        let (accepted, refused) = held(&census, &stated, &[], &[], &[]);
        assert_eq!(accepted, []);
        assert_eq!(why(&refused), [Why::NoMarkedFile]);
        assert_eq!(refused[0].path, "docs/nope.md");
        let orphans: Vec<String> = crate::orphaned(&census, &[], &[], &[], &accepted)
            .into_iter()
            .map(|one| one.path)
            .collect();
        assert_eq!(orphans, ["docs/z.md"]);
    }

    /// An output of the plan at the stated path refuses the entry, although a
    /// marked file is there.
    #[test]
    fn a_path_that_the_plan_writes_is_refused_as_declared() {
        let written = [Output {
            path: PATH.to_string(),
            kind: Kind::AgentRules,
            bytes: String::new(),
            committed: true,
            declared: None,
        }];
        let (accepted, refused) = held(&outside(PATH), &entry(true), &written, &[], &[]);
        assert_eq!(accepted, []);
        assert_eq!(why(&refused), [Why::Declared("agent_rules".to_string())]);
    }

    /// The orphan rule leaves out the accepted path and no other path.
    #[test]
    fn an_accepted_path_is_not_an_orphan_and_every_other_marked_file_is() {
        let other = ".github/instructions/other.instructions.md";
        let mut census = outside(PATH);
        census.marked_outside.extend(outside(other).marked_outside);
        let (accepted, _) = held(&census, &entry(true), &[], &[], &[]);
        let paths = |accepted: &[Accepted]| -> Vec<String> {
            crate::orphaned(&census, &[], &[], &[], accepted)
                .into_iter()
                .map(|one| one.path)
                .collect()
        };
        assert_eq!(paths(&accepted), [other]);
        assert_eq!(paths(&[]), [PATH, other]);
    }

    /// The entries reach the plan through the builder, and the report of a
    /// run carries what the plan held.
    #[test]
    fn the_builder_keeps_the_entries_and_a_report_carries_both_lists() {
        let projections = crate::Projections::default().with_delivered(entry(true));
        assert_eq!(projections.delivered, entry(true));

        let (accepted, _) = held(&outside(PATH), &entry(true), &[], &[], &[]);
        let (_, refused) = held(&census(), &entry(false), &[], &[], &[]);
        // A plan with no output reads nothing below the root.
        let root = std::path::PathBuf::from("no-tree-is-read-for-a-plan-with-no-output");
        let report = crate::check(
            &root,
            &crate::Plan {
                delivered: accepted.clone(),
                ..Default::default()
            },
        );
        assert_eq!(report.delivered, accepted);
        assert!(!report.has_errors() && !report.refuses_before_writing());
        let report = crate::check(
            &root,
            &crate::Plan {
                misdelivered: refused.clone(),
                ..Default::default()
            },
        );
        assert_eq!(report.misdelivered, refused);
        assert!(report.has_errors() && report.refuses_before_writing());
        // The closing sentence is about the entry, and not about a marked
        // file, because no marked file need be there.
        let sentence = report.sentence().expect("a refused entry has a remedy");
        assert!(
            sentence.contains("`delivered` in `.headwater/taxonomy.yml` states 1 entry")
                && sentence.contains(&format!("`{PATH}`"))
                && sentence.contains("Correct or remove each entry"),
            "{sentence}"
        );
        assert!(
            !sentence.contains("a marked file is committed"),
            "{sentence}"
        );
        let two = crate::Plan {
            misdelivered: vec![refused[0].clone(), refused[0].clone()],
            ..Default::default()
        };
        let sentence = crate::check(&root, &two).sentence().expect("a remedy");
        assert!(sentence.contains("states 2 entries"), "{sentence}");
        // An orphan alone keeps the sentence about the marked file.
        let orphan = crate::Plan {
            orphaned: vec![crate::Orphaned {
                path: PATH.to_string(),
                kind: None,
                declined: None,
            }],
            ..Default::default()
        };
        let sentence = crate::check(&root, &orphan).sentence().expect("a remedy");
        assert!(
            sentence.contains("a marked file is committed"),
            "{sentence}"
        );
    }

    /// With nothing at the path, and no declaration that names it, the entry
    /// is refused for the file.
    #[test]
    fn an_entry_whose_path_holds_no_marked_file_is_refused_for_the_file() {
        let other = [Unwritten {
            at: "docs/other.md".to_string(),
            kind: Kind::ShelfIndex,
            reason: String::new(),
        }];
        let pruned = ["docs/withheld.md".to_string()];
        let (accepted, refused) = held(&census(), &entry(true), &[], &other, &pruned);
        assert!(accepted.is_empty());
        assert_eq!(why(&refused), [Why::NoMarkedFile]);
    }
}
