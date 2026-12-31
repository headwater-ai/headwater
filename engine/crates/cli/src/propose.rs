// SPDX-License-Identifier: Apache-2.0
//! The overlay fragment `headwater infer` proposes from a tree, and the files
//! the fragment leaves untyped.
//!
//! [Distribution and federation](../../../../docs/spec/distribution-and-federation.md) and
//! HW-DR-0012 name three artifacts of one read of a tree: an overlay, a report
//! of what no proposed shelf or kind explains, and the adoption payload. The
//! payload is built in the verb. This module builds the first two, as a pure
//! function of the census rows and the names the bound taxonomy declares, so
//! a test reads a proposal without starting a process.
//!
//! The rules are the ones `docs/interfaces/headwater-infer.md` states under
//! *The overlay fragment*: group the files that no shelf claims by their
//! parent directory, propose one shelf and one kind for each directory with
//! two or more documents that carry front matter, and give each file left over
//! one reason.
//!
//! The fragment proposes and decides nothing. A tree states which keys and
//! headings its documents share, and it does not state what a document is
//! for, so the purpose each block declares is a first draft for an author to
//! rewrite.

use std::collections::BTreeSet;

use headwater_census::census::{Outcome, Row, Untyped};
use headwater_census::resolve::Untyped as Unresolved;
use headwater_resolve::declared_overlay::Place;
use headwater_resolve::render::quoted;

/// Front-matter keys the engine reads as something other than a facet.
///
/// `provenance` is the block whose shape belongs to the engine
/// (`headwater_doc::PROVENANCE`), `relations` holds the edges, and `id` is
/// where a document states its identifier. A kind that required any of them
/// as a facet would declare a second meaning for a key that already has one.
const RESERVED: [&str; 3] = ["id", "provenance", "relations"];

/// The base kind of each kind the fragment proposes.
const BASE: &str = "governed_document";

/// The regime the fragment names, where the bound taxonomy has a kind that
/// proves the name resolves.
const LIFECYCLE: &str = "standard";

/// Where a proposed kind gets its lifecycle regime (#2819).
///
/// A kind with no regime is in no transition rule, so `check --fix` writes the
/// back-link of a replaced document and leaves its status, and nothing reports
/// that (HW-OBL-0196).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Lifecycle {
    /// The base kind binds one, and the proposed kind inherits it. A line in
    /// the fragment would override what the adopter chose.
    Inherited,
    /// A concrete descendant of the base kind is held to `standard`, so the
    /// fragment writes that name. The resolver refuses a regime that does not
    /// exist, or that does not name a state a relation writes. A relation
    /// reaches the new kind through the base kind or an ancestor of it, so it
    /// reaches that descendant too, and the lock already accepted the pair.
    Standard,
    /// Neither, so the fragment writes a comment that says so.
    #[default]
    Absent,
}

impl Lifecycle {
    fn of(
        shape: &headwater_check::shape::Shape,
        taxonomy: &headwater_census::shelves::Taxonomy,
    ) -> Lifecycle {
        if shape.lifecycle_of(BASE).is_some() {
            return Lifecycle::Inherited;
        }
        let bound = taxonomy
            .kinds
            .iter()
            .filter(|kind| !kind.is_abstract)
            .any(|kind| {
                shape
                    .ancestry(&kind.name)
                    .iter()
                    .any(|step| step.name == BASE)
                    && shape
                        .lifecycle_of(&kind.name)
                        .is_some_and(|regime| regime.name == LIFECYCLE)
            });
        match bound {
            true => Lifecycle::Standard,
            false => Lifecycle::Absent,
        }
    }
}

/// What the bound taxonomy already declares, read once by the caller.
#[derive(Debug, Default)]
pub struct Declared {
    /// Facet names, so a key that is already a facet is required or permitted
    /// by name and never declared a second time.
    pub facets: BTreeSet<String>,
    /// Kind, shelf and purpose names together, because one directory gives one
    /// name to all three and the name has to be free in each.
    pub names: BTreeSet<String>,
    /// Where each proposed kind gets its lifecycle regime.
    pub lifecycle: Lifecycle,
}

