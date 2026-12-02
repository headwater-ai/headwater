// SPDX-License-Identifier: Apache-2.0
//! What the engine makes of one declaration that lists several corpus roots.
//!
//! # The defect this target exists for
//!
//! An adopter keeps a monorepo with one documentation set beside each service
//! (#2105). The engine read one corpus root, so the adopter ran one declaration
//! per service, each with its own base, and every link from one set into
//! another read as a path that does not exist. The owner ruled on the issue
//! on 2026-12-01: "one corpus, many roots". The declaration lists the roots
//! under `corpus.roots`, the census walks each one, and a link between two
//! roots is an ordinary link of one corpus, with one lock and one graph.
//!
//! # Why these cases drive the binary
//!
//! The claim is about what a strict run reports and exits with, on the terms
//! `discriminator_unresolved.rs` states. Each case assembles a scratch
//! repository from this repository's taxonomy, declares two roots, `docs` and
//! `svc/b/docs`, with a code directory `svc/b/src` between them that is in
//! neither, adds a shelf under each root, and runs the built binary.

use std::path::{Path, PathBuf};
use std::process::Command;

fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../..")
        .canonicalize()
        .expect("the repository root resolves")
}

/// The two shelves each case adds to this repository's overlay, one under each
/// root. Both are heterogeneous, for the reason `bound_facet.rs` gives.
const OVERLAY: &str = "
  shelves.roots_here:
    path: docs/roots/**
    homogeneous: false
    discriminator: doc_type
    kinds: [review_record]
  shelves.roots_there:
    path: svc/b/docs/**
    homogeneous: false
    discriminator: doc_type
    kinds: [review_record]
";

/// The declaration's one root, as this repository writes it.
const ONE_ROOT: &str = "  root: docs\n";

/// The same block with two roots.
const TWO_ROOTS: &str = "  roots:\n    - docs\n    - svc/b/docs\n";

/// The document under the first root.
const HERE: &str = "docs/roots/a.md";

/// The document under the second root.
const THERE: &str = "svc/b/docs/b.md";

/// A code file between the two roots, which is in neither.
const CODE: &str = "svc/b/src/lib.rs";

/// A scratch repository holding this repository's taxonomy, with two roots
/// declared, a shelf under each, and nothing else.
struct Root {
    at: PathBuf,
}

impl Root {
    fn new(label: &str) -> Root {
        let at = std::env::temp_dir().join(format!(
            "headwater-cli-corpus-roots-{}-{label}",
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
            declaration.replacen(ONE_ROOT, TWO_ROOTS, 1),
        )
        .expect("the declaration writes");
        let overlay = std::fs::read_to_string(repository.join(".headwater/overlay.yml"))
            .expect("the overlay reads");
        assert!(
            overlay.contains("\nadd:\n"),
            "the overlay has an `add` block"
        );
        std::fs::write(
            declarations.join("overlay.yml"),
            overlay.replacen("\nadd:\n", &format!("\nadd:\n{OVERLAY}"), 1),
        )
        .expect("the overlay writes");
        // The stubs `bound_facet.rs` writes, for the reason it gives: one entry
        // under each governed scope this repository declares, so that a strict
        // run over a clean corpus exits 0.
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
        write(&at, CODE, "pub fn service() {}\n");

        Root { at }
    }

    fn write(&self, path: &str, text: &str) {
        write(&self.at, path, text);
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

    fn resolve(&self) {
        let resolved = self.run(&["taxonomy", "resolve"]);
        assert_eq!(resolved.code, Some(0), "the fixture resolves: {resolved:?}");
    }

    fn strict(&self) -> Ran {
        self.run(&["check", "--strict", "--no-cache"])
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

/// The two streams held apart, on `discriminator_unresolved.rs`'s terms.
#[derive(Debug)]
struct Ran {
    code: Option<i32>,
    out: String,
    err: String,
}

impl Ran {
    /// Every finding of one rule, as the text report prints it: the location
    /// line, then the rule, the message and the fix joined by one space.
    fn of(&self, rule: &str) -> Vec<String> {
        let lines: Vec<&str> = self.out.lines().map(str::trim).collect();
        let opens = [format!("{rule}: "), format!("{rule} (")];
        (1..lines.len())
            .filter(|at| opens.iter().any(|open| lines[*at].starts_with(open)))
            .map(|at| {
                let body: Vec<&str> = lines[at..]
                    .iter()
                    .copied()
                    .take_while(|line| !line.is_empty())
                    .collect();
                format!("{}\n{}", lines[at - 1], body.join(" "))
            })
            .collect()
    }

    /// The number on the census line of a text report, `N files under the
    /// corpus root`.
    fn files(&self) -> usize {
        self.out
            .lines()
            .find_map(|line| {
                line.trim()
                    .strip_suffix(" files under the corpus root")
                    .and_then(|count| count.rsplit(' ').next())
                    .and_then(|count| count.parse().ok())
            })
            .unwrap_or_else(|| panic!("the report has a census line\n{}", self.out))
    }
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

/// A complete review record with the identifier `HW-REV-<slug>` and a body
/// that holds `body`.
fn record(slug: &str, body: &str) -> String {
    format!(
        "---\ndoc_type: review_record\nid: HW-REV-{slug}\ntitle: A review {slug}\nsummary: One review of one service.\nstatus: draft\nstatus_since: 2026-12-02\nlast_verified: 2026-12-02\n---\n\n# A review\n\nThis is a review. {body}\n"
    )
}

/// The decisive case. One identifier is held by a document under each root.
/// Only a census that walks both roots holds both claimants, so only that
/// census reports the pair, and it has a row for each document and none for
/// the code file between the roots.
#[test]
fn an_identifier_held_under_two_roots_is_claimed_twice() {
    let root = Root::new("decisive");
    root.resolve();
    root.write(HERE, &record("dup", ""));
    root.write(THERE, &record("dup", ""));
    let ran = root.strict();
    assert_eq!(ran.code, Some(1), "{}{}", ran.out, ran.err);
    let found = ran.of("identifier.claimed_twice");
    assert!(
        found.iter().any(|finding| finding.contains(HERE))
            && found.iter().any(|f| f.contains(THERE)),
        "the pair names the document under each root\n{}",
        ran.out
    );
    // Predicted before the run: one finding for each claimant, so two.
    assert_eq!(found.len(), 2, "one finding per claimant\n{}", ran.out);

    // The census counts a file added under the second root, and does not count
    // a file added to the code directory between the two roots.
    let before = root.run(&["check", "--no-cache"]).files();
    root.write("svc/b/src/more.md", "# Not corpus\n");
    let code = root.run(&["check", "--no-cache"]).files();
    assert_eq!(code, before, "a file between the roots is not a census row");
    root.write("svc/b/docs/more.txt", "A file under the second root.\n");
    let there = root.run(&["check", "--no-cache"]).files();
    assert_eq!(there, before + 1, "a file under the second root is a row");
}

/// A link from one root into the other is an ordinary link of the corpus: one
/// to a heading that exists raises nothing, one to a heading that does not is
/// `link.fragment.unresolved`, which reads only a corpus target, and one to a
/// file that does not exist is `link.path.unresolved`.
#[test]
fn a_link_between_two_roots_is_resolved_and_checked() {
    let to = "../../svc/b/docs/b.md";
    for (label, link, rule) in [
        ("link-good", format!("{to}#a-review"), None),
        (
            "link-fragment",
            format!("{to}#no-such-heading"),
            Some("link.fragment.unresolved"),
        ),
        (
            "link-missing",
            "../../svc/b/docs/missing.md".to_string(),
            Some("link.path.unresolved"),
        ),
    ] {
        let root = Root::new(label);
        root.resolve();
        root.write(HERE, &record("here", &format!("See [the other]({link}).")));
        root.write(THERE, &record("there", ""));
        let ran = root.strict();
        for each in ["link.fragment.unresolved", "link.path.unresolved"] {
            let found = ran.of(each);
            match rule == Some(each) {
                true => assert!(
                    found.iter().any(|finding| finding.starts_with(HERE)),
                    "{label}: {each} on {HERE}\n{}",
                    ran.out
                ),
                false => assert!(found.is_empty(), "{label}: no {each}\n{}", ran.out),
            }
        }
        let expected = match rule {
            Some(_) => Some(1),
            None => Some(0),
        };
        assert_eq!(ran.code, expected, "{label}\n{}{}", ran.out, ran.err);
    }
}

/// `check --path` over one root reports that root alone, which is the per-root
/// report the issue asks for: the claimant under `svc/b/docs` is printed and
/// fails the run, and nothing is printed on the claimant under `docs`.
#[test]
fn a_path_filter_reports_one_root_alone() {
    let root = Root::new("path");
    root.resolve();
    root.write(HERE, &record("dup", ""));
    root.write(THERE, &record("dup", ""));
    let ran = root.run(&["check", "--strict", "--no-cache", "--path", "svc/b/docs/**"]);
    assert_eq!(ran.code, Some(1), "{}{}", ran.out, ran.err);
    let found = ran.of("identifier.claimed_twice");
    assert!(
        !found.is_empty() && found.iter().all(|finding| finding.starts_with(THERE)),
        "the finding is on the second root\n{}",
        ran.out
    );
    assert!(
        !ran.out.contains(&format!("{HERE}:")),
        "nothing is reported on {HERE}\n{}",
        ran.out
    );

    // Over the first root, which holds no finding of its own, the run passes.
    root.write(THERE, &record("there", ""));
    let other = root.run(&["check", "--strict", "--no-cache", "--path", "docs/roots/**"]);
    assert_eq!(other.code, Some(0), "{}{}", other.out, other.err);
}

/// `generate` writes the descriptor with every root, and one site navigation
/// over both roots, with no reason against `site_nav`.
#[test]
fn generate_names_every_root_and_writes_one_navigation() {
    let root = Root::new("generate");
    root.resolve();
    root.write(HERE, &record("here", ""));
    root.write(THERE, &record("there", ""));
    let ran = root.run(&["generate"]);
    let descriptor = std::fs::read_to_string(root.at.join(".headwater/corpus.json"))
        .unwrap_or_else(|error| panic!("the descriptor is written: {error}\n{ran:?}"));
    assert!(
        descriptor.contains("\"roots\": [\n") || descriptor.contains("\"roots\":["),
        "the descriptor lists the roots\n{descriptor}"
    );
    assert!(
        descriptor.contains("\"svc/b/docs\""),
        "the descriptor names the second root\n{descriptor}"
    );
    assert!(
        !descriptor.contains("\"root\":"),
        "a descriptor of several roots writes no `root`\n{descriptor}"
    );
    assert_eq!(ran.code, Some(0), "generate writes: {ran:?}");
    assert!(
        root.at.join(".headwater/nav.yml").is_file(),
        "the navigation is written\n{}{}",
        ran.out,
        ran.err
    );
    // The report prints each projection, then what became of it on the next
    // line, so the line after `site_nav` is `written` and no reason.
    let lines: Vec<&str> = ran.out.lines().map(str::trim).collect();
    let after: Vec<&str> = lines
        .windows(2)
        .filter(|pair| pair[0].starts_with("site_nav "))
        .map(|pair| pair[1])
        .collect();
    assert_eq!(
        after,
        vec!["written"],
        "the navigation is written, and no reason is printed against it\n{}{}",
        ran.out,
        ran.err
    );
    // The descriptor is derived from the declaration: once written it holds,
    // and when the declaration names one root again it is stale.
    let check = root.run(&["generate", "--check"]);
    assert_eq!(check.code, Some(0), "the descriptor holds: {check:?}");
    let declaration = root.at.join(".headwater/taxonomy.yml");
    let text = std::fs::read_to_string(&declaration).expect("the declaration reads");
    std::fs::write(&declaration, text.replacen(TWO_ROOTS, ONE_ROOT, 1)).expect("it writes");
    root.resolve();
    let stale = root.run(&["generate", "--check"]);
    assert_eq!(
        stale.code,
        Some(1),
        "one root makes the descriptor stale: {stale:?}"
    );
    assert!(
        stale.out.contains(".headwater/corpus.json")
            || stale.err.contains(".headwater/corpus.json"),
        "the stale file is named: {stale:?}"
    );
}

/// The decisive case. With two roots the site root is the repository root, so
/// the navigation names each document by its repository path, and the site
/// hold reads a page under each root. A generator that read the first root
/// alone would name no page of the second, and the hold would read the site
/// as complete. So the last step deletes the page of the second root, and the
/// hold names it.
#[test]
fn the_navigation_and_the_site_hold_read_every_root() {
    let root = Root::new("site");
    root.resolve();
    root.write(HERE, &record("here", ""));
    root.write(THERE, &record("there", ""));
    let ran = root.run(&["generate"]);
    assert_eq!(ran.code, Some(0), "generate writes: {ran:?}");
    let nav = std::fs::read_to_string(root.at.join(".headwater/nav.yml"))
        .unwrap_or_else(|error| panic!("the navigation is written: {error}\n{ran:?}"));
    for path in [HERE, THERE] {
        assert!(
            nav.contains(&format!("\"{path}\"")),
            "the navigation names {path} by its repository path\n{nav}"
        );
    }

    // A built site with a page for every path the navigation names.
    let site = root.at.join("built");
    let mut pages = Vec::new();
    for line in nav.lines() {
        let Some(path) = line
            .trim()
            .rsplit_once(": \"")
            .and_then(|(_, path)| path.strip_suffix('"'))
            .filter(|path| path.ends_with(".md"))
        else {
            continue;
        };
        let page = headwater_generate::site::pages_of(path)
            .into_iter()
            .next()
            .expect("a Markdown path has a page");
        pages.push((path.to_string(), page));
    }
    for (_, page) in &pages {
        write(&site, page, "<html></html>\n");
    }
    let dir = site.to_str().expect("a UTF-8 path");
    let held = root.run(&["site", dir]);
    assert_eq!(held.code, Some(0), "every page is there: {held:?}");
    assert!(!held.out.contains("site.page.missing"), "{held:?}");

    // The page of the second root goes, and the hold names its source.
    let there = &pages
        .iter()
        .find(|(path, _)| path == THERE)
        .unwrap_or_else(|| panic!("the page list holds {THERE}\n{nav}"))
        .1;
    std::fs::remove_file(site.join(there)).expect("the page is removed");
    let held = root.run(&["site", dir]);
    assert_eq!(held.code, Some(1), "{held:?}");
    let missing: Vec<&str> = held
        .out
        .lines()
        .filter(|line| line.contains("site.page.missing"))
        .collect();
    assert_eq!(missing.len(), 1, "one page is missing: {held:?}");
    assert!(missing[0].contains(THERE), "it is {THERE}: {held:?}");
}

/// The kind and the shelf the `new` case adds. `review_record` sits on three
/// shelves in the fixture, and `new` refuses a kind on more than one, so this
/// case declares a kind that sits on one shelf alone, under the second root.
const NOTE: &str = "
  kinds.service_note:
    is_a: governed_document
    purpose: behavior
    write_when: a service under the second root changed what it promises
    voice: declarative
    lifecycle: standard
    identifier: {scheme: review_id}
    facets:
      require: [title]
  shelves.service_notes:
    path: svc/b/docs/notes/**
    homogeneous: true
    kind: service_note
";

/// `headwater new` places a document of a shelf under the second root beneath
/// that root, and the strict run over the result passes. Placement reads the
/// shelf pattern, which is repository-relative, so this case held before the
/// site generators read several roots. It is coverage.
#[test]
fn new_places_a_document_under_the_second_root() {
    let root = Root::new("new");
    let overlay = root.at.join(".headwater/overlay.yml");
    let text = std::fs::read_to_string(&overlay).expect("the overlay reads");
    std::fs::write(
        &overlay,
        text.replacen("\nadd:\n", &format!("\nadd:\n{NOTE}"), 1),
    )
    .expect("the overlay writes");
    root.resolve();
    let ran = root.run(&[
        "new",
        "service_note",
        "--title",
        "A note on the second service",
        "--summary",
        "One note on the second service.",
        "--drafted-by",
        "claude-opus-5-5",
    ]);
    assert_eq!(ran.code, Some(0), "new writes: {ran:?}");
    let written: Vec<PathBuf> = std::fs::read_dir(root.at.join("svc/b/docs/notes"))
        .map(|entries| entries.flatten().map(|entry| entry.path()).collect())
        .unwrap_or_default();
    assert_eq!(written.len(), 1, "one file under svc/b/docs/notes: {ran:?}");
    let strict = root.strict();
    assert_eq!(strict.code, Some(0), "{}{}", strict.out, strict.err);
}

/// `explain` reads a path under the second root as a path of the corpus, and a
/// path in the code directory between the roots as outside every root.
#[cfg_attr(
    windows,
    ignore = "windows canonical-prefix: explain reads a path under the root as outside the repository"
)]
#[test]
fn explain_classifies_a_path_under_each_root() {
    let root = Root::new("explain");
    root.resolve();
    let there = root.run(&["explain", "svc/b/docs/new.md"]);
    assert!(
        there.out.contains("is a path of this corpus")
            || there.err.contains("is a path of this corpus"),
        "{there:?}"
    );
    let between = root.run(&["explain", "svc/b/src/notes.md"]);
    assert!(
        between.out.contains("outside every corpus root")
            || between.err.contains("outside every corpus root"),
        "{between:?}"
    );
}
