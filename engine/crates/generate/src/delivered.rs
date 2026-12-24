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

use crate::{Output, Unwritten};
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
            Some(kind) => format!("carries a `{kind}` generated-file marker"),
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
                "{entry}, and a `{kind}` declaration of this repository names the same path. \
                 One file has one writer. Remove the entry, or remove the declaration"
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
/// declined it or withheld it under a budget.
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
            refused.push(refuse(Why::Declared(crate::Kind::AgentRules.name().to_string())));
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
