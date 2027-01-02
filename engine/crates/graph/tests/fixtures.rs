// SPDX-License-Identifier: Apache-2.0
//! The graph fixture tree, and the graph of this repository.
//!
//! The tree under `fixtures/graph/` holds one document per resolution outcome,
//! and `graph.report` records what the build makes of every one of them. The
//! recorded file is the assertion, for the same reason the census records one:
//! the thing under test is what the build *reports*, and a hand-written
//! assertion per case lets a new case arrive with no report at all.
//!
//!     HEADWATER_BLESS=1 cargo test -p headwater-graph --test main fixtures::
//!
//! Read the diff before committing it. A blessed fixture is the change.

use headwater_census::census;
use headwater_census::shelves::Taxonomy;
use headwater_census::walk::{Corpus, Exclusion};
use headwater_graph::anchors::Resolvers;
use headwater_graph::declarations::Declarations;
use headwater_graph::{Config, Detail, Direction, Graph, Target, Unbound};
use std::path::{Path, PathBuf};

fn fixtures_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures")
}

/// One taxonomy source, loaded. The fixture taxonomies here are written whole
/// rather than resolved, because what the graph build reads is a resolved
/// taxonomy and a source with no overlays over it already is one.
fn load_map(path: &Path) -> headwater_yaml::Mapping {
    let source =
        std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    headwater_yaml::load(&source)
        .unwrap_or_else(|errors| panic!("{}: {:?}", path.display(), errors))
        .value
        .as_map()
        .unwrap_or_else(|| panic!("{} is not a mapping", path.display()))
        .clone()
}

/// This repository, resolved. `headwater-resolve` replaced the stand-in that
/// `headwater-census` used to carry.
fn repository(root: &Path) -> headwater_resolve::Repository {
    headwater_resolve::repository(root)
        .unwrap_or_else(|errors| panic!("{}", headwater_resolve::render_errors(&errors)))
}

fn repository_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../..")
        .canonicalize()
        .expect("the repository root")
}

fn compare(recorded: &Path, actual: &str) {
    if std::env::var_os("HEADWATER_BLESS").is_some() {
        std::fs::write(recorded, actual).expect("cannot write the expectation");
        return;
    }
    let expected = std::fs::read_to_string(recorded).unwrap_or_else(|e| {
        panic!(
            "{}: {e}. Run with HEADWATER_BLESS=1 to record it.",
            recorded.display()
        )
    });
    assert_eq!(
        expected,
        actual,
        "\nthe graph no longer matches {}",
        recorded.display()
    );
}

/// The fixture tree, in the shape the build reads it.
fn fixture_graph() -> Graph {
    let corpus = Corpus::new(fixtures_dir(), "graph").excluding(vec![Exclusion::new(
        "graph/excluded/**",
        "a declared exclusion, so that an anchor can resolve into one",
    )]);
    let root = load_map(&fixtures_dir().join("graph.taxonomy.yml"));
    let taxonomy = Taxonomy::read(&root).expect("the fixture taxonomy reads");
    let declarations = Declarations::read(&root).expect("the fixture declarations read");

    let taken = census::take(&corpus, &taxonomy);
    // The claim set is written here and not read from a claim store, because
    // the fixture tree has none. The live graph was the only recorded reading
    // of a `comment-scan` anchor until #2328 stopped the record of it.
    let pattern = declarations
        .anchors
        .iter()
        .find(|anchor| anchor.resolver == "comment-scan")
        .and_then(|anchor| anchor.pattern.clone())
        .expect("the fixture taxonomy declares a comment-scan anchor");
    let resolvers = Resolvers::over(&corpus)
        .with(Box::new(headwater_graph::anchors::CommentScan::new(
            fixtures_dir(),
            pattern,
            std::iter::once("SPEC-FIX-scanned".to_string()).collect(),
        )))
        .expect("the comment-scan resolver is the only one of its name");
    Graph::build(
        &taken,
        &declarations,
        &resolvers,
        &corpus,
        &Config::default(),
    )
}

/// This repository, wired by the taxonomy that types it.
fn corpus_graph() -> Graph {
    let root = repository_root();
    let resolved = repository(&root);
    let corpus = Corpus::declared(
        &root,
        &resolved.consumer.corpus_roots,
        &resolved.consumer.exclusions,
    );
    let resolved = resolved.resolution.taxonomy;
    let taxonomy = Taxonomy::read(&resolved).expect("the resolved taxonomy reads");
    let declarations = Declarations::read(&resolved).expect("the resolved declarations read");

    let taken = census::take(&corpus, &taxonomy);
    // `check-rule` belongs to `headwater-check`, which this crate cannot
    // reach, so this report records every `check_rule` target as having no
    // resolver. `comment-scan` belongs to this crate, and it joins on the
    // condition `main.rs` sets: a declared anchor kind names it with a
    // pattern. Without it this report records every `test_site` edge of this
    // repository as having no resolver, which a run of the verb never does
    // (#1097).
    let resolvers = match declarations
        .anchors
        .iter()
        .find(|anchor| anchor.resolver == "comment-scan")
        .and_then(|anchor| anchor.pattern.clone())
    {
        Some(pattern) => Resolvers::over(&corpus)
            .with(Box::new(headwater_graph::anchors::CommentScan::new(
                &root,
                pattern,
                headwater_graph::anchors::CommentScan::claimed(&root),
            )))
            .expect("the comment-scan resolver is the only one of its name"),
        None => Resolvers::over(&corpus),
    };
    Graph::build(
        &taken,
        &declarations,
        &resolvers,
        &corpus,
        &Config::default(),
    )
}

