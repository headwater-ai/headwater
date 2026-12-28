// SPDX-License-Identifier: Apache-2.0
//! A shelf that the adopter's overlay puts outside every corpus root is one
//! `taxonomy.shelf.unread` warning (#2818).
//!
//! # The defect this file exists for
//!
//! An adopter kept pages in `wiki/` beside `docs/` and declared a shelf for
//! them under `root: docs`. `taxonomy resolve` and `check --strict` exited 0
//! and said nothing, and no page in `wiki/` was read.
//!
//! `resolve/src/unread_shelf.rs` holds each edge of "can match" as a unit
//! case. The cases here are what a user of the binary sees.

use crate::declared_namespace::{Corpus, DECLARATION, LOCK, OVERLAY};

const RULE: &str = "taxonomy.shelf.unread";

/// `add:` of one shelf of the shipped kind `decision` at `path`.
fn shelf(name: &str, path: &str) -> String {
    format!(
        "add:\n  shelves.{name}:\n    title: Pages\n    path: \"{path}\"\n    homogeneous: true\n    \
         kind: decision\n"
    )
}

/// A corpus over `headwater/standard` with `overlay` as its file, resolved
/// with `roots` as the line or lines that declare its corpus roots.
fn corpus(label: &str, roots: &str, overlay: &str) -> Corpus {
    let corpus = Corpus::new(
        &format!("shelf-unread-{label}"),
        Some("ACME"),
        Some(overlay),
    );
    // A root that is no directory is an error, and no shelf here claims these.
    for page in ["wiki/deep/a.md", "plans/a/b/deep/a.md"] {
        corpus.write(page, "# A page\n\nOne page of prose.\n");
    }
    swap(&corpus, "root: docs", roots);
    corpus.passes(&["taxonomy", "resolve"]);
    corpus
}

/// One edit of the declaration, with `from` there exactly once.
fn swap(corpus: &Corpus, from: &str, to: &str) {
    let text = corpus.read(DECLARATION);
    assert_eq!(text.matches(from).count(), 1, "`{from}` is there once");
    corpus.write(DECLARATION, &text.replacen(from, to, 1));
}

/// The findings of the rule, as `(path, message, remediation)`. The run is
/// strict and exits 0, because each one is a warning.
fn unread(corpus: &Corpus) -> Vec<[String; 3]> {
    let ran = corpus.passes(&["check", "--strict", "--format", "json"]);
    let report = headwater_yaml::load(&ran.out).expect("the report is JSON");
    let findings = report
        .value
        .as_map()
        .and_then(|map| map.get("findings"))
        .and_then(|node| node.value.as_seq())
        .expect("the report lists findings");
    let mut found = Vec::new();
    for finding in findings.iter().filter_map(|node| node.value.as_map()) {
        let field = |key: &str| {
            finding
                .get(key)
                .and_then(|node| node.value.as_scalar())
                .map(|scalar| scalar.text.clone())
                .unwrap_or_else(|| panic!("the finding states `{key}`"))
        };
        if field("rule") == RULE {
            assert_eq!(field("severity"), "warn");
            found.push(["path", "message", "remediation"].map(field));
        }
    }
    found
}

fn why(shelf: &str, path: &str, roots: &str) -> String {
    format!(
        "the shelf `{shelf}` declares `{path}`, which matches no file under a corpus root \
         ({roots}), so no file there is part of the corpus"
    )
}

const REMEDY: &str = "add the folder to `corpus.roots` in `.headwater/taxonomy.yml`, or correct \
                      the shelf's `path`, or remove the shelf";

