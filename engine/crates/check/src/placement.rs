// SPDX-License-Identifier: Apache-2.0
//! A Shape-origin check, generated from the shelf declarations.
//!
//! [The taxonomy model](../../../../docs/spec/taxonomy-model.md#placement-is-primary-metadata-fills-the-gap)
//! states the rule and says it is the one with teeth: "**a homogeneous shelf
//! forbids the discriminator facet.** If the directory already says what a
//! document is, a restatement in front matter creates a second truth that will
//! eventually disagree with the first."
//!
//! Nothing below names a facet or a shelf. The set of discriminator facets is
//! read off the heterogeneous shelves of the resolved taxonomy, and the shelf
//! each document sits on comes from the derivation the census already recorded.
//! A taxonomy that declares one more shelf gets one more instance and this file
//! does not change.
//!
//! # Why the heterogeneous half is a skip and not a pass
//!
//! The rule has two halves, and only one of them is a check. On a heterogeneous
//! shelf the discriminator is what metadata is *for*, and kind resolution
//! already decided it: a document whose discriminator is missing, unreadable or
//! not admitted carries no kind at all, and the census reports it as untyped.
//! So a typed document on a heterogeneous shelf satisfies that half by
//! construction, and a check over it would be a second account of one fact that
//! cannot disagree with the first.
//!
//! An instance that reports a foregone pass is worse than no instance, because
//! coverage then counts a document as checked by a rule that could never have
//! failed. So the instance exists and it is **skipped with a reason**, which is
//! what [the assurance model](../../../../docs/spec/assurance-model.md#no-silent-passes-every-document-is-accounted-for)
//! asks for: visible, never silent.
//!
//! # Where the finding reports
//!
//! At the restated facet, because that is the line to delete. The fix is
//! mechanical and total: the shelf already carries the kind, so removing the
//! key loses nothing.
//!
//! # The second half: a restated bound facet
//!
//! A shelf path can bind a facet to a folder, and
//! [HW-DR-0139](../../../../docs/decisions/0139-a-bound-facet-takes-its-value-from-its-folder.md)
//! rules that the folder supplies its value. So a document that states the
//! folder's value restates its placement, which is the same fact as a
//! restated kind. This rule reports it on every shelf that binds the facet,
//! strict or `overridable`, at the restated key.
//!
//! It reports it at `warn`, and a restated kind stays an `error`. The owner
//! ruled on 2026-12-07 that a restated bound value is advice and never
//! blocks, because until #2302 the ruling on #2101 asked every adopter to
//! state that value, and a strict run must stay green on the upgrade that
//! reverses it. A value that *differs* from a strict binding is
//! `shelf.bound_facet.disagrees`, and an error.
//!
//! The derivation the census recorded carries one
//! [`Step::FolderBindsFacet`] for each bound facet, so this half reads the
//! folder's value from it and needs no shelf of its own. On a heterogeneous
//! shelf that binds a facet, the instance is a check and not the skip above,
//! because a bound facet was compared.
//!
//! # The scope, and what it costs this check
//!
//! [`DocumentCheck`] is the whole declaration: one document, and the front
//! matter without the body. The rule needs no more, and the type is now what
//! says so ([the check layer](../../../../docs/spec/check-layer.md#the-declaration-is-a-type-not-a-returned-value)).
//!
//! The taxonomy is not in that view, so the discriminator set is read once
//! when the check is built rather than per document. That is the right split
//! and not a workaround: the generation step reads the taxonomy, and the
//! evaluation step reads one document.

use crate::finding::{at, Finding, Severity};
use crate::instance::Outcome;
use crate::patch::Patch;
use crate::scope::{DocumentCheck, DocumentView};
use headwater_census::resolve::{states, Step};
use headwater_census::shelves::{ShelfBody, Taxonomy};

pub const RULE: &str = "shelf.placement_is_primary";

const HETEROGENEOUS: &str =
    "the shelf is heterogeneous, so the discriminator is the gap metadata fills, \
     and kind resolution already read it";

/// The check, generated from the shelf declarations.
pub struct Placement {
    /// Every facet that a heterogeneous shelf uses as its discriminator, in
    /// declaration order and without repeats.
    discriminators: Vec<String>,
}

impl Placement {
    /// The generation step, in full.
    pub fn over(taxonomy: &Taxonomy) -> Self {
        let mut discriminators: Vec<String> = Vec::new();
        for shelf in &taxonomy.shelves {
            let ShelfBody::Heterogeneous { discriminator, .. } = &shelf.body else {
                continue;
            };
            if !discriminators.contains(discriminator) {
                discriminators.push(discriminator.clone());
            }
        }
        Placement { discriminators }
    }
}

impl DocumentCheck for Placement {
    const RULE: &'static str = self::RULE;
    /// Which edition of this rule reached a verdict. Raise the rule version
    /// when a rule's behavior changes, because that is what invalidates the
    /// cached verdicts of the edition before it ([`crate::cache`]).
    ///
    /// Version 3 adds the second half, a restated bound facet (HW-DR-0139).
    /// Version 4 gives that half a patch, [`Patch::Remove`] (#2383).
    /// Version 5 reads a restated value of the corpus root too (HW-DR-0207).
    const VERSION: u32 = 5;

