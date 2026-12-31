// SPDX-License-Identifier: Apache-2.0
//! A `governs` pattern can open with `{root}`, and it is read from the corpus
//! root (#2463, HW-DR-0074, HW-DR-0146).
//!
//! # The defect this file exists for
//!
//! An organization shares one taxonomy across several repositories, and each
//! repository keeps its corpus in a different folder. A shelf path reads
//! `{root}` from the corpus root since HW-DR-0146, but a `governs` target did
//! not: on engine 0.12.0 `{root}/specifications/**` was read as a literal
//! folder named `{root}`, matched nothing, and failed a strict run under
//! `relation.target.unresolved`. A document shared across those repositories
//! had to name each repository's own path.
//!
//! # How each case is built
//!
//! Each case starts from the stub root of `common`, swaps its one corpus root
//! for the case's own, adds a decision shelf over the `decisions` folder of
//! the first root, and writes one decision whose `governs` list is the case's
//! own. The governed file is `specifications/schema.json` under the first
//! root, a file that is not Markdown, so no document's own path stands in for
//! the target.

use crate::common;
use common::{Ran, Root};
use std::path::Path;

/// The declaration's one root, as this repository writes it.
const ONE_ROOT: &str = "  root: docs\n";

/// The decision's identifier.
const ID: &str = "HW-DR-0002";

/// The decision's file name under `{root}/decisions/`.
const FILE: &str = "0002-the-decision-that-governs-the-specifications.md";

/// The decision shelf at `path`, under the first corpus root. It is written
/// repository-relative, so that a case with several roots declares it too.
fn shelf(path: &str) -> String {
    format!(
        "
  shelves.planner_decisions:
    path: \"{path}\"
    homogeneous: true
    kind: decision
    layout: \"{{seq:04d}}-{{slug}}.md\"
    title: Decision records under the corpus root
"
    )
}

/// The projection the case adds beside this repository's `.claude/rules/`: a
/// second agent rules output, which writes `applyTo` for GitHub Copilot.
const PROJECTION: &str = "    - kind: agent_rules
      output: \".github/instructions/{name}.instructions.md\"
      budget: {per_file: 2048, aggregate: 163840}
";

/// The decision, with one `governs` edge for each of `targets`.
fn decision(targets: &[&str]) -> String {
    let edges: String = targets
        .iter()
        .map(|target| format!("    - to: \"{target}\"\n"))
        .collect();
    format!(
        "---\nid: {ID}\ntitle: The decision that governs the specifications\nstatus: current\n\
         status_since: 2026-08-01\nlast_verified: 2026-08-01\nsummary: One decision that \
         governs the specifications under the corpus root.\nprovenance:\n  warrant: asserted\n  \
         agency: human\n  evidence_basis: unevidenced\nrelations:\n  governs:\n{edges}---\n\n# \
         The decision that governs the specifications\n\n## Context\n\nA fixture.\n\n## \
         Decision\n\nIt governs the specifications.\n\n## Consequences\n\nThe check reads it.\n"
    )
}

