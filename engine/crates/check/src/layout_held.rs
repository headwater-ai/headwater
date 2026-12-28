// SPDX-License-Identifier: Apache-2.0
//! A file name against the layout of its shelf, generated from the shelves
//! that declare one (#2372).
//!
//! A shelf `layout` names the file `headwater new` writes:
//! `acme-{seq:04d}-{slug}.md` gives `acme-0097-pick-a-queue.md` to the
//! decision `ACME-DR-0097`. A file made by hand, or renamed later, could carry
//! another number, another width or another alphabet, and nothing read the
//! layout after birth. A file that carries `0098` and holds `ACME-DR-0097`
//! then leads `headwater new` to write a second file that carries `0098`.
//! [HW-DR-0178](../../../../docs/decisions/0178-a-shelf-layout-is-held-where-a-control-asks-and-the-slug-is-free-after-birth.md)
//! decides what this rule holds.
//!
//! # What a name is held to
//!
//! Each placeholder of the layout but `{slug}` takes the value `headwater new`
//! would give it, from the sources `new` reads, in its order: a facet the
//! document carries, then the folder of a facet the shelf path binds
//! ([`DocumentView::resolved`] holds both, in that order), then for `{seq}`
//! the sequence of the document's identifier, read through the scheme of the
//! document's own kind. The value is padded as the layout pads it, so `12345`
//! under `04d` is `12345`.
//!
//! `{slug}` is held to its shape alone: the alphabet that
//! [`headwater_meta::layout::slugify`] writes. It is never compared with the
//! title. The slug is free after birth, and a title that changes later is not
//! a defect of the name.
//!
//! A placeholder with no value (no identifier, an identifier the scheme does
//! not read, a facet that is absent) is held to its shape, and a `0Nd`
//! specifier still asks for at least N digits there.
//! `identifier.pattern.not_met` and `facet.required.missing` own the defect of
//! the missing value.
//!
//! A layout that holds `/` names folders too. It is held against the same
//! number of trailing segments of the path, so the folders above the layout
//! are the shelf's to judge and not this rule's.
//!
//! # What makes no instance
//!
//! - A shelf with no layout.
//! - A layout that writes the slug and an extension and nothing else, such as
//!   `{slug}.md`. Its only part is the free slug, so it states nothing to
//!   hold. `acme-{slug}.md` does state something: a prefix.
//! - A shelf whose path ends in a literal file name (`**/SKILL.md`), where
//!   `headwater new` does not read the layout, because the path fixes the
//!   name.
//!
//! A generated file is excluded before any rule sees it. A file outside a
//! literal prefix of the shelf path (`acme-*.md`) is on no shelf, and it is
//! `census.document.untyped`'s, not this rule's.
//!
//! # Off by default
//!
//! The rule is in [`crate::OPT_IN`]: it runs only where a control names it
//! (HW-DR-0148). A finding is a warning, and a `blocking` control makes it fail
//! a strict run.
//!
//! # No patch
//!
//! A name and a value that disagree have two remedies: rename the file and
//! point its links at the new name, or correct the value. Which is right is a
//! judgment, and a rename moves every inbound link, so the finding names both
//! and writes neither.

use crate::finding::{at, Finding, Severity};
use crate::instance::Outcome;
use crate::scope::{DocumentCheck, DocumentView};
use crate::shape::Shape;
use headwater_census::resolve::{shelf_for, ShelfMatch};
use headwater_census::shelves::{Shelf, ShelfBody, Taxonomy};
use headwater_meta::identifier::Template;
use headwater_meta::layout::{self, Hold, Segment};
use std::collections::BTreeSet;

pub const RULE: &str = "shelf.layout.not_met";

const OFF_SHELF: &str = "no one shelf claims the document's path, so no layout names it";

const NOTHING_TO_HOLD: &str =
    "the document's shelf declares no layout that states more than a free slug";

/// The check, generated from the shelves that declare a layout.
pub struct LayoutHeld {
    /// Every shelf of the taxonomy, because the shelf that wins a path can be
    /// one with no layout.
    shelves: Taxonomy,
    /// Every kind a shelf with a layout to hold can carry. The instances.
    kinds: BTreeSet<String>,
    /// Each kind that mints under a scheme, with that scheme's template.
    schemes: Vec<(String, Template)>,
    /// The front-matter key an identifier is read from.
    facet: String,
}

/// Whether `shelf` declares a layout this rule holds a name to, and the
/// layout where it does.
fn held(shelf: &Shelf) -> Option<&str> {
    let layout = shelf.layout.as_deref()?;
    // The last segment stands below every corpus root, so the members of a
    // path agree on it.
    let fixes_the_name = shelf.path.members().iter().any(|member| {
        let last = member.source().rsplit('/').next().unwrap_or("");
        !last.contains(['*', '?', '[', '{'])
    });
    if fixes_the_name {
        return None;
    }
    // The slug and an extension, or the slug alone: nothing but a free part.
    let slug_only = match layout::segments(layout).as_slice() {
        [Segment::Placeholder { key: "slug", .. }] => true,
        [Segment::Placeholder { key: "slug", .. }, Segment::Literal(extension)] => {
            extension.starts_with('.') && !extension.contains('/')
        }
        _ => false,
    };
    if slug_only {
        return None;
    }
    Some(layout)
}

