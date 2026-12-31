// SPDX-License-Identifier: Apache-2.0
//! A corpus root is read in its normal form, and the repository root is a
//! corpus root (#2528, #2252, HW-DR-0146).
//!
//! # The defect this file exists for
//!
//! An adopter whose documents sit beside the code declares `corpus.root: .`.
//! On engine 0.17.0 the walk joined each name to the root as written, so every
//! path it wrote opened `./`. No shelf pattern matched such a path, so the
//! corpus typed nothing: `headwater explain decisions/x.md` exited 1 with
//! "outside every corpus root this repository declares", `headwater check`
//! printed `./decisions/x.md`, and `headwater generate` exited 1 on a file it
//! had written itself. `./docs` failed in the same way, and `docs/` wrote a
//! site navigation whose every path opened `../` (#2252).
//!
//! HW-DR-0146 already states the rule: "The root is read in its normal form,
//! so `./docs/` and `docs` give one path", and `{root}/proposals/**` is
//! `proposals/**` under `corpus.root: .`. The resolver filled that path, and
//! the census then matched it against paths that no fill could produce.
//!
//! # How each case is built
//!
//! Each case writes a small repository of its own: the vendored package of
//! this repository with no bundle, one decision shelf in an overlay, one
//! decision, its claim file, and two projections. It does not start from
//! `common::Root`, whose shelves all sit under `docs/`: under the root `.` a
//! copy of this repository's own overlay would read every stub beside the
//! corpus as a document.

use crate::common;
use common::Ran;
use std::path::{Path, PathBuf};

/// The decision's identifier.
const ID: &str = "ACME-DR-0001";

/// The decision's file name.
const FILE: &str = "0001-use-a-queue.md";

const DECISION: &str = "---\nid: ACME-DR-0001\ntitle: Use a queue\nstatus: current\n\
status_since: 2026-08-01\nlast_verified: 2026-08-01\nsummary: One decision that says the \
service uses a queue.\nprovenance:\n  warrant: asserted\n  agency: human\n  evidence_basis: \
unevidenced\n---\n\n# Use a queue\n\n## Context\n\nA fixture.\n\n## Decision\n\nIt uses a \
queue.\n\n## Consequences\n\nThe check reads it.\n";

/// What one case declares.
struct Shape<'a> {
    /// The value of `corpus.root`, as the author writes it.
    root: &'a str,
    /// The path of the one shelf.
    shelf: &'a str,
    /// The folder of the decision, from the repository root.
    folder: &'a str,
    /// The path of the one exclusion.
    exclusion: &'a str,
}

/// What a case adds to the overlay beside the one shelf and its two
/// projections.
#[derive(Default)]
struct Extra<'a> {
    /// More shelves, as lines of the `add:` block.
    shelves: &'a str,
    /// More projections, as items of the `projections:` list.
    projections: &'a str,
    /// The one shelf declares no `layout`.
    no_layout: bool,
    /// The whole overlay, in place of the one shelf and its projections.
    overlay: Option<&'a str>,
}

/// A scratch repository with one decision on one shelf.
struct Repository {
    at: PathBuf,
}

/// One line of this repository's own declaration, so that a release that
/// moves the package version or the engine range moves this fixture too.
fn declared(key: &str) -> String {
    let text = std::fs::read_to_string(common::repository().join(".headwater/taxonomy.yml"))
        .expect("the declaration reads");
    text.lines()
        .find(|line| line.trim_start().starts_with(key))
        .unwrap_or_else(|| panic!("the declaration has a `{key}` line"))
        .trim()
        .to_string()
}

impl Repository {
    fn new(label: &str, shape: &Shape<'_>) -> Repository {
        Repository::with(label, shape, &Extra::default())
    }

    /// The repository with what `extra` adds, resolved.
    fn with(label: &str, shape: &Shape<'_>, extra: &Extra<'_>) -> Repository {
        let repository = Repository::written(label, shape, extra);
        let resolved = repository.run(&["taxonomy", "resolve"]);
        assert_eq!(resolved.code, Some(0), "{label} resolves: {resolved:?}");
        repository
    }

