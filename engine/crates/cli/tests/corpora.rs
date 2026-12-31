// SPDX-License-Identifier: Apache-2.0
//! Every corpus of one repository, end to end: the search, the identifier
//! clash, the skip list and the exception
//! ([HW-DR-0127](../../../../docs/decisions/0127-a-harvests-entry-reads-a-corpus-in-the-same-repository-live-and-every-corpus-in-a-repository-is-checked-for-an-identifier-clash.md),
//! [#2219](https://github.com/headwater-ai/headwater/issues/2219)).
//!
//! Each case builds one scratch git work tree with corpora under `services/`.
//! No corpus declares a `harvests` entry, so nothing but the search connects
//! two of them. Each corpus takes the second package of this repository,
//! `headwater/decision-records`, which declares one identifier scheme, and
//! not `headwater/standard`: two corpora that took the standard package under
//! one namespace would clash on every scheme of it, and no case could then
//! hold a corpus that is clear. Each overlay puts the package's scheme in a
//! namespace of its own and adds the one scheme the case is about.
//!
//! The clash every case uses is the one
//! [HW-DR-0099](../../../../docs/decisions/0099-a-namespace-does-not-keep-two-corpora-apart-and-no-rule-compares-identifier-schemes-across-two-locks.md)
//! records: namespace `H` with a pattern that spells `HW-DR-0001`, against
//! namespace `HW` with `{namespace}-DR-{seq:04d}`. The two namespaces differ
//! and the two schemes admit one string.

use std::path::{Path, PathBuf};
use std::process::Command;

const CLASH: &str = "corpus.identifier.clash";
const UNREAD: &str = "corpus.search.unread";

/// The line that opens the section of findings a suppression hid.
const NOT_REPORTED: &str = "\nnot reported\n";

/// Where the package every corpus takes is authored.
const SOURCE: &str = "taxonomy-source/headwater-decision-records";

/// A date inside every `until` a case writes, so no case moves with the
/// calendar.
const NOW: &str = "2026-12-04";

/// The scheme of the corpus under namespace `H`, which spells `HW-DR-0001`.
const SPELLS_HW: (&str, &str) = ("H", "{namespace}W-DR-{seq:04d}");
/// The scheme of the corpus under namespace `HW`.
const PLAIN_HW: (&str, &str) = ("HW", "{namespace}-DR-{seq:04d}");
/// A scheme that no other one meets.
const BETA: (&str, &str) = ("BETA", "{namespace}-DR-{seq:04d}");

fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../..")
        .canonicalize()
        .expect("the repository root resolves")
}

/// The two streams held apart.
#[derive(Debug)]
struct Ran {
    code: Option<i32>,
    out: String,
    err: String,
}

impl Ran {
    /// Every error of one rule, one block each: the header line that names
    /// the file and the lines indented under it, joined by one space, so a
    /// phrase the report wrapped reads whole.
    fn findings(&self, rule: &str) -> Vec<String> {
        Ran::blocks(self.reported(), rule)
    }

    /// Every error of one rule that the report lists as not reported, with
    /// the line that says what hid it.
    fn hidden(&self, rule: &str) -> Vec<String> {
        Ran::blocks(
            self.out
                .split_once(NOT_REPORTED)
                .map_or("", |(_, after)| after),
            rule,
        )
    }

    /// The report up to the section of findings that a suppression hid.
    fn reported(&self) -> &str {
        self.out
            .split_once(NOT_REPORTED)
            .map_or(self.out.as_str(), |(before, _)| before)
    }

    fn blocks(text: &str, rule: &str) -> Vec<String> {
        let mut blocks: Vec<String> = Vec::new();
        let mut open = false;
        for line in text.lines() {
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
        let (bare, bound) = (format!(" {rule}: "), format!(" {rule} ("));
        blocks.retain(|block| block.contains(&bare) || block.contains(&bound));
        blocks
    }

    /// Every finding of the two rules of this file.
    fn moved(&self) -> Vec<String> {
        [CLASH, UNREAD]
            .iter()
            .flat_map(|rule| self.findings(rule))
            .collect()
    }
}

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
            "headwater-cli-corpora-{}-{label}",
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

