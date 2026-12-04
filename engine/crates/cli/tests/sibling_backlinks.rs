// SPDX-License-Identifier: Apache-2.0
//! What `headwater explain` in one corpus says about the documents of a
//! sibling corpus that point at it
//! ([#2220](https://github.com/headwater-ai/headwater/issues/2220),
//! [HW-DR-0127](../../../../docs/decisions/0127-a-harvests-entry-reads-a-corpus-in-the-same-repository-live-and-every-corpus-in-a-repository-is-checked-for-an-identifier-clash.md)).
//!
//! Each case builds one scratch git work tree. The corpus that is explained
//! is at `services/b`, in the namespace `BBB`. A tier at `services/<x>`
//! declares one live entry that names `services/b` and holds one document
//! with an edge to `BBB-ADR-0001`. The edge is the tier's. `services/b`
//! declares nothing about the tier, and its check reads nothing of it.
//!
//! Each corpus takes the second package of this repository,
//! `headwater/decision-records`, with its one identifier scheme in a
//! namespace of its own, as the cases of `corpora.rs` do and for their
//! reason. So no two corpora here admit one identifier. The comparison of
//! every corpus in a repository for a clash is another reading with its own
//! rule (#2219), and a case here that held a clash would move the check of
//! `services/b` for a reason that is not the tier's edge.

use std::path::{Path, PathBuf};
use std::process::Command;

fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../..")
        .canonicalize()
        .expect("the repository root resolves")
}

/// Where the package every corpus takes is authored.
const SOURCE: &str = "taxonomy-source/headwater-decision-records";

/// A date that every check of a case runs at, so no case moves with the
/// calendar.
const NOW: &str = "2026-12-04";

/// What a tier's overlay adds: its namespace, one anchor kind for the live
/// source, and one relation to it. The relation declares no inverse, so the
/// far end reads `uses_service of`.
fn tier_overlay(namespace: &str) -> String {
    format!(
        "add:
  identifier_schemes.adr_id.namespace: {namespace}

  anchors.service_in_b: {{resolver: live-b}}

  relations.uses_service:
    family: association
    from: [decision_record]
    to:   [service_in_b]
    cardinality: many
    created_by: author
"
    )
}

/// What the explained corpus's overlay adds: its namespace, and the export
/// that a live entry names.
const B_OVERLAY: &str = "add:
  identifier_schemes.adr_id.namespace: BBB

add_to:

  projections:
    - kind: graph_export
      profile: partner
      format: json
      output: exports/partner.json
      committed: false
      tombstone: counted
";

/// The live entry every tier declares.
const ENTRY: &str =
    "\nharvests:\n  b:\n    corpus: services/b\n    export: partner\n    resolver: live-b\n";

/// One decision record, with one `uses_service` entry for each target.
fn record(id: &str, title: &str, targets: &[&str]) -> String {
    let relations = match targets {
        [] => String::new(),
        targets => format!(
            "relations:\n  uses_service:\n{}",
            targets
                .iter()
                .map(|target| format!("    - {target}\n"))
                .collect::<String>()
        ),
    };
    format!(
        "---\nid: {id}\nstatus: accepted\ndate: 2026-01-15\nsummary: {title}\n{relations}---\n\n# {title}\n\n## Context\n\nThe team needs one answer.\n\n## Decision\n\n{title}.\n\n## Consequences\n\nThe team operates one more service.\n"
    )
}

const B: &str = "services/b";
/// The document of the explained corpus that the tiers point at.
const LEDGER: &str = "BBB-ADR-0001";
/// A second document of it.
const OTHER: &str = "BBB-ADR-0002";
/// The one document of a tier, as a path under the tier's root.
const NOTE: &str = "doc/adr/0001-the-checkout-path.md";

/// A declaration that does not parse. The lock beside it is left as it was.
const UNCLOSED: &str = "taxonomy: [unclosed\n";

/// One scratch tree, with the published package every corpus vendors.
struct Tree {
    at: PathBuf,
    /// The scratch directory that holds the tree and the published package.
    base: PathBuf,
    package: (String, String, String),
}

impl Tree {
    /// A scratch git work tree.
    fn new(label: &str) -> Tree {
        let tree = Tree::bare(label);
        let made = Command::new("git")
            .arg("init")
            .arg("--quiet")
            .arg(&tree.at)
            .output()
            .expect("git runs");
        assert!(made.status.success(), "the work tree is made: {made:?}");
        tree
    }