    /// The repository on disk, with no lock yet.
    fn written(label: &str, shape: &Shape<'_>, extra: &Extra<'_>) -> Repository {
        let at = common::scratch_base().join(format!(
            "headwater-cli-repository-root-{}-{label}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&at);
        common::copy(
            &common::repository().join(".headwater/packages/headwater-standard"),
            &at.join(".headwater/packages/headwater-standard"),
        );
        let (root, shelf, exclusion) = (shape.root, shape.shelf, shape.exclusion);
        write(
            &at,
            ".headwater/taxonomy.yml",
            &format!(
                "taxonomy:\n  package: headwater/standard\n  {}\n  bundles: []\n  overlay: \
                 .headwater/overlay.yml\n{}\ncorpus:\n  root: \"{root}\"\n  namespace: ACME\n  \
                 exclude:\n    - path: \"{exclusion}\"\n      reason: what the engine keeps for \
                 itself\n",
                declared("version:"),
                declared("engine:"),
            ),
        );
        let overlay = format!(
                "add:\n  shelves.local_decisions:\n    path: \"{shelf}\"\n    homogeneous: \
                 true\n    kind: decision\n{layout}    title: Decision records\n{shelves}add_to:\n  \
                 projections:\n    - kind: shelf_index\n      for: [local_decisions]\n      output: \
                 \"{{shelf}}/README.md\"\n    - kind: site_nav\n      output: \
                 .headwater/nav.yml\n{projections}",
                layout = match extra.no_layout {
                    true => "",
                    false => "    layout: \"{seq:04d}-{slug}.md\"\n",
                },
                shelves = extra.shelves,
                projections = extra.projections,
        );
        write(
            &at,
            ".headwater/overlay.yml",
            extra.overlay.unwrap_or(&overlay),
        );
        let path = match shape.folder {
            "" => FILE.to_string(),
            folder => format!("{folder}/{FILE}"),
        };
        write(&at, &path, DECISION);
        write(
            &at,
            &format!(".headwater/ids/decision_id/{ID}"),
            &format!("{path}\n"),
        );
        Repository { at }
    }

    fn run(&self, arguments: &[&str]) -> Ran {
        let mut command = std::process::Command::new(env!("CARGO_BIN_EXE_headwater"));
        common::fence(&mut command, &self.at);
        let output = command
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

    fn read(&self, path: &str) -> String {
        std::fs::read_to_string(self.at.join(path))
            .unwrap_or_else(|error| panic!("`{path}` reads: {error}"))
    }

    /// `generate` twice and `generate --check` once, each of which exits 0.
    fn generated(&self, label: &str) {
        for run in ["first", "second"] {
            let ran = self.run(&["generate"]);
            assert_eq!(ran.code, Some(0), "{label}: the {run} generate: {ran:?}");
        }
        let ran = self.run(&["generate", "--check"]);
        assert_eq!(ran.code, Some(0), "{label}: generate --check: {ran:?}");
    }
}

impl Drop for Repository {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.at);
    }
}

fn write(at: &Path, path: &str, text: &str) {
    let to = at.join(path);
    std::fs::create_dir_all(to.parent().expect("it has a parent")).expect("the directory is made");
    std::fs::write(to, text).expect("the file writes");
}

/// The rule and the path of each finding of the JSON report of `check`.
fn findings(ran: &Ran) -> Vec<(String, String)> {
    let report = headwater_yaml::load(&ran.out)
        .unwrap_or_else(|errors| panic!("stdout is one JSON document: {errors:?}\n{ran:?}"))
        .value;
    let text = |map: &headwater_yaml::Mapping, key: &str| {
        map.get(key)
            .and_then(|node| node.value.as_scalar())
            .map(|scalar| headwater_yaml::core_schema::as_str(scalar).to_string())
            .unwrap_or_default()
    };
    report
        .as_map()
        .and_then(|map| map.get("findings"))
        .and_then(|findings| findings.value.as_seq())
        .expect("the report has a list of findings")
        .iter()
        .filter_map(|finding| finding.value.as_map())
        .map(|finding| (text(finding, "rule"), text(finding, "path")))
        .collect()
}

/// Every `path` member of the JSON report of `check`, wherever it stands:
/// the report names a path in its read set and in a finding alike.
fn json_paths(ran: &Ran) -> Vec<String> {
    headwater_yaml::load(&ran.out)
        .unwrap_or_else(|errors| panic!("stdout is one JSON document: {errors:?}\n{ran:?}"));
    let member = "\"path\": \"";
    ran.out
        .match_indices(member)
        .map(|(at, _)| {
            let rest = &ran.out[at + member.len()..];
            rest[..rest.find('"').expect("the string closes")].to_string()
        })
        .collect()
}

/// The line of the text of `check` below the heading `heading`: the digest
/// below `tree`, and the file count below `census`.
fn line_below<'a>(ran: &'a Ran, heading: &str) -> &'a str {
    ran.out
        .lines()
        .skip_while(|line| *line != heading)
        .nth(1)
        .unwrap_or_else(|| panic!("the report has a `{heading}`: {}", ran.out))
        .trim()
}

