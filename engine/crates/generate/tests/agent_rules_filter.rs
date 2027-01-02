// SPDX-License-Identifier: Apache-2.0
//! What a `filter` on an `agent_rules` projection does, and what it leaves
//! alone (#2989, HW-DR-0169).
//!
//! The filter chooses the source documents of that one declaration. It joins
//! no profile, because a `graph_export` reads the filter of its profile, and
//! the unnamed profile is the one every unnamed entry is in: a filter that an
//! adopter writes to cut the rule files would cut the export too. So the
//! first case compares every output that is no rule file, byte for byte.
//!
//! Each case builds its own tree, because the cases differ in the documents.

use headwater_census::census::{self, Census};
use headwater_census::shelves::Taxonomy;
use headwater_census::walk::Corpus;
use headwater_check::Shape;
use headwater_generate::{agent_rules, plan, Identity, Kind, Plan, Projections, Runs};
use headwater_graph::anchors::Resolvers;
use headwater_graph::declarations::Declarations;
use headwater_graph::{Config, Graph};
use headwater_query::Surface;
use headwater_yaml::Mapping;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

const TAXONOMY: &str = "\
purposes:
  rationale: {intent: explain a choice, answers: [why]}
facets:
  status:
    role: state
    required: true
    values:
      - {value: draft, role: initial}
      - {value: current, role: live}
      - {value: superseded, role: terminal-retained}
  status_since: {role: state_entered, required: true}
  summary: {role: scent, required: true}
  area: {type: string}
kinds:
  governed_document:
    abstract: true
    facets: {require: [status, status_since, summary], allow: [area]}
  decision:
    is_a: governed_document
    purpose: rationale
    identifier: {scheme: decision_id}
identifier_schemes:
  decision_id: {pattern: \"DR-{namespace}-{seq:04d}\", namespace: FIX, allocation: minted-once}
relations:
  governs: {family: governance, from: [decision], to: [code_path], cardinality: many}
  cites: {family: evidence, from: [decision], to: [code_path], cardinality: many}
anchors:
  code_path: {resolver: source-tree}
shelves:
  decisions: {path: \"docs/decisions/**\", homogeneous: true, kind: decision}
";

const COPILOT: &str = ".github/instructions/{name}.instructions.md";
const CLAUDE: &str = ".claude/rules/{name}.md";
const CODEX: &str = "{dir}/AGENTS.md";
const CURRENT: &str = "    filter: {include: {status: [current]}}\n";

/// One document: its path below `docs/decisions/`, its state, one more line of
/// front matter, and the patterns it governs. One that opens with `[` is a
/// list as written.
type Source<'a> = (&'a str, &'a str, &'a str, &'a [&'a str]);

/// Two sources that share `src/api/` and one directory that only the
/// superseded one governs.
const TWO: [Source<'static>; 2] = [
    ("0001-keep", "current", "", &["src/api/**"]),
    ("0002-drop", "superseded", "", &["src/api/**", "src/db/**"]),
];

struct Tree(PathBuf);

