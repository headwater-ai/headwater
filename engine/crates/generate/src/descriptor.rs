// SPDX-License-Identifier: Apache-2.0
//! The corpus descriptor: what a machine reads when it arrives with a location
//! and nothing else.
//!
//! [Q14](../../../../docs/spec/decisions.md#q14--discovery-surface) fixes it at
//! `.headwater/corpus.json` and makes it engine-defined, for the reason that a
//! reader who must consult the taxonomy to find it already knows what it says.
//! [Distribution and federation](../../../../docs/spec/distribution-and-federation.md#arriving-at-a-corpus-cold)
//! names what it carries: the root path, the taxonomy identity and version, the
//! lock hash, the entry points, and each declared export profile.
//!
//! # Three of those five are read, one is derived, and one cannot be printed
//!
//! The root, the identity and the lock hash are read from the consumer
//! declaration and the lock, and they arrive here as strings in [`Identity`], so
//! this module opens neither file. That is the posture
//! [`headwater_census::walk::Corpus::declared`] already takes.
//!
//! **An entry point is derived, because nothing declares one.** No declaration
//! in the language holds an entry point, and the specification names the field
//! without stating its form. Two rules already settled supply it between them.
//! [The conceptual model](../../../../docs/spec/conceptual-model.md#projections) says a
//! machine reads the descriptor to learn "where to start", and
//! [the taxonomy model](../../../../docs/spec/taxonomy-model.md#reading-precedence-is-derived)
//! derives reading precedence from the relation family and the nucleus, naming
//! "reading order in generated indexes" as one of its three consumers. So a
//! shelf's entry point is the document its derived reading order puts first,
//! computed by the same [`headwater_query::Surface::by_precedence`] that
//! `route` and the shelf index call. A descriptor, an index and a route
//! therefore cannot disagree about which document a reader opens first.
//!
//! **An entry point carries no summary, and the grain is the reason.** A
//! descriptor is committed unless the repository states that it is not (#2578),
//! and `generate --check` compares its bytes, so every member of it is a thing
//! that a contributor must regenerate after changing.
//! A summary is prose in front matter. Carrying one here would make an ordinary
//! wording edit fail the gate over a corpus whose structure nobody touched,
//! and a gate that fires on prose teaches everyone to bypass it. A path and an
//! identifier move when the corpus moves, which is what a descriptor is for.
//!
//! **An export profile is read, and an empty list now means what it says.** This
//! field was absent until the export verb landed, with an `unstated` block in
//! its place, because the `projections` reader kept a kind and an output path
//! and dropped the rest of a profile. Printing `[]` then would have told a
//! reader that the corpus exports nothing when what was true is that nothing
//! could declare an export. [`crate::profile`] reads the whole declaration now,
//! so `[]` states the first of those two and the block is gone.
//!
//! **A profile states its name, its target, its output and its grain, and never
//! its filter.** [Distribution and federation](../../../../docs/spec/distribution-and-federation.md#arriving-at-a-corpus-cold)
//! asks for "each declared export profile, with its output location and its
//! tombstone grain", and it also rules that the descriptor is served and that a
//! filter reaches it. A filter clause names facet values, which is one step
//! closer to the content than the shape a descriptor is allowed to disclose. So
//! a reader learns that a profile is filtered and at what grain, which is what
//! [distribution and federation](../../../../docs/spec/distribution-and-federation.md) requires a filtered view to admit, and learns the clause from the
//! export itself if the export reaches them.
//!
//! # Three things the five did not mention, and one of them is a correction
//!
//! **A root with no exclusions is an overstatement of the corpus.** This
//! repository declared `docs` as its root and left out `docs/taxonomies/**`,
//! with a reason, when this was written. Since #350 (2026-09-25) it leaves out
//! the fixtures and the templates of that directory, and the doctrines are
//! corpus content. A descriptor that printed the root alone would tell a cold
//! reader that every file under `docs` is governed content, which is false
//! here and false in any repository that declares an exclusion. The exclusion
//! and its reason are already required to be stated, and no artifact a cold
//! reader can reach states them, so the descriptor carries both.
//!
//! **A root does not say how its links are read.** `corpus.sites` declares the
//! root of a leading `/`, the page extension and the anchor rule of one
//! directory (HW-DR-0179), and a reader that follows a link under it needs all
//! three. So the descriptor states each site as the declaration does, and an
//! empty list where none is declared (#2550).
//!
//! **`corpora` is a list of one.** [Distribution and federation](../../../../docs/spec/distribution-and-federation.md) says a repository holds one or more
//! corpora and the engine reads one consumer declaration, so this engine
//! produces exactly one entry. The list is the shape [distribution and federation](../../../../docs/spec/distribution-and-federation.md) fixes, and a second
//! root arrives into it rather than into a changed shape.
//!
//! # The marker is a member, not a comment
//!
//! JSON carries no comment, which is why `crate::marker` answers `None` for
//! it. The marker is what stops this engine from destroying an authored file,
//! so a format with no comment needs the same permission by another route. The
//! two candidates were a top-level member and the rule that a path the engine
//! fixes needs no marker at all. The second is cheaper and it is wrong: it
//! would have this engine overwrite whatever it found at `.headwater/`, and an
//! adopter who hand-wrote a descriptor before this verb shipped is exactly the
//! reader Q14 is addressed to.
//!
//! The member also does a second job, and that is what settles the choice.
//! [Distribution and federation](../../../../docs/spec/distribution-and-federation.md) rules that **absence must not read as presence**: a reader that
//! fetches the descriptor and receives a host's default page must conclude
//! *absent* rather than *malformed*. That requires a self-identifying member
//! whatever the marker rule decides. One member answers both, and two would be
//! two copies of one fact
//! ([principle 2](../../../../docs/spec/vision-and-scope.md#design-principles)).

