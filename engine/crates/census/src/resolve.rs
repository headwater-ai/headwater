// SPDX-License-Identifier: Apache-2.0
//! Kind resolution, and the derivation it records.
//!
//! [The taxonomy model](../../../../docs/spec/taxonomy-model.md#kind-resolution) states
//! four steps, and `headwater explain <path>` prints the derivation: "which
//! shelf matched, which rule fired, and the kind's declared purpose.
//! Classification is never a black box, for a human or an agent." So the
//! derivation is not a debug aid that a later release adds. Every resolution
//! returns one, including the ones that fail, because the derivation of a
//! failure is what tells an author which of the four steps to repair.
//!
//! # Three steps run, and the fourth has no declared form
//!
//! Step 4 is "any path-pattern refinement that the shelf declares". No schema in
//! this repository declares one, and nothing in the specification, the base
//! package or the design-spec bundle gives the declaration a syntax. An engine
//! cannot implement a step whose input has no form, and inventing one here would
//! make the engine the authority on a declaration the taxonomy owns. The step is
//! therefore absent rather than approximated, and
//! [Open obligations](../../../../docs/spec/open-obligations.md) carries
//! the finding.
//!
//! # Why an unresolved kind is not an error
//!
//! Resolution returns an [`Outcome`], never a `Result`. A document that no shelf
//! claims and a document whose discriminator is missing are both ordinary states
//! of a corpus, and [the assurance model](../../../../docs/spec/assurance-model.md#no-silent-passes-every-document-is-accounted-for)
//! requires that they be counted rather than dropped. A `Result` would invite a
//! caller to use `?`, and the file would leave the denominator at that line.

use crate::shelves::{RootFacet, Shelf, ShelfBody, Taxonomy};
use headwater_meta::pattern::Pattern;
use headwater_yaml::core_schema::as_null;
use headwater_yaml::{Mapping, Span};

/// What resolution made of one path and its front matter.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// A concrete kind.
    Typed(String),
    /// No kind, for a reason that names the step that stopped.
    Untyped(Untyped),
}

/// The closed set of reasons a document on a shelf carries no kind.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Untyped {
    /// Step 1 found nothing. The path is outside every declared shelf.
    NoShelf,
    /// Step 1 found two shelves of equal specificity. [The taxonomy model](../../../../docs/spec/taxonomy-model.md) calls this a
    /// schema-validation error rather than a runtime coin-flip, and the
    /// validation is [M2](https://github.com/headwater-ai/headwater/milestone/2).
    /// Until it exists, resolution reports the tie and picks neither.
    AmbiguousShelf { shelves: Vec<String> },
    /// Step 3 read no discriminator on a heterogeneous shelf that declares no
    /// default kind.
    MissingDiscriminator { facet: String },
    /// Step 3 read a discriminator that the shelf does not admit.
    UnknownDiscriminator {
        facet: String,
        value: String,
        permitted: Vec<String>,
    },
    /// The discriminator is a sequence or a mapping, and a kind name is a word.
    DiscriminatorNotAScalar { facet: String },
    /// [The taxonomy model](../../../../docs/spec/taxonomy-model.md): no document resolves to an abstract kind. A shelf that declares
    /// one, or a discriminator value that names one, is a taxonomy defect that
    /// shows up here first because this is the layer that has a document.
    AbstractKind { kind: String },
}

impl std::fmt::Display for Untyped {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Untyped::NoShelf => write!(f, "no shelf pattern claims this path"),
            Untyped::AmbiguousShelf { shelves } => write!(
                f,
                "{} claim this path with equal specificity, and a tie is not a coin flip",
                shelves.join(" and ")
            ),
            Untyped::MissingDiscriminator { facet } => write!(
                f,
                "the shelf is heterogeneous and the document declares no `{facet}`"
            ),
            Untyped::UnknownDiscriminator {
                facet,
                value,
                permitted,
            } => write!(
                f,
                "`{facet}: {value}` is not a kind this shelf admits ({})",
                permitted.join(", ")
            ),
            Untyped::DiscriminatorNotAScalar { facet } => {
                write!(f, "`{facet}` is not a scalar, and a kind name is a word")
            }
            Untyped::AbstractKind { kind } => {
                write!(
                    f,
                    "`{kind}` is abstract, and no document is an abstract kind"
                )
            }
        }
    }
}

