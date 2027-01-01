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

use headwater_census::census::{self, Census};
use headwater_census::shelves::Taxonomy;
use headwater_census::walk::Corpus;
use headwater_check::Shape;
use headwater_generate::{plan, Identity, Projections, Runs};
use headwater_graph::anchors::Resolvers;
use headwater_graph::declarations::Declarations;
use headwater_graph::{Config, Graph};
use headwater_query::Surface;
use std::path::{Path, PathBuf};

/// The path the engine fixes for the descriptor.
const DESCRIPTOR: &str = ".headwater/corpus.json";

fn fixtures_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures")
}

/// The descriptor that the plan over the fixture tree writes for an identity
/// whose corpus roots are `roots`, as given.
fn descriptor(roots: &[&str]) -> String {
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
        sites: Vec::new(),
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
