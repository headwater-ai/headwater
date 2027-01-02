// SPDX-License-Identifier: Apache-2.0
//! The `operations` library entry, from the state an adopter is in: a published
//! `headwater/standard`, a consumer that selects the entry, and an overlay that
//! carries nothing a bundle may not (#2985).
//!
//! # The defect this file exists for
//!
//! Until #2985 the library had no kind for a person who operates a running
//! system. An entry for that reader is only worth its place when it describes
//! the tradition it names, and a corpus written for the entry cannot show that.
//! So the first case types pages that two public repositories wrote for
//! themselves, and it holds the one page that the section contract refuses as
//! well as the seven that it does not.
//!
//! The pinned pages stand under `docs/taxonomies/operations/fixtures/sources/`,
//! and the table of `fixtures/README.md` there names each one with its SHA-256.
//! This file parses that table, so the page and the run cannot disagree. No
//! typed copy is in the tree: each document is assembled here, from front
//! matter and the body of its source byte for byte.

use crate::common;

use headwater_yaml::json;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;

const ENTRY: &str = "docs/taxonomies/operations";

/// The four headings of an alert page.
const PLAYBOOK_SECTIONS: [&str; 4] = ["Meaning", "Impact", "Diagnosis", "Mitigation"];

/// Everything an adopter writes to take the two kinds: a namespace for each
/// scheme of the selection. No kind, shelf or purpose is declared here.
const OVERLAY: &str = "add:\n  identifier_schemes.decision_id.namespace: ACME\n  identifier_schemes.runbook_id.namespace: ACME\n  identifier_schemes.playbook_id.namespace: ACME\n";

#[derive(Debug)]
struct Ran {
    code: Option<i32>,
    out: String,
    err: String,
}

/// A scratch tree that removes itself.
struct Root(PathBuf);

impl Root {
    fn scratch(label: &str) -> Root {
        let at = common::scratch_base().join(common::root_name(label));
        std::fs::create_dir_all(&at).expect("the scratch tree is made");
        Root(at)
    }
}