    /// A scratch directory in no git work tree.
    fn bare(label: &str) -> Tree {
        let base = std::env::temp_dir().join(format!(
            "headwater-cli-sibling-backlinks-{}-{label}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(base.join("tree")).expect("the tree is made");
        let base = base.canonicalize().expect("the tree resolves");

        let source = repository().join(SOURCE);
        let manifest = std::fs::read_to_string(source.join("package.yml"))
            .expect("the package manifest reads");
        let field = |key: &str| {
            manifest
                .lines()
                .find_map(|line| line.strip_prefix(&format!("{key}: ")))
                .unwrap_or_else(|| panic!("the manifest states `{key}`"))
                .trim()
                .to_string()
        };
        let release = base.join("release");
        let published = headwater(
            &repository(),
            &[
                "taxonomy",
                "publish",
                "--from",
                source.to_str().expect("UTF-8"),
                "--out",
                release.to_str().expect("UTF-8"),
            ],
        );
        assert_eq!(published.code, Some(0), "{published:?}");
        let record =
            std::fs::read_to_string(release.join("release.yml")).expect("the release reads");
        let digest = record
            .lines()
            .find_map(|line| line.trim().strip_prefix("digest: "))
            .expect("the release states its digest")
            .trim()
            .to_string();
        Tree {
            at: base.join("tree"),
            base,
            package: (field("package"), field("version"), digest),
        }
    }

    /// One corpus at `at`, with `overlay` as its overlay and `consumer`
    /// appended to its declaration. Vendored and resolved by the binary under
    /// test.
    fn corpus(&self, at: &str, overlay: &str, consumer: &str) {
        let (name, version, digest) = &self.package;
        let root = self.at.join(at);
        self.write(
            &format!("{at}/.headwater/taxonomy.yml"),
            &format!(
                "taxonomy:\n  package: {name}\n  version: {version}\n  digest: {digest}\n  overlay: .headwater/overlay.yml\ncorpus:\n  root: doc\n{consumer}"
            ),
        );
        self.write(&format!("{at}/.headwater/overlay.yml"), overlay);
        std::fs::create_dir_all(root.join("doc")).expect("the corpus root is made");
        let vendored = headwater(
            &root,
            &[
                "taxonomy",
                "vendor",
                self.base.join("release").to_str().expect("UTF-8"),
            ],
        );
        assert_eq!(vendored.code, Some(0), "{vendored:?}");
        let resolved = headwater(&root, &["taxonomy", "resolve"]);
        assert_eq!(resolved.code, Some(0), "`{at}` resolves: {resolved:?}");
    }

    /// The explained corpus at `services/b`, with the `partner` export and
    /// two records.
    fn explained(&self) {
        self.corpus(B, B_OVERLAY, "");
        // The claim of each identifier, so that the check of this corpus is
        // clean and a case can hold it at exit 0.
        for (id, path) in [
            (LEDGER, "doc/adr/0001-the-ledger.md"),
            (OTHER, "doc/adr/0002-the-other.md"),
        ] {
            self.write(
                &format!("{B}/.headwater/ids/adr_id/{id}"),
                &format!("{path}\n"),
            );
        }
        self.write(
            &format!("{B}/doc/adr/0001-the-ledger.md"),
            &record(LEDGER, "The ledger is one service", &[]),
        );
        self.write(
            &format!("{B}/doc/adr/0002-the-other.md"),
            &record(OTHER, "The other service stands alone", &[]),
        );
    }

    /// A tier at `services/<name>` in the namespace `namespace`, with the
    /// live entry that names `services/b` and one record that names
    /// `targets`.
    fn tier(&self, name: &str, namespace: &str, targets: &[&str]) {
        self.corpus(&format!("services/{name}"), &tier_overlay(namespace), ENTRY);
        self.note(name, namespace, targets);
    }

    /// Write the one record of a tier again, with other targets.
    fn note(&self, name: &str, namespace: &str, targets: &[&str]) {
        self.write(
            &format!("services/{name}/{NOTE}"),
            &record(
                &format!("{namespace}-ADR-0001"),
                "The checkout path calls the service beside it",
                targets,
            ),
        );
    }

    fn write(&self, relative: &str, text: &str) {
        let path = self.at.join(relative);
        std::fs::create_dir_all(path.parent().expect("it has a parent"))
            .expect("the directory is made");
        std::fs::write(path, text).expect("the file writes");
    }

    fn read(&self, relative: &str) -> String {
        std::fs::read_to_string(self.at.join(relative)).expect("the file reads")
    }

    /// Run the binary over one corpus of the tree.
    fn run(&self, corpus: &str, arguments: &[&str]) -> Ran {
        headwater(&self.at.join(corpus), arguments)
    }

    /// `headwater explain BBB-ADR-0001` over the explained corpus, as text.
    fn explain(&self) -> Ran {
        self.run(B, &["explain", LEDGER])
    }

    /// The same as JSON, parsed.
    fn explain_json(&self) -> Document {
        let ran = self.run(B, &["explain", LEDGER, "--json"]);
        assert_eq!(ran.code, Some(0), "{ran:?}");
        Document::parse(&ran.out)
    }
}

impl Drop for Tree {
    fn drop(&mut self) {
        if std::env::var_os("HEADWATER_KEEP_LIVE_TREE").is_none() {
            let _ = std::fs::remove_dir_all(&self.base);
        }
    }
}

/// The two streams held apart.
#[derive(Debug)]
struct Ran {
    code: Option<i32>,
    out: String,
    err: String,
}

/// One JSON document, read by path.
struct Document {
    text: String,
    value: headwater_yaml::Value,
}

impl Document {
    fn parse(text: &str) -> Document {
        Document {
            text: text.to_string(),
            value: headwater_yaml::load(text)
                .unwrap_or_else(|_| panic!("the document parses: {text}"))
                .value,
        }
    }

    fn at(&self, path: &[&str]) -> Option<&headwater_yaml::Value> {
        let mut value = &self.value;
        for key in path {
            value = match value {
                headwater_yaml::Value::Map(map) => &map.get(key)?.value,
                headwater_yaml::Value::Seq(items) => &items.get(key.parse::<usize>().ok()?)?.value,
                headwater_yaml::Value::Scalar(_) => return None,
            };
        }
        Some(value)
    }

    /// The scalar at a path, and `None` where the path leads nowhere.
    fn text(&self, path: &[&str]) -> Option<String> {
        self.at(path)
            .and_then(|value| value.as_scalar())
            .map(|scalar| scalar.text.clone())
    }

    /// The length of the list at a path, and `None` where no list is there.
    fn len(&self, path: &[&str]) -> Option<usize> {
        match self.at(path)? {
            headwater_yaml::Value::Seq(items) => Some(items.len()),
            _ => None,
        }
    }
}

/// Run the binary over one root.
fn headwater(root: &Path, arguments: &[&str]) -> Ran {
    let output = Command::new(env!("CARGO_BIN_EXE_headwater"))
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

/// The decisive fixture. The defect has two faces: an author changes a
/// document of B with no word that a document of A points at it, and an
/// author is told "nobody points here" when A was simply not read. So one
/// case holds both. `explain` in B names A by its path from the git top
/// level, and the document of A by path and identifier, with the relation as
/// an inbound edge is named. Then A stops reading, in each of two ways, and
/// `explain` still exits 0, names A, says why, and never answers the empty
/// list.
#[test]
fn explain_in_b_names_the_document_of_a_that_points_at_it_and_says_so_when_a_does_not_read() {
    let tree = Tree::new("decisive");
    tree.explained();
    tree.tier("a", "AAA", &[LEDGER]);

    // Step 1: the backlink is shown, as text and as JSON.
    let text = tree.explain();
    assert_eq!(text.code, Some(0), "{text:?}");
    assert!(
        text.out.contains("  sibling corpus services/a\n"),
        "the sibling is named by its path from the top level: {text:?}"
    );
    assert!(
        text.out
            .contains("    from doc/adr/0001-the-checkout-path.md (AAA-ADR-0001) uses_service of"),
        "the document of the sibling, by path and identifier: {text:?}"
    );
    let json = tree.explain_json();
    assert_eq!(
        json.text(&["version"]).as_deref(),
        Some("1.4"),
        "{}",
        json.text
    );
    assert_eq!(json.len(&["siblings"]), Some(1), "{}", json.text);
    assert_eq!(
        json.text(&["siblings", "0", "corpus"]).as_deref(),
        Some("services/a"),
        "{}",
        json.text
    );
    assert_eq!(
        json.len(&["siblings", "0", "inbound"]),
        Some(1),
        "{}",
        json.text
    );
    let edge = ["siblings", "0", "inbound", "0"];
    assert_eq!(
        json.text(&[edge.as_slice(), &["relation"]].concat())
            .as_deref(),
        Some("uses_service of"),
        "{}",
        json.text
    );
    assert_eq!(
        json.text(&[edge.as_slice(), &["pointer", "path"]].concat())
            .as_deref(),
        Some(NOTE),
        "{}",
        json.text
    );
    assert_eq!(
        json.text(&[edge.as_slice(), &["pointer", "id"]].concat())
            .as_deref(),
        Some("AAA-ADR-0001"),
        "{}",
        json.text
    );
    assert!(
        json.at(&["siblings", "0", "unread"]).is_none(),
        "{}",
        json.text
    );

    // Step 2: the sibling's declaration does not read, and its lock is as it
    // was. Nothing can say that this sibling points nowhere, so it is named.
    let declaration = tree.read("services/a/.headwater/taxonomy.yml");
    tree.write("services/a/.headwater/taxonomy.yml", UNCLOSED);
    let text = tree.explain();
    assert_eq!(text.code, Some(0), "{text:?}");
    let folded = text.out.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(
        folded.contains(
            "sibling corpus services/a: its inbound edges could not be read, because its \
             declaration does not read: services/a/.headwater/taxonomy.yml"
        ),
        "{text:?}"
    );
    assert!(!text.out.contains("checkout-path.md"), "{text:?}");
    assert!(
        text.err.is_empty(),
        "the notice is part of the answer, not a warning: {text:?}"
    );
    let json = tree.explain_json();
    assert_eq!(
        json.len(&["siblings"]),
        Some(1),
        "never the empty list: {}",
        json.text
    );
    assert_eq!(
        json.text(&["siblings", "0", "corpus"]).as_deref(),
        Some("services/a")
    );
    assert!(
        json.text(&["siblings", "0", "unread"])
            .is_some_and(|reason| reason.starts_with("its declaration does not read: ")),
        "{}",
        json.text
    );
    assert!(
        json.at(&["siblings", "0", "inbound"]).is_none(),
        "{}",
        json.text
    );

    // Step 3: the declaration reads again and the sibling does not load: its
    // lock is cut short. The live entry still names this corpus, so the
    // sibling holds edges that nobody can list.
    tree.write("services/a/.headwater/taxonomy.yml", &declaration);
    let lock = tree.read("services/a/.headwater/taxonomy.lock");
    tree.write(
        "services/a/.headwater/taxonomy.lock",
        &lock[..lock.len() / 2],
    );
    let text = tree.explain();
    assert_eq!(text.code, Some(0), "{text:?}");
    let folded = text.out.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(
        folded.contains(
            "sibling corpus services/a: its inbound edges could not be read, because the \
             corpus did not load: "
        ),
        "{text:?}"
    );
    assert!(
        text.err.is_empty(),
        "the notice is part of the answer, not a warning: {text:?}"
    );
    let json = tree.explain_json();
    assert_eq!(
        json.len(&["siblings"]),
        Some(1),
        "never the empty list: {}",
        json.text
    );
    assert!(
        json.text(&["siblings", "0", "unread"])
            .is_some_and(|reason| reason.starts_with("the corpus did not load: ")),
        "{}",
        json.text
    );
}

/// Two tiers point at one document, and one of them does not read. The
/// answer holds both, in the order of their paths: the one that reads with
/// its edge, and the one that does not with its reason. A tier whose document
/// names another identifier of B, and a tier with no edge, are read and are
/// not listed.
#[test]
fn each_sibling_answers_for_itself_and_a_sibling_with_no_edge_here_is_not_listed() {
    let tree = Tree::new("several");
    tree.explained();
    tree.tier("a", "AAA", &[LEDGER]);
    tree.tier("c", "CCC", &[LEDGER]);
    tree.tier("d", "DDD", &[OTHER]);
    tree.tier("e", "EEE", &[]);

    let json = tree.explain_json();
    assert_eq!(json.len(&["siblings"]), Some(2), "{}", json.text);
    assert_eq!(
        json.text(&["siblings", "0", "corpus"]).as_deref(),
        Some("services/a")
    );
    assert_eq!(
        json.text(&["siblings", "1", "corpus"]).as_deref(),
        Some("services/c")
    );
    assert_eq!(
        json.text(&["siblings", "1", "inbound", "0", "pointer", "id"])
            .as_deref(),
        Some("CCC-ADR-0001"),
        "{}",
        json.text
    );

    // The other document of B is pointed at by `services/d` alone.
    let other = Document::parse(&tree.run(B, &["explain", OTHER, "--json"]).out);
    assert_eq!(other.len(&["siblings"]), Some(1), "{}", other.text);
    assert_eq!(
        other.text(&["siblings", "0", "corpus"]).as_deref(),
        Some("services/d")
    );

    tree.write("services/c/.headwater/taxonomy.yml", UNCLOSED);
    let json = tree.explain_json();
    assert_eq!(json.len(&["siblings"]), Some(2), "{}", json.text);
    assert_eq!(
        json.len(&["siblings", "0", "inbound"]),
        Some(1),
        "{}",
        json.text
    );
    assert_eq!(
        json.text(&["siblings", "1", "corpus"]).as_deref(),
        Some("services/c")
    );
    assert!(
        json.text(&["siblings", "1", "unread"]).is_some(),
        "{}",
        json.text
    );
}

/// The edge is the sibling's and it is displayed only: `headwater check` in B
/// gives the same findings and the same exit status whatever A is. Four
/// states: A healthy with its edge, A with the edge removed, A with a
/// declaration that does not read, and A absent.
///
/// The schemes of A and B are disjoint in what each adds. The comparison of
/// every corpus in a repository for an identifier clash is another reading,
/// with its own rule and its own cases (#2219).
#[test]
fn check_in_b_gives_one_result_whatever_the_sibling_is() {
    let tree = Tree::new("check");
    tree.explained();
    tree.tier("a", "AAA", &[LEDGER]);
    // One member of the report moves with the sibling and is no finding: the
    // count of documents in the read set, because the search of #2219 joins
    // the lock of each other corpus to it. So that count is 10 with the
    // sibling and 9 without it, and the comparison leaves the line out.
    let check = || {
        let ran = tree.run(B, &["check", "--strict", "--no-cache", "--now", NOW]);
        let (kept, read_set): (Vec<&str>, Vec<&str>) = ran
            .out
            .lines()
            .partition(|line| !line.contains(" documents in the read set"));
        assert_eq!(read_set.len(), 1, "{ran:?}");
        (ran.code, kept.join("\n"))
    };

    let healthy = check();
    assert_eq!(healthy.0, Some(0), "the check of B is clean: {}", healthy.1);
    // The state is the one `explain` reports a backlink in, so the comparison
    // below is over a sibling that does point here.
    assert_eq!(tree.explain_json().len(&["siblings"]), Some(1));

    tree.note("a", "AAA", &[]);
    assert_eq!(tree.explain_json().len(&["siblings"]), Some(0));
    assert_eq!(check(), healthy, "with the edge removed");

    tree.write("services/a/.headwater/taxonomy.yml", UNCLOSED);
    assert_eq!(check(), healthy, "with a sibling that does not read");

    std::fs::remove_dir_all(tree.at.join("services/a")).expect("the sibling leaves");
    assert_eq!(check(), healthy, "with no sibling");
}

/// A corpus outside the found set has no siblings and reads nothing outside
/// its root. Two such corpora: one that git ignores, and one in no git work
/// tree. The proof that nothing was read is that a sibling whose declaration
/// does not read gives no notice, where the decisive fixture shows that a
/// read of it does.
#[test]
fn a_corpus_git_ignores_or_in_no_work_tree_has_no_siblings_and_reads_none() {
    let ignored = Tree::new("ignored");
    ignored.explained();
    ignored.tier("a", "AAA", &[LEDGER]);
    ignored.write(".gitignore", "/services/b/\n");
    let bare = Tree::bare("bare");
    bare.explained();
    bare.tier("a", "AAA", &[LEDGER]);

    for tree in [&ignored, &bare] {
        for broken in [false, true] {
            if broken {
                tree.write("services/a/.headwater/taxonomy.yml", UNCLOSED);
            }
            let json = tree.explain_json();
            assert_eq!(json.len(&["siblings"]), Some(0), "{}", json.text);
            let text = tree.explain();
            assert_eq!(text.code, Some(0), "{text:?}");
            assert!(!text.out.contains("sibling corpus"), "{text:?}");
        }
    }
}

/// `siblings` is written on every document answer of the CLI, empty or not,
/// and never on the answer for a code file. `--paths-at-most` changes nothing
/// in it. This repository is the corpus: a decision record is a document, and
/// a source file of the engine is a code file that documents govern.
#[test]
fn siblings_is_on_every_document_answer_and_never_on_the_code_file_answer() {
    let repository = repository();
    let run = |arguments: &[&str]| -> Document {
        let output = Command::new(env!("CARGO_BIN_EXE_headwater"))
            .args(arguments)
            .arg("--root")
            .arg(&repository)
            .output()
            .expect("the binary runs");
        assert!(output.status.success(), "{output:?}");
        Document::parse(&String::from_utf8_lossy(&output.stdout))
    };
    let document = run(&["explain", "HW-DR-0127", "--json"]);
    assert_eq!(document.len(&["siblings"]), Some(0), "{}", document.text);
    let bounded = run(&["explain", "HW-DR-0127", "--json", "--paths-at-most", "1"]);
    assert_eq!(bounded.len(&["siblings"]), Some(0), "{}", bounded.text);

    let code = run(&["explain", "engine/crates/query/src/explain.rs", "--json"]);
    assert!(code.at(&["pointers"]).is_some(), "{}", code.text);
    assert!(code.at(&["siblings"]).is_none(), "{}", code.text);
}

/// A corpus that the repository skips is never read for backlinks. The skip
/// list is the one in `.headwater/corpora.yml` at the git top level, which
/// the search of #2219 reads and this verb does not. The sibling here does
/// not read, so a read of it would name it as unread, as the first half of
/// the case shows. With the sibling skipped, the answer is the empty list and
/// no notice. A skip entry that only opens the sibling's name skips nothing.
#[test]
fn a_sibling_that_the_repository_skips_is_never_read() {
    let tree = Tree::new("skipped");
    tree.explained();
    tree.tier("a", "AAA", &[LEDGER]);
    tree.write("services/a/.headwater/taxonomy.yml", UNCLOSED);

    let read = tree.explain_json();
    assert!(
        read.text(&["siblings", "0", "unread"]).is_some(),
        "with no skip list the sibling is read, and named: {}",
        read.text
    );

    tree.write(".headwater/corpora.yml", "skip:\n  - services/a\n");
    let skipped = tree.explain_json();
    assert_eq!(skipped.len(&["siblings"]), Some(0), "{}", skipped.text);
    let text = tree.explain();
    assert_eq!(text.code, Some(0), "{text:?}");
    assert!(!text.out.contains("sibling corpus"), "{text:?}");

    tree.write(
        ".headwater/corpora.yml",
        "skip:\n  - services/ab\n  - service\n",
    );
    let near = tree.explain_json();
    assert!(
        near.text(&["siblings", "0", "unread"]).is_some(),
        "an entry that names another path skips nothing: {}",
        near.text
    );

    // The explained corpus is skipped itself: it has no siblings, and the
    // sibling that does not read is not named.
    tree.write(".headwater/corpora.yml", "skip:\n  - services/b\n");
    let outside = tree.explain_json();
    assert_eq!(outside.len(&["siblings"]), Some(0), "{}", outside.text);
}

/// A pinned entry gives no backlink. An entry with `at` names a file and not
/// a corpus, and nothing says that the file is an export of `services/b`. The
/// tier here holds B's own export under a pin, and its record binds to
/// `BBB-ADR-0001` through it. `explain` in B lists no sibling, and it does not
/// load the tier: the tier's lock is then cut short, and no notice names it.
#[test]
fn a_tier_that_pins_an_export_of_b_gives_no_backlink() {
    let tree = Tree::new("pinned");
    tree.explained();
    let export = tree.run(B, &["export", "--format", "json", "--profile", "partner"]);
    assert_eq!(export.code, Some(0), "{export:?}");
    tree.write("services/p/imports/b.json", &export.out);
    let digest = headwater_hash::digest(export.out.as_bytes());
    tree.corpus(
        "services/p",
        &tier_overlay("PPP"),
        &format!(
            "\nharvests:\n  b:\n    at: imports/b.json\n    digest: {digest}\n    channel: copied by hand for this case\n    resolver: live-b\n"
        ),
    );
    tree.note("p", "PPP", &[LEDGER]);

    // The edge binds in the tier, through the pin.
    let bound = tree.run(
        "services/p",
        &["check", "--strict", "--no-cache", "--now", NOW],
    );
    assert!(
        bound
            .out
            .contains("1 service_in_b `BBB-ADR-0001` via live-b")
            && !bound.out.contains("relation.target.unresolved:"),
        "the tier's edge binds through the pinned export: {bound:?}"
    );
    let tier = Document::parse(
        &tree
            .run("services/p", &["explain", "PPP-ADR-0001", "--json"])
            .out,
    );
    assert_eq!(
        tier.text(&["related", "0", "target"]).as_deref(),
        Some(LEDGER),
        "{}",
        tier.text
    );

    let json = tree.explain_json();
    assert_eq!(json.len(&["siblings"]), Some(0), "{}", json.text);

    let lock = tree.read("services/p/.headwater/taxonomy.lock");
    tree.write(
        "services/p/.headwater/taxonomy.lock",
        &lock[..lock.len() / 2],
    );
    let json = tree.explain_json();
    assert_eq!(
        json.len(&["siblings"]),
        Some(0),
        "the tier is not loaded, so nothing names it: {}",
        json.text
    );
}

/// An edge counts only through the resolver of a live entry that names this
/// corpus. The tier here declares that live entry, and it also holds B's
/// export under a pin with a resolver of its own. Its one record points at
/// `BBB-ADR-0001` through the pin alone. The tier is loaded, because its live
/// entry names B, and the edge is in its graph, and it is no backlink.
#[test]
fn an_edge_through_another_resolver_of_a_tier_that_names_b_is_no_backlink() {
    let tree = Tree::new("resolver");
    tree.explained();
    let export = tree.run(B, &["export", "--format", "json", "--profile", "partner"]);
    assert_eq!(export.code, Some(0), "{export:?}");
    tree.write("services/q/imports/b.json", &export.out);
    let digest = headwater_hash::digest(export.out.as_bytes());
    let overlay = format!(
        "{}
  anchors.copy_of_b: {{resolver: pin-b}}

  relations.uses_copy:
    family: association
    from: [decision_record]
    to:   [copy_of_b]
    cardinality: many
    created_by: author
",
        tier_overlay("QQQ").trim_end()
    );
    tree.corpus(
        "services/q",
        &overlay,
        &format!(
            "{ENTRY}  held:\n    at: imports/b.json\n    digest: {digest}\n    channel: copied by hand for this case\n    resolver: pin-b\n"
        ),
    );
    let through = |relation: &str| {
        tree.write(
            &format!("services/q/{NOTE}"),
            &record(
                "QQQ-ADR-0001",
                "The checkout path calls the service beside it",
                &[LEDGER],
            )
            .replace("uses_service", relation),
        );
    };

    through("uses_copy");
    let tier = Document::parse(
        &tree
            .run("services/q", &["explain", "QQQ-ADR-0001", "--json"])
            .out,
    );
    assert_eq!(
        tier.text(&["related", "0", "target"]).as_deref(),
        Some(LEDGER),
        "the tier holds the edge: {}",
        tier.text
    );
    let json = tree.explain_json();
    assert_eq!(json.len(&["siblings"]), Some(0), "{}", json.text);

    // The same record through the live entry is one, so the tier was read.
    through("uses_service");
    let json = tree.explain_json();
    assert_eq!(json.len(&["siblings"]), Some(1), "{}", json.text);
    assert_eq!(
        json.text(&["siblings", "0", "corpus"]).as_deref(),
        Some("services/q"),
        "{}",
        json.text
    );
}

/// A live entry that names another corpus gives no backlink here. The tier
/// `services/d` reads `services/a` live, under the resolver name that
/// `services/a` uses for B, and its record names `BBB-ADR-0001`. Nothing of
/// it names `services/b`, so it is not loaded: its lock is then cut short,
/// and no notice names it.
#[test]
fn a_live_entry_that_names_another_corpus_gives_no_backlink() {
    let tree = Tree::new("elsewhere");
    tree.explained();
    tree.tier("a", "AAA", &[LEDGER]);
    tree.corpus(
        "services/d",
        &tier_overlay("DDD"),
        "\nharvests:\n  a:\n    corpus: services/a\n    export: partner\n    resolver: live-b\n",
    );
    tree.note("d", "DDD", &[LEDGER]);

    let listed = |when: &str| {
        let json = tree.explain_json();
        assert_eq!(json.len(&["siblings"]), Some(1), "{when}: {}", json.text);
        assert_eq!(
            json.text(&["siblings", "0", "corpus"]).as_deref(),
            Some("services/a"),
            "{when}: {}",
            json.text
        );
        assert_eq!(
            json.len(&["siblings", "0", "inbound"]),
            Some(1),
            "{when}: {}",
            json.text
        );
    };
    listed("the other tier reads");
    let lock = tree.read("services/d/.headwater/taxonomy.lock");
    tree.write(
        "services/d/.headwater/taxonomy.lock",
        &lock[..lock.len() / 2],
    );
    listed("the other tier does not load");
}

/// A document with no identifier is the target of no edge of a sibling, so
/// the reader answers the empty list for it and starts no search. The sibling
/// here does not read, and with an identifier the same call names it.
#[test]
fn a_document_with_no_identifier_starts_no_search_and_reads_no_sibling() {
    let tree = Tree::new("unnamed");
    tree.explained();
    tree.tier("a", "AAA", &[LEDGER]);
    tree.write("services/a/.headwater/taxonomy.yml", UNCLOSED);
    let root = tree.at.join(B);
    let session = headwater_api::Session::open(&root).expect("the corpus loads");

    let before = headwater_api::corpora::searches();
    let unnamed = headwater_api::backlinks::siblings(&root, &session.bound.taxonomy, None);
    assert!(unnamed.is_empty(), "{unnamed:?}");
    assert_eq!(
        headwater_api::corpora::searches(),
        before,
        "no identifier, so no search"
    );

    let named = headwater_api::backlinks::siblings(&root, &session.bound.taxonomy, Some(LEDGER));
    assert_eq!(named.len(), 1, "{named:?}");
    assert_eq!(named[0].corpus, "services/a");
    assert!(
        matches!(named[0].edges, headwater_query::SiblingEdges::Unread(_)),
        "{named:?}"
    );
    assert_eq!(
        headwater_api::corpora::searches(),
        before + 1,
        "one search for a document with an identifier"
    );
}

/// A record of a sibling can write the inverse name of a relation. Then it is
/// the target of that relation, and the explained document is its source, so
/// the line names the relation itself and not "`serves` of". The tier here
/// declares `serves` from the anchor kind to its records, with the inverse
/// `served_by`, and its one record writes `served_by`.
#[test]
fn a_sibling_record_that_writes_an_inverse_name_reads_as_the_relation_it_names() {
    let tree = Tree::new("inverse");
    tree.explained();
    let overlay = format!(
        "{}
  relations.serves:
    family: association
    from: [service_in_b]
    to:   [decision_record]
    inverse: served_by
    cardinality: many
    created_by: author
",
        tier_overlay("AAA")
    );
    tree.corpus("services/a", &overlay, ENTRY);
    tree.write(
        &format!("services/a/{NOTE}"),
        &record(
            "AAA-ADR-0001",
            "The checkout path calls the service beside it",
            &[],
        )
        .replacen(
            "---\n\n#",
            &format!("relations:\n  served_by:\n    - {LEDGER}\n---\n\n#"),
            1,
        ),
    );

    let json = tree.explain_json();
    assert_eq!(json.len(&["siblings"]), Some(1), "{}", json.text);
    let edge = ["siblings", "0", "inbound", "0"];
    assert_eq!(
        json.text(&[edge.as_slice(), &["relation"]].concat())
            .as_deref(),
        Some("serves"),
        "the explained document is the source of `serves`: {}",
        json.text
    );
    assert_eq!(
        json.text(&[edge.as_slice(), &["pointer", "id"]].concat())
            .as_deref(),
        Some("AAA-ADR-0001"),
        "{}",
        json.text
    );
}

/// A record that names one identifier twice under one relation is one line
/// of the answer, not two.
#[test]
fn a_sibling_record_that_names_one_identifier_twice_is_listed_once() {
    let tree = Tree::new("twice");
    tree.explained();
    tree.tier("a", "AAA", &[LEDGER, LEDGER]);

    let json = tree.explain_json();
    assert_eq!(json.len(&["siblings"]), Some(1), "{}", json.text);
    assert_eq!(
        json.len(&["siblings", "0", "inbound"]),
        Some(1),
        "one document and one relation are one line: {}",
        json.text
    );
}

/// A live entry whose `corpus` climbs out of the git top level names no
/// corpus of this repository, even where the path it spells comes back to
/// the explained corpus. The tier here spells `../tree/services/b`, which
/// is `services/b` by another road. The reader skips the entry before it
/// loads anything, so the tier is not listed, either with an edge or as
/// unread.
#[test]
fn a_live_entry_that_climbs_out_of_the_top_level_gives_no_backlink() {
    let tree = Tree::new("climbs");
    tree.explained();
    tree.tier("a", "AAA", &[LEDGER]);
    let declaration = tree.read("services/a/.headwater/taxonomy.yml");
    let climbed = declaration.replace("corpus: services/b", "corpus: ../tree/services/b");
    assert_ne!(climbed, declaration, "the entry is rewritten");
    tree.write("services/a/.headwater/taxonomy.yml", &climbed);
    assert!(
        tree.at.join("../tree/services/b").canonicalize().ok()
            == tree.at.join(B).canonicalize().ok(),
        "the climbing path comes back to the explained corpus"
    );

    let json = tree.explain_json();
    assert_eq!(
        json.len(&["siblings"]),
        Some(0),
        "an entry outside the top level names no sibling: {}",
        json.text
    );

    // The tier is not loaded either. A loaded tier binds no edge through
    // such an entry, so the answer above cannot tell; a tier that does not
    // load would be named as unread, and it is not.
    let lock = tree.read("services/a/.headwater/taxonomy.lock");
    tree.write(
        "services/a/.headwater/taxonomy.lock",
        &lock[..lock.len() / 2],
    );
    let json = tree.explain_json();
    assert_eq!(
        json.len(&["siblings"]),
        Some(0),
        "the tier is not loaded, so nothing names it: {}",
        json.text
    );
}

/// Where the sibling's relation declares an inverse, the far end reads as
/// that name and not as "`uses_service` of". The tier here gives
/// `uses_service` the inverse `used_by_tier`, and its record writes
/// `uses_service` as before.
#[test]
fn a_sibling_relation_that_declares_an_inverse_reads_as_that_inverse() {
    let tree = Tree::new("declared-inverse");
    tree.explained();
    let overlay = tier_overlay("AAA").replace(
        "    created_by: author\n",
        "    inverse: used_by_tier\n    created_by: author\n",
    );
    assert_ne!(overlay, tier_overlay("AAA"), "the inverse is declared");
    tree.corpus("services/a", &overlay, ENTRY);
    tree.note("a", "AAA", &[LEDGER]);

    let json = tree.explain_json();
    assert_eq!(json.len(&["siblings"]), Some(1), "{}", json.text);
    assert_eq!(
        json.text(&["siblings", "0", "inbound", "0", "relation"])
            .as_deref(),
        Some("used_by_tier"),
        "the declared inverse names the far end: {}",
        json.text
    );
}

/// The edges of one sibling are in the order of the document path, and the
/// relation orders only the edges of one document. The tier here has two
/// records: `0001` reads as `uses_service of`, and `0002` reads as
/// `serves`, which sorts first by relation. So the path order and the
/// relation order disagree, and the answer follows the path.
#[test]
fn the_edges_of_one_sibling_are_in_the_order_of_the_document_path() {
    let tree = Tree::new("edge-order");
    tree.explained();
    let overlay = format!(
        "{}
  relations.serves:
    family: association
    from: [service_in_b]
    to:   [decision_record]
    inverse: served_by
    cardinality: many
    created_by: author
",
        tier_overlay("AAA")
    );
    tree.corpus("services/a", &overlay, ENTRY);
    tree.note("a", "AAA", &[LEDGER]);
    tree.write(
        "services/a/doc/adr/0002-the-payment-path.md",
        &record(
            "AAA-ADR-0002",
            "The payment path is served by the ledger",
            &[],
        )
        .replacen(
            "---\n\n#",
            &format!("relations:\n  served_by:\n    - {LEDGER}\n---\n\n#"),
            1,
        ),
    );

    let json = tree.explain_json();
    assert_eq!(
        json.len(&["siblings", "0", "inbound"]),
        Some(2),
        "{}",
        json.text
    );
    for (at, id, relation) in [
        ("0", "AAA-ADR-0001", "uses_service of"),
        ("1", "AAA-ADR-0002", "serves"),
    ] {
        let edge = ["siblings", "0", "inbound", at];
        assert_eq!(
            json.text(&[edge.as_slice(), &["pointer", "id"]].concat())
                .as_deref(),
            Some(id),
            "edge {at} is the record of the lower path: {}",
            json.text
        );
        assert_eq!(
            json.text(&[edge.as_slice(), &["relation"]].concat())
                .as_deref(),
            Some(relation),
            "{}",
            json.text
        );
    }
}

/// A sibling corpus at the git top level itself is a sibling like any
/// other, named `.`. The tier here is the corpus of the whole repository,
/// with its documents under `doc`, and `services/b` is beside them.
#[test]
fn a_sibling_at_the_top_level_is_named_dot_and_read() {
    let tree = Tree::new("top-level");
    tree.explained();
    tree.corpus(".", &tier_overlay("AAA"), ENTRY);
    tree.write(
        NOTE,
        &record(
            "AAA-ADR-0001",
            "The checkout path calls the service beside it",
            &[LEDGER],
        ),
    );

    let json = tree.explain_json();
    assert_eq!(json.len(&["siblings"]), Some(1), "{}", json.text);
    assert_eq!(
        json.text(&["siblings", "0", "corpus"]).as_deref(),
        Some("."),
        "{}",
        json.text
    );
    assert_eq!(
        json.text(&["siblings", "0", "inbound", "0", "pointer", "id"])
            .as_deref(),
        Some("AAA-ADR-0001"),
        "{}",
        json.text
    );
}