#[test]
fn the_fixture_tree_builds_to_the_recorded_graph() {
    compare(
        &fixtures_dir().join("graph.report"),
        &fixture_graph().render(Detail::EveryRow),
    );
}

/// The rendering with no count, recorded over the fixture tree.
///
/// [`Graph::render_rows`] writes one record for each citation, with the
/// document that cites the anchor, and [`Graph::render`] writes neither. So
/// `graph.report` cannot hold it, and this record does.
#[test]
fn the_fixture_tree_renders_to_the_recorded_rows() {
    compare(
        &fixtures_dir().join("graph.rows"),
        &fixture_graph().render_rows(),
    );
}

/// The live half: the graph of this repository builds, and it records nothing.
///
/// Until #2328 a file beside this one held one record for each citation of
/// this repository. HW-DR-0154 states why it is gone and what that costs. Each
/// class of target is recorded over the frozen tree.
#[test]
fn this_repository_builds_to_more_than_a_hundred_edge_halves() {
    let graph = corpus_graph();
    assert!(
        graph.edges.len() > 100,
        "only {} edge halves, which is fewer than this repository declares",
        graph.edges.len()
    );
}

/// The population `link.identifier.mismatch` compares is a real one in this
/// repository, so that rule's zero over it is a verdict about links it read
/// and not a count over an empty set. The number is printed, not recorded: a
/// link count moves on nearly every commit.
#[test]
fn this_repository_carries_links_whose_text_is_an_identifier() {
    let graph = corpus_graph();
    let named = graph.identifier_link_count();
    eprintln!(
        "{named} of {} prose links carry an identifier as their text and reach a document with one",
        graph.links.len()
    );
    assert!(named > 100, "only {named}");
    // And the text the bind keeps is the text with markup removed, a code span
    // included, which is how most of this corpus writes an identifier link.
    assert!(
        graph
            .links
            .iter()
            .any(|link| link.names.is_some() && link.text.trim().starts_with("HW-")),
        "no link whose text is an HW- identifier"
    );
}

/// The rendered citations are ordered.
///
/// [`Graph::render_rows`] sorts on the anchor and then on the document that
/// cites it. An unordered rendering would move lines under an edit somewhere
/// else in the corpus. The fixture tree holds six citations, too few to show
/// an order that the build did not sort, so this reads the live corpus.
#[test]
fn the_rendered_citations_are_ordered() {
    let rendered = corpus_graph().render_rows();
    let anchors: Vec<&str> = rendered
        .lines()
        .take_while(|line| !line.is_empty())
        .filter(|line| line.starts_with("  ") && !line.starts_with("    "))
        .collect();
    assert!(
        anchors.len() > 20,
        "only {} anchor citations, so this proves nothing",
        anchors.len()
    );
    let mut sorted = anchors.clone();
    sorted.sort_unstable();
    assert_eq!(anchors, sorted, "the rendered citations are out of order");
}

/// Every declared edge half falls in exactly one class.
///
/// The same property the census asserts about its rows, and it fails the same
/// way: a half that falls outside the closed set is a half that no count holds,
/// and coverage is computed against these counts.
#[test]
fn every_edge_half_falls_in_exactly_one_class() {
    for graph in [fixture_graph(), corpus_graph()] {
        let counted: usize = graph.counts().iter().map(|(_, n)| n).sum();
        assert_eq!(counted, graph.edges.len());
        let links: usize = graph.link_counts().iter().map(|(_, n)| n).sum();
        assert_eq!(links, graph.links.len());
    }
}

/// The two halves of one reciprocal pair are one edge.
///
/// `00-first.md` writes `cites_evidence: EVAL-FIX-alpha` and `alpha.md` writes
/// `cited_by: SPEC-FIX-first`. Both are authored, both are real, and a check
/// that looks for the half nobody wrote has to see them as one triple however
/// the two authors reached for a name.
#[test]
fn both_halves_of_a_reciprocal_pair_normalize_to_one_triple() {
    let graph = fixture_graph();
    let paired: Vec<&headwater_graph::Edge> = graph
        .edges
        .iter()
        .filter(|edge| {
            edge.declared_triple()
                == Some((
                    "SPEC-FIX-first".to_string(),
                    "cites_evidence".to_string(),
                    "EVAL-FIX-alpha".to_string(),
                ))
        })
        .collect();
    assert_eq!(paired.len(), 2, "{paired:#?}");
    let mut written: Vec<(&str, Direction)> = paired
        .iter()
        .map(|edge| (edge.name.as_str(), edge.direction))
        .collect();
    written.sort();
    assert_eq!(
        written,
        [
            ("cited_by", Direction::Inverse),
            ("cites_evidence", Direction::AsDeclared)
        ]
    );
}