use crate::profile::Grain;
use crate::{Identity, Kind, Output, Plan, Projections};
use headwater_doc::address::AnchorRule;
use headwater_query::Surface;
use headwater_resolve::sites::Site;
use headwater_yaml::json::Json;

/// The path Q14 fixes, relative to the repository root.
pub const PATH: &str = ".headwater/corpus.json";

/// The descriptor's own version, as `Major.Minor`.
///
/// [Distribution and federation](../../../../docs/spec/distribution-and-federation.md) attaches a client behavior to it, which is what keeps it from being
/// a string that nobody reads. A major above what the reader understands is a
/// hard failure with a message. A minor mismatch is a warning and the reader
/// continues. So a member added later moves the minor, and a member removed or
/// re-meant moves the major.
///
/// `1.1` added `emitter_set`, which is a member added later. `1.2` added
/// `roots`, which a corpus with several roots writes in place of `root`
/// (#2105). A corpus with one root still writes `root` and no `roots`. `1.3`
/// added `sites`, which every corpus writes (#2550).
pub const VERSION: &str = "1.3";

/// The member that records which emitters wrote this file.
///
/// Named here rather than spelled at both ends, because the writer below and
/// the reader in [`crate::committed_emitter_set`] are the two halves of one
/// agreement and a second spelling of the key is a way for them to disagree.
pub const EMITTER_SET_MEMBER: &str = "emitter_set";

/// The member that names where the corpus is: `root` and one path for one root,
/// as every descriptor before `1.2` wrote it, and `roots` and the list for
/// several (#2105).
///
/// Each root is written in its normal form, and the repository root is `.`,
/// never an empty string, which a reader takes for a member with no value
/// (#2528). So `docs/` and `./docs` are written `docs`.
fn root(identity: &Identity) -> (&'static str, Json) {
    let shown = |root: &String| {
        let normal = headwater_resolve::roots::normal(root);
        Json::string(headwater_resolve::roots::shown(&normal))
    };
    match identity.corpus_roots.as_slice() {
        [one] => ("root", shown(one)),
        several => ("roots", Json::Array(several.iter().map(shown).collect())),
    }
}

/// One entry for each declared site, in the order of the declaration
/// (HW-DR-0179, #2550).
///
/// `page_extension` and `anchors` are written only where the declaration states
/// them. [`AnchorRule::Both`] is the absent key, and its name is a value that no
/// declaration can write, so it never appears here.
fn sites(identity: &Identity) -> Json {
    let entry = |site: &Site| {
        let mut members = vec![(
            "root",
            Json::string(headwater_resolve::roots::shown(&site.root)),
        )];
        if let Some(extension) = &site.page_extension {
            members.push(("page_extension", Json::string(extension)));
        }
        if site.anchors != AnchorRule::Both {
            members.push(("anchors", Json::string(site.anchors.name())));
        }
        Json::object(members)
    };
    Json::Array(identity.sites.iter().map(entry).collect())
}

