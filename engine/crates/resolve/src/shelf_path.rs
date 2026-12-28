// SPDX-License-Identifier: Apache-2.0
//! The placeholders a shelf `path` and `layout` and a projection `output` may
//! write that name no facet, filled once at `resolve` into the lock: the corpus
//! namespace (#2339), which a shelf alone writes, and the corpus root ([HW-DR-0146](../../../../docs/decisions/0146-a-shelf-path-that-opens-with-root-is-read-from-the-corpus-root.md), #2340).
//!
//! **The namespace.** `{namespace}` writes the corpus namespace as the
//! adopter's declaration or overlay states it, and `{namespace_lower}` writes its ASCII
//! lower case. One overlay text can then name the files of each corpus that
//! adopts it by that corpus's own prefix: `docs/decisions/{namespace_lower}-*.md`
//! is `docs/decisions/acme-*.md` under `namespace: ACME` and
//! `docs/decisions/beta-*.md` under `namespace: BETA`. The value is the corpus
//! namespace and nothing else ([`crate::namespace::corpus`]). A shelf can carry
//! several kinds, and so several identifier schemes, so a scheme's own
//! namespace never reaches a shelf. Where the corpus declares no namespace the
//! fill leaves the placeholder in place, and the consumer's reading of
//! [`crate::rules`] refuses it with the one-line remedy. A publisher has no
//! corpus namespace by [HW-DR-0025], so [`crate::rules::publishable`] reads a
//! copy filled under [`DEFERRED_NAMESPACE`] and the package it writes keeps
//! the placeholder for each consumer to fill.
//!
//! **The root.** A shelf path is matched against the repository-relative path
//! of a file. A taxonomy that several repositories share cannot know where
//! each one keeps its corpus, so a shelf path may open with the segment
//! `{root}`, and [`fill`] replaces that segment with the corpus root of the
//! consumer that resolves it. `{root}/proposals/**` is `docs/proposals/**`
//! under `corpus.root: docs` and `proposals/**` under `corpus.root: .`. A
//! path that does not open with `{root}` keeps its meaning. A publisher passes
//! no roots, so `{root}` stays in the published package, and
//! [`crate::rules::publishable`] reads a copy filled under one literal segment
//! ([`Reading::Deferred`]). A layout names a file under its shelf, so it never
//! writes `{root}`.
//!
//! **Several roots.** `{root}` stands for each of them
//! ([HW-DR-0207](../../../../docs/decisions/0207-a-root-shelf-path-stands-for-each-corpus-root.md), #2842).
//! One declared shelf stays one shelf by name, and its `path` in the lock is
//! a list with one member for each root, in declaration order. Under one root
//! it is the string it always was. No author writes the list: the meta-schema
//! keeps `path` a string, so [`fill`] leaves a `{root}` path in place under
//! several roots, and [`expand`] writes the list after the resolved tree has
//! been held to the meta-schema. [`paths`] is how every reader of the resolved
//! tree in this crate and in `headwater-generate` takes a `path` of either
//! shape.
//!
//! **An output.** A projection output opens with `{root}`, the one corpus root,
//! or with `{root:<id>}`, the root that has that identifier (HW-DR-0207). An
//! output is one path, so `{root}` is refused in it under several roots, and
//! nothing about it waits for [`expand`]. A shelf path takes no `{root:<id>}`,
//! because a publisher has no roots and cannot tell a tie from two roots.
//!
//! **A facet.** A facet with `value_from: root` takes the identifier of the
//! corpus root of the document (HW-DR-0207). [`fill`] refuses it where the roots
//! have no identifier, and [`give`] writes the identifiers and their paths into
//! the facet, on the terms of [`expand`]: after the resolved tree has been held
//! to the meta-schema, which gives no source the member.
//!
//! The fill writes the literal value into the resolved taxonomy, so the lock
//! carries `docs/decisions/acme-*.md` and no reader of a shelf path or layout
//! knows that a placeholder was ever there. It runs after the merge and the
//! corpus namespace fill, and before the rules, so the determinism rule and
//! the census tie read the filled path.
//!
//! The names are reserved: a whole `{namespace}` or `{root}` segment binds no
//! facet, and no facet takes one of these names.
//!
//! [HW-DR-0025]: ../../../../docs/decisions/0025-q25-where-the-namespace-goes-in-an-identifier-and-who-declares-it.md

