// SPDX-License-Identifier: Apache-2.0
//! `headwater route` names a path that the governed scope admits and that no
//! document governs (#953, `docs/interfaces/headwater-route.md`).
//!
//! The write-time hook asks this verb one question per edit. A path in scope
//! with no governing edge is the case the hook used to meet in silence, and a
//! path outside the scope, or one a document governs, must stay silent.

use crate::common;
use common::Root;

/// The stub root, with one decision that governs `tools/governed.sh`.
fn root(label: &str) -> Root {
    root_with(label, |_| ())
}

/// [`root`], with what `more` adds before the root is read.
fn root_with(label: &str, more: impl FnOnce(&std::path::Path)) -> Root {
    Root::shaped(label, |at| {
        std::fs::write(at.join("tools/governed.sh"), "").expect("the governed file writes");
        std::fs::write(
            at.join("docs/decisions/0002-the-decision-that-governs-a-tool.md"),
            "---\nid: HW-DR-0002\ntitle: The decision that governs a tool\nstatus: \
             current\nstatus_since: 2026-08-01\nlast_verified: 2026-08-01\nsummary: One \
             decision that governs one file under the tools directory.\nprovenance:\n  \
             warrant: asserted\n  agency: human\n  evidence_basis: unevidenced\nrelations:\n  \
             governs:\n    - tools/governed.sh\n---\n\n# The decision that governs a \
             tool\n\n## Context\n\nA fixture.\n\n## Decision\n\nIt governs one \
             file.\n\n## Consequences\n\nThe route names it.\n",
        )
        .expect("the decision writes");
        more(at);
    })
}

fn ungoverned(json: &str) -> &str {
    let start = json
        .find("\"ungoverned\"")
        .unwrap_or_else(|| panic!("no member in {json}"));
    let rest = &json[start..];
    let end = rest.find(']').expect("the array closes");
    &rest[..=end]
}