pub(crate) fn emit(
    surface: &Surface<'_>,
    identity: &Identity,
    projections: &Projections,
    plan: &mut Plan,
) {
    let taxonomy = Json::object([
        ("package", Json::string(identity.package.as_str())),
        ("version", Json::string(identity.version.as_str())),
        ("lock", Json::string(identity.lock.as_str())),
    ]);

    let excluded = Json::Array(
        identity
            .exclusions
            .iter()
            .map(|(path, reason)| {
                Json::object([
                    ("path", Json::string(path)),
                    ("reason", Json::string(reason)),
                ])
            })
            .collect(),
    );

    let corpus = Json::object([
        root(identity),
        ("excluded", excluded),
        ("sites", sites(identity)),
        ("taxonomy", taxonomy),
        ("entry_points", Json::Array(entry_points(surface))),
        ("exports", Json::Array(exports(projections))),
    ]);

    let value = Json::object([
        (
            headwater_mark::MARKER,
            Json::string(headwater_mark::marker_text(Kind::CorpusDescriptor.name())),
        ),
        ("descriptor_version", Json::string(VERSION)),
        // A number rather than a string, because a reader compares it and
        // never renders it. `rules:` in the taxonomy lock is written the same
        // way for the same reason.
        (
            EMITTER_SET_MEMBER,
            Json::Raw(crate::emitters::EMITTER_SET.to_string()),
        ),
        ("corpora", Json::Array(vec![corpus])),
    ]);

    plan.outputs.push(Output {
        path: PATH.to_string(),
        kind: Kind::CorpusDescriptor,
        // A statement of the repository and not a member of the file: the bytes
        // are the same whether or not it commits them (#2578).
        committed: !projections.descriptor_uncommitted,
        bytes: value.render_pretty(),
        declared: None,
    });
}

/// One entry point per shelf that holds a document, in the taxonomy's order.
///
/// A shelf with no document contributes no row. An entry point into nothing is
/// the same assertion the shelf index refuses to write: a file that says a
/// shelf is there when the tree has no document on it.
fn entry_points(surface: &Surface<'_>) -> Vec<Json> {
    let mut out = Vec::new();
    for shelf in &surface.taxonomy().shelves {
        let on_shelf: Vec<_> = surface
            .documents()
            .into_iter()
            .filter(|document| {
                crate::shelf_of(document.path, surface).is_some_and(|s| s.name == shelf.name)
            })
            .collect();
        if on_shelf.is_empty() {
            continue;
        }
        let mut ordered = crate::pointers(surface, &on_shelf);
        surface.by_precedence(&mut ordered);
        let first = &ordered[0];
        let mut members = vec![
            ("shelf".to_string(), Json::string(shelf.name.as_str())),
            ("path".to_string(), Json::string(first.path.as_str())),
        ];
        // A document with no identifier is a document a reader reaches by path,
        // and an `id` of the empty string would be an identifier that resolves
        // to nothing. The member is absent instead.
        if let Some(id) = &first.id {
            members.push(("id".to_string(), Json::string(id.as_str())));
        }
        out.push(Json::Object(members));
    }
    out
}

/// Every declared export profile, with what a cold reader may act on.
///
/// One row per declared `graph_export`, and not one per profile: a profile is
/// an audience and it may hold several artifacts, and the location is what a
/// reader who wants the bytes needs. A profile that declares no export produces
/// no row here, because a reader cannot fetch an audience.
fn exports(projections: &Projections) -> Vec<Json> {
    let mut out = Vec::new();
    for declaration in &projections.declared {
        if declaration.kind != Kind::GraphExport {
            continue;
        }
        let profile = projections.profile(&declaration.membership.name);
        let filtered = profile.is_some_and(|profile| !profile.filter.is_empty());
        let mut members = vec![
            (
                "profile".to_string(),
                Json::string(declaration.membership.name.as_str()),
            ),
            (
                "target".to_string(),
                Json::string(declaration.emitter().name()),
            ),
            (
                "output".to_string(),
                Json::string(declaration.output.as_str()),
            ),
            ("filtered".to_string(), Json::Bool(filtered)),
        ];
        // The grain is what a filtered view owes its reader, so it travels with
        // the profiles that are filtered. An unfiltered profile withholds
        // nothing, and a grain for a set of nothing is a member that says
        // nothing.
        if filtered {
            members.push((
                "tombstone".to_string(),
                Json::string(
                    profile
                        .map(|profile| profile.tombstone)
                        .unwrap_or(Grain::Counted)
                        .name(),
                ),
            ));
        }
        // A cold reader who opens `output` in the tree finds nothing there for
        // an export built at publish time, so the row says so. Stated only
        // when false, so a descriptor of a corpus that declares none keeps its
        // bytes.
        if !declaration.committed {
            members.push(("committed".to_string(), Json::Bool(false)));
        }
        out.push(Json::Object(members));
    }
    out
}
