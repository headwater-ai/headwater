// SPDX-License-Identifier: Apache-2.0
//! The projections for one agent tool, by the two readings of the resolver
//! (#2791, HW-DR-0202): a consumer's, which keeps the entries for the tool its
//! declaration selects, and a publisher's, which keeps them all.
//!
//! `harness_projection.rs` of the CLI crate drives the same claims through the
//! binary. This file holds what a verb does not print: the entries that stay,
//! by position, and the source that wrote each.

use headwater_resolve::tool::{keep, refused, stated, Stated, Tool};
use headwater_resolve::{resolve, resolve_corpus, Consumer, Resolution, Role, Source};
use headwater_yaml::Mapping;

const BASE: &str = include_str!("../fixtures/validate/a-scheme-that-names-nobody/base.yml");

fn entry(output: &str, more: &str) -> String {
    format!(
        "{{kind: agent_rules, output: \"{output}\", budget: {{per_file: 1, aggregate: 2}}{more}}}"
    )
}

/// A package with one entry for each tool and one for every repository, and an
/// adopter's overlay, which adds one more.
fn sources() -> Vec<Source> {
    let entries = [
        entry("claude/{id}.md", ", harness: [claude-code, unselected]"),
        entry("copilot/{id}.md", ", harness: [copilot-cli]"),
        entry("codex/{id}.md", ", harness: [codex]"),
        entry("all/{id}.md", ""),
    ];
    let base = format!("{BASE}projections: [{}]\n", entries.join(", "));
    let adopter = format!(
        "namespace: ACME\nadd_to:\n  projections: [{}]\n",
        entry("own/{id}.md", "")
    );
    vec![
        Source::from_text("base.yml", Role::Taxonomy, &base).expect("the base loads"),
        Source::from_text("overlay.yml", Role::Overlay, &adopter)
            .expect("the overlay loads")
            .adopter(),
    ]
}

fn selecting(harness: Stated) -> Consumer {
    Consumer {
        harness,
        ..crate::selection::consumer(&[], None)
    }
}

fn outputs(resolution: &Resolution) -> Vec<String> {
    resolution
        .taxonomy
        .get("projections")
        .and_then(|node| node.value.as_seq())
        .expect("the taxonomy has projections")
        .iter()
        .filter_map(|item| item.value.as_map()?.get("output")?.value.as_scalar())
        .map(|scalar| scalar.text.clone())
        .collect()
}

fn map(text: &str) -> Mapping {
    let loaded = headwater_yaml::load(text).expect("the text loads").value;
    loaded.as_map().expect("the text is a mapping").clone()
}

#[test]
fn a_consumer_keeps_its_own_entries_and_the_author_of_each_and_a_publisher_keeps_all() {
    let path = ["projections".to_string()];
    for (tool, kept, left_out, recorded) in [
        (None, "claude/{id}.md", vec![1, 2], "unselected"),
        (
            Some(Tool::ClaudeCode),
            "claude/{id}.md",
            vec![1, 2],
            "claude-code",
        ),
        (
            Some(Tool::CopilotCli),
            "copilot/{id}.md",
            vec![0, 2],
            "copilot-cli",
        ),
        (Some(Tool::Codex), "codex/{id}.md", vec![0, 1], "codex"),
    ] {
        let resolution = resolve_corpus(&sources(), &selecting(Ok(tool)))
            .unwrap_or_else(|errors| panic!("{tool:?}: {errors:?}"));
        assert_eq!(
            outputs(&resolution),
            [kept, "all/{id}.md", "own/{id}.md"],
            "{tool:?}"
        );
        assert_eq!(resolution.left_out, left_out, "{tool:?}");
        assert_eq!(resolution.harness.as_deref(), Some(recorded));
        assert_eq!(resolution.list_owners(&path), Some(vec![0, 0, 1]));
    }

    let published = resolve(&sources()).expect("the publisher's reading resolves");
    assert_eq!(outputs(&published).len(), 5);
    assert_eq!(published.harness, None);
    assert_eq!(published.left_out, Vec::<usize>::new());
}

