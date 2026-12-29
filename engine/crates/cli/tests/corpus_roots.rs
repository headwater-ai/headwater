// SPDX-License-Identifier: Apache-2.0
//! What the engine makes of one declaration that lists several corpus roots.
//!
//! # The defect this file exists for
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
        // This repository builds its navigation at publish time (HW-DR-0154).
        // These cases read the navigation `generate` writes over two roots, so
        // the copy states it committed, and the roots are the one difference.
        let uncommitted = "      output: .headwater/nav.yml\n      committed: false\n";
        assert!(
            overlay.contains(uncommitted),
            "the overlay builds the navigation at publish time"
        );
        let overlay = overlay.replacen(uncommitted, "      output: .headwater/nav.yml\n", 1);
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

/// Roots with identifiers give what the list of the same paths gives: the
/// report of `check`, every generated file, the descriptor among them, the
/// place of a new document, and the answer of `route`. The identifiers are for
/// the placeholder alone, and no export holds them (#2842, HW-DR-0207).
#[test]
fn a_mapping_of_roots_gives_what_its_list_gives() {
    let read = |label: &str, roots: &str| {
        let root = Root::new(label);
        let at = root.at.join(".headwater/taxonomy.yml");
        let text = std::fs::read_to_string(&at).expect("the declaration reads");
        std::fs::write(&at, text.replacen(TWO_ROOTS, roots, 1)).expect("it writes");
        root.resolve();
        root.write(HERE, &record("here", ""));
        root.write(THERE, &record("there", "[a dead link](nowhere.md)\n"));
        let mut out = Vec::new();
        for arguments in [
            &["generate"][..],
            &["check", "--no-cache"],
            &["route", "edit", THERE],
            &["route", "edit", CODE],
            &[
                "new",
                "review_record",
                "Placed",
                "--directory",
                "svc/b/docs",
                "--dry-run",
            ],
        ] {
            let ran = root.run(arguments);
            out.push(format!(
                "{arguments:?} {:?}\n{}{}",
                ran.code, ran.out, ran.err
            ));
        }
        for path in [
            ".headwater/corpus.json",
            ".headwater/nav.yml",
            ".headwater/taxonomy.lock",
        ] {
            out.push(std::fs::read_to_string(root.at.join(path)).expect("the file reads"));
        }
        // A site that lacks each page and holds one that no document answers.
        root.write("public/svc/b/docs/none/index.html", "<p>x</p>\n");
        let public = root.at.join("public");
        let site = root.run(&["site", public.to_str().expect("utf-8")]);
        assert!(
            site.out.contains("svc/b/docs"),
            "the site is read: {site:?}"
        );
        out.push(format!("site {:?}\n{}{}", site.code, site.out, site.err));
        out.iter()
            .map(|text| text.replace(root.at.to_str().expect("utf-8"), "<root>"))
            .collect::<Vec<_>>()
    };
    let list = read("as-list", TWO_ROOTS);
    let mapping = read("as-mapping", "  roots: {main: docs, service: svc/b/docs}\n");
    assert_eq!(list, mapping);
    assert!(list[5].contains("svc/b/docs") && !mapping[5].contains("service"));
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

/// `headwater new` refuses a kind whose shelf lies under neither root, names
/// the shelf and both roots, exits 1, and writes neither the document nor its
/// identifier claim (#2253). Before #2253 it wrote both, and the strict run
/// named the document on no line, because the census never walked there.
#[test]
fn new_refuses_a_shelf_under_no_root_and_writes_no_claim() {
    let root = Root::new("stray");
    let stray = NOTE.replace("svc/b/docs/notes/**", "svc/c/notes/**");
    assert_ne!(stray, NOTE, "the shelf moved out of every root");
    let overlay = root.at.join(".headwater/overlay.yml");
    let text = std::fs::read_to_string(&overlay).expect("the overlay reads");
    std::fs::write(
        &overlay,
        text.replacen("\nadd:\n", &format!("\nadd:\n{stray}"), 1),
    )
    .expect("the overlay writes");
    root.resolve();
    let ran = root.run(&[
        "new",
        "service_note",
        "--title",
        "A note nobody will govern",
        "--summary",
        "One note on a shelf outside both roots.",
        "--drafted-by",
        "claude-opus-5-5",
    ]);
    assert_eq!(ran.code, Some(1), "new refuses: {ran:?}");
    for named in [
        "`service_notes`",
        "svc/c/notes/**",
        "`docs`",
        "`svc/b/docs`",
    ] {
        assert!(ran.err.contains(named), "{named} is not named: {ran:?}");
    }
    assert!(
        !root.at.join("svc/c").exists(),
        "a refused run wrote under svc/c: {ran:?}"
    );
    let claims: Vec<PathBuf> = std::fs::read_dir(root.at.join(".headwater/ids/review_id"))
        .map(|entries| entries.flatten().map(|entry| entry.path()).collect())
        .unwrap_or_default();
    assert!(claims.is_empty(), "a refused run claimed {claims:?}");
}

/// `explain` reads a path under the second root as a path of the corpus, and a
/// path in the code directory between the roots as outside every root.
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

/// The guide an adopter with a monorepo follows, read by the decisive case.
const GUIDE: &str = "docs/how-to/govern-a-monorepo-as-one-corpus.md";

/// The guide that declares the navigation, whose first overlay block the
/// decisive case takes as the `site_nav` declaration.
const PUBLISH: &str = "docs/how-to/publish-your-corpus-as-a-site.md";

/// Every fenced block of `info` in `text`, each without its fences.
fn blocks(text: &str, info: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut open: Option<Vec<&str>> = None;
    for line in text.lines() {
        match open.as_mut() {
            None if line.trim_end() == format!("```{info}") => open = Some(Vec::new()),
            None => {}
            Some(lines) if line.trim_end() == "```" => {
                found.push(lines.iter().map(|line| format!("{line}\n")).collect());
                open = None;
            }
            Some(lines) => lines.push(line),
        }
    }
    found
}

/// The first fenced block of `info` in `text` that `matches` admits, or a
/// panic that names the guide and what it looked for.
fn block(text: &str, info: &str, what: &str, matches: impl Fn(&str) -> bool) -> String {
    blocks(text, info)
        .into_iter()
        .find(|block| matches(block))
        .unwrap_or_else(|| panic!("the guide holds a ```{info} block that {what}"))
}

/// The value after `key` on the first line of `block` that opens with it,
/// without quotes.
fn value_of(block: &str, key: &str) -> String {
    block
        .lines()
        .find_map(|line| line.trim().strip_prefix(key))
        .map(|value| {
            value
                .trim()
                .trim_matches('"')
                .trim_matches('\'')
                .to_string()
        })
        .unwrap_or_else(|| panic!("the block names `{key}`\n{block}"))
}

/// A scratch repository in the shape an adopter has: the shipped package
/// vendored, then `headwater init`, as `infer_proposal.rs` builds one. It holds
/// none of this repository's own overlay, so the guide's blocks are the whole
/// difference between it and a corpus of one root.
struct Adopter {
    at: PathBuf,
}

impl Adopter {
    fn new(label: &str) -> Adopter {
        let at = std::env::temp_dir().join(format!(
            "headwater-cli-corpus-roots-adopter-{}-{label}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&at);
        std::fs::create_dir_all(at.join("docs")).expect("the root is made");
        copy(
            &repository().join(".headwater/packages/headwater-standard"),
            &at.join(".headwater/packages/headwater-standard"),
        );
        let adopter = Adopter { at };
        let init = adopter.run(&["init", "--corpus", "docs"]);
        assert_eq!(init.code, Some(0), "init writes: {init:?}");
        adopter.set_the_namespace();
        adopter
    }

    /// Step 4 of the tutorial, which the guide names as its prerequisite:
    /// `namespace: ACME` in the `corpus:` block, in place of the comment that
    /// `init` writes there. The guide's blocks are then read on the corpus that its
    /// reader has, and not on one that owes the guide a namespace.
    fn set_the_namespace(&self) {
        let declared = self.read(".headwater/taxonomy.yml");
        assert!(
            declared.contains("\n  # namespace: ACME\n"),
            "init proposes the namespace as a comment in the `corpus:` block\n{declared}"
        );
        std::fs::write(
            self.at.join(".headwater/taxonomy.yml"),
            declared.replacen("  # namespace: ACME\n", "  namespace: ACME\n", 1),
        )
        .expect("the namespace writes");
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

    fn read(&self, path: &str) -> String {
        std::fs::read_to_string(self.at.join(path))
            .unwrap_or_else(|error| panic!("{path} reads: {error}"))
    }

    /// The one Markdown file `new` wrote under `directory`, as a repository
    /// path.
    fn only_under(&self, directory: &str) -> String {
        let written: Vec<String> = std::fs::read_dir(self.at.join(directory))
            .map(|entries| {
                entries
                    .flatten()
                    .filter_map(|entry| entry.file_name().into_string().ok())
                    .filter(|name| name.ends_with(".md") && name != "README.md")
                    .collect()
            })
            .unwrap_or_default();
        assert_eq!(
            written.len(),
            1,
            "one document under {directory}: {written:?}"
        );
        format!("{directory}/{}", written[0])
    }
}

impl Drop for Adopter {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.at);
    }
}

/// The relative link from the document at `from` to the one at `to`, both
/// repository paths.
fn relative(from: &str, to: &str) -> String {
    let up = from.matches('/').count();
    format!("{}{to}", "../".repeat(up))
}

/// The decisive case of the guide. An adopter copies the guide's declaration
/// and the guide's overlay block into a corpus that `headwater init` wrote, and
/// gets a working corpus of two roots: it resolves, `new` places a document on
/// a shelf of each root, the strict run passes with a link between the roots,
/// the guide's `--path` pattern reports the second root alone, the navigation
/// names both documents by their repository paths, and a broken link between
/// the roots fails the strict run.
#[test]
fn the_monorepo_guide_declares_two_roots_that_resolve_check_and_navigate() {
    let guide = std::fs::read_to_string(repository().join(GUIDE))
        .unwrap_or_else(|error| panic!("{GUIDE} reads: {error}"));
    let declaration_block = block(&guide, "yaml", "declares `roots:`", |block| {
        block.lines().any(|line| line == "  roots:")
    });
    let overlay_block = block(&guide, "yaml", "opens `add:`", |block| {
        block.starts_with("add:\n")
    });
    // The reader of the guide finished the tutorial, so the corpus already has
    // a namespace under `corpus:`. A block that sets one is a block that only a
    // corpus without the prerequisite needs (#2624).
    let sets_a_namespace: Vec<&str> = overlay_block
        .lines()
        .filter(|line| line.contains("identifier_schemes.") && line.contains(".namespace"))
        .collect();
    assert!(
        sets_a_namespace.is_empty(),
        "the guide's `add:` block sets no namespace: {sets_a_namespace:?}"
    );
    let check_line = block(&guide, "sh", "runs `check --path`", |block| {
        block.contains("--path")
    });
    let pattern = check_line
        .split_whitespace()
        .skip_while(|word| *word != "--path")
        .nth(1)
        .map(|word| word.trim_matches('\'').trim_matches('"').to_string())
        .unwrap_or_else(|| panic!("the --path line names a pattern\n{check_line}"));
    let publish = std::fs::read_to_string(repository().join(PUBLISH))
        .unwrap_or_else(|error| panic!("{PUBLISH} reads: {error}"));
    let navigation = block(&publish, "yaml", "opens `add_to:`", |block| {
        block.starts_with("add_to:\n")
    });

    let adopter = Adopter::new("guide");

    // The guide's declaration in place of the one root `init` proposed.
    let roots = declaration_block
        .strip_prefix("corpus:\n")
        .unwrap_or_else(|| panic!("the declaration block opens `corpus:`\n{declaration_block}"));
    let declared = adopter.read(".headwater/taxonomy.yml");
    let proposed = declared
        .lines()
        .find(|line| line.starts_with("  root: "))
        .unwrap_or_else(|| panic!("init proposes one root\n{declared}"));
    std::fs::write(
        adopter.at.join(".headwater/taxonomy.yml"),
        declared.replacen(&format!("{proposed}\n"), roots, 1),
    )
    .expect("the declaration writes");

    // The guide's overlay block in place of the empty one, and the publish
    // guide's navigation after it.
    let written = adopter.read(".headwater/overlay.yml");
    assert!(
        written.ends_with("add: {}\n"),
        "init ends the overlay with `add: {{}}`"
    );
    std::fs::write(
        adopter.at.join(".headwater/overlay.yml"),
        written.replacen("add: {}\n", &format!("{overlay_block}{navigation}"), 1),
    )
    .expect("the overlay writes");

    // 1. The taxonomy resolves.
    let resolved = adopter.run(&["taxonomy", "resolve"]);
    assert_eq!(
        resolved.code,
        Some(0),
        "step 1, the guide's blocks resolve: {resolved:?}"
    );

    // 2. `new` places a document on the package's decision shelf and on the
    // guide's shelf, and the strict run passes with a link between the roots.
    let kind = overlay_block
        .lines()
        .find_map(|line| line.trim().strip_prefix("kinds."))
        .and_then(|rest| rest.strip_suffix(':'))
        .unwrap_or_else(|| panic!("the overlay block declares a kind\n{overlay_block}"))
        .to_string();
    let shelf_path = value_of(&overlay_block, "path:");
    let shelf_directory = shelf_path
        .strip_suffix("/**")
        .unwrap_or_else(|| panic!("the guide's shelf path ends `/**`: {shelf_path}"))
        .to_string();
    for (each, title) in [
        ("decision", "Keep one ledger"),
        (kind.as_str(), "Bill in arrears"),
    ] {
        let made = adopter.run(&[
            "new",
            each,
            "--title",
            title,
            "--summary",
            "One choice about one service.",
            "--drafted-by",
            "claude-opus-5-5",
        ]);
        assert_eq!(made.code, Some(0), "step 2, new {each} writes: {made:?}");
    }
    let here = adopter.only_under("docs/decisions");
    let there = adopter.only_under(&shelf_directory);
    // Both kinds take the namespace of the tutorial's step 4 and the one
    // sequence of `decision_id`, as the guide says of them.
    for (path, identifier) in [(&here, "ACME-DR-0001"), (&there, "ACME-DR-0002")] {
        let written = adopter.read(path);
        assert!(
            written
                .lines()
                .any(|line| line == format!("id: {identifier}")),
            "step 2, {path} carries `id: {identifier}`\n{written}"
        );
    }
    let link = relative(&there, &here);
    let text = adopter.read(&there);
    std::fs::write(
        adopter.at.join(&there),
        format!("{text}\nSee [the ledger]({link}).\n"),
    )
    .expect("the link writes");
    let strict = adopter.run(&["check", "--strict", "--no-cache"]);
    assert_eq!(
        strict.code,
        Some(0),
        "step 2, a corpus of two roots passes\n{}{}",
        strict.out,
        strict.err
    );

    // 3. The guide's `--path` pattern reports the second root alone: a broken
    // link under the first root fails the whole run and is not printed under
    // the pattern.
    let first = adopter.read(&here);
    std::fs::write(
        adopter.at.join(&here),
        format!("{first}\nSee [nothing](missing.md).\n"),
    )
    .expect("the broken link writes");
    let whole = adopter.run(&["check", "--strict", "--no-cache"]);
    assert_eq!(
        whole.code,
        Some(1),
        "step 3, the whole run fails\n{}",
        whole.out
    );
    let narrowed = adopter.run(&["check", "--strict", "--no-cache", "--path", &pattern]);
    assert_eq!(
        narrowed.code,
        Some(0),
        "step 3, `--path {pattern}` holds back the first root\n{}{}",
        narrowed.out,
        narrowed.err
    );
    // The run is not narrowed, so the graph block of the report still lists
    // the unresolved link. The findings are, so none is printed on it.
    let on_here = |ran: &Ran| {
        ran.of("link.path.unresolved")
            .iter()
            .any(|finding| finding.starts_with(&here))
    };
    assert!(
        on_here(&whole),
        "step 3, the whole run prints the finding on {here}\n{}",
        whole.out
    );
    assert!(
        !on_here(&narrowed),
        "step 3, `--path {pattern}` prints no finding under the first root\n{}",
        narrowed.out
    );
    std::fs::write(adopter.at.join(&here), first).expect("the first document is restored");

    // 4. The navigation names both documents by their repository paths.
    let generated = adopter.run(&["generate"]);
    assert_eq!(
        generated.code,
        Some(0),
        "step 4, generate writes: {generated:?}"
    );
    let nav = adopter.read(".headwater/nav.yml");
    for path in [&here, &there] {
        assert!(
            nav.contains(&format!("\"{path}\"")),
            "step 4, the navigation names {path}\n{nav}"
        );
    }

    // 5. A broken link between the roots fails the strict run, on the
    // document under the second root.
    let text = adopter.read(&there);
    std::fs::write(
        adopter.at.join(&there),
        text.replace(&link, &link.replace(".md", "-gone.md")),
    )
    .expect("the link breaks");
    let broken = adopter.run(&["check", "--strict", "--no-cache"]);
    assert_eq!(broken.code, Some(1), "step 5\n{}", broken.out);
    assert!(
        broken
            .of("link.path.unresolved")
            .iter()
            .any(|finding| finding.starts_with(&there)),
        "step 5, link.path.unresolved on {there}\n{}",
        broken.out
    );
    std::fs::write(adopter.at.join(&there), text).expect("the second document is restored");

    // 6. The guide names the roots, and its projection writes the index of the
    // second shelf at the top of the root it names (#2842).
    let named = block(&guide, "yaml", "gives each root an identifier", |block| {
        block.starts_with("corpus:\n  roots:\n    main: ")
    });
    let index = block(&guide, "yaml", "puts an index into one root", |block| {
        block.contains("{root:")
    });
    let entry = index
        .strip_prefix("add_to:\n  projections:\n")
        .unwrap_or_else(|| panic!("the block adds a projection\n{index}"));
    let declared = adopter.read(".headwater/taxonomy.yml");
    assert!(declared.contains(roots), "the list is there");
    let named = named.strip_prefix("corpus:\n").expect("it is checked");
    std::fs::write(
        adopter.at.join(".headwater/taxonomy.yml"),
        declared.replacen(roots, named, 1),
    )
    .expect("the declaration writes");
    let overlay = adopter.read(".headwater/overlay.yml");
    let list = "add_to:\n  projections:\n";
    assert_eq!(overlay.matches(list).count(), 1, "{overlay}");
    std::fs::write(
        adopter.at.join(".headwater/overlay.yml"),
        overlay.replacen(list, &format!("{list}{entry}"), 1),
    )
    .expect("the overlay writes");
    for arguments in [
        &["taxonomy", "resolve"][..],
        &["generate"],
        &["generate", "--check"],
        &["check", "--strict", "--no-cache"],
    ] {
        let ran = adopter.run(arguments);
        assert_eq!(ran.code, Some(0), "step 6, {arguments:?}: {ran:?}");
    }
    let index = adopter.read("services/billing/docs/INDEX.md");
    assert!(index.contains("bill-in-arrears"), "step 6\n{index}");

    // 7. The facet of the guide takes the identifier of each root (HW-DR-0207).
    let facet = block(&guide, "yaml", "declares the root facet", |block| {
        block.contains("value_from: root")
    });
    let overlay = adopter.read(".headwater/overlay.yml");
    assert_eq!(overlay.matches("\nadd:\n").count(), 1, "{overlay}");
    std::fs::write(
        adopter.at.join(".headwater/overlay.yml"),
        overlay.replacen("\nadd:\n", &format!("\nadd:\n{facet}"), 1),
    )
    .expect("the overlay writes");
    for arguments in [
        &["taxonomy", "resolve"][..],
        &["generate"],
        &["check", "--strict", "--no-cache"],
    ] {
        let ran = adopter.run(arguments);
        assert_eq!(ran.code, Some(0), "step 7, {arguments:?}: {ran:?}");
    }
    for (path, step) in [
        (&here, "the corpus root `docs` gives `service: main`"),
        (&there, "gives `service: billing`"),
    ] {
        let ran = adopter.run(&["explain", path]);
        assert!(ran.out.contains(step), "step 7: {ran:?}");
    }
    assert!(guide.contains("the corpus root `docs` gives `service: main`"));
}