use crate::error::{ResolveError, ResolveErrorKind};
use crate::roots::{self, under, Fault, Named};
use headwater_yaml::{Entry, Mapping, Scalar, Span, Spanned, Value};

/// The corpus namespace, as declared.
pub const NAMESPACE: &str = "namespace";
/// The corpus namespace in ASCII lower case.
pub const NAMESPACE_LOWER: &str = "namespace_lower";
/// The corpus root, as the whole first segment of a shelf path.
pub const ROOT: &str = "root";
/// Every placeholder name a shelf `path` or `layout` may write that binds no
/// facet.
pub const RESERVED: &[&str] = &[NAMESPACE, NAMESPACE_LOWER, ROOT];

/// The member of a facet that says where its value comes from, and `root` is
/// its one value.
pub const VALUE_FROM: &str = "value_from";

/// The shelf members the fill reads.
pub(crate) const MEMBERS: [&str; 2] = ["path", "layout"];

/// The namespace a publisher reads a pattern under when the package leaves the
/// namespace to its consumer.
///
/// One value for every scheme and every shelf, because a consumer that adopts
/// a package usually declares one namespace for all of them, and two patterns
/// that admit one string under one namespace are a defect of the package that
/// such a consumer meets at `resolve`. It is upper case and wholly literal, as
/// a declared namespace is.
pub(crate) const DEFERRED_NAMESPACE: &str = "NAMESPACE";

/// The root a publisher reads `{root}` under. Upper case and wholly literal, as
/// [`DEFERRED_NAMESPACE`] is. `{root:<id>}` is this and the identifier, so that
/// two identifiers are two folders.
const DEFERRED_ROOT: &str = "ROOT";

/// The characters a corpus namespace cannot hold when a shelf writes it,
/// because each one ends a path segment or means something in a pattern.
const NOT_IN_A_SEGMENT: [char; 8] = ['/', '\\', '*', '?', '[', ']', '{', '}'];

/// Whether `name` is a placeholder a shelf may write that binds no facet.
#[must_use]
pub fn is_reserved(name: &str) -> bool {
    RESERVED.contains(&name)
}

/// Whether `name` is one of the two placeholders that write the namespace.
#[must_use]
pub fn is_namespace(name: &str) -> bool {
    name == NAMESPACE || name == NAMESPACE_LOWER
}

/// The values the reserved placeholders take.
#[derive(Clone, Copy, Debug, Default)]
pub struct Placeholders<'a> {
    /// The corpus namespace, or `None` where the adopter declares
    /// none: a publisher, or a consumer that the rules then refuse.
    pub namespace: Option<&'a str>,
    /// What the root placeholder stands for.
    pub roots: Reading<'a>,
}

/// What `{root}` and `{root:<id>}` stand for in one fill.
#[derive(Clone, Copy, Debug, Default)]
pub enum Reading<'a> {
    /// No consumer declaration was read, so each placeholder stays in place.
    #[default]
    Kept,
    /// The publisher's check of its own package, under literal folders that no
    /// consumer has.
    Deferred,
    /// The corpus roots of a consumer.
    Declared(Named<'a>),
}

impl Placeholders<'static> {
    /// The values a publisher reads a package under.
    #[must_use]
    pub fn deferred() -> Self {
        Self {
            namespace: Some(DEFERRED_NAMESPACE),
            roots: Reading::Deferred,
        }
    }
}

/// What the fill wrote.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Filled {
    /// Whether at least one shelf path, output or facet took a corpus root.
    pub roots: bool,
}

