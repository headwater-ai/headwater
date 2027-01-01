// SPDX-License-Identifier: Apache-2.0
//! The descriptor writes each corpus root in its normal form, whoever filled
//! the identity (#2528).
//!
//! A consumer declaration gives its roots in the normal form already, because
//! `headwater_resolve::roots::read` is where a declared root is normalized. So
//! no case that starts from a declaration can tell whether the descriptor
//! normalizes for itself. A caller of the library fills [`Identity`] by hand,
//! and it may write a root as an author would: `./docs/` or `./`. These cases
//! are that caller. The plan is read and nothing is written.
//!
//! The declared sites are held here too (#2550), because the same helper gives
//! the descriptor for an identity that a caller fills.

use headwater_census::census::{self, Census};
use headwater_census::shelves::Taxonomy;
use headwater_census::walk::Corpus;
use headwater_check::Shape;
use headwater_doc::address::AnchorRule;
use headwater_generate::{plan, Identity, Projections, Runs};
use headwater_graph::anchors::Resolvers;
use headwater_graph::declarations::Declarations;
use headwater_graph::{Config, Graph};
use headwater_query::Surface;
use headwater_resolve::sites::Site;
use std::path::{Path, PathBuf};

/// The path the engine fixes for the descriptor.
const DESCRIPTOR: &str = ".headwater/corpus.json";

fn fixtures_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures")
}

/// The descriptor that the plan over the fixture tree writes for an identity
/// whose corpus roots are `roots`, as given, and that declares no site.
fn descriptor(roots: &[&str]) -> String {
    descriptor_with(roots, Vec::new())
}

/// The same descriptor for an identity that declares `sites`.
fn descriptor_with(roots: &[&str], sites: Vec<Site>) -> String {
    let path = fixtures_dir().join("generate.taxonomy.yml");
    let source = std::fs::read_to_string(&path).expect("the fixture taxonomy reads");
    let root = headwater_yaml::load(&source)
        .expect("the fixture taxonomy loads")
        .value
        .as_map()
        .expect("the fixture taxonomy is a mapping")
        .clone();
    let corpus = Corpus::new(fixtures_dir(), "generate");
    let taxonomy = Taxonomy::read(&root).expect("the taxonomy reads");
    let relations = Declarations::read(&root).expect("the declarations read");
    let shape = Shape::read(&root).expect("the shape reads");
    let census: Census = census::take(&corpus, &taxonomy);
    let config = Config::default();
    let graph = Graph::build(
        &census,
        &relations,
        &Resolvers::over(&corpus),
        &corpus,
        &config,
    );
    let surface = Surface::over(&census, &graph, &shape, &taxonomy, &relations, &config);
    let projections = Projections::read(&root).expect("the projections read");
    let identity = Identity {
        corpus_roots: roots.iter().map(|root| root.to_string()).collect(),
        exclusions: Vec::new(),
        sites,
        package: "headwater/fixture".to_string(),
        version: "1.0.0".to_string(),
        lock: "sha256:0000000000000000000000000000000000000000000000000000000000000000".to_string(),
        lock_file: None,
    };
    let plan = plan(
        &surface,
        &census,
        &projections,
        &identity,
        &Runs::default(),
        &[],
    );
    plan.outputs
        .iter()
        .find(|output| output.path == DESCRIPTOR)
        .expect("the plan writes the descriptor")
        .bytes
        .clone()
}

/// One root written `./docs/` is `docs` in the descriptor, in each spelling.
#[test]
fn one_root_filled_by_hand_is_written_in_its_normal_form() {
    for spelling in ["docs", "docs/", "./docs", "./docs/"] {
        let written = descriptor(&[spelling]);
        assert!(
            written.contains("\"root\": \"docs\""),
            "`{spelling}`: {written}"
        );
    }
}

/// The repository root is `.` in the descriptor, never an empty string and
/// never the spelling the caller gave.
#[test]
fn the_repository_root_filled_by_hand_is_written_as_a_dot() {
    for spelling in ["./", ".", "", "./."] {
        let written = descriptor(&[spelling]);
        assert!(
            written.contains("\"root\": \".\""),
            "`{spelling}`: {written}"
        );
    }
}

/// Several roots take the same reading, each one, under `roots`.
#[test]
fn several_roots_filled_by_hand_are_each_written_in_normal_form() {
    let written = descriptor(&["./docs/", "svc//b/./docs"]);
    assert!(written.contains("\"roots\""), "{written}");
    assert!(
        written.contains("\"docs\"") && written.contains("\"svc/b/docs\""),
        "{written}"
    );
    assert!(
        !written.contains("\"./docs/\"") && !written.contains("svc//b"),
        "{written}"
    );
}

/// Each site states its anchor rule where the declaration names one, and a
/// site under the default rule has no `anchors` member, because `both` is a
/// name that no declaration can write (#2550).
#[test]
fn a_site_states_its_anchor_rule_only_where_one_is_declared() {
    let site = |root: &str, anchors| Site {
        written: root.to_string(),
        root: root.to_string(),
        page_extension: None,
        anchors,
    };
    let written = descriptor_with(
        &["docs"],
        vec![
            site("docs/a", AnchorRule::Both),
            site("docs/b", AnchorRule::Github),
            site("docs/c", AnchorRule::Vitepress),
        ],
    );
    let flat = written.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(
        flat.contains(
            "\"sites\": [ { \"root\": \"docs/a\" }, { \"root\": \"docs/b\", \"anchors\": \
             \"github\" }, { \"root\": \"docs/c\", \"anchors\": \"vitepress\" } ],"
        ),
        "{written}"
    );
}