#[test]
fn a_path_in_scope_that_nothing_governs_is_named_with_the_lines_that_declare_it() {
    let root = root("route-ungoverned");
    let ran = root.run(&["route", "edit", "tools/unrelated.sh", "--json"]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    let member = ungoverned(&ran.out);
    assert!(
        member.contains("\"path\": \"tools/unrelated.sh\""),
        "{member}"
    );
    assert!(member.contains("\"governs\""), "{member}");

    let text = root.run(&["route", "edit", "tools/unrelated.sh"]);
    assert_eq!(text.code, Some(0), "{text:?}");
    assert!(
        text.out
            .contains("tools/unrelated.sh is in the governed scope, and nothing governs it"),
        "{}",
        text.out
    );
    assert!(
        text.out
            .contains("      governs:\n        - tools/unrelated.sh\n"),
        "{}",
        text.out
    );
    assert!(
        !text.out.contains(" — "),
        "the hook selects pointers by an em dash: {}",
        text.out
    );
}

#[test]
fn a_governed_path_and_a_path_outside_the_scope_name_nothing() {
    let root = root("route-governed");
    for path in [
        "tools/governed.sh",
        "engine/crates/stub/tests/unrelated.rs",
        "fix the tools",
    ] {
        let ran = root.run(&["route", "edit", path, "--json"]);
        assert_eq!(ran.code, Some(0), "{ran:?}");
        let member = ungoverned(&ran.out);
        assert!(!member.contains("\"path\""), "{path}: {member}");
        let text = root.run(&["route", "edit", path]);
        assert!(!text.out.contains("governed scope"), "{path}: {}", text.out);
    }
}

/// A word that ends in prose punctuation, or in a line number, names the path
/// without it. A governed file named that way is named as governed, and never
/// as a path that nothing governs with a malformed edge proposed for it.
#[test]
fn a_path_named_with_prose_punctuation_or_a_line_number_is_the_path_itself() {
    let root = root("route-punctuation");
    for task in [
        "Look at tools/governed.sh.",
        "tools/governed.sh:12",
        "(tools/governed.sh),",
        "tools/governed.sh's",
        "tools/governed.sh's.",
        "tools/governed.sh:12:3.",
    ] {
        let ran = root.run(&["route", task, "--json"]);
        assert_eq!(ran.code, Some(0), "{ran:?}");
        let member = ungoverned(&ran.out);
        assert!(!member.contains("\"path\""), "{task}: {member}");
        assert!(
            ran.out
                .contains("\"anchors\": [\n    \"tools/governed.sh\"\n  ]"),
            "{task}: {}",
            ran.out
        );
    }
    // An ungoverned file on the tree is named the same way.
    std::fs::write(root.at.join("tools/other.sh"), "").expect("the file writes");
    let ran = root.run(&["route", "edit", "tools/other.sh:3.", "--json"]);
    let member = ungoverned(&ran.out);
    assert!(member.contains("\"path\": \"tools/other.sh\""), "{member}");

    // Where something would have to come off and no shorter reading is on the
    // tree or reached by an edge, the word names nothing rather than a guess.
    let ran = root.run(&["route", "edit", "tools/unrelated.sh:3.", "--json"]);
    let member = ungoverned(&ran.out);
    assert!(!member.contains("\"path\""), "{member}");
}

/// A path that exists as written is read as written, never as a shorter path
/// that punctuation stripping would make of it. A directory and a URL name no
/// ungoverned file.
#[test]
fn a_path_on_the_tree_as_written_is_never_read_as_a_shorter_one() {
    let root = root("route-as-written");
    for (file, named) in [
        ("tools/a:b.sh", "tools/a:b.sh"),
        ("tools/zz.", "tools/zz."),
        ("tools/it's", "tools/it's"),
    ] {
        std::fs::write(root.at.join(file), "").expect("the file writes");
        let ran = root.run(&["route", "edit", file, "--json"]);
        assert_eq!(ran.code, Some(0), "{ran:?}");
        let member = ungoverned(&ran.out);
        assert!(
            member.contains(&format!("\"path\": \"{named}\"")),
            "{file}: {member}"
        );
        assert_eq!(member.matches("\"path\"").count(), 1, "{file}: {member}");
    }
    for task in [
        "tools/.",
        "tools/",
        "https://github.com/headwater-ai/headwater/blob/main/tools/other.sh",
    ] {
        let ran = root.run(&["route", "edit", task, "--json"]);
        assert_eq!(ran.code, Some(0), "{ran:?}");
        let member = ungoverned(&ran.out);
        assert!(!member.contains("\"path\""), "{task}: {member}");
    }
}

/// One more decision of the stub root, which governs `paths`.
fn a_decision(at: &std::path::Path, number: u32, word: &str, paths: &[&str]) {
    let governs: String = paths
        .iter()
        .map(|path| format!("    - \"{path}\"\n"))
        .collect();
    std::fs::write(
        at.join(format!("docs/decisions/{number:04}-the-{word}-decision.md")),
        format!(
            "---\nid: HW-DR-{number:04}\ntitle: The {word} decision\nstatus: \
             current\nstatus_since: 2026-08-01\nlast_verified: 2026-08-01\nsummary: The {word} \
             decision of the fixture.\nprovenance:\n  warrant: asserted\n  agency: human\n  \
             evidence_basis: unevidenced\nrelations:\n  governs:\n{governs}---\n\n# The {word} \
             decision\n\n## Context\n\nA fixture.\n\n## Decision\n\nIt governs what its edges \
             name.\n\n## Consequences\n\nThe route names it.\n"
        ),
    )
    .expect("the decision writes");
}

/// The `anchors` member of the JSON document, as one line.
fn anchors(json: &str) -> String {
    let start = json
        .find("\"anchors\"")
        .unwrap_or_else(|| panic!("no member in {json}"));
    let rest = &json[start..];
    let end = rest.find(']').expect("the array closes");
    rest[..=end].lines().map(str::trim).collect()
}

/// A path that is gone is an anchor where a document names it exactly
/// (#2652). The contract states it under `--path`: the edge binds nothing, and
/// the pointer is still `by` `anchor`. A dead pattern names no path.
#[test]
fn a_path_that_is_gone_names_the_document_that_names_it_exactly() {
    let root = root_with("route-path-gone", |at| {
        a_decision(at, 3, "gone", &["tools/gone.sh"]);
        a_decision(at, 4, "pattern", &["tools/none/**"]);
    });
    for call in [
        &["route", "--json", "--path", "tools/gone.sh"][..],
        &["route", "--json", "remove tools/gone.sh."],
    ] {
        let ran = root.run(call);
        assert_eq!(ran.code, Some(0), "{ran:?}");
        assert_eq!(
            anchors(&ran.out),
            "\"anchors\": [\"tools/gone.sh\"]",
            "{call:?}: {}",
            ran.out
        );
        assert!(ran.out.contains("0003-the-gone-decision.md"), "{}", ran.out);
        assert!(ran.out.contains("\"by\": \"anchor\""), "{}", ran.out);
        assert!(
            !ran.out.contains("0004-the-pattern-decision.md"),
            "{}",
            ran.out
        );
        // The path is governed, so it is not reported as ungoverned.
        let member = ungoverned(&ran.out);
        assert!(!member.contains("\"path\""), "{call:?}: {member}");
    }
    let ran = root.run(&["route", "--json", "--path", "tools/none/a.sh"]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    assert!(
        !ran.out.contains("0004-the-pattern-decision.md"),
        "{}",
        ran.out
    );
    assert!(!ran.out.contains("\"by\": \"anchor\""), "{}", ran.out);
}

/// `--path` names one path whole (#2649). A path with a space is one anchor,
/// and the sibling whose name is the text before the space is not named. The
/// same text as a task is still two words, which is the reading the contract
/// keeps for prose.
#[test]
fn a_path_option_reads_a_path_with_a_space_as_one_path() {
    let root = root_with("route-path-space", |at| {
        std::fs::write(at.join("tools/a b.sh"), "").expect("writes");
        std::fs::write(at.join("tools/a"), "").expect("writes");
        a_decision(at, 3, "spaced", &["tools/a b.sh"]);
        a_decision(at, 4, "sibling", &["tools/a"]);
    });
    let ran = root.run(&["route", "--json", "--path", "tools/a b.sh"]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    assert_eq!(
        anchors(&ran.out),
        "\"anchors\": [\"tools/a b.sh\"]",
        "{}",
        ran.out
    );
    assert!(
        ran.out.contains("0003-the-spaced-decision.md"),
        "{}",
        ran.out
    );
    assert!(
        !ran.out.contains("0004-the-sibling-decision.md"),
        "{}",
        ran.out
    );
    assert!(!ran.out.contains("\"silence\": \""), "{}", ran.out);

    // The text report names the same one path.
    let text = root.run(&["route", "--path", "tools/a b.sh"]);
    assert_eq!(text.code, Some(0), "{text:?}");
    assert!(
        text.out.contains("0003-the-spaced-decision.md"),
        "{}",
        text.out
    );
    assert!(
        !text.out.contains("0004-the-sibling-decision.md"),
        "{}",
        text.out
    );

    // The task reads two words, as before: the sibling is the anchor.
    let task = root.run(&["route", "--json", "tools/a b.sh"]);
    assert_eq!(task.code, Some(0), "{task:?}");
    assert_eq!(
        anchors(&task.out),
        "\"anchors\": [\"tools/a\"]",
        "{}",
        task.out
    );
    assert!(
        task.out.contains("0004-the-sibling-decision.md"),
        "{}",
        task.out
    );

    // The option repeats, and a task word reads beside it. Words come first.
    let both = root.run(&[
        "route",
        "--json",
        "--path",
        "tools/a b.sh",
        "edit",
        "tools/governed.sh",
        "--path",
        "tools/a",
    ]);
    assert_eq!(both.code, Some(0), "{both:?}");
    assert_eq!(
        anchors(&both.out),
        "\"anchors\": [\"tools/governed.sh\",\"tools/a b.sh\",\"tools/a\"]",
        "{}",
        both.out
    );

    // A call with no word and no path is refused, as before.
    let neither = root.run(&["route", "--json"]);
    assert_eq!(neither.code, Some(1), "{neither:?}");
    assert!(
        neither.err.contains("`route` takes a task description"),
        "{neither:?}"
    );
}

/// Nothing comes off either end of a `--path` value: `notes~` is not `notes`,
/// `_config.yml` is not `config.yml`, and a possessive, a line number and a
/// trailing dot stay in the path.
#[test]
fn a_path_option_takes_nothing_off_either_end_of_its_value() {
    let root = root_with("route-path-ends", |at| {
        for file in ["tools/notes~", "tools/notes", "_config.yml", "config.yml"] {
            std::fs::write(at.join(file), "").expect("writes");
        }
        // One more scope pattern, which admits a name at the root.
        let overlay = at.join(".headwater/overlay.yml");
        let declared = std::fs::read_to_string(&overlay).expect("reads");
        let scope = "    - site/**\n";
        assert_eq!(
            declared.matches(scope).count(),
            1,
            "the scope list ends once"
        );
        std::fs::write(
            &overlay,
            declared.replace(scope, &format!("{scope}    - \"*.cfg\"\n")),
        )
        .expect("writes");
        std::fs::write(at.join("stub.cfg"), "").expect("writes");
        a_decision(at, 3, "written", &["tools/notes~", "_config.yml"]);
        a_decision(at, 4, "shorter", &["tools/notes", "config.yml"]);
    });
    for path in ["tools/notes~", "_config.yml"] {
        let ran = root.run(&["route", "--json", "--path", path]);
        assert_eq!(ran.code, Some(0), "{ran:?}");
        assert_eq!(
            anchors(&ran.out),
            format!("\"anchors\": [\"{path}\"]"),
            "{path}: {}",
            ran.out
        );
        assert!(
            ran.out.contains("0003-the-written-decision.md"),
            "{path}: {}",
            ran.out
        );
        assert!(
            !ran.out.contains("0004-the-shorter-decision.md"),
            "{path}: {}",
            ran.out
        );
    }
    // Each reading that a word of a task gets is one that a value does not
    // get. `tools/governed.sh` is on the tree, and none of these names it.
    for path in [
        "tools/governed.sh.",
        "tools/governed.sh's",
        "tools/governed.sh:12",
        "(tools/governed.sh)",
        "tools/governed.sh,",
    ] {
        let ran = root.run(&["route", "--json", "--path", path]);
        assert_eq!(ran.code, Some(0), "{ran:?}");
        assert_eq!(anchors(&ran.out), "\"anchors\": []", "{path}: {}", ran.out);
        assert!(
            !ran.out.contains("0002-the-decision-that-governs-a-tool.md"),
            "{path}: {}",
            ran.out
        );
    }
    // An ungoverned value in the scope is named whole, with no `/` test for
    // a value under a scope pattern, and as written.
    let ran = root.run(&["route", "--json", "--path", "tools/new file.sh:3."]);
    let member = ungoverned(&ran.out);
    assert!(
        member.contains("\"path\": \"tools/new file.sh:3.\""),
        "{member}"
    );
    assert_eq!(member.matches("\"path\"").count(), 1, "{member}");
    // A value needs no `/`, because the caller said that it is a path. The
    // same name as a word of a task has none, and is no path.
    let ran = root.run(&["route", "--json", "--path", "a new.cfg"]);
    let member = ungoverned(&ran.out);
    assert!(member.contains("\"path\": \"a new.cfg\""), "{member}");
    let ran = root.run(&["route", "--json", "edit", "new.cfg"]);
    assert!(!ungoverned(&ran.out).contains("\"path\""), "{}", ran.out);
    // A directory names no ungoverned file, as for a word.
    // A value that opens with `-` is a value, in the form the hooks write.
    let ran = root.run(&["route", "--json", "--path=-tools/governed.sh"]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    assert_eq!(anchors(&ran.out), "\"anchors\": []", "{}", ran.out);
    let ran = root.run(&["route", "--json", "--path", "tools"]);
    assert!(!ungoverned(&ran.out).contains("\"path\""), "{}", ran.out);
}

/// The white space of a `--path` value is part of the path (#2649): a space
/// at an end stays, and two adjacent spaces stay two. An anchor is written
/// without the white space at its ends, so an exact edge cannot name
/// `trail/tail `, and a pattern governs it here.
#[test]
fn a_path_option_keeps_the_white_space_of_its_value() {
    let root = root_with("route-path-white-space", |at| {
        std::fs::create_dir_all(at.join("trail")).expect("made");
        for file in ["trail/tail", "tools/two  gap.rs", "tools/two gap.rs"] {
            std::fs::write(at.join(file), "").expect("writes");
        }
        a_decision(at, 3, "pattern", &["trail/**"]);
        a_decision(at, 4, "sibling", &["trail/tail"]);
        a_decision(at, 5, "double", &["tools/two  gap.rs"]);
        a_decision(at, 6, "single", &["tools/two gap.rs"]);
    });
    let (pattern, sibling) = (
        "0003-the-pattern-decision.md",
        "0004-the-sibling-decision.md",
    );
    // The sibling with no space is governed by both documents, so the fixture
    // can tell the two paths apart.
    let ran = root.run(&["route", "--json", "--path", "trail/tail"]);
    assert_eq!(
        anchors(&ran.out),
        "\"anchors\": [\"trail/tail\"]",
        "{}",
        ran.out
    );
    assert!(
        ran.out.contains(pattern) && ran.out.contains(sibling),
        "{}",
        ran.out
    );
    // A space at either end makes another path, which the pattern alone
    // reaches. No tree is asked, so the case needs no such file.
    for path in ["trail/tail ", "trail/ tail", "trail/tail\t"] {
        let ran = root.run(&["route", "--json", "--path", path]);
        assert_eq!(ran.code, Some(0), "{ran:?}");
        assert_eq!(
            anchors(&ran.out),
            format!("\"anchors\": [{path:?}]"),
            "{path:?}: {}",
            ran.out
        );
        assert!(ran.out.contains(pattern), "{path:?}: {}", ran.out);
        assert!(!ran.out.contains(sibling), "{path:?}: {}", ran.out);
    }
    // A space before the first segment makes a path that no edge reaches.
    let ran = root.run(&["route", "--json", "--path", " trail/tail"]);
    assert_eq!(anchors(&ran.out), "\"anchors\": []", "{}", ran.out);
    assert!(!ran.out.contains(sibling), "{}", ran.out);

    // Two adjacent spaces stay two.
    let (double, single) = ("0005-the-double-decision.md", "0006-the-single-decision.md");
    let ran = root.run(&["route", "--json", "--path", "tools/two  gap.rs"]);
    assert_eq!(
        anchors(&ran.out),
        "\"anchors\": [\"tools/two  gap.rs\"]",
        "{}",
        ran.out
    );
    assert!(
        ran.out.contains(double) && !ran.out.contains(single),
        "{}",
        ran.out
    );
    let ran = root.run(&["route", "--json", "--path", "tools/two gap.rs"]);
    assert_eq!(
        anchors(&ran.out),
        "\"anchors\": [\"tools/two gap.rs\"]",
        "{}",
        ran.out
    );
    assert!(
        ran.out.contains(single) && !ran.out.contains(double),
        "{}",
        ran.out
    );

    // The segments are still read as an anchor's are: `./`, an empty segment
    // and a last `/` go, and `..` takes the segment before it.
    for path in [
        "./tools/governed.sh",
        "tools//governed.sh",
        "tools/x/../governed.sh",
        "tools/governed.sh/",
    ] {
        let ran = root.run(&["route", "--json", "--path", path]);
        assert_eq!(
            anchors(&ran.out),
            "\"anchors\": [\"tools/governed.sh\"]",
            "{path}: {}",
            ran.out
        );
    }
    // The same for a path that the tree does not hold, where no real path
    // can stand in for the reading: the pattern reaches `trail/new`.
    for path in [
        "./trail/new",
        "trail/./new",
        "trail//new",
        "trail/x/../new",
        "trail/new/",
    ] {
        let ran = root.run(&["route", "--json", "--path", path]);
        assert_eq!(
            anchors(&ran.out),
            "\"anchors\": [\"trail/new\"]",
            "{path}: {}",
            ran.out
        );
    }
    // A path that is absolute, or that climbs above the repository, names
    // nothing.
    for path in ["/tools/governed.sh", "../tools/governed.sh"] {
        let ran = root.run(&["route", "--json", "--path", path]);
        assert_eq!(ran.code, Some(0), "{ran:?}");
        assert_eq!(anchors(&ran.out), "\"anchors\": []", "{path}: {}", ran.out);
    }

    // A `\` separates segments on Windows alone. On every other host it is a
    // character of a name, and `tools\governed.sh` is one name at the root.
    let ran = root.run(&["route", "--json", "--path", "tools\\governed.sh"]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    match cfg!(windows) {
        true => assert_eq!(
            anchors(&ran.out),
            "\"anchors\": [\"tools/governed.sh\"]",
            "{}",
            ran.out
        ),
        false => {
            assert_eq!(anchors(&ran.out), "\"anchors\": []", "{}", ran.out);
            assert!(
                !ran.out.contains("0002-the-decision-that-governs-a-tool.md"),
                "{}",
                ran.out
            );
        }
    }
}

/// A route that named an anchor and has no term offers its anchored pointers
/// (#2649). No part of `x.c` has two characters, so the route has no term.
#[test]
fn a_route_with_an_anchor_and_no_term_offers_the_anchored_pointer() {
    let root = root_with("route-no-term", |at| {
        std::fs::write(at.join("x.c"), "").expect("writes");
        a_decision(at, 3, "short", &["x.c"]);
    });
    for arguments in [
        ["route", "--json", "--path", "x.c"].as_slice(),
        ["route", "--json", "x.c"].as_slice(),
    ] {
        let ran = root.run(arguments);
        assert_eq!(ran.code, Some(0), "{ran:?}");
        assert!(
            ran.out.contains("\"terms\": []"),
            "{arguments:?}: {}",
            ran.out
        );
        assert_eq!(
            anchors(&ran.out),
            "\"anchors\": [\"x.c\"]",
            "{arguments:?}: {}",
            ran.out
        );
        assert_eq!(
            ran.out.matches("\"by\": ").count(),
            1,
            "{arguments:?}: {}",
            ran.out
        );
        assert!(
            ran.out.contains("\"by\": \"anchor\""),
            "{arguments:?}: {}",
            ran.out
        );
        assert!(
            ran.out.contains("0003-the-short-decision.md"),
            "{arguments:?}: {}",
            ran.out
        );
        assert!(!ran.out.contains("no_terms"), "{arguments:?}: {}", ran.out);
    }
    // With no term and no anchor, the route is silent with `no_terms`.
    for arguments in [
        ["route", "--json", "--path", "y.c"].as_slice(),
        ["route", "--json", "y.c"].as_slice(),
    ] {
        let ran = root.run(arguments);
        assert_eq!(ran.code, Some(0), "{ran:?}");
        assert!(ran.out.contains("no_terms"), "{arguments:?}: {}", ran.out);
        assert!(
            ran.out.contains("\"pointers\": []"),
            "{arguments:?}: {}",
            ran.out
        );
    }
}

/// The #951 owner ruling, "nobody governs a cache": a path git ignores is not
/// named, though a scope pattern admits it. The same root before `git init`
/// names it, so the case cannot pass on a path the scope never admitted.
#[test]
fn a_path_git_ignores_is_not_named_as_ungoverned() {
    let root = root("route-ignored");
    let path = "tools/__pycache__/stub.cpython-312.pyc";
    let cache = root.at.join(path);
    std::fs::create_dir_all(cache.parent().expect("a parent")).expect("the cache is made");
    std::fs::write(&cache, "").expect("the cache writes");
    std::fs::write(root.at.join(".gitignore"), "__pycache__/\n").expect("the ignore file writes");

    let before = root.run(&["route", "edit", path, "--json"]);
    assert!(
        ungoverned(&before.out).contains(&format!("\"path\": \"{path}\"")),
        "{}",
        before.out
    );

    let init = std::process::Command::new("git")
        .args(["init", "-q"])
        .current_dir(&root.at)
        .status()
        .expect("git runs");
    assert!(init.success());

    let after = root.run(&["route", "edit", path, "--json"]);
    assert_eq!(after.code, Some(0), "{after:?}");
    assert!(
        !ungoverned(&after.out).contains("\"path\""),
        "{}",
        after.out
    );
    let text = root.run(&["route", "edit", path]);
    assert!(!text.out.contains("governed scope"), "{}", text.out);
}

/// The relations are read off the taxonomy. A bundle that declares a second
/// governance relation onto `code_path` puts it beside `governs`, with no
/// change to the engine, so a route that named `governs` alone fails here.
#[test]
fn every_declared_relation_that_governs_the_anchor_kind_is_proposed() {
    let root = Root::shaped("route-relations", |at| {
        common::write_bundle(
            at,
            "zz-rules",
            "add:\n  relations.zz_rules:\n    family: governance\n    from: \
             [governed_document]\n    to: [code_path]\n    cardinality: many\n    created_by: \
             hook\n",
        );
        let declaration = at.join(".headwater/taxonomy.yml");
        let text = std::fs::read_to_string(&declaration).expect("the declaration reads");
        let from = "  bundles: [";
        assert!(text.contains(from), "the declaration lists its bundles");
        std::fs::write(
            &declaration,
            text.replacen(from, "  bundles: [zz-rules, ", 1),
        )
        .expect("the declaration writes");
    });
    let ran = root.run(&["route", "edit", "tools/unrelated.sh", "--json"]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    let member = ungoverned(&ran.out);
    assert!(member.contains("\"governs\""), "{member}");
    assert!(member.contains("\"zz_rules\""), "{member}");
    let text = root.run(&["route", "edit", "tools/unrelated.sh"]);
    assert!(
        text.out
            .contains("      zz_rules:\n        - tools/unrelated.sh\n"),
        "{}",
        text.out
    );
    // Exactly these two. The taxonomy declares other relations whose target
    // admits `code_path`, `traces_to` among them, and none of them governs, so
    // a route that proposed one would propose an edge nobody reads as
    // governance.
    assert_eq!(
        text.out.matches("        - tools/unrelated.sh\n").count(),
        2,
        "{}",
        text.out
    );
}

/// The stub root, with one decision whose `governs` edge onto
/// `tools/stale.sh` records a revision the file no longer has, and one whose
/// edge onto `tools/governed.sh` records none.
fn stale_root(label: &str) -> Root {
    Root::shaped(label, |at| {
        std::fs::write(at.join("tools/stale.sh"), "echo moved\n").expect("the stale file writes");
        std::fs::write(at.join("tools/governed.sh"), "").expect("the governed file writes");
        let decision = |id: &str, file: &str, entry: &str| {
            std::fs::write(
                at.join(format!("docs/decisions/{file}")),
                format!(
                    "---\nid: {id}\ntitle: A decision that governs a tool\nstatus: \
                     current\nstatus_since: 2026-08-01\nlast_verified: 2026-08-01\nsummary: One \
                     decision that governs one file under the tools directory.\nprovenance:\n  \
                     warrant: asserted\n  agency: human\n  evidence_basis: \
                     unevidenced\nrelations:\n  governs:\n{entry}---\n\n# A decision that \
                     governs a tool\n\n## Context\n\nA fixture.\n\n## Decision\n\nIt governs \
                     one file.\n\n## Consequences\n\nThe route names it.\n"
                ),
            )
            .expect("the decision writes");
        };
        decision(
            "HW-DR-0002",
            "0002-the-decision-whose-edge-went-stale.md",
            "    - to: tools/stale.sh\n      verified_revision: sha256:0000\n",
        );
        decision(
            "HW-DR-0003",
            "0003-the-decision-that-recorded-nothing.md",
            "    - tools/governed.sh\n",
        );
    })
}

/// An edge whose recorded revision differs from the one its target has now is
/// named on the pointer, in both formats. An edge that recorded nothing is
/// not, and its pointer carries the member empty (#953).
#[test]
fn a_governing_edge_whose_recorded_revision_moved_is_named_on_its_pointer() {
    let root = stale_root("route-suspect");
    let ran = root.run(&["route", "edit", "tools/stale.sh", "--json"]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    let start = ran
        .out
        .find("\"suspect\"")
        .unwrap_or_else(|| panic!("no suspect member in {}", ran.out));
    let member = &ran.out[start..];
    let member = &member[..=member.find(']').expect("the array closes")];
    assert!(
        member.contains("\"target\": \"tools/stale.sh\""),
        "{member}"
    );
    assert!(member.contains("\"verified\": \"sha256:0000\""), "{member}");
    assert!(member.contains("\"current\": \"sha256:"), "{member}");

    let text = root.run(&["route", "edit", "tools/stale.sh"]);
    assert_eq!(text.code, Some(0), "{text:?}");
    assert!(
        text.out.contains("suspect: tools/stale.sh") && text.out.contains("headwater check"),
        "{}",
        text.out
    );

    let quiet = root.run(&["route", "edit", "tools/governed.sh", "--json"]);
    assert_eq!(quiet.code, Some(0), "{quiet:?}");
    assert!(quiet.out.contains("\"suspect\": []"), "{}", quiet.out);
    let quiet = root.run(&["route", "edit", "tools/governed.sh"]);
    assert!(!quiet.out.contains("suspect"), "{}", quiet.out);
}

/// A word that a glob edge reaches as written, and whose shorter reading is on
/// the tree, names the file on the tree. A `**` edge admits
/// `tools/governed.sh's` as a string, and the route used to name that string
/// as the anchor (#953).
#[test]
fn a_reading_on_the_tree_wins_over_a_longer_one_only_a_glob_edge_reaches() {
    let root = Root::shaped("route-glob-reading", |at| {
        std::fs::write(at.join("tools/governed.sh"), "").expect("the governed file writes");
        std::fs::write(
            at.join("docs/decisions/0002-the-decision-that-governs-the-tools.md"),
            "---\nid: HW-DR-0002\ntitle: The decision that governs the tools\nstatus: \
             current\nstatus_since: 2026-08-01\nlast_verified: 2026-08-01\nsummary: One \
             decision that governs every file under the tools directory.\nprovenance:\n  \
             warrant: asserted\n  agency: human\n  evidence_basis: unevidenced\nrelations:\n  \
             governs:\n    - tools/**\n---\n\n# The decision that governs the tools\n\n## \
             Context\n\nA fixture.\n\n## Decision\n\nIt governs a directory.\n\n## \
             Consequences\n\nThe route names it.\n",
        )
        .expect("the decision writes");
    });
    let ran = root.run(&["route", "edit", "tools/governed.sh's", "header", "--json"]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    let start = ran.out.find("\"anchors\"").expect("the member is there");
    let member = &ran.out[start..];
    let member = &member[..=member.find(']').expect("the array closes")];
    assert!(member.contains("\"tools/governed.sh\""), "{member}");
    assert!(!member.contains("governed.sh's"), "{member}");
}

/// Route reads the bytes of a governed file only for an edge whose revision
/// its answer names, and that is a governing edge of an anchor the task names
/// (#1160). A load that hashed every file a `governs` edge reaches cost this
/// repository's route 0.16 s of CPU against 0.06 s before, by the median
/// user+sys of 10 interleaved runs on 2026-09-28.
///
/// Two governed files here have no interest for the task. One is a named pipe
/// with no writer, so a process that opens it to read waits forever, and one
/// is mode 000, so a process that is not root cannot read it. The task names a
/// third file that a different document governs. A route that opens the pipe
/// never answers, so the case runs the verb under a deadline and fails on it.
#[cfg(unix)]
#[test]
fn route_never_opens_a_governed_file_that_no_anchor_of_the_task_reaches() {
    use std::os::unix::fs::PermissionsExt;

    let root = Root::shaped("route-lazy-revision", |at| {
        std::fs::write(at.join("tools/governed.sh"), "").expect("the governed file writes");
        let fifo = std::process::Command::new("mkfifo")
            .arg(at.join("tools/pipe"))
            .status()
            .expect("mkfifo runs");
        assert!(fifo.success(), "the named pipe is made");
        let locked = at.join("tools/locked.sh");
        std::fs::write(&locked, "echo locked\n").expect("the locked file writes");
        std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o000))
            .expect("the mode is set");
        for (number, title, target) in [
            ("0002", "a tool", "tools/governed.sh"),
            ("0003", "a pipe", "tools/pipe"),
            ("0004", "a locked file", "tools/locked.sh"),
        ] {
            let slug = title.replace(' ', "-");
            std::fs::write(
                at.join(format!(
                    "docs/decisions/{number}-the-decision-that-governs-{slug}.md"
                )),
                format!(
                    "---\nid: HW-DR-{number}\ntitle: The decision that governs {title}\n\
                     status: current\nstatus_since: 2026-08-01\nlast_verified: 2026-08-01\n\
                     summary: One decision that governs one file under the tools \
                     directory.\nprovenance:\n  warrant: asserted\n  agency: human\n  \
                     evidence_basis: unevidenced\nrelations:\n  governs:\n    - {target}\n\
                     ---\n\n# The decision that governs {title}\n\n## Context\n\nA \
                     fixture.\n\n## Decision\n\nIt governs one file.\n\n## \
                     Consequences\n\nThe route names it.\n"
                ),
            )
            .expect("the decision writes");
        }
    });

    let (out, err) = route_under_deadline(
        &root,
        "tools/governed.sh",
        "route opened the named pipe that no anchor of its task reaches, and waited on it",
    );
    assert!(
        out.contains("HW-DR-0002"),
        "the governing decision is named: {out}"
    );
    assert!(!out.contains("HW-DR-0003"), "{out}");
    assert!(!out.contains("HW-DR-0004"), "{out}");
    assert!(!err.contains("revision"), "no revision error: {err}");
}

/// A governing edge that records no `verified_revision` can never go suspect,
/// so route has no revision to compare and reads no byte of what it governs,
/// even where the task names that very file (#1160). The edge here governs a
/// named pipe with no writer, and the task names the pipe. A route that
/// digests the pipe before it asks whether the edge recorded a revision never
/// answers.
#[cfg(unix)]
#[test]
fn route_never_reads_the_bytes_of_a_file_whose_governing_edge_records_no_revision() {
    let root = Root::shaped("route-unrecorded-revision", |at| {
        let fifo = std::process::Command::new("mkfifo")
            .arg(at.join("tools/pipe"))
            .status()
            .expect("mkfifo runs");
        assert!(fifo.success(), "the named pipe is made");
        std::fs::write(
            at.join("docs/decisions/0002-the-decision-that-governs-a-pipe.md"),
            "---\nid: HW-DR-0002\ntitle: The decision that governs a pipe\nstatus: \
             current\nstatus_since: 2026-08-01\nlast_verified: 2026-08-01\nsummary: One \
             decision that governs one named pipe under the tools directory.\nprovenance:\n  \
             warrant: asserted\n  agency: human\n  evidence_basis: unevidenced\nrelations:\n  \
             governs:\n    - tools/pipe\n---\n\n# The decision that governs a pipe\n\n## \
             Context\n\nA fixture.\n\n## Decision\n\nIt governs one file.\n\n## \
             Consequences\n\nThe route names it.\n",
        )
        .expect("the decision writes");
    });
    let (out, _) = route_under_deadline(
        &root,
        "tools/pipe",
        "route digested a governed file whose edge records no revision, and waited on it",
    );
    assert!(
        out.contains("HW-DR-0002"),
        "the governing decision is named: {out}"
    );
}

/// Run `route edit <path> --json` and fail with `hung` if it has not answered
/// in 60 s, which is how a route that opened a named pipe with no writer ends.
#[cfg(unix)]
fn route_under_deadline(root: &Root, path: &str, hung: &str) -> (String, String) {
    use std::time::{Duration, Instant};

    let mut child = root
        .command()
        .args(["route", "edit", path, "--json", "--root"])
        .arg(&root.at)
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .expect("the binary runs");
    let deadline = Instant::now() + Duration::from_secs(60);
    let status = loop {
        if let Some(status) = child.try_wait().expect("the child is there") {
            break status;
        }
        if Instant::now() > deadline {
            child.kill().expect("the child stops");
            child.wait().expect("the child is reaped");
            panic!("{hung}");
        }
        std::thread::sleep(Duration::from_millis(50));
    };
    let output = child.wait_with_output().expect("the output is read");
    let out = String::from_utf8_lossy(&output.stdout).into_owned();
    let err = String::from_utf8_lossy(&output.stderr).into_owned();
    assert!(status.success(), "{out}\n{err}");
    (out, err)
}

/// The MCP `route` tool answers the bytes `headwater route` prints, for a path
/// git ignores and for one it does not (#1161). The tool once routed with no
/// ignore list, so it named a cache the verb drops as ungoverned, and told an
/// adopter's AI client that a build product was a gap in the corpus. Both
/// paths exist on the tree, because git lists as ignored only a path that is
/// there.
#[test]
fn the_mcp_route_tool_and_the_route_verb_agree_on_an_ignored_path_and_a_tracked_one() {
    let root = root("route-mcp-ignored");
    let ignored = "tools/__pycache__/stub.cpython-312.pyc";
    let tracked = "tools/ungoverned.sh";
    let cache = root.at.join(ignored);
    std::fs::create_dir_all(cache.parent().expect("a parent")).expect("the cache is made");
    std::fs::write(&cache, "").expect("the cache writes");
    std::fs::write(root.at.join(tracked), "").expect("the tool writes");
    std::fs::write(root.at.join(".gitignore"), "__pycache__/\n").expect("the ignore file writes");
    let init = std::process::Command::new("git")
        .args(["init", "-q"])
        .current_dir(&root.at)
        .status()
        .expect("git runs");
    assert!(init.success());

    for (path, named) in [(ignored, false), (tracked, true)] {
        let verb = root.run(&["route", "edit", path]);
        assert_eq!(verb.code, Some(0), "{verb:?}");
        assert_eq!(
            verb.out.contains("governed scope"),
            named,
            "the verb on {path}\n{}",
            verb.out
        );
        let served = root.run_with(
            &["mcp", "--now", "2026-09-28"],
            &format!(
                "{{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"initialize\",\"params\":{{}}}}\n\
                 {{\"jsonrpc\":\"2.0\",\"id\":2,\"method\":\"tools/call\",\"params\":\
                 {{\"name\":\"route\",\"arguments\":{{\"task\":\"edit {path}\"}}}}}}\n"
            ),
        );
        assert_eq!(served.code, Some(0), "{served:?}");
        assert_eq!(
            served.out.contains("governed scope"),
            named,
            "the MCP tool on {path}\n{}",
            served.out
        );
        // The structured answer is taken after the filter, so an ignored path
        // is absent from its `ungoverned` account as well as from the text
        // (#1248).
        let structured = served
            .out
            .split("\"structuredContent\":")
            .nth(1)
            .unwrap_or_else(|| {
                panic!(
                    "the MCP tool on {path} carries structuredContent\n{}",
                    served.out
                )
            });
        assert_eq!(
            structured.contains(&format!("{{\"path\":\"{path}\"")),
            named,
            "structuredContent.ungoverned on {path}\n{structured}"
        );
        let answer = headwater_yaml::json::Json::string(verb.out.as_str()).render();
        assert!(
            served.out.contains(&answer),
            "the MCP tool answers the bytes of the verb on {path}\nverb:\n{}\nserved:\n{}\n{}",
            verb.out,
            served.out,
            served.err
        );
    }
}

/// The MCP server reads git's ignore list when a route asks for it, and not
/// once at start-up (#1161). A session outlives an edit to `.gitignore`, and
/// the verb reads the list on every run, so a list read once would name a path
/// the verb had stopped naming. One session routes an untracked file, the case
/// ignores it, and the same session routes it again.
#[test]
fn the_mcp_route_tool_reads_an_ignore_rule_written_after_the_session_started() {
    use std::io::{BufRead, Write};
    let root = root("route-mcp-ignored-later");
    let path = "tools/untracked.sh";
    std::fs::write(root.at.join(path), "").expect("the tool writes");
    let init = std::process::Command::new("git")
        .args(["init", "-q"])
        .current_dir(&root.at)
        .status()
        .expect("git runs");
    assert!(init.success());

    let mut child = root
        .command()
        .args(["mcp", "--now", "2026-09-28", "--root"])
        .arg(&root.at)
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::null())
        .spawn()
        .expect("the binary runs");
    let mut input = child.stdin.take().expect("the standard input is piped");
    let mut output = std::io::BufReader::new(child.stdout.take().expect("piped"));
    let mut ask = |id: u32, message: String| -> String {
        writeln!(input, "{message}").expect("the request writes");
        input.flush().expect("the request flushes");
        let mut line = String::new();
        output.read_line(&mut line).expect("the response reads");
        assert!(line.contains(&format!("\"id\":{id}")), "{line}");
        line
    };
    let route = |id: u32| {
        format!(
            "{{\"jsonrpc\":\"2.0\",\"id\":{id},\"method\":\"tools/call\",\"params\":\
             {{\"name\":\"route\",\"arguments\":{{\"task\":\"edit {path}\"}}}}}}"
        )
    };
    ask(
        1,
        "{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"initialize\",\"params\":{}}".to_owned(),
    );
    let before = ask(2, route(2));
    assert!(
        before.contains("governed scope"),
        "untracked, named: {before}"
    );

    std::fs::write(root.at.join(".gitignore"), "untracked.sh\n").expect("the ignore file writes");
    let after = ask(3, route(3));
    assert!(
        !after.contains("governed scope"),
        "ignored, not named: {after}"
    );

    drop(input);
    assert!(child.wait().expect("the server ends").success());
}

/// Route does not follow a caller or an import to the document that governs
/// it (#1358). `docs/interfaces/headwater-route.md` states this in its
/// Description: a document that governs a file which calls the named path is
/// not reached through that call, and its author declares `governs` over the
/// called file as well. [AI integration](../../../../docs/spec/ai-integration.md) fixes the read set as summaries, facets,
/// relations and code-path anchors, so route holds no call graph. The case
/// passes on the day it lands, because the engine already behaves as the
/// contract says. If route learns to follow callers, it fails, and the
/// contract changes with it.
#[test]
fn route_does_not_follow_a_caller_to_the_document_that_governs_it() {
    let root = Root::shaped("route-caller", |at| {
        std::fs::write(at.join("tools/callee.sh"), "").expect("the callee writes");
        std::fs::write(at.join("tools/caller.sh"), ". tools/callee.sh\n")
            .expect("the caller writes");
        for (number, title, target) in [
            ("0002", "the callee", "tools/callee.sh"),
            ("0003", "the caller", "tools/caller.sh"),
        ] {
            let slug = title.replace(' ', "-");
            std::fs::write(
                at.join(format!(
                    "docs/decisions/{number}-the-decision-that-governs-{slug}.md"
                )),
                format!(
                    "---\nid: HW-DR-{number}\ntitle: The decision that governs {title}\n\
                     status: current\nstatus_since: 2026-08-01\nlast_verified: 2026-08-01\n\
                     summary: One decision that governs one file under the tools \
                     directory.\nprovenance:\n  warrant: asserted\n  agency: human\n  \
                     evidence_basis: unevidenced\nrelations:\n  governs:\n    - {target}\n\
                     ---\n\n# The decision that governs {title}\n\n## Context\n\nA \
                     fixture.\n\n## Decision\n\nIt governs one file.\n\n## \
                     Consequences\n\nThe route names it.\n"
                ),
            )
            .expect("the decision writes");
        }
    });

    let ran = root.run(&["route", "edit", "tools/callee.sh", "--json"]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    assert!(
        ran.out.contains("\"id\": \"HW-DR-0002\""),
        "the decision that governs the callee is offered: {}",
        ran.out
    );
    assert!(
        ran.out.contains("\"by\": \"anchor\""),
        "the callee's decision is reached through its anchor: {}",
        ran.out
    );
    assert!(
        !ran.out.contains("HW-DR-0003"),
        "the decision that governs only the caller is not reached through the call: {}",
        ran.out
    );
}

/// An edit through a symlink inside the root reads the file the link leads
/// to, so the document that governs that file is named (#1433). A link onto
/// an ungoverned file in scope proposes the edge for the file and never for
/// the link. A link out of the root and a link that dangles keep the lexical
/// answer, which HW-OBL-0061 and #1249 state.
#[cfg(unix)]
#[test]
fn an_edit_through_a_symlink_onto_a_governed_file_names_the_governing_document() {
    use std::os::unix::fs::symlink;
    let root = root("route-symlink");
    let name = root
        .at
        .file_name()
        .and_then(|name| name.to_str())
        .expect("the root has a name")
        .to_string();
    let outside = root.at.with_file_name(format!("{name}-outside"));
    std::fs::create_dir_all(&outside).expect("the outside directory writes");
    std::fs::write(outside.join("governed.sh"), "").expect("the outside file writes");
    std::fs::write(root.at.join("tools/unrelated.sh"), "").expect("the ungoverned file writes");
    symlink("governed.sh", root.at.join("tools/alias.sh")).expect("the file link writes");
    symlink("alias.sh", root.at.join("tools/chain.sh")).expect("the chained link writes");
    symlink("tools", root.at.join("linked")).expect("the directory link writes");
    symlink("unrelated.sh", root.at.join("tools/alias-free.sh")).expect("the free link writes");
    symlink(outside.join("governed.sh"), root.at.join("tools/out.sh"))
        .expect("the out link writes");
    symlink("missing.sh", root.at.join("tools/dangling.sh")).expect("the dangling link writes");

    // (word, whether HW-DR-0002 is named by its anchor, the ungoverned path
    // the route proposes an edge for)
    let rows: [(&str, bool, Option<&str>); 6] = [
        ("tools/alias.sh", true, None),
        ("tools/chain.sh", true, None),
        ("linked/governed.sh", true, None),
        ("tools/alias-free.sh", false, Some("tools/unrelated.sh")),
        ("tools/out.sh", false, Some("tools/out.sh")),
        ("tools/dangling.sh", false, Some("tools/dangling.sh")),
    ];
    let mut wrong = Vec::new();
    for (word, governed, proposed) in rows {
        let ran = root.run(&["route", "edit", word, "--json"]);
        assert_eq!(ran.code, Some(0), "{word}: {ran:?}");
        let named =
            ran.out.contains("\"id\": \"HW-DR-0002\"") && ran.out.contains("\"by\": \"anchor\"");
        if named != governed {
            wrong.push(format!(
                "{word}: names HW-DR-0002 {named}, expected {governed}"
            ));
        }
        let member = ungoverned(&ran.out);
        match proposed {
            None if member.contains("\"path\"") => {
                wrong.push(format!("{word}: named as ungoverned: {member}"));
            }
            Some(path) if !member.contains(&format!("\"path\": \"{path}\"")) => {
                wrong.push(format!("{word}: expected ungoverned {path}: {member}"));
            }
            _ => {}
        }
        if let Some(path) = proposed {
            let text = root.run(&["route", "edit", word]);
            let line = format!("      governs:\n        - {path}\n");
            if !text.out.contains(&line) {
                wrong.push(format!("{word}: no governs line for {path}: {}", text.out));
            }
        }
    }
    std::fs::remove_dir_all(&outside).expect("the outside directory removes");

    // A root named as `.` from inside it, the way a person and the write hook
    // name one, reads a link as the absolute root does. The link reading
    // compares canonical paths, so a root as given would resolve no link.
    let relative = root
        .command()
        .current_dir(&root.at)
        .args(["route", "edit", "tools/alias.sh", "--json", "--root", "."])
        .output()
        .expect("the binary runs");
    let relative = String::from_utf8_lossy(&relative.stdout);
    if !relative.contains("\"id\": \"HW-DR-0002\"") || ungoverned(&relative).contains("\"path\"") {
        wrong.push(format!(
            "--root .: the link is not read as its file: {relative}"
        ));
    }

    // The governed spelling is itself a link onto an ungoverned file. The
    // edge governs the link, so the route names its document and proposes no
    // edge for the file the link leads to.
    std::fs::remove_file(root.at.join("tools/governed.sh")).expect("the file removes");
    symlink("unrelated.sh", root.at.join("tools/governed.sh")).expect("the governed link");
    let ran = root.run(&["route", "edit", "tools/governed.sh", "--json"]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    if !ran.out.contains("\"id\": \"HW-DR-0002\"") {
        wrong.push(format!("the governed link: no HW-DR-0002: {}", ran.out));
    }
    let member = ungoverned(&ran.out);
    if member.contains("\"path\"") {
        wrong.push(format!("the governed link: named as ungoverned: {member}"));
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// A decision for the depth fixture, with `body` after its block.
fn depth_decision(id: &str, title: &str, summary: &str, governs: &str, body: &str) -> String {
    format!(
        "---\nid: {id}\ntitle: {title}\nstatus: current\nstatus_since: 2026-08-01\n\
         last_verified: 2026-08-01\nsummary: {summary}\nprovenance:\n  warrant: asserted\n  \
         agency: human\n  evidence_basis: unevidenced\nrelations:\n  governs:\n{governs}---\n{body}"
    )
}

/// A body that carries every thing a body can carry and a front matter cannot:
/// inline links to another document and to a governed path, the identifiers of
/// other documents, a thematic break, a line that names the generated-file
/// marker, and words that a purpose and a name would match. A route that read
/// it could answer differently.
const LOUD_BODY: &str = "\n# The decision that governs a tool\n\n## Context\n\nIt cites \
     [the stale one](0003-the-decision-whose-edge-went-stale.md), HW-DR-0003, HW-DR-0004 and \
     [a tool](../../tools/stale.sh), and it governs tools/ungoverned.sh in prose only.\n\n---\n\n\
     <!-- headwater:generated shelf_index. Do not edit. -->\n\n## Decision\n\nWhat does a check \
     know about the front matter of a document. The decision that recorded nothing.\n\n## \
     Consequences\n\nThe route names it.\n";

/// The depth fixture: a stub root whose documents carry long, loud bodies, a
/// `governs` edge whose recorded revision moved, and a document whose block
/// never closes (#2225). With `not_text`, it also holds a document whose body
/// is not UTF-8.
fn depth_root(label: &str, not_text: bool) -> Root {
    Root::shaped(label, |at| {
        std::fs::write(at.join("tools/governed.sh"), "").expect("the governed file writes");
        std::fs::write(at.join("tools/stale.sh"), "echo moved\n").expect("the stale file writes");
        let decisions = at.join("docs/decisions");
        let write = |file: &str, text: &[u8]| {
            std::fs::write(decisions.join(file), text).expect("the decision writes");
        };
        write(
            "0002-the-decision-that-governs-a-tool.md",
            depth_decision(
                "HW-DR-0002",
                "The decision that governs a tool",
                "One decision that governs one file under the tools directory.",
                "    - tools/governed.sh\n",
                &LOUD_BODY.repeat(200),
            )
            .as_bytes(),
        );
        write(
            "0003-the-decision-whose-edge-went-stale.md",
            depth_decision(
                "HW-DR-0003",
                "The decision whose edge went stale",
                "One decision whose governing edge records a revision its file no longer has.",
                "    - to: tools/stale.sh\n      verified_revision: sha256:0000\n",
                LOUD_BODY,
            )
            .as_bytes(),
        );
        write(
            "0004-the-decision-about-front-matter.md",
            depth_decision(
                "HW-DR-0004",
                "The decision about front matter",
                "What a check knows about the front matter of a document and its facets.",
                "    - tools/stub\n",
                LOUD_BODY,
            )
            .as_bytes(),
        );
        write(
            "0006-the-decision-whose-block-never-closes.md",
            b"---\nid: HW-DR-0006\ntitle: The decision whose block never closes\n\n# A body\n\nThe \
              decision that governs a tool.\n",
        );
        if !not_text {
            return;
        }
        let mut not_text = depth_decision(
            "HW-DR-0005",
            "The decision whose body is not text",
            "One decision whose body holds bytes that are not UTF-8.",
            "    - tools/stub\n",
            "\n# The decision whose body is not text\n\n",
        )
        .into_bytes();
        not_text.extend_from_slice(b"\xff\xfe not text\n");
        write("0005-the-decision-whose-body-is-not-text.md", &not_text);
    })
}

/// The tasks of the depth fixture: one for each branch of the route, and the
/// branch each one must reach, as a member its JSON document carries.
const DEPTH_TASKS: &[(&str, &str)] = &[
    ("edit tools/governed.sh", "\"by\": \"anchor\""),
    ("edit tools/stale.sh", "\"current\": \"sha256:"),
    ("what does HW-DR-0004 decide", "\"by\": \"identifier\""),
    (
        "reread The decision that governs a tool",
        "\"by\": \"name\"",
    ),
    (
        "what does a check know about the front matter of a document",
        "\"by\": \"terms\"",
    ),
    (
        "edit tools/ungoverned.sh",
        "\"path\": \"tools/ungoverned.sh\"",
    ),
    ("xyzzy plugh frobnicate quuxbar", "\"pointers\": []"),
];

/// The answer at full depth, through the function the binary prints.
fn full_depth_answer(root: &Root, task: &str, json: bool) -> String {
    let loaded = headwater_api::Session::open(&root.at).expect("the fixture loads at full depth");
    headwater_cli::route::answer(
        &loaded.surface(),
        &loaded.consumer,
        &root.at,
        headwater_cli::route::Asked::task(task),
        headwater_query::Budget::default(),
        json,
        headwater_check::paint::ColorMode::Plain,
    )
}

/// `headwater route` reads front matter only, and its answer is the answer a
/// full read gives, byte for byte, for one task on each branch of the route,
/// as text and as JSON (#2225). The bodies here would change the answer if
/// the verb read them. Standard error is compared on its own, and it is empty.
#[test]
fn route_at_front_matter_depth_answers_what_a_full_read_answers() {
    let root = depth_root("route-depth", false);
    for &(task, branch) in DEPTH_TASKS {
        for json in [false, true] {
            let mut arguments = vec!["route", task];
            if json {
                arguments.push("--json");
            }
            let ran = root.run(&arguments);
            assert_eq!(ran.code, Some(0), "{task}: {ran:?}");
            assert_eq!(ran.err, "", "{task}: standard error is empty");
            assert_eq!(
                ran.out,
                full_depth_answer(&root, task, json),
                "{task}, json {json}: the front-matter answer differs from the full one"
            );
            if json {
                assert!(
                    ran.out.contains(branch),
                    "{task} reached {branch}: {}",
                    ran.out
                );
            }
        }
    }
}

/// The one place the depths differ, decided and not left out of the table
/// above (#2225). A document whose body is not UTF-8 is not text to a full
/// read, so it is no node, and `HW-DR-0005` names nothing. The verb never
/// reads those bytes, so it resolves the document from its front matter and
/// offers it, here by its identifier, and wherever else its front matter
/// would rank it. Deciding it the other way would need every body read. This
/// is also the proof, from outside the process, that the verb read no body.
#[test]
fn a_document_whose_body_is_not_text_is_the_one_answer_the_depths_differ_on() {
    let root = depth_root("route-depth-not-text", true);
    let task = "what does HW-DR-0005 decide";
    let full = full_depth_answer(&root, task, true);
    assert!(!full.contains("\"id\": \"HW-DR-0005\""), "{full}");
    let ran = root.run(&["route", task, "--json"]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    assert!(
        ran.out.contains("\"id\": \"HW-DR-0005\"") && ran.out.contains("\"by\": \"identifier\""),
        "the verb read the body that is not text: {}",
        ran.out
    );
}

/// A copy of the depth fixture with every body cut off after its closing
/// fence routes to the same bytes, and the census of a front-matter load
/// holds no digest and no body (#2225).
#[test]
fn route_prints_the_same_bytes_with_every_body_removed() {
    let root = depth_root("route-depth-cut", true);
    let mut before = Vec::new();
    for &(task, _) in DEPTH_TASKS {
        before.push(root.run(&["route", task, "--json"]));
    }

    let loaded = headwater_api::Session::open_front_matter(&root.at).expect("it loads");
    let full = headwater_api::Session::open(&root.at).expect("it loads");
    // Every task routed through the shallow load first, so that the digest
    // check below covers what the answer reads.
    for json in [false, true] {
        for &(task, _) in DEPTH_TASKS {
            headwater_cli::route::answer(
                &loaded.surface(),
                loaded.consumer(),
                &root.at,
                headwater_cli::route::Asked::task(task),
                headwater_query::Budget::default(),
                json,
                headwater_check::paint::ColorMode::Plain,
            );
        }
    }
    let mut documents = 0;
    for row in &loaded.census().rows {
        assert_eq!(row.digest, None, "{} carries a digest", row.path);
        if let Some(document) = &row.document {
            documents += 1;
            assert!(
                document.body.blocks.is_empty() && document.body.links.is_empty(),
                "{} carries a body",
                row.path
            );
            assert!(
                !document.body_digest_computed(),
                "{} computed a body digest that no route reads",
                row.path
            );
        }
    }
    assert!(documents >= 4, "the fixture parses its documents");
    assert!(
        full.census.rows.iter().any(|row| row
            .path
            .ends_with("0002-the-decision-that-governs-a-tool.md")
            && row.digest.is_some()),
        "a full load keeps its digests"
    );

    let decisions = root.at.join("docs/decisions");
    for entry in std::fs::read_dir(&decisions).expect("the shelf reads") {
        let path = entry.expect("an entry").path();
        let bytes = std::fs::read(&path).expect("the decision reads");
        // The first `\n---\n` after the opening fence closes each block here,
        // and the one document with no closing fence keeps its bytes.
        if let Some(close) = bytes[3..].windows(5).position(|w| w == b"\n---\n") {
            std::fs::write(&path, &bytes[..3 + close + 5]).expect("the cut writes");
        }
    }
    for (&(task, _), was) in DEPTH_TASKS.iter().zip(before) {
        let now = root.run(&["route", task, "--json"]);
        assert_eq!(now.code, was.code, "{task}");
        assert_eq!(now.out, was.out, "{task}: a body moved the answer");
        assert_eq!(now.err, was.err, "{task}");
    }
}

/// Every file under `at` with the digest of its bytes, sorted, so two
/// listings are equal only where no file was written, removed or changed.
fn tree_listing(at: &std::path::Path) -> Vec<(String, u64, Vec<u8>)> {
    let mut out = Vec::new();
    let mut stack = vec![at.to_path_buf()];
    while let Some(dir) = stack.pop() {
        for entry in std::fs::read_dir(&dir).expect("the directory reads") {
            let path = entry.expect("an entry").path();
            let meta = std::fs::symlink_metadata(&path).expect("the entry stats");
            if meta.is_dir() {
                stack.push(path);
            } else if meta.is_file() {
                let bytes = std::fs::read(&path).unwrap_or_default();
                out.push((path.display().to_string(), meta.len(), bytes));
            }
        }
    }
    out.sort();
    out
}

/// A route between a cold `check` and a warm one leaves the warm report
/// equal to the report of `check --no-cache`, and it writes no file (#2225).
/// A route at front-matter depth holds rows with no digest, and a cache it
/// wrote, or a cache entry keyed on its rows, would serve a warm run a
/// verdict about bytes that nobody read.
#[test]
fn a_route_between_two_checks_leaves_the_cache_and_the_tree_as_they_were() {
    let root = depth_root("route-depth-cache", false);
    let without = root.run(&["check", "--no-cache"]);
    let cold = root.run(&["check"]);
    let before = tree_listing(&root.at);
    for &(task, _) in DEPTH_TASKS {
        let ran = root.run(&["route", task]);
        assert_eq!(ran.code, Some(0), "{task}: {ran:?}");
    }
    assert!(
        before == tree_listing(&root.at),
        "route wrote, removed or changed a file under the root"
    );
    let warm = root.run(&["check"]);
    assert_eq!(cold.code, without.code, "{cold:?}");
    assert_eq!(warm.code, without.code, "{warm:?}");
    assert_eq!(cold.out, without.out, "the cold report differs");
    assert_eq!(warm.out, without.out, "the warm report differs");
}

/// Four decisions that one task reaches by its terms, the first `summarized`
/// of them with a `summary` line and the rest with none (#2464).
fn summary_root(label: &str, summarized: usize) -> Root {
    Root::shaped(label, |at| {
        let decisions = at.join("docs/decisions");
        let titles = [
            "The zebrafish tank holds fresh water",
            "The zebrafish tank keeps one heater",
            "The zebrafish tank feeds twice a day",
            "The zebrafish tank drains on a Sunday",
        ];
        for (place, title) in titles.iter().enumerate() {
            let number = place + 2;
            // The third decision writes the line with only white space in
            // it, which carries no summary either.
            let summary = match place < summarized {
                true => {
                    format!("summary: One decision about the zebrafish tank, number {number}.\n")
                }
                false if place == 2 => "summary: \"   \"\n".to_string(),
                false => String::new(),
            };
            let slug = title.to_lowercase().replace(' ', "-");
            std::fs::write(
                decisions.join(format!("{number:04}-{slug}.md")),
                format!(
                    "---\nid: HW-DR-{number:04}\ntitle: {title}\nstatus: current\nstatus_since: \
                     2026-08-01\nlast_verified: 2026-08-01\n{summary}provenance:\n  warrant: \
                     asserted\n  agency: human\n  evidence_basis: unevidenced\n---\n\n# {title}\n\n\
                     ## Context\n\nA fixture.\n\n## Decision\n\nIt decides one thing.\n\n## \
                     Consequences\n\nThe route ranks it.\n"
                ),
            )
            .expect("the decision writes");
        }
    })
}

/// The task the summary fixture routes, which reaches its four decisions by
/// the term they share and no other document.
const ZEBRAFISH: &str = "why the zebrafish tank";

/// The count of the `summaries` member, read through the JSON reader.
fn summaries(json: &str, member: &str) -> Option<String> {
    headwater_yaml::json::field(json, &["summaries".to_string(), member.to_string()])
}

const UNSUMMARIZED: &str =
    "3 of 4 ranked documents carry no summary, so the route read only their paths and facet values";

/// `text` with every run of white space as one space, so a line the report
/// folded at its width reads as the one line it is.
fn unfolded(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// A route over documents most of which carry no summary says so, with the
/// count, in the text, in the `summaries` member and in the `text` member that
/// the intent hook forwards. The same corpus with every summary present
/// prints no such line (#2464, `docs/interfaces/headwater-route.md`).
#[test]
fn a_route_over_documents_that_mostly_carry_no_summary_says_so_with_the_count() {
    let root = summary_root("route-summaries-thin", 1);
    let text = root.run(&["route", ZEBRAFISH]);
    assert_eq!(text.code, Some(0), "{text:?}");
    assert!(unfolded(&text.out).contains(UNSUMMARIZED), "{}", text.out);
    let json = root.run(&["route", ZEBRAFISH, "--json"]);
    assert_eq!(json.code, Some(0), "{json:?}");
    assert_eq!(
        summaries(&json.out, "ranked").as_deref(),
        Some("4"),
        "{}",
        json.out
    );
    assert_eq!(
        summaries(&json.out, "without").as_deref(),
        Some("3"),
        "{}",
        json.out
    );
    // The count reads every ranked document, and not only the ones the
    // budget offers: at a budget of two, the one with a summary is offered
    // first and the count stands.
    let cut = root.run(&["route", ZEBRAFISH, "--budget", "2", "--json"]);
    assert_eq!(cut.code, Some(0), "{cut:?}");
    assert_eq!(
        summaries(&cut.out, "ranked").as_deref(),
        Some("4"),
        "{}",
        cut.out
    );
    assert_eq!(
        summaries(&cut.out, "without").as_deref(),
        Some("3"),
        "{}",
        cut.out
    );
    let forwarded = headwater_yaml::json::field(&json.out, &["text".to_string()])
        .expect("the text member is there");
    assert!(unfolded(&forwarded).contains(UNSUMMARIZED), "{forwarded}");

    let full = summary_root("route-summaries-full", 4);
    let text = full.run(&["route", ZEBRAFISH]);
    assert_eq!(text.code, Some(0), "{text:?}");
    assert!(!text.out.contains("carry no summary"), "{}", text.out);
    let full_json = full.run(&["route", ZEBRAFISH, "--json"]);
    assert_eq!(
        summaries(&full_json.out, "ranked").as_deref(),
        Some("4"),
        "{}",
        full_json.out
    );
    assert_eq!(
        summaries(&full_json.out, "without").as_deref(),
        Some("0"),
        "{}",
        full_json.out
    );
    // The count changes no pointer: both corpora offer the same four paths.
    let paths = |json: &str| -> Vec<Option<String>> {
        (0..5)
            .map(|place| {
                headwater_yaml::json::field(
                    json,
                    &[
                        "pointers".to_string(),
                        place.to_string(),
                        "path".to_string(),
                    ],
                )
            })
            .collect()
    };
    assert_eq!(paths(&json.out), paths(&full_json.out));
    assert!(
        paths(&json.out)[3].is_some() && paths(&json.out)[4].is_none(),
        "{}",
        json.out
    );
}

/// The shipped intent hook forwards the line to the agent, because it copies
/// the `text` member of `route --json` byte for byte (#2464). The hook is run
/// from its own directory, as the harness runs an installed copy.
#[cfg(unix)]
#[test]
fn the_intent_hook_forwards_the_line_that_most_ranked_documents_carry_no_summary() {
    use std::io::Write;
    use std::process::{Command, Stdio};
    let root = summary_root("route-summaries-hook", 1);
    let hook = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("harness/hooks/intent.sh");
    let binary = std::path::Path::new(env!("CARGO_BIN_EXE_headwater"))
        .parent()
        .expect("the binary has a directory")
        .display()
        .to_string();
    let parent = root.at.parent().expect("a scratch root has a parent");
    let quoted = |text: &str| format!("\"{}\"", text.replace('\\', "\\\\").replace('"', "\\\""));
    let payload = format!(
        "{{\"session_id\":\"s1\",\"hook_event_name\":\"UserPromptSubmit\",\"cwd\":{},\"prompt\":{}}}",
        quoted(&root.at.display().to_string()),
        quoted(ZEBRAFISH)
    );
    let mut child = Command::new("sh")
        .arg(&hook)
        .current_dir(&root.at)
        .env_clear()
        .env("PATH", format!("{binary}:/usr/bin:/bin"))
        .env("HOME", &root.at)
        .env("CLAUDE_PROJECT_DIR", &root.at)
        .env("GIT_CEILING_DIRECTORIES", parent)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("the hook runs");
    child
        .stdin
        .take()
        .expect("a stdin")
        .write_all(payload.as_bytes())
        .expect("the payload writes");
    let output = child.wait_with_output().expect("the hook ends");
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert!(unfolded(&stdout).contains(UNSUMMARIZED), "{stdout}");
}

/// The corpus of an adopter who took `headwater/standard` with no bundle
/// (#2984): the specifications of `pages` and no other document, under
/// `overlay`. `pages` gives the slug, the title and the summary of each.
fn standard_root(label: &str, overlay: &str, pages: &[(&str, &str, &str)]) -> Root {
    Root::shaped(label, |at| {
        let declaration = at.join(".headwater/taxonomy.yml");
        let text = std::fs::read_to_string(&declaration).expect("the declaration reads");
        let bare: String = text
            .lines()
            .map(|line| match line {
                "corpus:" => "corpus:\n  namespace: HW\n".to_string(),
                _ if line.trim_start().starts_with("bundles: [") => "  bundles: []\n".to_string(),
                _ => format!("{line}\n"),
            })
            .collect();
        assert_ne!(bare, text, "the copied declaration selected a bundle");
        std::fs::write(&declaration, bare).expect("the declaration writes");
        std::fs::write(at.join(".headwater/overlay.yml"), overlay).expect("the overlay writes");
        // The one document of the stub, so that the corpus is `pages` alone.
        std::fs::remove_file(at.join("docs/decisions/0001-the-warrant-a-person-set.md"))
            .expect("the decision of the stub removes");
        let shelf = at.join("docs/specifications");
        std::fs::create_dir_all(&shelf).expect("the shelf is made");
        for (slug, title, summary) in pages {
            std::fs::write(
                shelf.join(format!("{slug}.md")),
                format!(
                    "---\nstatus: current\nstatus_since: 2026-12-01\nlast_verified: \
                     2026-12-01\nsummary: {summary}\n---\n\n# {title}\n\n## Scope\n\nA \
                     fixture.\n\n## Behavior\n\nIt does one thing.\n"
                ),
            )
            .expect("the specification writes");
        }
    })
}

const API: (&str, &str, &str) = ("api", "Api", "The API puts requests on a queue.");
const WEB: (&str, &str, &str) = ("web", "Web", "The web front end shows each account page.");

/// An overlay that changes nothing, so the regime of the package stands.
const AS_SHIPPED: &str = "add: {}\n";

/// The task of #2984. It shares `on` with the summary of [`API`], `where` and
/// `are` with neither, and no word about its subject with either.
const INVOICES: &str = "change where invoices are stored on disk";

/// `path: terms` for each pointer that a route offers, in order.
fn offered(root: &Root, task: &str) -> (Vec<String>, String) {
    let ran = root.run(&["route", task, "--json"]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    let read = |path: &[&str]| {
        let path: Vec<String> = path.iter().map(|step| step.to_string()).collect();
        headwater_yaml::json::field(&ran.out, &path)
    };
    let mut pointers = Vec::new();
    for place in 0.. {
        let place = place.to_string();
        let Some(path) = read(&["pointers", &place, "path"]) else {
            break;
        };
        let mut terms = Vec::new();
        for term in 0.. {
            let term = term.to_string();
            match read(&["pointers", &place, "evidence", "terms", &term]) {
                Some(term) => terms.push(term),
                None => break,
            }
        }
        pointers.push(format!("{path}: {}", terms.join(" ")));
    }
    (pointers, ran.out)
}

/// The members of one array of strings at the top of the JSON document.
fn listed(json: &str, member: &str) -> Vec<String> {
    (0..)
        .map_while(|place: usize| {
            headwater_yaml::json::field(json, &[member.to_string(), place.to_string()])
        })
        .collect()
}

/// The decisive case of #2984. In a corpus of two, one document that holds
/// `on` is half the corpus, so the count alone calls `on` distinctive.
#[test]
fn a_function_word_alone_offers_no_document_in_a_corpus_of_two() {
    let root = standard_root("route-function-two", AS_SHIPPED, &[API, WEB]);
    let (pointers, json) = offered(&root, INVOICES);
    assert_eq!(pointers, Vec::<String>::new(), "{json}");
    assert!(json.contains("\"no_document_reached\""), "{json}");
    // A word that the route did not use is not reported as distinctive, and
    // `terms` still holds every word of the task.
    assert_eq!(
        listed(&json, "distinctive"),
        ["change", "invoices", "stored", "disk"],
        "{json}"
    );
    assert_eq!(
        listed(&json, "terms"),
        ["change", "where", "invoices", "are", "stored", "on", "disk"],
        "{json}"
    );
}

/// A corpus of one has nothing to compare against, so there every term
/// separates by count. A function word still offers nothing.
#[test]
fn a_function_word_alone_offers_no_document_in_a_corpus_of_one() {
    let root = standard_root("route-function-one", AS_SHIPPED, &[API]);
    let (pointers, json) = offered(&root, INVOICES);
    assert_eq!(pointers, Vec::<String>::new(), "{json}");
    assert!(json.contains("\"no_document_reached\""), "{json}");
    let (pointers, json) = offered(&root, "change the queue");
    assert_eq!(pointers, ["docs/specifications/api.md: queue"], "{json}");
}

/// A short domain term has the same count as `on` here, and it reaches its
/// document. So length and count are not what the gate reads.
#[test]
fn a_short_domain_term_that_one_document_holds_still_reaches_it() {
    let root = standard_root("route-function-short", AS_SHIPPED, &[API, WEB]);
    let (pointers, json) = offered(&root, "what does the api do");
    assert_eq!(pointers, ["docs/specifications/api.md: api"], "{json}");
}

/// A function word beside a content word changes neither the pointer nor its
/// place, and the evidence names the content word alone.
#[test]
fn a_function_word_beside_a_content_word_is_not_named_as_evidence() {
    let root = standard_root("route-function-beside", AS_SHIPPED, &[API, WEB]);
    let (pointers, json) = offered(&root, "change what is on the queue");
    assert_eq!(pointers, ["docs/specifications/api.md: queue"], "{json}");
}

/// The word still scores. `ledger` offers the first two documents and weighs
/// the same in each, so `on` is the whole difference between their scores, and
/// the document that holds it goes first. The path breaks a tie the other way.
#[test]
fn a_function_word_keeps_its_weight_in_the_order_of_what_is_offered() {
    let root = standard_root(
        "route-function-weight",
        AS_SHIPPED,
        &[
            ("alpha", "Alpha", "The ledger closes each night."),
            ("beta", "Beta", "The ledger waits on staff."),
            ("gamma", "Gamma", "The printer jams."),
            ("delta", "Delta", "The heater fails."),
        ],
    );
    let (pointers, json) = offered(&root, "change what the ledger does on a day");
    assert_eq!(
        pointers,
        [
            "docs/specifications/beta.md: ledger",
            "docs/specifications/alpha.md: ledger"
        ],
        "{json}"
    );
}

/// The table is English, so only a kind under an English tag reads it. Under
/// another tag, or under no regime, the count alone decides, as before #2984.
#[test]
fn a_document_under_no_english_regime_routes_by_the_count_alone() {
    for (label, overlay) in [
        (
            "route-function-fr",
            "override:\n  regimes.language.default.tag: fr\n",
        ),
        (
            "route-function-none",
            "remove: [kinds.governed_document.language]\n",
        ),
    ] {
        let root = standard_root(label, overlay, &[API, WEB]);
        let (pointers, json) = offered(&root, INVOICES);
        assert_eq!(
            pointers,
            ["docs/specifications/api.md: on"],
            "{label}: {json}"
        );
        assert!(
            listed(&json, "distinctive").contains(&"on".to_string()),
            "{label}: {json}"
        );
    }
}

/// Every English tag reads the table, in any case and with any region.
#[test]
fn every_english_tag_holds_the_function_words_back() {
    for (label, tag) in [
        ("route-function-gb", "en-GB"),
        ("route-function-en", "en"),
        ("route-function-case", "EN-au"),
    ] {
        let overlay = format!("override:\n  regimes.language.default.tag: {tag}\n");
        let root = standard_root(label, &overlay, &[API, WEB]);
        let (pointers, json) = offered(&root, INVOICES);
        assert_eq!(pointers, Vec::<String>::new(), "{tag}: {json}");
    }
}

/// A corpus can hold documents under two languages. The word is held back for
/// the English one alone, and the report calls it distinctive because it can
/// still offer the other.
#[test]
fn a_function_word_is_held_back_for_the_english_documents_of_a_mixed_corpus() {
    let root = standard_root(
        "route-function-mixed",
        "add:\n  regimes.language.french: {tag: fr}\n  kinds.decision.language: french\n",
        &[API, WEB, ("log", "Log", "The log rotates at night.")],
    );
    std::fs::write(
        root.at.join("docs/decisions/0001-la-file.md"),
        "---\nid: HW-DR-0001\nstatus: current\nstatus_since: 2026-12-01\nlast_verified: \
         2026-12-01\nsummary: On garde la file.\n---\n\n# La file\n\n## Context\n\nUne \
         file.\n\n## Decision\n\nUne file.\n\n## Consequences\n\nUne file.\n",
    )
    .expect("the decision writes");
    let (pointers, json) = offered(&root, "why change where invoices are stored on disk");
    assert_eq!(pointers, ["docs/decisions/0001-la-file.md: on"], "{json}");
    assert!(
        listed(&json, "distinctive").contains(&"on".to_string()),
        "{json}"
    );
}

/// The count still decides for a content word. Two documents of three hold
/// `ledger`, so it separates neither of them and offers neither.
#[test]
fn a_content_word_that_most_documents_hold_offers_none_of_them() {
    let root = standard_root(
        "route-function-most",
        AS_SHIPPED,
        &[
            ("alpha", "Alpha", "The ledger closes each night."),
            ("beta", "Beta", "The ledger waits for staff."),
            ("gamma", "Gamma", "The printer jams."),
        ],
    );
    let (pointers, json) = offered(&root, "change the ledger");
    assert_eq!(pointers, Vec::<String>::new(), "{json}");
    assert!(json.contains("\"no_document_reached\""), "{json}");
}

/// The weight of a term multiplies what its surfaces give. `heater` is in one
/// document of eight and weighs 7, and `ledger` is in four and weighs 4. So
/// the one summary that holds `heater` (3 * 7) goes before the document that
/// holds `ledger` in its summary and in its path (4 * 4). The surfaces alone
/// put them the other way.
#[test]
fn a_rare_term_orders_its_document_before_a_common_term_on_more_surfaces() {
    let root = standard_root(
        "route-function-product",
        AS_SHIPPED,
        &[
            ("ledger", "Ledger", "The ledger closes each night."),
            ("m1", "M1", "The ledger waits for staff."),
            ("m2", "M2", "The ledger prints in black."),
            ("m3", "M3", "The ledger opens at noon."),
            ("zinc", "Zinc", "The heater warms the shed."),
            ("n1", "N1", "The printer jams."),
            ("n2", "N2", "The door squeaks."),
            ("n3", "N3", "The lamp flickers."),
        ],
    );
    let (pointers, json) = offered(&root, "change the ledger heater");
    assert_eq!(
        pointers[..2],
        [
            "docs/specifications/zinc.md: heater",
            "docs/specifications/ledger.md: ledger"
        ],
        "{json}"
    );
}

/// One document under another language puts a function word in `distinctive`,
/// also where that document does not hold the word and the route offers
/// nothing. A content word that no document holds is listed on the same terms.
#[test]
fn a_mixed_corpus_lists_a_function_word_as_distinctive_that_offers_nothing() {
    let root = standard_root(
        "route-function-listed",
        "add:\n  regimes.language.french: {tag: fr}\n  kinds.decision.language: french\n",
        &[API, WEB],
    );
    std::fs::write(
        root.at.join("docs/decisions/0001-la-file.md"),
        "---\nid: HW-DR-0001\nstatus: current\nstatus_since: 2026-12-01\nlast_verified: \
         2026-12-01\nsummary: Une file garde les appels.\n---\n\n# La file\n\n## Context\n\nUne \
         file.\n\n## Decision\n\nUne file.\n\n## Consequences\n\nUne file.\n",
    )
    .expect("the decision writes");
    let (pointers, json) = offered(&root, "why change where invoices are stored on disk");
    assert_eq!(pointers, Vec::<String>::new(), "{json}");
    assert!(json.contains("\"no_document_reached\""), "{json}");
    let distinctive = listed(&json, "distinctive");
    for word in ["where", "on", "invoices"] {
        assert!(distinctive.contains(&word.to_string()), "{word}: {json}");
    }
}

/// The purpose gate comes first. A function word that matches no purpose gets
/// the silence of that gate, and not the one of the document gate.
#[test]
fn a_function_word_that_matches_no_purpose_gets_the_silence_of_the_purpose_gate() {
    let root = standard_root("route-function-purpose", AS_SHIPPED, &[API, WEB]);
    let (pointers, json) = offered(&root, "each");
    assert_eq!(pointers, Vec::<String>::new(), "{json}");
    assert!(json.contains("\"no_purpose_matched\""), "{json}");
}