/// `merged` with every reserved placeholder of every shelf `path` and `layout`,
/// and the root of every projection `output`, replaced by its value, or the
/// refusals of the fill.
///
/// # Errors
///
/// A namespace placeholder that carries a format specifier, and a namespace
/// that cannot sit inside one path segment where a shelf writes it. A `{root}`
/// anywhere but the whole first segment of a path, a `{root}` with no segment
/// after it, and a `{root}` in a layout. A `{root:<id>}` in a shelf. An output
/// that no one root fills ([`output`]). A facet that takes its value from a root
/// that has no identifier. Each refusal is at `shelves.<name>.<member>`, at
/// `projections.<i>.output` or at `facets.<name>.value_from`, raised against the
/// resolved taxonomy, and [`crate::resolve`] names the source that wrote it. A placeholder whose value
/// is `None` is left as written, and so is a `{root}` that stands for several
/// roots, which [`expand`] writes.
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
            if let ("projections", Some(items)) =
                (entry.key.value.as_str(), entry.value.value.as_seq())
            {
                let items = items
                    .iter()
                    .enumerate()
                    .map(|(index, item)| {
                        fill_projection(index, item, with, &mut filled, &mut errors)
                    })
                    .collect();
                return Entry {
                    key: entry.key.clone(),
                    value: Spanned::new(Value::Seq(items), entry.value.span),
                };
            }
            if entry.key.value == "facets" {
                take_root(&entry.value.value, with.roots, &mut filled, &mut errors);
            }
            if entry.key.value != "shelves" {
                return entry.clone();
            }
            let Some(shelves) = entry.value.value.as_map() else {
                return entry.clone();
            };
            let shelves = shelves
                .entries()
                .iter()
                .map(|shelf| fill_shelf(shelf, with, &mut filled, &mut errors))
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

/// `filled` with the `path` of each `{root}` shelf written as a list of one path
/// for each of `roots`, in that order. [`fill`] has already refused a `{root}`
/// that is not the whole first segment, so a path that opens with it is one to
/// expand and every other path stays the string it is.
pub(crate) fn expand(filled: &Mapping, roots: &[String]) -> Mapping {
    let opening = format!("{{{ROOT}}}/");
    each_body(filled, "shelves", |body| {
        let members = body
            .entries()
            .iter()
            .map(|member| {
                let rest = member
                    .value
                    .value
                    .as_scalar()
                    .filter(|_| member.key.value == "path")
                    .and_then(|scalar| Some((scalar, scalar.text.strip_prefix(&opening)?)));
                let Some((scalar, rest)) = rest else {
                    return member.clone();
                };
                let list = roots
                    .iter()
                    .map(|root| {
                        let text = under(root, rest);
                        Spanned::new(
                            Value::Scalar(Scalar {
                                text,
                                ..scalar.clone()
                            }),
                            member.value.span,
                        )
                    })
                    .collect();
                Entry {
                    key: member.key.clone(),
                    value: Spanned::new(Value::Seq(list), member.value.span),
                }
            })
            .collect();
        Mapping::new(members)
    })
}

/// Whether the body of a facet declares that its value is the identifier of the
/// corpus root of the document.
#[must_use]
pub fn takes_root(facet: &Mapping) -> bool {
    facet
        .get(VALUE_FROM)
        .and_then(|node| node.value.as_scalar())
        .is_some_and(|scalar| scalar.text == ROOT)
}

/// Record that a facet of `facets` takes the corpus roots, and refuse each one
/// that does where they have no identifier.
fn take_root(
    facets: &Value,
    roots: Reading<'_>,
    filled: &mut Filled,
    errors: &mut Vec<ResolveError>,
) {
    let (Some(facets), Reading::Declared(named)) = (facets.as_map(), roots) else {
        return;
    };
    for facet in facets {
        if !facet.value.value.as_map().is_some_and(takes_root) {
            continue;
        }
        filled.roots = true;
        if named.ids.is_empty() {
            let name = &facet.key.value;
            let example = match named.paths {
                [one] => format!(", such as `roots: {{main: {}}}`", roots::shown(one)),
                _ => String::new(),
            };
            errors.push(error(
                "facet canons",
                &format!("facets.{name}.{VALUE_FROM}"),
                format!(
                    "cannot be read: the value of `{name}` is the identifier of the corpus root \
                     of a document, and no corpus root has one. {}{example}",
                    named.naming()
                ),
            ));
        }
    }
}

