// SPDX-License-Identifier: Apache-2.0
//! The corpus namespace: one `namespace:` at the top of the adopter's overlay,
//! copied into every identifier scheme that leaves its own unset (#2029).
//!
//! [HW-DR-0025] rules that a published source declares no namespace and that
//! the corpus that adopts it declares one in its overlay. Before this key the
//! overlay could only declare one scheme at a time, so an adopter who selected
//! bundles met one refusal for each scheme they brought, each asking for the
//! same value. The key answers every such scheme with one line, and it keeps
//! the ruling: only the adopter's overlay may carry it.
//!
//! The fill is not an overlay operation. It writes no address, takes no part in
//! confluence and founds nothing, and it runs after the merge, so a scheme an
//! overlay adds is covered as well as one a package declares. A scheme that
//! states its own namespace keeps it, the empty string included, which the
//! consumer's reading of [`crate::rules`] still refuses as naming nobody.
//!
//! [HW-DR-0025]: ../../../../docs/decisions/0025-q25-where-the-namespace-goes-in-an-identifier-and-who-declares-it.md

use crate::error::{ResolveError, ResolveErrorKind};
use crate::source::{Role, Source};
use headwater_yaml::{Entry, Mapping, Spanned, Value};

/// The top-level overlay key this module reads.
pub const KEY: &str = "namespace";

/// The corpus namespace the adopter's overlay declares, or a refusal.
///
/// A source that is not the adopter's overlay is refused for carrying the key:
/// a bundle, an assembly's glue overlay, and every source of a publisher's
/// maximal resolve. So is an adopter's empty string, because every scheme it
/// covered would then be refused one at a time for a value written once.
pub fn corpus(sources: &[Source]) -> Result<Option<Spanned<Value>>, Vec<ResolveError>> {
    let mut found = None;
    let mut errors = Vec::new();
    for source in sources.iter().filter(|source| source.role == Role::Overlay) {
        let Some(entry) = source
            .root
            .value
            .as_map()
            .and_then(|map| map.entry(KEY))
        else {
            continue;
        };
        if !source.adopter {
            errors.push(ResolveError::new(
                ResolveErrorKind::SourceRefused(
                    "declares a corpus namespace, and only the overlay of the corpus that adopts \
                     a package can declare one. HW-DR-0025: a published source declares no \
                     namespace, and the corpus that adopts it declares one in its overlay"
                        .to_string(),
                ),
                &source.name,
                KEY,
                entry.key.span,
            ));
            continue;
        }
        let empty = entry
            .value
            .value
            .as_scalar()
            .is_some_and(|scalar| scalar.text.is_empty());
        if empty {
            errors.push(ResolveError::new(
                ResolveErrorKind::SourceRefused(
                    "is the empty string, which names nobody. Write the prefix that tells this \
                     corpus's identifiers from another corpus's, or remove the line"
                        .to_string(),
                ),
                &source.name,
                KEY,
                entry.value.span,
            ));
            continue;
        }
        found = Some(entry.value.clone());
    }
    if errors.is_empty() {
        Ok(found)
    } else {
        Err(errors)
    }
}

/// `merged` with `namespace` copied into every identifier scheme that states
/// none of its own.
#[must_use]
pub fn fill(merged: Mapping, namespace: &Spanned<Value>) -> Mapping {
    let entries = merged
        .entries()
        .iter()
        .map(|entry| {
            if entry.key.value != "identifier_schemes" {
                return entry.clone();
            }
            let Some(schemes) = entry.value.value.as_map() else {
                return entry.clone();
            };
            let filled = schemes
                .entries()
                .iter()
                .map(|scheme| match scheme.value.value.as_map() {
                    Some(body) if body.entry(KEY).is_none() => {
                        let mut members = body.entries().to_vec();
                        members.push(Entry {
                            key: Spanned::new(KEY.to_string(), namespace.span),
                            value: namespace.clone(),
                        });
                        Entry {
                            key: scheme.key.clone(),
                            value: Spanned::new(
                                Value::Map(Mapping::new(members)),
                                scheme.value.span,
                            ),
                        }
                    }
                    _ => scheme.clone(),
                })
                .collect();
            Entry {
                key: entry.key.clone(),
                value: Spanned::new(Value::Map(Mapping::new(filled)), entry.value.span),
            }
        })
        .collect();
    Mapping::new(entries)
}
