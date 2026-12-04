// SPDX-License-Identifier: Apache-2.0
//! The live form of a `harvests` entry, end to end: a tier that reads a
//! corpus in the same repository from the tree
//! ([HW-DR-0127](../../../../docs/decisions/0127-a-harvests-entry-reads-a-corpus-in-the-same-repository-live-and-every-corpus-in-a-repository-is-checked-for-an-identifier-clash.md),
//! [#2219](https://github.com/headwater-ai/headwater/issues/2219)).
//!
//! `harvest.rs` holds the pinned form, and this change leaves that file as it
//! was, so every case of the live form is here.
//!
//! Each case builds one scratch git work tree with two or three corpora under
//! it. Each corpus has its own `.headwater/taxonomy.lock`, resolved by the
//! binary under test from this repository's package and a scratch overlay.
//! The tier is at `services/a`. A sibling at `services/<x>` declares one
//! identifier scheme of its own, in the namespace its name gives, and one
//! export called `partner` that withholds a draft.
//!
//! The work tree is real because the entry names its sibling from the git top
//! level. The one case with no work tree says so in its name.

use std::path::{Path, PathBuf};
use std::process::Command;

fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../..")
        .canonicalize()
        .expect("the repository root resolves")
}

/// What the tier's overlay adds: a kind on one shelf, one anchor kind for
/// each live source, and one relation whose `to:` lists every one of them.
fn tier_declared(sources: &[&str]) -> String {
    let mut out = String::from(
        "
  identifier_schemes.solution_note_id:
    pattern: \"{namespace}-SOL-{slug}\"
    namespace: HW
    allocation: minted-once

  kinds.solution_note:
    is_a: governed_document
    purpose: rationale
    voice: declarative
    lifecycle: standard
    language: ste_house
    identifier: {scheme: solution_note_id}

  shelves.solution_notes:
    title: The solution notes
    path: docs/solution/*.md
    homogeneous: true
    kind: solution_note
",
    );
    for source in sources {
        out.push_str(&format!(
            "\n  anchors.service_in_{source}: {{resolver: live-{source}}}\n"
        ));
    }
    out.push_str(&format!(
        "
  relations.uses_service:
    family: association
    from: [solution_note]
    to:   [{}]
    cardinality: many
    created_by: author
",
        sources
            .iter()
            .map(|source| format!("service_in_{source}"))
            .collect::<Vec<_>>()
            .join(", ")
    ));
    out
}

/// What a sibling's overlay adds: one scheme in its own namespace, a kind on
/// one shelf, and whatever the case adds after that.
fn sibling_declared(namespace: &str, more: &str) -> String {
    format!(
        "
  identifier_schemes.service_note_id:
    pattern: \"{{namespace}}-SVC-{{slug}}\"
    namespace: {namespace}
    allocation: minted-once

  kinds.service_note:
    is_a: governed_document
    purpose: rationale
    voice: declarative
    lifecycle: standard
    language: ste_house
    identifier: {{scheme: service_note_id}}

  shelves.service_notes:
    title: The service notes
    path: docs/services/*.md
    homogeneous: true
    kind: service_note
{more}"
    )
}

/// The export every sibling declares: everything but a draft.
const PARTNER: &str = "    - kind: graph_export\n      profile: partner\n      format: json\n      output: exports/partner.json\n      committed: false\n      filter: {exclude: {status: [draft]}}\n      tombstone: counted\n\n";

/// One document of the tier, with one `uses_service` entry for each target.
fn solution(targets: &[&str]) -> String {
    let entries: String = targets
        .iter()
        .map(|target| format!("    - {target}\n"))
        .collect();
    format!(
        "---\nid: HW-SOL-checkout\ntitle: The checkout path\nsummary: The checkout path calls the services of the corpora beside it.\nstatus: current\nstatus_since: 2026-09-01\nlast_verified: 2026-09-01\nrelations:\n  uses_service:\n{entries}---\n\n# The checkout path\n\nThe checkout path calls each service.\n"
    )
}

/// One document of a sibling.
fn service(id: &str, status: &str) -> String {
    format!(
        "---\nid: {id}\ntitle: The service {id}\nsummary: The service {id} answers one call.\nstatus: {status}\nstatus_since: 2026-09-01\nlast_verified: 2026-09-01\n---\n\n# The service {id}\n\nThis service answers one call.\n"
    )
}

/// A live entry, as the tier's declaration writes it.
fn entry(name: &str) -> String {
    format!(
        "  {name}:\n    corpus: services/{name}\n    export: partner\n    resolver: live-{name}\n"
    )
}

const TIER: &str = "services/a";
const NOTE: &str = "services/a/docs/solution/checkout.md";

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
            "headwater-cli-harvest-live-{}-{label}",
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
        self.allow_each_pair();
    }

    /// The exception every case of this file needs. Each corpus here takes
    /// this repository's package and its overlay, so each one holds every
    /// scheme of this repository under the namespace `HW`, and every pair of
    /// them is a `corpus.identifier.clash`. A real pair of corpora sets a
    /// namespace each. The cases here are about the live entry, so the
    /// repository file allows each pair, and `corpora.rs` holds the clash.
    fn allow_each_pair(&self) {
        let mut corpora: Vec<String> = std::fs::read_dir(self.at.join("services"))
            .map(|entries| {
                entries
                    .filter_map(|entry| entry.ok())
                    .filter(|entry| entry.path().join(".headwater").is_dir())
                    .map(|entry| format!("services/{}", entry.file_name().to_string_lossy()))
                    .collect()
            })
            .unwrap_or_default();
        corpora.sort();
        // The copied taxonomies hold three worked examples, each a
        // declaration with no lock, which this repository skips too.
        let mut file = String::from("skip:\n");
        for corpus in &corpora {
            file.push_str(&format!("  - {corpus}/docs/taxonomies\n"));
        }
        file.push_str("allow:\n");
        for (at, one) in corpora.iter().enumerate() {
            for other in &corpora[at + 1..] {
                file.push_str(&format!(
                    "  - rule: corpus.identifier.clash\n    between: [{one}, {other}]\n    until: 2099-12-31\n    reason: accepted_deviation\n    note: both take the overlay of the repository under test\n"
                ));
            }
        }
        self.write(".headwater/corpora.yml", &file);
    }

    /// A sibling at `services/<name>` in the namespace `namespace`, with the
    /// `partner` export, one settled service and one draft.
    fn sibling(&self, name: &str, namespace: &str, consumer: &str) {
        self.corpus(
            &format!("services/{name}"),
            &sibling_declared(namespace, ""),
            PARTNER,
            consumer,
        );
        self.write(
            &format!("services/{name}/docs/services/ledger.md"),
            &service(&format!("{namespace}-SVC-ledger"), "current"),
        );
        self.write(
            &format!("services/{name}/docs/services/draft.md"),
            &service(&format!("{namespace}-SVC-draft"), "draft"),
        );
    }

    /// The tier at `services/a`, with one live entry for each source and one
    /// document that names `targets`.
    fn tier(&self, sources: &[&str], targets: &[&str]) {
        let entries: String = sources.iter().map(|source| entry(source)).collect();
        self.tier_declaring(sources, &format!("\nharvests:\n{entries}"), targets);
    }

    /// The tier, with the `harvests` block the case writes.
    fn tier_declaring(&self, sources: &[&str], consumer: &str, targets: &[&str]) {
        self.corpus(TIER, &tier_declared(sources), "", consumer);
        self.write(NOTE, &solution(targets));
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

    /// `headwater check --no-cache` over the tier. No cache, so that the run
    /// writes nothing under the tier and a snapshot of it compares.
    fn check(&self) -> Ran {
        self.run(TIER, &["check", "--no-cache"])
    }

    /// Every file under one corpus, with the digest of its bytes, in path
    /// order.
    fn snapshot(&self, corpus: &str) -> Vec<(String, String)> {
        fn walk(base: &Path, at: &Path, out: &mut Vec<(String, String)>) {
            let mut entries: Vec<_> = std::fs::read_dir(at)
                .expect("the directory reads")
                .map(|entry| entry.expect("the entry reads").path())
                .collect();
            entries.sort();
            for path in entries {
                if path.is_dir() {
                    walk(base, &path, out);
                } else {
                    out.push((
                        path.strip_prefix(base)
                            .expect("it is under the base")
                            .display()
                            .to_string(),
                        headwater_hash::digest(&std::fs::read(&path).expect("the file reads")),
                    ));
                }
            }
        }
        let base = self.at.join(corpus);
        let mut out = Vec::new();
        walk(&base, &base, &mut out);
        out
    }
}

/// `HEADWATER_KEEP_LIVE_TREE`, set to any value, leaves each tree under the
/// temporary directory, so that a person can run a verb over a tier with a
/// live sibling by hand. The reading in HW-OBL-0006 was taken that way.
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

impl Ran {
    /// Every finding of one rule, one block each: the header line that names
    /// the file and the lines indented under it, joined by one space, so a
    /// phrase the report wrapped reads whole.
    fn findings(&self, rule: &str) -> Vec<String> {
        let mut blocks: Vec<String> = Vec::new();
        let mut open = false;
        // A finding an `allow:` entry hides is listed after this line, and
        // it is not a finding of the run.
        let reported = self.out.split("\nnot reported\n").next().unwrap_or("");
        for line in reported.lines() {
            if line.starts_with("  ") && !line.starts_with("   ") {
                open = line.contains("error");
                if open {
                    blocks.push(line.trim().to_string());
                }
            } else if open && line.starts_with("    ") {
                let last = blocks.last_mut().expect("a block is open");
                last.push(' ');
                last.push_str(line.trim());
            } else {
                open = false;
            }
        }
        // The rule name is followed by its obligation in brackets where a
        // control binds one, and by the colon where none does.
        let (bare, bound) = (format!(" {rule}: "), format!(" {rule} ("));
        blocks.retain(|block| block.contains(&bare) || block.contains(&bound));
        blocks
    }

    /// Every finding of the three live rules and of the unresolved target
    /// rule, which are the ones a case here can move.
    fn moved(&self) -> Vec<String> {
        [UNREAD, CYCLE, OUTSIDE, UNRESOLVED]
            .iter()
            .flat_map(|rule| self.findings(rule))
            .collect()
    }
}

const UNREAD: &str = "harvest.live.unread";
const CYCLE: &str = "harvest.live.cycle";
const OUTSIDE: &str = "harvest.live.outside_export";
const UNRESOLVED: &str = "relation.target.unresolved";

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

/// Whether any file under `at` holds a native export: a JSON file with a
/// `graph.documents` list, which is what a stored copy of a sibling would be.
fn holds_an_export(at: &Path) -> bool {
    std::fs::read_dir(at)
        .expect("the directory reads")
        .map(|entry| entry.expect("the entry reads").path())
        .any(|path| match path.is_dir() {
            true => holds_an_export(&path),
            false => {
                path.extension()
                    .is_some_and(|extension| extension == "json")
                    && std::fs::read_to_string(&path)
                        .is_ok_and(|text| text.contains("\"export_version\""))
            }
        })
}

/// The decisive case (clauses 3 and 2 of the bar). The tier names one
/// document of the sibling. The document leaves the sibling, and the same
/// command over the same tier reports the anchor and names the entry and the
/// export. The document comes back, and the finding goes. No file of the
/// tier changed across the three runs, and no export file is in the tree.
#[test]
fn a_change_to_a_sibling_document_changes_what_resolves_and_no_file_of_the_tier_is_edited() {
    let tree = Tree::new("decisive");
    tree.sibling("b", "BB", "");
    tree.tier(&["b"], &["BB-SVC-ledger"]);
    let before = tree.snapshot(TIER);

    let bound = tree.check();
    assert!(bound.moved().is_empty(), "the anchor binds: {bound:?}");
    assert!(
        bound
            .out
            .contains("service_in_b `BB-SVC-ledger` via live-b"),
        "the run reports the anchor it bound: {bound:?}"
    );

    let ledger = "services/b/docs/services/ledger.md";
    let held = tree.read(ledger);
    std::fs::remove_file(tree.at.join(ledger)).expect("the document leaves");
    let gone = tree.check();
    let found = gone.findings(OUTSIDE);
    assert_eq!(found.len(), 1, "one anchor is outside the export: {gone:?}");
    for part in [
        "`harvests.b`",
        "`services/b`",
        "export `partner`",
        "`BB-SVC-ledger`",
        "No document of `services/b` holds that identifier",
        "docs/solution/checkout.md",
    ] {
        assert!(found[0].contains(part), "{part}: {}", found[0]);
    }
    let strict = tree.run(TIER, &["check", "--no-cache", "--strict"]);
    assert_eq!(
        strict.code,
        Some(1),
        "the error fails a strict run: {strict:?}"
    );

    tree.write(ledger, &held);
    let back = tree.check();
    assert!(back.moved().is_empty(), "the anchor binds again: {back:?}");
    assert_eq!(back.out, bound.out, "the third run is the first run");
    let strict = tree.run(TIER, &["check", "--no-cache", "--strict"]);
    assert_eq!(
        strict.code,
        Some(0),
        "a strict run passes again: {strict:?}"
    );

    assert_eq!(
        tree.snapshot(TIER),
        before,
        "no file of the tier changed across the three runs"
    );
    assert!(
        !holds_an_export(&tree.at),
        "no export file is in the tree: the sibling was read from its documents"
    );
}

/// Clause 3 of the bar. A document that the sibling holds and its named
/// export withholds is a finding, and its message is not the message for an
/// identifier that no document holds. The pinned form answers the first case
/// with a withheld target that no rule reports, and the live form does not.
#[test]
fn an_anchor_to_a_document_the_export_withholds_is_a_finding_that_names_the_entry_and_the_export() {
    let tree = Tree::new("withheld");
    tree.sibling("b", "BB", "");
    tree.tier(&["b"], &["BB-SVC-ledger", "BB-SVC-draft", "BB-SVC-absent"]);

    let ran = tree.check();
    let found = ran.findings(OUTSIDE);
    assert_eq!(found.len(), 2, "the draft and the absent one: {ran:?}");
    let withheld = found
        .iter()
        .find(|finding| finding.contains("does not carry `BB-SVC-draft`"))
        .unwrap_or_else(|| panic!("the withheld document is reported: {found:?}"));
    for part in [
        "`harvests.b`",
        "export `partner`",
        "A document of `services/b` holds that identifier, and the export withholds it",
    ] {
        assert!(withheld.contains(part), "{part}: {withheld}");
    }
    let absent = found
        .iter()
        .find(|finding| finding.contains("does not carry `BB-SVC-absent`"))
        .unwrap_or_else(|| panic!("the absent document is reported: {found:?}"));
    assert!(
        absent.contains("No document of `services/b` holds that identifier"),
        "{absent}"
    );
    assert!(
        !found
            .iter()
            .any(|finding| finding.contains("does not carry `BB-SVC-ledger`")),
        "the carried document is silent: {found:?}"
    );
    assert!(
        !ran.out.contains("withheld under"),
        "the live form does not answer with a withheld target: {ran:?}"
    );

    // The draft settles in the sibling, and the tier's finding about it goes
    // with no edit to the tier.
    tree.write(
        "services/b/docs/services/draft.md",
        &service("BB-SVC-draft", "current"),
    );
    let settled = tree.check();
    let found = settled.findings(OUTSIDE);
    assert_eq!(found.len(), 1, "{settled:?}");
    assert!(found[0].contains("`BB-SVC-absent`"), "{found:?}");
}

/// Clause 4 of the bar. Two corpora that each read the other live are a
/// cycle. The check of each one reports it and names both, and no entry on
/// the cycle binds.
#[test]
fn a_two_corpus_cycle_is_a_finding_from_each_corpus_that_names_both() {
    let tree = Tree::new("cycle");
    tree.sibling(
        "b",
        "BB",
        "\nharvests:\n  a:\n    corpus: services/a\n    export: partner\n    resolver: live-a\n",
    );
    tree.tier(&["b"], &["BB-SVC-ledger"]);

    for (corpus, entry, round) in [
        (
            TIER,
            "`harvests.b`",
            "`services/a` reads `services/b`, and `services/b` reads `services/a`",
        ),
        (
            "services/b",
            "`harvests.a`",
            "`services/b` reads `services/a`, and `services/a` reads `services/b`",
        ),
    ] {
        let ran = tree.run(corpus, &["check", "--no-cache"]);
        let found = ran.findings(CYCLE);
        assert_eq!(found.len(), 1, "`{corpus}` reports the cycle: {ran:?}");
        for part in [entry, round] {
            assert!(found[0].contains(part), "{part}: {}", found[0]);
        }
        assert!(
            ran.findings(UNREAD).is_empty(),
            "a cycle is its own rule and not an unread sibling: {ran:?}"
        );
    }

    // No entry on the cycle binds: the tier's anchor is unresolved, and the
    // reason names the cycle.
    let ran = tree.check();
    let unresolved = ran.findings(UNRESOLVED);
    assert_eq!(unresolved.len(), 1, "{ran:?}");
    assert!(
        unresolved[0].contains("cycle of live entries"),
        "{}",
        unresolved[0]
    );

    // The cycle opens when one side stops reading the other, and the tier
    // binds again.
    let declaration = tree.read("services/b/.headwater/taxonomy.yml");
    let cut = declaration
        .split("\nharvests:\n")
        .next()
        .expect("the declaration has a head");
    tree.write("services/b/.headwater/taxonomy.yml", &format!("{cut}\n"));
    let resolved = tree.run("services/b", &["taxonomy", "resolve"]);
    assert_eq!(resolved.code, Some(0), "{resolved:?}");
    let open = tree.check();
    assert!(open.moved().is_empty(), "{open:?}");
}

/// Clause 5 of the bar. An entry that sets a field of each form refuses the
/// run and names the entry, and so does a live entry that names one of its
/// two fields and not the other. This is a refusal and not a rule, as an
/// entry with no `at` is in the pinned form.
#[test]
fn an_entry_that_mixes_the_live_form_and_the_pinned_form_refuses_the_run_by_name() {
    let tree = Tree::new("mixed");
    tree.sibling("b", "BB", "");
    tree.tier(&["b"], &["BB-SVC-ledger"]);
    let declaration = tree.read("services/a/.headwater/taxonomy.yml");
    let head = declaration
        .split("\nharvests:\n")
        .next()
        .expect("the declaration has a head")
        .to_string();

    for (block, parts) in [
        (
            "  b:\n    corpus: services/b\n    export: partner\n    at: harvest/b.json\n    resolver: live-b\n",
            vec!["`harvests.b`", "`corpus` and `export`", "`at`"],
        ),
        (
            "  b:\n    corpus: services/b\n    export: partner\n    digest: sha256:0\n    resolver: live-b\n",
            vec!["`harvests.b`", "`digest`"],
        ),
        (
            "  b:\n    export: partner\n    at: harvest/b.json\n    digest: sha256:0\n    resolver: live-b\n",
            vec!["`harvests.b`", "`export`", "`at` and `digest`"],
        ),
        (
            "  b:\n    corpus: services/b\n    resolver: live-b\n",
            vec!["`harvests.b`", "names a `corpus` and no `export`"],
        ),
        (
            "  b:\n    export: partner\n    resolver: live-b\n",
            vec!["`harvests.b`", "names an `export` and no `corpus`"],
        ),
        (
            "  b:\n    corpus: services/b\n    export: partner\n",
            vec!["`harvests.b`", "names no `resolver`"],
        ),
    ] {
        tree.write(
            "services/a/.headwater/taxonomy.yml",
            &format!("{head}\nharvests:\n{block}"),
        );
        for verb in [vec!["check", "--no-cache"], vec!["route", "the checkout path"]] {
            let ran = tree.run(TIER, &verb);
            assert_eq!(ran.code, Some(1), "{verb:?} refuses: {block}\n{ran:?}");
            assert!(ran.out.is_empty(), "a refusal prints no report: {ran:?}");
            for part in &parts {
                assert!(ran.err.contains(part), "{part}: {}", ran.err);
            }
        }
    }

    // The live entry alone, written back, reads.
    tree.write(
        "services/a/.headwater/taxonomy.yml",
        &format!("{head}\nharvests:\n{}", entry("b")),
    );
    let ran = tree.check();
    assert!(ran.moved().is_empty(), "{ran:?}");
}

/// Clause 6 of the bar. A sibling that does not resolve is a finding that
/// names that corpus, and never a smaller answer: a broken lock, a
/// declaration that does not read, a path that leaves the git top level by a
/// `..` segment and by a symlink, and an export the sibling does not declare.
#[test]
fn a_sibling_that_does_not_resolve_is_a_finding_that_names_the_corpus() {
    let tree = Tree::new("unread");
    tree.sibling("b", "BB", "");
    tree.tier(&["b"], &["BB-SVC-ledger"]);
    let clean = tree.check();
    assert!(clean.moved().is_empty(), "{clean:?}");

    let unread = |ran: &Ran, parts: &[&str]| {
        let found = ran.findings(UNREAD);
        assert_eq!(found.len(), 1, "one unread sibling: {ran:?}");
        for part in parts {
            assert!(found[0].contains(part), "{part}: {}", found[0]);
        }
    };

    // A broken lock. The entry binds nothing, so the anchor says so too.
    let lock = "services/b/.headwater/taxonomy.lock";
    let held = tree.read(lock);
    tree.write(lock, "this is: [not a lock\n");
    let ran = tree.check();
    unread(
        &ran,
        &[
            "`harvests.b`",
            "`services/b`",
            "the lock of the corpus `services/b` did not read",
        ],
    );
    let unresolved = ran.findings(UNRESOLVED);
    assert_eq!(unresolved.len(), 1, "{ran:?}");
    // The anchor carries the reason the entry binds nothing, and not the
    // answer of a resolver that was asked and knew no such identifier.
    assert!(
        unresolved[0].contains("binds nothing: the lock of the corpus `services/b` did not read"),
        "{}",
        unresolved[0]
    );
    // An absent lock, on the same terms.
    std::fs::remove_file(tree.at.join(lock)).expect("the lock leaves");
    unread(
        &tree.check(),
        &["`harvests.b`", "`services/b`", "did not read"],
    );
    tree.write(lock, &held);
    assert!(tree.check().moved().is_empty());

    // A taxonomy declaration that does not read. The lock still reads, so
    // the load binds the anchor, and the derivation is what fails.
    let declaration = "services/b/.headwater/taxonomy.yml";
    let held = tree.read(declaration);
    tree.write(declaration, "package: [unclosed\n");
    let ran = tree.check();
    unread(
        &ran,
        &[
            "`harvests.b`",
            "the corpus `services/b` did not resolve",
            "did not load",
        ],
    );
    assert!(ran.findings(OUTSIDE).is_empty(), "{ran:?}");
    tree.write(declaration, &held);
    assert!(tree.check().moved().is_empty());

    // A path that leaves the git top level, by a `..` segment.
    let tier = "services/a/.headwater/taxonomy.yml";
    let entered = tree.read(tier);
    tree.write(
        tier,
        &entered.replace("corpus: services/b\n", "corpus: ../outside\n"),
    );
    unread(
        &tree.check(),
        &[
            "`harvests.b`",
            "`../outside`",
            "under the git top level",
            "no `..` segment",
        ],
    );

    // And by a symlink that leads out of it.
    #[cfg(unix)]
    {
        let outside = Tree::bare("unread-outside");
        std::os::unix::fs::symlink(&outside.at, tree.at.join("services/linked"))
            .expect("the link is made");
        tree.write(
            tier,
            &entered.replace("corpus: services/b\n", "corpus: services/linked\n"),
        );
        unread(
            &tree.check(),
            &[
                "`harvests.b`",
                "`services/linked`",
                "under the git top level",
            ],
        );
    }

    // An export the sibling does not declare.
    tree.write(
        tier,
        &entered.replace("export: partner\n", "export: nobody\n"),
    );
    // The load refuses it, so the entry binds nothing and the anchor is
    // unresolved. A load that bound the entry and left the refusal to the
    // derivation would report the first line and not the other two.
    let ran = tree.check();
    unread(
        &ran,
        &[
            "`harvests.b`",
            "the corpus `services/b` binds nothing",
            "declares no export called `nobody`",
        ],
    );
    assert_eq!(ran.findings(UNRESOLVED).len(), 1, "{ran:?}");

    tree.write(tier, &entered);
    assert!(tree.check().moved().is_empty());
}

/// The case HW-DR-0127 left to this change, as the parent ruled it on
/// 2026-12-04: a live entry under a root that is in no git work tree binds
/// nothing, the check reports the entry by name, and the engine does not
/// read the sibling against `--root` instead.
#[test]
fn a_live_entry_in_no_git_work_tree_binds_nothing_and_is_reported_by_name() {
    let tree = Tree::bare("no-work-tree");
    if Command::new("git")
        .arg("-C")
        .arg(&tree.at)
        .args(["rev-parse", "--show-toplevel"])
        .output()
        .is_ok_and(|output| output.status.success())
    {
        // The temporary directory of this machine is inside a work tree, so
        // the case cannot be built here.
        return;
    }
    tree.sibling("b", "BB", "");
    // The fallback this refuses would read `<root>/services/b`, so put a
    // whole sibling there too: with it in place, only the refusal keeps the
    // anchor from binding.
    tree.tier(&["b"], &["BB-SVC-ledger"]);
    copy(
        &tree.at.join("services/b"),
        &tree.at.join("services/a/services/b"),
    );

    let ran = tree.check();
    let found = ran.findings(UNREAD);
    assert_eq!(found.len(), 1, "{ran:?}");
    for part in ["`harvests.b`", "`services/b`", "is in no git work tree"] {
        assert!(found[0].contains(part), "{part}: {}", found[0]);
    }
    assert_eq!(
        ran.findings(UNRESOLVED).len(),
        1,
        "the anchor binds nothing: {ran:?}"
    );
}

/// Clause 7 of the bar. One relation lists the anchor kinds of two live
/// sources. An identifier binds into the source whose schemes spell it, and
/// an identifier that neither spells is a finding that names both entries.
#[test]
fn one_relation_routes_each_identifier_to_the_live_source_whose_schemes_spell_it() {
    let tree = Tree::new("routed");
    tree.sibling("b", "BB", "");
    tree.sibling("c", "CC", "");
    tree.tier(&["b", "c"], &["BB-SVC-ledger", "CC-SVC-ledger"]);

    let ran = tree.check();
    assert!(
        ran.moved().is_empty(),
        "one identifier binds into each: {ran:?}"
    );
    let explained = tree.run(TIER, &["explain", "HW-SOL-checkout"]);
    for part in [
        "service_in_b",
        "BB-SVC-ledger",
        "service_in_c",
        "CC-SVC-ledger",
    ] {
        assert!(explained.out.contains(part), "{part}: {explained:?}");
    }

    // Each identifier is held against its own source and no other: the
    // ledger of `c` leaves, and the finding names `c` and not `b`.
    let ledger = "services/c/docs/services/ledger.md";
    let held = tree.read(ledger);
    std::fs::remove_file(tree.at.join(ledger)).expect("the document leaves");
    let gone = tree.check();
    let found = gone.findings(OUTSIDE);
    assert_eq!(found.len(), 1, "{gone:?}");
    assert!(
        found[0].contains("`harvests.c`") && found[0].contains("`CC-SVC-ledger`"),
        "{}",
        found[0]
    );
    assert!(!found[0].contains("`harvests.b`"), "{}", found[0]);
    tree.write(ledger, &held);

    // An identifier that neither source spells.
    tree.write(
        NOTE,
        &solution(&["BB-SVC-ledger", "CC-SVC-ledger", "ZZ-SVC-nowhere"]),
    );
    let ran = tree.check();
    let unresolved = ran.findings(UNRESOLVED);
    assert_eq!(unresolved.len(), 1, "{ran:?}");
    for part in [
        "ZZ-SVC-nowhere",
        "admitted by none of the 2 anchor kinds this relation names",
        "one of `service_in_b` and `service_in_c` admits it",
        "the live corpus `b` at `services/b`",
        "the live corpus `c` at `services/c`",
        "no identifier scheme of that corpus spells it",
    ] {
        assert!(unresolved[0].contains(part), "{part}: {}", unresolved[0]);
    }
    assert!(ran.findings(OUTSIDE).is_empty(), "{ran:?}");
}

/// Clause 9 of the bar, which no Done-when pins and HW-DR-0127 states: a
/// live entry adds nothing to a route query. The sibling's lock reads and its
/// corpus cannot be loaded, so a verb that derived the export would say so or
/// answer differently. `route` and `explain` answer what they answer over a
/// healthy sibling, and `check` over the same tree reports the sibling.
#[test]
fn route_and_explain_derive_no_export_and_check_over_the_same_tree_does() {
    let tree = Tree::new("route");
    tree.sibling("b", "BB", "");
    tree.tier(&["b"], &["BB-SVC-ledger"]);

    let route = ["route", "change", "the", "checkout", "path", "--json"];
    let explain = ["explain", "HW-SOL-checkout", "--json"];
    let healthy_route = tree.run(TIER, &route);
    let healthy_explain = tree.run(TIER, &explain);
    assert_eq!(healthy_route.code, Some(0), "{healthy_route:?}");
    assert_eq!(healthy_explain.code, Some(0), "{healthy_explain:?}");
    assert!(
        healthy_explain.out.contains("BB-SVC-ledger"),
        "the edge into the sibling is bound: {healthy_explain:?}"
    );

    // The sibling stops loading: its declaration does not read, and every
    // document of it is gone. Its lock is as it was.
    tree.write("services/b/.headwater/taxonomy.yml", "package: [unclosed\n");
    std::fs::remove_dir_all(tree.at.join("services/b/docs")).expect("the documents leave");

    let broken_route = tree.run(TIER, &route);
    let broken_explain = tree.run(TIER, &explain);
    assert_eq!(
        (broken_route.code, &broken_route.out, &broken_route.err),
        (healthy_route.code, &healthy_route.out, &healthy_route.err),
        "route answers as it does over a healthy sibling"
    );
    // `explain` also lists what each sibling points at the document with
    // (#2220), and a sibling whose declaration does not read is named there
    // as unread. That member is the last of the document and derives nothing,
    // so every member before it is what a healthy sibling gives.
    let before_siblings = |ran: &Ran| -> String {
        let (before, _) = ran
            .out
            .split_once("\"siblings\"")
            .unwrap_or_else(|| panic!("the document carries `siblings`: {ran:?}"));
        before.to_string()
    };
    assert_eq!(
        (
            broken_explain.code,
            before_siblings(&broken_explain),
            &broken_explain.err
        ),
        (
            healthy_explain.code,
            before_siblings(&healthy_explain),
            &healthy_explain.err
        ),
        "explain answers as it does over a healthy sibling"
    );
    assert!(
        healthy_explain.out.contains("\"siblings\": []"),
        "{healthy_explain:?}"
    );
    assert!(
        broken_explain.out.contains("\"unread\"") && !broken_explain.out.contains("export"),
        "the sibling is named as unread, and nothing says an export was derived: \
         {broken_explain:?}"
    );

    let checked = tree.check();
    let found = checked.findings(UNREAD);
    assert_eq!(found.len(), 1, "check derives, and reports: {checked:?}");
    assert!(found[0].contains("`services/b`"), "{}", found[0]);
}

/// The parent's ruling 1, counted. A load derives no export, a route query
/// over that load derives none, and one check run derives exactly one for the
/// one live entry.
///
/// The test above cannot see a load that derives an export and discards the
/// answer, because nothing it compares moves. This one loads in process and
/// reads the count. Every other test of this file runs the binary, so no
/// other test moves the count of this process.
#[test]
fn a_load_and_a_route_query_derive_no_export_and_one_check_run_derives_one() {
    let tree = Tree::new("count");
    tree.sibling("b", "BB", "");
    tree.tier(&["b"], &["BB-SVC-ledger"]);
    let root = tree.at.join(TIER);

    let before = headwater_api::live::derivations();
    let session = headwater_api::Session::open(&root).expect("the tier loads");
    assert_eq!(
        headwater_api::live::derivations(),
        before,
        "the load derives no export"
    );

    let route = session.surface().route_through(
        "change the checkout path",
        headwater_query::Budget::default(),
        &|_| headwater_query::Entry::Absent,
        &|_| None,
    );
    assert!(
        headwater_query::json::route(&route).contains("HW-SOL-checkout"),
        "the route names the document of the tier: {}",
        headwater_query::json::route(&route)
    );
    assert_eq!(
        headwater_api::live::derivations(),
        before,
        "a route query derives no export"
    );

    let ctx = headwater_check::Context::from_system_clock().expect("the clock reads");
    let run = session.check(
        &root,
        &session.declared(),
        &ctx,
        &mut headwater_check::Cache::disabled(),
    );
    assert_eq!(
        headwater_api::live::derivations(),
        before + 1,
        "one check run derives the one export"
    );
    assert!(
        !run.findings
            .iter()
            .any(|finding| finding.rule.starts_with("harvest.live.")),
        "the derived export carries the bound identifier"
    );
}

/// Clause 10 of the bar. Each live entry joins the read set under a path that
/// names the entry, the corpus and the export, with no digest. An input with
/// no digest stops the gate, so a gate never carries a verdict across a tier
/// that reads a sibling live: it cannot read the sibling again.
#[test]
fn a_live_entry_joins_the_read_set_and_a_gate_never_carries_a_verdict_across_it() {
    let tree = Tree::new("read-set");
    tree.sibling("b", "BB", "");
    tree.tier(&["b"], &["BB-SVC-ledger"]);
    let read_set = tree.at.join("clean.readset");
    let read_set = read_set.to_str().expect("the read set path is UTF-8");
    let ran = tree.run(TIER, &["check", "--no-cache", "--read-set", read_set]);
    assert!(ran.moved().is_empty(), "{ran:?}");
    let recorded = std::fs::read_to_string(read_set).expect("the read set reads");
    let input = "harvests.b.corpus:services/b#partner";
    assert!(
        recorded.lines().any(|line| line.contains(input)),
        "the read set lists the live entry: {recorded}"
    );

    let still = tree.run(TIER, &["gate", "--read-set", read_set]);
    assert!(
        still
            .out
            .contains(&format!("{input} carried no hash when it was read")),
        "the gate stops on the live entry over the same tree: {still:?}"
    );
    assert_ne!(still.code, Some(0), "the gate carries nothing: {still:?}");

    std::fs::remove_file(tree.at.join("services/b/docs/services/ledger.md"))
        .expect("the document leaves");
    let moved = tree.run(TIER, &["gate", "--read-set", read_set]);
    assert_ne!(
        moved.code,
        Some(0),
        "the gate carries nothing once the sibling moved: {moved:?}"
    );
}

/// The two forms stand in one block. A pinned entry beside a live one is read
/// as it is with no live entry there, and each form is held to its own rule.
#[test]
fn a_pinned_entry_beside_a_live_one_is_read_as_a_pin() {
    let tree = Tree::new("both-forms");
    tree.sibling("b", "BB", "");
    let export = "{\"version\":\"0.4.0\",\"export_version\":\"0.4.0\",\"profile\":{\"name\":\"full\",\"target\":\"native\",\"filtered\":false},\"graph\":{\"documents\":[{\"path\":\"docs/services/svc-1.md\",\"kind\":\"service\",\"id\":\"CC-SVC-pinned\",\"facets\":{}}],\"anchors\":[],\"edges\":[]}}\n";
    tree.tier_declaring(
        &["b", "c"],
        &format!(
            "\nharvests:\n{}  c:\n    at: harvest/c.json\n    digest: {}\n    resolver: live-c\n",
            entry("b"),
            headwater_hash::digest(export.as_bytes())
        ),
        &["BB-SVC-ledger", "CC-SVC-pinned"],
    );
    tree.write("services/a/harvest/c.json", export);
    let ran = tree.check();
    assert!(ran.moved().is_empty(), "both bind: {ran:?}");
    assert!(ran.findings("harvest.pin.unread").is_empty(), "{ran:?}");

    // The pinned file moves off its digest: the pin rule reports the pin, and
    // no live rule speaks for it.
    tree.write(
        "services/a/harvest/c.json",
        &export.replace("pinned", "moved"),
    );
    let ran = tree.check();
    let pin = ran.findings("harvest.pin.unread");
    assert_eq!(pin.len(), 1, "{ran:?}");
    assert!(pin[0].contains("`harvests.c`"), "{}", pin[0]);
    assert!(ran.findings(UNREAD).is_empty(), "{ran:?}");
    assert!(ran.findings(OUTSIDE).is_empty(), "{ran:?}");
}

/// The message of an entry whose sibling has an empty lock is one sentence.
/// The error of the lock reader ends in a line break there, and the report
/// printed it inside the sentence as a literal `\n` (the verifier of slice 2
/// of #2219).
#[test]
fn an_empty_lock_of_the_sibling_is_reported_in_one_sentence() {
    let tree = Tree::new("empty-lock");
    tree.sibling("b", "BB", "");
    tree.tier(&["b"], &["BB-SVC-ledger"]);
    tree.write("services/b/.headwater/taxonomy.lock", "");
    let ran = tree.check();
    let found = ran.findings(UNREAD);
    assert_eq!(found.len(), 1, "{ran:?}");
    assert!(
        found[0].contains("the lock of the corpus `services/b` did not read"),
        "{}",
        found[0]
    );
    assert!(
        !found[0].contains("\\n"),
        "no literal line break in the sentence: {}",
        found[0]
    );
}

/// A pinned export at version 1.4 that holds one service and states one
/// identifier scheme.
fn pinned(namespace: &str, pattern: &str, id: &str) -> String {
    format!(
        "{{\"version\":\"1.4\",\"export_version\":\"1.4\",\
         \"profile\":{{\"name\":\"full\",\"target\":\"native\",\"filtered\":false}},\
         \"identifier_schemes\":[{{\"name\":\"service_note_id\",\"pattern\":\"{pattern}\",\
         \"namespace\":\"{namespace}\",\"spells\":\"{}\"}}],\
         \"graph\":{{\"documents\":[{{\"path\":\"docs/services/ledger.md\",\"kind\":\"service_note\",\
         \"id\":\"{id}\",\"facets\":{{}}}}],\"anchors\":[],\"edges\":[]}}}}\n",
        pattern.replace("{namespace}", namespace)
    )
}

/// One relation reaches a pinned export and a live source, and the identifier
/// picks the source (#2221, the fourth Done-when).
///
/// The tier's one relation lists the anchor kind of the live sibling `b` and
/// of the pin `p`. One identifier binds into each. An identifier that neither
/// source spells is one finding that names both entries. An identifier that a
/// scheme of the pin spells and the pin does not hold is reported against the
/// pin. In the last step the pin's scheme also spells the identifiers of
/// `b`, and the sibling holds the identifier: it is still the pin's miss and
/// it does not bind to the sibling, and the two sources clash by name.
#[test]
fn one_relation_routes_into_a_pinned_export_and_a_live_source_and_a_miss_stays_with_the_pin() {
    const CLASH: &str = "corpus.identifier.clash";
    const PIN: &str = "services/a/harvest/p.json";
    let tree = Tree::new("pinned-and-live");
    tree.sibling("b", "BB", "");
    let export = pinned("PP", "{namespace}-SVC-{slug}", "PP-SVC-ledger");
    tree.write(PIN, &export);
    let digest = |text: &str| headwater_hash::digest(text.as_bytes());
    tree.tier_declaring(
        &["b", "p"],
        &format!(
            "\nharvests:\n{}  p:\n    at: harvest/p.json\n    digest: {}\n    channel: the tier's nightly harvest job\n    resolver: live-p\n",
            entry("b"),
            digest(&export)
        ),
        &["BB-SVC-ledger", "PP-SVC-ledger"],
    );

    let ran = tree.check();
    assert!(
        ran.moved().is_empty() && ran.findings(CLASH).is_empty(),
        "one identifier binds into each: {ran:?}"
    );
    let explained = tree.run(TIER, &["explain", "HW-SOL-checkout"]);
    for part in [
        "service_in_b",
        "BB-SVC-ledger",
        "service_in_p",
        "PP-SVC-ledger",
    ] {
        assert!(explained.out.contains(part), "{part}: {explained:?}");
    }

    // An identifier that neither source spells names both entries.
    tree.write(
        NOTE,
        &solution(&["BB-SVC-ledger", "PP-SVC-ledger", "ZZ-SVC-nowhere"]),
    );
    let ran = tree.check();
    let unresolved = ran.findings(UNRESOLVED);
    assert_eq!(unresolved.len(), 1, "{ran:?}");
    for part in [
        "ZZ-SVC-nowhere",
        "one of `service_in_b` and `service_in_p` admits it",
        "the live corpus `b` at `services/b`",
        "the pinned export `p` at `harvest/p.json`",
    ] {
        assert!(unresolved[0].contains(part), "{part}: {}", unresolved[0]);
    }

    // An identifier the pin's scheme spells and the pin does not hold.
    tree.write(NOTE, &solution(&["BB-SVC-ledger", "PP-SVC-missing"]));
    let ran = tree.check();
    let unresolved = ran.findings(UNRESOLVED);
    assert_eq!(unresolved.len(), 1, "{ran:?}");
    assert!(
        unresolved[0].contains("the pinned export `p` at `harvest/p.json`")
            && unresolved[0].contains("PP-SVC-missing")
            && !unresolved[0].contains("service_in_b"),
        "{}",
        unresolved[0]
    );
    assert!(ran.findings(OUTSIDE).is_empty(), "{ran:?}");

    // The pin's scheme now spells the identifiers of `b` too, and the pin
    // does not hold the ledger of `b`.
    let wide = pinned("B", "{namespace}B-SVC-{slug}", "BB-SVC-other");
    tree.write(PIN, &wide);
    let declaration = "services/a/.headwater/taxonomy.yml";
    tree.write(
        declaration,
        &tree
            .read(declaration)
            .replace(&digest(&export), &digest(&wide)),
    );
    tree.write(NOTE, &solution(&["BB-SVC-ledger"]));
    let ran = tree.check();
    let unresolved = ran.findings(UNRESOLVED);
    assert_eq!(
        unresolved.len(),
        1,
        "the miss is the pin's, and the sibling does not bind it: {ran:?}"
    );
    for part in [
        "BB-SVC-ledger",
        "service_in_p",
        "holds no document `BB-SVC-ledger`",
    ] {
        assert!(unresolved[0].contains(part), "{part}: {}", unresolved[0]);
    }
    let clashes = ran.findings(CLASH);
    assert_eq!(
        clashes.len(),
        1,
        "the pin and the live sibling clash: {ran:?}"
    );
    for part in [
        "the pinned export `harvests.p` at `harvest/p.json`",
        "the corpus `services/b`",
        "`{namespace}B-SVC-{slug}` in namespace `B`",
        "`{namespace}-SVC-{slug}` in namespace `BB`",
    ] {
        assert!(clashes[0].contains(part), "{part}: {}", clashes[0]);
    }
}