impl Declared {
    /// The declared names out of the two readings the verb has loaded.
    pub fn of(
        shape: &headwater_check::shape::Shape,
        taxonomy: &headwater_census::shelves::Taxonomy,
    ) -> Declared {
        Declared {
            facets: shape
                .facets
                .iter()
                .map(|facet| facet.name.clone())
                .collect(),
            names: shape
                .kinds
                .iter()
                .map(|kind| kind.name.clone())
                .chain(taxonomy.kinds.iter().map(|kind| kind.name.clone()))
                .chain(taxonomy.shelves.iter().map(|shelf| shelf.name.clone()))
                .chain(shape.purposes.iter().map(|purpose| purpose.name.clone()))
                .collect(),
            lifecycle: Lifecycle::of(shape, taxonomy),
        }
    }
}

/// One proposal over one census.
#[derive(Debug, Default)]
pub struct Proposal {
    /// Every row the census classified as nothing, untyped or unreadable.
    pub unexplained: usize,
    /// How many of them are unreadable. Each raises `census.entry.unread`,
    /// an error, so the payload holds it, and the report says so (#1737).
    pub unreadable: usize,
    /// The fragment, one line each, already indented to go under `add:`.
    /// Empty where no directory holds two documents with front matter.
    pub fragment: Vec<String>,
    /// How many documents the fragment's shelves claim.
    pub covered: usize,
    /// Each file the fragment leaves untyped, with its reason, in census order.
    pub left: Vec<(String, &'static str)>,
    /// How many files a declared shelf claims and no front matter types, each
    /// of which `headwater infer --headers` can propose a header for (#2785).
    pub headerless: usize,
}

/// The reason a row stays untyped whatever the fragment proposes, or `None`
/// for a document outside every shelf that carries front matter, which is the
/// only kind of row a proposal can type.
fn reason(row: &Row) -> Option<&'static str> {
    match &row.outcome {
        Outcome::Unreadable(_) => Some("unreadable"),
        Outcome::Untyped(Untyped::NoFrontMatter { .. }) => Some("no front matter"),
        Outcome::Untyped(Untyped::Unresolved { reason, .. }) => match reason {
            Unresolved::NoShelf => match row.document.as_ref() {
                Some(document) if !document.facets.is_empty() => None,
                _ => Some("no front matter"),
            },
            stopped => Some(stopped_on_a_shelf(stopped)),
        },
        _ => Some("unexplained"),
    }
}

/// The reason for a document that a declared shelf reached and resolution
/// stopped on. A validated lock refuses a tie between two shelves and a shelf
/// of an abstract kind, so only the discriminator reasons reach `infer` from a
/// resolved taxonomy; the other two are kept for a lock that `taxonomy
/// resolve` did not write.
fn stopped_on_a_shelf(reason: &Unresolved) -> &'static str {
    match reason {
        Unresolved::NoShelf => "no shelf",
        Unresolved::AmbiguousShelf { .. } => "ambiguous shelf",
        Unresolved::MissingDiscriminator { .. }
        | Unresolved::UnknownDiscriminator { .. }
        | Unresolved::DiscriminatorNotAScalar { .. } => "discriminator",
        Unresolved::AbstractKind { .. } => "abstract kind",
    }
}

fn unexplained(row: &Row) -> bool {
    matches!(row.outcome.class(), "untyped" | "unreadable")
}

fn directory(path: &str) -> &str {
    path.rsplit_once('/').map_or("", |(directory, _)| directory)
}

/// A name in the form the slug rule states: lowercase, and `_` for each
/// character that is not a letter or a digit.
fn slug(text: &str) -> String {
    let slug: String = text
        .chars()
        .map(|c| match c.is_ascii_alphanumeric() {
            true => c.to_ascii_lowercase(),
            false => '_',
        })
        .collect();
    match slug.is_empty() {
        true => "root".to_owned(),
        false => slug,
    }
}

/// A key the fragment can name in a dotted overlay path and a facet list.
fn nameable(key: &str) -> bool {
    !key.is_empty()
        && key
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
        && !RESERVED.contains(&key)
}