impl Drop for Root {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn run(root: &Path, arguments: &[&str]) -> Ran {
    let mut command = Command::new(env!("CARGO_BIN_EXE_headwater"));
    common::fence(&mut command, root);
    let output = command
        .args(arguments)
        .arg("--root")
        .arg(root)
        .output()
        .expect("the binary runs");
    Ran {
        code: output.status.code(),
        out: String::from_utf8_lossy(&output.stdout).into_owned(),
        err: String::from_utf8_lossy(&output.stderr).into_owned(),
    }
}

/// The same run, which has to succeed.
fn passes(root: &Path, arguments: &[&str]) -> Ran {
    let ran = run(root, arguments);
    assert_eq!(ran.code, Some(0), "{arguments:?}\n{}\n{}", ran.out, ran.err);
    ran
}

fn read(path: &Path) -> String {
    std::fs::read_to_string(path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}

fn write(path: &Path, text: &str) {
    std::fs::create_dir_all(path.parent().expect("the path has a parent"))
        .expect("the parent is made");
    std::fs::write(path, text).expect("the file is written");
}

/// A consumer of the package this repository maintains, published the way a
/// release publishes it, that selects `bundles` with `overlay` as its whole
/// overlay, vendored and resolved. An overlay that writes no namespace leaf
/// gets the one `corpus.namespace` line that `headwater init` proposes.
fn consumer(root: &Root, bundles: &str, overlay: &str) -> PathBuf {
    let repository = common::repository();
    let artifact = root.0.join("release");
    let source = repository.join("taxonomy-source/headwater-standard");
    let out = artifact.to_str().expect("the artifact is UTF-8");
    passes(
        &repository,
        &[
            "taxonomy",
            "publish",
            "--from",
            source.to_str().expect("the source is UTF-8"),
            "--out",
            out,
        ],
    );
    assert!(
        artifact.join("bundles/operations/bundle.yml").is_file(),
        "the publish did not carry the operations entry"
    );
    let digest = headwater_resolve::release::read(&read(&artifact.join("release.yml")))
        .expect("the published record reads")
        .digest;
    let manifest = read(&artifact.join("package.yml"));
    let version = manifest
        .lines()
        .find_map(|line| line.strip_prefix("version: "))
        .expect("the manifest declares a version")
        .trim();
    let namespace = if overlay.contains(".namespace: ") {
        ""
    } else {
        "  namespace: ACME\n"
    };
    let consumer = root.0.join("consumer");
    write(
        &consumer.join(".headwater/taxonomy.yml"),
        &format!(
            "taxonomy:\n  package: headwater/standard\n  version: {version}\n  digest: {digest}\n  bundles: [{bundles}]\n  overlay: .headwater/overlay.yml\ncorpus:\n  root: docs\n{namespace}"
        ),
    );
    write(&consumer.join(".headwater/overlay.yml"), overlay);
    std::fs::create_dir_all(consumer.join("docs")).expect("the corpus root is made");
    passes(&consumer, &["taxonomy", "vendor", out]);
    passes(&consumer, &["taxonomy", "resolve"]);
    consumer
}

/// One row of the source table in `fixtures/README.md`.
struct Pinned {
    kind: String,
    source: String,
    assembled: String,
    sha256: String,
}

/// The rows of the table whose header opens with `| Kind | Pinned source |`.
fn pinned() -> Vec<Pinned> {
    let page = read(&common::repository().join(ENTRY).join("fixtures/README.md"));
    page.lines()
        .skip_while(|line| !line.starts_with("| Kind | Pinned source |"))
        .skip(2)
        .take_while(|line| line.starts_with('|'))
        .map(|line| {
            let cells: Vec<String> = line
                .trim_matches('|')
                .split('|')
                .map(|cell| cell.trim().trim_matches('`').to_string())
                .collect();
            let [kind, source, assembled, sha256] = cells
                .try_into()
                .unwrap_or_else(|cells| panic!("a row of the source table: {cells:?}"));
            Pinned {
                kind,
                source,
                assembled,
                sha256,
            }
        })
        .collect()
}

/// The page below the front matter of the site generator its authors use. A
/// source that opens with no front matter is a body from its first byte.
fn body(source: &str) -> &str {
    source
        .strip_prefix("---\n")
        .and_then(|rest| rest.split_once("\n---\n"))
        .map_or(source, |(_, body)| body)
}

/// Headwater front matter, then the body of the source.
fn assembled(row: &Pinned, source: &str) -> String {
    let body = body(source);
    let title = body
        .lines()
        .find_map(|line| line.strip_prefix("# "))
        .expect("the source has a title");
    let stem = Path::new(&row.assembled)
        .file_stem()
        .and_then(|stem| stem.to_str())
        .expect("the assembled path names a file");
    let code = match row.kind.as_str() {
        "runbook" => "RUN",
        "playbook" => "PLAY",
        other => panic!("the entry declares no kind {other}"),
    };
    format!(
        "---\nid: OPS-{code}-{stem}\ntitle: \"{title}\"\nstatus: current\nstatus_since: 2027-01-02\nlast_verified: 2027-01-02\nsummary: \"{title}, as its authors published it.\"\n---\n{body}"
    )
}

/// One finding of a run, as `check --format json` writes it.
#[derive(Debug)]
struct Finding {
    rule: String,
    severity: String,
    path: String,
    message: String,
}

fn steps(steps: &[&str]) -> Vec<String> {
    steps.iter().map(|step| step.to_string()).collect()
}

fn findings(document: &str) -> Vec<Finding> {
    let count = json::count(document, &steps(&["findings"])).expect("`findings` is an array");
    (0..count)
        .map(|index| {
            let member = |name: &str| {
                json::field(document, &steps(&["findings", &index.to_string(), name]))
                    .unwrap_or_else(|| panic!("finding {index} has no {name}"))
            };
            Finding {
                rule: member("rule"),
                severity: member("severity"),
                path: member("path"),
                message: member("message"),
            }
        })
        .collect()
}

/// The decisive case. Eight pages from two public repositories type at the kind
/// of their shelf, and the section contracts hold on seven of them with no edit
/// to a body. The eighth is a pointer to another page, and it is refused for
/// each of the four headings that an alert page has.
///
/// Run it with `--nocapture` for the run record that `fixtures/README.md`
/// states.
#[test]
fn the_public_corpus_types_and_only_the_page_with_no_alert_headings_is_refused() {
    let rows = pinned();
    assert_eq!(rows.len(), 8, "the source table of fixtures/README.md");

    let fixtures = common::repository().join(ENTRY).join("fixtures");
    let overlay = read(&fixtures.join("overlay.yml"));
    let root = Root::scratch("operations-corpus");
    let consumer = consumer(&root, "operations", &overlay);
    for row in &rows {
        let bytes = std::fs::read(fixtures.join(&row.source))
            .unwrap_or_else(|error| panic!("{}: {error}", row.source));
        assert_eq!(
            headwater_hash::hex(&bytes),
            row.sha256,
            "{} is not the file that the source table pins",
            row.source
        );
        let source = String::from_utf8(bytes).expect("the source is UTF-8");
        let document = assembled(row, &source);
        assert!(source.ends_with(body(&document)), "{}", row.source);
        write(&consumer.join(&row.assembled), &document);
    }

    // The file names of `sources/` and the table hold the same set, so a page
    // that is vendored and never typed fails here.
    let mut vendored: Vec<String> = ["prometheus-operator", "gitlab"]
        .iter()
        .flat_map(|project| {
            std::fs::read_dir(fixtures.join("sources").join(project))
                .expect("the sources read")
                .map(move |entry| {
                    let name = entry.expect("the entry reads").file_name();
                    format!("sources/{project}/{}", name.to_string_lossy())
                })
        })
        .filter(|path| !path.ends_with("/LICENSE"))
        .collect();
    vendored.sort();
    let mut tabled: Vec<String> = rows.iter().map(|row| row.source.clone()).collect();
    tabled.sort();
    assert_eq!(vendored, tabled);

    let text = passes(&consumer, &["check", "--now", "2027-01-02"]);
    let typed = |kind: &str| {
        let line = text
            .out
            .lines()
            .find_map(|line| line.trim().strip_suffix(&format!(" typed {kind}")))
            .unwrap_or_else(|| panic!("no census row for {kind}\n{}", text.out));
        line.trim().parse::<usize>().expect("a count")
    };
    assert_eq!((typed("playbook"), typed("runbook")), (5, 3));
    for row in &rows {
        let explained = passes(&consumer, &["explain", &row.assembled]);
        assert!(
            explained.out.contains(&format!("\n  kind {}\n", row.kind)),
            "{} is not typed {}\n{}",
            row.assembled,
            row.kind,
            explained.out
        );
    }

    let report = passes(
        &consumer,
        &["check", "--now", "2027-01-02", "--format", "json"],
    );
    let found = findings(&report.out);
    let missing: Vec<&Finding> = found
        .iter()
        .filter(|one| one.rule == "section.required.missing")
        .collect();
    assert_eq!(missing.len(), 4, "{missing:#?}");
    for heading in PLAYBOOK_SECTIONS {
        assert!(
            missing
                .iter()
                .any(|one| one.path == "docs/playbooks/node-raid-disk-failure.md"
                    && one.message.contains(heading)),
            "`{heading}` is not reported as missing\n{missing:#?}"
        );
    }

    let mut counts: BTreeMap<(&str, &str), usize> = BTreeMap::new();
    for one in &found {
        *counts.entry((&one.severity, &one.rule)).or_default() += 1;
    }
    let strict = run(&consumer, &["check", "--now", "2027-01-02", "--strict"]);
    assert_eq!(strict.code, Some(1), "{strict:?}");
    println!(
        "{} documents, {} findings {counts:#?}",
        rows.len(),
        found.len()
    );
    for one in &found {
        println!(
            "{} {} {}: {}",
            one.severity, one.rule, one.path, one.message
        );
    }
}

/// A scaffolded document as an author settles it.
fn settled(text: &str) -> String {
    text.replacen("status: draft\n", "status: current\n", 1)
        .replace(
            headwater_check::placeholder::SECTION_PROMPT,
            "The author wrote this section.",
        )
        .replace(
            headwater_check::placeholder::SCENT_PROMPT,
            "What the author settled",
        )
}

/// An adopter with namespace leaves alone scaffolds a document of each kind,
/// with the headings of its contract in order, and the settled pair reports
/// nothing under a strict run.
#[test]
fn an_adopter_scaffolds_a_runbook_and_a_playbook_from_namespace_leaves_alone() {
    let root = Root::scratch("operations-adopter");
    let consumer = consumer(&root, "operations", OVERLAY);
    for (kind, title, path, id, sections) in [
        (
            "runbook",
            "Rotate the signing key",
            "docs/runbooks/rotate-the-signing-key.md",
            "ACME-RUN-rotate-the-signing-key",
            &["Steps"][..],
        ),
        (
            "playbook",
            "The queue is full",
            "docs/playbooks/the-queue-is-full.md",
            "ACME-PLAY-the-queue-is-full",
            &PLAYBOOK_SECTIONS[..],
        ),
    ] {
        let made = passes(&consumer, &["new", kind, "--title", title]);
        assert!(
            made.out.contains("future_intent"),
            "{kind} does not bind the declarative voice\n{}",
            made.out
        );
        let explained = passes(&consumer, &["explain", path]);
        assert!(
            explained.out.contains("\n  purpose operation, "),
            "{}",
            explained.out
        );
        let at = consumer.join(path);
        let text = read(&at);
        assert!(text.contains(&format!("id: {id}\n")), "{text}");
        let headings: Vec<&str> = text
            .lines()
            .filter_map(|line| line.strip_prefix("## "))
            .collect();
        assert_eq!(headings, sections, "{text}");
        write(&at, &settled(&text));
    }
    let checked = passes(&consumer, &["check", "--strict"]);
    assert!(checked.out.contains("\n  0 findings\n"), "{}", checked.out);
}

/// Criterion 6 of the library index, as an adopter meets it: a selection of
/// every entry resolves. `diataxis-site` holds `purposes.procedure`, which is
/// why this entry names its purpose `operation`.
#[test]
fn the_entry_resolves_beside_every_other_entry() {
    let mut names: Vec<String> = std::fs::read_dir(common::repository().join("docs/taxonomies"))
        .expect("the library reads")
        .map(|entry| entry.expect("the entry reads").path())
        .filter(|path| path.join("bundle.yml").is_file())
        .map(|path| {
            path.file_name()
                .expect("the entry has a name")
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    names.sort();
    for name in ["diataxis-site", "operations"] {
        assert!(names.iter().any(|one| one == name), "{names:?}");
    }
    let root = Root::scratch("operations-beside");
    let consumer = consumer(&root, &names.join(", "), "add: {}\n");
    passes(&consumer, &["taxonomy", "validate"]);
    passes(&consumer, &["check", "--strict"]);
}

/// The overlay that the doctrine prints for the component guide and the host
/// profile, read out of the page and run, so the text cannot go false.
fn doctrine_overlay() -> String {
    let page = read(&common::repository().join(ENTRY).join("doctrine.md"));
    page.split("```yaml\n")
        .skip(1)
        .filter_map(|rest| rest.split_once("```"))
        .map(|(block, _)| block.to_string())
        .find(|block| block.contains("kinds.component_guide:"))
        .expect("the doctrine prints the overlay that declares a component guide")
}

/// The files that `taxonomy audit --json` names as reached by no edge that
/// their scope entry accepts.
fn ungoverned(consumer: &Path) -> Vec<String> {
    let audit = passes(consumer, &["taxonomy", "audit", "--json"]).out;
    let entries = json::count(&audit, &steps(&["scope"])).expect("`scope` is an array");
    let mut paths = Vec::new();
    for entry in 0..entries {
        let entry = entry.to_string();
        let count = json::count(&audit, &steps(&["scope", &entry, "ungoverned"]))
            .expect("`ungoverned` is an array");
        for index in 0..count {
            let at = steps(&["scope", &entry, "ungoverned", &index.to_string()]);
            paths.push(json::field(&audit, &at).expect("a path"));
        }
    }
    paths.sort();
    paths
}

/// An adopter who keeps component guides and host profiles adds the overlay
/// of the doctrine. A component file and a host file that nothing governs are
/// each named, a governed one is not, and a runbook that governs the component
/// file does not settle it, because the entry asks for a guide.
#[test]
fn the_overlay_of_the_doctrine_reports_a_component_and_a_host_that_nothing_describes() {
    let root = Root::scratch("operations-overlay");
    let consumer = consumer(&root, "operations", &doctrine_overlay());
    for file in [
        "components/billing/main.tf",
        "components/search/main.tf",
        "hosts/db-1.yml",
        "hosts/web-1.yml",
    ] {
        write(&consumer.join(file), "x: 1\n");
    }
    passes(
        &consumer,
        &[
            "new",
            "component_guide",
            "--title",
            "Billing",
            "--relates",
            "governs=components/billing/**",
        ],
    );
    passes(
        &consumer,
        &[
            "new",
            "host_profile",
            "--title",
            "db-1",
            "--relates",
            "governs=hosts/db-1.yml",
        ],
    );
    let left = ["components/search/main.tf", "hosts/web-1.yml"];
    assert_eq!(ungoverned(&consumer), left);

    // The same gap as a change meets it, under the control of the base.
    write(
        &consumer.join("change"),
        "headwater change 1\nadded\tcomponents/search/main.tf\nadded\thosts/db-1.yml\nadded\thosts/web-1.yml\n",
    );
    let manifest = consumer.join("change");
    let report = passes(
        &consumer,
        &[
            "check",
            "--format",
            "json",
            "--change",
            manifest.to_str().expect("the path is UTF-8"),
        ],
    );
    let mut added: Vec<String> = findings(&report.out)
        .into_iter()
        .filter(|one| one.rule == "relation.scope.ungoverned")
        .map(|one| one.path)
        .collect();
    added.sort();
    assert_eq!(added, left);

    passes(
        &consumer,
        &[
            "new",
            "runbook",
            "--title",
            "Reindex search",
            "--relates",
            "governs=components/search/**",
        ],
    );
    assert_eq!(ungoverned(&consumer), left);
}
