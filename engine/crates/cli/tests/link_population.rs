// SPDX-License-Identifier: Apache-2.0
//! Which files the three link rules and the suppression directives read
//! (#1983, HW-DR-0177).
//!
//! # The defect this target exists for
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

    /// The `N findings hidden by M directives` line of the suppressions block.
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
        Some("0 findings hidden by 0 directives"),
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
        Some("1 findings hidden by 1 directives"),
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
        Some("0 findings hidden by 0 directives"),
        "nothing is hidden\n{ran:?}"
    );
}
