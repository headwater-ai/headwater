// SPDX-License-Identifier: Apache-2.0
//! The placeholders a shelf `path` and `layout` may write that name no facet,
//! filled once at `resolve` into the lock (#2339).
//!
//! `{namespace}` writes the corpus namespace as the adopter's overlay declares
//! it, and `{namespace_lower}` writes its ASCII lower case. One overlay text can
//! then name the files of each corpus that adopts it by that corpus's own
//! prefix: `docs/decisions/{namespace_lower}-*.md` is `docs/decisions/acme-*.md`
//! under `namespace: ACME` and `docs/decisions/beta-*.md` under `namespace:
//! BETA`. The value is the corpus namespace and nothing else
//! ([`crate::namespace::corpus`]). A shelf can carry several kinds, and so
//! several identifier schemes, so a scheme's own namespace never reaches a
//! shelf.
//!
//! The fill writes the literal value into the resolved taxonomy, so the lock
//! carries `docs/decisions/acme-*.md` and no reader of a shelf path or layout
//! knows that a placeholder was ever there. Where the corpus declares no
//! namespace the fill leaves the placeholder in place, and the consumer's
//! reading of [`crate::rules`] refuses it with the one-line remedy. A publisher
//! has no corpus namespace by [HW-DR-0025], so [`crate::rules::publishable`]
//! reads a copy filled under [`DEFERRED_NAMESPACE`] and the package it writes
//! keeps the placeholder for each consumer to fill.
//!
//! The names are reserved in a shelf path: a whole `{namespace}` segment binds
//! no facet.
//!
//! [HW-DR-0025]: ../../../../docs/decisions/0025-q25-where-the-namespace-goes-in-an-identifier-and-who-declares-it.md

use crate::error::{ResolveError, ResolveErrorKind};
use headwater_yaml::{Entry, Mapping, Scalar, Spanned, Value};

/// The corpus namespace, as declared.
pub const NAMESPACE: &str = "namespace";
/// The corpus namespace in ASCII lower case.
pub const NAMESPACE_LOWER: &str = "namespace_lower";
/// Every placeholder name a shelf `path` or `layout` may write that binds no
/// facet.
pub const RESERVED: &[&str] = &[NAMESPACE, NAMESPACE_LOWER];

/// The shelf members the namespace names fill.
const MEMBERS: [&str; 2] = ["path", "layout"];

/// The namespace a publisher reads a pattern under when the package leaves the
/// namespace to its consumer.
///
/// One value for every scheme and every shelf, because a consumer that adopts
/// a package usually declares one namespace for all of them, and two patterns
/// that admit one string under one namespace are a defect of the package that
/// such a consumer meets at `resolve`. It is upper case and wholly literal, as
/// a declared namespace is.
pub(crate) const DEFERRED_NAMESPACE: &str = "NAMESPACE";

/// The characters a corpus namespace cannot hold when a shelf writes it,
/// because each one ends a path segment or means something in a pattern.
const NOT_IN_A_SEGMENT: [char; 8] = ['/', '\\', '*', '?', '[', ']', '{', '}'];

/// Whether `name` is a placeholder a shelf may write that binds no facet.
#[must_use]
pub fn is_reserved(name: &str) -> bool {
    RESERVED.contains(&name)
}

/// The values the reserved placeholders take.
#[derive(Clone, Copy, Debug)]
pub struct Placeholders<'a> {
    /// The corpus namespace, or `None` where the adopter's overlay declares
    /// none: a publisher, or a consumer that the rules then refuse.
    pub namespace: Option<&'a str>,
}

impl Placeholders<'static> {
    /// The values a publisher reads a package under.
    #[must_use]
    pub fn deferred() -> Self {
        Self {
            namespace: Some(DEFERRED_NAMESPACE),
        }
    }
}