/// The positions are of `projections`, so the owners of another list are the
/// replay alone.
#[test]
fn the_owners_of_another_list_pass_over_nothing() {
    let mut sources = sources();
    let base = format!(
        "{BASE}projections: [{}]\nmappings: [{{to: a}}, {{to: b}}]\n",
        entry("codex/{id}.md", ", harness: [codex]")
    );
    sources[0] = Source::from_text("base.yml", Role::Taxonomy, &base).expect("the base loads");
    let resolution = resolve_corpus(&sources, &selecting(Ok(None)))
        .unwrap_or_else(|errors| panic!("{errors:?}"));
    assert_eq!(resolution.left_out, [0]);
    assert_eq!(
        resolution.list_owners(&["mappings".to_string()]),
        Some(vec![0, 0])
    );
}

#[test]
fn a_line_is_a_tool_or_no_line_or_a_reason() {
    for tool in Tool::ALL {
        assert_eq!(
            stated(&map(&format!("harness: {}\n", tool.name()))),
            Ok(Some(tool))
        );
    }
    assert_eq!(stated(&map("other: x\n")), Ok(None));
    for (text, why) in [
        ("harness: cursor\n", "holds `cursor`, and it takes one of"),
        (
            "harness: unselected\n",
            "holds `unselected`, and it takes one of",
        ),
        ("harness: \"\"\n", "holds no value, and it takes one of"),
        // An empty line, and each spelling that YAML reads as null (#2820).
        ("harness:\n", "holds no value, and it takes one of"),
        ("harness: ~\n", "holds no value, and it takes one of"),
        ("harness: null\n", "holds no value, and it takes one of"),
        ("harness: Null\n", "holds no value, and it takes one of"),
        ("harness: NULL\n", "holds no value, and it takes one of"),
        ("harness: \"   \"\n", "holds no value, and it takes one of"),
        // Quoted, it is text that somebody wrote.
        ("harness: \"~\"\n", "holds `~`, and it takes one of"),
        (
            "harness: [codex]\n",
            "holds a sequence, and it takes one of",
        ),
    ] {
        let found = stated(&map(text)).expect_err(text);
        assert!(found.starts_with(why), "{text}: {found}");
    }
}

/// A line that names no tool stops a resolve only where an entry states the
/// member.
#[test]
fn a_line_that_names_no_tool_is_refused_where_an_entry_depends_on_it() {
    let bad: Stated = Err("holds `cursor`".to_string());
    let errors = resolve_corpus(&sources(), &selecting(bad.clone())).expect_err("it is refused");
    assert_eq!(errors[0].source, ".headwater/taxonomy.yml");
    let text = errors[0].to_string();
    assert!(text.contains("`harness` holds `cursor`"), "{text}");

    let plain = map(&format!("projections: [{}]\n", entry("all/{id}.md", "")));
    let kept = keep(plain.clone(), &bad).expect("nothing depends on it");
    assert_eq!((kept.taxonomy, kept.selection), (plain, None));
}

/// A malformed member is refused, and [`keep`] leaves it for the rule to find
/// under every selection.
#[test]
fn a_malformed_member_is_refused_and_is_never_left_out() {
    let agent = |harness: &str| format!("{{kind: agent_rules, harness: {harness}}}");
    for (text, why) in [
        (
            "{kind: shelf_index, harness: [codex]}".to_string(),
            "is a `shelf_index` and states `harness`",
        ),
        (agent("[]"), "states an empty `harness`"),
        (agent("[codex, unselected, codex]"), "names `codex` twice"),
    ] {
        let found = refused(&map(&text)).expect("it is refused");
        assert!(found.starts_with(why), "{text}: {found}");
        let whole = map(&format!("projections: [{text}]\n"));
        let kept = keep(whole.clone(), &Ok(Some(Tool::CopilotCli))).expect("it reads");
        assert_eq!(kept.taxonomy, whole, "{text}");
        assert_eq!(kept.left_out, Vec::<usize>::new(), "{text}");
    }
    assert_eq!(refused(&map(&agent("[codex, unselected]"))), None);
    assert_eq!(refused(&map("{kind: shelf_index}")), None);
}