/// One step of the derivation, in the order it ran.
///
/// This is what `headwater explain` prints. It is a value rather than a string
/// so that the MCP surface and the text renderer say the same thing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Step {
    /// Step 1: a shelf pattern matched, and it was the most specific one.
    ShelfMatched {
        shelf: String,
        pattern: String,
        /// The other shelves that also matched and lost, most specific first.
        beaten: Vec<String>,
    },
    /// Step 2: the shelf is homogeneous, so placement carries the kind.
    PlacementCarriesTheKind { shelf: String, kind: String },
    /// Step 3: the shelf is heterogeneous, so a facet carries the kind.
    DiscriminatorRead {
        shelf: String,
        facet: String,
        value: String,
    },
    /// Step 3: the shelf is heterogeneous, the document states no
    /// discriminator, and the shelf's `default_kind` carries the kind (#2104).
    DiscriminatorDefaulted {
        shelf: String,
        facet: String,
        kind: String,
    },
    /// After a kind: the shelf's path binds a facet, and the folder gives its
    /// value (HW-DR-0139). One step per bound facet, in pattern order. It is
    /// not step 4 of kind resolution, because it decides no kind.
    FolderBindsFacet {
        shelf: String,
        facet: String,
        /// The folder's value.
        value: String,
        /// The value the front matter states, where it differs from the
        /// folder's. `None` where the document states the folder's value or
        /// states none.
        stated: Option<String>,
        /// Whether the shelf names this facet `overridable`, so that a stated
        /// value that differs is the resolved value.
        overridable: bool,
    },
    /// After the folders: the facet takes its value from the corpus root that
    /// holds the document, and this is the identifier of that root (HW-DR-0207).
    /// One step for each such facet, in declaration order.
    RootGivesFacet {
        /// The directory of the root.
        root: String,
        facet: String,
        /// The identifier of the root.
        value: String,
        /// The value the front matter states, where it is not the identifier.
        stated: Option<String>,
    },
    /// Where the derivation stopped, if it did not reach a kind.
    Stopped(Untyped),
}

impl Step {
    /// Whether this step gives a facet its value after the kind is decided. Such
    /// a step decides no kind.
    #[must_use]
    pub fn gives_facet(&self) -> bool {
        match self {
            Step::FolderBindsFacet { .. } | Step::RootGivesFacet { .. } => true,
            Step::ShelfMatched { .. }
            | Step::PlacementCarriesTheKind { .. }
            | Step::DiscriminatorRead { .. }
            | Step::DiscriminatorDefaulted { .. }
            | Step::Stopped(_) => false,
        }
    }
}

impl std::fmt::Display for Step {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Step::ShelfMatched {
                shelf,
                pattern,
                beaten,
            } => {
                write!(f, "shelf `{shelf}` matched on `{pattern}`")?;
                if !beaten.is_empty() {
                    write!(f, ", over {}", beaten.join(", "))?;
                }
                Ok(())
            }
            Step::PlacementCarriesTheKind { shelf, kind } => write!(
                f,
                "`{shelf}` is homogeneous, so placement carries the kind `{kind}`"
            ),
            Step::DiscriminatorRead {
                shelf,
                facet,
                value,
            } => write!(
                f,
                "`{shelf}` is heterogeneous, so `{facet}: {value}` carries the kind"
            ),
            Step::DiscriminatorDefaulted { shelf, facet, kind } => write!(
                f,
                "`{shelf}` is heterogeneous and the document states no `{facet}`, \
                 so the shelf's default kind `{kind}` applies"
            ),
            Step::FolderBindsFacet {
                shelf,
                facet,
                value,
                stated,
                overridable,
            } => {
                write!(f, "`{shelf}` binds `{facet}` to the folder `{value}`")?;
                match (stated, overridable) {
                    (None, _) => Ok(()),
                    (Some(stated), true) => write!(
                        f,
                        ", and the stated `{facet}: {stated}` overrides it, \
                         because the shelf declares `{facet}` overridable"
                    ),
                    (Some(stated), false) => write!(
                        f,
                        ", and the document states `{facet}: {stated}`, \
                         which the strict binding refuses"
                    ),
                }
            }
            Step::RootGivesFacet {
                root,
                facet,
                value,
                stated,
            } => {
                write!(f, "the corpus root `{root}` gives `{facet}: {value}`")?;
                match stated {
                    None => Ok(()),
                    Some(stated) => write!(
                        f,
                        ", and the document states `{facet}: {stated}`, which is refused"
                    ),
                }
            }
            Step::Stopped(reason) => write!(f, "stopped: {reason}"),
        }
    }
}

/// A resolution and the derivation that produced it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Resolution {
    pub outcome: Outcome,
    pub steps: Vec<Step>,
    /// Where a finding about this resolution anchors. It is the span of the
    /// discriminator when a discriminator was read, and `None` when the
    /// derivation never reached the front matter — a path is not a span.
    pub span: Option<Span>,
}