/// Two spellings of one anchor are one node, and the second is a repeated
/// triple rather than a second edge.
///
/// This is the correctness root [the check layer](../../../../docs/spec/check-layer.md) names, asserted the only way it can be:
/// a resolver that mis-normalizes reports two edges here and fails nothing.
#[test]
fn two_spellings_of_one_anchor_are_one_node() {
    let graph = fixture_graph();
    let anchors = graph.anchor_nodes();
    let second = anchors
        .iter()
        .find(|node| node.normalized == "graph/spec/01-second.md")
        .expect("the anchor");
    assert_eq!(second.edges, 1, "{anchors:#?}");
    assert!(
        graph.problems.iter().any(|problem| matches!(
            &problem.problem,
            headwater_graph::edges::Problem::RepeatedTriple { target, .. }
                if target == "graph/spec/01-second.md"
        )),
        "the second spelling declared a second edge instead of repeating one"
    );
}

/// An anchor inside a declared exclusion resolves, and says which rule claims
/// it.
#[test]
fn an_anchor_inside_an_exclusion_resolves_and_names_the_rule() {
    let graph = fixture_graph();
    let node = graph
        .anchor_nodes()
        .into_iter()
        .find(|node| node.normalized == "graph/excluded/note.md")
        .expect("the anchor");
    assert_eq!(node.excluded_by.as_deref(), Some("graph/excluded/**"));
}

/// A target that names an untyped document is a different report from a target
/// that names nothing.
///
/// One says fix that document and the other says fix this link. Reported as one
/// class, the first sends its author to repair a link that is already right.
#[test]
fn an_untyped_target_and_a_target_that_is_nothing_are_two_reports() {
    let graph = fixture_graph();
    let unbound: Vec<(&str, &Unbound)> = graph
        .edges
        .iter()
        .filter_map(|edge| match &edge.target {
            Target::Unbound(unbound) => Some((edge.raw_target.as_str(), unbound)),
            _ => None,
        })
        .collect();

    let untyped = unbound
        .iter()
        .find(|(raw, _)| *raw == "SPEC-FIX-unshelved")
        .expect("the untyped target");
    assert!(
        matches!(untyped.1, Unbound::NotTyped { path, .. } if path == "graph/notes/loose.md"),
        "{:?}",
        untyped.1
    );

    let nothing = unbound
        .iter()
        .find(|(raw, _)| *raw == "EVAL-FIX-nowhere")
        .expect("the target that is nothing");
    assert!(
        matches!(nothing.1, Unbound::NoSuchTarget { .. }),
        "{:?}",
        nothing.1
    );

    let no_resolver = unbound
        .iter()
        .find(|(raw, _)| *raw == "12345")
        .expect("the anchor kind with no resolver");
    assert!(
        matches!(no_resolver.1, Unbound::NoResolver { resolver, .. } if resolver == "ado-snapshot"),
        "{:?}",
        no_resolver.1
    );
}

/// A quoted link belongs to another author, and never to this document.
#[test]
fn a_quoted_link_is_counted_and_never_bound() {
    let graph = fixture_graph();
    assert_eq!(graph.skipped.quoted, 1);
    // `00-first.md` writes the same destination twice: once in its own prose,
    // and once inside a block quote. One of the two is this document's.
    let bound = graph
        .links
        .iter()
        .filter(|link| {
            link.source_path == "graph/spec/00-first.md" && link.destination == "../no-such-file.md"
        })
        .count();
    assert_eq!(bound, 1, "the quoted link reached the binding");
}

/// The typed document that writes the destinations of the next two cases. It
/// is typed because only a classified document has its links read
/// (HW-DR-0177): before #1983 these destinations were written in
/// `notes/loose.md`, which no shelf claims.
const SOURCE: &str = "graph/spec/10-destinations.md";

/// An untyped file has no link bound, whatever its links point at (#1983).
/// `notes/loose.md` has front matter, so the census parsed its body, and its
/// one link names nothing. Before #1983 that link was bound and reported.
#[test]
fn no_link_of_an_untyped_file_is_bound() {
    let graph = fixture_graph();
    let from_loose: Vec<_> = graph
        .links
        .iter()
        .filter(|link| link.source_path == "graph/notes/loose.md")
        .collect();
    assert!(from_loose.is_empty(), "{from_loose:#?}");
}

/// One destination is read twice, and a file may wear either spelling.
///
/// `spec/10-destinations.md` writes two escaped destinations. `a%20spaced.md` means the
/// file `a spaced.md`, which is how CommonMark spells a space in a path.
/// `a%20literal.md` means the file of that exact name, which no disk decodes.
/// A binder that read only the bytes the author typed would lose the first,
/// and one that decoded before looking would lose the second, so this pair is
/// what holds the binder to reading both.
///
/// It is a pair rather than one case because `link.path.unresolved` is an
/// error that stops a commit, and the first corpus to meet it with a space in
/// a filename would have met a red gate on correct Markdown.
#[test]
fn a_destination_binds_under_either_reading_of_its_escapes() {
    let graph = fixture_graph();
    for (destination, path) in [
        ("../notes/a%20spaced.md", "graph/notes/a spaced.md"),
        ("../notes/a%20literal.md", "graph/notes/a%20literal.md"),
    ] {
        let link = graph
            .links
            .iter()
            .find(|link| link.source_path == SOURCE && link.destination == destination)
            .unwrap_or_else(|| panic!("`{destination}` reached the binding"));
        assert!(
            !link.binding.is_broken(),
            "`{destination}` is `{path}`: {:#?}",
            link.binding
        );
        assert!(
            format!("{}", link.binding).contains(path),
            "and it names that file: {:#?}",
            link.binding
        );
    }

    // The negative half, and it is what makes the pair above a measurement.
    // `a%20missing.md` stands under neither reading, so reading a destination
    // twice must still report it. A fix that removed the false positive and
    // took a true positive with it would be worse than the defect, and only
    // this case tells the two apart.
    let missing = graph
        .links
        .iter()
        .find(|link| link.source_path == SOURCE && link.destination == "../notes/a%20missing.md")
        .expect("`../notes/a%20missing.md` reached the binding");
    assert!(missing.binding.is_broken(), "{:#?}", missing.binding);
    assert!(
        format!("{}", missing.binding).contains("graph/notes/a%20missing.md"),
        "and the report names the destination the author wrote: {:#?}",
        missing.binding
    );
}