impl LayoutHeld {
    /// The generation step, in full.
    pub fn over(taxonomy: &Taxonomy, shape: &Shape, facet: &str) -> Self {
        let mut kinds = BTreeSet::new();
        for shelf in &taxonomy.shelves {
            if held(shelf).is_none() {
                continue;
            }
            match &shelf.body {
                ShelfBody::Homogeneous { kind } => {
                    kinds.insert(kind.clone());
                }
                ShelfBody::Heterogeneous { kinds: carried, .. } => {
                    kinds.extend(carried.iter().cloned());
                }
            }
        }
        let schemes = kinds
            .iter()
            .filter_map(|kind| {
                let scheme = shape.identifier_scheme_of(kind)?;
                let template = Template::parse(&scheme.pattern, &scheme.namespace).ok()?;
                Some((kind.clone(), template))
            })
            .collect();
        LayoutHeld {
            shelves: Taxonomy {
                shelves: taxonomy.shelves.clone(),
                kinds: Vec::new(),
                root_facets: Vec::new(),
            },
            kinds,
            schemes,
            facet: facet.to_string(),
        }
    }

    /// The sequence the document's identifier carries, read through the
    /// scheme of its kind, with the identifier it was read from.
    fn sequence(&self, view: &DocumentView<'_>) -> Option<(String, u64)> {
        let (_, template) = self.schemes.iter().find(|(kind, _)| kind == view.kind())?;
        let scalar = view.facets().get(&self.facet)?.value.as_scalar()?;
        let identifier = scalar.text.trim();
        let sequence = template.sequence_of(identifier)?;
        Some((identifier.to_string(), sequence))
    }
}

/// Where the value of one placeholder came from, for the message.
enum Source {
    Identifier(String),
    Facet(String),
    Folder,
}

impl DocumentCheck for LayoutHeld {
    const RULE: &'static str = self::RULE;
    /// The first edition of this rule.
    ///
    /// Raise the rule version when a rule's behavior changes.
    const VERSION: u32 = 1;

    fn instantiates(&self, kind: &str) -> bool {
        self.kinds.contains(kind)
    }

    fn evaluate(&self, view: &DocumentView<'_>) -> Outcome {
        let ShelfMatch::Matched { shelf, .. } = shelf_for(view.path(), &self.shelves) else {
            return Outcome::Skipped(OFF_SHELF.to_string());
        };
        let Some(layout) = held(shelf) else {
            return Outcome::Skipped(NOTHING_TO_HOLD.to_string());
        };
        let name = layout::tail(view.path(), layout::depth(layout));
        let sequence = self.sequence(view);
        // The value of each placeholder but the slug, with where it came from.
        let value = |key: &str| -> Option<(String, Source)> {
            if let Some(scalar) = view.resolved().get(key).and_then(|e| e.value.as_scalar()) {
                let source = match view.facets().get(key) {
                    Some(_) => Source::Facet(key.to_string()),
                    None => Source::Folder,
                };
                return Some((scalar.text.trim().to_string(), source));
            }
            match (key, &sequence) {
                ("seq", Some((identifier, number))) => {
                    Some((number.to_string(), Source::Identifier(identifier.clone())))
                }
                _ => None,
            }
        };
        let hold = |key: &str| match key {
            "slug" => Hold::Slug,
            _ => match value(key) {
                Some((text, _)) => Hold::Value(text),
                None => Hold::Open,
            },
        };
        if layout::matches(layout, name, hold).is_some() {
            return Outcome::Passed;
        }

        let expected = layout::render_layout(layout, |key| match key {
            "slug" => Some("<slug>".to_string()),
            _ => Some(match value(key) {
                Some((text, _)) => text,
                None => format!("{{{key}}}"),
            }),
        })
        .unwrap_or_else(|_| layout.to_string());

        // The cause: read the name with every part but the slug open to any
        // text, and say which part carries what.
        let mut causes = Vec::new();
        let mut repairs =
            vec!["rename the file to that form and point its links at the new name".to_string()];
        let loose = layout::matches(layout, name, |key| match key {
            "slug" => Hold::Slug,
            _ => Hold::Any,
        });
        for (key, specifier, text) in loose.iter().flatten() {
            let written = match specifier {
                Some(specifier) => format!("{{{key}:{specifier}}}"),
                None => format!("{{{key}}}"),
            };
            match value(key) {
                Some((want, source)) => {
                    let want = layout::pad(&want, *specifier);
                    if want == *text {
                        continue;
                    }
                    let (gives, repair) = match source {
                        Source::Identifier(id) => (
                            format!("the identifier `{id}`"),
                            "correct the identifier".to_string(),
                        ),
                        Source::Facet(facet) => (
                            format!("the facet `{facet}`"),
                            format!("correct the value of `{facet}`"),
                        ),
                        Source::Folder => (
                            "the folder".to_string(),
                            "move the file under the folder its name gives".to_string(),
                        ),
                    };
                    causes.push(format!(
                        "`{name}` carries `{text}` for `{written}`, and {gives} gives `{want}`"
                    ));
                    if !repairs.contains(&repair) {
                        repairs.push(repair);
                    }
                }
                None => {
                    if let Some(width) = layout::width(*specifier) {
                        if text.len() < width || !text.bytes().all(|b| b.is_ascii_digit()) {
                            causes.push(format!(
                                "`{name}` carries `{text}` for `{written}`, which is at least {width} digits"
                            ));
                        }
                    }
                }
            }
        }
        if causes.is_empty() {
            causes.push(format!(
                "`{name}` does not have the shape of its layout. Each literal part is written as the \
                 layout writes it, and `{{slug}}` is runs of lower-case ASCII letters and digits \
                 joined by one hyphen"
            ));
        }
        let (line, column) = at(None);
        Outcome::failed_with(Finding {
            rule: self::RULE,
            severity: Severity::Warn,
            obligation: None,
            path: view.path().to_string(),
            line,
            column,
            message: format!(
                "{}. The layout `{layout}` of the shelf `{}` writes `{expected}`",
                causes.join(". "),
                shelf.name
            ),
            remediation: repairs.join(", or "),
            patch: None,
        })
    }
}