impl Resolution {
    pub fn kind(&self) -> Option<&str> {
        match &self.outcome {
            Outcome::Typed(kind) => Some(kind),
            Outcome::Untyped(_) => None,
        }
    }

    /// The facets that the folder or the corpus root supplies because the
    /// front matter states none, as `(facet, value)` pairs in the order of the
    /// steps (HW-DR-0139, HW-DR-0207). Empty where the place of the document
    /// gives nothing, or where the document states every such facet.
    pub fn supplied(&self, facets: &Mapping) -> Vec<(&str, &str)> {
        self.steps
            .iter()
            .filter_map(|step| match step {
                Step::FolderBindsFacet { facet, value, .. }
                | Step::RootGivesFacet { facet, value, .. }
                    if facets.get(facet).is_none() =>
                {
                    Some((facet.as_str(), value.as_str()))
                }
                _ => None,
            })
            .collect()
    }

    /// The front matter with every value of [`Resolution::supplied`] filled
    /// in, or `None` where there is none and the front matter is the
    /// answer as it stands. Each supplied entry carries `at`, which is the
    /// span a finding about a value that is not in the file points at: the
    /// front-matter block.
    ///
    /// The identifier of a root is text, and `null` and `true` are identifiers,
    /// so it is filled as a quoted scalar. A folder's value is filled as a plain
    /// one, as it always was.
    pub fn fill(&self, facets: &Mapping, at: Span) -> Option<Mapping> {
        let supplied = self.supplied(facets);
        if supplied.is_empty() {
            return None;
        }
        let from_root = |name: &str| {
            let gives =
                |step: &Step| matches!(step, Step::RootGivesFacet { facet, .. } if facet == name);
            self.steps.iter().any(gives)
        };
        let mut entries = facets.entries().to_vec();
        for (facet, value) in supplied {
            entries.push(headwater_yaml::Entry {
                key: headwater_yaml::Spanned::new(facet.to_string(), at),
                value: headwater_yaml::Spanned::new(
                    headwater_yaml::Value::Scalar(headwater_yaml::Scalar {
                        text: value.to_string(),
                        style: match from_root(facet) {
                            true => headwater_yaml::Style::DoubleQuoted,
                            false => headwater_yaml::Style::Plain,
                        },
                    }),
                    at,
                ),
            });
        }
        Some(Mapping::new(entries))
    }

    /// The derivation, one step per line, in the order the steps ran.
    pub fn explain(&self) -> String {
        use std::fmt::Write;
        let mut out = String::new();
        for step in &self.steps {
            let _ = writeln!(out, "{step}");
        }
        out
    }
}

/// Resolve a kind from a path and the document's front matter.
///
/// `path` is relative to the repository root and written with `/`, because that
/// is the form a shelf pattern is written in and the form a finding reports.
pub fn resolve(path: &str, facets: &Mapping, taxonomy: &Taxonomy) -> Resolution {
    let (mut resolution, shelf) = resolve_kind(path, facets, taxonomy);
    if let (Some(shelf), Some(_)) = (shelf, resolution.kind()) {
        resolution.steps.extend(folder_binds(path, facets, shelf));
        resolution.steps.extend(root_gives(path, facets, taxonomy));
    }
    resolution
}

/// One [`Step::FolderBindsFacet`] for each facet the shelf's path binds.
fn folder_binds(path: &str, facets: &Mapping, shelf: &Shelf) -> Vec<Step> {
    let Some(bindings) = shelf.path.bindings(path) else {
        return Vec::new();
    };
    bindings
        .into_iter()
        .map(|(facet, value)| {
            let stated = facets
                .get(&facet)
                .map(|declared| match declared.value.as_scalar() {
                    Some(scalar) => scalar.text.clone(),
                    None => declared.value.kind_name().to_string(),
                })
                .filter(|stated| *stated != value);
            Step::FolderBindsFacet {
                shelf: shelf.name.clone(),
                overridable: shelf.overridable.contains(&facet),
                facet,
                value,
                stated,
            }
        })
        .collect()
}

/// One [`Step::RootGivesFacet`] for each facet that takes its value from the
/// corpus root, where a root holds the document.
fn root_gives(path: &str, facets: &Mapping, taxonomy: &Taxonomy) -> Vec<Step> {
    let step = |facet: &RootFacet| {
        let root = facet.root_of(path)?;
        let stated = facets
            .get(&facet.name)
            .filter(|stated| !states(&stated.value, &root.id))
            .map(|stated| match stated.value.as_scalar() {
                Some(scalar) if as_null(scalar) => "null".to_string(),
                Some(scalar) => scalar.text.clone(),
                None => stated.value.kind_name().to_string(),
            });
        Some(Step::RootGivesFacet {
            root: root.path.clone(),
            facet: facet.name.clone(),
            value: root.id.clone(),
            stated,
        })
    };
    taxonomy.root_facets.iter().filter_map(step).collect()
}