/// `merged` with every reserved placeholder of every shelf `path` and `layout`
/// replaced by its value, or the refusals of the fill.
///
/// A reserved placeholder that carries a format specifier is refused, because
/// the value is text and takes no format. Where a shelf member writes the
/// namespace, a namespace that cannot sit inside one path segment is refused
/// and quoted. A placeholder whose value is `None` is left as written.
pub fn fill(merged: Mapping, with: &Placeholders<'_>) -> Result<Mapping, Vec<ResolveError>> {
    let mut errors = Vec::new();
    let entries = merged
        .entries()
        .iter()
        .map(|entry| {
            if entry.key.value != "shelves" {
                return entry.clone();
            }
            let Some(shelves) = entry.value.value.as_map() else {
                return entry.clone();
            };
            let filled = shelves
                .entries()
                .iter()
                .map(|shelf| fill_shelf(shelf, with, &mut errors))
                .collect();
            Entry {
                key: entry.key.clone(),
                value: Spanned::new(Value::Map(Mapping::new(filled)), entry.value.span),
            }
        })
        .collect();
    if errors.is_empty() {
        Ok(Mapping::new(entries))
    } else {
        Err(errors)
    }
}

fn fill_shelf(shelf: &Entry, with: &Placeholders<'_>, errors: &mut Vec<ResolveError>) -> Entry {
    let Some(body) = shelf.value.value.as_map() else {
        return shelf.clone();
    };
    let members = body
        .entries()
        .iter()
        .map(|member| {
            if !MEMBERS.contains(&member.key.value.as_str()) {
                return member.clone();
            }
            let Some(scalar) = member.value.value.as_scalar() else {
                return member.clone();
            };
            let at = format!("shelves.{}.{}", shelf.key.value, member.key.value);
            match fill_text(&scalar.text, &at, with) {
                Ok(Some(text)) => Entry {
                    key: member.key.clone(),
                    value: Spanned::new(
                        Value::Scalar(Scalar {
                            text,
                            ..scalar.clone()
                        }),
                        member.value.span,
                    ),
                },
                Ok(None) => member.clone(),
                Err(error) => {
                    errors.push(error);
                    member.clone()
                }
            }
        })
        .collect();
    Entry {
        key: shelf.key.clone(),
        value: Spanned::new(Value::Map(Mapping::new(members)), shelf.value.span),
    }
}

/// `text` with its reserved placeholders filled, `None` where it writes none
/// or their value is absent, or the refusal raised at `at`.
fn fill_text(
    text: &str,
    at: &str,
    with: &Placeholders<'_>,
) -> Result<Option<String>, ResolveError> {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    let mut wrote = false;
    while let Some(open) = rest.find('{') {
        let Some(close) = rest[open..].find('}').map(|close| open + close) else {
            break;
        };
        let inside = &rest[open + 1..close];
        let (name, specifier) = match inside.split_once(':') {
            Some((name, specifier)) => (name, Some(specifier)),
            None => (inside, None),
        };
        out.push_str(&rest[..open]);
        if is_reserved(name) {
            if specifier.is_some() {
                return Err(refusal(
                    at,
                    format!(
                        "writes `{{{inside}}}` in `{text}`, and `{{{name}}}` takes no format \
                         specifier: it writes the corpus namespace as text. Write `{{{name}}}`"
                    ),
                ));
            }
            let Some(namespace) = with.namespace else {
                return Ok(None);
            };
            if !fits_a_segment(namespace) {
                return Err(refusal(
                    at,
                    format!(
                        "writes `{{{name}}}` in `{text}`, and the corpus namespace `{namespace}` \
                         cannot sit inside one path segment. A namespace a shelf writes holds \
                         no `/`, `\\`, `*`, `?`, `[`, `]`, `{{`, `}}` or white space, and is not \
                         `.` or `..`"
                    ),
                ));
            }
            if name == NAMESPACE_LOWER {
                out.push_str(&namespace.to_ascii_lowercase());
            } else {
                out.push_str(namespace);
            }
            wrote = true;
        } else {
            out.push_str(&rest[open..=close]);
        }
        rest = &rest[close + 1..];
    }
    out.push_str(rest);
    Ok(wrote.then_some(out))
}

/// Whether `namespace` can be written inside one path segment.
fn fits_a_segment(namespace: &str) -> bool {
    namespace != "."
        && namespace != ".."
        && !namespace
            .chars()
            .any(|c| c.is_whitespace() || NOT_IN_A_SEGMENT.contains(&c))
}

fn refusal(at: &str, message: String) -> ResolveError {
    ResolveError::new(
        ResolveErrorKind::Invalid {
            rule: "shelf placeholders",
            message,
        },
        "the resolved taxonomy",
        at,
        headwater_yaml::Span::default(),
    )
}
