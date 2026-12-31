// SPDX-License-Identifier: Apache-2.0
//! A shelf path that opens with `{root}` is read from the corpus root
//! (#2340, HW-DR-0146).
//!
//! # The defect this file exists for
//!
//! An organization shares one taxonomy across several repositories, and each
//! repository keeps its corpus in a different folder: `docs`, `docs/planner`,
//! `doc/engineering`. A shelf path was matched against the repository-relative
//! path of a file, so one shared shelf could type the documents of one
//! repository at most. On engine 0.8.9 the adopter measured 2 of 3 documents
//! untyped, 0 findings and exit 0. The fix is a first segment `{root}`, which
//! `taxonomy resolve` replaces with the consumer's corpus root and writes into
//! the lock.
//!
//! # Why these cases drive the binary
//!
//! The claim is about what a strict run types, reports and exits with, on the
//! terms `discriminator_unresolved.rs` states. Each case assembles a scratch
//! repository from this repository's taxonomy, as `corpus_roots.rs` does,
//! swaps its one corpus root, adds shelves to the overlay, and runs the built
//! binary.

use std::path::{Path, PathBuf};
use std::process::Command;

fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../..")
        .canonicalize()
        .expect("the repository root resolves")
}

/// The declaration's one root, as this repository writes it.
const ONE_ROOT: &str = "  root: docs\n";

/// The shared shelf. One text, byte for byte, in every repository of the
/// decisive case. Heterogeneous, for the reason `bound_facet.rs` gives.
const SHARED: &str = "
  shelves.shared_proposals:
    path: \"{root}/proposals/**\"
    homogeneous: false
    discriminator: doc_type
    kinds: [review_record]
";

/// A scratch repository holding this repository's taxonomy, with the corpus
/// block `corpus` declared, `overlay` added to the overlay, and nothing else.
pub(crate) struct Root {
    pub(crate) at: PathBuf,
}

impl Root {
    pub(crate) fn new(label: &str, corpus: &str, overlay: &str) -> Root {
        let at = std::env::temp_dir().join(format!(
            "headwater-cli-shelf-root-{}-{label}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&at);
        std::fs::create_dir_all(&at).expect("the root is made");

        let repository = repository();
        copy(
            &repository.join(headwater_resolve::package::PACKAGES),
            &at.join(headwater_resolve::package::PACKAGES),
        );
        copy(
            &repository.join("docs/taxonomies"),
            &at.join("docs/taxonomies"),
        );
        let declarations = at.join(".headwater");
        std::fs::create_dir_all(&declarations).expect("the declaration directory is there");
        let declaration = std::fs::read_to_string(repository.join(".headwater/taxonomy.yml"))
            .expect("the declaration reads");
        assert_eq!(
            declaration.matches(ONE_ROOT).count(),
            1,
            "this repository declares one root"
        );
        std::fs::write(
            declarations.join("taxonomy.yml"),
            declaration.replacen(ONE_ROOT, corpus, 1),
        )
        .expect("the declaration writes");
        let own = std::fs::read_to_string(repository.join(".headwater/overlay.yml"))
            .expect("the overlay reads");
        assert!(own.contains("\nadd:\n"), "the overlay has an `add` block");
        std::fs::write(
            declarations.join("overlay.yml"),
            own.replacen("\nadd:\n", &format!("\nadd:\n{overlay}"), 1),
        )
        .expect("the overlay writes");
        // The stubs `bound_facet.rs` writes, for the reason it gives.
        for entry in [
            "README.md",
            ".github/CONTRIBUTING.md",
            ".github/SECURITY.md",
            ".github/ISSUE_TEMPLATE/issue.md",
            ".claude/agents/stub.md",
            ".claude/hooks/stub.md",
            ".claude/skills/stub.md",
            ".githooks/stub.md",
            "engine/crates/stub/src/lib.rs",
            "engine/crates/cli/harness/stub.md",
            "site/stub.md",
            "tools/stub.md",
        ] {
            write(
                &at,
                entry,
                "# A stub\n\nThis file stands in for the real one.\n",
            );
        }
        Root { at }
    }

    pub(crate) fn write(&self, path: &str, text: &str) {
        write(&self.at, path, text);
    }

    pub(crate) fn read(&self, path: &str) -> String {
        std::fs::read_to_string(self.at.join(path)).expect("the file reads")
    }

    pub(crate) fn run(&self, arguments: &[&str]) -> Ran {
        let output = Command::new(env!("CARGO_BIN_EXE_headwater"))
            .args(arguments)
            .arg("--root")
            .arg(&self.at)
            .output()
            .expect("the binary runs");
        Ran {
            code: output.status.code(),
            out: String::from_utf8_lossy(&output.stdout).into_owned(),
            err: String::from_utf8_lossy(&output.stderr).into_owned(),
        }
    }

    /// A decision `ACME-DR-000<n>` at `path`, and its claim.
    pub(crate) fn written(&self, path: &str, n: usize) {
        self.write(path, &decision(n));
        let claim = format!(".headwater/ids/decision_id/ACME-DR-000{n}");
        self.write(&claim, &format!("{path}\n"));
    }

    pub(crate) fn resolve(&self) -> Ran {
        self.run(&["taxonomy", "resolve"])
    }

    pub(crate) fn resolved(&self) {
        let ran = self.resolve();
        assert_eq!(ran.code, Some(0), "the fixture resolves: {ran:?}");
    }

    pub(crate) fn strict(&self) -> Ran {
        self.run(&["check", "--strict", "--no-cache"])
    }

    /// The shelf `explain` says the document at `path` matched, if any.
    pub(crate) fn shelf_of(&self, path: &str) -> Option<String> {
        let ran = self.run(&["explain", path]);
        ran.out.lines().find_map(|line| {
            line.trim()
                .strip_prefix("shelf `")
                .and_then(|rest| rest.split('`').next())
                .map(str::to_string)
        })
    }
}

impl Drop for Root {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.at);
    }
}

fn write(at: &Path, path: &str, text: &str) {
    let to = at.join(path);
    std::fs::create_dir_all(to.parent().expect("it has a parent")).expect("the directory is there");
    std::fs::write(to, text).expect("the file writes");
}

fn copy(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).expect("the directory is there");
    for entry in std::fs::read_dir(from).expect("the fixture directory reads") {
        let entry = entry.expect("the entry reads");
        let target = to.join(entry.file_name());
        match entry.file_type().expect("the file type reads").is_dir() {
            true => copy(&entry.path(), &target),
            false => {
                std::fs::copy(entry.path(), &target).expect("the fixture copies");
            }
        }
    }
}

/// The two streams held apart, on `discriminator_unresolved.rs`'s terms.
#[derive(Debug)]
pub(crate) struct Ran {
    pub(crate) code: Option<i32>,
    pub(crate) out: String,
    pub(crate) err: String,
}

/// A complete review record with the identifier `HW-REV-<slug>`.
fn record(slug: &str) -> String {
    format!(
        "---\ndoc_type: review_record\nid: HW-REV-{slug}\ntitle: A review {slug}\nsummary: One review of one proposal.\nstatus: draft\nstatus_since: 2026-12-08\nlast_verified: 2026-12-08\n---\n\n# A review\n\nThis is a review.\n"
    )
}

/// The corpus block with one root.
fn one_root(root: &str) -> String {
    format!("  root: {root}\n")
}

/// The decisive case. One overlay text, byte for byte, in three repositories
/// whose corpus roots differ. In each, the document under that root's
/// `proposals` folder takes the shared shelf, the lock records the filled
/// path, and a strict run exits 0.
#[test]
fn one_shared_shelf_types_the_proposals_under_three_corpus_roots() {
    for (label, root) in [
        ("docs", "docs"),
        ("planner", "docs/planner"),
        ("engineering", "doc/engineering"),
    ] {
        let repository = Root::new(label, &one_root(root), SHARED);
        repository.resolved();
        let document = format!("{root}/proposals/x.md");
        repository.write(&document, &record(label));
        assert_eq!(
            repository.shelf_of(&document).as_deref(),
            Some("shared_proposals"),
            "{label}: `{document}` takes the shared shelf"
        );
        let lock = repository.read(".headwater/taxonomy.lock");
        assert!(
            lock.contains(&format!("{root}/proposals/**")) && !lock.contains("{root}/proposals"),
            "{label}: the lock records the filled path and no placeholder"
        );
        assert!(
            lock.contains(&format!("\ncorpus_roots:\n    - \"{root}\"\n")),
            "{label}: the lock records the root it filled"
        );
        let ran = repository.strict();
        assert_eq!(ran.code, Some(0), "{label}\n{}{}", ran.out, ran.err);
    }
}