/// The proposal over `rows`, against what `declared` already names.
pub fn propose(rows: &[Row], declared: &Declared) -> Proposal {
    let mut proposal = Proposal {
        unexplained: rows.iter().filter(|row| unexplained(row)).count(),
        unreadable: rows
            .iter()
            .filter(|row| row.outcome.class() == "unreadable")
            .count(),
        headerless: rows
            .iter()
            .filter(|row| {
                matches!(
                    row.outcome,
                    Outcome::Untyped(Untyped::NoFrontMatter { comment: None, .. })
                )
            })
            .count(),
        ..Proposal::default()
    };

    // The candidates, grouped by directory in census order.
    let mut groups: Vec<(&str, Vec<&Row>)> = Vec::new();
    for row in rows
        .iter()
        .filter(|row| unexplained(row) && reason(row).is_none())
    {
        let at = directory(&row.path);
        match groups.iter_mut().find(|(held, _)| *held == at) {
            Some((_, members)) => members.push(row),
            None => groups.push((at, vec![row])),
        }
    }
    groups.retain(|(_, members)| members.len() >= 2);

    // One name for each directory: the last segment, then the whole path,
    // then a numeric suffix, free of every declared name and of each other.
    let last = |at: &str| slug(at.rsplit('/').next().unwrap_or(at));
    let mut taken = declared.names.clone();
    let mut facets = declared.facets.clone();
    for (at, members) in &groups {
        let shared = groups
            .iter()
            .filter(|(other, _)| last(other) == last(at))
            .count();
        let mut name = match shared {
            1 => last(at),
            _ => slug(at),
        };
        if taken.contains(&name) {
            name = slug(at);
        }
        let base = name.clone();
        let mut n = 2;
        while taken.contains(&name) {
            name = format!("{base}_{n}");
            n += 1;
        }
        taken.insert(name.clone());
        proposal.covered += members.len();
        proposal
            .fragment
            .extend(block(at, &name, members, declared.lifecycle, &mut facets));
    }

    let proposed: BTreeSet<&str> = groups.iter().map(|(at, _)| *at).collect();
    proposal.left = rows
        .iter()
        .filter(|row| unexplained(row))
        .filter_map(|row| match reason(row) {
            Some(why) => Some((row.path.clone(), why)),
            None => (!proposed.contains(directory(&row.path)))
                .then(|| (row.path.clone(), "alone in its directory")),
        })
        .collect();
    proposal
}