/// A query string leaves the path, and a leading separator reads from the root.
///
/// Both shapes are legal Markdown that no file of this corpus writes, so the
/// first adopter to write one meets whatever this binder does with it. A query
/// string is not part of a filename in any reader, and a destination that opens
/// with `/` is written from the root of the site rather than from the directory
/// of the citing document. `link.path.unresolved` is an error that stops a
/// commit, so each shape is a pair here: the reading has to find the file that
/// stands under it, and it has to keep reporting the one that stands nowhere.
///
/// The negative half is the point. Dropping everything after `?`, or giving up
/// on a leading `/`, would remove the false positive and take a true positive
/// with it. The rendered binding is asserted as well as `is_broken`, because a
/// report that names a path nobody wrote is a defect of its own: the joined
/// reading of `/graph/notes/x.md` doubled the citing directory in front of it.
#[test]
fn a_query_string_leaves_the_path_and_a_leading_separator_reads_from_the_root() {
    let graph = fixture_graph();
    let bound = |destination: &str| {
        graph
            .links
            .iter()
            .find(|link| link.source_path == SOURCE && link.destination == destination)
            .unwrap_or_else(|| panic!("`{destination}` reached the binding"))
    };

    for (destination, path) in [
        ("00-first.md?v=2", "graph/spec/00-first.md"),
        ("/graph/spec/01-second.md", "graph/spec/01-second.md"),
    ] {
        let link = bound(destination);
        assert!(
            !link.binding.is_broken(),
            "`{destination}` is `{path}`: {:#?}",
            link.binding
        );
        assert!(
            format!("{}", link.binding).contains(path),
            "and it names that file: {:#?}",
            link.binding
        );
    }

    // The negative half, and it is what makes each pair above a measurement.
    let query = bound("../notes/no-such-note.md?v=2");
    assert!(query.binding.is_broken(), "{:#?}", query.binding);
    let rendered = format!("{}", query.binding);
    assert!(
        rendered.contains("graph/notes/no-such-note.md"),
        "the report names the path the author wrote: {rendered}"
    );
    assert!(
        !rendered.contains("?v=2"),
        "and the query string never reached the filename: {rendered}"
    );

    let rooted = bound("/graph/notes/no-such-root-file.md");
    assert!(rooted.binding.is_broken(), "{:#?}", rooted.binding);
    let rendered = format!("{}", rooted.binding);
    assert!(
        rendered.contains("/graph/notes/no-such-root-file.md"),
        "the report names the destination the author wrote: {rendered}"
    );
    assert!(
        !rendered.contains("graph/spec/graph/notes/"),
        "and the citing directory is never joined in front of it: {rendered}"
    );
}