/// `taxonomy` with the corpus roots written into each facet that takes its
/// value from one, as `roots: {<id>: <path>}` in the order of the declaration.
/// A publisher has no roots, and its reading writes nothing.
pub(crate) fn give(taxonomy: &Mapping, named: Named<'_>) -> Mapping {
    each_body(taxonomy, "facets", |body| {
        let mut members = body.entries().to_vec();
        if takes_root(body) && !named.ids.is_empty() {
            let quoted = |text: &str| {
                let style = headwater_yaml::Style::DoubleQuoted;
                Value::Scalar(Scalar {
                    text: text.to_string(),
                    style,
                })
            };
            let pairs = named.ids.iter().zip(named.paths);
            let roots = pairs
                .map(|(id, path)| Entry {
                    key: Spanned::new(id.clone(), Span::default()),
                    value: Spanned::new(
                        quoted(roots::shown(&roots::normal(path))),
                        Span::default(),
                    ),
                })
                .collect();
            members.push(Entry {
                key: Spanned::new("roots".to_string(), Span::default()),
                value: Spanned::new(Value::Map(Mapping::new(roots)), Span::default()),
            });
        }
        Mapping::new(members)
    })
}

/// Every path the `path` of one shelf holds: one for a string, and each member
/// of the list that [`expand`] writes under several corpus roots.
///
/// It exists because a reader that takes a string alone reads a list as an
/// absent member, and a rule that then goes on to the next shelf passes every
/// shelf it was written to refuse.
#[must_use]
pub fn paths(shelf: &Mapping) -> Vec<&str> {
    match shelf.get("path").map(|node| &node.value) {
        Some(Value::Scalar(scalar)) => vec![scalar.text.as_str()],
        Some(Value::Seq(items)) => items
            .iter()
            .filter_map(|item| item.value.as_scalar())
            .map(|scalar| scalar.text.as_str())
            .collect(),
        _ => Vec::new(),
    }
}

/// `taxonomy` with the body of each member of `block` replaced by `write` of it.
fn each_body(taxonomy: &Mapping, block: &str, write: impl Fn(&Mapping) -> Mapping) -> Mapping {
    let entries = taxonomy
        .entries()
        .iter()
        .map(|entry| {
            let (true, Some(members)) = (entry.key.value == block, entry.value.value.as_map())
            else {
                return entry.clone();
            };
            let members = members
                .entries()
                .iter()
                .map(|member| match member.value.value.as_map() {
                    Some(body) => Entry {
                        key: member.key.clone(),
                        value: Spanned::new(Value::Map(write(body)), member.value.span),
                    },
                    None => member.clone(),
                })
                .collect();
            Entry {
                key: entry.key.clone(),
                value: Spanned::new(Value::Map(Mapping::new(members)), entry.value.span),
            }
        })
        .collect();
    Mapping::new(entries)
}

/// The projection `item`, at `index` of the list, with its `output` filled.
fn fill_projection(
    index: usize,
    item: &Spanned<Value>,
    with: &Placeholders<'_>,
    filled: &mut Filled,
    errors: &mut Vec<ResolveError>,
) -> Spanned<Value> {
    let Some(body) = item.value.as_map() else {
        return item.clone();
    };
    let members = body
        .entries()
        .iter()
        .map(|member| {
            let (true, Some(scalar)) =
                (member.key.value == "output", member.value.value.as_scalar())
            else {
                return member.clone();
            };
            match output(&scalar.text, with.roots) {
                Ok(None) => member.clone(),
                Ok(Some(text)) => {
                    filled.roots = true;
                    let scalar = Scalar {
                        text,
                        ..scalar.clone()
                    };
                    Entry {
                        key: member.key.clone(),
                        value: Spanned::new(Value::Scalar(scalar), member.value.span),
                    }
                }
                Err(message) => {
                    let at = format!("projections.{index}.output");
                    errors.push(error("projection targets", &at, message));
                    member.clone()
                }
            }
        })
        .collect();
    Spanned::new(Value::Map(Mapping::new(members)), item.span)
}

