// SPDX-License-Identifier: Apache-2.0
//! Which files the three link rules and the suppression directives read
//! (#1983, HW-DR-0177).
//!
//! # The defect this file exists for
//!
//! The census parses the body of a file only where a front-matter block
//! loads. The link binder and the directive reader then took every row that
//! had a parsed body, typed or not. So of two untyped files with one body, the
//! one with foreign front matter (a site generator's `layout: home`) had its
//! broken links reported and its directives honored, and its twin with no
//! front matter had neither, while the coverage line said `0 checked` for
//! both. The owner ruled on 2026-12-14 that links and directives are read in
//! classified documents only, and accepted the cost: a broken link in an
//! unclassified file goes unreported.
//!
//! # Why these cases drive the binary
//!
//! The population is decided in the graph crate and in the suppression
//! reader, and the coverage line, the graph section and the findings are
//! written by the check run. Only a run of the binary shows the three agree.
//! Each case assembles a scratch corpus from the vendored package with the
//! `design-spec` and `evidence-and-obligation` bundles, a control that turns
//! `census.document.untyped` on, and two pairs of twins: one under a path no
//! shelf claims and one on the heterogeneous `spec_series` shelf.

use crate::common;

use std::path::PathBuf;

/// The version of headwater/standard this repository vendors, read from its
/// own consumer declaration, so the scratch corpus pins what is on disk.
fn vendored_version() -> String {
    let text = std::fs::read_to_string(common::repository().join(".headwater/taxonomy.yml"))
        .expect("the consumer declaration reads");
    text.lines()
        .map(str::trim)
        .find_map(|line| line.strip_prefix("version: "))
        .expect("the declaration pins a version")
        .to_string()
}

/// The body every twin shares: one broken path, one dead fragment into the
/// file itself, and a directive that would hide the file's own
/// `census.document.untyped` warning if the engine read it.
const BODY: &str = "# Loose\n\nA [gone](./gone.md) link and a [self](#nothing-here) \
    link.\n\n<!-- headwater allow=census.document.untyped scope=file until=2099-12-31 \
    reason=false_positive note=twin -->\n";

/// Foreign front matter: a block that loads and declares nothing Headwater
/// reads.
const FOREIGN: &str = "---\nlayout: home\n---\n\n";

/// The four twins.
const TWINS: [&str; 4] = [
    "docs/loose/foreign.md",
    "docs/loose/plain.md",
    "docs/spec/foreign.md",
    "docs/spec/plain.md",
];

/// A typed decision whose links reach the loose twins. Two of them are
/// broken: its own path and a dead fragment into the twin with front matter,
/// whose headings the engine holds. The third broken path carries a
/// directive, so a classified document's directive still hides its finding.
const DECISION: &str = "---\nid: ACME-DR-0001\ntitle: A decision that is typed\nstatus: \
    current\nstatus_since: 2026-08-01\nlast_verified: 2026-08-01\nsummary: One decision on a \
    shelf, which types it.\nprovenance:\n  warrant: asserted\n  agency: human\n  \
    evidence_basis: unevidenced\n---\n\n# A decision that is typed\n\n## Context\n\nIt reads \
    [the foreign twin](../loose/foreign.md), [the plain twin](../loose/plain.md) and \
    [its heading](../loose/foreign.md#loose).\n\n## Decision\n\nIt names [a file that is \
    gone](./gone.md) and [a heading that is not there](../loose/foreign.md#no-such-heading).\n\n\
    ## Consequences\n\nIt also names [another file that is gone](./also-gone.md). <!-- headwater \
    allow=link.path.unresolved scope=block until=2099-12-31 reason=accepted_deviation note=held \
    -->\n";
const DECISION_PATH: &str = "docs/decisions/0001-a-decision-that-is-typed.md";

struct Root {
    at: PathBuf,
}