/// The same shapes under a declared site (HW-DR-0179). The site that holds
/// the citing document reads a leading `/` from its own root, which replaces
/// the repository root, and a declared page extension gives each reading a
/// page form tried before the path as written. Each shape is a pair again: the
/// form the builder serves binds, and the repository-rooted form that the
/// table above binds is broken under the site, as it is on the site.
#[test]
fn a_declared_site_reads_a_leading_separator_and_a_page_from_its_own_root() {
    let page = |id: &str| format!("---\nid: SPEC-FIX-{id}\ndoc_type: design_spec\n---\n\n# {id}\n");
    let citing = "---\nid: SPEC-FIX-citer\ndoc_type: design_spec\n---\n\n# Citer\n\n\
        [a](/spec/second) [b](/spec/second.html) [c](/spec/second.md) [d](/spec/) [e](/) \
        [f](./second) [g](/spec/guide#x) [h](/spec/Second%20Page) [i](/graph/spec/second.md) \
        [j](/spec/no-such) [k](./no-such) [l](/spec/guide/)\n";
    let site = |extension: Option<&str>| headwater_resolve::sites::Site {
        written: "graph".to_string(),
        root: "graph".to_string(),
        page_extension: extension.map(str::to_string),
        anchors: headwater_doc::address::AnchorRule::Both,
    };
    let files = [
        ("graph/spec/citer.md", citing.to_string()),
        ("graph/spec/second.md", page("second")),
        ("graph/spec/index.md", page("index")),
        ("graph/index.md", page("home")),
        ("graph/spec/guide.md", page("guide")),
        ("graph/spec/guide/inner.md", page("inner")),
        ("graph/spec/Second Page.md", page("spaced")),
    ];
    let files: Vec<(&str, &str)> = files
        .iter()
        .map(|(path, text)| (*path, text.as_str()))
        .collect();
    let (_dir, graph) = scratch_corpus_sited("sited", &files, vec![site(Some(".md"))]);
    let bound = |destination: &str| {
        graph
            .links
            .iter()
            .find(|link| {
                link.source_path == "graph/spec/citer.md" && link.destination == destination
            })
            .unwrap_or_else(|| panic!("`{destination}` reached the binding"))
            .binding
            .to_string()
    };
    for (destination, path) in [
        ("/spec/second", "graph/spec/second.md (typed)"),
        ("/spec/second.html", "graph/spec/second.md (typed)"),
        ("/spec/second.md", "graph/spec/second.md (typed)"),
        ("/spec/", "graph/spec/index.md (typed)"),
        ("/", "graph/index.md (untyped)"),
        ("./second", "graph/spec/second.md (typed)"),
        // The page beside a directory of its name, which the page form takes
        // first, so the fragment is read on the page.
        ("/spec/guide#x", "graph/spec/guide.md (typed)"),
        // The percent-decoded reading has its page form too.
        ("/spec/Second%20Page", "graph/spec/Second Page.md (typed)"),
        // A directory with no index page binds as the directory, as written.
        ("/spec/guide/", "graph/spec/guide, outside the corpus root"),
    ] {
        assert_eq!(bound(destination), path, "`{destination}`");
    }
    for (destination, missing) in [
        (
            "/graph/spec/second.md",
            "no `/graph/spec/second.md` in the repository",
        ),
        ("/spec/no-such", "no `/spec/no-such` in the repository"),
        ("./no-such", "no `graph/spec/no-such` in the repository"),
    ] {
        assert_eq!(bound(destination), missing, "`{destination}`");
    }

    // With no page extension the site still reads `/` from its root, and a
    // page link is read as written.
    let (_dir, bare) = scratch_corpus_sited("sited-bare", &files, vec![site(None)]);
    let bare_bound = |destination: &str| {
        bare.links
            .iter()
            .find(|link| link.destination == destination)
            .expect("the link")
            .binding
            .to_string()
    };
    assert_eq!(
        bare_bound("/spec/second.md"),
        "graph/spec/second.md (typed)"
    );
    assert_eq!(
        bare_bound("/spec/second"),
        "no `/spec/second` in the repository"
    );
    assert_eq!(
        bare_bound("/graph/spec/second.md"),
        "no `/graph/spec/second.md` in the repository"
    );
}

/// A generated document that declares an identity is a node at both ends.
///
/// [The engine architecture](../../../../docs/spec/engine-architecture.md#projections) says
/// no check reads a generated document, and the reason it gives is that an
/// author cannot repair its content in the file. That reason is about checks.
/// The identity of such a file comes from the declaration that writes it, and
/// `generate --check` is what holds it, so the graph reads it like any other
/// document.
///
/// Reading the exemption as a statement about identity is what left a
/// projection able to write only a file that nothing cites.
#[test]
fn a_generated_document_that_declares_an_identity_is_a_node_at_both_ends() {
    let graph = fixture_graph();

    let node = graph
        .index
        .node("SPEC-FIX-generated")
        .expect("the generated document is on the node shelf");
    assert_eq!(node.path, "graph/spec/06-generated-register.md");
    assert_eq!(node.kind.as_deref(), Some("design_spec"));

    // The target end: another document names it, and the edge binds to a
    // document rather than to nothing.
    let named = graph
        .edges
        .iter()
        .find(|edge| edge.raw_target == "SPEC-FIX-generated")
        .expect("an edge names it");
    assert!(
        matches!(&named.target, Target::Document { path, .. }
            if path == "graph/spec/06-generated-register.md"),
        "{:?}",
        named.target
    );

    // The source end: it declares an edge of its own, and that edge has a
    // source like any other.
    let declared = graph
        .edges
        .iter()
        .find(|edge| edge.source.id == "SPEC-FIX-generated")
        .expect("it declares an edge");
    assert_eq!(declared.source.kind, "design_spec");
    assert!(declared.is_bound(), "{:?}", declared.target);
}

/// The graph and the census are two accounts of one corpus, and every node of
/// the first is a row of the second that resolved a kind.
#[test]
fn every_node_of_the_graph_is_a_row_of_the_census_that_resolved_a_kind() {
    let root = repository_root();
    let resolved = repository(&root);
    let corpus = Corpus::declared(
        &root,
        &resolved.consumer.corpus_roots,
        &resolved.consumer.exclusions,
    );
    let taxonomy = Taxonomy::read(&resolved.resolution.taxonomy).expect("reads");
    let taken = census::take(&corpus, &taxonomy);
    let graph = corpus_graph();

    for node in &graph.index.typed {
        let row = taken
            .rows
            .iter()
            .find(|row| row.path == node.path)
            .unwrap_or_else(|| panic!("{} is a node and absent from the census", node.path));
        assert!(
            row.outcome.node().is_some(),
            "{} is a node and its row resolved no kind",
            node.path
        );
    }
    for edge in &graph.edges {
        assert!(
            graph.index.node(&edge.source.id).is_some(),
            "{} declares an edge and is not a node",
            edge.source.path
        );
    }
}

