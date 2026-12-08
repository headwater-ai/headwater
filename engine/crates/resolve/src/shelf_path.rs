// SPDX-License-Identifier: Apache-2.0
//! The one place that turns a declared shelf path into the path the lock
//! records ([HW-DR-0146](../../../../docs/decisions/0146-a-shelf-path-that-opens-with-root-is-read-from-the-corpus-root.md)).
//!
//! A shelf path is matched against the repository-relative path of a file. A
//! taxonomy that several repositories share cannot know where each one keeps
//! its corpus, so a shelf path may open with the segment `{root}`, and
//! [`fill`] replaces that segment with the corpus root of the consumer that
//! resolves it. `{root}/proposals/**` is `docs/proposals/**` under
//! `corpus.root: docs` and `proposals/**` under `corpus.root: .`. A path that
//! does not open with `{root}` is returned byte for byte.
//!
//! The fill runs inside the resolution, after the merge and the corpus
//! namespace fill, and before the references resolve. So every reader of a
//! shelf path downstream, the determinism rule and the census tie included,
//! reads the filled path and never sees a placeholder.
//!
//! **The readings.** A consumer passes its corpus roots. A publisher passes
//! none, so `{root}` stays in the published package and each consumer fills
//! its own. [`crate::rules::publishable`] reads a copy filled under
//! [`Placeholders::deferred`], one literal segment `ROOT`, as it reads a
//! pattern under a deferred namespace.
//!
//! **Several roots are refused.** A lock's shelf path is one string, and one
//! declared shelf under two roots needs two. The refusal names the remedy: an
//! override of that shelf's path, in the consumer's overlay, with one
//! repository-relative path.
//!
//! The names below are the seam that a fill of `{namespace}` in a shelf path
//! extends ([#2339](https://github.com/headwater-ai/headwater/issues/2339)):
//! a constant and an entry in [`RESERVED`], a member of [`Placeholders`] and of
//! [`Filled`], and a member in `MEMBERS` where the placeholder is read.

use crate::error::{ResolveError, ResolveErrorKind};
use headwater_yaml::{Entry, Mapping, Scalar, Span, Spanned, Value};
use std::sync::LazyLock;

/// The placeholder that stands for the corpus root.
pub const ROOT: &str = "root";

/// Every placeholder name that the fill owns. A whole `{name}` segment of a
/// shelf path binds the facet `name`, except where `name` is one of these.
pub const RESERVED: &[&str] = &[ROOT];

/// Whether `name` is a placeholder the fill owns, and so never a facet binding.
#[must_use]
pub fn is_reserved(name: &str) -> bool {
    RESERVED.contains(&name)
}

/// The members of a shelf the fill reads.
const MEMBERS: &[&str] = &["path"];

/// The root a publisher reads a `{root}` shelf under. Upper case and wholly
/// literal, as [`crate::rules`] reads a deferred namespace.
pub const DEFERRED_ROOT: &str = "ROOT";

static DEFERRED_ROOTS: LazyLock<Vec<String>> = LazyLock::new(|| vec![DEFERRED_ROOT.to_string()]);

/// The values the fill writes.
#[derive(Clone, Copy, Debug, Default)]
pub struct Placeholders<'a> {
    /// The corpus roots, or `None` where no consumer declaration was read,
    /// which is the publisher's reading: `{root}` then stays in place.
    pub roots: Option<&'a [String]>,
}

impl Placeholders<'static> {
    /// The publisher's validation reading: one deferred root, `ROOT`.
    #[must_use]
    pub fn deferred() -> Self {
        Self {
            roots: Some(DEFERRED_ROOTS.as_slice()),
        }
    }
}

/// What the fill wrote.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Filled {
    /// Whether at least one shelf path held `{root}` and was filled.
    pub roots: bool,
}

/// `merged` with every placeholder of every shelf path filled from `with`.
///
/// # Errors
///
/// A `{root}` anywhere but the whole first segment, a `{root}` with no segment
/// after it, and a `{root}` shelf under more than one corpus root. Each
/// refusal is at `shelves.<name>.path`, raised against the resolved taxonomy,
/// and [`crate::resolve`] names the source that wrote the path.
pub fn fill(
    merged: Mapping,
    with: &Placeholders<'_>,
) -> Result<(Mapping, Filled), Vec<ResolveError>> {
    let mut filled = Filled::default();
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
            let shelves = shelves
                .entries()
                .iter()
                .map(|shelf| {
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
                            match path(&scalar.text, with, &at) {
                                Ok(None) => member.clone(),
                                Ok(Some(text)) => {
                                    filled.roots = true;
                                    Entry {
                                        key: member.key.clone(),
                                        value: Spanned::new(
                                            Value::Scalar(Scalar {
                                                text,
                                                style: scalar.style,
                                            }),
                                            member.value.span,
                                        ),
                                    }
                                }
                                Err(error) => {
                                    errors.push(*error);
                                    member.clone()
                                }
                            }
                        })
                        .collect();
                    Entry {
                        key: shelf.key.clone(),
                        value: Spanned::new(Value::Map(Mapping::new(members)), shelf.value.span),
                    }
                })
                .collect();
            Entry {
                key: entry.key.clone(),
                value: Spanned::new(Value::Map(Mapping::new(shelves)), entry.value.span),
            }
        })
        .collect();
    if errors.is_empty() {
        Ok((Mapping::new(entries), filled))
    } else {
        Err(errors)
    }
}