/// The lines of one directory's block. `facets` holds every facet name that
/// is declared or proposed so far, so a key two directories share is declared
/// once.
fn block(
    at: &str,
    name: &str,
    members: &[&Row],
    lifecycle: Lifecycle,
    facets: &mut BTreeSet<String>,
) -> Vec<String> {
    let documents: Vec<_> = members
        .iter()
        .filter_map(|row| row.document.as_deref())
        .collect();

    // Keys: required where every document writes one, optional where some do,
    // both in the order the documents write them.
    let mut seen: Vec<String> = Vec::new();
    for document in &documents {
        for entry in &document.facets {
            let key = &entry.key.value;
            if !seen.contains(key) {
                seen.push(key.clone());
            }
        }
    }
    let every = |key: &str| {
        documents
            .iter()
            .all(|document| document.facets.get(key).is_some())
    };
    let require: Vec<&String> = seen
        .iter()
        .filter(|key| nameable(key) && every(key))
        .collect();
    let optional: Vec<&String> = seen
        .iter()
        .filter(|key| nameable(key) && !every(key))
        .collect();
    let skipped: Vec<&String> = seen.iter().filter(|key| !nameable(key)).collect();

    // Headings: those of the first document that every other document also
    // writes, under the one comparison the section rule makes.
    let mut sections: Vec<String> = Vec::new();
    if let Some((first, rest)) = documents.split_first() {
        for heading in first
            .body
            .headings()
            .filter(|heading| heading.opens_section().is_some())
        {
            // The title: the text without an explicit id, which names the
            // section on a renderer that reads the id and on one that does not
            // (HW-DR-0167), and without inline HTML, so that a comment on the
            // heading of one document is in no contract (#2535). A dropped
            // comment leaves two spaces, and the proposal writes one.
            let text = heading
                .title()
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ");
            let wanted = [text.clone()];
            let everywhere = rest.iter().all(|document| {
                headwater_check::sections::absent_from_body(&document.body, &wanted).is_empty()
            });
            let again = sections
                .iter()
                .any(|held| held.to_lowercase() == text.to_lowercase());
            if !text.is_empty() && everywhere && !again {
                sections.push(text);
            }
        }
    }

    let list = |items: &[&String]| {
        items
            .iter()
            .map(|item| item.as_str())
            .collect::<Vec<_>>()
            .join(", ")
    };
    let words = at.rsplit('/').next().unwrap_or(at).replace(['-', '_'], " ");
    let mut lines = vec![format!(
        "  # {at}: {} documents. Every one writes the keys {}{}{}{}.",
        documents.len(),
        match require.is_empty() {
            true => "(none)".to_owned(),
            false => list(&require),
        },
        match sections.is_empty() {
            true => String::new(),
            false => format!(" and the headings {}", sections.join(", ")),
        },
        match optional.is_empty() {
            true => String::new(),
            false => format!(". Some write {}", list(&optional)),
        },
        match skipped.is_empty() {
            true => String::new(),
            false => format!(
                ". It leaves out {}, which the engine reads as no facet or a dotted path cannot name",
                list(&skipped)
            ),
        },
    )
    // One comment line whatever a heading or a key holds: a line break in
    // the evidence would end the comment and start a line that is not YAML.
    .replace(|c: char| c.is_control(), " ")];
    // The fragment declares no identifier scheme, because a scheme names no
    // document: only an `id` value does, and the engine allocates none. So the
    // kind fails `identifier.unusable` once the fragment resolves, in one
    // finding on the lock, where a document of it writes no `id` (#2352). A
    // document whose `id` is a sequence or a mapping, which the index reads as
    // no identifier either (`headwater_graph::index`), fails it on its own
    // path, and so does one that writes none and has a `relations:` block. The
    // block says so before the adopter meets it.
    let unnamed = documents
        .iter()
        .filter(|document| {
            document
                .facets
                .get(RESERVED[0])
                .and_then(|entry| entry.value.as_scalar())
                .is_none()
        })
        .count();
    if unnamed > 0 {
        lines.push(
            format!(
                "  # {unnamed} of the {} documents {} no `{id}` that is one value, and \
                 `identifier.unusable` reports the kind once for those that write none, and each \
                 one whose `id` is not one value or whose `relations:` are lost. After `headwater \
                 taxonomy resolve`, `headwater infer --write --owner <name>` records the findings \
                 as adoption debt.",
                documents.len(),
                match unnamed {
                    1 => "writes",
                    _ => "write",
                },
                id = RESERVED[0],
            )
            .replace(|c: char| c.is_control(), " "),
        );
    }
    if lifecycle == Lifecycle::Absent {
        lines.push(
            "  # The kind has no lifecycle. So when a later document replaces a document of it, \
             `headwater check --fix` writes the link back and leaves the status of the replaced \
             document as it is."
                .to_owned(),
        );
    }
    for key in require.iter().chain(optional.iter()) {
        if facets.insert((*key).clone()) {
            lines.push(format!("  facets.{key}: {{volatility: mutable}}"));
        }
    }
    let quoted_list =
        |items: Vec<&str>| items.into_iter().map(quoted).collect::<Vec<_>>().join(", ");
    lines.push(format!("  purposes.{name}:"));
    lines.push(format!(
        "    intent: {}",
        quoted(&format!(
            "state what a document under {at} is for (a first draft: rewrite it)"
        ))
    ));
    lines.push(format!("    answers: [{}]", quoted(&words)));
    lines.push(format!("  kinds.{name}:"));
    lines.push(format!("    is_a: {BASE}"));
    lines.push(format!("    purpose: {}", quoted(name)));
    if lifecycle == Lifecycle::Standard {
        lines.push(format!("    lifecycle: {LIFECYCLE}"));
    }
    if !require.is_empty() || !optional.is_empty() {
        lines.push("    facets:".to_owned());
        if !require.is_empty() {
            lines.push(format!(
                "      require: [{}]",
                quoted_list(require.iter().map(|key| key.as_str()).collect())
            ));
        }
        if !optional.is_empty() {
            lines.push(format!(
                "      optional: [{}]",
                quoted_list(optional.iter().map(|key| key.as_str()).collect())
            ));
        }
    }
    if !sections.is_empty() {
        lines.push("    sections:".to_owned());
        lines.push(format!(
            "      require: [{}]",
            quoted_list(sections.iter().map(String::as_str).collect())
        ));
    }
    let title = {
        let mut chars = words.chars();
        chars.next().map_or_else(String::new, |c| {
            c.to_uppercase().collect::<String>() + chars.as_str()
        })
    };
    lines.push(format!("  shelves.{name}:"));
    lines.push(format!("    title: {}", quoted(&title)));
    lines.push(format!(
        "    path: {}",
        quoted(&match at.is_empty() {
            true => "*.md".to_owned(),
            false => format!("{at}/*.md"),
        })
    ));
    lines.push("    homogeneous: true".to_owned());
    lines.push(format!("    kind: {}", quoted(name)));
    lines
}