/// An imported edge and an authored one are two different things in the graph.
///
/// [The check layer](../../../../docs/spec/check-layer.md#the-correctness-roots)
/// names an importer a correctness root because "a wrong imported edge produces
/// a *correct* check result over a *wrong* graph". Nothing downstream can act on
/// that unless the graph holds the difference, so this asserts that it does.
///
/// [Q4](../../../../docs/decisions/0004-relation-storage.md) puts the value on
/// the relation type, so the grain of the distinction is a relation and never an
/// edge instance. That is the limit as well as the mechanism: two edges of one
/// relation read alike here whatever wrote them, and `headwater_import` is what
/// makes the relation grain hold by refusing to write any other one.
#[test]
fn an_imported_edge_and_an_authored_edge_differ_in_the_graph() {
    let graph = fixture_graph();

    let imported: Vec<&str> = graph
        .edges
        .iter()
        .filter(|edge| edge.created_by.as_deref() == Some("import"))
        .map(|edge| edge.declared.as_str())
        .collect();
    assert_eq!(
        imported,
        vec!["audited_by"],
        "the fixture taxonomy declares one relation an importer may write"
    );

    let authored = graph
        .edges
        .iter()
        .filter(|edge| edge.created_by.as_deref() == Some("author"))
        .count();
    assert!(
        authored > 0,
        "the fixture tree declares authored edges too, or the comparison has one side"
    );

    // The half an author wrote and the half the inverse of it wrote carry one
    // value, because the value is the relation's and not the writer's.
    for edge in &graph.edges {
        if edge.declared == "cites_evidence" {
            assert_eq!(
                edge.created_by.as_deref(),
                Some("author"),
                "{} writes `{}` and reads as a different creator from its own relation",
                edge.source.path,
                edge.name
            );
        }
    }
}

/// A small corpus written into a scratch directory beside the fixture
/// taxonomy, removed when it drops. The test name keys it, because cargo runs
/// the cases of one target as threads of one process and a pid alone races.
struct Scratch(PathBuf);

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn scratch_corpus(name: &str, files: &[(&str, &str)]) -> (Scratch, Graph) {
    scratch_corpus_claiming(name, files, None)
}

/// [`scratch_corpus`], read under the sites `corpus.sites` would declare
/// (HW-DR-0179).
fn scratch_corpus_sited(
    name: &str,
    files: &[(&str, &str)],
    sites: Vec<headwater_resolve::sites::Site>,
) -> (Scratch, Graph) {
    scratch_corpus_with(name, files, None, sites)
}

/// [`scratch_corpus`], with the declarations that say which `id` values count
/// (HW-DR-0166).
fn scratch_corpus_claiming(
    name: &str,
    files: &[(&str, &str)],
    claims: Option<headwater_graph::Claims>,
) -> (Scratch, Graph) {
    scratch_corpus_with(name, files, claims, Vec::new())
}

fn scratch_corpus_with(
    name: &str,
    files: &[(&str, &str)],
    claims: Option<headwater_graph::Claims>,
    sites: Vec<headwater_resolve::sites::Site>,
) -> (Scratch, Graph) {
    let dir = Scratch(
        std::env::temp_dir().join(format!("headwater-graph-{name}-{}", std::process::id())),
    );
    let _ = std::fs::remove_dir_all(&dir.0);
    for (path, text) in files {
        let at = dir.0.join(path);
        std::fs::create_dir_all(at.parent().expect("a parent")).expect("mkdir");
        std::fs::write(&at, text).expect("write");
    }
    let corpus = Corpus::new(dir.0.clone(), "graph").sited(sites);
    let root = load_map(&fixtures_dir().join("graph.taxonomy.yml"));
    let taxonomy = Taxonomy::read(&root).expect("the fixture taxonomy reads");
    let declarations = Declarations::read(&root).expect("the fixture declarations read");
    let taken = census::take(&corpus, &taxonomy);
    let config = Config {
        former_identifier_facet: Some("former_ids".to_string()),
        claims,
        ..Config::default()
    };
    let graph = Graph::build(
        &taken,
        &declarations,
        &Resolvers::over(&corpus),
        &corpus,
        &config,
    );
    (dir, graph)
}

