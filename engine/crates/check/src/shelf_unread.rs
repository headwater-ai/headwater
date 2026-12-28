// SPDX-License-Identifier: Apache-2.0
//! `taxonomy.shelf.unread`: a shelf of the adopter's overlay whose `path` can
//! match no file under a corpus root, as a warning.
//!
//! The census walks the corpus roots and no other folder. An adopter who
//! declares a shelf at `wiki/*.md` under `root: docs` has pages that no verb
//! reads, and no report said so (#2818). The finding names the shelf, its path
//! and the roots.
//!
//! [`headwater_resolve::unread_shelf`] makes the reading, and it states why a
//! shelf of the package is silent. `taxonomy resolve` and `taxonomy validate`
//! print one line for each shelf from it.
//!
//! **Why a warning, and why here.** A team can share one overlay between
//! repositories with different roots, and a shelf then matches nothing in some
//! of them. A refusal in `resolve` would stop that team. It would also miss an
//! edit of the roots, because a lock with no `{root}` path does not go stale
//! on one.
//!
//! **Where it is silent.** Where [`crate::overlay_unread`] is, and for its
//! reason: the reading is a field of [`crate::lock_stale::Stale`].
//!
//! The rule is about the declaration and the overlay, so it creates no
//! instance and it is never cached. The two files are in the read set already.

use crate::finding::{Finding, Severity};
use crate::lock_stale::Stale;
use crate::scope::Scope;

pub const RULE: &str = "taxonomy.shelf.unread";

/// The grain of [`RULE`]: a fact about the overlay read against the roots, so
/// it creates no instance and accounts nothing against the census.
pub const SCOPE: Scope = Scope::taxonomy();

/// Which edition of [`findings`] reached a verdict.
///
/// Raise the rule version when a rule's behavior changes.
pub const VERSION: u32 = 1;

/// Empty: a front-matter schema has no instance to hold this against.
pub const EXPORTABLE_AS: crate::scope::ExportTargets = &[];

/// One warning for each shelf, on the file that declares its path.
pub fn findings(stale: Option<&Stale>) -> Vec<Finding> {
    stale
        .into_iter()
        .flat_map(|stale| &stale.unread_shelves)
        .map(|unread| Finding {
            rule: RULE,
            severity: Severity::Warn,
            obligation: None,
            path: unread.at.clone(),
            line: 0,
            column: 0,
            message: unread.why(),
            remediation: unread.remedy(),
            patch: None,
        })
        .collect()
}