/// Whether a front-matter value states the identifier `id` of a corpus root. A
/// plain `null` states no value, and `null` is an identifier, so the text alone
/// does not answer.
#[must_use]
pub fn states(value: &headwater_yaml::Value, id: &str) -> bool {
    value
        .as_scalar()
        .is_some_and(|scalar| scalar.text == id && !as_null(scalar))
}

/// Steps 1 to 3, and the shelf they ran on where step 1 found one.
fn resolve_kind<'t>(
    path: &str,
    facets: &Mapping,
    taxonomy: &'t Taxonomy,
) -> (Resolution, Option<&'t Shelf>) {
    let mut steps = Vec::new();

    // --- step 1: the most specific shelf pattern that matches --------------
    let shelf = match shelf_for(path, taxonomy) {
        ShelfMatch::Matched { shelf, step } => {
            steps.push(step);
            shelf
        }
        ShelfMatch::Stopped(stop) => return (stopped(steps, stop.reason, stop.span), None),
    };

    // --- steps 2 and 3: placement, or the discriminator -------------------
    let (kind, span) = match &shelf.body {
        ShelfBody::Homogeneous { kind } => {
            steps.push(Step::PlacementCarriesTheKind {
                shelf: shelf.name.clone(),
                kind: kind.clone(),
            });
            (kind.clone(), None)
        }
        ShelfBody::Heterogeneous {
            discriminator,
            kinds,
            default_kind,
        } => {
            let Some(declared) = facets.get(discriminator) else {
                // The default applies only when the facet is absent, so it
                // never stands in for a value the shelf does not admit.
                if let Some(default) = default_kind {
                    steps.push(Step::DiscriminatorDefaulted {
                        shelf: shelf.name.clone(),
                        facet: discriminator.clone(),
                        kind: default.clone(),
                    });
                    return (finish(steps, default.clone(), None, taxonomy), Some(shelf));
                }
                return (
                    stopped(
                        steps,
                        Untyped::MissingDiscriminator {
                            facet: discriminator.clone(),
                        },
                        Some(shelf.span),
                    ),
                    None,
                );
            };
            let Some(scalar) = declared.value.as_scalar() else {
                return (
                    stopped(
                        steps,
                        Untyped::DiscriminatorNotAScalar {
                            facet: discriminator.clone(),
                        },
                        Some(declared.span),
                    ),
                    None,
                );
            };
            if !kinds.contains(&scalar.text) {
                return (
                    stopped(
                        steps,
                        Untyped::UnknownDiscriminator {
                            facet: discriminator.clone(),
                            value: scalar.text.clone(),
                            permitted: kinds.clone(),
                        },
                        Some(declared.span),
                    ),
                    None,
                );
            }
            steps.push(Step::DiscriminatorRead {
                shelf: shelf.name.clone(),
                facet: discriminator.clone(),
                value: scalar.text.clone(),
            });
            (scalar.text.clone(), Some(declared.span))
        }
    };

    (finish(steps, kind, span, taxonomy), Some(shelf))
}

/// The checks that run on a kind whichever step produced it.
fn finish(steps: Vec<Step>, kind: String, span: Option<Span>, taxonomy: &Taxonomy) -> Resolution {
    // The taxonomy model (docs/spec/taxonomy-model.md) forbids an abstract kind here whichever step produced it: an
    // abstract kind may never be "a shelf's declared kind, and never a
    // discriminator value".
    if taxonomy.kind(&kind).is_some_and(|k| k.is_abstract) {
        return stopped(steps, Untyped::AbstractKind { kind }, span);
    }

    // Step 4 would run here. See the module comment: it has no declared form.

    Resolution {
        outcome: Outcome::Typed(kind),
        steps,
        span,
    }
}

/// What step 1 made of a path.
///
/// A two-variant enum rather than a `Result`, for the reason in the module
/// comment: no shelf claiming a path is an ordinary state of a corpus, and a
/// `Result` invites a caller to write `?` and drop the file out of the
/// denominator at that line.
#[derive(Clone, Debug)]
pub enum ShelfMatch<'a> {
    Matched { shelf: &'a Shelf, step: Step },
    Stopped(Stop),
}