/// A former identifier names the document that carried it (#2025).
///
/// [Authoring and lifecycle](../../../../docs/spec/authoring-and-lifecycle.md#identifiers)
/// says that given an identifier and nothing else, the engine resolves it to a
/// path. A document that changed its identifier lists the old one, and an edge
/// written to the old one binds to the document under its live identifier.
#[test]
fn a_former_identifier_resolves_to_the_document_that_carried_it() {
    let (_dir, graph) = scratch_corpus(
        "former",
        &[
            (
                "graph/evaluations/renamed.md",
                "---\nid: EVAL-FIX-new\nformer_ids:\n  - EVAL-OLD-7\n---\n\n# Renamed\n",
            ),
            (
                "graph/evaluations/scalar.md",
                "---\nid: EVAL-FIX-scalar\nformer_ids: EVAL-OLD-8\n---\n\n# Scalar\n",
            ),
            (
                "graph/notes/untyped.md",
                "---\nid: SPEC-FIX-untyped\nformer_ids: [SPEC-OLD-u]\n---\n\n# Untyped\n",
            ),
            (
                "graph/spec/citer.md",
                "---\nid: SPEC-FIX-citer\ndoc_type: design_spec\nrelations:\n  traces_to:\n    - EVAL-OLD-7\n    - EVAL-OLD-8\n    - SPEC-OLD-u\n---\n\n# Citer\n",
            ),
        ],
    );

    // The facet takes one word as well as a list of them.
    let scalar = graph
        .edges
        .iter()
        .find(|edge| edge.raw_target == "EVAL-OLD-8")
        .expect("the edge written to the scalar former identifier");
    assert!(
        matches!(&scalar.target, Target::Document { id, .. } if id == "EVAL-FIX-scalar"),
        "{:?}",
        scalar.target
    );

    // A former identifier of a document with no kind is the near miss its live
    // identifier would be: fix that document, not this link.
    let untyped = graph
        .edges
        .iter()
        .find(|edge| edge.raw_target == "SPEC-OLD-u")
        .expect("the edge written to the untyped document's former identifier");
    assert!(
        matches!(&untyped.target, Target::Unbound(Unbound::NotTyped { path, .. })
            if path == "graph/notes/untyped.md"),
        "{:?}",
        untyped.target
    );

    let edge = graph
        .edges
        .iter()
        .find(|edge| edge.raw_target == "EVAL-OLD-7")
        .expect("the edge written to the former identifier");
    assert!(
        matches!(&edge.target, Target::Document { id, path, .. }
            if id == "EVAL-FIX-new" && path == "graph/evaluations/renamed.md"),
        "{:?}",
        edge.target
    );

    let node = graph
        .index
        .node("EVAL-OLD-7")
        .expect("a former identifier names a node");
    assert_eq!(
        node.id, "EVAL-FIX-new",
        "the node answers its live identifier"
    );
    assert!(
        graph.index.defects.is_empty(),
        "one former identifier on one document is no defect: {:?}",
        graph.index.defects
    );
}

/// A former identifier is never reused either, so one that equals a live
/// identifier, or that two documents list, is an identifier claimed twice.
/// The collision says it involves a former identifier when either claim is
/// one, including when the earlier claim in path order is the former one. A
/// document that lists one value twice, or its own identifier, claims nothing
/// twice against anybody.
#[test]
fn a_former_identifier_claimed_twice_is_a_duplicate() {
    let (_dir, graph) = scratch_corpus(
        "former-twice",
        &[
            (
                "graph/evaluations/0.md",
                "---\nid: EVAL-FIX-0\nformer_ids: [EVAL-FIX-z]\n---\n\n# Zero\n",
            ),
            (
                "graph/evaluations/a.md",
                "---\nid: EVAL-FIX-a\nformer_ids: [EVAL-OLD-9]\n---\n\n# A\n",
            ),
            (
                "graph/evaluations/b.md",
                "---\nid: EVAL-FIX-b\nformer_ids: [EVAL-OLD-9]\n---\n\n# B\n",
            ),
            (
                "graph/evaluations/c.md",
                "---\nid: EVAL-FIX-c\nformer_ids: [EVAL-FIX-a]\n---\n\n# C\n",
            ),
            (
                "graph/evaluations/self.md",
                "---\nid: EVAL-FIX-self\nformer_ids: [EVAL-FIX-self, EVAL-OLD-s, EVAL-OLD-s]\n---\n\n# Self\n",
            ),
            (
                "graph/evaluations/z.md",
                "---\nid: EVAL-FIX-z\n---\n\n# Z\n",
            ),
            (
                "graph/spec/citer.md",
                "---\nid: SPEC-FIX-citer\ndoc_type: design_spec\nrelations:\n  traces_to:\n    - EVAL-FIX-a\n---\n\n# Citer\n",
            ),
        ],
    );

    // A live identifier wins over the same value listed as former, so an edge
    // to `EVAL-FIX-a` still reaches the document that holds it live, whatever
    // order the two documents sort in.
    let live = graph
        .index
        .node("EVAL-FIX-a")
        .expect("the live identifier names a node");
    assert_eq!(live.path, "graph/evaluations/a.md");
    let edge = graph
        .edges
        .iter()
        .find(|edge| edge.raw_target == "EVAL-FIX-a")
        .expect("the edge written to the contested identifier");
    assert!(
        matches!(&edge.target, Target::Document { path, .. } if path == "graph/evaluations/a.md"),
        "{:?}",
        edge.target
    );

    let duplicates: Vec<(&str, &str, &str, bool)> = graph
        .index
        .defects
        .iter()
        .filter_map(|reported| match &reported.defect {
            headwater_graph::index::Defect::Duplicate {
                id, other, former, ..
            } => Some((reported.path.as_str(), id.as_str(), other.as_str(), *former)),
            _ => None,
        })
        .collect();
    assert_eq!(
        duplicates,
        vec![
            (
                "graph/evaluations/b.md",
                "EVAL-OLD-9",
                "graph/evaluations/a.md",
                true
            ),
            (
                "graph/evaluations/c.md",
                "EVAL-FIX-a",
                "graph/evaluations/a.md",
                true
            ),
            (
                "graph/evaluations/z.md",
                "EVAL-FIX-z",
                "graph/evaluations/0.md",
                true
            ),
        ],
        "{:?}",
        graph.index.defects
    );
}