impl Drop for Tree {
    fn drop(&mut self) {
        assert!(self.0.starts_with(std::env::temp_dir()));
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

impl Tree {
    fn of(sources: &[Source<'_>]) -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let root = std::env::temp_dir().join(format!(
            "headwater-rules-filter-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let write = |path: &str, text: &str| {
            let path = root.join(path);
            std::fs::create_dir_all(path.parent().expect("a parent")).expect("made");
            std::fs::write(path, text).expect("written");
        };
        for path in [
            "src/api/a.rs",
            "src/db/b.rs",
            "src/web/c.rs",
            "src/{x}/d.rs",
        ] {
            write(path, "fn main() {}\n");
        }
        for (at, (name, status, more, patterns)) in sources.iter().enumerate() {
            let governs: String = patterns
                .iter()
                .map(|pattern| match pattern.starts_with('[') {
                    true => format!("    - {pattern}\n"),
                    false => format!("    - \"{pattern}\"\n"),
                })
                .collect();
            let relations = match patterns.is_empty() {
                true => String::new(),
                false => format!("relations:\n  governs:\n{governs}"),
            };
            write(
                &format!("docs/decisions/{name}.md"),
                &format!(
                    "---\nid: DR-FIX-{:04}\nstatus: {status}\nstatus_since: 2026-09-28\nsummary: What {name} rules.\n{more}{relations}---\n\n# Title of {name}\n\nText.\n",
                    at + 1
                ),
            );
        }
        Tree(root)
    }

    fn with<T>(
        &self,
        projections: &str,
        read: impl FnOnce(&Surface<'_>, &Census, &Projections) -> T,
    ) -> T {
        let root = load(projections);
        let corpus = Corpus::new(&self.0, "docs");
        let taxonomy = Taxonomy::read(&root).expect("the taxonomy reads");
        let relations = Declarations::read(&root).expect("the declarations read");
        let shape = Shape::read(&root).expect("the shape reads");
        let census = census::take(&corpus, &taxonomy);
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
        read(&surface, &census, &projections)
    }

    fn plan(&self, projections: &str) -> Plan {
        self.with(projections, |surface, census, projections| {
            let identity = Identity {
                corpus_roots: vec!["docs".to_string()],
                exclusions: Vec::new(),
                sites: Vec::new(),
                package: "headwater/fixture".to_string(),
                version: "1.0.0".to_string(),
                lock: format!("sha256:{}", "0".repeat(64)),
                lock_file: None,
            };
            plan(
                surface,
                census,
                projections,
                &identity,
                &Runs::default(),
                &[],
            )
        })
    }
}

fn load(projections: &str) -> Mapping {
    headwater_yaml::load(&format!("{TAXONOMY}projections:\n{projections}"))
        .expect("it loads")
        .value
        .as_map()
        .expect("a mapping")
        .clone()
}

/// One `agent_rules` entry, with `more` under it.
fn rules(output: &str, more: &str) -> String {
    format!("  - kind: agent_rules\n    output: \"{output}\"\n{more}")
}

/// The paths of the rule files, in path order.
fn written(plan: &Plan) -> Vec<&str> {
    let mut paths: Vec<&str> = plan
        .outputs
        .iter()
        .filter(|output| output.kind == Kind::AgentRules)
        .map(|output| output.path.as_str())
        .collect();
    paths.sort_unstable();
    paths
}

fn bytes<'a>(plan: &'a Plan, path: &str) -> &'a str {
    &plan
        .outputs
        .iter()
        .find(|output| output.path == path)
        .unwrap_or_else(|| panic!("nothing at {path}: {:?}", written(plan)))
        .bytes
}

/// What the plan says of its `agent_rules` declarations: path and reason.
fn said(plan: &Plan) -> Vec<(&str, &str)> {
    plan.unwritten
        .iter()
        .filter(|entry| entry.kind == Kind::AgentRules)
        .map(|entry| (entry.at.as_str(), entry.reason.as_str()))
        .collect()
}

/// The decisive case. An implementation that applies the filter to the rules
/// and lets it join the `default` profile passes every other case here on the
/// rule files and fails this one, because the export loses a document.
#[test]
fn a_filter_drops_the_withheld_source_from_each_form_and_moves_no_other_output() {
    let tree = Tree::of(&TWO);
    let others = "  - kind: graph_export\n    format: json\n    output: exports/all.json\n  - kind: shelf_index\n    for: [decisions]\n    output: \"{shelf}/README.md\"\n";
    let declared = |more: &str| {
        format!(
            "{others}{}{}{}",
            rules(COPILOT, more),
            rules(CLAUDE, more),
            rules(CODEX, more)
        )
    };
    let all = tree.plan(&declared(""));
    let cut = tree.plan(&declared(CURRENT));

    assert_eq!(
        written(&all),
        [
            ".claude/rules/0001-keep.md",
            ".claude/rules/0002-drop.md",
            ".github/instructions/0001-keep.instructions.md",
            ".github/instructions/0002-drop.instructions.md",
            "src/api/AGENTS.md",
            "src/db/AGENTS.md",
        ]
    );
    assert!(bytes(&all, "src/api/AGENTS.md").contains("0002-drop"));
    assert_eq!(
        written(&cut),
        [
            ".claude/rules/0001-keep.md",
            ".github/instructions/0001-keep.instructions.md",
            "src/api/AGENTS.md",
        ]
    );
    let shared = bytes(&cut, "src/api/AGENTS.md");
    assert!(shared.contains("0001-keep"), "{shared}");
    assert!(!shared.contains("0002-drop"), "{shared}");

    let rest = |plan: &Plan| -> Vec<(String, String)> {
        plan.outputs
            .iter()
            .filter(|output| output.kind != Kind::AgentRules)
            .map(|output| (output.path.clone(), output.bytes.clone()))
            .collect()
    };
    assert!(bytes(&all, "exports/all.json").contains("0002-drop"));
    assert!(rest(&all).len() >= 3, "export, index and descriptor");
    assert_eq!(rest(&all), rest(&cut));

    // Each path a withheld source had is stale, and the shared one is not.
    let mut pruned = cut.pruned.clone();
    pruned.sort();
    assert_eq!(
        pruned,
        [
            ".claude/rules/0002-drop.md",
            ".github/instructions/0002-drop.instructions.md",
            "src/db/AGENTS.md",
        ]
    );
    assert_eq!(said(&cut), [], "a source withheld by choice is no report");
}

/// Both directions, and a document that states no value for the facet: an
/// `include` withholds it and an `exclude` passes it.
#[test]
fn include_and_exclude_choose_the_sources_as_every_filter_does() {
    let tree = Tree::of(&[
        ("a", "current", "area: billing\n", &["src/api/**"]),
        ("b", "draft", "area: search\n", &["src/db/**"]),
        ("c", "current", "", &["src/web/**"]),
    ]);
    for (filter, names) in [
        ("{include: {area: [billing]}}", &["a"][..]),
        ("{exclude: {area: [billing]}}", &["b", "c"][..]),
        ("{include: {area: [billing, search]}}", &["a", "b"][..]),
        (
            "{include: {status: [current]}, exclude: {area: [billing]}}",
            &["c"][..],
        ),
    ] {
        for output in [COPILOT, CLAUDE, CODEX] {
            let plan = tree.plan(&rules(output, &format!("    filter: {filter}\n")));
            let expected: Vec<String> = names
                .iter()
                .map(|name| match output {
                    CODEX => match *name {
                        "a" => "src/api/AGENTS.md".to_string(),
                        "b" => "src/db/AGENTS.md".to_string(),
                        _ => "src/web/AGENTS.md".to_string(),
                    },
                    _ => output.replace("{name}", name),
                })
                .collect();
            assert_eq!(written(&plan), expected, "{output} under {filter}");
        }
    }
}

/// The aggregate fits the admitted rules exactly, so one byte of a withheld
/// one would prune the last of them, and the check rule reads the same total.
#[test]
fn a_withheld_source_costs_no_budget() {
    let sources = [
        ("a", "superseded", "", &["src/api/**"][..]),
        ("b", "current", "", &["src/api/**"][..]),
        ("c", "current", "", &["src/db/**"][..]),
    ];
    let tree = Tree::of(&sources);
    for output in [COPILOT, CODEX] {
        let free = tree.plan(&rules(output, CURRENT));
        let sizes: Vec<usize> = written(&free)
            .iter()
            .map(|path| bytes(&free, path).len())
            .collect();
        assert_eq!(sizes.len(), 2, "{output}");
        let aggregate: usize = sizes.iter().sum();
        let budget = format!("    budget: {{per_file: {aggregate}, aggregate: {aggregate}}}\n");
        let filtered = rules(output, &format!("{budget}{CURRENT}"));

        let plan = tree.plan(&filtered);
        assert_eq!(written(&plan), written(&free), "{:?}", said(&plan));
        let reading = tree.with(&filtered, agent_rules::readings);
        assert_eq!(reading.len(), 1);
        assert_eq!(reading[0].total, aggregate as u64);
        assert_eq!((reading[0].over.len(), reading[0].pruned), (0, 0));

        // The control: with no filter the same budget withholds something.
        let over = tree.with(&rules(output, &budget), agent_rules::readings);
        assert!(over[0].total > aggregate as u64);
    }
}

/// Nothing that refuses or reports a source reads a withheld one: a shared
/// stem, a placeholder it cannot fill, a section it lacks, a pattern that the
/// form cannot state. Each control shows that the admitted source is refused
/// or reported.
#[test]
fn a_withheld_source_raises_no_refusal_and_no_report() {
    let cases: [(&str, &str, &str, Source<'_>); 4] = [
        (
            "one stem",
            COPILOT,
            "",
            ("two/a", "superseded", "", &["src/db/**"]),
        ),
        (
            "an unwritable pattern",
            CLAUDE,
            "",
            ("b", "superseded", "", &["src/{x}/**"]),
        ),
        (
            "no such section",
            COPILOT,
            "    copy_section: Rules\n",
            ("b", "draft", "", &["src/db/**"]),
        ),
        (
            "a directory that is the root",
            CODEX,
            "",
            ("b", "superseded", "", &["top.rs"]),
        ),
    ];
    for (label, output, more, second) in cases {
        let first = ("one/a", "current", "", &["src/api/**"][..]);
        let tree = Tree::of(&[first, second]);
        std::fs::write(tree.0.join("top.rs"), "fn main() {}\n").expect("written");
        let text = tree.0.join("docs/decisions/one/a.md");
        let with = std::fs::read_to_string(&text).expect("read") + "\n## Rules\n\nOne rule.\n";
        std::fs::write(&text, with).expect("written");

        let control = tree.plan(&rules(output, more));
        assert!(!said(&control).is_empty(), "{label}: the control reports");

        let plan = tree.plan(&rules(output, &format!("{more}{CURRENT}")));
        let expected = match output {
            CODEX => "src/api/AGENTS.md".to_string(),
            _ => output.replace("{name}", "a"),
        };
        assert_eq!(written(&plan), [expected.as_str()], "{label}");
        assert_eq!(said(&plan), [], "{label}");
        assert!(plan.unserved.is_empty(), "{label}: {:?}", plan.unserved);
        assert!(!plan.pruned.contains(&expected), "{label}");
        // No run writes a file at the root in the per-directory form, so none
        // is stale there.
        if output == CODEX {
            assert_eq!(plan.pruned, Vec::<String>::new(), "{label}");
        }
    }
}

/// A withheld source that cannot fill a placeholder fails nothing. An
/// identifier that holds a `/` is not one file name.
#[test]
fn a_withheld_source_that_cannot_fill_the_output_fails_nothing() {
    let tree = Tree::of(&TWO);
    let path = tree.0.join("docs/decisions/0002-drop.md");
    let text = std::fs::read_to_string(&path).expect("read");
    std::fs::write(&path, text.replace("id: DR-FIX-0002\n", "id: DR/0002\n")).expect("written");
    let output = ".claude/rules/{id}.md";
    let control = tree.plan(&rules(output, ""));
    assert_eq!(control.unserved, ["docs/decisions/0002-drop.md"]);
    let plan = tree.plan(&rules(output, CURRENT));
    assert_eq!(written(&plan), [".claude/rules/DR-FIX-0001.md"]);
    assert!(plan.unserved.is_empty() && plan.pruned.is_empty());
    assert_eq!(said(&plan), []);
}

/// A write removes what `pruned` names, so a path that this plan also writes
/// must not be there. Three writers can own the path of a withheld source: an
/// admitted source of the same entry (the case above), another `agent_rules`,
/// and a projection of another kind. Two entries that withhold one path name
/// it once.
#[test]
fn a_path_the_plan_writes_is_never_pruned_and_no_path_is_pruned_twice() {
    let tree = Tree::of(&TWO);
    // `0002-drop` is withheld by the first entry at the path the second writes.
    let meet = tree.plan(&format!(
        "{}  - kind: shelf_index\n    for: [decisions]\n    output: .claude/rules/0002-drop.md\n",
        rules(CLAUDE, CURRENT)
    ));
    assert!(bytes(&meet, ".claude/rules/0002-drop.md").contains("0001-keep"));
    assert_eq!(meet.pruned, Vec::<String>::new());

    // Two templates that meet on one path, each with a filter of its own.
    let tree = Tree::of(&[
        ("x.instructions", "current", "", &["src/api/**"]),
        ("x", "superseded", "", &["src/db/**"]),
    ]);
    let pair = |first: &str, second: &str| {
        format!(
            "{}{}",
            rules(".github/instructions/{name}.md", first),
            rules(COPILOT, second)
        )
    };
    let shared = ".github/instructions/x.instructions.md";
    let plan = tree.plan(&pair(CURRENT, CURRENT));
    assert!(bytes(&plan, shared).contains("x.instructions.md"));
    assert!(
        !plan.pruned.contains(&shared.to_string()),
        "{:?}",
        plan.pruned
    );
    assert!(plan.unserved.is_empty(), "{:?}", plan.unserved);

    let none = "    filter: {include: {status: [draft]}}\n";
    let plan = tree.plan(&pair(none, none));
    let named = plan.pruned.iter().filter(|path| *path == shared).count();
    assert_eq!(named, 1, "{:?}", plan.pruned);
}

/// A filter that admits no source writes nothing and says so once, at the
/// declaration. One that withholds nothing, or leaves a source, says nothing.
#[test]
fn a_filter_that_admits_no_source_is_named_by_index() {
    let tree = Tree::of(&TWO);
    let index =
        "  - kind: shelf_index\n    for: [decisions]\n    output: docs/decisions/README.md\n";
    for output in [COPILOT, CODEX] {
        let none = rules(output, "    filter: {include: {status: [draft]}}\n");
        let plan = tree.plan(&format!("{index}{none}"));
        assert!(written(&plan).is_empty());
        let said = said(&plan);
        assert_eq!(said.len(), 1, "{said:?}");
        assert_eq!(said[0].0, output);
        assert!(
            said[0]
                .1
                .contains("the filter of `projections.1` admits no document that governs a path"),
            "{said:?}"
        );
        assert!(said[0].1.contains("`projections.1.filter`"), "{said:?}");
        assert!(plan.unserved.is_empty());
    }
    // The documents that stay govern nothing, so the filter is still why.
    let bare = Tree::of(&[("a", "current", "", &[]), TWO[1]]);
    assert_eq!(said(&bare.plan(&rules(CLAUDE, CURRENT))).len(), 1);
    // The withheld document governs nothing either. The filter still withholds
    // a document and leaves no source, so the line is there.
    let neither = Tree::of(&[("a", "current", "", &[]), ("b", "superseded", "", &[])]);
    for output in [COPILOT, CODEX] {
        let plan = neither.plan(&rules(output, CURRENT));
        assert!(written(&plan).is_empty() && plan.pruned.is_empty());
        let said = said(&plan);
        assert_eq!(said.len(), 1, "{said:?}");
        assert_eq!(said[0].0, output);
        assert!(said[0].1.contains("`projections.0.filter`"), "{said:?}");
    }
    // No document is withheld, so an entry with no source stays silent.
    let silent = Tree::of(&[("a", "current", "", &[])]);
    assert_eq!(said(&silent.plan(&rules(CLAUDE, CURRENT))), []);
}

/// The filter is the entry's own. Two unnamed entries may state two, and an
/// unnamed shelf index a third, and none of them is a disagreement in
/// `default`, whose own filter stays empty. An entry with no filter takes none
/// from the profile it names.
#[test]
fn the_filter_of_an_agent_rules_is_in_no_profile() {
    let old = "    filter: {include: {status: [superseded]}}\n";
    let entries = format!(
        "{}{}  - kind: shelf_index\n    for: [decisions]\n    output: docs/decisions/README.md\n    filter: {{exclude: {{status: [draft]}}}}\n",
        rules(COPILOT, CURRENT),
        rules(CLAUDE, old),
    );
    let plan = Tree::of(&TWO).plan(&entries);
    assert_eq!(
        written(&plan),
        [
            ".claude/rules/0002-drop.md",
            ".github/instructions/0001-keep.instructions.md"
        ]
    );

    let alone = Projections::read(&load(&rules(COPILOT, CURRENT))).expect("it reads");
    let default = alone.profile("default").expect("the default profile");
    assert!(default.filter.is_empty());

    let profiled = format!(
        "{}  - kind: graph_export\n    profile: live\n    format: json\n    output: exports/live.json\n{CURRENT}",
        rules(CLAUDE, "    profile: live\n")
    );
    let plan = Tree::of(&TWO).plan(&profiled);
    assert_eq!(written(&plan).len(), 2, "a profile filters no rule file");
}

/// The two keys together are refused, for every profile name.
#[test]
fn a_filter_with_a_profile_on_an_agent_rules_is_refused() {
    for profile in ["live", "default"] {
        let entry = rules(CLAUDE, &format!("    profile: {profile}\n{CURRENT}"));
        let errors = Projections::read(&load(&entry)).expect_err("refused");
        assert!(
            errors.iter().any(|error| error
                .message
                .contains("`projections.0` is an `agent_rules` and states `filter` and `profile`")),
            "{errors:?}"
        );
    }
}

/// What the report says of a source whose rule file leaves a target out.
const LEFT: &str = "does not state it";

/// A page whose patterns are all for the consumers of the corpus is a source,
/// so the filter chooses it, and a withheld one adds no line. Its paths are
/// pruned in both forms (HW-DR-0210).
#[test]
fn the_filter_reads_a_page_for_the_consumers_as_any_other() {
    let tree = Tree::of(&[
        ("a", "current", "", &["{consumer}/app/x/**"]),
        ("b", "superseded", "", &["{consumer}/app/y/**", "gone/**"]),
        ("c", "superseded", "", &["gone/**"]),
    ]);
    for output in [COPILOT, CLAUDE] {
        let plan = tree.plan(&rules(output, CURRENT));
        let of = |name: &str| output.replace("{name}", name);
        assert_eq!(written(&plan), [of("a")], "{output}");
        assert!(bytes(&plan, &of("a")).contains("app/x/**"), "{output}");
        assert!(!bytes(&plan, &of("a")).contains("{consumer}"), "{output}");
        assert_eq!(said(&plan), [], "{output}");
        assert_eq!(plan.pruned, [of("b")], "{output}");

        // The control: with no filter each dead target is a line, and the page
        // for the consumers is none.
        let control = tree.plan(&rules(output, ""));
        let lines = said(&control);
        assert_eq!(lines.len(), 2, "{lines:?}");
        assert_eq!(lines[0].0, "docs/decisions/b.md");
        assert!(lines[0].1.contains(&format!("`{}` {LEFT}", of("b"))));
        assert!(!lines[0].1.contains("no file is written"), "{lines:?}");
        assert!(lines[1].1.contains("no file is written"), "{lines:?}");
        assert!(control.unserved.is_empty());
    }

    // No page that the filter admits has a pattern here: the one line says
    // that the filter chose none.
    let none = tree.plan(&rules(
        COPILOT,
        "    filter: {include: {status: [draft]}}\n",
    ));
    assert_eq!(said(&none).len(), 1);
    assert!(said(&none)[0].1.contains("admits no document"));
}

/// The per-directory form makes no directory for code that is not here. It
/// names each pattern, and it prunes the path that the pattern would have, for
/// an admitted page and for a withheld one. A pattern that matches keeps its
/// entry, and a path that another source writes is not pruned.
#[test]
fn a_pattern_for_the_consumers_makes_no_directory_where_it_matches_nothing() {
    let tree = Tree::of(&[
        (
            "a",
            "current",
            "",
            &[
                "{consumer}/app/x/**",
                "{consumer}/src/api/**",
                "{consumer}/src/db/*.java",
                "{consumer}/**/*.kt",
                "gone/z/**",
            ],
        ),
        ("b", "current", "", &["src/db/**"]),
        ("c", "superseded", "", &["{consumer}/app/y/**"]),
    ]);
    let plan = tree.plan(&rules(CODEX, CURRENT));
    assert_eq!(written(&plan), ["src/api/AGENTS.md", "src/db/AGENTS.md"]);
    assert!(bytes(&plan, "src/api/AGENTS.md").contains("governs `src/api/**`"));
    assert!(!bytes(&plan, "src/db/AGENTS.md").contains(".java"));
    let mut pruned = plan.pruned.clone();
    pruned.sort();
    assert_eq!(pruned, ["app/x/AGENTS.md", "app/y/AGENTS.md"]);
    let lines = said(&plan);
    assert_eq!(lines.len(), 4, "{lines:?}");
    for (pattern, file) in [
        ("app/x/**", "app/x/AGENTS.md"),
        ("src/db/*.java", "src/db/AGENTS.md"),
        ("**/*.kt", "AGENTS.md"),
        ("gone/z/**", "gone/z/AGENTS.md"),
    ] {
        let named = lines
            .iter()
            .filter(|(at, why)| {
                *at == "docs/decisions/a.md"
                    && why.contains(&format!("governs `{pattern}`"))
                    && why.contains(&format!("`{file}` {LEFT}"))
            })
            .count();
        assert_eq!(named, 1, "{pattern}: {lines:?}");
    }
}

/// The report names a target that the rule file does not state, and no target
/// that it states by another entry. Under a prefix, the marked and the
/// unmarked spelling of one pattern are two patterns of the file and one edge.
#[test]
fn a_target_is_left_out_only_where_the_file_does_not_state_it() {
    const ONE: &str = "binds nothing here";
    const LIST: &str = "in a list that binds nothing here";
    const TWICE: &str = "repeats another target";
    const HINT: &str = "or open it with `{consumer}/`";
    let page: &[&str] = &[
            "src/api/**",
            "{consumer}/src/api/**",
            "{consumer}/app/**",
            "src",
            "{consumer}/**",
            "gone/**",
            "[\"./src/api/**\", \"{consumer}/app/**\", \"src\", \"lost/**\"]",
            "[\"./src/api/**\", \"{consumer}/app/**\", \"src\", \"lost/**\"]",
            // A third copy adds no line, and neither does a repeat of another
            // relation or of another page.
            "[\"./src/api/**\", \"{consumer}/app/**\", \"src\", \"lost/**\"]\n  cites:\n    - src/db/b.rs\n    - src/db/b.rs",
        ];
    let other: &[&str] = &["src/web/**", "src/web/**"];
    let tree = Tree::of(&[("a", "current", "", page), ("b", "current", "", other)]);
    let left = |output: &str, prefix: &str| -> Vec<(String, &str, bool)> {
        tree.with(&rules(output, ""), |surface, census, projections| {
            let declaration = &projections.declared[0];
            agent_rules::measure(surface, census, declaration, prefix)
                .expect("it measures")
                .left_out
                .into_iter()
                .filter(|line| !line.reason.contains("no other file here matches it"))
                .map(|line| {
                    assert!(line.reason.contains(LEFT), "{}", line.reason);
                    let target = line.reason.split('`').nth(1).expect("a target");
                    let how = [TWICE, LIST, ONE]
                        .into_iter()
                        .find(|how| line.reason.contains(how))
                        .expect("a cause");
                    (target.to_string(), how, line.reason.contains(HINT))
                })
                .collect()
        })
    };
    let named = |lines: &[(&str, &'static str, bool)]| -> Vec<(String, &'static str, bool)> {
        lines
            .iter()
            .map(|(target, how, hint)| (target.to_string(), *how, *hint))
            .collect()
    };
    for output in [COPILOT, CLAUDE] {
        assert_eq!(
            left(output, ""),
            named(&[
                ("{consumer}/**", ONE, false),
                ("gone/**", ONE, true),
                ("lost/**", LIST, false),
                ("lost/**", TWICE, false),
            ]),
            "{output}"
        );
        assert_eq!(
            left(output, "ctx/"),
            named(&[
                ("{consumer}/**", ONE, false),
                ("gone/**", ONE, true),
                ("lost/**", LIST, false),
                ("{consumer}/src/api/**", TWICE, false),
                ("lost/**", TWICE, false),
            ]),
            "{output}"
        );
    }
    // A directory file states neither a pattern for the consumers that matches
    // nothing here nor a pattern whose directory is the root.
    assert_eq!(
        left(CODEX, ""),
        named(&[
            ("{consumer}/**", ONE, false),
            ("gone/**", ONE, true),
            ("{consumer}/app/**", LIST, false),
            ("src", LIST, false),
            ("lost/**", LIST, false),
            ("{consumer}/app/**", TWICE, false),
            ("src", TWICE, false),
            ("lost/**", TWICE, false),
        ])
    );
}