/// Step 1 on its own: which shelf claims this path.
///
/// It is public because it is the one step that needs a path and nothing else.
/// A file with no front matter has no facets to resolve against, and it still
/// has a place in the tree, so "no shelf claims this path" is a thing the census
/// can say about it and "the discriminator is missing" is not.
pub fn shelf_for<'a>(path: &str, taxonomy: &'a Taxonomy) -> ShelfMatch<'a> {
    // Each shelf with the member of its path that matched. The specificity is
    // that member's own, so a literal shelf in one corpus root is ranked
    // against the path under that root and against no other.
    let mut matched: Vec<(&Shelf, &Pattern)> = taxonomy
        .shelves
        .iter()
        .filter_map(|shelf| Some((shelf, shelf.path.on(path)?)))
        .collect();
    matched.sort_by_key(|(_, pattern)| std::cmp::Reverse(pattern.specificity()));

    let Some(((winner, pattern), rest)) = matched.split_first() else {
        return ShelfMatch::Stopped(Stop {
            reason: Untyped::NoShelf,
            span: None,
        });
    };

    let tied: Vec<String> = rest
        .iter()
        .filter(|(_, other)| other.specificity() == pattern.specificity())
        .map(|(other, _)| other.name.clone())
        .collect();
    if !tied.is_empty() {
        let mut shelves = vec![winner.name.clone()];
        shelves.extend(tied);
        shelves.sort();
        return ShelfMatch::Stopped(Stop {
            reason: Untyped::AmbiguousShelf { shelves },
            span: Some(winner.span),
        });
    }

    ShelfMatch::Matched {
        shelf: winner,
        step: Step::ShelfMatched {
            shelf: winner.name.clone(),
            pattern: pattern.source().to_string(),
            beaten: rest.iter().map(|(other, _)| other.name.clone()).collect(),
        },
    }
}

/// Where a derivation stopped, and the span a finding about it anchors to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stop {
    pub reason: Untyped,
    pub span: Option<Span>,
}

impl Stop {
    /// The stop as a resolution of its own, for a caller that has no front
    /// matter to carry on with.
    pub fn into_resolution(self) -> Resolution {
        stopped(Vec::new(), self.reason, self.span)
    }
}

