// SPDX-License-Identifier: Apache-2.0
//! A blank `id`, and a target that is the path of a document (#2862).
//!
//! The tree under `fixtures/blank-id/` holds one note for each null spelling,
//! a note whose `id` is the quoted text `"~"`, and a note that names five
//! files by their paths under a relation that admits no anchor. The binary's
//! side of both is `blank_target.rs` in `headwater-cli`.

use headwater_census::census;
use headwater_census::shelves::Taxonomy;
use headwater_census::walk::Corpus;
use headwater_graph::anchors::Resolvers;
use headwater_graph::declarations::Declarations;
use headwater_graph::{Config, Detail, Direction, Graph, Target, Unbound};
use std::path::Path;

fn build() -> Graph {
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures");
    let source = std::fs::read_to_string(fixtures.join("blank-id.taxonomy.yml"))
        .expect("the fixture taxonomy");
    let root = headwater_yaml::load(&source)
        .expect("the fixture taxonomy loads")
        .value
        .as_map()
        .expect("a mapping")
        .clone();
    let corpus = Corpus::new(fixtures, "blank-id");
    let taxonomy = Taxonomy::read(&root).expect("the taxonomy reads");
    Graph::build(
        &census::take(&corpus, &taxonomy),
        &Declarations::read(&root).expect("the declarations read"),
        &Resolvers::over(&corpus),
        &corpus,
        &Config::default(),
    )
}

#[test]
fn a_null_id_is_the_empty_text_and_a_quoted_tilde_is_a_word() {
    let graph = build();
    for (name, id) in [
        ("no-value", ""),
        ("tilde", ""),
        ("null", ""),
        ("quoted", "~"),
        ("real", "NOTE-FIX-real"),
    ] {
        let node = graph
            .index
            .typed_at(&format!("blank-id/notes/{name}.md"))
            .unwrap_or_else(|| panic!("{name} is a node"));
        assert_eq!(node.id, id, "{name}");
        assert_eq!(node.counts, !id.is_empty(), "{name}");
    }
    assert!(
        graph.index.defects.iter().all(|reported| !matches!(
            reported.defect,
            headwater_graph::index::Defect::Duplicate { .. }
        )),
        "{:?}",
        graph.index.defects
    );
}

#[test]
fn a_path_target_names_the_document_that_stands_there() {
    let graph = build();
    let said: Vec<(&Unbound, String)> = graph
        .edges
        .iter()
        .map(|edge| match &edge.target {
            Target::Unbound(unbound) => (unbound, unbound.to_string()),
            other => panic!("{} binds to {other:?}", edge.raw_target),
        })
        .collect();
    let [tilde, absent, real, stray, plain] = said.as_slice() else {
        panic!("five targets, and the graph holds {said:?}");
    };

    for ((unbound, says), name) in [(tilde, "tilde"), (absent, "absent")] {
        let at = format!("blank-id/notes/{name}.md");
        assert!(
            matches!(unbound, Unbound::DocumentByPath { id, path } if id.is_empty() && *path == at),
            "{unbound:?}"
        );
        assert_eq!(
            *says,
            format!("is the path of {at}, which has no identifier, and a relation names a document by its identifier")
        );
    }
    assert_eq!(
        real.1,
        "is the path of `NOTE-FIX-real` (blank-id/notes/real.md), and a relation names a document by its identifier"
    );
    assert!(
        matches!(&stray.0, Unbound::NotTyped { path, by_path: Some(id), .. }
            if path == "blank-id/loose/stray.md" && id.is_empty()),
        "{stray:?}"
    );
    // No kind and no `id`, so nothing says that a document was meant.
    assert!(
        matches!(&plain.0, Unbound::NoSuchTarget { path: true, .. }),
        "{plain:?}"
    );
}

/// Both ends of an edge are named by path where the `id` is blank, in its
/// triple in each direction and in the printed graph (#2910).
#[test]
fn an_edge_names_the_path_of_a_blank_end() {
    let mut graph = build();
    let edge = &mut graph.edges[0];
    edge.source.id = "  ".to_string();
    edge.target = Target::Document {
        id: String::new(),
        path: "blank-id/notes/tilde.md".to_string(),
        kind: "note".to_string(),
    };
    let (from, to) = ("blank-id/notes/names.md", "blank-id/notes/tilde.md");
    let triple =
        |from: &str, to: &str| Some((from.to_string(), "rests_on".to_string(), to.to_string()));
    assert_eq!(edge.triple(), (from, "rests_on", to.to_string()));
    assert_eq!(edge.declared_triple(), triple(from, to));
    edge.direction = Direction::Inverse;
    assert_eq!(edge.declared_triple(), triple(to, from));

    graph.edges[1].source.id = String::new();
    graph.edges[1].target = Target::Anchor {
        anchor_kind: "code_path".to_string(),
        resolver: "source-tree".to_string(),
        normalized: "src/a.rs".to_string(),
        excluded_by: None,
        revision: headwater_graph::anchors::Revision::known(None),
        patterns: Vec::new(),
    };
    let shown = graph.render(Detail::EveryRow) + &graph.render_rows();
    for line in [
        format!("  {from} --rests_on--> {to}\n"),
        format!("    cited by {from}\n"),
    ] {
        assert!(shown.contains(&line), "{line}\n{shown}");
    }
}