/// **The decisive case.** One warning names the shelf, its path and the root,
/// on the overlay file, and a page there that breaks a rule is in no report.
#[test]
fn a_shelf_outside_the_corpus_root_is_one_warning_that_names_it() {
    let corpus = corpus("decisive", "root: docs", &shelf("wikis", "wiki/*.md"));
    corpus.write("wiki/w.md", "# W\n\nA [dead link](gone.md).\n");
    assert_eq!(
        unread(&corpus),
        [[
            OVERLAY.to_string(),
            why("wikis", "wiki/*.md", "`docs`"),
            REMEDY.to_string()
        ]]
    );
    let text = corpus.passes(&["check"]).flat();
    assert!(
        text.contains(&why("wikis", "wiki/*.md", "`docs`")),
        "{text}"
    );
    assert!(!text.contains("wiki/w.md"), "nothing read the page: {text}");
}

/// Under one of several roots, and under the repository root in both forms,
/// the shelf gives no warning. The remedy that the warning names is one of
/// these, so the remedy works.
#[test]
fn a_shelf_under_one_of_the_roots_gives_no_warning() {
    for (label, roots) in [
        ("two-roots", "roots: [docs, wiki]"),
        ("repository", "root: ."),
        ("repository-slash", "root: ./"),
        ("own-root", "root: wiki"),
    ] {
        let corpus = corpus(label, roots, &shelf("wikis", "wiki/*.md"));
        assert_eq!(unread(&corpus), Vec::<[String; 3]>::new(), "{label}");
        let said = corpus.passes(&["taxonomy", "resolve"]).err;
        assert!(!said.contains("which matches no file"), "{label}: {said}");
    }
}

/// An edit of the roots after the resolve makes no lock stale here, because
/// no path of the lock came from a root. The check still reports the shelf.
#[test]
fn a_root_taken_away_after_the_resolve_is_reported() {
    let corpus = corpus(
        "taken-away",
        "roots: [docs, wiki]",
        &shelf("wikis", "wiki/*.md"),
    );
    swap(&corpus, "roots: [docs, wiki]", "root: docs");
    assert_eq!(unread(&corpus).len(), 1);
}

/// The package writes its shelves under `docs/`, and a corpus somewhere else
/// has nothing to correct there. A `path` that the overlay writes over one of
/// them is the adopter's own again.
#[test]
fn only_a_path_that_the_overlay_writes_is_reported() {
    let inherited = corpus("inherited", "root: wiki", "add: {}\n");
    assert_eq!(unread(&inherited), Vec::<[String; 3]>::new());

    let moved = corpus(
        "override",
        "root: docs",
        "override:\n  shelves.decisions.path: \"adr/**\"\n",
    );
    let found: Vec<String> = unread(&moved).into_iter().map(|[_, why, _]| why).collect();
    assert_eq!(found, [why("decisions", "adr/**", "`docs`")]);

    // An operation on another member of a shelf writes no path.
    let titled = corpus(
        "title",
        "root: wiki",
        "override:\n  shelves.decisions.title: \"ADRs\"\n",
    );
    assert_eq!(unread(&titled), Vec::<[String; 3]>::new());
}

/// The message names each root, with its identifier where it has one, and a
/// path that opens with `{root}` is under the root whatever its depth.
#[test]
fn each_root_is_named_and_a_root_placeholder_is_silent() {
    let named = corpus(
        "named-roots",
        "roots: {main: docs, planner: plans/a/b}",
        &shelf("wikis", "wiki/*.md"),
    );
    let found: Vec<String> = unread(&named).into_iter().map(|[_, why, _]| why).collect();
    assert_eq!(
        found,
        [why(
            "wikis",
            "wiki/*.md",
            "`main: docs`, `planner: plans/a/b`"
        )]
    );

    let filled = corpus(
        "placeholder",
        "root: plans/a/b",
        &shelf("wikis", "{root}/*.md"),
    );
    assert_eq!(unread(&filled), Vec::<[String; 3]>::new());
}