/// The line of the census in the text of `check` that counts `what`.
fn census_line(ran: &Ran, what: &str) -> String {
    ran.out
        .lines()
        .find(|line| line.trim_end().ends_with(what))
        .unwrap_or_else(|| panic!("the census counts `{what}`: {}", ran.out))
        .trim()
        .to_string()
}

/// The files that `check` keeps for itself, as a case names them.
const VERDICTS: &str = ".headwater/cache/checks";

/// #2916: a run that writes the cache changes no byte of a later report. The
/// first run of `check` over a new repository writes `.headwater/cache/`, and
/// under the root `.` the census counted that folder, so the second run
/// printed another file count and another `tree` digest. HW-DR-0006 says that
/// `check --no-cache` and `check` print the same bytes.
///
/// The second exclusion holds why a declaration is no remedy: an excluded
/// file is a row of the census, so the count and the digest moved there too.
#[test]
fn a_run_that_writes_the_cache_moves_no_byte_of_the_report() {
    for (label, exclusion) in [
        ("cache-unnamed", "vendor/**"),
        ("cache-excluded", ".headwater/cache/**"),
    ] {
        for format in ["text", "json", "markdown", "sarif"] {
            let label = format!("{label}-{format}");
            let repository = Repository::new(
                &label,
                &Shape {
                    root: ".",
                    shelf: "{root}/decisions/**",
                    folder: "decisions",
                    exclusion,
                },
            );
            assert!(
                !repository.at.join(".headwater/cache").exists(),
                "{label}: a cache before the first run hides the defect"
            );
            // One date, so that a run past midnight moves nothing either.
            let cached = ["check", "--now", "2026-08-02", "--format", format];
            let uncached = [&cached[..], &["--no-cache"]].concat();
            let first = repository.run(&uncached);
            assert_eq!(first.code, Some(0), "{label}: {first:?}");
            assert!(
                !repository.at.join(".headwater/cache").exists(),
                "{label}: `--no-cache` writes no cache"
            );
            for (run, arguments) in [
                ("the first cached run", &cached[..]),
                ("the second cached run", &cached[..]),
                ("a run with no cache after them", &uncached[..]),
            ] {
                let ran = repository.run(arguments);
                assert_eq!(ran.code, Some(0), "{label}: {run}: {ran:?}");
                assert!(
                    repository.at.join(VERDICTS).is_file(),
                    "{label}: {run}: no cache was written, so the case reads nothing"
                );
                if format == "text" {
                    for heading in ["census", "tree"] {
                        assert_eq!(
                            line_below(&ran, heading),
                            line_below(&first, heading),
                            "{label}: {run}: the line below `{heading}` moved"
                        );
                    }
                }
                assert_eq!(ran.out, first.out, "{label}: {run}");
            }
        }
    }
}

