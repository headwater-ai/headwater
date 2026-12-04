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
        let mut blocks: Vec<String> = Vec::new();
        let mut open = false;
        for line in self.out.lines() {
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