    fn evaluate(&self, view: &DocumentView<'_>) -> Outcome {
        let (binds, mut findings) = restated_bindings(view, &self.discriminators);
        // Which of the two bodies the shelf has, from the derivation the
        // census recorded. Reading it back costs nothing and it cannot
        // disagree with the resolution that produced the kind.
        let Some(shelf) = view.placed_on() else {
            return match binds {
                true => Outcome::failed(findings),
                false => Outcome::Skipped(HETEROGENEOUS.to_string()),
            };
        };

        let restated = std::iter::once("kind")
            .chain(self.discriminators.iter().map(String::as_str))
            .find_map(|facet| view.facets().entry(facet).map(|entry| (facet, entry)));

        let Some((facet, entry)) = restated else {
            return Outcome::failed(findings);
        };

        let (line, column) = at(Some(entry.key.span));
        let value = entry
            .value
            .value
            .as_scalar()
            .map(|scalar| scalar.text.clone())
            .unwrap_or_else(|| entry.value.value.kind_name().to_string());
        let kind = view.kind();
        findings.insert(
            0,
            Finding {
                rule: self::RULE,
                severity: Severity::Error,
                obligation: None,
                path: view.path().to_string(),
                line,
                column,
                message: format!(
                    "`{shelf}` is homogeneous and carries the kind `{kind}`, \
                 and this document restates it as `{facet}: {value}`"
                ),
                remediation: format!("remove `{facet}` from the front matter of {}", view.path()),
                // No patch. [`Patch::Remove`] could delete the line, but a
                // restated kind is not always a restatement: the rule fires
                // for any value, so `kind: x` on a shelf of `y` can mean that
                // the file is in the wrong folder, and a kind can require the
                // facet it restates. That half of
                // [HW-OBL-0103](../../../../docs/obligations/0103-the-front-matter-half-of-a-patch-has-no-writer.md)
                // stays open (#2383).
                patch: None,
            },
        );
        Outcome::failed(findings)
    }
}

/// Whether the place of the document gives a facet, and a `warn` finding for
/// each such facet whose stated value equals the one its folder (HW-DR-0139) or
/// its corpus root (HW-DR-0207) gives.
///
/// The given value comes from the derivation, and the stated value from
/// [`DocumentView::facets`], the front matter as written. The derivation is
/// the current document's, and a prior version under `--change` sits at the
/// same path, so the given value is the same for both.
///
/// Each finding carries [`Patch::Remove`], because a removal of a value that
/// equals the given one changes no resolved value: every reader fills it from
/// the place. Two cases get no patch, and the finding keeps its remedy:
///
/// - A file that is not Markdown, whose front matter is a comment header
///   (HW-DR-0149). The writer refuses a file with no `---` block, and a
///   refusal would fail every `--fix` run over it.
/// - A facet that decides the kind on a shelf that is not homogeneous. The
///   removal would leave the file with no kind. `headwater taxonomy validate`
///   refuses such a shelf, so this is a guard and not a case a lock reaches.
fn restated_bindings(view: &DocumentView<'_>, discriminators: &[String]) -> (bool, Vec<Finding>) {
    let Some(derivation) = view.derivation() else {
        return (false, Vec::new());
    };
    let mut binds = false;
    let mut findings = Vec::new();
    for step in &derivation.steps {
        // Every step is named, so that a new one that gives a facet is not
        // passed over in silence.
        let (facet, given, gives) = match step {
            Step::FolderBindsFacet {
                shelf,
                facet,
                value,
                ..
            } => (
                facet,
                value,
                format!("`{shelf}` binds `{facet}` to the folder `{value}`"),
            ),
            Step::RootGivesFacet {
                root, facet, value, ..
            } => (
                facet,
                value,
                format!("the corpus root `{root}` gives `{facet}: {value}`"),
            ),
            Step::ShelfMatched { .. }
            | Step::PlacementCarriesTheKind { .. }
            | Step::DiscriminatorRead { .. }
            | Step::DiscriminatorDefaulted { .. }
            | Step::Stopped(_) => continue,
        };
        binds = true;
        let Some(entry) = view.facets().entry(facet) else {
            continue;
        };
        let equal = match step {
            Step::RootGivesFacet { .. } => states(&entry.value.value, given),
            _ => entry
                .value
                .value
                .as_scalar()
                .is_some_and(|scalar| scalar.text == *given),
        };
        if !equal {
            continue;
        }
        let (line, column) = at(Some(entry.key.span));
        let removable = view.path().ends_with(".md")
            && !(view.placed_on().is_none() && discriminators.contains(facet));
        findings.push(Finding {
            rule: self::RULE,
            severity: Severity::Warn,
            obligation: None,
            path: view.path().to_string(),
            line,
            column,
            message: format!("{gives}, and this document restates it"),
            remediation: format!("remove `{facet}` from the front matter of {}", view.path()),
            patch: removable.then(|| Patch::Remove {
                path: view.path().to_string(),
                key: facet.clone(),
                expect: given.clone(),
            }),
        });
    }
    (binds, findings)
}