impl Root {
    fn new(label: &str) -> Root {
        let at = common::scratch_base().join(format!(
            "headwater-cli-link-population-{}-{label}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&at);
        std::fs::create_dir_all(&at).expect("the root is made");
        copy(
            &common::repository().join(".headwater/packages/headwater-standard"),
            &at.join(".headwater/packages/headwater-standard"),
        );
        let root = Root { at };
        root.write(
            ".headwater/taxonomy.yml",
            &format!(
                "taxonomy:\n  package: headwater/standard\n  version: {}\n  bundles: \
                 [design-spec, evidence-and-obligation]\n  overlay: .headwater/overlay.yml\n\
                 corpus:\n  root: docs\n",
                vendored_version()
            ),
        );
        root.write(
            ".headwater/overlay.yml",
            "namespace: ACME\nadd:\n  controls.CT-COV-UNTYPED:\n    mechanism: \
             check:census.document.untyped\n    discharges: [OB-COV-1]\n    trigger: \
             pull_request\n    posture: advisory\n    acts: detective\n",
        );
        for path in TWINS {
            let front = if path.ends_with("foreign.md") {
                FOREIGN
            } else {
                ""
            };
            root.write(path, &format!("{front}{BODY}"));
        }
        let resolved = root.run(&["taxonomy", "resolve"]);
        assert_eq!(
            resolved.code,
            Some(0),
            "the scratch corpus resolves\n{resolved:?}"
        );
        root
    }

    /// Add the typed decision and its identifier claim.
    fn with_decision(self) -> Root {
        self.write(DECISION_PATH, DECISION);
        self.write(
            ".headwater/ids/decision_id/ACME-DR-0001",
            &format!("{DECISION_PATH}\n"),
        );
        self
    }

    fn write(&self, path: &str, text: &str) {
        let to = self.at.join(path);
        std::fs::create_dir_all(to.parent().expect("it has a parent"))
            .expect("the directory is there");
        std::fs::write(to, text).expect("the file writes");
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
}

impl Drop for Root {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.at);
    }
}

/// The two streams held apart.
#[derive(Debug)]
struct Ran {
    code: Option<i32>,
    out: String,
    err: String,
}

impl Ran {
    /// The `<path>:<line>:<column>` of each reported finding whose rule starts
    /// with `prefix`, from the findings section alone. `Finding::render`
    /// writes the location one line above the rule, and the `not reported`
    /// section after the findings is left out.
    fn reported(&self, prefix: &str) -> Vec<String> {
        let reported = self
            .out
            .split("\nnot reported\n")
            .next()
            .expect("split yields one part");
        let lines: Vec<&str> = reported.lines().collect();
        lines
            .windows(2)
            .filter(|pair| pair[1].trim_start().starts_with(prefix))
            .filter(|pair| pair[0].contains(" ✗ ") || pair[0].contains(" ▲ "))
            .map(|pair| {
                pair[0]
                    .split_whitespace()
                    .next()
                    .expect("a location")
                    .to_string()
            })
            .collect()
    }

    /// Whether a line of standard output, trimmed, is `line`.
    fn says(&self, line: &str) -> bool {
        self.out.lines().any(|candidate| candidate.trim() == line)
    }