/// The keep-clause. A shelf path with no `{root}` is read from the
/// repository root under a corpus root that is not `docs`, as it was before
/// `{root}` existed, and a lock that filled no `{root}` records no roots, so it
/// is the file it was.
#[test]
fn a_repository_relative_shelf_keeps_its_meaning() {
    let overlay = "
  shelves.plain_proposals:
    path: docs/planner/plain/**
    homogeneous: false
    discriminator: doc_type
    kinds: [review_record]
";
    let repository = Root::new("keep", &one_root("docs/planner"), overlay);
    repository.resolved();
    repository.write("docs/planner/plain/x.md", &record("kept"));
    assert_eq!(
        repository.shelf_of("docs/planner/plain/x.md").as_deref(),
        Some("plain_proposals")
    );
    let lock = repository.read(".headwater/taxonomy.lock");
    assert!(
        lock.contains("docs/planner/plain/**"),
        "the path is kept byte for byte"
    );
    assert!(
        !lock.contains("docs/planner/docs/planner"),
        "it is not read from the root"
    );
    assert!(
        !lock.contains("corpus_roots:"),
        "a lock that filled nothing records no roots"
    );
}

/// The determinism rule reads the filled path: a `{root}` shelf and a
/// repository-relative shelf that fill to one pattern tie under `docs`, and
/// the same pair does not under `docs/planner`.
#[test]
fn determinism_reads_the_filled_path() {
    let overlay = "
  shelves.root_specs:
    path: \"{root}/specs/**\"
    homogeneous: false
    discriminator: doc_type
    kinds: [review_record]
  shelves.plain_specs:
    path: docs/specs/**
    homogeneous: false
    discriminator: doc_type
    kinds: [review_record]
";
    let tied = Root::new("tie", &one_root("docs"), overlay);
    let ran = tied.resolve();
    assert_eq!(ran.code, Some(1), "{ran:?}");
    assert!(
        ran.err.contains("shelves.root_specs.path") && ran.err.contains("shelves.plain_specs.path"),
        "the tie names both shelves: {ran:?}"
    );
    let apart = Root::new("apart", &one_root("docs/planner"), overlay);
    apart.resolved();

    // Under several roots each path is held, and not the first alone: the pair
    // ties under the second root, and the message names the path that ties.
    let second = Root::new("tie-second", "  roots:\n    - svc/b\n    - docs\n", overlay);
    let ran = second.resolve();
    assert_eq!(ran.code, Some(1), "{ran:?}");
    assert!(
        ran.err.contains("`docs/specs/**`") && !ran.err.contains("svc/b/specs"),
        "the tie names the path under the root that ties: {ran:?}"
    );
}

/// Two `{root}` shelves that tie do so under every corpus root, and one edit
/// repairs them all, so the report is one line and no line for each root.
#[test]
fn two_root_shelves_that_tie_under_several_roots_are_reported_once() {
    let shelf = |name: &str| {
        format!("  shelves.{name}:\n    path: \"{{root}}/specs/**\"\n    homogeneous: false\n    discriminator: doc_type\n    kinds: [review_record]\n")
    };
    let overlay = format!("\n{}{}", shelf("one"), shelf("other"));
    let tied = Root::new("tie-both", TWO, &overlay);
    let ran = tied.resolve();
    assert_eq!(ran.code, Some(1), "{ran:?}");
    assert_eq!(ran.err.matches("determinism").count(), 1, "{ran:?}");
    assert!(ran.err.contains("`docs/a/specs/**`"), "{ran:?}");
}

/// A literal shelf inside one root takes its documents there and nowhere else:
/// it is ranked against the path under that root, so the shared shelf keeps
/// the same folder under the other root.
#[test]
fn a_narrower_literal_shelf_wins_under_one_root_alone() {
    let overlay = "
  shelves.root_proposals:
    path: \"{root}/proposals/**\"
    homogeneous: false
    discriminator: doc_type
    kinds: [review_record]
  shelves.old:
    path: docs/a/proposals/old/**
    homogeneous: false
    discriminator: doc_type
    kinds: [review_record]
";
    // The rank is that of the path that matched, whatever the first root is. The
    // path under `svc/b/docs` is exactly as narrow as the literal shelf, and the
    // path under `svc/b/deep/docs` is narrower than it.
    for (label, first, second, other) in [
        ("narrower", "docs/a", "svc/b/docs", "svc/b/docs"),
        ("narrower-equal", "svc/b/docs", "docs/a", "svc/b/docs"),
        (
            "narrower-deeper",
            "svc/b/deep/docs",
            "docs/a",
            "svc/b/deep/docs",
        ),
    ] {
        let roots = format!("  roots:\n    - {first}\n    - {second}\n");
        let below = format!("{other}/proposals/old/x.md");
        let repository = Root::new(label, &roots, overlay);
        repository.resolved();
        for (path, shelf) in [
            ("docs/a/proposals/old/x.md", "old"),
            ("docs/a/proposals/x.md", "root_proposals"),
            (below.as_str(), "root_proposals"),
        ] {
            repository.write(path, &record("narrower"));
            assert_eq!(
                repository.shelf_of(path).as_deref(),
                Some(shelf),
                "{label}: {path}"
            );
        }
        let ran = repository.run(&["explain", &below]);
        assert!(
            ran.out.contains(&format!("{other}/proposals/**")),
            "it quotes the path that matched: {ran:?}"
        );
    }
}

/// The census tie reads the filled path: where a `{root}` shelf and a
/// repository-relative shelf both match a document, the more specific filled
/// pattern takes it, in each direction.
#[test]
fn the_census_tie_reads_the_filled_path() {
    let overlay = "
  shelves.root_deep:
    path: \"{root}/proposals/deep/**\"
    homogeneous: false
    discriminator: doc_type
    kinds: [review_record]
  shelves.plain_proposals:
    path: docs/proposals/**
    homogeneous: false
    discriminator: doc_type
    kinds: [review_record]
  shelves.root_notes:
    path: \"{root}/notes/**\"
    homogeneous: false
    discriminator: doc_type
    kinds: [review_record]
  shelves.plain_deep_notes:
    path: docs/notes/deep/**
    homogeneous: false
    discriminator: doc_type
    kinds: [review_record]
";
    let repository = Root::new("census-tie", &one_root("docs"), overlay);
    repository.resolved();
    for (path, shelf) in [
        ("docs/proposals/deep/x.md", "root_deep"),
        ("docs/proposals/x.md", "plain_proposals"),
        ("docs/notes/deep/x.md", "plain_deep_notes"),
        ("docs/notes/x.md", "root_notes"),
    ] {
        repository.write(path, &record(shelf));
        assert_eq!(
            repository.shelf_of(path).as_deref(),
            Some(shelf),
            "`{path}` takes the more specific filled pattern"
        );
    }
}

/// Several roots: a `{root}` shelf stands under each of them, and an adopter who
/// overrides its path with one repository-relative path keeps the one shelf that
/// was the only form before #2842.
#[test]
fn a_root_shelf_stands_under_each_of_several_roots_and_an_override_keeps_one() {
    let roots = "  roots:\n    - docs\n    - svc/b/docs\n";
    let shared = Root::new("several", roots, SHARED);
    shared.resolved();
    for path in ["docs/proposals/x.md", "svc/b/docs/proposals/y.md"] {
        shared.write(path, &record("several"));
        assert_eq!(shared.shelf_of(path).as_deref(), Some("shared_proposals"));
    }
    // One override of the shelf's path in the overlay.
    let remedied = Root::new("remedied", roots, SHARED);
    let overlay = remedied.read(".headwater/overlay.yml");
    assert_eq!(
        overlay.matches("\noverride:\n").count(),
        1,
        "the overlay has one `override` block"
    );
    remedied.write(
        ".headwater/overlay.yml",
        &overlay.replacen(
            "\noverride:\n",
            "\noverride:\n  shelves.shared_proposals.path: docs/proposals/**\n",
            1,
        ),
    );
    remedied.resolved();
    remedied.write("docs/proposals/x.md", &record("remedied"));
    assert_eq!(
        remedied.shelf_of("docs/proposals/x.md").as_deref(),
        Some("shared_proposals")
    );
    remedied.write("svc/b/docs/proposals/y.md", &record("beside"));
    assert_eq!(remedied.shelf_of("svc/b/docs/proposals/y.md"), None);
}

/// `{root}` anywhere but the whole first segment is refused at the shelf path.
#[test]
fn a_misplaced_root_is_refused_at_the_shelf_path() {
    for (label, path, why) in [
        ("inner", "docs/{root}/x/**", "whole first segment"),
        ("glued", "x{root}/y/**", "whole first segment"),
        (
            "named",
            "{root:planner}/x/**",
            "the literal path of the shelf",
        ),
    ] {
        let overlay = format!(
            "\n  shelves.misplaced:\n    path: \"{path}\"\n    homogeneous: false\n    discriminator: doc_type\n    kinds: [review_record]\n"
        );
        for (roots, corpus) in [
            ("one", one_root("docs")),
            ("two", TWO.to_string()),
            ("ids", NAMED.to_string()),
        ] {
            let repository = Root::new(&format!("{label}-{roots}"), &corpus, &overlay);
            let ran = repository.resolve();
            assert_eq!(ran.code, Some(1), "{label} {roots}: {ran:?}");
            assert!(
                ran.err
                    .contains(".headwater/overlay.yml `shelves.misplaced.path`")
                    && ran.err.contains(why),
                "{label} {roots}: {ran:?}"
            );
        }
    }
}

/// A publish keeps `{root}` for each consumer to fill, and `taxonomy diff`
/// against that release reads a `{root}` corpus as the same base, not a moved
/// one, because the candidate is filled under the consumer's root as the lock
/// was.
#[test]
fn a_published_root_shelf_stays_unfilled_and_diff_reads_the_same_base() {
    let repository = Root::new("publish", &one_root("docs/planner"), SHARED);
    let package = ".headwater/packages/headwater-standard/taxonomy.yml";
    let text = repository.read(package);
    let anchor = "  specifications: {path: docs/specifications/**, homogeneous: true, kind: specification, title: Specifications}\n";
    assert!(
        text.contains(anchor),
        "the package declares its specifications shelf"
    );
    repository.write(
        package,
        &text.replacen(
            anchor,
            &format!("{anchor}  packaged: {{path: \"{{root}}/packaged/**\", homogeneous: true, kind: specification, title: Packaged}}\n"),
            1,
        ),
    );
    // Publish the package as its maintainer would: without the release record
    // that marks the vendored copy, for the reason `common/mod.rs` gives.
    std::fs::remove_file(
        repository
            .at
            .join(".headwater/packages/headwater-standard/release.yml"),
    )
    .expect("the release record is removed");
    repository.resolved();
    let out = repository.at.join("released");
    let ran = repository.run(&["taxonomy", "publish", "--out", out.to_str().expect("utf-8")]);
    assert_eq!(ran.code, Some(0), "the package publishes: {ran:?}");
    let published = std::fs::read_to_string(out.join("taxonomy.yml")).expect("it reads");
    assert!(published.contains("{root}/packaged/**"), "{published}");

    let ran = repository.run(&[
        "taxonomy",
        "diff",
        out.to_str().expect("utf-8"),
        "--now",
        "2026-12-08",
    ]);
    assert!(
        ran.out.contains("the base resolved to the same text"),
        "a `{{root}}` corpus is not a moved base: {ran:?}"
    );
}

/// The two corpus roots of a shared repository. Their depths differ, so a
/// reader that takes a segment index from the first root is wrong under the
/// second.
const TWO: &str = "  roots:\n    - docs/a\n    - svc/b/docs\n";

/// A consumer of a package whose every shelf opens with `{root}`, as its
/// publisher wrote it (#2842, HW-DR-0207).
///
/// The package is the shipped one with `docs/` replaced by `{root}/` in its
/// two shelf paths, so the shelves, the layout and the `{shelf}/README.md`
/// index under test are the ones an adopter gets. It is published by
/// `taxonomy publish` and read from the published artifact.
pub(crate) fn shared(label: &str, corpus: &str, overlay: &str) -> Root {
    shared_with(label, corpus, overlay, "")
}

/// The package's own index declaration, which [`shared_with`] puts others after.
const INDEX: &str =
    "  - {kind: shelf_index, for: [decisions, specifications], output: \"{shelf}/README.md\"}\n";

/// As [`shared`], with the entries `projections` in the package too, each one a
/// line of the list its publisher wrote.
pub(crate) fn shared_with(label: &str, corpus: &str, overlay: &str, projections: &str) -> Root {
    shared_by(label, corpus, overlay, projections, "")
}

/// As [`shared_with`], with the declarations `facets` in the package too, each
/// one a line of the block its publisher wrote.
pub(crate) fn shared_by(
    label: &str,
    corpus: &str,
    overlay: &str,
    projections: &str,
    facets: &str,
) -> Root {
    let at = |name: &str| {
        let at = std::env::temp_dir().join(format!(
            "headwater-cli-shelf-roots-{}-{label}-{name}",
            std::process::id()
        ));
        std::fs::create_dir(&at).expect("a fresh directory is made");
        Root { at }
    };
    let publisher = at("publisher");
    copy(
        &repository().join(".headwater/packages/headwater-standard"),
        &publisher.at.join("source"),
    );
    // Without the release record, for the reason `common/mod.rs` gives.
    std::fs::remove_file(publisher.at.join("source/release.yml")).expect("the record is removed");
    let mut text = publisher.read("source/taxonomy.yml");
    for shelf in ["decisions", "specifications"] {
        let written = format!("{{path: docs/{shelf}/**,");
        assert_eq!(text.matches(&written).count(), 1, "`{written}`");
        text = text.replacen(&written, &format!("{{path: \"{{root}}/{shelf}/**\","), 1);
    }
    assert_eq!(text.matches(INDEX).count(), 1, "the package's own index");
    text = text.replacen(INDEX, &format!("{INDEX}{projections}"), 1);
    assert_eq!(
        text.matches("\nfacets:\n").count(),
        1,
        "one block of facets"
    );
    text = text.replacen("\nfacets:\n", &format!("\nfacets:\n{facets}"), 1);
    publisher.write("source/taxonomy.yml", &text);

    let consumer = at("consumer");
    let artifact = consumer.at.join(".headwater/packages/headwater-standard");
    let ran = publisher.run(&[
        "taxonomy",
        "publish",
        "--from",
        publisher.at.join("source").to_str().expect("utf-8"),
        "--out",
        artifact.to_str().expect("utf-8"),
    ]);
    assert_eq!(ran.code, Some(0), "the package publishes: {ran:?}");
    let released = consumer.read(".headwater/packages/headwater-standard/taxonomy.yml");
    assert!(
        released.contains("{root}/decisions/**"),
        "it keeps `{{root}}`"
    );
    let version = released_version(&consumer);
    consumer.write(
        ".headwater/taxonomy.yml",
        &format!(
            "taxonomy:\n  package: headwater/standard\n  version: {version}\n  overlay: .headwater/overlay.yml\ncorpus:\n  namespace: ACME\n{corpus}"
        ),
    );
    consumer.write(".headwater/overlay.yml", overlay);
    consumer
}

fn released_version(consumer: &Root) -> String {
    consumer
        .read(".headwater/packages/headwater-standard/package.yml")
        .lines()
        .find_map(|line| line.trim().strip_prefix("version: "))
        .expect("the package states its version")
        .to_string()
}

/// A decision `ACME-DR-000<n>` under the folder of one root.
pub(crate) fn decision(n: usize) -> String {
    format!(
        "---\nid: ACME-DR-000{n}\nstatus: current\nstatus_since: 2026-12-08\nlast_verified: 2026-12-08\nsummary: \"The decision numbered {n}.\"\ntitle: Decision {n}\n---\n\n# Decision {n}\n\n## Context\n\nOne.\n\n## Decision\n\nTwo.\n\n## Consequences\n\nThree.\n"
    )
}

/// The decisive case of #2842. One published package, unedited, in a
/// repository with two corpus roots of different depth and an overlay that
/// changes nothing. The lock holds one shelf with one path for each root, a
/// document under each root takes that shelf, each root's folder gets an index
/// of its own document alone, and the generated files hold.
#[test]
fn one_shared_package_types_a_document_under_each_of_several_roots() {
    let consumer = shared("decisive", TWO, "{}\n");
    consumer.resolved();
    let lock = consumer.read(".headwater/taxonomy.lock");
    assert!(
        lock.contains(
            "path:\n        - \"docs/a/decisions/**\"\n        - \"svc/b/docs/decisions/**\"\n"
        ),
        "one shelf holds one path for each root, in declaration order\n{}",
        near(&lock, "decisions/**")
    );
    assert!(!lock.contains("{root}/"), "no shelf keeps the placeholder");
    assert!(
        lock.contains("\ncorpus_roots:\n    - \"docs/a\"\n    - \"svc/b/docs\"\n"),
        "the lock records each root it filled"
    );
    let here = "docs/a/decisions/0001-one.md";
    let there = "svc/b/docs/decisions/0002-two.md";
    let outside = "svc/c/decisions/0003-three.md";
    consumer.written(here, 1);
    consumer.written(there, 2);
    consumer.write(outside, &decision(3));
    for path in [here, there] {
        assert_eq!(
            consumer.shelf_of(path).as_deref(),
            Some("decisions"),
            "`{path}` takes the shared shelf"
        );
    }
    let census = consumer.run(&["check", "--no-cache", "--format", "json"]);
    assert!(
        census.out.contains(there) && !census.out.contains(outside),
        "a folder under no root is not in the census: {census:?}"
    );

    let ran = consumer.run(&["generate"]);
    assert_eq!(ran.code, Some(0), "generate writes: {ran:?}");
    let (a, b) = (
        consumer.read("docs/a/decisions/README.md"),
        consumer.read("svc/b/docs/decisions/README.md"),
    );
    assert!(
        a.contains("0001-one.md") && !a.contains("0002-two.md"),
        "{a}"
    );
    assert!(
        b.contains("0002-two.md") && !b.contains("0001-one.md"),
        "{b}"
    );
    let check = consumer.run(&["generate", "--check"]);
    assert_eq!(check.code, Some(0), "{check:?}");
    let strict = consumer.strict();
    assert_eq!(strict.code, Some(0), "{}{}", strict.out, strict.err);
}

/// The two roots of [`TWO`], each with an identifier.
pub(crate) const NAMED: &str = "  roots: {planner: docs/a, billing: svc/b/docs}\n";

/// An index of the decisions in the root that `placeholder` names.
fn index_at(placeholder: &str) -> String {
    format!("  - {{kind: shelf_index, for: [decisions], output: \"{placeholder}/INDEX.md\"}}\n")
}

/// Every path of the repository that holds `{`, outside its packages.
pub(crate) fn braced(root: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    for entry in std::fs::read_dir(root).expect("the directory reads") {
        let at = entry.expect("the entry reads").path();
        if at.to_string_lossy().contains('{') {
            found.push(at.clone());
        }
        if at.is_dir() {
            found.extend(braced(&at));
        }
    }
    found
}

/// The decisive case of the named roots (#2842). The published package puts an
/// index into the root `planner`, and a consumer that names its roots and
/// overrides nothing gets the file there, with the documents of both roots.
/// The identifiers then change places in the declaration with no resolve, and
/// the lock is stale: the paths alone are the same two in both states.
#[test]
fn an_index_goes_into_the_root_that_the_package_names() {
    let consumer = shared_with("named", NAMED, "{}\n", &index_at("{root:planner}"));
    consumer.resolved();
    let released = consumer.read(".headwater/packages/headwater-standard/taxonomy.yml");
    assert!(
        released.contains("{root:planner}/INDEX.md"),
        "the published package keeps the placeholder"
    );
    let lock = consumer.read(".headwater/taxonomy.lock");
    assert!(
        lock.contains("docs/a/INDEX.md") && !lock.contains("{root"),
        "the lock holds the literal output\n{}",
        near(&lock, "INDEX.md")
    );
    assert!(
        lock.contains(
            "\ncorpus_roots:\n    \"planner\": \"docs/a\"\n    \"billing\": \"svc/b/docs\"\n"
        ),
        "the lock records each identifier with its path\n{}",
        near(&lock, "corpus_roots")
    );
    consumer.written(HERE, 1);
    consumer.written(THERE, 2);
    let ran = consumer.run(&["generate"]);
    assert_eq!(ran.code, Some(0), "generate writes: {ran:?}");
    let index = consumer.read("docs/a/INDEX.md");
    assert!(
        index.contains("0001-one.md") && index.contains("0002-two.md"),
        "the index lists the whole shelf\n{index}"
    );
    assert_eq!(braced(&consumer.at), Vec::<PathBuf>::new());
    let check = consumer.run(&["generate", "--check"]);
    assert_eq!(check.code, Some(0), "{check:?}");
    let strict = consumer.strict();
    assert_eq!(strict.code, Some(0), "{}{}", strict.out, strict.err);

    // The two paths change places, and so does the root of the index.
    let declared = consumer.read(".headwater/taxonomy.yml");
    let exchanged = "  roots: {billing: docs/a, planner: svc/b/docs}\n";
    assert!(declared.contains(NAMED));
    consumer.write(
        ".headwater/taxonomy.yml",
        &declared.replacen(NAMED, exchanged, 1),
    );
    let stale = consumer.strict();
    assert_eq!(stale.code, Some(1), "{stale:?}");
    assert_eq!(
        stale.out.matches("taxonomy.lock.stale (").count(),
        1,
        "{}",
        stale.out
    );
    consumer.resolved();
    let lock = consumer.read(".headwater/taxonomy.lock");
    assert!(lock.contains("svc/b/docs/INDEX.md") && !lock.contains("docs/a/INDEX.md"));
}

/// A facet that takes its value from the corpus root, as a package declares it.
pub(crate) const SERVICE: &str =
    "  service: {type: string, volatility: stable, value_from: root}\n";

/// An index in the root `billing` of the decisions under that root alone.
pub(crate) const BILLING: &str = "  - {kind: shelf_index, for: [decisions], output: \"{root:billing}/INDEX.md\", filter: {include: {service: [billing]}}}\n";

/// A decision owes a reviewer where its corpus root is `billing`.
const OWES_REVIEWER: &str = "add:
  facets.reviewer: {type: string, volatility: stable}
  kinds.decision.facets: {require_when: {reviewer: {service: billing}}}
";

/// One finding, as the JSON report states it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Finding {
    pub(crate) path: String,
    pub(crate) severity: String,
    pub(crate) message: String,
    pub(crate) remediation: String,
}

/// The findings of `rule`, which a run on a warm cache and a run with no cache
/// both report. The first of them reads the verdicts of the run before it.
pub(crate) fn findings_of(consumer: &Root, rule: &str) -> Vec<Finding> {
    let read = |arguments: &[&str]| -> Vec<Finding> {
        let ran = consumer.run(arguments);
        let report = headwater_yaml::load(&ran.out).unwrap_or_else(|_| panic!("{ran:?}"));
        let found = report.value.as_map().and_then(|map| map.get("findings"));
        let found = found.and_then(|node| node.value.as_seq());
        let text = |finding: &headwater_yaml::Value, key: &str| {
            let member = finding.as_map().and_then(|map| map.get(key));
            let scalar = member.and_then(|node| node.value.as_scalar());
            scalar.map(|scalar| scalar.text.clone()).unwrap_or_default()
        };
        found
            .expect("the report lists its findings")
            .iter()
            .filter(|item| text(&item.value, "rule") == rule)
            .map(|item| Finding {
                path: text(&item.value, "path"),
                severity: text(&item.value, "severity"),
                message: text(&item.value, "message"),
                remediation: text(&item.value, "remediation"),
            })
            .collect()
    };
    let warm = read(&["check", "--format", "json"]);
    let cold = read(&["check", "--no-cache", "--format", "json"]);
    assert_eq!(warm, cold, "the cache agrees");
    warm
}

/// The decisive case of the root facet (#2842). The package declares that
/// `service` is the identifier of the corpus root, and an index that lists one
/// service. Two documents that differ only in their root then differ in what a
/// condition owes and in what the index lists, and neither states a value. The
/// two paths change places, and each verdict changes sides.
#[test]
fn a_facet_takes_its_value_from_the_root_of_the_document() {
    let consumer = shared_by("facet", NAMED, OWES_REVIEWER, BILLING, SERVICE);
    let released = consumer.read(".headwater/packages/headwater-standard/taxonomy.yml");
    assert!(
        released.contains("value_from: root") && !released.contains("planner"),
        "the published package keeps the member and knows no root"
    );
    consumer.resolved();
    consumer.written(HERE, 1);
    consumer.written(THERE, 2);
    let holds = |index: &str, one: &str, other: &str| {
        let owed = findings_of(&consumer, "facet.required.missing");
        assert_eq!(owed.len(), 1, "{owed:?}");
        assert!(
            owed[0].path == one && owed[0].message.contains("reviewer"),
            "{owed:?}"
        );
        let ran = consumer.run(&["generate"]);
        assert_eq!(ran.code, Some(0), "generate writes: {ran:?}");
        let index = consumer.read(index);
        let name = |path: &str| path.rsplit('/').next().expect("a name").to_string();
        assert!(
            index.contains(&name(one)) && !index.contains(&name(other)),
            "the index lists the documents of one root\n{index}"
        );
        let check = consumer.run(&["generate", "--check"]);
        assert_eq!(check.code, Some(0), "{check:?}");
    };
    holds("svc/b/docs/INDEX.md", THERE, HERE);

    let declared = consumer.read(".headwater/taxonomy.yml");
    let exchanged = "  roots: {billing: docs/a, planner: svc/b/docs}\n";
    assert!(declared.contains(NAMED));
    consumer.write(
        ".headwater/taxonomy.yml",
        &declared.replacen(NAMED, exchanged, 1),
    );
    let stale = consumer.strict();
    assert_eq!(stale.code, Some(1), "{stale:?}");
    assert_eq!(
        stale.out.matches("taxonomy.lock.stale (").count(),
        1,
        "{}",
        stale.out
    );
    consumer.resolved();
    // The index moves with its root, and the file at the old path has no owner.
    std::fs::remove_file(consumer.at.join("svc/b/docs/INDEX.md")).expect("the old index goes");
    holds("docs/a/INDEX.md", HERE, THERE);
}

/// The overlay that keeps every shelf of [`shared`] out of the roots, so that a
/// projection output is the one place a root is named.
const LITERAL: &str = "override:
  shelves.decisions.path: docs/a/decisions/**
  shelves.specifications.path: docs/a/specifications/**
";

/// Named roots are in the lock where only an output took one, and every change
/// of them with no resolve is one stale lock (#2842, HW-DR-0207). The spelling
/// of a path is no change.
#[test]
fn roots_with_identifiers_are_stale_when_an_identifier_or_a_path_moves() {
    let consumer = shared_with("moves", NAMED, LITERAL, &index_at("{root:planner}"));
    consumer.resolved();
    let lock = consumer.read(".headwater/taxonomy.lock");
    assert!(lock.contains("\n    \"planner\": \"docs/a\"\n"), "{lock}");
    let declared = consumer.read(".headwater/taxonomy.yml");
    for (roots, times, names) in [
        ("{planner: ./docs/a/, billing: svc/b/docs}", 0, ""),
        ("{plan: docs/a, billing: svc/b/docs}", 1, "`plan: docs/a`"),
        (
            "{billing: docs/a, planner: svc/b/docs}",
            1,
            "`billing: docs/a`",
        ),
        (
            "{billing: svc/b/docs, planner: docs/a}",
            1,
            "`planner: docs/a`",
        ),
        (
            "{planner: docs/c, billing: svc/b/docs}",
            1,
            "`planner: docs/c`",
        ),
        ("{planner: docs/a}", 1, "`planner: docs/a`"),
        ("[docs/a, svc/b/docs]", 1, "`docs/a`, `svc/b/docs`"),
    ] {
        let line = format!("  roots: {roots}\n");
        consumer.write(
            ".headwater/taxonomy.yml",
            &declared.replacen(NAMED, &line, 1),
        );
        let ran = consumer.run(&["check", "--strict", "--format", "json"]);
        let found: Vec<&str> = ran
            .out
            .lines()
            .filter(|line| line.contains("no longer matches"))
            .collect();
        assert_eq!(found.len(), times, "{roots}: {found:?}");
        for message in found {
            assert!(
                message.contains(names)
                    && message.contains(
                        "the lock was filled from `planner: docs/a`, `billing: svc/b/docs`"
                    ),
                "{roots}: {message}"
            );
        }
    }

    // The same with a facet as the one reader of the roots, and the message
    // names it.
    let read = "  kinds.decision.facets: {require: [service]}\n";
    let overlay = format!(
        "{LITERAL}add:\n  facets.service: {}\n{read}",
        &SERVICE.trim()[9..]
    );
    let consumer = shared("moves-facet", NAMED, &overlay);
    consumer.resolved();
    let declared = consumer.read(".headwater/taxonomy.yml");
    for roots in [
        "{plan: docs/a, billing: svc/b/docs}",
        "{billing: docs/a, planner: svc/b/docs}",
        "{planner: docs/a, billing: svc/b}",
    ] {
        let line = format!("  roots: {roots}\n");
        consumer.write(
            ".headwater/taxonomy.yml",
            &declared.replacen(NAMED, &line, 1),
        );
        let found = findings_of(&consumer, "taxonomy.lock.stale");
        assert_eq!(found.len(), 1, "{roots}: {found:?}");
        assert!(found[0].message.contains("output and facet"), "{found:?}");
    }
}

/// The record of roots with no identifier is, byte for byte, the block that an
/// engine from before the identifiers wrote. `taxonomy resolve --check` compares
/// the whole lock, so one other word here would make each lock in use stale.
#[test]
fn the_record_of_roots_with_no_identifier_keeps_its_bytes() {
    for (label, corpus, listed) in [
        ("bytes-one", one_root("docs/a"), "    - \"docs/a\"\n"),
        (
            "bytes-two",
            TWO.to_string(),
            "    - \"docs/a\"\n    - \"svc/b/docs\"\n",
        ),
    ] {
        let consumer = shared(label, &corpus, "{}\n");
        consumer.resolved();
        let block = format!(
            "
# The corpus roots that every shelf path opening with `{{root}}` was filled with.
# `headwater check` reports this lock as stale when the corpus roots that
# `.headwater/taxonomy.yml` declares are not these, because those shelves would
# still read from the old root.

corpus_roots:
{listed}
"
        );
        let lock = consumer.read(".headwater/taxonomy.lock");
        assert!(lock.contains(&block), "{}", near(&lock, "corpus_roots"));
    }
}

/// `{root}` in an output is the one corpus root, for a projection of the package
/// and for one of the overlay, and the file lists the shelf.
#[test]
fn an_output_that_opens_with_root_goes_into_the_one_corpus_root() {
    let overlay = "add_to:
  projections:
    - {kind: shelf_index, for: [specifications], output: \"{root}/SPECS.md\"}
";
    for (label, corpus) in [
        ("filled-one", one_root("docs/a")),
        ("filled-listed", "  roots: [docs/a]\n".to_string()),
        ("filled-named", "  roots: {planner: docs/a}\n".to_string()),
    ] {
        let consumer = shared_with(label, &corpus, overlay, &index_at("{root}"));
        consumer.resolved();
        consumer.written(HERE, 1);
        let ran = consumer.run(&["generate"]);
        assert_eq!(ran.code, Some(0), "{label}: {ran:?}");
        assert!(consumer.read("docs/a/INDEX.md").contains("0001-one.md"));
        let lock = consumer.read(".headwater/taxonomy.lock");
        assert!(lock.contains("docs/a/SPECS.md"), "{label}");
        assert_eq!(braced(&consumer.at), Vec::<PathBuf>::new(), "{label}");
        let check = consumer.run(&["generate", "--check"]);
        assert_eq!(check.code, Some(0), "{label}: {check:?}");
    }
}

/// Every output that no one root fills is refused at `resolve`, with the source
/// that wrote the entry and its place in the merged list, and no lock is
/// written. The entry of the overlay stands after two entries for agent tools
/// that this repository does not select, which are out of the list by then.
#[test]
fn an_output_that_no_one_root_fills_is_refused_and_writes_no_lock() {
    let listed = "`planner: docs/a`, `billing: svc/b/docs`";
    let naming = "`roots: {<id>: docs/a, <id>: svc/b/docs}`";
    let one = one_root("docs/a");
    for (at, (corpus, output, says)) in [
        (
            NAMED,
            "{root}/X.md",
            vec![listed, "`{root:<id>}`", "`{shelf}`"],
        ),
        (
            TWO,
            "{root}/X.md",
            vec![naming, "`{root:<id>}`", "`{shelf}`"],
        ),
        (NAMED, "{root:other}/X.md", vec!["`other`", listed]),
        (
            TWO,
            "{root:planner}/X.md",
            vec!["has an identifier", naming],
        ),
        (
            &one,
            "{root:planner}/X.md",
            vec!["has an identifier", "`roots: {<id>: docs/a}`"],
        ),
        (NAMED, "x/{root:planner}/X.md", vec!["whole first segment"]),
        (&one, "x/{root}/X.md", vec!["whole first segment"]),
        (NAMED, "{root:planner}", vec!["nothing under it"]),
        (NAMED, "{root:planner}/{shelf}/X.md", vec!["and `{shelf}`"]),
        (&one, "{root}/{shelf}/X.md", vec!["and `{shelf}`"]),
        (NAMED, "{root:}/X.md", vec!["names no corpus root"]),
        (NAMED, "{root:Planner}/X.md", vec!["names no corpus root"]),
        (NAMED, "{root: planner}/X.md", vec!["names no corpus root"]),
    ]
    .into_iter()
    .enumerate()
    {
        let entry = format!("{{kind: shelf_index, for: [decisions], output: \"{output}\"}}");
        let overlay = format!("add_to:\n  projections:\n    - {entry}\n");
        let consumer = shared(&format!("unfilled-{at}"), corpus, &overlay);
        let ran = consumer.resolve();
        assert_eq!(ran.code, Some(1), "{output}: {ran:?}");
        // The package's index and one agent rules entry come before it.
        let place = ".headwater/overlay.yml `projections.2.output`";
        assert!(ran.err.contains(place), "{output}: {ran:?}");
        for text in says {
            assert!(ran.err.contains(text), "{output} says {text}: {ran:?}");
        }
        assert!(!consumer.at.join(".headwater/taxonomy.lock").exists());
    }

    let consumer = shared_with("unfilled-package", NAMED, "{}\n", &index_at("{root}"));
    let ran = consumer.resolve();
    assert_eq!(ran.code, Some(1), "{ran:?}");
    let place = "headwater-standard/taxonomy.yml `projections.1.output`";
    assert!(ran.err.contains(place), "{ran:?}");
}

/// A publisher keeps both forms and holds each identifier apart, so one index in
/// each of two named roots is not one file written twice. It refuses what no
/// consumer could fill.
#[test]
fn a_publisher_holds_two_named_outputs_apart_and_refuses_what_none_can_fill() {
    let two = format!(
        "{}{}",
        index_at("{root:planner}"),
        index_at("{root:billing}").replace("decisions", "specifications")
    );
    let consumer = shared_with("both", NAMED, "{}\n", &two);
    consumer.resolved();
    consumer.written(HERE, 1);
    let ran = consumer.run(&["generate"]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    assert!(consumer.at.join("docs/a/INDEX.md").exists());
    let lock = consumer.read(".headwater/taxonomy.lock");
    assert!(lock.contains("svc/b/docs/INDEX.md"), "{lock}");

    let package = ".headwater/packages/headwater-standard";
    std::fs::remove_file(consumer.at.join(package).join("release.yml")).expect("it is removed");
    let at = format!("{package}/taxonomy.yml");
    let released = consumer.read(&at);
    for (label, output, says) in [
        ("same", "{root:planner}/INDEX.md", "both write"),
        ("inner", "x/{root:billing}/INDEX.md", "whole first segment"),
        ("bad", "{root:Billing}/INDEX.md", "names no corpus root"),
        ("shelf", "{root:billing}/{shelf}/INDEX.md", "and `{shelf}`"),
    ] {
        let edited = released.replacen("{root:billing}/INDEX.md", output, 1);
        assert_ne!(edited, released, "the package holds the output");
        consumer.write(&at, &edited);
        let out = consumer.at.join(format!("out-{label}"));
        let ran = consumer.run(&[
            "taxonomy",
            "publish",
            "--from",
            consumer.at.join(package).to_str().expect("utf-8"),
            "--out",
            out.to_str().expect("utf-8"),
        ]);
        assert_eq!(ran.code, Some(1), "{label}: {ran:?}");
        assert!(ran.err.contains(says), "{label}: {ran:?}");
        assert!(!out.join("taxonomy.yml").exists(), "{label}");
    }
}

/// The lines of `text` around each `needle`, for a message.
fn near(text: &str, needle: &str) -> String {
    let lines: Vec<&str> = text.lines().collect();
    let mut out = String::new();
    for (at, _) in lines.iter().enumerate().filter(|(_, l)| l.contains(needle)) {
        for line in &lines[at.saturating_sub(4)..(at + 3).min(lines.len())] {
            out.push_str(line);
            out.push('\n');
        }
    }
    out
}

pub(crate) const HERE: &str = "docs/a/decisions/0001-one.md";
pub(crate) const THERE: &str = "svc/b/docs/decisions/0002-two.md";

/// The part of a `generate` report that says what was not written, with each run
/// of whitespace folded.
fn withheld(ran: &Ran) -> String {
    let (_, rest) = ran
        .out
        .split_once("what this verb does not write")
        .expect("the part");
    rest.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// `{shelf}` is each folder of the shelf. The folders that hold nothing share
/// one line, and an index left behind in a folder that was emptied is reported
/// with the reason of that line, whichever folder it is.
#[test]
fn an_empty_folder_gets_no_index_and_shares_one_line() {
    let consumer = shared("empty", TWO, "{}\n");
    consumer.resolved();
    consumer.written(THERE, 2);
    let ran = consumer.run(&["generate"]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    assert!(!consumer.at.join("docs/a/decisions").exists());
    let reported = withheld(&ran);
    assert!(
        reported.contains("shelf_index docs/a/decisions/README.md the shelf `decisions` holds no document in `docs/a/decisions`, and an index of nothing"),
        "{reported}"
    );
    assert!(
        reported.contains("shelf_index docs/a/specifications/README.md, svc/b/docs/specifications/README.md the shelf `specifications` holds no document in `docs/a/specifications`, `svc/b/docs/specifications`, and"),
        "one line for both folders: {reported}"
    );

    let index = consumer.read("svc/b/docs/decisions/README.md");
    let left = "svc/b/docs/specifications/README.md";
    consumer.write(left, &index);
    let ran = consumer.run(&["generate", "--check"]);
    assert_eq!(ran.code, Some(1), "{ran:?}");
    let (_, marked) = ran.out.split_once("marked, and").expect("the marked part");
    let marked = marked.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(
        marked.contains(left)
            && marked.contains("produced nothing on this run: the shelf `specifications`"),
        "the leftover carries the reason: {marked}"
    );

    // A declaration names each path of the shared line, so none of them can be
    // a file that another repository delivers.
    let declared = consumer.read(".headwater/taxonomy.yml");
    for path in ["docs/a/specifications/README.md", left] {
        consumer.write(path, &index);
        let (code, said) = stated(&consumer, &declared, path);
        assert_eq!(code, Some(1), "{path}: {said}");
        assert!(
            said.contains("a `shelf_index` declaration of this repository names the same path"),
            "{path}: {said}"
        );
    }
}

/// What `generate --check` says of `path` when the declaration states it as
/// delivered, with each run of whitespace folded, and the exit status.
fn stated(consumer: &Root, declared: &str, path: &str) -> (Option<i32>, String) {
    consumer.write(
        ".headwater/taxonomy.yml",
        &format!("{declared}delivered:\n  - path: \"{path}\"\n    by: headwater/standard\n"),
    );
    let ran = consumer.run(&["generate", "--check"]);
    let said = format!("{}{}", ran.out, ran.err);
    (
        ran.code,
        said.split_whitespace().collect::<Vec<_>>().join(" "),
    )
}

/// A folder name can hold `, `, which is also what stands between two paths of
/// one line in the report. The path is read whole all the same: a delivered
/// entry there is refused, and a leftover there carries its reason.
#[test]
fn a_path_that_holds_a_comma_is_one_path() {
    for (label, corpus, holds, left) in [
        ("comma-one", one_root("\"docs, x\""), "docs, x", "docs, x"),
        (
            "comma-two",
            "  roots:\n    - docs/a\n    - \"svc/b, x/docs\"\n".to_string(),
            "docs/a",
            "svc/b, x/docs",
        ),
    ] {
        let consumer = shared(label, &corpus, "{}\n");
        consumer.resolved();
        consumer.written(&format!("{holds}/decisions/0001-one.md"), 1);
        let ran = consumer.run(&["generate"]);
        assert_eq!(ran.code, Some(0), "{ran:?}");
        let index = consumer.read(&format!("{holds}/decisions/README.md"));
        let path = format!("{left}/specifications/README.md");
        consumer.write(&path, &index);

        let ran = consumer.run(&["generate", "--check"]);
        let out = ran.out.split_whitespace().collect::<Vec<_>>().join(" ");
        assert_eq!(ran.code, Some(1), "{ran:?}");
        assert!(
            out.contains("produced nothing on this run: the shelf `specifications`"),
            "{label}: {out}"
        );

        let declared = consumer.read(".headwater/taxonomy.yml");
        let (code, said) = stated(&consumer, &declared, &path);
        assert_eq!(code, Some(1), "{label}: {said}");
        assert!(
            said.contains("a `shelf_index` declaration of this repository names the same path"),
            "{label}: {said}"
        );
    }
}

/// A delivered path that is only a part of a declared one is not declared.
#[test]
fn a_delivered_path_inside_a_longer_declared_path_is_accepted() {
    let overlay = "add:
  shelves.notes:
    path: svc/docs/a/notes/**
    homogeneous: true
    kind: specification
add_to:
  projections:
    - {kind: shelf_index, for: [notes], output: \"{shelf}/README.md\"}
";
    let consumer = shared("inside", "  roots:\n    - docs/a\n    - svc\n", overlay);
    consumer.resolved();
    consumer.written(HERE, 1);
    let ran = consumer.run(&["generate"]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    assert!(
        withheld(&ran).contains("shelf_index svc/docs/a/notes/README.md the shelf `notes`"),
        "{ran:?}"
    );
    let path = "docs/a/notes/README.md";
    consumer.write(path, &consumer.read("docs/a/decisions/README.md"));
    let declared = consumer.read(".headwater/taxonomy.yml");
    let (code, said) = stated(&consumer, &declared, path);
    assert_eq!(code, Some(0), "{said}");
    assert!(
        said.contains(
            "delivered by another repository, and not written here docs/a/notes/README.md"
        ),
        "{said}"
    );
}

/// A folder that holds documents, none of which the filter admits, gets no
/// file, and the report says which folder and which filter.
#[test]
fn a_folder_whose_documents_a_filter_excludes_is_reported() {
    let overlay = "add_to:
  projections:
    - {kind: shelf_index, for: [decisions], output: \"{shelf}/LIVE.md\", filter: {exclude: {status: [draft]}}}
";
    let consumer = shared("filtered", TWO, overlay);
    consumer.resolved();
    consumer.written(HERE, 1);
    consumer.written(THERE, 2);
    let draft = decision(2).replace("status: current", "status: draft");
    consumer.write(THERE, &draft);
    let ran = consumer.run(&["generate"]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    assert!(consumer.at.join("docs/a/decisions/LIVE.md").exists());
    assert!(!consumer.at.join("svc/b/docs/decisions/LIVE.md").exists());
    let reported = withheld(&ran);
    assert!(
        reported.contains("shelf_index svc/b/docs/decisions/LIVE.md the shelf `decisions` holds documents in `svc/b/docs/decisions` and the `default` filter admits none of them"),
        "{reported}"
    );
}

/// An index with an identity and one literal path is one file over the whole
/// shelf, so several folders do not repeat the identifier.
#[test]
fn an_identity_at_a_literal_path_is_written_over_several_roots() {
    let overlay = "add:
  kinds.listing:
    is_a: governed_document
    purpose: behavior
    write_when: a reader needs the whole list
    voice: declarative
    lifecycle: standard
  shelves.listings:
    path: docs/a/listings/**
    homogeneous: true
    kind: listing
add_to:
  projections:
    - {kind: shelf_index, for: [decisions], output: docs/a/listings/all.md, identity: {id: ACME-X, kind: listing}}
";
    let consumer = shared("identity-literal", TWO, overlay);
    consumer.resolved();
    consumer.written(HERE, 1);
    consumer.written(THERE, 2);
    let ran = consumer.run(&["generate"]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    let at = "docs/a/listings/all.md";
    assert!(consumer.at.join(at).exists(), "{}", withheld(&ran));
    let text = consumer.read(at);
    assert!(
        text.contains("ACME-X") && text.contains("0001-one.md") && text.contains("0002-two.md"),
        "{text}"
    );
}

/// Every projection over a shelf that stands in two folders. `{shelf}` writes
/// one file for each folder, an output that is one path covers the whole
/// shelf, and a declaration that has one identity, or is one view, writes
/// nothing for `{shelf}` and says why.
#[test]
fn every_projection_reads_each_folder_of_a_shelf() {
    let overlay = "add_to:
  projections:
    - kind: site_nav
      output: docs/nav.yml
      sections:
        - {title: Records, noindex: true, for: [decisions]}
    - {kind: shelf_sections, for: [decisions], output: \"{shelf}/SECTIONS.md\"}
    - {kind: shelf_index, for: [decisions], output: docs/a/all.md}
    - {kind: shelf_sections, for: [decisions], output: docs/a/sections.md}
    - {kind: shelf_index, for: [decisions], output: \"{shelf}/OWN.md\", identity: {id: ACME-X, kind: specification}}
    - {kind: shelf_sections, for: [decisions], output: \"{shelf}/OWNS.md\", identity: {id: ACME-Y, kind: specification}}
    - {kind: relation_view, for: [decisions], relations: [constrains], output: \"{shelf}/VIEW.md\"}
    - {kind: relation_view, for: [decisions], relations: [constrains], output: docs/a/view.md}
    - {kind: relation_view, for: [decisions], relations: [constrains], output: svc/b/docs/decisions/graph.md}
";
    let consumer = shared("projections", TWO, overlay);
    consumer.resolved();
    consumer.written(HERE, 1);
    consumer.written(THERE, 2);
    let ran = consumer.run(&["generate"]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    let check = consumer.run(&["generate", "--check"]);
    assert_eq!(check.code, Some(0), "every file is claimed: {check:?}");

    let sections = [
        consumer.read("docs/a/decisions/SECTIONS.md"),
        consumer.read("svc/b/docs/decisions/SECTIONS.md"),
    ];
    assert!(sections[0].contains("## Decision 1") && !sections[0].contains("## Decision 2"));
    assert!(sections[1].contains("## Decision 2") && !sections[1].contains("## Decision 1"));
    for whole in ["docs/a/all.md", "docs/a/sections.md", "docs/a/view.md"] {
        let text = consumer.read(whole);
        assert!(
            text.contains("(decisions/0001-one.md)")
                && text.contains("(../../svc/b/docs/decisions/0002-two.md)"),
            "`{whole}` covers the whole shelf: {text}"
        );
    }

    let nav = consumer.read("docs/nav.yml");
    assert!(
        nav.ends_with(
            "nav:
  - \"Records\":
      - \"Decision records\":
          - \"Decision records (docs/a/decisions)\": \"docs/a/decisions/README.md\"
          - \"Decision records (svc/b/docs/decisions)\": \"svc/b/docs/decisions/README.md\"
          - \"The traceability matrix\": \"svc/b/docs/decisions/graph.md\"
          - \"Decision 1\": \"docs/a/decisions/0001-one.md\"
          - \"Decision 2\": \"svc/b/docs/decisions/0002-two.md\"

extra:
  headwater_noindex:
    - \"docs/a/decisions/\"
    - \"svc/b/docs/decisions/\"
"
        ),
        "{nav}"
    );

    let reported = withheld(&ran);
    for (kind, output, why) in [
        ("shelf_index", "{shelf}/OWN.md", "states one `identity`"),
        ("shelf_sections", "{shelf}/OWNS.md", "states one `identity`"),
        ("relation_view", "{shelf}/VIEW.md", "a view is one file"),
    ] {
        let line = format!("{kind} {output} the shelf `decisions` stands in 2 folders (`docs/a/decisions`, `svc/b/docs/decisions`), and");
        assert!(
            reported.contains(&line) && reported.contains(why),
            "`{line}`: {reported}"
        );
        assert!(!consumer
            .at
            .join(output.replace("{shelf}", "docs/a/decisions"))
            .exists());
    }

    let schema = consumer.run(&["export", "--format", "jsonschema"]);
    let bindings: String = schema.out.split_whitespace().collect();
    for path in ["docs/a/decisions/**", "svc/b/docs/decisions/**"] {
        let one = format!("{{\"path\":\"{path}\",\"schema\":\"#/$defs/decision\"}}");
        assert_eq!(bindings.matches(&one).count(), 1, "`{one}` in {bindings}");
    }

    // The built site is read under each folder: a page that answers to nothing
    // is stale in the second as in the first.
    for path in ["docs/a/decisions", "svc/b/docs/decisions"] {
        consumer.write(&format!("built/{path}/gone/index.html"), "<p>gone</p>");
    }
    let built = consumer.at.join("built");
    let site = consumer.run(&["site", built.to_str().expect("a UTF-8 path")]);
    for path in ["docs/a/decisions", "svc/b/docs/decisions"] {
        assert!(
            site.out.lines().any(|line| line.contains("site.page.stale")
                && line.contains(&format!("{path}/gone/index.html"))),
            "`{path}`: {site:?}"
        );
    }

    let kinds = consumer.run(&["taxonomy", "kinds"]);
    for path in ["docs/a/decisions/**", "svc/b/docs/decisions/**"] {
        assert!(
            kinds.out.contains(&format!("decisions ({path})")),
            "one line for each path: {kinds:?}"
        );
    }
}

/// Two shelves whose folders are one folder under the second root alone would
/// write one index over the other there, so the taxonomy is refused.
#[test]
fn two_shelves_that_share_a_folder_under_one_root_are_refused() {
    let overlay = "add:
  shelves.beside:
    path: svc/b/docs/decisions/*.markdown
    homogeneous: true
    kind: specification
add_to:
  projections:
    - {kind: shelf_index, for: [beside], output: \"{shelf}/README.md\"}
";
    let consumer = shared("clash", TWO, overlay);
    let ran = consumer.resolve();
    assert_eq!(ran.code, Some(1), "{ran:?}");
    assert!(
        ran.err.contains("svc/b/docs/decisions/README.md") && ran.err.contains("`beside`"),
        "{ran:?}"
    );
}

/// A declaration with one identity plans one file for a shelf that stands in
/// one folder, so it can meet another shelf there. For a shelf that stands in
/// two it plans none, so it meets no other.
#[test]
fn one_identity_is_one_file_and_meets_another_shelf_only_where_it_is_written() {
    let overlay = |folder: &str| {
        format!(
            "add:
  shelves.beside:
    path: {folder}/decisions/*.markdown
    homogeneous: true
    kind: specification
add_to:
  projections:
    - {{kind: shelf_index, for: [decisions], output: \"{{shelf}}/OWN.md\", identity: {{id: ACME-X, kind: specification}}}}
    - {{kind: shelf_index, for: [beside], output: \"{{shelf}}/OWN.md\"}}
"
        )
    };
    let several = shared("identity-several", TWO, &overlay("svc/b/docs"));
    several.resolved();
    let one = shared("identity-one", "  root: docs/a\n", &overlay("docs/a"));
    let ran = one.resolve();
    assert_eq!(ran.code, Some(1), "{ran:?}");
    assert!(ran.err.contains("docs/a/decisions/OWN.md"), "{ran:?}");

    let alone = "add_to:
  projections:
    - {kind: shelf_index, for: [decisions], output: \"{shelf}/OWN.md\", identity: {id: ACME-X, kind: specification}}
";
    let written = shared("identity-alone", "  root: docs/a\n", alone);
    written.resolved();
    written.written(HERE, 1);
    let ran = written.run(&["generate"]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    // The one file is judged as a document of its own, and this one declares a
    // kind that its shelf does not hold.
    let reported = withheld(&ran);
    assert!(
        reported.contains("shelf_index docs/a/decisions/OWN.md declares the kind")
            && !reported.contains("states one `identity`"),
        "{reported}"
    );
}

/// `headwater new` asks which corpus root a document joins, names every folder,
/// and takes `--directory` for any of them and for no other place.
#[test]
fn new_asks_which_root_a_document_joins() {
    let consumer = shared("new", TWO, "{}\n");
    consumer.resolved();
    let new = |directory: Option<&str>, title: &str| {
        let mut arguments = vec!["new", "decision", "--title", title];
        arguments.extend(directory.map(|_| "--directory"));
        arguments.extend(directory);
        consumer.run(&arguments)
    };
    let ran = new(None, "Nowhere");
    assert_eq!(ran.code, Some(1), "{ran:?}");
    assert!(
        ran.err
            .contains("at `docs/a/decisions`, `svc/b/docs/decisions`")
            && ran.err.contains("--directory"),
        "it names every folder: {ran:?}"
    );
    for (n, directory) in [(1, "svc/b/docs/decisions"), (2, "docs/a/decisions/")] {
        let ran = new(Some(directory), "Somewhere");
        assert_eq!(ran.code, Some(0), "{directory}: {ran:?}");
        let folder = directory.trim_end_matches('/');
        let path = format!("{folder}/000{n}-somewhere.md");
        assert!(
            consumer.read(&path).contains(&format!("ACME-DR-000{n}")),
            "one sequence runs over both folders"
        );
    }
    for off in ["docs/b/decisions", "docs/a", "docs/a/decisions-more"] {
        let ran = new(Some(off), "Off");
        assert_eq!(ran.code, Some(1), "{off}: {ran:?}");
        assert!(
            ran.err
                .contains("in none of `docs/a/decisions`, `svc/b/docs/decisions`"),
            "{off}: {ran:?}"
        );
    }
}

/// The `draft` line of `taxonomy kinds` for a kind whose shelf stands under
/// several corpus roots writes a document once its reader puts a folder and a
/// title in it (#2850). The command run here is the printed one, so a line
/// that `headwater new` refuses cannot pass. With one root there is no folder
/// to choose, and the line holds no `--directory`.
#[test]
fn the_draft_line_of_a_shelf_under_several_roots_writes_a_document() {
    let draft = |consumer: &Root| {
        let listed = consumer.run(&["taxonomy", "kinds"]);
        assert_eq!(listed.code, Some(0), "{listed:?}");
        let line = listed
            .out
            .lines()
            .find_map(|line| {
                let command = line.trim_start().strip_prefix("draft")?.trim_start();
                command
                    .starts_with("headwater new decision ")
                    .then(|| command.to_string())
            })
            .unwrap_or_else(|| panic!("a draft line for `decision`: {listed:?}"));
        let json = consumer.run(&["taxonomy", "kinds", "--json"]);
        let quoted = format!("\"{}\"", line.replace('"', "\\\""));
        assert!(json.out.contains(&quoted), "`{quoted}`: {json:?}");
        line
    };
    let consumer = shared("draft-several", TWO, "{}\n");
    consumer.resolved();
    let line = draft(&consumer);
    let folder = "svc/b/docs/decisions";
    // No value holds a space, so the words of the line are its arguments.
    let filled = line.replace("<path>", folder).replace("<title>", "Drafted");
    let arguments: Vec<&str> = filled
        .split_whitespace()
        .skip(1)
        .map(|word| word.trim_matches('"'))
        .collect();
    let ran = consumer.run(&arguments);
    assert_eq!(ran.code, Some(0), "`{filled}`: {ran:?}");
    assert!(
        consumer
            .read(&format!("{folder}/0001-drafted.md"))
            .contains("ACME-DR-0001"),
        "`{filled}`: {ran:?}"
    );

    let one = shared("draft-one", "  root: docs/a\n", "{}\n");
    one.resolved();
    let plain = "headwater new decision --title \"<title>\"";
    assert_eq!(draft(&one), plain);

    // Two shelves of one folder each are a choice of shelf and of no folder.
    // Where one of the two stands under several roots, both choices are open.
    let beside = "add:
  shelves.rulings:
    path: docs/a/rulings/**
    homogeneous: true
    kind: decision
";
    let two_shelves = shared("draft-two-shelves", "  root: docs/a\n", beside);
    two_shelves.resolved();
    assert_eq!(draft(&two_shelves), plain);
    let both = shared("draft-both", TWO, beside);
    both.resolved();
    assert_eq!(draft(&both), line);
}

/// A layout that numbers a series of its own reads the documents under every
/// root, so the second folder goes on where the first one stopped.
#[test]
fn a_series_in_a_layout_runs_over_every_root() {
    let overlay = "add:
  facets.volume:
    type: integer
    required: true
    volatility: stable
  kinds.decision.facets: {require: [volume]}
override:
  shelves.decisions.layout: \"{volume:03d}-{slug}.md\"
";
    let consumer = shared("series", TWO, overlay);
    consumer.resolved();
    for (n, directory) in [(1, "svc/b/docs/decisions"), (2, "docs/a/decisions")] {
        let ran = consumer.run(&[
            "new",
            "decision",
            "--title",
            "Somewhere",
            "--directory",
            directory,
        ]);
        assert_eq!(ran.code, Some(0), "{directory}: {ran:?}");
        let path = format!("{directory}/00{n}-somewhere.md");
        assert!(consumer.at.join(&path).exists(), "`{path}`: {ran:?}");
        assert!(consumer.read(&path).contains(&format!("volume: {n}\n")));
    }
}

/// A shelf that names one file under each root, a shelf that binds a folder to a
/// facet, and a shelf that globs a folder before a fixed name: `--directory`
/// picks the root in each.
#[test]
fn new_places_each_shape_of_path_under_the_root_that_the_directory_names() {
    let shelf = |name: &str, path: &str| {
        format!("  shelves.{name}:\n    path: \"{{root}}/{path}\"\n    homogeneous: true\n    kind: specification\n")
    };
    let overlay = format!(
        "add:\n{}{}{}",
        shelf("charter", "charter.md"),
        "  identifier_schemes.specification_id: {pattern: \"{namespace}-SPEC-{slug}\", namespace: ACME, allocation: minted-once}\n  kinds.specification.identifier: {scheme: specification_id}\n  facets.area: {type: string, volatility: stable, values: [billing, search], guidance: {billing: Money., search: Queries.}}\n".to_string()
            + &shelf("areas", "areas/{area}/*.md"),
        shelf("parts", "parts/**/PART.md")
    );
    let consumer = shared("new-shapes", TWO, &overlay);
    consumer.resolved();
    let new = |shelf: &str, rest: &[&str]| {
        let mut arguments = vec!["new", "specification", "--title", shelf, "--shelf", shelf];
        arguments.extend(rest);
        consumer.run(&arguments)
    };
    let ran = new("charter", &[]);
    assert!(
        ran.code == Some(1) && ran.err.contains("at `docs/a`, `svc/b/docs`"),
        "{ran:?}"
    );
    let ran = new("charter", &["--directory", "svc/b/docs/deeper"]);
    assert!(
        ran.code == Some(1)
            && ran
                .err
                .contains("svc/b/docs/deeper is not `svc/b/docs`, the directory of that file"),
        "{ran:?}"
    );
    let ran = new(
        "charter",
        &["--directory", "svc/b/docs", "--file-name", "x.md"],
    );
    assert!(
        ran.code == Some(1) && ran.err.contains("the path of one file"),
        "{ran:?}"
    );
    let ran = new("charter", &["--directory", "svc/b/docs/"]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    assert!(consumer.at.join("svc/b/docs/charter.md").is_file());

    let ran = new("areas", &["--facet", "area=search"]);
    assert!(
        ran.code == Some(1)
            && ran
                .err
                .contains("at `docs/a/areas/search`, `svc/b/docs/areas/search`"),
        "{ran:?}"
    );
    let ran = new(
        "areas",
        &[
            "--facet",
            "area=search",
            "--directory",
            "svc/b/docs/areas/search",
        ],
    );
    assert_eq!(ran.code, Some(0), "{ran:?}");
    assert!(consumer
        .at
        .join("svc/b/docs/areas/search/areas.md")
        .is_file());

    let ran = new("parts", &[]);
    assert!(
        ran.code == Some(1)
            && ran
                .err
                .contains("at `docs/a/parts/**/PART.md`, `svc/b/docs/parts/**/PART.md`"),
        "{ran:?}"
    );
    let ran = new("parts", &["--directory", "svc/b/docs/parts/x"]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    assert!(consumer.at.join("svc/b/docs/parts/x/PART.md").is_file());
}

/// A document that moves from the folder of one root to the folder of another
/// keeps its identifier, and `check --fix` points its claim at the new path.
#[test]
fn a_document_that_moves_between_roots_keeps_its_claim() {
    let consumer = shared("move", TWO, "{}\n");
    consumer.resolved();
    consumer.written(HERE, 1);
    consumer.written(THERE, 2);
    let to = "svc/b/docs/decisions/0001-one.md";
    std::fs::rename(consumer.at.join(HERE), consumer.at.join(to)).expect("it moves");
    let ran = consumer.strict();
    assert!(
        ran.out.contains("identifier.claim.stale")
            && ran.out.contains(&format!("fix (mechanical): write {to}")),
        "{ran:?}"
    );
    consumer.run(&["check", "--fix", "--no-cache"]);
    assert_eq!(
        consumer.read(".headwater/ids/decision_id/ACME-DR-0001"),
        format!("{to}\n")
    );
    let ran = consumer.strict();
    assert_eq!(ran.code, Some(0), "{ran:?}");
}

/// A shelf that binds a folder to a facet binds it under each root, at the
/// position it has there, and not at the position of the first root.
#[test]
fn a_bound_folder_is_read_under_each_root() {
    let overlay = "add:
  facets.area: {type: string, volatility: stable, values: [billing, search], guidance: {billing: Money., search: Queries.}}
  shelves.areas:
    path: \"{root}/areas/{area}/**\"
    homogeneous: true
    kind: decision
add_to:
  projections:
    - {kind: shelf_index, for: [areas], output: \"{shelf}/README.md\", show: [bound_facets]}
";
    let consumer = shared("bound", TWO, overlay);
    let ran = consumer.resolve();
    assert_eq!(ran.code, Some(0), "{ran:?}");
    consumer.written("docs/a/areas/billing/x.md", 1);
    consumer.written("svc/b/docs/areas/search/y.md", 2);
    let ran = consumer.strict();
    assert_eq!(ran.code, Some(0), "{}{}", ran.out, ran.err);
    let ran = consumer.run(&["generate"]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    for (folder, area) in [("docs/a", "billing"), ("svc/b/docs", "search")] {
        let index = consumer.read(&format!("{folder}/areas/README.md"));
        assert!(index.contains(&format!("\n## {area}\n")), "{index}");
    }
    consumer.written("svc/b/docs/areas/docs/z.md", 3);
    let ran = consumer.strict();
    assert_eq!(ran.code, Some(1), "{}{}", ran.out, ran.err);
    assert!(ran.out.contains("svc/b/docs/areas/docs/z.md"), "{ran:?}");
}

/// Clause 5 of #2842, the first half: under one root the shelf path of the lock is
/// a string, whether the declaration writes `root:` or a `roots:` of one, and the
/// generated files are those of a package that writes the path in full.
#[test]
fn one_root_keeps_a_path_that_is_a_string() {
    let one = shared("one-root", "  root: docs/a\n", "{}\n");
    let list = shared("one-of-a-list", "  roots:\n    - docs/a\n", "{}\n");
    let mut written = Vec::new();
    for consumer in [&one, &list] {
        consumer.resolved();
        let lock = consumer.read(".headwater/taxonomy.lock");
        assert!(
            lock.contains("      path: \"docs/a/decisions/**\"\n"),
            "{}",
            near(&lock, "decisions/**")
        );
        consumer.written(HERE, 1);
        let ran = consumer.run(&["generate"]);
        assert_eq!(ran.code, Some(0), "{ran:?}");
        assert!(
            withheld(&ran).contains("shelf_index docs/a/specifications/README.md the shelf `specifications` holds no document, and an index"),
            "{ran:?}"
        );
        written.push(consumer.read("docs/a/decisions/README.md"));
    }
    assert_eq!(written[0], written[1]);
    assert!(written[0].contains("- [Decision 1](0001-one.md)"));
}

/// The layout of a shelf holds the name of a document under each root.
#[test]
fn a_layout_is_held_under_each_root() {
    let overlay = "add:
  controls.CT-PLACE-LAYOUT:
    mechanism: check:shelf.layout.not_met
    discharges: [OB-PLACE-1]
    trigger: pull_request
    posture: blocking
    acts: detective
";
    let consumer = shared("layout", TWO, overlay);
    consumer.resolved();
    consumer.written(HERE, 1);
    consumer.written("svc/b/docs/decisions/0009-two.md", 2);
    let ran = consumer.strict();
    assert_eq!(ran.code, Some(1), "{}{}", ran.out, ran.err);
    let held: Vec<&str> = ran
        .out
        .lines()
        .filter(|line| line.contains(".md") && line.contains("error"))
        .collect();
    assert!(
        ran.out.contains("shelf.layout.not_met (")
            && held
                .iter()
                .all(|line| line.contains("svc/b/docs/decisions/0009-two.md")),
        "{held:?}"
    );
}