fn stopped(mut steps: Vec<Step>, reason: Untyped, span: Option<Span>) -> Resolution {
    steps.push(Step::Stopped(reason.clone()));
    Resolution {
        outcome: Outcome::Untyped(reason),
        steps,
        span,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TAXONOMY: &str = "\
kinds:
  governed_document: {abstract: true}
  design_spec: {is_a: governed_document}
  decision_register: {is_a: governed_document}
  evaluation: {is_a: governed_document}
shelves:
  spec_series:
    path: docs/spec/**
    homogeneous: false
    discriminator: doc_type
    kinds: [design_spec, decision_register]
  evaluations:
    path: docs/evaluations/**
    homogeneous: true
    kind: evaluation
";

    fn taxonomy(source: &str) -> Taxonomy {
        let root = headwater_yaml::load(source).expect("the fixture loads");
        Taxonomy::read(root.value.as_map().expect("a mapping")).expect("the fixture reads")
    }

    fn facets(source: &str) -> Mapping {
        headwater_yaml::load(source)
            .expect("the fixture loads")
            .value
            .as_map()
            .expect("a mapping")
            .clone()
    }

    /// The evaluations shelf with its path binding `area`, and `overridable`
    /// as the argument says.
    fn bound(overridable: &str) -> Taxonomy {
        taxonomy(&TAXONOMY.replace(
            "    path: docs/evaluations/**\n",
            &format!("    path: docs/evaluations/{{area}}/**\n{overridable}"),
        ))
    }

    /// HW-DR-0139: after the kind, one step per bound facet records the
    /// folder's value, and `fill` supplies it where the front matter states
    /// none, at the span the caller names.
    #[test]
    fn a_bound_folder_supplies_the_value_the_front_matter_omits() {
        let stated = facets("id: HW-EVAL-naming\n");
        let resolved = resolve(
            "docs/evaluations/billing/naming-survey.md",
            &stated,
            &bound(""),
        );
        assert_eq!(resolved.kind(), Some("evaluation"));
        assert_eq!(
            resolved.steps.last(),
            Some(&Step::FolderBindsFacet {
                shelf: "evaluations".to_string(),
                facet: "area".to_string(),
                value: "billing".to_string(),
                stated: None,
                overridable: false,
            })
        );
        assert!(resolved
            .explain()
            .ends_with("`evaluations` binds `area` to the folder `billing`\n"));
        let at = Span::default();
        let filled = resolved
            .fill(&stated, at)
            .expect("the folder supplies a value");
        let entry = filled.entry("area").expect("the value is filled");
        assert_eq!(
            entry.value.value.as_scalar().map(|s| s.text.as_str()),
            Some("billing")
        );
        assert_eq!(entry.key.span, at);
        assert!(filled.entry("id").is_some(), "the stated entries stay");
    }

    /// A stated value is the front matter's: `fill` supplies nothing, and the
    /// step records a value that differs, with whether the shelf lets it
    /// override.
    #[test]
    fn a_stated_bound_value_is_not_filled_and_a_differing_one_is_recorded() {
        let same = facets("id: HW-EVAL-naming\narea: billing\n");
        let resolved = resolve("docs/evaluations/billing/n.md", &same, &bound(""));
        assert!(resolved.fill(&same, Span::default()).is_none());

        let other = facets("id: HW-EVAL-naming\narea: shipping\n");
        let strict = resolve("docs/evaluations/billing/n.md", &other, &bound(""));
        assert!(strict
            .explain()
            .contains("which the strict binding refuses"));
        let open = resolve(
            "docs/evaluations/billing/n.md",
            &other,
            &bound("    overridable: [area]\n"),
        );
        assert!(matches!(
            open.steps.last(),
            Some(Step::FolderBindsFacet { stated: Some(s), overridable: true, .. }) if s == "shipping"
        ));
        assert!(open.fill(&other, Span::default()).is_none());
    }

    /// The taxonomy with a facet that takes its value from the corpus root, as
    /// a lock holds it.
    fn rooted(roots: &str) -> Taxonomy {
        taxonomy(&format!(
            "facets:\n  service: {{type: string, volatility: stable, value_from: root, roots: {roots}}}\n{TAXONOMY}"
        ))
    }

    /// HW-DR-0207: the root that holds a document gives its identifier, as the
    /// last step, and `fill` supplies it as text. Roots are compared by whole
    /// segments, `.` holds every file, and a file under no root gets no value.
    #[test]
    fn the_corpus_root_supplies_its_identifier() {
        for (roots, value) in [
            ("{plan: docs, billing: svc/b}", Some("plan")),
            ("{billing: svc/b, plan: docs/evaluations}", Some("plan")),
            ("{all: .}", Some("all")),
            ("{\"null\": docs}", Some("null")),
            ("{\"true\": docs}", Some("true")),
            ("{short: docs/eval}", None),
            ("{long: docs/evaluations/n.md/x}", None),
            ("{billing: svc/b}", None),
            ("{}", None),
        ] {
            let stated = facets("id: HW-EVAL-naming\n");
            let resolved = resolve("docs/evaluations/n.md", &stated, &rooted(roots));
            assert_eq!(resolved.kind(), Some("evaluation"));
            let gives: Vec<bool> = resolved.steps.iter().map(Step::gives_facet).collect();
            assert_eq!(gives.last(), Some(&value.is_some()), "{roots}");
            assert!(!gives[0], "the shelf gives no facet");
            let filled = resolved.fill(&stated, Span::default());
            let entry = filled.as_ref().and_then(|filled| filled.entry("service"));
            let given = entry.and_then(|entry| entry.value.value.as_scalar());
            assert_eq!(given.map(|scalar| scalar.text.as_str()), value, "{roots}");
            assert!(given.is_none_or(|scalar| !as_null(scalar)), "{roots}");
            let said = value.map(|value| format!("gives `service: {value}`\n"));
            let explained = resolved.explain();
            assert_eq!(said.is_some(), explained.contains("the corpus root"));
            assert!(
                explained.ends_with(said.as_deref().unwrap_or("")),
                "{roots}"
            );
        }
        // A package that no consumer resolved holds no roots.
        let published = taxonomy(&format!(
            "facets:\n  service: {{value_from: root}}\n{TAXONOMY}"
        ));
        assert_eq!(published.root_facets.len(), 1);
        assert_eq!(published.root_facets[0].roots, []);
    }

    /// A stated value stays the front matter's. The step records one that is not
    /// the identifier, and a plain `null` is not the identifier `null`.
    #[test]
    fn a_stated_root_value_is_not_filled_and_a_differing_one_is_recorded() {
        for (id, stated, differs) in [
            ("plan", "plan", None),
            ("plan", "\"plan\"", None),
            ("plan", "billing", Some("billing")),
            ("plan", "Plan", Some("Plan")),
            ("plan", "[plan]", Some("a sequence")),
            ("plan", "", Some("null")),
            ("null", "\"null\"", None),
            ("null", "null", Some("null")),
        ] {
            let front = facets(&format!("service: {stated}\n"));
            let taxonomy = rooted(&format!("{{\"{id}\": docs}}"));
            let resolved = resolve("docs/evaluations/n.md", &front, &taxonomy);
            assert!(resolved.fill(&front, Span::default()).is_none());
            let Some(Step::RootGivesFacet {
                root,
                value,
                stated: recorded,
                ..
            }) = resolved.steps.last()
            else {
                panic!("{:?}", resolved.steps);
            };
            assert_eq!((root.as_str(), value.as_str()), ("docs", id));
            assert_eq!(recorded.as_deref(), differs, "`{stated}` under `{id}`");
            let ending = match differs {
                None => format!("gives `service: {id}`\n"),
                Some(one) => {
                    format!(", and the document states `service: {one}`, which is refused\n")
                }
            };
            assert!(resolved.explain().ends_with(&ending), "{ending}");
        }
    }

    /// What a shelf supplies before there is a file: the root facet, on each
    /// shelf that can hold a file under a root.
    #[test]
    fn a_shelf_supplies_a_root_facet_where_it_can_reach_a_root() {
        for (roots, given) in [
            ("{plan: docs}", true),
            ("{plan: docs/evaluations}", true),
            ("{plan: docs/evaluations/deep}", true),
            ("{plan: docs/evaluations/deep/er}", true),
            ("{all: .}", true),
            ("{b: svc/b, plan: docs}", true),
            ("{b: svc/b}", false),
            ("{plan: docs/eval}", false),
            ("{}", false),
        ] {
            let taxonomy = rooted(roots);
            let shelf = &taxonomy.shelves[1];
            assert_eq!(shelf.name, "evaluations");
            let expected: &[&str] = if given { &["service"] } else { &[] };
            assert_eq!(taxonomy.supplied_on(shelf), expected, "{roots}");
        }
        let taxonomy = rooted("{plan: docs}");
        assert_eq!(
            taxonomy.supplied_at(&taxonomy.shelves[1], "docs/evaluations/n.md"),
            [("service".to_string(), "plan".to_string())]
        );
    }

    #[test]
    fn placement_carries_the_kind_on_a_homogeneous_shelf() {
        let resolved = resolve(
            "docs/evaluations/naming-survey.md",
            &facets("id: HW-EVAL-naming\n"),
            &taxonomy(TAXONOMY),
        );
        assert_eq!(resolved.kind(), Some("evaluation"));
        assert_eq!(
            resolved.explain(),
            "shelf `evaluations` matched on `docs/evaluations/**`\n\
             `evaluations` is homogeneous, so placement carries the kind `evaluation`\n"
        );
    }

    #[test]
    fn a_discriminator_carries_the_kind_on_a_heterogeneous_shelf() {
        let resolved = resolve(
            "docs/spec/check-layer.md",
            &facets("doc_type: design_spec\n"),
            &taxonomy(TAXONOMY),
        );
        assert_eq!(resolved.kind(), Some("design_spec"));
        assert!(resolved.span.is_some(), "a finding anchors at the facet");
    }

    #[test]
    fn a_missing_discriminator_stops_at_step_three_and_says_so() {
        let resolved = resolve(
            "docs/spec/check-layer.md",
            &facets("id: HW-SPEC-check-layer\n"),
            &taxonomy(TAXONOMY),
        );
        assert_eq!(
            resolved.outcome,
            Outcome::Untyped(Untyped::MissingDiscriminator {
                facet: "doc_type".into()
            })
        );
        // The derivation of a failure is what says which step to repair.
        assert!(resolved
            .explain()
            .starts_with("shelf `spec_series` matched"));
    }

    /// The spec_series shelf with a default kind, the form #2104 adds.
    fn defaulted() -> Taxonomy {
        taxonomy(&TAXONOMY.replace(
            "    kinds: [design_spec, decision_register]\n",
            "    kinds: [design_spec, decision_register]\n    default_kind: design_spec\n",
        ))
    }

    #[test]
    fn a_missing_discriminator_takes_the_shelf_default_kind() {
        let resolved = resolve(
            "docs/spec/check-layer.md",
            &facets("id: HW-SPEC-check-layer\n"),
            &defaulted(),
        );
        assert_eq!(resolved.kind(), Some("design_spec"));
        assert_eq!(
            resolved.explain(),
            "shelf `spec_series` matched on `docs/spec/**`\n\
             `spec_series` is heterogeneous and the document states no `doc_type`, \
             so the shelf's default kind `design_spec` applies\n"
        );
        assert!(
            resolved.span.is_none(),
            "no facet was read, so no facet anchors a finding"
        );
    }

    /// A stated discriminator still chooses among the shelf's kinds, so the
    /// default never stands in for a value the shelf does not admit.
    #[test]
    fn a_default_kind_never_hides_a_discriminator_the_shelf_does_not_admit() {
        let resolved = resolve(
            "docs/spec/check-layer.md",
            &facets("doc_type: reference\n"),
            &defaulted(),
        );
        assert!(
            matches!(
                resolved.outcome,
                Outcome::Untyped(Untyped::UnknownDiscriminator { .. })
            ),
            "{:?}",
            resolved.outcome
        );
        let stated = resolve(
            "docs/spec/register.md",
            &facets("doc_type: decision_register\n"),
            &defaulted(),
        );
        assert_eq!(stated.kind(), Some("decision_register"));
        let listed = resolve(
            "docs/spec/register.md",
            &facets("doc_type: [design_spec]\n"),
            &defaulted(),
        );
        assert_eq!(
            listed.outcome,
            Outcome::Untyped(Untyped::DiscriminatorNotAScalar {
                facet: "doc_type".into()
            })
        );
    }

    #[test]
    fn a_discriminator_the_shelf_does_not_admit_names_the_ones_it_does() {
        let resolved = resolve(
            "docs/spec/check-layer.md",
            &facets("doc_type: reference\n"),
            &taxonomy(TAXONOMY),
        );
        assert!(
            resolved
                .explain()
                .contains("not a kind this shelf admits (design_spec, decision_register)"),
            "{}",
            resolved.explain()
        );
    }

    #[test]
    fn a_path_outside_every_shelf_is_untyped_rather_than_an_error() {
        let resolved = resolve(
            "docs/w3id/README.md",
            &facets("id: x\n"),
            &taxonomy(TAXONOMY),
        );
        assert_eq!(resolved.outcome, Outcome::Untyped(Untyped::NoShelf));
        assert!(resolved.span.is_none(), "a path is not a span");
    }

    #[test]
    fn no_document_resolves_to_an_abstract_kind() {
        let source = TAXONOMY.replace("kind: evaluation", "kind: governed_document");
        let resolved = resolve(
            "docs/evaluations/naming-survey.md",
            &facets("id: x\n"),
            &taxonomy(&source),
        );
        assert_eq!(
            resolved.outcome,
            Outcome::Untyped(Untyped::AbstractKind {
                kind: "governed_document".into()
            })
        );
    }

    #[test]
    fn the_most_specific_shelf_wins_and_the_derivation_names_the_loser() {
        let source = format!("{TAXONOMY}  everything:\n    path: docs/**\n    homogeneous: true\n    kind: evaluation\n");
        let resolved = resolve(
            "docs/spec/check-layer.md",
            &facets("doc_type: design_spec\n"),
            &taxonomy(&source),
        );
        assert_eq!(resolved.kind(), Some("design_spec"));
        assert!(
            resolved.explain().contains("over everything"),
            "{}",
            resolved.explain()
        );
    }

    #[test]
    fn two_shelves_of_equal_specificity_are_a_tie_and_never_a_coin_flip() {
        let source = format!(
            "{TAXONOMY}  second_series:\n    path: docs/spec/**\n    homogeneous: true\n    kind: evaluation\n"
        );
        let resolved = resolve(
            "docs/spec/check-layer.md",
            &facets("doc_type: design_spec\n"),
            &taxonomy(&source),
        );
        assert_eq!(
            resolved.outcome,
            Outcome::Untyped(Untyped::AmbiguousShelf {
                shelves: vec!["second_series".into(), "spec_series".into()]
            })
        );
    }

    /// #2343: a literal segment beats a wildcard at the same position before
    /// the first `**`, so a shelf pair behind a leading `*` gives a path the
    /// same answer as the pair at the root, and never a tie.
    #[test]
    fn a_literal_segment_beats_a_wildcard_at_one_position_behind_a_leading_wildcard() {
        let pair = |prefix: &str| {
            taxonomy(&format!(
                "\
kinds:
  architecture: {{}}
  technical: {{}}
shelves:
  architecture:
    path: {prefix}specifications/architecture/**
    homogeneous: true
    kind: architecture
  technical:
    path: {prefix}specifications/*/technical.md
    homogeneous: true
    kind: technical
"
            ))
        };
        for (prefix, path) in [
            ("docs/", "docs/specifications/architecture/technical.md"),
            (
                "docs/*/",
                "docs/team/specifications/architecture/technical.md",
            ),
        ] {
            let taxonomy = pair(prefix);
            match shelf_for(path, &taxonomy) {
                ShelfMatch::Matched { shelf, step } => {
                    assert_eq!(shelf.name, "architecture", "{path}");
                    match step {
                        Step::ShelfMatched { beaten, .. } => {
                            assert_eq!(beaten, vec!["technical".to_string()], "{path}");
                        }
                        other => panic!("{path}: {other:?}"),
                    }
                }
                ShelfMatch::Stopped(stop) => panic!("{path}: {:?}", stop.reason),
            }
        }
    }
}