/// One projection output with its root filled, `None` where it writes none or
/// where the reading keeps it, or the message that refuses it.
fn output(text: &str, roots: Reading<'_>) -> Result<Option<String>, String> {
    const SHELF: &str = "{shelf}";
    let opening = roots::placeholder(text).map_err(|fault| {
        let placeholder = fault.placeholder();
        match fault {
            Fault::Malformed(_) => format!(
                "cannot be read: `{text}` writes `{placeholder}`, which names no corpus root. \
                 `{{{ROOT}:<id>}}` holds the identifier of one root, which opens with a \
                 lower-case letter and holds only lower-case letters, digits, `_` and `-`"
            ),
            Fault::Misplaced(_) => format!(
                "cannot be read: `{text}` writes `{placeholder}` where it is not the whole \
                 first segment. `{placeholder}` stands for a corpus root, so it opens an output \
                 and nothing comes before it, as in `{placeholder}/INDEX.md`"
            ),
            Fault::Bare(_) => format!(
                "cannot be read: `{text}` is a corpus root and nothing under it. Write the file \
                 under the root after `{placeholder}`, as in `{placeholder}/INDEX.md`"
            ),
        }
    })?;
    let Some(opening) = opening else {
        return Ok(None);
    };
    let placeholder = opening.placeholder;
    if text.contains(SHELF) {
        return Err(format!(
            "cannot be read: `{text}` writes `{placeholder}` and `{SHELF}`. `{SHELF}` is the \
             folder of the shelf from the repository root, so nothing comes before it. Write \
             `{SHELF}` alone for a file in each folder of the shelf, or `{placeholder}` alone \
             for one file under the root"
        ));
    }
    let named = match roots {
        Reading::Kept => return Ok(None),
        Reading::Deferred => {
            let folder = match opening.id {
                Some(id) => format!("{DEFERRED_ROOT}-{id}"),
                None => DEFERRED_ROOT.to_string(),
            };
            return Ok(Some(under(&folder, opening.rest)));
        }
        Reading::Declared(Named { paths: [], .. }) => return Ok(None),
        Reading::Declared(named) => named,
    };
    let root = match (opening.id, named.paths) {
        (None, [one]) => one,
        (Some(id), _) => named
            .root(id)
            .map_err(|why| format!("cannot be read: in `{text}`, {why}"))?,
        (None, several) => {
            let how = match named.ids.is_empty() {
                true => format!("{}. Then write", named.naming()),
                false => "Write".to_string(),
            };
            return Err(format!(
                "cannot be read: `{text}` is one file under the corpus root, and the corpus \
                 declares {} roots ({}). {how} `{{{ROOT}:<id>}}` to name the root the file goes \
                 into, or `{SHELF}` in its place for a file in each folder of the shelf",
                several.len(),
                named.listed()
            ));
        }
    };
    Ok(Some(under(root, opening.rest)))
}

