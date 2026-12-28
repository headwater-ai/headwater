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
struct Root {
    at: PathBuf,
}

impl Root {
    fn new(label: &str, corpus: &str, overlay: &str) -> Root {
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

    fn write(&self, path: &str, text: &str) {
        write(&self.at, path, text);
    }

    fn read(&self, path: &str) -> String {
        std::fs::read_to_string(self.at.join(path)).expect("the file reads")
    }

    fn run(&self, arguments: &[&str]) -> Ran {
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

    fn resolve(&self) -> Ran {
        self.run(&["taxonomy", "resolve"])
    }

    fn resolved(&self) {
        let ran = self.resolve();
        assert_eq!(ran.code, Some(0), "the fixture resolves: {ran:?}");
    }

    fn strict(&self) -> Ran {
        self.run(&["check", "--strict", "--no-cache"])
    }

    /// The shelf `explain` says the document at `path` matched, if any.
    fn shelf_of(&self, path: &str) -> Option<String> {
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
struct Ran {
    code: Option<i32>,
    out: String,
    err: String,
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

/// Several roots: a `{root}` shelf is refused and the refusal names the
/// remedy, and the same repository with that shelf overridden to one
/// repository-relative path resolves.
#[test]
fn a_root_shelf_under_several_roots_is_refused_with_its_remedy() {
    let roots = "  roots:\n    - docs\n    - svc/b/docs\n";
    let refused = Root::new("several", roots, SHARED);
    let ran = refused.resolve();
    assert_eq!(ran.code, Some(1), "{ran:?}");
    assert!(
        ran.err.contains("shelves.shared_proposals.path")
            && ran.err.contains("Override this shelf's `path`")
            && ran.err.contains(".headwater/overlay.yml"),
        "the refusal names the shelf, the remedy and the source: {ran:?}"
    );
    // The remedy: an override of the shelf's path in the overlay.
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
}

/// `{root}` anywhere but the whole first segment is refused at the shelf path.
#[test]
fn a_misplaced_root_is_refused_at_the_shelf_path() {
    for (label, path) in [("inner", "docs/{root}/x/**"), ("glued", "x{root}/y/**")] {
        let overlay = format!(
            "\n  shelves.misplaced:\n    path: \"{path}\"\n    homogeneous: false\n    discriminator: doc_type\n    kinds: [review_record]\n"
        );
        let repository = Root::new(label, &one_root("docs"), &overlay);
        let ran = repository.resolve();
        assert_eq!(ran.code, Some(1), "{label}: {ran:?}");
        assert!(
            ran.err.contains("shelves.misplaced.path") && ran.err.contains("whole first segment"),
            "{label}: {ran:?}"
        );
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
fn shared(label: &str, corpus: &str, overlay: &str) -> Root {
    let at = |name: &str| {
        let at = std::env::temp_dir().join(format!(
            "headwater-cli-shelf-roots-{}-{label}-{name}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&at);
        std::fs::create_dir_all(&at).expect("the directory is made");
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
fn decision(n: usize) -> String {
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
        lock.contains("path:\n                - \"docs/a/decisions/**\"\n                - \"svc/b/docs/decisions/**\"\n"),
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
    consumer.write(here, &decision(1));
    consumer.write(there, &decision(2));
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