/// The report lines under `what this taxonomy does not explain`, after the
/// heading the verb prints. `overlay` is the place that takes the fragment.
pub fn report(proposal: &Proposal, overlay: &Place) -> Vec<String> {
    let mut lines = Vec::new();
    if proposal.unexplained == 0 {
        lines.push(
            "  every file the census walked classified, so there is nothing to propose".to_owned(),
        );
        return lines;
    }
    let (files, them) = match proposal.unexplained {
        1 => ("file", "it"),
        _ => ("files", "them"),
    };
    // An untyped file raises no finding, so no payload can hold it. An
    // unreadable one raises `census.entry.unread`, an error, and the payload
    // holds that pair like any other (#1737).
    let untyped = proposal.unexplained - proposal.unreadable;
    match proposal.unreadable {
        0 => lines.push(format!(
            "  {} {files} classified as nothing, and no payload can hold {them}",
            proposal.unexplained
        )),
        unreadable => {
            lines.push(format!(
                "  {} {files} classified as nothing, and {unreadable} of {them} {} not load",
                proposal.unexplained,
                match unreadable {
                    1 => "does",
                    _ => "do",
                }
            ));
            lines.push(match untyped {
                0 => "  the payload holds each file that does not load, under                       `census.entry.unread`"
                    .to_owned(),
                _ => format!(
                    "  the payload holds each file that does not load, under                      `census.entry.unread`, and no payload can hold the other {untyped}"
                ),
            });
        }
    }
    match proposal.fragment.is_empty() {
        true => lines.push(
            "  no directory outside every shelf holds two documents with front matter, so there is \
             nothing to propose"
                .to_owned(),
        ),
        false => {
            lines.push(format!(
                "  this fragment proposes a shelf and a kind for {} of them. Put it under the `add:` \
                 key of {overlay}, then run `headwater taxonomy resolve` and run \
                 `headwater infer --write --owner <name>` again, which records what the fragment \
                 leaves to do as adoption debt",
                proposal.covered
            ));
            lines.extend(proposal.fragment.iter().map(|line| overlay.pasted(line)));
            lines.push(String::new());
        }
    }
    if !proposal.left.is_empty() {
        lines.push(format!(
            "  {} {} that no proposed shelf or kind explains",
            proposal.left.len(),
            match proposal.left.len() {
                1 => "file",
                _ => "files",
            }
        ));
        for (path, why) in &proposal.left {
            lines.push(format!("    {path}  {why}"));
        }
    }
    if proposal.headerless > 0 {
        lines.push(format!(
            "  a declared shelf claims {} {} with no front matter. `headwater infer --headers \
             <folder>` proposes a header from what each one shows, and names each one it leaves",
            proposal.headerless,
            match proposal.headerless {
                1 => "file",
                _ => "files",
            }
        ));
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An unreadable file raises `census.entry.unread`, so the payload holds
    /// it, and only an untyped file is one no payload can hold (#1737). The
    /// count of each is its own.
    #[test]
    fn the_report_separates_what_the_payload_holds_from_what_it_cannot() {
        let report = |unexplained, unreadable| {
            super::report(
                &Proposal {
                    unexplained,
                    unreadable,
                    ..Proposal::default()
                },
                &Place::Block,
            )
        };
        assert_eq!(
            report(2, 0)[0],
            "  2 files classified as nothing, and no payload can hold them"
        );
        let mixed = report(3, 1);
        assert_eq!(
            mixed[0],
            "  3 files classified as nothing, and 1 of them does not load"
        );
        assert!(mixed[1].contains("`census.entry.unread`"), "{mixed:?}");
        assert!(
            mixed[1].ends_with("no payload can hold the other 2"),
            "{mixed:?}"
        );
        let all = report(2, 2);
        assert_eq!(
            all[0],
            "  2 files classified as nothing, and 2 of them do not load"
        );
        assert!(!all[1].contains("no payload"), "{all:?}");
    }

    /// The three readings of [`Lifecycle::of`], and what does not count as a
    /// proof: a regime no kind binds, a regime of another name, a kind that is
    /// no descendant of the base kind, and a kind that is abstract, which the
    /// resolver reads as no target of a relation.
    #[test]
    fn the_lifecycle_is_named_only_where_a_sibling_proves_that_it_resolves() {
        const REGIMES: &str = "regimes:\n  lifecycle:\n    standard: {initial: draft, transitions: {draft: [current], current: [superseded]}}\n    owed: {initial: draft, transitions: {draft: [current], current: [superseded]}}\nkinds:\n";
        let base = "  governed_document: {abstract: true}\n";
        let read = |kinds: &str| {
            let root = headwater_yaml::load(&format!("{REGIMES}{kinds}")).expect("it loads");
            let root = root.value.as_map().expect("a mapping");
            Lifecycle::of(
                &headwater_check::shape::Shape::read(root).expect("a shape"),
                &headwater_census::shelves::Taxonomy::read(root).expect("a taxonomy"),
            )
        };
        for (kinds, held) in [
            ("  page: {is_a: governed_document}\n", Lifecycle::Absent),
            (
                "  page: {is_a: governed_document, lifecycle: owed}\n",
                Lifecycle::Absent,
            ),
            ("  page: {lifecycle: standard}\n", Lifecycle::Absent),
            (
                "  page: {is_a: governed_document, abstract: true, lifecycle: standard}\n",
                Lifecycle::Absent,
            ),
            (
                "  page: {is_a: governed_document, lifecycle: standard}\n",
                Lifecycle::Standard,
            ),
            (
                "  group: {is_a: governed_document, abstract: true, lifecycle: standard}\n  page: {is_a: group}\n",
                Lifecycle::Standard,
            ),
        ] {
            assert_eq!(read(&format!("{base}{kinds}")), held, "{kinds}");
        }
        assert_eq!(
            read("  governed_document: {abstract: true, lifecycle: owed}\n  page: {is_a: governed_document, lifecycle: standard}\n"),
            Lifecycle::Inherited
        );
    }

    /// Each reason the contract names for a document a shelf reached, pinned
    /// to its variant. A validated lock refuses a shelf tie and a shelf of an
    /// abstract kind, so those two reasons cannot reach the verb, and they are
    /// held here. `tests/infer_proposal.rs` holds the discriminator reason
    /// through the verb.
    #[test]
    fn each_stop_on_a_shelf_has_its_own_reason() {
        let facet = || "tier".to_owned();
        let cases = [
            (
                Unresolved::AmbiguousShelf {
                    shelves: vec!["a".into(), "b".into()],
                },
                "ambiguous shelf",
            ),
            (
                Unresolved::MissingDiscriminator { facet: facet() },
                "discriminator",
            ),
            (
                Unresolved::UnknownDiscriminator {
                    facet: facet(),
                    value: "x".into(),
                    permitted: vec!["decision".into()],
                },
                "discriminator",
            ),
            (
                Unresolved::DiscriminatorNotAScalar { facet: facet() },
                "discriminator",
            ),
            (
                Unresolved::AbstractKind {
                    kind: "governed_document".into(),
                },
                "abstract kind",
            ),
        ];
        for (stop, reason) in cases {
            assert_eq!(stopped_on_a_shelf(&stop), reason, "{stop:?}");
        }
    }
}