/// HW-DR-0166: an `id` value, live or former, is compared only where the kind
/// of its document declares a scheme or a declared pattern admits the value.
/// The fixture kind `evaluation` declares none here, so only the value that
/// the pattern admits is a clash. Given the kind, every value is.
#[test]
fn a_value_no_scheme_covers_is_kept_and_not_compared() {
    let files: &[(&str, &str)] = &[
        (
            "graph/evaluations/a.md",
            "---\nid: index\nformer_ids: [EVAL-OLD-01, legacy]\n---\n\n# A\n",
        ),
        (
            "graph/evaluations/b.md",
            "---\nid: index\nformer_ids: [EVAL-OLD-01, legacy]\n---\n\n# B\n",
        ),
    ];
    let template = headwater_meta::identifier::Template::parse("{namespace}-OLD-{seq:02d}", "EVAL")
        .expect("the fixture pattern parses");
    let duplicates = |graph: &Graph| -> Vec<(String, String)> {
        graph
            .index
            .defects
            .iter()
            .filter_map(|reported| match &reported.defect {
                headwater_graph::index::Defect::Duplicate { id, .. } => {
                    Some((reported.path.clone(), id.clone()))
                }
                _ => None,
            })
            .collect()
    };

    let (_dir, graph) = scratch_corpus_claiming(
        "foreign-id-pattern",
        files,
        Some(headwater_graph::Claims {
            templates: vec![template.clone()],
            kinds: Default::default(),
        }),
    );
    assert_eq!(
        duplicates(&graph),
        vec![(
            "graph/evaluations/b.md".to_string(),
            "EVAL-OLD-01".to_string()
        )],
        "only the former value the pattern admits is compared: {:?}",
        graph.index.defects
    );
    // Kept, and marked: the index still answers the value, and no typed
    // document reads as one with no identifier.
    let kept = graph
        .index
        .node("index")
        .expect("the value stays in the index");
    assert!(!kept.counts, "{kept:?}");
    assert!(!graph.index.counts("legacy", Some("evaluation")));
    assert!(graph.index.defects.iter().all(|reported| !matches!(
        reported.defect,
        headwater_graph::index::Defect::NoIdentifier { .. }
    )));

    let (_dir, graph) = scratch_corpus_claiming(
        "foreign-id-kind",
        files,
        Some(headwater_graph::Claims {
            templates: vec![template],
            kinds: ["evaluation".to_string()].into_iter().collect(),
        }),
    );
    assert_eq!(
        duplicates(&graph),
        vec![
            ("graph/evaluations/b.md".to_string(), "index".to_string()),
            (
                "graph/evaluations/b.md".to_string(),
                "EVAL-OLD-01".to_string()
            ),
            ("graph/evaluations/b.md".to_string(), "legacy".to_string()),
        ],
        "a kind that declares a scheme makes every value of its documents count: {:?}",
        graph.index.defects
    );
}

/// A `governs` target that opens with `{consumer}/` is for the consumers of
/// the corpus (HW-DR-0210). The mark is read on a relation of the `governance`
/// family alone, it stays with the one member that carries it, and an edge
/// that reaches nothing has no digest.
#[test]
fn a_governs_target_for_the_consumers_binds_with_zero_entries() {
    let (_dir, graph) = scratch_corpus(
        "consumer",
        &[
            ("src/a.rs", "fn a() {}\n"),
            (
                "graph/spec/marked.md",
                "---\nid: SPEC-FIX-marked\ndoc_type: design_spec\nrelations:\n  governs:\n    - \"{consumer}/src/*.java\"\n    - \"{consumer}/src/a*.rs\"\n    - \"src/*.rs\"\n    - [\"{consumer}/lib/*.java\", \"{consumer}/lib/*.kt\"]\n    - [\"{consumer}/src/*.kt\", \"src/?.rs\"]\n  traces_to:\n    - \"{consumer}/src/a.rs\"\n---\n\n# Marked\n",
            ),
        ],
    );

    let governs: Vec<_> = graph
        .edges
        .iter()
        .filter(|edge| edge.name == "governs")
        .map(|edge| {
            let reach = edge.target.reach().expect("the target binds");
            let Target::Anchor { revision, .. } = &edge.target else {
                panic!("{:?}", edge.target);
            };
            (reach.total, reach.consumers, revision.get().is_some())
        })
        .collect();
    let marks = |marked: &[&str]| -> Vec<String> {
        marked.iter().map(|pattern| pattern.to_string()).collect()
    };
    assert_eq!(
        governs,
        vec![
            (0, marks(&["src/*.java"]), false),
            (1, marks(&["src/a*.rs"]), true),
            (1, marks(&[]), true),
            (0, marks(&["lib/*.java", "lib/*.kt"]), false),
            (1, marks(&["src/*.kt"]), true),
        ]
    );

    // The report names a pattern that is marked and matched nothing, and no
    // other one.
    let mut unmatched: Vec<String> = graph
        .anchor_nodes()
        .into_iter()
        .flat_map(|node| node.unmatched)
        .collect();
    unmatched.sort();
    assert_eq!(
        unmatched,
        ["lib/*.java", "lib/*.kt", "src/*.java", "src/*.kt"]
    );

    // Evidence that is not in the tree is not evidence, so the mark is refused
    // there, also where the file exists.
    let traced = graph
        .edges
        .iter()
        .find(|edge| edge.name == "traces_to")
        .expect("the evidence edge");
    assert!(
        matches!(&traced.target, Target::Unbound(Unbound::NoSuchTarget { also_tried, .. })
            if also_tried[0].contains("only a relation of the `governance` family")),
        "{:?}",
        traced.target
    );
}