/// #2916: each cache the engine writes is below the one folder that the walk
/// leaves out, so a cache that moves out of it fails here.
#[test]
fn each_cache_of_the_engine_is_below_the_folder_the_walk_leaves_out() {
    let folder = Path::new(headwater_census::walk::CACHE_DIR);
    for cache in [headwater_check::cache::CACHE, headwater_embed::CACHE] {
        assert!(
            Path::new(cache).starts_with(folder) && Path::new(cache) != folder,
            "`{cache}`"
        );
    }
    assert_eq!(
        headwater_query::mcp::CACHE_DIR,
        headwater_census::walk::CACHE_DIR
    );
}

/// #2916: no census row covers a file of the cache, so `explain` says that
/// the path is outside, and never that no document is written there yet.
#[test]
fn explain_puts_a_file_of_the_cache_outside_every_corpus_root() {
    let repository = Repository::new(
        "cache-explained",
        &Shape {
            root: ".",
            shelf: "{root}/decisions/**",
            folder: "decisions",
            exclusion: "vendor/**",
        },
    );
    let ran = repository.run(&["check"]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    assert!(repository.at.join(VERDICTS).is_file(), "{ran:?}");
    let ran = repository.run(&["explain", VERDICTS]);
    assert_eq!(ran.code, Some(1), "{ran:?}");
    assert!(
        ran.err
            .contains("is outside every corpus root this repository declares"),
        "{ran:?}"
    );
}

/// The decisive case. With the corpus root at the repository root, in each of
/// its spellings, the decision takes its shelf, `explain` answers for its
/// path and for its identifier, no path that `check` prints opens `./`, and
/// `generate` writes a tree that its own check passes.
#[test]
fn the_repository_root_is_a_corpus_root_in_each_spelling() {
    for (label, root) in [("dot", "."), ("dot-slash", "./"), ("dot-dot", "./.")] {
        let repository = Repository::new(
            label,
            &Shape {
                root,
                shelf: "{root}/decisions/**",
                folder: "decisions",
                exclusion: ".headwater/**",
            },
        );
        let document = format!("decisions/{FILE}");

        let ran = repository.run(&["explain", &document]);
        assert_eq!(ran.code, Some(0), "{label}: explain by path: {ran:?}");
        assert!(
            ran.out.contains("shelf `local_decisions`") && ran.out.contains("decision"),
            "{label}: the path takes the shelf and its kind: {ran:?}"
        );
        let ran = repository.run(&["explain", ID]);
        assert_eq!(ran.code, Some(0), "{label}: explain by identifier: {ran:?}");

        repository.generated(label);
        assert!(
            repository
                .read(".headwater/corpus.json")
                .contains("\"root\": \".\""),
            "{label}: the descriptor names the repository root as `.`"
        );
        assert!(
            repository
                .read(".headwater/taxonomy.lock")
                .contains("\ncorpus_roots:\n    - \".\"\n"),
            "{label}: the lock names the repository root as `.`"
        );
        assert!(
            repository
                .read("decisions/README.md")
                .contains("](0001-use-a-queue.md"),
            "{label}: the shelf index lists the decision"
        );
        assert!(
            repository
                .read(".headwater/nav.yml")
                .contains("\"Use a queue\": \"decisions/0001-use-a-queue.md\""),
            "{label}: the navigation names the decision from the repository root"
        );

        let text = repository.run(&["check", "--no-cache"]);
        assert_eq!(text.code, Some(0), "{label}: {text:?}");
        let dotted: Vec<&str> = text
            .out
            .split_whitespace()
            .filter(|word| word.trim_start_matches(['`', '"', '(']).starts_with("./"))
            .collect();
        assert!(
            dotted.is_empty(),
            "{label}: the text of check holds a path that opens `./`: {dotted:?}\n{}",
            text.out
        );

        assert_eq!(
            census_line(&text, "typed decision"),
            "1 typed decision",
            "{label}: the one decision is typed"
        );
        assert!(
            !text.out.contains(" untyped"),
            "{label}: no file is untyped: {}",
            text.out
        );

        let json = repository.run(&["check", "--no-cache", "--format", "json"]);
        assert_eq!(json.code, Some(0), "{label}: {json:?}");
        let paths = json_paths(&json);
        assert!(
            paths.contains(&document),
            "{label}: the report names the decision by its repository path, or the case reads \
             nothing: {paths:?}"
        );
        let dotted: Vec<&String> = paths
            .iter()
            .filter(|path| path.starts_with("./") || path.starts_with('/'))
            .collect();
        assert!(
            dotted.is_empty(),
            "{label}: the JSON report holds a path that is not relative to the repository: \
             {dotted:?}"
        );
        assert!(
            !json.out.contains("\"./"),
            "{label}: no string of the JSON report opens `./`: {}",
            json.out
        );
        let strict = repository.run(&["check", "--strict", "--no-cache"]);
        assert_eq!(strict.code, Some(0), "{label}: {strict:?}");
    }
}

/// The regression the fix must not cause. Under the root `.` on engine 0.17.0
/// only a pattern that opened `./` matched, so an adopter who worked around
/// the defect wrote the exclusion and the shelf path in that form, and `init
/// --corpus .` wrote such an exclusion as its example. Both still apply, the
/// index of the shelf is written at `decisions/README.md`, and the tree is
/// the one that the plain spelling gives.
#[test]
fn a_pattern_that_opens_with_a_dot_segment_still_applies_under_the_repository_root() {
    let plain = Repository::new(
        "plain",
        &Shape {
            root: ".",
            shelf: "decisions/**",
            folder: "decisions",
            exclusion: ".headwater/**",
        },
    );
    let dotted = Repository::new(
        "dotted",
        &Shape {
            root: ".",
            shelf: "./decisions/**",
            folder: "decisions",
            exclusion: "./.headwater/**",
        },
    );
    plain.generated("plain");
    dotted.generated("dotted");
    let document = format!("decisions/{FILE}");
    let ran = dotted.run(&["explain", &document]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    assert!(ran.out.contains("shelf `local_decisions`"), "{ran:?}");
    for path in ["decisions/README.md", ".headwater/nav.yml"] {
        assert_eq!(
            dotted.read(path),
            plain.read(path),
            "`{path}` is one file under both spellings"
        );
    }
    assert!(
        !dotted.at.join("./decisions/README.md").is_symlink()
            && dotted.read("decisions/README.md").contains("Use a queue"),
        "the index stands at `decisions/README.md`"
    );
    // The exclusion applies: both runs exclude the same count of files, and
    // it is not zero. The reports name the same paths.
    let (plain_text, dotted_text) = (
        plain.run(&["check", "--no-cache"]),
        dotted.run(&["check", "--no-cache"]),
    );
    let excluded = census_line(&dotted_text, " excluded");
    assert_eq!(excluded, census_line(&plain_text, " excluded"));
    assert!(
        !excluded.starts_with("0 "),
        "the exclusion claims a file: {excluded}"
    );
    assert_eq!(
        census_line(&dotted_text, "typed decision"),
        "1 typed decision"
    );
    let (plain, dotted) = (
        plain.run(&["check", "--no-cache", "--format", "json"]),
        dotted.run(&["check", "--no-cache", "--format", "json"]),
    );
    let (plain, dotted) = (json_paths(&plain), json_paths(&dotted));
    assert!(dotted.contains(&document), "{dotted:?}");
    assert_eq!(dotted, plain, "both spellings report the same paths");
}

/// #2252. `docs`, `docs/` and `./docs` are one root, so `generate` writes one
/// tree for the three: the shelf index, the site navigation and the
/// descriptor are byte-identical. On engine 0.17.0 `docs/` wrote every
/// navigation path with `../` in front, and `./docs` wrote an empty
/// navigation and no index.
#[test]
fn three_spellings_of_one_root_generate_one_tree() {
    let outputs = [
        "docs/adr/README.md",
        ".headwater/nav.yml",
        ".headwater/corpus.json",
    ];
    let mut first: Option<Vec<String>> = None;
    for (label, root) in [("plain", "docs"), ("slash", "docs/"), ("dot", "./docs")] {
        let repository = Repository::new(
            &format!("docs-{label}"),
            &Shape {
                root,
                shelf: "{root}/adr/**",
                folder: "docs/adr",
                exclusion: "docs/vendor/**",
            },
        );
        repository.generated(label);
        let ran = repository.run(&["explain", &format!("docs/adr/{FILE}")]);
        assert_eq!(ran.code, Some(0), "{label}: {ran:?}");
        let written: Vec<String> = outputs.iter().map(|path| repository.read(path)).collect();
        assert!(
            written[1].contains("\"Use a queue\": \"adr/0001-use-a-queue.md\""),
            "{label}: the navigation is relative to `docs`: {}",
            written[1]
        );
        assert!(
            written[2].contains("\"root\": \"docs\""),
            "{label}: the descriptor names `docs`"
        );
        match &first {
            None => first = Some(written),
            Some(first) => {
                for (at, path) in outputs.iter().enumerate() {
                    assert_eq!(
                        written[at], first[at],
                        "{label}: `{path}` is byte-identical to the one `docs` wrote"
                    );
                }
            }
        }
        let strict = repository.run(&["check", "--strict", "--no-cache"]);
        assert_eq!(strict.code, Some(0), "{label}: {strict:?}");
    }
}

/// A message that names a root to a reader names the repository root `.`.
/// The lock of a corpus under `docs` filled `{root}` with `docs`. When the
/// declaration moves the root to the repository root, `check` reports the
/// lock as stale and names both roots.
#[test]
fn a_stale_lock_names_the_repository_root_as_a_dot() {
    let repository = Repository::new(
        "stale",
        &Shape {
            root: "docs",
            shelf: "{root}/adr/**",
            folder: "docs/adr",
            exclusion: ".headwater/**",
        },
    );
    let declaration = repository.read(".headwater/taxonomy.yml");
    assert!(declaration.contains("root: \"docs\""));
    write(
        &repository.at,
        ".headwater/taxonomy.yml",
        &declaration.replacen("root: \"docs\"", "root: \"./\"", 1),
    );
    let ran = repository.run(&["check", "--no-cache"]);
    let said = format!("{}{}", ran.out, ran.err);
    let flat = said.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(
        flat.contains("it declares the corpus root(s) `.`, and the lock was filled from `docs`"),
        "{said}"
    );
}

/// A shelf that sits directly at the repository root. Its directory is the
/// repository root, so its index is `README.md`, with no `/` in front, and
/// `headwater new` writes the next decision beside it. On engine 0.17.0 the
/// two spellings with `./` worked, because the directory of the shelf read as
/// `.`, and a first form of this change broke all three: `generate` refused
/// `/README.md` as an absolute path.
#[test]
fn a_shelf_at_the_repository_root_generates_and_scaffolds_there() {
    for (label, shelf) in [
        ("filled", "{root}/*.md"),
        ("dotted", "./*.md"),
        ("any-depth", "./**"),
    ] {
        let repository = Repository::new(
            &format!("root-shelf-{label}"),
            &Shape {
                root: ".",
                shelf,
                folder: "",
                exclusion: "./.headwater/**",
            },
        );
        repository.generated(label);
        assert!(
            repository
                .read("README.md")
                .contains("](0001-use-a-queue.md"),
            "{label}: the index stands at `README.md` and lists the decision"
        );
        assert!(
            repository
                .read(".headwater/nav.yml")
                .contains("\"Use a queue\": \"0001-use-a-queue.md\""),
            "{label}: the navigation names the decision: {}",
            repository.read(".headwater/nav.yml")
        );
        assert!(
            repository
                .read(".headwater/nav.yml")
                .contains("\"README.md\""),
            "{label}: the navigation names the index of the shelf: {}",
            repository.read(".headwater/nav.yml")
        );
        let ran = repository.run(&["explain", FILE]);
        assert_eq!(ran.code, Some(0), "{label}: {ran:?}");
        assert!(
            ran.out.contains("shelf `local_decisions`"),
            "{label}: {ran:?}"
        );

        let ran = repository.run(&[
            "new",
            "decision",
            "--shelf",
            "local_decisions",
            "--title",
            "Second thing",
            "--drafted-by",
            "a-test",
        ]);
        assert_eq!(ran.code, Some(0), "{label}: new: {ran:?}");
        assert!(
            repository.at.join("0002-second-thing.md").is_file(),
            "{label}: the new decision stands at the repository root: {ran:?}"
        );
        assert_eq!(
            repository.read(".headwater/ids/decision_id/ACME-DR-0002"),
            "0002-second-thing.md\n",
            "{label}: the claim names the path with nothing in front"
        );
        // The tree that `new` left still generates.
        repository.generated(label);
    }
}

/// A `.` segment in the middle of a shelf path is read away as one at the
/// front is, so the directory of the shelf, and the index under it, hold none.
#[test]
fn a_dot_segment_inside_a_shelf_path_is_read_away() {
    let repository = Repository::new(
        "inner-dot",
        &Shape {
            root: "docs",
            shelf: "docs/./adr/**",
            folder: "docs/adr",
            exclusion: ".headwater/**",
        },
    );
    repository.generated("inner-dot");
    assert!(
        repository
            .read("docs/adr/README.md")
            .contains("](0001-use-a-queue.md"),
        "the index stands at `docs/adr/README.md`"
    );
    let ran = repository.run(&["generate"]);
    assert!(
        ran.out.contains("docs/adr/README.md") && !ran.out.contains("docs/./adr"),
        "the report names the index in its plain form: {ran:?}"
    );
    let ran = repository.run(&["explain", &format!("docs/adr/{FILE}")]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    assert!(ran.out.contains("shelf `local_decisions`"), "{ran:?}");

    // `headwater new` builds its path from the shelf path too.
    let ran = repository.run(&[
        "new",
        "decision",
        "--shelf",
        "local_decisions",
        "--title",
        "Second thing",
        "--drafted-by",
        "a-test",
    ]);
    assert_eq!(ran.code, Some(0), "new: {ran:?}");
    assert_eq!(
        repository.read(".headwater/ids/decision_id/ACME-DR-0002"),
        "docs/adr/0002-second-thing.md\n",
        "the claim names the path in its plain form"
    );
    assert!(
        ran.out.contains("wrote docs/adr/0002-second-thing.md"),
        "{ran:?}"
    );
}

/// The shape of a shelf directly at the repository root, in the spelling
/// that worked on engine 0.17.0.
const ROOT_SHELF: Shape<'static> = Shape {
    root: ".",
    shelf: "./*.md",
    folder: "",
    exclusion: "./.headwater/**",
};

/// Every projection that fills `{shelf}` writes under a shelf at the
/// repository root with nothing in front, and the file it writes is claimed:
/// `check` reports no generated file of the three as marked and written by
/// no declaration.
#[test]
fn each_shelf_output_at_the_repository_root_is_written_and_claimed() {
    let repository = Repository::with(
        "root-outputs",
        &ROOT_SHELF,
        &Extra {
            projections: "    - kind: shelf_sections\n      for: [local_decisions]\n      output: \
                          \"{shelf}/SECTIONS.md\"\n    - kind: relation_view\n      for: \
                          [local_decisions]\n      relations: [supersedes]\n      output: \
                          \"{shelf}/VIEW.md\"\n",
            ..Extra::default()
        },
    );
    repository.generated("root-outputs");
    for path in ["README.md", "SECTIONS.md", "VIEW.md"] {
        assert!(
            repository.read(path).contains("headwater:generated"),
            "`{path}` is written at the repository root"
        );
    }
    let ran = repository.run(&["check", "--no-cache", "--format", "json"]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    let unclaimed: Vec<(String, String)> = findings(&ran)
        .into_iter()
        .filter(|(rule, _)| rule == "generated.marker.unclaimed")
        .collect();
    assert!(
        unclaimed.is_empty(),
        "a declaration writes each generated file: {unclaimed:?}"
    );
}

/// Two shelves whose index lands on one path are refused, and a shelf at the
/// repository root takes part: its `{shelf}/README.md` is `README.md`, which
/// is the literal output of the other index.
#[test]
fn an_index_at_the_repository_root_clashes_with_a_literal_output_of_that_path() {
    let repository = Repository::written(
        "root-clash",
        &ROOT_SHELF,
        &Extra {
            shelves: "  shelves.other_decisions:\n    path: notes/**\n    homogeneous: true\n    \
                      kind: decision\n    title: Other records\n",
            projections: "    - kind: shelf_index\n      for: [other_decisions]\n      output: \
                          README.md\n",
            ..Extra::default()
        },
    );
    let resolved = repository.run(&["taxonomy", "resolve"]);
    let generated = repository.run(&["generate"]);
    let said = format!(
        "{}{}{}{}",
        resolved.out, resolved.err, generated.out, generated.err
    );
    assert!(
        resolved.code == Some(1) || generated.code == Some(1),
        "the clash is refused: {said}"
    );
    assert!(
        said.contains("`README.md`")
            && said.contains("local_decisions")
            && said.contains("other_decisions"),
        "the refusal names the path and both shelves: {said}"
    );
}

/// `headwater new` on a shelf at the repository root that declares no layout
/// writes `<slug>.md` there, with no `/` in front.
#[test]
fn new_writes_a_slug_at_the_repository_root_where_the_shelf_has_no_layout() {
    let repository = Repository::with(
        "root-slug",
        &ROOT_SHELF,
        &Extra {
            no_layout: true,
            ..Extra::default()
        },
    );
    let ran = repository.run(&[
        "new",
        "decision",
        "--shelf",
        "local_decisions",
        "--title",
        "Second thing",
        "--drafted-by",
        "a-test",
    ]);
    assert_eq!(ran.code, Some(0), "new: {ran:?}");
    assert!(ran.out.contains("wrote second-thing.md"), "{ran:?}");
    assert_eq!(
        repository.read(".headwater/ids/decision_id/ACME-DR-0002"),
        "second-thing.md\n"
    );
}

/// `headwater split --write` places each entry of a register on a shelf at
/// the repository root, and the claim names the path with nothing in front.
#[test]
fn split_writes_an_entry_at_the_repository_root() {
    // `split` takes a kind with one shelf, so the case moves the shelf that
    // the package gives decisions to the repository root and adds none.
    let repository = Repository::with(
        "root-split",
        &ROOT_SHELF,
        &Extra {
            overlay: Some("override:\n  shelves.decisions.path: \"./*.md\"\n"),
            ..Extra::default()
        },
    );
    write(
        &repository.at,
        "notes/register.md",
        "# Decisions\n\n| ID | Title | Summary | Context | Decision | Consequences |\n\
         |---|---|---|---|---|---|\n| ACME-DR-0007 | Seven | The seventh decision of the \
         register. | A fixture. | It is the seventh. | The check reads it. |\n",
    );
    let ran = repository.run(&[
        "split",
        "notes/register.md",
        "--kind",
        "decision",
        "--id",
        "ID",
        "--title",
        "Title",
        "--field",
        "Summary=summary",
        "--section",
        "Context",
        "--section",
        "Decision",
        "--section",
        "Consequences",
        "--now",
        "2026-12-06",
        "--write",
    ]);
    assert_eq!(ran.code, Some(0), "split: {ran:?}");
    assert!(
        repository
            .read("0007-seven.md")
            .contains("id: ACME-DR-0007"),
        "the entry stands at the repository root"
    );
    assert_eq!(
        repository.read(".headwater/ids/decision_id/ACME-DR-0007"),
        "0007-seven.md\n"
    );
}
