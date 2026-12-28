// SPDX-License-Identifier: Apache-2.0
//! `taxonomy.overlay.unread`: a `.headwater/overlay.yml` that the declaration
//! does not name, as a warning.
//!
//! `headwater init` writes that file, and each guide shows it. An adopter who
//! moves the overlay into a block of `.headwater/taxonomy.yml`, or to another
//! path, can leave the file in place. Every verb then passes over it, and an
//! edit of it changes nothing and gives no message (#2759). There are three
//! states, and the finding names the one it found: the declaration holds the
//! overlay as a block, it names another file, or it has no `overlay` key.
//!
//! [`headwater_resolve::declared_overlay::Unread`] makes the reading, and
//! `taxonomy resolve` and `taxonomy validate` print one line from it.
//!
//! **Why a warning.** The corpus is not wrong. Its lock holds what the
//! declaration states, and the file is one that no verdict depends on.
//!
//! **Where it is silent.** The reading is a field of
//! [`crate::lock_stale::Stale`], which a caller takes only where the package is
//! on disk. So this rule is silent where the root carries a lock and no
//! package, and over the candidate taxonomy of `taxonomy diff` and `gate`.
//!
//! The rule is about the declaration read against the tree, so it creates no
//! instance, and it enters the findings list for the reason
//! [`crate::lock_stale`] does. It is never cached. The file joins the read set
//! while the rule reports it, so `headwater gate` sees the file go.

use crate::finding::{Finding, Severity};
use crate::lock_stale::Stale;
use crate::scope::Scope;
use headwater_resolve::declared_overlay::DEFAULT;

pub const RULE: &str = "taxonomy.overlay.unread";

/// The grain of [`RULE`]: a fact about the declaration read against the tree,
/// so it creates no instance and accounts nothing against the census.
pub const SCOPE: Scope = Scope::taxonomy();

/// Which edition of [`findings`] reached a verdict.
///
/// Raise the rule version when a rule's behavior changes.
pub const VERSION: u32 = 1;

/// Empty: a front-matter schema has no instance to hold this against.
pub const EXPORTABLE_AS: crate::scope::ExportTargets = &[];

/// One warning on the file, where the reading found one.
pub fn findings(stale: Option<&Stale>) -> Vec<Finding> {
    stale
        .and_then(|stale| stale.unread.as_ref())
        .map(|unread| Finding {
            rule: RULE,
            severity: Severity::Warn,
            obligation: None,
            path: DEFAULT.to_string(),
            line: 0,
            column: 0,
            message: unread.why(),
            remediation: unread.remedy(),
            patch: None,
        })
        .into_iter()
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use headwater_resolve::declared_overlay::{Place, Unread};

    fn stale(unread: Option<Unread>) -> Stale {
        Stale {
            declaration: None,
            sources: Vec::new(),
            selection: None,
            roots: None,
            namespace: None,
            harness: None,
            pinned: false,
            unread,
            unread_shelves: Vec::new(),
        }
    }

    /// One warning on the file, with the text of the reading, and the file is
    /// an input of the run only then.
    #[test]
    fn an_unread_file_is_one_warning_and_one_input() {
        assert!(findings(None).is_empty());
        let clean = stale(None);
        assert!(findings(Some(&clean)).is_empty());
        assert!(clean.inputs().is_empty());

        let unread = Unread {
            place: Place::Block,
            digest: Some("sha256:a".to_string()),
        };
        let reading = stale(Some(unread.clone()));
        let found = findings(Some(&reading));
        assert_eq!(found.len(), 1);
        assert_eq!((found[0].rule, found[0].path.as_str()), (RULE, DEFAULT));
        assert_eq!(found[0].severity, Severity::Warn);
        assert_eq!(found[0].message, unread.why());
        assert_eq!(found[0].remediation, unread.remedy());
        let inputs = reading.inputs();
        assert_eq!(inputs.len(), 1);
        assert_eq!(inputs[0].path, DEFAULT);
        assert_eq!(inputs[0].digest.as_deref(), Some("sha256:a"));
        // It is no fact about the lock, so the lock rule says nothing of it.
        assert!(crate::lock_stale::findings(Some(&reading)).is_empty());
    }
}