/// One shelf path filled: `Ok(None)` where it holds no `{root}`.
/// The refusal is boxed, because a `ResolveError` is large and this returns
/// one for each shelf path.
fn path(
    text: &str,
    with: &Placeholders<'_>,
    at: &str,
) -> Result<Option<String>, Box<ResolveError>> {
    let placeholder = format!("{{{ROOT}}}");
    if !text.contains(&placeholder) {
        return Ok(None);
    }
    let segments: Vec<&str> = text.split('/').collect();
    let misplaced = segments.iter().enumerate().any(|(index, segment)| {
        segment.contains(&placeholder) && (index > 0 || *segment != placeholder)
    });
    if misplaced {
        return Err(refusal(
            at,
            format!(
                "cannot be read: `{text}` writes `{placeholder}` where it is not the whole first \
                 segment. `{placeholder}` stands for the corpus root, so it opens a shelf path \
                 and nothing comes before it, as in `{placeholder}/proposals/**`"
            ),
        ));
    }
    let rest = &segments[1..];
    if rest.iter().all(|segment| segment.is_empty()) {
        return Err(refusal(
            at,
            format!(
                "cannot be read: `{text}` is the corpus root and nothing under it. Write the \
                 segments under the root after `{placeholder}`, as in `{placeholder}/proposals/**`"
            ),
        ));
    }
    let Some(roots) = with.roots else {
        return Ok(None);
    };
    let root = match roots {
        [] => return Ok(None),
        [one] => one,
        several => {
            return Err(refusal(
                at,
                format!(
                    "`{text}` is read from the corpus root, and the corpus declares {} roots \
                     ({}), so one shelf path would stand for {} paths. Override this shelf's \
                     `path` in the overlay with one repository-relative path, which reads from \
                     the repository root",
                    several.len(),
                    several
                        .iter()
                        .map(|root| format!("`{root}`"))
                        .collect::<Vec<_>>()
                        .join(", "),
                    several.len()
                ),
            ));
        }
    };
    let mut out: Vec<&str> = crate::roots::segments(root);
    out.extend(rest.iter().copied());
    Ok(Some(out.join("/")))
}

fn refusal(at: &str, message: String) -> Box<ResolveError> {
    Box::new(ResolveError::new(
        ResolveErrorKind::Invalid {
            rule: "determinism",
            message,
        },
        "the resolved taxonomy",
        at,
        Span::default(),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn roots(list: &[&str]) -> Vec<String> {
        list.iter().map(|root| (*root).to_string()).collect()
    }

    fn one(text: &str, list: &[&str]) -> Result<Option<String>, Box<ResolveError>> {
        let list = roots(list);
        path(text, &Placeholders { roots: Some(&list) }, "shelves.s.path")
    }

    #[test]
    fn the_root_segment_is_replaced_by_the_normalized_root() {
        assert_eq!(
            one("{root}/proposals/**", &["docs"]).unwrap().as_deref(),
            Some("docs/proposals/**")
        );
        assert_eq!(
            one("{root}/proposals/**", &["./docs/planner/"])
                .unwrap()
                .as_deref(),
            Some("docs/planner/proposals/**")
        );
        assert_eq!(
            one("{root}/proposals/**", &["."]).unwrap().as_deref(),
            Some("proposals/**")
        );
        assert_eq!(
            one("{root}/design/{domain}/**", &["doc/engineering"])
                .unwrap()
                .as_deref(),
            Some("doc/engineering/design/{domain}/**")
        );
    }

    #[test]
    fn a_path_without_the_root_segment_is_untouched() {
        assert_eq!(one("docs/proposals/**", &["docs/planner"]).unwrap(), None);
        assert_eq!(one("docs/{domain}/**", &["docs"]).unwrap(), None);
    }

    #[test]
    fn a_misplaced_or_bare_root_is_refused_in_every_reading() {
        for text in ["docs/{root}/x/**", "x{root}/y/**", "{root}", "{root}/"] {
            assert!(one(text, &["docs"]).is_err(), "{text}");
            assert!(path(text, &Placeholders::default(), "a").is_err(), "{text}");
        }
    }

    #[test]
    fn several_roots_are_refused_and_no_roots_leave_the_placeholder() {
        let error = one("{root}/proposals/**", &["docs", "svc/b/docs"]).unwrap_err();
        assert!(
            error.to_string().contains("Override this shelf's `path`"),
            "{error}"
        );
        assert_eq!(
            path("{root}/p/**", &Placeholders::default(), "a").unwrap(),
            None
        );
        assert_eq!(
            path("{root}/p/**", &Placeholders::deferred(), "a")
                .unwrap()
                .as_deref(),
            Some("ROOT/p/**")
        );
    }
}