    /// One corpus at `at`, with the package's own scheme under `own` and one
    /// more scheme under the namespace and the pattern of `scheme`.
    fn corpus(&self, at: &str, own: &str, scheme: (&str, &str)) {
        let (name, version, digest) = &self.package;
        let root = self.at.join(at);
        self.write(
            &format!("{at}/.headwater/taxonomy.yml"),
            &format!(
                "taxonomy:\n  package: {name}\n  version: {version}\n  digest: {digest}\n  overlay: .headwater/overlay.yml\ncorpus:\n  root: doc\n"
            ),
        );
        self.write(
            &format!("{at}/.headwater/overlay.yml"),
            &format!(
                "add:\n  identifier_schemes.adr_id.namespace: {own}\n  identifier_schemes.decision_id:\n    pattern: \"{}\"\n    namespace: {}\n    allocation: reconcile-first\n",
                scheme.1, scheme.0
            ),
        );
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

    /// The three corpora of the decisive case: `a` and `b` clash, and `c` is
    /// clear of both.
    fn three(&self) {
        self.corpus("services/a", "AAA", SPELLS_HW);
        self.corpus("services/b", "BBB", PLAIN_HW);
        self.corpus("services/c", "CCC", BETA);
    }

    fn write(&self, relative: &str, text: &str) {
        let path = self.at.join(relative);
        std::fs::create_dir_all(path.parent().expect("it has a parent"))
            .expect("the directory is made");
        std::fs::write(path, text).expect("the file writes");
    }

    /// `headwater check --strict --no-cache` over one corpus, at the fixed
    /// date. Strict, because a plain run exits 0 over an error. No
    /// cache, so that the run writes nothing under the corpus and a snapshot
    /// of it compares.
    fn check(&self, corpus: &str) -> Ran {
        headwater(
            &self.at.join(corpus),
            &["check", "--strict", "--no-cache", "--now", NOW],
        )
    }

    /// Every file under `relative`, with the digest of its bytes, in path
    /// order.
    fn snapshot(&self, relative: &str) -> Vec<(String, String)> {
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
        let base = self.at.join(relative);
        let mut out = Vec::new();
        walk(&base, &base, &mut out);
        out
    }
}

/// `HEADWATER_KEEP_CORPORA_TREE`, set to any value, leaves each tree under
/// the temporary directory, so that a person can run a verb over it by hand.
impl Drop for Tree {
    fn drop(&mut self) {
        if std::env::var_os("HEADWATER_KEEP_CORPORA_TREE").is_none() {
            let _ = std::fs::remove_dir_all(&self.base);
        }
    }
}

/// What a clash between `services/a` and `services/b` names: both corpora,
/// both schemes, both patterns and both namespaces.
fn names_a_and_b(finding: &str) {
    for part in [
        "the corpus `services/a`",
        "the corpus `services/b`",
        "`identifier_schemes.decision_id.pattern` of the corpus `services/a` is `{namespace}W-DR-{seq:04d}` in namespace `H`",
        "`identifier_schemes.decision_id.pattern` of the corpus `services/b` is `{namespace}-DR-{seq:04d}` in namespace `HW`",
        "admit one string",
    ] {
        assert!(finding.contains(part), "{part}: {finding}");
    }
}

/// The decisive fixture of #2219 slice 3. Two corpora that no `harvests`
/// entry connects, whose schemes both spell `HW-DR-0001`, fail the check from
/// either side with one finding that names both corpora and both schemes. A
/// third corpus is clear. Once the repository file skips one of the two, both
/// pass, and no file of any corpus was edited.
#[test]
fn two_corpora_that_no_entry_connects_clash_from_either_side_until_the_repository_skips_one() {
    let tree = Tree::new("decisive");
    tree.three();
    let before = tree.snapshot("services");

    // 1. From `services/a`.
    let from_a = tree.check("services/a");
    assert_ne!(from_a.code, Some(0), "a clash is an error: {from_a:?}");
    let clash_a = from_a.findings(CLASH);
    assert_eq!(clash_a.len(), 1, "{from_a:?}");
    names_a_and_b(&clash_a[0]);
    assert!(!clash_a[0].contains("services/c"), "{}", clash_a[0]);
    assert!(from_a.findings(UNREAD).is_empty(), "{from_a:?}");

    // 2. From `services/b`: the same pair, in the same words.
    let from_b = tree.check("services/b");
    assert_ne!(from_b.code, Some(0), "{from_b:?}");
    assert_eq!(
        from_b.findings(CLASH),
        clash_a,
        "both sides read one finding"
    );

    // 3. From `services/c`, which meets neither.
    let from_c = tree.check("services/c");
    assert_eq!(from_c.code, Some(0), "{from_c:?}");
    assert!(from_c.moved().is_empty(), "{from_c:?}");

    // 4. The repository skips `services/b`.
    tree.write(".headwater/corpora.yml", "skip:\n  - services/b\n");
    let skipped_a = tree.check("services/a");
    assert_eq!(skipped_a.code, Some(0), "{skipped_a:?}");
    assert!(skipped_a.moved().is_empty(), "{skipped_a:?}");
    let skipped_b = tree.check("services/b");
    assert_eq!(
        skipped_b.code,
        Some(0),
        "a skipped corpus compares nothing: {skipped_b:?}"
    );
    assert!(skipped_b.moved().is_empty(), "{skipped_b:?}");

    // 5. Nothing under any corpus moved.
    assert_eq!(tree.snapshot("services"), before);
}

/// Clause 1 of the bar: the skip list excludes the corpus it names and no
/// other. `services/b` and `services/bb` both clash with `services/a`. The
/// entry `services/b` excludes the first by segment and leaves the second,
/// whose path only opens with the same characters.
#[test]
fn a_skip_entry_excludes_the_corpus_it_names_and_not_one_whose_name_it_opens() {
    let tree = Tree::new("skip");
    tree.corpus("services/a", "AAA", SPELLS_HW);
    tree.corpus("services/b", "BBB", PLAIN_HW);
    tree.corpus("services/bb", "BBBB", PLAIN_HW);

    let open = tree.check("services/a");
    let clashes = open.findings(CLASH);
    assert_eq!(clashes.len(), 2, "one for each other corpus: {open:?}");
    assert!(
        clashes[0].contains("the corpus `services/b`"),
        "{}",
        clashes[0]
    );
    assert!(
        clashes[1].contains("the corpus `services/bb`"),
        "{}",
        clashes[1]
    );
    // `services/b` and `services/bb` hold one scheme between them, so they
    // clash with each other too, and each reports its own two pairs.
    assert_eq!(tree.check("services/bb").findings(CLASH).len(), 2);

    tree.write(".headwater/corpora.yml", "skip:\n  - services/b/\n");
    let skipped = tree.check("services/a");
    let clashes = skipped.findings(CLASH);
    assert_eq!(clashes.len(), 1, "{skipped:?}");
    assert!(
        clashes[0].contains("the corpus `services/bb`"),
        "{}",
        clashes[0]
    );
    assert!(
        !clashes[0].contains("the corpus `services/b`"),
        "{}",
        clashes[0]
    );
    assert_eq!(
        tree.check("services/bb").findings(CLASH),
        clashes,
        "the corpus the entry does not name still compares"
    );
}

/// Clause 5 of the bar, the first case. A corpus under a path that git
/// ignores is not one the search lists. A check from it compares nothing,
/// and a check from a listed corpus never reads it.
#[test]
fn a_corpus_that_git_ignores_compares_nothing_and_is_compared_with_nothing() {
    let tree = Tree::new("ignored");
    tree.corpus("services/a", "AAA", SPELLS_HW);
    tree.corpus("scratch/b", "BBB", PLAIN_HW);
    let listed = tree.check("services/a");
    assert_eq!(
        listed.findings(CLASH).len(),
        1,
        "before the ignore: {listed:?}"
    );

    tree.write(".gitignore", "/scratch/\n");
    let from_ignored = tree.check("scratch/b");
    assert_eq!(from_ignored.code, Some(0), "{from_ignored:?}");
    assert!(from_ignored.moved().is_empty(), "{from_ignored:?}");
    let listed = tree.check("services/a");
    assert_eq!(listed.code, Some(0), "{listed:?}");
    assert!(listed.moved().is_empty(), "{listed:?}");

    // A declaration with no lock is a finding for a corpus the search lists
    // and nothing for one it does not: the ignored corpus reads no part of
    // the repository, not only no other lock.
    tree.write("examples/x/.headwater/taxonomy.yml", "taxonomy: example\n");
    let from_ignored = tree.check("scratch/b");
    assert_eq!(from_ignored.code, Some(0), "{from_ignored:?}");
    assert!(from_ignored.findings(UNREAD).is_empty(), "{from_ignored:?}");
    let listed = tree.check("services/a");
    assert_eq!(listed.findings(UNREAD).len(), 1, "{listed:?}");
}

/// Clause 5, the third case. Two corpora in no git work tree: nothing says
/// they are in one repository, so neither compares.
#[test]
fn two_corpora_in_no_git_work_tree_compare_nothing() {
    let tree = Tree::bare("no-work-tree");
    tree.corpus("services/a", "AAA", SPELLS_HW);
    tree.corpus("services/b", "BBB", PLAIN_HW);
    for corpus in ["services/a", "services/b"] {
        let ran = tree.check(corpus);
        assert_eq!(ran.code, Some(0), "{ran:?}");
        assert!(ran.moved().is_empty(), "{ran:?}");
    }
}

/// Clause 6 of the bar. Nothing the search found is passed over in silence:
/// a lock that does not read, a declaration with no lock, and a repository
/// file that does not read are each a finding that names the path. In the
/// third case nothing is skipped.
#[test]
fn a_broken_lock_a_declaration_with_no_lock_and_an_unread_skip_file_are_each_named() {
    let tree = Tree::new("unread");
    tree.three();

    // A lock that does not read.
    let lock = "services/b/.headwater/taxonomy.lock";
    let kept = std::fs::read_to_string(tree.at.join(lock)).expect("the lock reads");
    tree.write(lock, "");
    let ran = tree.check("services/a");
    assert_ne!(ran.code, Some(0), "{ran:?}");
    let unread = ran.findings(UNREAD);
    assert_eq!(unread.len(), 1, "{ran:?}");
    assert!(
        unread[0].contains("the lock of the corpus `services/b` of this repository did not read"),
        "{}",
        unread[0]
    );
    assert!(!unread[0].contains("\\n"), "one sentence: {}", unread[0]);
    assert!(
        ran.findings(CLASH).is_empty(),
        "a lock that did not read is not compared: {ran:?}"
    );

    // A declaration with no lock.
    std::fs::remove_file(tree.at.join(lock)).expect("the lock leaves");
    let ran = tree.check("services/a");
    assert_ne!(ran.code, Some(0), "{ran:?}");
    let unread = ran.findings(UNREAD);
    assert_eq!(unread.len(), 1, "{ran:?}");
    assert!(
        unread[0].contains("`services/b/.headwater/taxonomy.yml` declares a corpus")
            && unread[0].contains("has no lock"),
        "{}",
        unread[0]
    );
    assert!(
        unread[0].contains("headwater taxonomy resolve --root services/b"),
        "the remedy names the corpus: {}",
        unread[0]
    );

    // A skip entry covers it, and the finding leaves.
    tree.write(".headwater/corpora.yml", "skip: [services/b]\n");
    let ran = tree.check("services/a");
    assert!(ran.moved().is_empty(), "{ran:?}");

    // A repository file that does not read skips nothing.
    tree.write(lock, &kept);
    tree.write(".headwater/corpora.yml", "skip: services/b\n");
    let ran = tree.check("services/a");
    assert_ne!(ran.code, Some(0), "{ran:?}");
    let unread = ran.findings(UNREAD);
    assert_eq!(unread.len(), 1, "{ran:?}");
    assert!(
        unread[0].contains("`.headwater/corpora.yml` at the git top level did not read")
            && unread[0].contains("`skip` is a scalar"),
        "{}",
        unread[0]
    );
    let clash = ran.findings(CLASH);
    assert_eq!(clash.len(), 1, "nothing is skipped: {ran:?}");
    names_a_and_b(&clash[0]);
    // The corpus the broken file meant to skip is a member again, and says
    // the same.
    assert_eq!(tree.check("services/b").findings(CLASH), clash);
}

/// Clause 7 of the bar, under the parent's ruling A. An `allow:` entry of the
/// repository file hides the clash between the pair it names and no other
/// pair, from either corpus. An entry past its `until` hides nothing. The
/// suppression inventory lists an applied, an expired, an unused and a
/// refused entry.
#[test]
fn an_allow_entry_hides_the_pair_it_names_until_its_date_and_the_inventory_lists_it() {
    let tree = Tree::new("allow");
    tree.corpus("services/a", "AAA", SPELLS_HW);
    tree.corpus("services/b", "BBB", PLAIN_HW);
    tree.corpus("services/bb", "BBBB", PLAIN_HW);
    let entry = |between: &str, until: &str| {
        format!(
            "  - rule: {CLASH}\n    between: {between}\n    until: {until}\n    reason: accepted_deviation\n    note: both keep the scheme for now\n"
        )
    };

    // One entry, in force, for `a` and `b`, written the other way round.
    tree.write(
        ".headwater/corpora.yml",
        &format!(
            "allow:\n{}",
            entry("[services/b, services/a]", "2027-06-30")
        ),
    );
    let from_a = tree.check("services/a");
    let clashes = from_a.findings(CLASH);
    assert_eq!(clashes.len(), 1, "the other pair is reported: {from_a:?}");
    assert!(
        clashes[0].contains("the corpus `services/bb`"),
        "{}",
        clashes[0]
    );
    assert!(
        from_a
            .out
            .contains("1 findings hidden by 1 of 1 directives read"),
        "the inventory counts the entry: {}",
        from_a.out
    );
    let hidden = from_a.hidden(CLASH);
    assert_eq!(hidden.len(), 1, "{from_a:?}");
    names_a_and_b(&hidden[0]);
    assert!(
        hidden[0].contains(
            "suppressed at .headwater/corpora.yml:2 as accepted_deviation, until 2027-06-30"
        ),
        "the report says which entry hid it: {}",
        hidden[0]
    );
    // From `b`: its clash with `a` is hidden, and its clash with `bb` is not.
    let from_b = tree.check("services/b");
    let clashes = from_b.findings(CLASH);
    assert_eq!(clashes.len(), 1, "{from_b:?}");
    assert!(
        clashes[0].contains("the corpus `services/bb`")
            && !clashes[0].contains("the corpus `services/a`"),
        "{}",
        clashes[0]
    );

    // The same entry past its date hides nothing, and the inventory says so.
    // Beside it: an entry for a pair that does not clash, and one that names
    // a rule this engine does not carry.
    tree.write(
        ".headwater/corpora.yml",
        &format!(
            "allow:\n{}{}{}",
            entry("[services/a, services/b]", "2026-01-31"),
            entry("[services/a, services/zz]", "2027-06-30"),
            entry("[services/a, services/bb]", "2027-06-30")
                .replace(CLASH, "corpus.identifier.clsh"),
        ),
    );
    let expired = tree.check("services/a");
    assert_eq!(expired.findings(CLASH).len(), 2, "{expired:?}");
    for line in [
        "0 findings hidden by 0 of 2 directives read",
        "`headwater help check` shows the directive that hides a finding",
        "1 expired, and the findings they named are reported",
        "1 matched no finding",
        ".headwater/corpora.yml:12 suppresses nothing: no rule of this engine is",
        "named `corpus.identifier.clsh`",
    ] {
        assert!(expired.out.contains(line), "{line}: {}", expired.out);
    }
}

/// Clause 8 of the bar. `route` runs no search, and `explain` reports no
/// clash: over a repository whose corpora clash, and then over one whose
/// other lock is broken, both answer the same bytes, and `check` over the
/// same trees reports the clash and then the lock.
///
/// `explain` does run the search since #2220, to list what each sibling
/// corpus points at the document with, so this case no longer holds that it
/// runs none. It compares nothing: no corpus here declares a live entry, so
/// its `siblings` list is empty over both trees, and neither the clash nor
/// the broken lock nor the unread repository file reaches its answer.
/// `sibling_backlinks.rs` holds what that list says.
#[test]
fn route_runs_no_search_and_explain_reports_no_clash_and_check_over_the_same_tree_does() {
    let tree = Tree::new("route");
    tree.three();
    tree.write(
        "services/a/doc/adr/0001-the-order-store.md",
        "---\nid: AAA-ADR-0001\nstatus: accepted\ndate: 2026-01-15\nsummary: The order store is PostgreSQL\n---\n\n# The order store is PostgreSQL\n\n## Context\n\nThe order service needs a store that holds a transaction across two tables.\n\n## Decision\n\nThe order store is PostgreSQL.\n\n## Consequences\n\nThe team operates one more service.\n",
    );
    let root = tree.at.join("services/a");
    let route = ["route", "why", "did", "we", "choose", "this", "--json"];
    let explain = ["explain", "AAA-ADR-0001", "--json"];
    let clashing_route = headwater(&root, &route);
    let clashing_explain = headwater(&root, &explain);
    assert_eq!(clashing_route.code, Some(0), "{clashing_route:?}");
    assert_eq!(clashing_explain.code, Some(0), "{clashing_explain:?}");
    assert!(
        clashing_explain.out.contains("AAA-ADR-0001"),
        "explain answers for the document: {clashing_explain:?}"
    );
    assert!(
        clashing_explain.out.contains("\"siblings\": []")
            && !clashing_explain.out.contains("clash"),
        "explain lists no sibling and names no clash: {clashing_explain:?}"
    );
    assert_eq!(tree.check("services/a").findings(CLASH).len(), 1);

    tree.write("services/b/.headwater/taxonomy.lock", "not a lock\n");
    tree.write(".headwater/corpora.yml", "skip: not a list\n");
    let broken_route = headwater(&root, &route);
    let broken_explain = headwater(&root, &explain);
    assert_eq!(
        (broken_route.code, &broken_route.out, &broken_route.err),
        (
            clashing_route.code,
            &clashing_route.out,
            &clashing_route.err
        ),
        "route answers as before"
    );
    assert_eq!(
        (
            broken_explain.code,
            &broken_explain.out,
            &broken_explain.err
        ),
        (
            clashing_explain.code,
            &clashing_explain.out,
            &clashing_explain.err
        ),
        "explain answers as before"
    );
    let checked = tree.check("services/a");
    assert_eq!(
        checked.findings(UNREAD).len(),
        2,
        "check searches: {checked:?}"
    );
}

/// Clause 8, counted. A load starts no search, a route query over that load
/// starts none, and one check run starts exactly one.
///
/// The test above cannot see a load that searched and discarded the answer,
/// because nothing it compares moves. This one loads in process and reads the
/// count. Every other test of this file runs the binary, so no other test
/// moves the count of this process.
#[test]
fn a_load_and_a_route_query_start_no_search_and_one_check_run_starts_one() {
    let tree = Tree::new("count");
    tree.corpus("services/a", "AAA", SPELLS_HW);
    tree.corpus("services/b", "BBB", PLAIN_HW);
    let root = tree.at.join("services/a");

    let before = headwater_api::corpora::searches();
    let session = headwater_api::Session::open(&root).expect("the corpus loads");
    assert_eq!(
        headwater_api::corpora::searches(),
        before,
        "the load starts no search"
    );
    let _ = session.surface().route_through(
        "change the order store",
        headwater_query::Budget::default(),
        &|_| headwater_query::Entry::Absent,
        &|_| None,
    );
    assert_eq!(
        headwater_api::corpora::searches(),
        before,
        "a route query starts no search"
    );
    let ctx = headwater_check::Context::from_system_clock().expect("the clock reads");
    let run = session.check(
        &root,
        &session.declared(),
        &ctx,
        &mut headwater_check::Cache::disabled(),
    );
    assert_eq!(
        headwater_api::corpora::searches(),
        before + 1,
        "one check run starts one search"
    );
    assert_eq!(
        run.findings
            .iter()
            .filter(|finding| finding.rule == CLASH)
            .count(),
        1,
        "and the search is what the clash is read from"
    );
}

/// Clause 9 of the bar. The lock of each other corpus, the repository file
/// and the set of found paths join the read set with a digest. A gate over
/// the same tree gives no reason that names one of them, which a live entry
/// never allows: that input has no digest and stops every gate. The gate
/// names the lock when it moves, and the set when a corpus appears and when
/// the repository file appears.
///
/// The gate of an empty corpus never exits 0, because eleven rules are
/// barriers that no gate carries. So each step reads the reasons, not the
/// exit status.
#[test]
fn a_gate_carries_a_verdict_until_another_lock_moves_or_a_corpus_appears() {
    let tree = Tree::new("gate");
    tree.corpus("services/a", "AAA", SPELLS_HW);
    tree.corpus("services/c", "CCC", BETA);
    let root = tree.at.join("services/a");
    let read_set = tree.base.join("clean.readset");
    let read_set = read_set.to_str().expect("the read set path is UTF-8");
    let ran = headwater(
        &root,
        &["check", "--no-cache", "--now", NOW, "--read-set", read_set],
    );
    assert!(ran.moved().is_empty(), "{ran:?}");
    let recorded = std::fs::read_to_string(read_set).expect("the read set reads");
    let sibling = "repository:services/c/.headwater/taxonomy.lock";
    for input in [sibling, "repository.corpora"] {
        assert!(
            recorded
                .lines()
                .any(|line| line.contains(input) && line.contains("sha256:")),
            "the read set lists `{input}` with a digest: {recorded}"
        );
    }
    let gate = || headwater(&root, &["gate", "--read-set", read_set, "--now", NOW]);

    let still = gate();
    assert!(
        !still.out.contains("repository"),
        "over an unchanged tree no reason names the repository: {still:?}"
    );
    assert!(
        !still.out.contains("carried no hash"),
        "and no input of it lacks a digest: {still:?}"
    );

    // The other lock moves.
    let lock = "services/c/.headwater/taxonomy.lock";
    let kept = std::fs::read_to_string(tree.at.join(lock)).expect("the lock reads");
    tree.write(lock, &format!("{kept}\n# moved\n"));
    let moved = gate();
    assert!(
        moved.out.contains(sibling),
        "the gate names the lock: {moved:?}"
    );
    assert!(!moved.out.contains("repository.corpora"), "{moved:?}");
    tree.write(lock, &kept);
    assert_eq!(
        gate().out,
        still.out,
        "the lock is back, and so is the verdict"
    );

    // A corpus appears.
    tree.corpus("services/b", "BBB", PLAIN_HW);
    let appeared = gate();
    assert!(
        appeared.out.contains("repository.corpora"),
        "the gate names the set: {appeared:?}"
    );
    std::fs::remove_dir_all(tree.at.join("services/b")).expect("the corpus leaves");
    assert_eq!(
        gate().out,
        still.out,
        "the corpus is gone, and so is the reason"
    );

    // The repository file appears.
    tree.write(".headwater/corpora.yml", "skip: [services/c]\n");
    let declared = gate();
    assert!(declared.out.contains("repository.corpora"), "{declared:?}");

    // With the file there, a new read set lists it with a digest, a gate over
    // the same tree carries, and an edit to the file names it.
    let ran = headwater(
        &root,
        &["check", "--no-cache", "--now", NOW, "--read-set", read_set],
    );
    assert!(ran.moved().is_empty(), "{ran:?}");
    let recorded = std::fs::read_to_string(read_set).expect("the read set reads");
    let file = "repository:.headwater/corpora.yml";
    assert!(
        recorded
            .lines()
            .any(|line| line.contains(file) && line.contains("sha256:")),
        "the read set lists `{file}` with a digest: {recorded}"
    );
    let same = gate();
    assert!(
        !same.out.contains("repository") && !same.out.contains("carried no hash"),
        "over an unchanged tree no reason names the repository: {same:?}"
    );
    tree.write(".headwater/corpora.yml", "skip: [services/d]\n");
    let edited = gate();
    assert!(
        edited.out.contains(file),
        "the gate names the file: {edited:?}"
    );
}