fn fill_shelf(
    shelf: &Entry,
    with: &Placeholders<'_>,
    filled: &mut Filled,
    errors: &mut Vec<ResolveError>,
) -> Entry {
    let Some(body) = shelf.value.value.as_map() else {
        return shelf.clone();
    };
    let members = body
        .entries()
        .iter()
        .map(|member| {
            let name = member.key.value.as_str();
            if !MEMBERS.contains(&name) {
                return member.clone();
            }
            let Some(scalar) = member.value.value.as_scalar() else {
                return member.clone();
            };
            let at = format!("shelves.{}.{name}", shelf.key.value);
            match fill_member(name, &scalar.text, with, &at, filled) {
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
}

/// One shelf member filled: the namespace first, then, in a path, the root.
/// `Ok(None)` where nothing was written.
fn fill_member(
    member: &str,
    text: &str,
    with: &Placeholders<'_>,
    at: &str,
    filled: &mut Filled,
) -> Result<Option<String>, Box<ResolveError>> {
    let named = fill_text(text, with)
        .map_err(|message| Box::new(error("shelf placeholders", at, message)))?;
    let current = named.as_deref().unwrap_or(text);
    let rooted = if member == "path" {
        match path(current, with, at)? {
            Rooted::Kept => None,
            Rooted::Filled(text) => Some(text),
            Rooted::Each => {
                filled.roots = true;
                None
            }
        }
    } else {
        let placeholder = match roots::placeholder(current) {
            Ok(opening) => opening.map(|opening| opening.placeholder),
            Err(fault) => Some(fault.placeholder()),
        };
        if let Some(placeholder) = placeholder {
            return Err(refusal(
                at,
                format!(
                    "cannot be read: the layout `{text}` writes `{placeholder}`, which stands \
                     for the corpus root. A layout names a file under its shelf, and only the \
                     shelf's `path` opens with `{{{ROOT}}}`"
                ),
            ));
        }
        None
    };
    if rooted.is_some() {
        filled.roots = true;
    }
    Ok(rooted.or(named))
}

/// `text` with its namespace placeholders filled, `None` where it writes none
/// or their value is absent, or the text of the refusal.
fn fill_text(text: &str, with: &Placeholders<'_>) -> Result<Option<String>, String> {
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
        if is_namespace(name) {
            if specifier.is_some() {
                return Err(format!(
                    "writes `{{{inside}}}` in `{text}`, and `{{{name}}}` takes no format \
                     specifier: it writes the corpus namespace as text. Write `{{{name}}}`"
                ));
            }
            let Some(namespace) = with.namespace else {
                return Ok(None);
            };
            if !fits_a_segment(namespace) {
                return Err(format!(
                    "writes `{{{name}}}` in `{text}`, and the corpus namespace `{namespace}` \
                     cannot sit inside one path segment. A namespace a shelf writes holds no \
                     `/`, `\\`, `*`, `?`, `[`, `]`, `{{`, `}}` or white space, and is not `.` \
                     or `..`"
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

/// What [`path`] made of one shelf path.
#[derive(Debug, PartialEq, Eq)]
enum Rooted {
    /// It holds no `{root}`, or no roots were passed. It stays as written.
    Kept,
    /// The path under the one corpus root.
    Filled(String),
    /// `{root}` stands for several roots, and [`expand`] writes one path for
    /// each. It stays as written until then.
    Each,
}

/// One shelf path with its `{root}` read. The refusal is boxed, because a
/// `ResolveError` is large and this returns one for each shelf path.
fn path(text: &str, with: &Placeholders<'_>, at: &str) -> Result<Rooted, Box<ResolveError>> {
    let read = roots::placeholder(text);
    let written = match &read {
        Ok(None) => return Ok(Rooted::Kept),
        Ok(Some(opening)) => opening.placeholder,
        Err(fault) => fault.placeholder(),
    };
    let placeholder = format!("{{{ROOT}}}");
    if written != placeholder {
        return Err(refusal(
            at,
            format!(
                "cannot be read: `{text}` writes `{written}`, which names one corpus root, and a \
                 shelf path does not take it. The package that shares a shelf has no corpus \
                 roots, so nothing could tell a tie between two such shelves (HW-DR-0207). Write \
                 the literal path of the shelf in the overlay, or open the path with \
                 `{placeholder}`, which stands for each corpus root"
            ),
        ));
    }
    let rest = match read {
        Ok(opening) => opening.map_or("", |opening| opening.rest),
        Err(Fault::Bare(_)) => {
            return Err(refusal(
                at,
                format!(
                    "cannot be read: `{text}` is the corpus root and nothing under it. Write the \
                     segments under the root after `{placeholder}`, as in \
                     `{placeholder}/proposals/**`"
                ),
            ));
        }
        Err(_) => {
            return Err(refusal(
                at,
                format!(
                    "cannot be read: `{text}` writes `{placeholder}` where it is not the whole \
                     first segment. `{placeholder}` stands for the corpus root, so it opens a \
                     shelf path and nothing comes before it, as in `{placeholder}/proposals/**`"
                ),
            ));
        }
    };
    Ok(match with.roots {
        Reading::Kept | Reading::Declared(Named { paths: [], .. }) => Rooted::Kept,
        Reading::Deferred => Rooted::Filled(under(DEFERRED_ROOT, rest)),
        Reading::Declared(Named { paths: [one], .. }) => Rooted::Filled(under(one, rest)),
        Reading::Declared(_) => Rooted::Each,
    })
}

fn refusal(at: &str, message: String) -> Box<ResolveError> {
    Box::new(error("determinism", at, message))
}

fn error(rule: &'static str, at: &str, message: String) -> ResolveError {
    ResolveError::new(
        ResolveErrorKind::Invalid { rule, message },
        "the resolved taxonomy",
        at,
        Span::default(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn roots(list: &[&str]) -> Vec<String> {
        list.iter().map(|root| (*root).to_string()).collect()
    }

    fn rooted(list: &[String]) -> Placeholders<'_> {
        Placeholders {
            roots: Reading::Declared(Named {
                paths: list,
                ids: &[],
            }),
            ..Placeholders::default()
        }
    }

    fn one(text: &str, list: &[&str]) -> Result<Rooted, Box<ResolveError>> {
        let list = roots(list);
        path(text, &rooted(&list), "shelves.s.path")
    }

    #[test]
    fn the_root_segment_is_replaced_by_the_normalized_root() {
        for (text, root, filled) in [
            ("{root}/proposals/**", "docs", "docs/proposals/**"),
            (
                "{root}/proposals/**",
                "./docs/planner/",
                "docs/planner/proposals/**",
            ),
            ("{root}/proposals/**", ".", "proposals/**"),
            (
                "{root}/design/{domain}/**",
                "doc/engineering",
                "doc/engineering/design/{domain}/**",
            ),
        ] {
            assert_eq!(
                one(text, &[root]).unwrap(),
                Rooted::Filled(filled.to_string())
            );
        }
    }

    #[test]
    fn a_path_without_the_root_segment_is_untouched() {
        for list in [&["docs/planner"][..], &["docs", "svc/b/docs"]] {
            assert_eq!(one("docs/proposals/**", list).unwrap(), Rooted::Kept);
            assert_eq!(one("docs/{domain}/**", list).unwrap(), Rooted::Kept);
        }
    }

    #[test]
    fn a_misplaced_or_bare_root_is_refused_in_every_reading() {
        for text in ["docs/{root}/x/**", "x{root}/y/**", "{root}", "{root}/"] {
            assert!(one(text, &["docs"]).is_err(), "{text}");
            assert!(one(text, &["docs", "svc/b/docs"]).is_err(), "{text}");
            assert!(path(text, &Placeholders::default(), "a").is_err(), "{text}");
        }
    }

    /// Several roots give one path for each root, in declaration order and
    /// each in its normal form, and no path that states its own base moves. No
    /// roots leave the placeholder (HW-DR-0207).
    #[test]
    fn several_roots_give_one_path_each_and_no_roots_leave_the_placeholder() {
        let text = "shelves:\n  shared:\n    path: \"{root}/design/{domain}/**\"\n    kind: a\n  plain:\n    path: docs/notes/**\n    kind: b\n";
        let loaded = headwater_yaml::load(text).expect("it loads");
        let taxonomy = loaded.value.as_map().expect("a mapping").clone();
        let list = roots(&["./docs/", "svc/b/docs"]);
        let (kept, filled) = fill(taxonomy, &rooted(&list)).expect("it fills");
        assert!(filled.roots, "the lock records the roots");
        let expanded = expand(&kept, &list);
        let paths_of = |taxonomy: &Mapping, name: &str| -> Vec<String> {
            let shelves = taxonomy.get("shelves").unwrap().value.as_map().unwrap();
            let body = shelves.get(name).unwrap().value.as_map().unwrap();
            paths(body).into_iter().map(str::to_string).collect()
        };
        assert_eq!(paths_of(&kept, "shared"), ["{root}/design/{domain}/**"]);
        assert_eq!(
            paths_of(&expanded, "shared"),
            ["docs/design/{domain}/**", "svc/b/docs/design/{domain}/**"]
        );
        assert_eq!(paths_of(&expanded, "plain"), ["docs/notes/**"]);

        assert_eq!(
            path("{root}/p/**", &Placeholders::default(), "a").unwrap(),
            Rooted::Kept
        );
        assert_eq!(
            path("{root}/p/**", &Placeholders::deferred(), "a").unwrap(),
            Rooted::Filled("ROOT/p/**".to_string())
        );
    }

    /// `{root:<id>}` in a shelf path is refused in every reading, well formed or
    /// not, and the message names the two remedies (HW-DR-0207).
    #[test]
    fn a_named_root_is_refused_in_a_shelf_path() {
        let list = roots(&["docs/a", "docs/b"]);
        let ids = roots(&["a", "b"]);
        let named = Placeholders {
            roots: Reading::Declared(Named {
                paths: &list,
                ids: &ids,
            }),
            ..Placeholders::default()
        };
        for with in [named, Placeholders::default(), Placeholders::deferred()] {
            for text in [
                "{root:a}/x/**",
                "{root:A}/x/**",
                "x/{root:a}/**",
                "{root:a}",
            ] {
                let refused = path(text, &with, "a").unwrap_err().to_string();
                assert!(
                    refused.contains("the literal path")
                        && refused.contains("open the path with `{root}`"),
                    "{text}: {refused}"
                );
            }
        }
    }

    /// The root of an output, in every reading. A refusal that needs no roots
    /// is the publisher's too, and `None` is an output that stays as written.
    #[test]
    fn an_output_takes_the_one_root_it_names() {
        let list = roots(&["docs/a", ""]);
        let ids = roots(&["a", "b"]);
        let named = Reading::Declared(Named {
            paths: &list,
            ids: &ids,
        });
        let listed = Reading::Declared(Named {
            paths: &list,
            ids: &[],
        });
        let one = Reading::Declared(Named {
            paths: &list[..1],
            ids: &[],
        });
        let empty = Reading::Declared(Named::default());
        for (text, reading, wants) in [
            ("docs/X.md", named, Ok(None)),
            ("{shelf}/README.md", named, Ok(None)),
            ("{root:a}/x/X.md", named, Ok(Some("docs/a/x/X.md"))),
            ("{root:b}/X.md", named, Ok(Some("X.md"))),
            ("{root}/X.md", one, Ok(Some("docs/a/X.md"))),
            ("{root}/X.md", Reading::Deferred, Ok(Some("ROOT/X.md"))),
            ("{root:a}/X.md", Reading::Deferred, Ok(Some("ROOT-a/X.md"))),
            ("{root:a}/X.md", Reading::Kept, Ok(None)),
            ("{root:a}/X.md", empty, Ok(None)),
            (
                "{root}/X.md",
                named,
                Err("2 roots (`a: docs/a`, `b: .`). Write `{root:<id>}`"),
            ),
            (
                "{root}/X.md",
                listed,
                Err("`roots: {<id>: docs/a, <id>: .}`. Then write"),
            ),
            ("{root:c}/X.md", named, Err("are `a: docs/a`, `b: .`")),
            (
                "{root:a}/X.md",
                listed,
                Err("no corpus root has an identifier"),
            ),
            (
                "{root:a}/X.md",
                one,
                Err("no corpus root has an identifier"),
            ),
        ] {
            let read = output(text, reading);
            match wants {
                Ok(wants) => assert_eq!(read.unwrap().as_deref(), wants, "{text}"),
                Err(why) => {
                    let refused = read.unwrap_err();
                    assert!(refused.contains(why), "{text}: {refused}");
                }
            }
        }
        for reading in [named, listed, one, Reading::Kept, Reading::Deferred] {
            for (text, why) in [
                ("{root:}/X.md", "names no corpus root"),
                ("{root:A}/X.md", "names no corpus root"),
                ("x/{root}/X.md", "whole first segment"),
                ("x/{root:a}/X.md", "whole first segment"),
                ("{root:a}/", "nothing under it"),
                ("{root}", "nothing under it"),
                ("{root}/{shelf}/X.md", "and `{shelf}`"),
                ("{root:a}/x-{shelf}/X.md", "and `{shelf}`"),
            ] {
                let refused = output(text, reading).unwrap_err();
                assert!(refused.contains(why), "{text}: {refused}");
            }
        }
    }

    /// The namespace and the root fill one path together, and a layout that
    /// writes `{root}` is refused in every reading.
    #[test]
    fn the_namespace_and_the_root_fill_one_path_and_a_layout_takes_no_root() {
        let list = roots(&["docs/planner"]);
        let with = Placeholders {
            namespace: Some("ACME"),
            ..rooted(&list)
        };
        let mut filled = Filled::default();
        assert_eq!(
            fill_member(
                "path",
                "{root}/decisions/{namespace_lower}-*.md",
                &with,
                "a",
                &mut filled
            )
            .unwrap()
            .as_deref(),
            Some("docs/planner/decisions/acme-*.md")
        );
        assert!(filled.roots);
        for with in [with, Placeholders::default(), Placeholders::deferred()] {
            for layout in [
                "{root}/{seq:04d}.md",
                "{root:a}/{seq:04d}.md",
                "x-{root:}.md",
            ] {
                let error = fill_member("layout", layout, &with, "a", &mut filled).unwrap_err();
                assert!(
                    error.to_string().contains("A layout names a file"),
                    "{error}"
                );
            }
        }
    }
}