    /// The `N findings hidden by M of R directives read` line of the suppressions block.
    fn hidden(&self) -> Option<String> {
        self.out
            .lines()
            .map(str::trim)
            .find(|line| line.contains("findings hidden by"))
            .map(str::to_string)
    }
}

fn copy(from: &std::path::Path, to: &std::path::Path) {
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

/// The decisive case. Two pairs of twins differ only in that one of each has
/// foreign front matter. None of the four is classified, so no link of any of
/// them is read and no directive of any of them is read: both loose twins
/// carry their `census.document.untyped` warning, and nothing is hidden.
/// Before #1983 the two `foreign.md` files had four link findings between
/// them, and the warning on `docs/loose/foreign.md` was hidden.
#[test]
fn twins_that_differ_only_in_foreign_front_matter_get_the_same_link_and_directive_outcome() {
    let root = Root::new("twins");
    let ran = root.run(&["check"]);

    assert!(
        ran.out
            .lines()
            .any(|line| line.trim().starts_with("4 seen, 0 classified, 0 checked,")),
        "the coverage line counts no classified document\n{ran:?}"
    );
    assert_eq!(
        ran.reported("link."),
        Vec::<String>::new(),
        "no link of an unclassified file is read\n{ran:?}"
    );
    assert!(
        ran.says("0 prose links that did not resolve"),
        "the graph section binds no link of an unclassified file\n{ran:?}"
    );
    assert_eq!(
        ran.reported("census.document.untyped"),
        vec![
            "docs/loose/foreign.md:1:1".to_string(),
            "docs/loose/plain.md:1:1".to_string()
        ],
        "a directive in an unclassified file hides nothing, so both loose twins carry the \
         warning\n{ran:?}"
    );
    assert_eq!(
        ran.hidden().as_deref(),
        Some("0 findings hidden by 0 of 0 directives read"),
        "no directive of an unclassified file is read, so nothing is hidden\n{ran:?}"
    );
}

/// The control. A typed decision's links are read, and its links reach the
/// unclassified twins as targets: a link to either twin binds, a link to a
/// real heading of the twin with front matter resolves, and a dead fragment
/// into it is reported. A directive in the typed decision still hides its
/// own finding. A build that turns the rules off, or that drops unclassified
/// files from the index of targets, fails here.
#[test]
fn a_classified_document_has_its_links_read_and_reaches_unclassified_targets() {
    let root = Root::new("typed").with_decision();
    let ran = root.run(&["check"]);

    assert_eq!(
        ran.reported("link."),
        vec![
            format!("{DECISION_PATH}:22:10"),
            format!("{DECISION_PATH}:22:47"),
        ],
        "the decision's own broken path and its dead fragment into the foreign twin are the \
         only link findings\n{ran:?}"
    );
    let reported = ran.out.split("\nnot reported\n").next().unwrap_or("");
    assert!(
        reported.contains("link.path.unresolved") && reported.contains("link.fragment.unresolved"),
        "one finding of each rule\n{ran:?}"
    );
    assert_eq!(
        ran.hidden().as_deref(),
        Some("1 findings hidden by 1 of 1 directives read"),
        "the decision's directive hides its own finding\n{ran:?}"
    );
    assert_eq!(
        ran.reported("census.document.untyped"),
        vec![
            "docs/loose/foreign.md:1:1".to_string(),
            "docs/loose/plain.md:1:1".to_string()
        ],
        "the twins' directives are still not read\n{ran:?}"
    );
}

/// The warm cache. A twin that gains a resolving `doc_type` after a warm run
/// becomes a classified document, and the next cached run reads its links and
/// writes the bytes a run with no cache writes.
#[test]
fn a_twin_that_gains_a_doc_type_has_its_links_read_on_a_warm_run() {
    let root = Root::new("warm");
    let cold = root.run(&["check"]);
    assert_eq!(
        cold.reported("link."),
        Vec::<String>::new(),
        "the cold run reads no link\n{cold:?}"
    );
    let again = root.run(&["check"]);
    assert!(
        !again.err.starts_with("0 served from cache"),
        "the second run served verdicts from the cache\n{again:?}"
    );
    root.write(
        "docs/spec/foreign.md",
        &format!("---\nlayout: home\ndoc_type: design_spec\n---\n\n{BODY}"),
    );
    let warm = root.run(&["check"]);
    let links = warm.reported("link.");
    assert!(
        links.len() == 2
            && links
                .iter()
                .all(|at| at.starts_with("docs/spec/foreign.md:")),
        "the warm run reads the links of the twin that is now typed, and only those\n{warm:?}"
    );
    let uncached = root.run(&["check", "--no-cache"]);
    assert_eq!(
        warm.out, uncached.out,
        "the cache moves no byte of the report"
    );
}

/// A generated file whose marker sits in its front matter has a parsed body and
/// resolves a kind, so it is a node of the graph. It is still not a classified
/// document: the coverage line counts it `generated`, and `headwater generate
/// --check` holds it rather than a check. So its broken link is not read, and
/// its directive does not hide the `generated.marker.unclaimed` error on it. A
/// build that took its population from `Outcome::node()` would read both.
#[test]
fn a_generated_file_with_a_kind_has_no_link_and_no_directive_read() {
    let root = Root::new("generated");
    let path = "docs/decisions/0002-a-generated-decision.md";
    root.write(
        path,
        "---\n\"headwater:generated\": shelf_index\nid: ACME-DR-0002\ntitle: A generated \
         decision\nstatus: current\nstatus_since: 2026-08-01\nlast_verified: 2026-08-01\nsummary: \
         One decision a generator wrote.\nprovenance:\n  warrant: asserted\n  agency: human\n  \
         evidence_basis: unevidenced\n---\n\n# A generated decision\n\n## Context\n\nIt names \
         [a file that is gone](./gone.md).\n\n## Decision\n\nNone.\n\n## Consequences\n\nNone.\n\n\
         <!-- headwater allow=generated.marker.unclaimed scope=file until=2099-12-31 \
         reason=false_positive note=generated -->\n",
    );
    root.write(
        ".headwater/ids/decision_id/ACME-DR-0002",
        &format!("{path}\n"),
    );
    let ran = root.run(&["check"]);

    assert!(
        ran.says("1 generated decision"),
        "the census resolves a kind for the generated file\n{ran:?}"
    );
    assert_eq!(
        ran.reported("link."),
        Vec::<String>::new(),
        "no link of a generated file is read\n{ran:?}"
    );
    assert_eq!(
        ran.reported("generated.marker.unclaimed"),
        vec![format!("{path}:1:1")],
        "the generated file's directive is not read, so its error stands\n{ran:?}"
    );
    assert_eq!(
        ran.hidden().as_deref(),
        Some("0 findings hidden by 0 of 0 directives read"),
        "nothing is hidden\n{ran:?}"
    );
}

/// The index that `generate` writes for the shelf of decisions.
const INDEX: &str = "docs/decisions/README.md";

/// File names with characters that Markdown or a URL gives a meaning, and the
/// plain name that is the control. Written raw, some of them are cut, decoded
/// to another name or not read as a link, and others already bind. A
/// repository on Linux can hold each one, and [`names_this_system_holds`]
/// leaves out those that Windows refuses.
const HOSTILE: [&str; 17] = [
    "0001-plain.md",
    "0002-with space.md",
    "0003-paren)x.md",
    "0004-pct%20x.md",
    "0005-hash#x.md",
    "0006-q?x.md",
    "0007-two(bal).md",
    "0008-tab\tx.md",
    "0009-less<x>.md",
    "0010-a&amp;b.md",
    "0011-a`b.md",
    "0012-a*b*.md",
    "0013-a\\b.md",
    "0014-caf\u{e9}.md",
    "0015-no\u{a0}break.md",
    "0016-pipe|x.md",
    "note:x.md",
];

/// Each name of [`HOSTILE`] that a file on this system can have. Windows
/// refuses a control character and each of `< > : " | ? * \` in a file name, so
/// a run there holds the other names, and the unit table of
/// `link_destination` holds every character on every system.
fn names_this_system_holds() -> Vec<&'static str> {
    HOSTILE
        .into_iter()
        .filter(|name| {
            !cfg!(windows) || !name.contains(|c: char| c.is_control() || "<>:\"|?*\\".contains(c))
        })
        .collect()
}

/// Write one decision at each name.
fn with_named_decisions(root: &Root, names: &[&str]) {
    for (at, name) in names.iter().enumerate() {
        let number = at + 1;
        root.write(
            &format!("docs/decisions/{name}"),
            &format!(
                "---\nid: ACME-DR-{number:04}\ntitle: Decision {number}\nstatus: current\n\
                 status_since: 2026-08-01\nlast_verified: 2026-08-01\nsummary: One \
                 decision.\nprovenance:\n  warrant: asserted\n  agency: human\n  \
                 evidence_basis: unevidenced\n---\n\n# Decision {number}\n\n## Context\n\nNone.\n\n\
                 ## Decision\n\nNone.\n\n## Consequences\n\nNone.\n"
            ),
        );
    }
}

/// #2642: each row of a shelf index is one link, and the link leads to the
/// document that the row names, whatever characters the file name holds.
///
/// The assertion counts the links and compares the set of targets. A test that
/// asked for no broken link would pass on `0002-with space.md` and on
/// `note:x.md`, because a reader sees no link in the first and a scheme in
/// the second.
#[test]
fn a_shelf_index_row_links_to_its_document_whatever_the_file_name_holds() {
    use headwater_doc::address::{is_external, percent_decoded, split_fragment};

    let root = Root::new("hostile-names");
    let held = names_this_system_holds();
    with_named_decisions(&root, &held);
    let wrote = root.run(&["generate"]);
    assert_eq!(wrote.code, Some(0), "the index is written\n{wrote:?}");

    let index = std::fs::read_to_string(root.at.join(INDEX)).expect("the index reads");
    let parsed = headwater_doc::parse_prose(&index).expect("the index parses");
    let mut targets: Vec<String> = parsed
        .body
        .links
        .iter()
        .map(|link| {
            if is_external(&link.destination) {
                return format!("outside the repository: {}", link.destination);
            }
            let (path, _) = split_fragment(&link.destination);
            percent_decoded(path).unwrap_or_else(|| path.to_string())
        })
        .collect();
    targets.sort();
    let mut names: Vec<String> = held.iter().map(|name| name.to_string()).collect();
    names.sort();
    assert_eq!(targets, names, "one link for each document\n{index}");
    assert!(
        index.contains("- [Decision 1](0001-plain.md)"),
        "an ordinary name keeps its bytes\n{index}"
    );

    let current = root.run(&["generate", "--check"]);
    assert_eq!(current.code, Some(0), "the index is current\n{current:?}");
}

/// #2642, the contract as HW-DR-0177 rules it: `headwater check` reads no
/// link of a shelf index that `generate` wrote, so a row that leads nowhere
/// has no `link.` finding. `headwater generate --check` holds the index
/// instead, and it refuses the edited row and names the file.
#[test]
fn a_broken_row_of_a_shelf_index_is_reported_by_generate_and_not_by_check() {
    let root = Root::new("broken-row");
    with_named_decisions(&root, &["0001-plain.md", "0002-other.md"]);
    let wrote = root.run(&["generate"]);
    assert_eq!(wrote.code, Some(0), "the index is written\n{wrote:?}");
    let held = root.run(&["generate", "--check"]);
    assert_eq!(held.code, Some(0), "the index is current\n{held:?}");

    let index = std::fs::read_to_string(root.at.join(INDEX)).expect("the index reads");
    let edited = index.replace("](0001-plain.md)", "](gone.md)");
    assert_ne!(edited, index, "the edit reached a row\n{index}");
    root.write(INDEX, &edited);

    let checked = root.run(&["check"]);
    assert_eq!(
        checked.reported("link."),
        Vec::<String>::new(),
        "no link of a shelf index is read\n{checked:?}"
    );
    assert!(
        checked.says("0 prose links that did not resolve"),
        "the graph section binds no link of a shelf index\n{checked:?}"
    );
    assert!(
        checked.says("1 generated, held to regeneration by `headwater generate --check`"),
        "the index is counted as a generated file\n{checked:?}"
    );

    let refused = root.run(&["generate", "--check"]);
    assert_eq!(refused.code, Some(1), "the edit is refused\n{refused:?}");
    assert!(
        refused.out.contains(INDEX) || refused.err.contains(INDEX),
        "the refusal names the index\n{refused:?}"
    );
}

/// #2642: the destination is the path from the folder of the index to the
/// document, and the whole of it is encoded, a folder name included. The path
/// is made relative before it is encoded. In the other order, an index in a
/// folder whose name holds a space climbs out of its own folder to reach a
/// document beside it.
#[test]
fn a_shelf_index_encodes_folder_names_and_is_relative_to_its_own_folder() {
    let root = Root::new("folder-names");
    let overlay =
        std::fs::read_to_string(root.at.join(".headwater/overlay.yml")).expect("the overlay reads");
    root.write(
        ".headwater/overlay.yml",
        &format!(
            "{overlay}add_to:\n  projections:\n    - {{kind: shelf_index, for: [decisions], \
             output: \"{{shelf}}/old records (2025)/INDEX.md\"}}\n"
        ),
    );
    let resolved = root.run(&["taxonomy", "resolve"]);
    assert_eq!(resolved.code, Some(0), "the overlay resolves\n{resolved:?}");
    with_named_decisions(
        &root,
        &["0001-plain.md", "old records (2025)/0002-inside.md"],
    );
    let wrote = root.run(&["generate"]);
    assert_eq!(wrote.code, Some(0), "the indexes are written\n{wrote:?}");

    for (index, expected) in [
        (
            INDEX,
            ["0001-plain.md", "old%20records%20%282025%29/0002-inside.md"],
        ),
        (
            "docs/decisions/old records (2025)/INDEX.md",
            ["../0001-plain.md", "0002-inside.md"],
        ),
    ] {
        let text = std::fs::read_to_string(root.at.join(index)).expect("the index reads");
        let parsed = headwater_doc::parse_prose(&text).expect("the index parses");
        let mut destinations: Vec<&str> = parsed
            .body
            .links
            .iter()
            .map(|link| link.destination.as_str())
            .collect();
        destinations.sort_unstable();
        assert_eq!(destinations, expected, "the rows of `{index}`\n{text}");
    }
}

/// The superseded decision of [`every_projection_links_to_its_document`]. A
/// backtick in the path that a rule file shows must not open a code span that
/// swallows the link to the replacement.
const REPLACED: &str = "0011-a`b.md";

/// The two decisions that replaced it, each below a folder whose name is
/// hostile too. The first holds a backtick, for the link to the second.
const REPLACEMENTS: [&str; 2] = [
    "a folder #1 (100%25)/0018-new p`art.md",
    "b folder/0019-other.md",
];

/// The document each link of the output at `path` leads to, sorted, one entry
/// for each link, read by the parser and counted from the folder of the
/// output.
fn documents_linked_from(root: &Root, path: &str) -> Vec<String> {
    use headwater_doc::address::{is_external, percent_decoded, split_fragment};

    let text = std::fs::read_to_string(root.at.join(path))
        .unwrap_or_else(|error| panic!("`{path}` reads: {error}"));
    let parsed = headwater_doc::parse_prose(&text).expect("the output parses");
    let folder = path.rsplit_once('/').map_or("", |(folder, _)| folder);
    let mut targets: Vec<String> = parsed
        .body
        .links
        .iter()
        .map(|link| {
            if is_external(&link.destination) {
                return format!("outside the repository: {}", link.destination);
            }
            let (to, _) = split_fragment(&link.destination);
            let to = percent_decoded(to).unwrap_or_else(|| to.to_string());
            headwater_doc::relink::reached(folder, &to)
                .unwrap_or_else(|| format!("above the repository: {to}"))
        })
        .collect();
    targets.sort();
    targets
}

/// #2915: each link that a Markdown projection writes leads to its document,
/// whatever characters the path of the document holds. One corpus holds every
/// projection that writes a link, and each output is compared by name, so one
/// call site that writes a raw path fails here and says which it is.
///
/// The number of links is compared and not only the targets, because a reader
/// sees no link at all in a destination that holds a raw space.
#[test]
fn every_projection_links_to_its_document() {
    let root = Root::new("every-projection");
    let overlay =
        std::fs::read_to_string(root.at.join(".headwater/overlay.yml")).expect("the overlay reads");
    let budget = "budget: {per_file: 65536, aggregate: 1048576}";
    root.write(
        ".headwater/overlay.yml",
        &format!(
            "{overlay}add_to:\n  projections:\n\
             \x20   - {{kind: shelf_sections, for: [decisions], output: docs/registers/sections.md}}\n\
             \x20   - {{kind: shelf_sections, for: [decisions], output: docs/guide.md, region: all}}\n\
             \x20   - {{kind: relation_view, for: [decisions], relations: [supersedes], \
             output: docs/registers/matrix.md}}\n\
             \x20   - {{kind: verb_index, for: [decisions], output: docs/registers/verbs.md}}\n\
             \x20   - {{kind: agent_rules, for: [decisions], output: \".claude/rules/x-{{id}}.md\", \
             {budget}, copy_section: Context}}\n\
             \x20   - {{kind: agent_rules, for: [decisions], \
             output: \".github/instructions/{{id}}.instructions.md\", {budget}}}\n\
             \x20   - {{kind: agent_rules, for: [decisions], output: \"{{dir}}/AGENTS.md\", {budget}}}\n"
        ),
    );
    let resolved = root.run(&["taxonomy", "resolve"]);
    assert_eq!(resolved.code, Some(0), "the overlay resolves\n{resolved:?}");
    root.write(
        "docs/guide.md",
        "# Guide\n\n## All\n\n<!-- headwater:region all -->\n<!-- headwater:endregion all -->\n",
    );
    root.write("src/a.rs", "x\n");

    let mut names = names_this_system_holds();
    names.extend(REPLACEMENTS);
    let at = |name: &str| names.iter().position(|held| *held == name).expect("held") + 1;
    let old = at(REPLACED);
    let new = REPLACEMENTS.map(at);
    for (index, name) in names.iter().enumerate() {
        let number = index + 1;
        // `verb_index` declines a shelf where a document names no verb.
        let verb = headwater_verbs::VERBS[index].name;
        let (status, edge) = match number {
            _ if number == old => (
                "superseded",
                format!(
                    "  superseded_by: [ACME-DR-{:04}, ACME-DR-{:04}]\n",
                    new[0], new[1]
                ),
            ),
            _ if new.contains(&number) => {
                ("current", format!("  supersedes: [ACME-DR-{old:04}]\n"))
            }
            _ => ("current", String::new()),
        };
        root.write(
            &format!("docs/decisions/{name}"),
            &format!(
                "---\nid: ACME-DR-{number:04}\ntitle: headwater {verb}\nstatus: {status}\n\
                 status_since: 2026-08-01\nlast_verified: 2026-08-01\nsummary: One \
                 decision.\nprovenance:\n  warrant: accepted\n  agency: human\n  \
                 evidence_basis: unevidenced\nrelations:\n  governs: [\"src/**\"]\n{edge}---\n\n\
                 # headwater {verb}\n\n## Context\n\nSee [the part](#decision).\n\n\
                 ## Decision\n\nNone.\n\n## Consequences\n\nNone.\n"
            ),
        );
    }
    let wrote = root.run(&["generate"]);
    assert_eq!(wrote.code, Some(0), "each output is written\n{wrote:?}");

    let document = |name: &str| format!("docs/decisions/{name}");
    let every: Vec<String> = names.iter().map(|name| document(name)).collect();
    let replaced = document(REPLACED);
    let replacements = REPLACEMENTS.map(document);
    let with = |extra: &[String]| [every.as_slice(), extra].concat();
    let mut expected: Vec<(String, Vec<String>)> = vec![
        ("docs/registers/sections.md".to_string(), with(&[])),
        // The pointer of each document, and the link that its body holds.
        ("docs/guide.md".to_string(), with(&every)),
        // A row for each document, and the second cell of two rows.
        (
            "docs/registers/matrix.md".to_string(),
            with(&[replaced.clone(), replaced]),
        ),
        ("docs/registers/verbs.md".to_string(), with(&[])),
        // An entry for each document, and the two replacements of one.
        ("src/AGENTS.md".to_string(), with(&replacements)),
    ];
    for (index, own) in every.iter().enumerate() {
        let number = index + 1;
        // A rule file of a retired source names the replacements and copies
        // nothing. Each other one copies a section that holds one link.
        let (copied, pointed) = match number == old {
            true => {
                let named = [std::slice::from_ref(own), replacements.as_slice()].concat();
                (named.clone(), named)
            }
            false => (vec![own.clone(), own.clone()], vec![own.clone()]),
        };
        expected.push((format!(".claude/rules/x-ACME-DR-{number:04}.md"), copied));
        expected.push((
            format!(".github/instructions/ACME-DR-{number:04}.instructions.md"),
            pointed,
        ));
    }
    let mut wrong = Vec::new();
    for (path, mut documents) in expected {
        documents.sort();
        let linked = documents_linked_from(&root, &path);
        if linked != documents {
            let missing: Vec<_> = documents.iter().filter(|it| !linked.contains(it)).collect();
            let strange: Vec<_> = linked.iter().filter(|it| !documents.contains(it)).collect();
            wrong.push(format!(
                "`{path}` has {} links of {}, never leads to {missing:?}, and leads to {strange:?}",
                linked.len(),
                documents.len()
            ));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));

    // The control: an ordinary path keeps its bytes in each output.
    for (path, plain) in [
        (
            "docs/registers/sections.md",
            "](../decisions/0001-plain.md)",
        ),
        ("docs/guide.md", "](decisions/0001-plain.md)"),
        ("docs/guide.md", "](decisions/0001-plain.md#decision)"),
        ("docs/registers/matrix.md", "](../decisions/0001-plain.md)"),
        ("docs/registers/verbs.md", "](../decisions/0001-plain.md)"),
        ("src/AGENTS.md", "](../docs/decisions/0001-plain.md)"),
        (
            ".claude/rules/x-ACME-DR-0001.md",
            "](../../docs/decisions/0001-plain.md#decision)",
        ),
        (
            ".github/instructions/ACME-DR-0001.instructions.md",
            "](../../docs/decisions/0001-plain.md)",
        ),
    ] {
        let text = std::fs::read_to_string(root.at.join(path)).expect("the output reads");
        assert!(text.contains(plain), "`{path}` holds `{plain}`\n{text}");
    }

    let current = root.run(&["generate", "--check"]);
    assert_eq!(current.code, Some(0), "each output is current\n{current:?}");
}

/// #2915: a document with no identifier is labeled by its path, and a bracket
/// or a `|` in that path ends neither the label nor the cell of a table, so
/// the link stands.
#[test]
fn a_path_that_is_the_label_leaves_the_link_whole() {
    let root = Root::new("path-as-label");
    let overlay =
        std::fs::read_to_string(root.at.join(".headwater/overlay.yml")).expect("the overlay reads");
    root.write(
        ".headwater/overlay.yml",
        &format!(
            "{overlay}add_to:\n  projections:\n\
             \x20   - {{kind: shelf_sections, for: [decisions], output: docs/registers/sections.md}}\n\
             \x20   - {{kind: relation_view, for: [decisions], relations: [supersedes], \
             output: docs/registers/matrix.md}}\n"
        ),
    );
    let resolved = root.run(&["taxonomy", "resolve"]);
    assert_eq!(resolved.code, Some(0), "the overlay resolves\n{resolved:?}");
    // Windows refuses a `|` in a file name.
    let name = match cfg!(windows) {
        true => "0001-a]b.md",
        false => "0001-a]b|c.md",
    };
    with_named_decisions(&root, &[name]);
    let path = format!("docs/decisions/{name}");
    let text = std::fs::read_to_string(root.at.join(&path)).expect("the decision reads");
    root.write(&path, &text.replace("id: ACME-DR-0001\n", ""));
    let wrote = root.run(&["generate"]);
    assert_eq!(wrote.code, Some(0), "each output is written\n{wrote:?}");
    for output in ["docs/registers/sections.md", "docs/registers/matrix.md"] {
        assert_eq!(
            documents_linked_from(&root, output),
            [path.as_str()],
            "the links of `{output}`\n{}",
            std::fs::read_to_string(root.at.join(output)).expect("the output reads")
        );
    }
    let matrix =
        std::fs::read_to_string(root.at.join("docs/registers/matrix.md")).expect("it reads");
    assert!(
        cfg!(windows) || matrix.contains("b\\|c.md]("),
        "the `|` of the label is escaped\n{matrix}"
    );
}
