// SPDX-License-Identifier: Apache-2.0
//! What `headwater explain` in one corpus says about the documents of a
//! sibling corpus that point at it
//! ([#2220](https://github.com/headwater-ai/headwater/issues/2220),
//! [HW-DR-0127](../../../../docs/decisions/0127-a-harvests-entry-reads-a-corpus-in-the-same-repository-live-and-every-corpus-in-a-repository-is-checked-for-an-identifier-clash.md)).
//!
//! Each case builds one scratch git work tree. The corpus that is explained
//! is at `services/b`, in the namespace `BB`. A tier at `services/<x>`
//! declares one live entry that names `services/b` and holds one document
//! with an edge to `BB-SVC-ledger`. The edge is the tier's. `services/b`
//! declares nothing about the tier, and its check reads nothing of it.
//!
//! The tree helpers are copied from `harvest_live.rs`, which holds the other
//! direction of the same entry and which this change leaves as it was.

use std::path::{Path, PathBuf};
use std::process::Command;

fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../..")
        .canonicalize()
        .expect("the repository root resolves")
}

/// What a tier's overlay adds: a kind on one shelf in the tier's own
/// namespace, one anchor kind for the live source, and one relation to it.
/// The relation declares no inverse, so the far end reads `uses_service of`.
fn tier_declared(namespace: &str) -> String {
    format!(
        "
  identifier_schemes.solution_note_id:
    pattern: \"{{namespace}}-SOL-{{slug}}\"
    namespace: {namespace}
    allocation: minted-once

  kinds.solution_note:
    is_a: governed_document
    purpose: rationale
    voice: declarative
    lifecycle: standard
    language: ste_house
    identifier: {{scheme: solution_note_id}}

  shelves.solution_notes:
    title: The solution notes
    path: docs/solution/*.md
    homogeneous: true
    kind: solution_note

  anchors.service_in_b: {{resolver: live-b}}

  relations.uses_service:
    family: association
    from: [solution_note]
    to:   [service_in_b]
    cardinality: many
    created_by: author
"
    )
}

/// What the explained corpus's overlay adds: one scheme in its own namespace
/// and a kind on one shelf.
const B_DECLARED: &str = "
  identifier_schemes.service_note_id:
    pattern: \"{namespace}-SVC-{slug}\"
    namespace: BB
    allocation: minted-once

  kinds.service_note:
    is_a: governed_document
    purpose: rationale
    voice: declarative
    lifecycle: standard
    language: ste_house
    identifier: {scheme: service_note_id}

  shelves.service_notes:
    title: The service notes
    path: docs/services/*.md
    homogeneous: true
    kind: service_note
";

/// The export the explained corpus declares, which a live entry names.
const PARTNER: &str = "    - kind: graph_export\n      profile: partner\n      format: json\n      output: exports/partner.json\n      committed: false\n      filter: {exclude: {status: [draft]}}\n      tombstone: counted\n\n";

/// The live entry every tier declares.
const ENTRY: &str =
    "\nharvests:\n  b:\n    corpus: services/b\n    export: partner\n    resolver: live-b\n";

/// One document of a tier, with one `uses_service` entry for each target.
fn solution(namespace: &str, targets: &[&str]) -> String {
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
        "---\nid: {namespace}-SOL-checkout\ntitle: The checkout path\nsummary: The checkout path calls the services of the corpus beside it.\nstatus: current\nstatus_since: 2026-09-01\nlast_verified: 2026-09-01\n{relations}---\n\n# The checkout path\n\nThe checkout path calls each service.\n"
    )
}

/// One document of the explained corpus.
fn service(id: &str) -> String {
    format!(
        "---\nid: {id}\ntitle: The service {id}\nsummary: The service {id} answers one call.\nstatus: current\nstatus_since: 2026-09-01\nlast_verified: 2026-09-01\n---\n\n# The service {id}\n\nThis service answers one call.\n"
    )
}

const B: &str = "services/b";
const LEDGER: &str = "BB-SVC-ledger";

/// A declaration that does not parse. The lock beside it is left as it was.
const UNCLOSED: &str = "package: [unclosed\n";

/// One scratch git work tree.
struct Tree {
    at: PathBuf,
}

impl Tree {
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
        let at = std::env::temp_dir().join(format!(
            "headwater-cli-sibling-backlinks-{}-{label}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&at);
        std::fs::create_dir_all(&at).expect("the tree is made");
        Tree {
            at: at.canonicalize().expect("the tree resolves"),
        }
    }

    /// One corpus under the tree: this repository's package and overlay, what
    /// `declared` adds to the overlay, what `projections` appends to its
    /// projections, and what `consumer` appends to the declaration. Resolved
    /// by the binary under test.
    fn corpus(&self, at: &str, declared: &str, projections: &str, consumer: &str) {
        let repository = repository();
        copy(
            &repository.join(headwater_resolve::package::PACKAGES),
            &self.at.join(at).join(headwater_resolve::package::PACKAGES),
        );
        copy(
            &repository.join("docs/taxonomies"),
            &self.at.join(at).join("docs/taxonomies"),
        );
        let overlay = std::fs::read_to_string(repository.join(".headwater/overlay.yml"))
            .expect("the overlay reads");
        let appended = "\nadd_to:\n\n  projections:\n";
        assert!(
            overlay.contains("\nadd:\n") && overlay.matches(appended).count() == 1,
            "the overlay opens its additions with `add:` and appends to its projections once"
        );
        self.write(
            &format!("{at}/.headwater/overlay.yml"),
            &overlay
                .replacen("\nadd:\n", &format!("\nadd:\n{declared}\n"), 1)
                .replacen(appended, &format!("{appended}{projections}"), 1),
        );
        // The files this repository's language regime names outside the corpus
        // root, and one entry under each pattern of its governed scope, for
        // the reasons `harvest.rs` gives.
        for stub in [
            "README.md",
            ".github/CONTRIBUTING.md",
            ".github/ISSUE_TEMPLATE/issue.md",
            ".github/SECURITY.md",
        ] {
            self.write(
                &format!("{at}/{stub}"),
                "# Scratch\n\nThis file is a stub.\n",
            );
        }
        for stub in [
            "engine/crates/stub/src/lib.rs",
            "engine/crates/cli/harness/stub",
            ".githooks/stub",
            ".claude/hooks/stub",
            ".claude/agents/stub",
            ".claude/skills/stub",
            "tools/stub",
            "site/stub",
        ] {
            self.write(&format!("{at}/{stub}"), "");
        }
        let declaration = std::fs::read_to_string(repository.join(".headwater/taxonomy.yml"))
            .expect("the declaration reads");
        self.write(
            &format!("{at}/.headwater/taxonomy.yml"),
            &format!("{declaration}{consumer}"),
        );
        let resolved = self.run(at, &["taxonomy", "resolve"]);
        assert_eq!(
            resolved.code,
            Some(0),
            "the corpus `{at}` resolves\n{}{}",
            resolved.out,
            resolved.err
        );
    }

    /// The explained corpus at `services/b`, with the `partner` export and
    /// one settled service.
    fn explained(&self) {
        self.corpus(B, B_DECLARED, PARTNER, "");
        self.write(&format!("{B}/docs/services/ledger.md"), &service(LEDGER));
    }

    /// A tier at `services/<name>` in the namespace `namespace`, with the
    /// live entry that names `services/b` and one document that names
    /// `targets`.
    fn tier(&self, name: &str, namespace: &str, targets: &[&str]) {
        self.corpus(
            &format!("services/{name}"),
            &tier_declared(namespace),
            "",
            ENTRY,
        );
        self.write(
            &format!("services/{name}/docs/solution/checkout.md"),
            &solution(namespace, targets),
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
        let output = Command::new(env!("CARGO_BIN_EXE_headwater"))
            .args(arguments)
            .arg("--root")
            .arg(self.at.join(corpus))
            .output()
            .expect("the binary runs");
        Ran {
            code: output.status.code(),
            out: String::from_utf8_lossy(&output.stdout).into_owned(),
            err: String::from_utf8_lossy(&output.stderr).into_owned(),
        }
    }

    /// `headwater explain BB-SVC-ledger` over the explained corpus, as text.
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
            let _ = std::fs::remove_dir_all(&self.at);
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
    tree.tier("a", "AA", &[LEDGER]);

    // Step 1: the backlink is shown, as text and as JSON.
    let text = tree.explain();
    assert_eq!(text.code, Some(0), "{text:?}");
    assert!(
        text.out.contains("  sibling corpus services/a\n"),
        "the sibling is named by its path from the top level: {text:?}"
    );
    assert!(
        text.out
            .contains("    from docs/solution/checkout.md (AA-SOL-checkout) uses_service of"),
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
        Some("docs/solution/checkout.md"),
        "{}",
        json.text
    );
    assert_eq!(
        json.text(&[edge.as_slice(), &["pointer", "id"]].concat())
            .as_deref(),
        Some("AA-SOL-checkout"),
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
    assert!(!text.out.contains("checkout.md"), "{text:?}");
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
    tree.write(
        &format!("{B}/docs/services/other.md"),
        &service("BB-SVC-other"),
    );
    tree.tier("a", "AA", &[LEDGER]);
    tree.tier("c", "CC", &[LEDGER]);
    tree.tier("d", "DD", &["BB-SVC-other"]);
    tree.tier("e", "EE", &[]);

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
        Some("CC-SOL-checkout"),
        "{}",
        json.text
    );

    // The other document of B is pointed at by `services/d` alone.
    let other = Document::parse(&tree.run(B, &["explain", "BB-SVC-other", "--json"]).out);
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
    tree.tier("a", "AA", &[LEDGER]);
    let check = || {
        let ran = tree.run(B, &["check", "--no-cache"]);
        (ran.code, ran.out)
    };

    let healthy = check();
    assert!(healthy.0.is_some(), "the check ran: {healthy:?}");
    // The state is the one `explain` reports a backlink in, so the comparison
    // below is over a sibling that does point here.
    assert_eq!(tree.explain_json().len(&["siblings"]), Some(1));

    tree.write("services/a/docs/solution/checkout.md", &solution("AA", &[]));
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
    ignored.tier("a", "AA", &[LEDGER]);
    ignored.write(".gitignore", "/services/b/\n");
    let bare = Tree::bare("bare");
    bare.explained();
    bare.tier("a", "AA", &[LEDGER]);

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