/// Where the overlay is a block of the declaration, the finding and the line
/// name the declaration.
#[test]
fn a_shelf_of_an_overlay_block_is_reported_on_the_declaration() {
    let corpus = Corpus::new("shelf-unread-block", Some("ACME"), None);
    let block: String = shelf("wikis", "wiki/*.md")
        .lines()
        .map(|line| format!("    {line}\n"))
        .collect();
    swap(
        &corpus,
        "corpus:\n",
        &format!("  overlay:\n{block}corpus:\n"),
    );
    let said = corpus.passes(&["taxonomy", "resolve"]).err;
    let line = format!(
        "headwater: {DECLARATION}: {}. To correct it, {REMEDY}\n",
        why("wikis", "wiki/*.md", "`docs`")
    );
    assert!(said.contains(&line), "{said}");
    let paths: Vec<String> = unread(&corpus).into_iter().map(|[at, _, _]| at).collect();
    assert_eq!(paths, [DECLARATION]);
}

/// `resolve`, `resolve --check` and `validate` print one line for each shelf
/// on standard error. Standard output and the exit status are what they are
/// where the roots hold the shelves.
#[test]
fn resolve_and_validate_print_one_line_for_each_shelf() {
    let overlay = format!(
        "{}override:\n  shelves.decisions.path: \"adr/**\"\n",
        shelf("wikis", "wiki/*.md")
    );
    let corpus = corpus("lines", "root: docs", &overlay);
    assert_eq!(unread(&corpus).len(), 2);
    let expected: Vec<String> = [("decisions", "adr/**"), ("wikis", "wiki/*.md")]
        .iter()
        .map(|(shelf, path)| {
            format!(
                "headwater: {OVERLAY}: {}. To correct it, {REMEDY}",
                why(shelf, path, "`docs`")
            )
        })
        .collect();
    let verbs = [
        &["taxonomy", "resolve"][..],
        &["taxonomy", "resolve", "--check"],
        &["taxonomy", "validate"],
    ];
    let mut outs = Vec::new();
    for arguments in verbs {
        let ran = corpus.passes(arguments);
        let said: Vec<&str> = ran
            .err
            .lines()
            .filter(|line| line.contains("which matches no file"))
            .collect();
        assert_eq!(said, expected, "{arguments:?}");
        assert!(!ran.out.contains("which matches no file"), "{}", ran.out);
        outs.push(ran.out);
    }
    swap(&corpus, "root: docs", "roots: [docs, wiki, adr]");
    for (arguments, out) in verbs.into_iter().zip(outs) {
        let ran = corpus.passes(arguments);
        assert!(!ran.err.contains("which matches no file"), "{}", ran.err);
        assert_eq!(ran.out, out, "{arguments:?}");
    }
}

/// An `override` of the whole `shelves` block takes away the shelf that the
/// same overlay added, so that shelf is in no lock and gives no warning.
#[test]
fn a_shelf_that_a_later_override_of_the_block_takes_away_gives_no_warning() {
    let block: String = [
        ("decisions", "decision"),
        ("specifications", "specification"),
    ]
    .iter()
    .map(|(shelf, kind)| {
        format!(
            "    {shelf}:\n      title: Pages\n      path: \"docs/{shelf}/**\"\n      \
                 homogeneous: true\n      kind: {kind}\n"
        )
    })
    .collect();
    let corpus = corpus(
        "whole-block",
        "root: docs",
        &format!(
            "{}override:\n  shelves:\n{block}",
            shelf("wikis", "wiki/*.md")
        ),
    );
    assert!(!corpus.read(LOCK).contains("wiki/*.md"));
    assert_eq!(unread(&corpus), Vec::<[String; 3]>::new());
}

/// The path is text of the adopter, so a control byte in it reaches the
/// terminal as visible text.
#[test]
fn a_control_byte_in_the_path_is_printed_as_visible_text() {
    let corpus = corpus("escape", "root: docs", &shelf("wikis", "wiki\\e[31m/*.md"));
    let said = corpus.passes(&["taxonomy", "resolve"]).err;
    let line = said
        .lines()
        .find(|line| line.contains("which matches no file"))
        .unwrap_or_else(|| panic!("the shelf is reported: {said}"));
    assert!(line.contains("`wiki\\x1b[31m/*.md`"), "{line}");
    assert!(!said.contains('\u{1b}'), "{said:?}");
}