/// The stub root, with the corpus block `corpus`, the decision over `targets`
/// at `{first root}/decisions/`, and `specifications/schema.json` under the
/// first root.
fn root(label: &str, corpus: &'static str, targets: &'static [&'static str]) -> Root {
    Root::shaped(label, move |at| {
        let declaration = at.join(".headwater/taxonomy.yml");
        let text = std::fs::read_to_string(&declaration).expect("the declaration reads");
        assert_eq!(
            text.matches(ONE_ROOT).count(),
            1,
            "this repository declares one root"
        );
        std::fs::write(&declaration, text.replacen(ONE_ROOT, corpus, 1))
            .expect("the declaration writes");
        let first = first_root(corpus);
        let prefix = if first == "." {
            String::new()
        } else {
            format!("{first}/")
        };
        let overlay = at.join(".headwater/overlay.yml");
        let text = std::fs::read_to_string(&overlay).expect("the overlay reads");
        assert!(text.contains("\nadd:\n"), "the overlay has an `add` block");
        // The overlay may name `projections:` again under `remove_from`
        // (HW-DR-0154), so the case reads only the first key, and that key
        // must be the one under `add_to`.
        let add_to = "\nadd_to:\n\n  projections:\n";
        assert_eq!(
            text.matches(add_to).count(),
            1,
            "the overlay adds projections in one block"
        );
        assert_eq!(
            text.find("\n  projections:\n"),
            text.find(add_to).map(|at| at + "\nadd_to:\n".len()),
            "the first `projections:` key of the overlay is the one under `add_to`"
        );
        let text = text
            .replacen(
                "\nadd:\n",
                &format!("\nadd:\n{}", shelf(&format!("{prefix}decisions/**"))),
                1,
            )
            .replacen(
                "\n  projections:\n",
                &format!("\n  projections:\n{PROJECTION}"),
                1,
            );
        std::fs::write(&overlay, text).expect("the overlay writes");

        let path = format!("{prefix}decisions/{FILE}");
        write(at, &path, &decision(targets));
        // The claim file, so that `identifier.claim.missing`, an error, does
        // not stand in for the finding a case reads.
        write(
            at,
            &format!(".headwater/ids/decision_id/{ID}"),
            &format!("{path}\n"),
        );
        write(
            at,
            &format!("{prefix}specifications/schema.json"),
            "{\"type\": \"object\"}\n",
        );
    })
}

/// The first root a corpus block names, from each form.
fn first_root(corpus: &str) -> String {
    corpus
        .lines()
        .find_map(|line| {
            let line = line.trim();
            line.strip_prefix("root: ")
                .or_else(|| line.strip_prefix("- "))
                .or_else(|| line.strip_prefix("planner: "))
                .map(|root| root.trim_matches('"').to_string())
        })
        .expect("the corpus block names a root")
}

fn write(at: &Path, path: &str, text: &str) {
    let to = at.join(path);
    std::fs::create_dir_all(to.parent().expect("it has a parent")).expect("the directory is made");
    std::fs::write(to, text).expect("the file writes");
}

/// A scalar of a JSON finding, as text.
fn text(map: &headwater_yaml::Mapping, key: &str) -> String {
    let value = &map
        .get(key)
        .unwrap_or_else(|| panic!("the finding has `{key}`: {map:?}"))
        .value;
    let scalar = value
        .as_scalar()
        .unwrap_or_else(|| panic!("`{key}` is a scalar: {value:?}"));
    headwater_yaml::core_schema::as_str(scalar).to_string()
}

/// The message of every `relation.target.unresolved` finding of `check`.
fn unresolved(root: &Root) -> Vec<String> {
    found(root, "relation.target.unresolved")
}

/// The message of every finding of `rule` that `check` gives.
fn found(root: &Root, rule: &str) -> Vec<String> {
    let ran = root.run(&["check", "--format", "json"]);
    assert!(
        matches!(ran.code, Some(0 | 1)),
        "check reports rather than refuses: {ran:?}"
    );
    let report = headwater_yaml::load(&ran.out)
        .unwrap_or_else(|errors| panic!("stdout is one JSON document: {errors:?}\n{ran:?}"))
        .value;
    report
        .as_map()
        .and_then(|map| map.get("findings"))
        .and_then(|findings| findings.value.as_seq())
        .expect("the report has a list of findings")
        .iter()
        .filter_map(|finding| finding.value.as_map())
        .filter(|finding| text(finding, "rule") == rule)
        .map(|finding| text(finding, "message"))
        .collect()
}

fn strict(root: &Root) -> Ran {
    root.run(&["check", "--strict", "--no-cache"])
}

/// The decisive case. Under the corpus root `docs/planner`, the edge onto
/// `{root}/specifications/**` binds to `docs/planner/specifications/**`. A
/// strict run exits 0, and both agent rules outputs carry the filled path.
#[test]
fn a_governs_pattern_that_opens_with_root_binds_under_a_corpus_root_below_docs() {
    let root = root(
        "planner",
        "  root: docs/planner\n",
        &["{root}/specifications/**"],
    );
    assert_eq!(unresolved(&root), Vec::<String>::new());
    let ran = strict(&root);
    assert_eq!(ran.code, Some(0), "{}{}", ran.out, ran.err);

    let generated = root.run(&["generate"]);
    assert_eq!(generated.code, Some(0), "{generated:?}");
    let stem = FILE.trim_end_matches(".md");
    let copilot = std::fs::read_to_string(
        root.at
            .join(format!(".github/instructions/{stem}.instructions.md")),
    )
    .expect("the Copilot rule file is written");
    assert!(
        copilot.contains("applyTo: \"docs/planner/specifications/**\"\n"),
        "{copilot}"
    );
    let claude = std::fs::read_to_string(root.at.join(format!(".claude/rules/{stem}.md")))
        .expect("the Claude rule file is written");
    assert!(
        claude.contains("  - 'docs/planner/specifications/**'\n") && !claude.contains("{root}"),
        "{claude}"
    );
}

/// `explain` on the decision prints the filled edge, and `route` over the
/// governed file names the decision by that edge. `explain` on the governed
/// file renders it as a corpus entry, because it lies under the corpus root,
/// and that rendering names no governing document for any `governs` pattern
/// (`docs/interfaces/headwater-explain.md`), so this case does not read it.
#[test]
fn explain_and_route_read_the_filled_path() {
    let root = root(
        "explain",
        "  root: docs/planner\n",
        &["{root}/specifications/**"],
    );
    let decision = root.run(&["explain", ID]);
    assert_eq!(decision.code, Some(0), "{decision:?}");
    assert!(
        decision.out.contains("docs/planner/specifications/**"),
        "{}",
        decision.out
    );
    let file = "docs/planner/specifications/schema.json";
    let routed = root.run(&["route", "edit", file]);
    assert_eq!(routed.code, Some(0), "{routed:?}");
    assert!(
        routed.out.contains(&format!("decisions/{FILE}"))
            && routed.out.contains(&format!("governs {file}\n")),
        "{}",
        routed.out
    );
}

/// `{root}` anywhere but the whole first segment is refused, with a message
/// that names the rule rather than "no entry in the source tree matches".
#[test]
fn a_misplaced_root_is_refused_with_the_rule_named() {
    let root = root(
        "misplaced",
        "  root: docs/planner\n",
        &["specifications/{root}/**"],
    );
    let found = unresolved(&root);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(
        found[0].contains("`{root}`") && found[0].contains("whole first segment"),
        "{found:?}"
    );
    assert_eq!(strict(&root).code, Some(1));
}

/// Under several corpus roots, `{root}` would stand for several paths, so it
/// is refused with each root named.
#[test]
fn several_roots_are_refused_with_the_roots_named() {
    let root = root(
        "several",
        "  roots:\n    - docs/planner\n    - svc/docs\n",
        &["{root}/specifications/**"],
    );
    let found = unresolved(&root);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(
        found[0].contains("`docs/planner`") && found[0].contains("`svc/docs`"),
        "{found:?}"
    );
}

/// A repository-relative pattern with no `{root}` keeps its meaning.
#[test]
fn a_repository_relative_pattern_keeps_its_meaning() {
    let root = root(
        "relative",
        "  root: docs/planner\n",
        &["docs/planner/specifications/**"],
    );
    assert_eq!(unresolved(&root), Vec::<String>::new());
    let decision = root.run(&["explain", ID]);
    assert!(
        decision.out.contains("docs/planner/specifications/**"),
        "{}",
        decision.out
    );
}

/// The filled path is the identity of the edge, so a `{root}` target and the
/// repository-relative path it fills to are one target written twice, and
/// the second entry is reported rather than dropped in silence.
#[test]
fn a_root_target_and_the_path_it_fills_to_are_one_edge() {
    let root = root(
        "identity",
        "  root: docs/planner\n",
        &["{root}/specifications/**", "docs/planner/specifications/**"],
    );
    let ran = root.run(&["check", "--format", "json"]);
    assert!(
        ran.out.contains("relation.declaration.unusable")
            && ran.out.contains("docs/planner/specifications/**"),
        "{}",
        ran.out
    );
    assert_eq!(unresolved(&root), Vec::<String>::new());
}

/// Replace `from` with `to` in the file at `path` under the root, once.
fn rewrite(root: &Root, path: &str, from: &str, to: &str) {
    let at = root.at.join(path);
    let text = std::fs::read_to_string(&at).expect("the file reads");
    assert!(text.contains(from), "`{path}` holds `{from}`");
    std::fs::write(&at, text.replace(from, to)).expect("the file writes");
}

/// The findings of a cached run and of an uncached run, which must be one.
fn cached_and_uncached(root: &Root) -> (String, String) {
    let cached = root.run(&["check", "--format", "json"]);
    let uncached = root.run(&["check", "--format", "json", "--no-cache"]);
    (cached.out, uncached.out)
}

/// A warm cache does not outlive a change of the corpus root. The cache is
/// written while the edge binds under `docs/planner`. The root then moves to
/// `docs/other` with its files, and the cached run binds the edge to the new
/// path, as an uncached run does. Then the roots become two, and the same
/// holds for the refusal, whose message names the roots.
#[test]
fn a_warm_cache_follows_a_change_of_the_corpus_root() {
    let root = root(
        "warm",
        "  root: docs/planner\n",
        &["{root}/specifications/**"],
    );
    let (cached, uncached) = cached_and_uncached(&root);
    assert_eq!(cached, uncached);
    assert_eq!(unresolved(&root), Vec::<String>::new());

    std::fs::rename(root.at.join("docs/planner"), root.at.join("docs/other"))
        .expect("the root moves");
    rewrite(
        &root,
        ".headwater/taxonomy.yml",
        "  root: docs/planner\n",
        "  root: docs/other\n",
    );
    rewrite(
        &root,
        ".headwater/overlay.yml",
        "docs/planner/decisions/**",
        "docs/other/decisions/**",
    );
    rewrite(
        &root,
        &format!(".headwater/ids/decision_id/{ID}"),
        "docs/planner/",
        "docs/other/",
    );
    let resolved = root.run(&["taxonomy", "resolve"]);
    assert_eq!(resolved.code, Some(0), "{resolved:?}");
    let (cached, uncached) = cached_and_uncached(&root);
    assert_eq!(cached, uncached);
    assert_eq!(unresolved(&root), Vec::<String>::new());
    let decision = root.run(&["explain", ID]);
    assert!(
        decision.out.contains("docs/other/specifications/**"),
        "{}",
        decision.out
    );

    std::fs::create_dir_all(root.at.join("svc/docs")).expect("the second root is made");
    rewrite(
        &root,
        ".headwater/taxonomy.yml",
        "  root: docs/other\n",
        "  roots:\n    - docs/other\n    - svc/docs\n",
    );
    let resolved = root.run(&["taxonomy", "resolve"]);
    assert_eq!(resolved.code, Some(0), "{resolved:?}");
    let (cached, uncached) = cached_and_uncached(&root);
    assert_eq!(cached, uncached);
    let found = unresolved(&root);
    assert!(
        found.len() == 1 && found[0].contains("`svc/docs`"),
        "{found:?}"
    );

    std::fs::create_dir_all(root.at.join("svc/more")).expect("the third root is made");
    rewrite(
        &root,
        ".headwater/taxonomy.yml",
        "    - svc/docs\n",
        "    - svc/more\n",
    );
    let resolved = root.run(&["taxonomy", "resolve"]);
    assert_eq!(resolved.code, Some(0), "{resolved:?}");
    let (cached, uncached) = cached_and_uncached(&root);
    assert_eq!(cached, uncached);
    let found = unresolved(&root);
    assert!(
        found.len() == 1 && found[0].contains("`svc/more`"),
        "{found:?}"
    );
}

/// Two roots with identifiers, the governed file under the first.
const NAMED: &str = "  roots:\n    planner: docs/planner\n    svc: svc/docs\n";

/// `{root:<id>}` in a `governs` target binds as the literal path does, so the
/// two spellings are one edge written twice, and the file routes to the
/// decision (#2842, HW-DR-0207). The lock records no root for it, because the
/// target is read at every check, so a renamed identifier is an unresolved
/// target and no stale lock.
#[test]
fn a_target_that_names_a_root_binds_to_the_path_of_that_root() {
    let root = root(
        "named",
        NAMED,
        &[
            "{root:planner}/specifications/**",
            "docs/planner/specifications/**",
        ],
    );
    assert_eq!(unresolved(&root), Vec::<String>::new());
    let twice = found(&root, "relation.declaration.unusable");
    assert!(
        twice.len() == 1 && twice[0].contains("docs/planner/specifications/**"),
        "one edge written twice: {twice:?}"
    );
    let routed = root.run(&["route", "edit", "docs/planner/specifications/schema.json"]);
    assert!(
        routed.out.contains(&format!("decisions/{FILE}")),
        "{routed:?}"
    );
    let lock = std::fs::read_to_string(root.at.join(".headwater/taxonomy.lock")).expect("it reads");
    assert!(!lock.contains("\ncorpus_roots:"));

    rewrite(
        &root,
        ".headwater/taxonomy.yml",
        "    planner: docs",
        "    plan: docs",
    );
    let found = unresolved(&root);
    assert!(
        found.len() == 1 && found[0].contains("`plan: docs/planner`, `svc: svc/docs`"),
        "{found:?}"
    );
    let stale = self::found(&root, "taxonomy.lock.stale");
    assert_eq!(stale, Vec::<String>::new());
}

/// A file that a target names with `{root}` or `{root:<id>}` is gone, and
/// `route --path` still names the decision, as it does for the same path
/// written out (#2716). `{root}` under several roots names no one path, so it
/// answers nothing.
#[test]
fn a_file_that_a_root_target_names_is_routed_after_it_is_gone() {
    let file = "docs/planner/specifications/schema.json";
    for (label, corpus, target, named) in [
        (
            "gone-root",
            "  root: docs/planner\n",
            &["{root}/specifications/schema.json"] as &[&str],
            true,
        ),
        (
            "gone-named",
            NAMED,
            &["{root:planner}/specifications/schema.json"],
            true,
        ),
        (
            "gone-several",
            NAMED,
            &["{root}/specifications/schema.json"],
            false,
        ),
    ] {
        let root = root(label, corpus, target);
        std::fs::remove_file(root.at.join(file)).expect("the governed file goes");
        assert_eq!(
            unresolved(&root).len(),
            1,
            "{label}: the edge binds nothing"
        );
        let routed = root.run(&["route", "--path", file]);
        assert_eq!(routed.code, Some(0), "{label}: {routed:?}");
        assert_eq!(
            routed.out.contains(&format!("governs {file}\n")),
            named,
            "{label}: {routed:?}"
        );
        assert_eq!(
            routed.out.contains(&format!("decisions/{FILE}")),
            named,
            "{label}: {routed:?}"
        );
        // The second named root holds no such path, and the target never
        // names it.
        let other = root.run(&["route", "--path", "svc/docs/specifications/schema.json"]);
        assert!(!other.out.contains(FILE), "{label}: {other:?}");
    }
}

/// `{root}` under several named roots stays refused, and the message names the
/// form that says which one.
#[test]
fn a_bare_root_under_named_roots_names_the_form_that_says_which() {
    let root = root("which", NAMED, &["{root}/specifications/**"]);
    let found = unresolved(&root);
    assert!(
        found.len() == 1
            && found[0].contains("`planner: docs/planner`, `svc: svc/docs`")
            && found[0].contains("`{root:<id>}`"),
        "{found:?}"
    );

    // The list in the message is of the roots now, from a warm cache too.
    let _ = cached_and_uncached(&root);
    rewrite(
        &root,
        ".headwater/taxonomy.yml",
        "    planner: docs",
        "    plan: docs",
    );
    let (cached, uncached) = cached_and_uncached(&root);
    assert_eq!(cached, uncached);
    assert!(cached.contains("plan: docs/planner"), "{cached}");
}

/// Two identifiers change places, with literal shelves and literal outputs. No
/// document moves and the lock stays, and a cached run still binds the target
/// under the other root, as an uncached run does.
#[test]
fn a_warm_cache_follows_two_identifiers_that_change_places() {
    let root = root("swap", NAMED, &["{root:planner}/specifications/**"]);
    let (cached, uncached) = cached_and_uncached(&root);
    assert_eq!(cached, uncached);
    assert_eq!(unresolved(&root), Vec::<String>::new());
    let lock = std::fs::read(root.at.join(".headwater/taxonomy.lock")).expect("the lock reads");
    rewrite(
        &root,
        ".headwater/taxonomy.yml",
        "    planner: docs/planner\n    svc: svc/docs\n",
        "    svc: docs/planner\n    planner: svc/docs\n",
    );
    let resolved = root.run(&["taxonomy", "resolve"]);
    assert_eq!(resolved.code, Some(0), "{resolved:?}");
    let after = std::fs::read(root.at.join(".headwater/taxonomy.lock")).expect("the lock reads");
    assert_eq!(lock, after, "the lock is no part of this case");
    let (cached, uncached) = cached_and_uncached(&root);
    assert_eq!(cached, uncached);
    let found = unresolved(&root);
    assert!(
        found.len() == 1 && found[0].contains("svc/docs/specifications/**"),
        "{found:?}"
    );
}
