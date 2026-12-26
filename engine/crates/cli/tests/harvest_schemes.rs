// SPDX-License-Identifier: Apache-2.0
//! The identifier schemes and the corpus state an export states, and what a
//! tier that pins the export does with them
//! ([#2221](https://github.com/headwater-ai/headwater/issues/2221),
//! [HW-DR-0127](../../../../docs/decisions/0127-a-harvests-entry-reads-a-corpus-in-the-same-repository-live-and-every-corpus-in-a-repository-is-checked-for-an-identifier-clash.md)).
//!
//! From export version 1.4 an export states every identifier scheme of the
//! corpus that published it, the digest of the lock it was generated under,
//! and the commit it was taken at or why it states none. A tier that pins the
//! export compares those schemes with its own, with every other pin's and
//! with every live sibling's. A pair that can spell one identifier is
//! `corpus.identifier.clash`, and a pin that states no schemes is
//! `harvest.pin.schemes_unstated`: an error, and never a pass.
//!
//! Each tier here takes the second package of this repository,
//! `headwater/decision-records`, for the reason `corpora.rs` gives: it
//! declares one identifier scheme, so a case can hold a pair that is clear.
//! The clash is the one
//! [HW-DR-0099](../../../../docs/decisions/0099-a-namespace-does-not-keep-two-corpora-apart-and-no-rule-compares-identifier-schemes-across-two-locks.md)
//! records: namespace `H` with a pattern that spells `HW-DR-0001`, against
//! namespace `HW` with `{namespace}-DR-{seq:04d}`.
//!
//! The case that binds one relation into a pinned and a live source is in
//! `harvest_live.rs`, beside the tree that holds a live sibling.

use std::path::{Path, PathBuf};
use std::process::Command;

const CLASH: &str = "corpus.identifier.clash";
const UNSTATED: &str = "harvest.pin.schemes_unstated";
const UNREAD: &str = "harvest.pin.unread";
const UNRESOLVED: &str = "relation.target.unresolved";

/// The line that opens the section of findings a suppression hid.
const NOT_REPORTED: &str = "\nnot reported\n";

/// Where the package every corpus takes is authored.
const SOURCE: &str = "taxonomy-source/headwater-decision-records";

/// A date inside every `until` a case writes.
const NOW: &str = "2026-12-04";

/// The scheme that spells `HW-DR-0001` from the namespace `H`.
const SPELLS_HW: (&str, &str) = ("H", "{namespace}W-DR-{seq:04d}");
/// A scheme that no scheme of the tier meets.
const BETA: (&str, &str) = ("BETA", "{namespace}-DR-{seq:04d}");

/// Where the tier sits in each tree, and the scheme it adds: namespace `HW`
/// with `{namespace}-DR-{seq:04d}`.
const TIER: &str = "tier";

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
    #[expect(dead_code, reason = "a failed assertion prints it through `Debug`")]
    err: String,
}

impl Ran {
    /// Every error of one rule, one block each, with its wrapped lines
    /// joined by one space.
    fn findings(&self, rule: &str) -> Vec<String> {
        Ran::blocks(
            self.out
                .split_once(NOT_REPORTED)
                .map_or(self.out.as_str(), |(before, _)| before),
            rule,
        )
    }

    /// Every error of one rule that a suppression hid.
    fn hidden(&self, rule: &str) -> Vec<String> {
        Ran::blocks(
            self.out
                .split_once(NOT_REPORTED)
                .map_or("", |(_, after)| after),
            rule,
        )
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

    /// Every finding of the rules of this file.
    fn moved(&self) -> Vec<String> {
        [CLASH, UNSTATED, UNREAD, UNRESOLVED]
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

fn git(at: &Path, arguments: &[&str]) -> String {
    let output = Command::new("git")
        .arg("-C")
        .arg(at)
        .args([
            "-c",
            "user.name=Headwater test",
            "-c",
            "user.email=test@headwater.invalid",
            "-c",
            "commit.gpgsign=false",
            "-c",
            "core.hooksPath=/dev/null",
        ])
        .args(arguments)
        .output()
        .expect("git runs");
    assert!(
        output.status.success(),
        "git {arguments:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8_lossy(&output.stdout).trim().to_string()
}

/// One export in the shape `headwater export` writes, at the version given,
/// that holds the document `SVC-1` and states the schemes given. `None` for
/// the schemes leaves the member out.
fn export(version: &str, schemes: Option<&[(&str, &str)]>) -> String {
    let member = match schemes {
        None => String::new(),
        Some(schemes) => format!(
            "\"identifier_schemes\":[{}],",
            schemes
                .iter()
                .enumerate()
                .map(|(at, (namespace, pattern))| format!(
                    "{{\"name\":\"scheme_{at}\",\"pattern\":\"{pattern}\",\"namespace\":\"{namespace}\",\"spells\":\"{}\"}}",
                    pattern.replace("{namespace}", namespace)
                ))
                .collect::<Vec<_>>()
                .join(",")
        ),
    };
    format!(
        "{{\"version\":\"{version}\",\"export_version\":\"{version}\",\
         \"profile\":{{\"name\":\"full\",\"target\":\"native\",\"filtered\":false}},{member}\
         \"graph\":{{\"documents\":[{{\"path\":\"docs/services/svc-1.md\",\"kind\":\"service\",\
         \"id\":\"SVC-1\",\"facets\":{{}}}}],\"anchors\":[],\"edges\":[]}}}}\n"
    )
}

/// The one document of a tier, with one `uses_service_in_<pin>` entry into
/// `SVC-1` for each pin.
fn record(pins: &[&str]) -> String {
    let entries: String = pins
        .iter()
        .map(|pin| format!("  uses_service_in_{pin}:\n    - SVC-1\n"))
        .collect();
    let relations = match entries.as_str() {
        "" => String::new(),
        entries => format!("relations:\n{entries}"),
    };
    format!(
        "---\nid: TIER-ADR-0001\nstatus: accepted\ndate: 2026-01-15\nsummary: The order store is PostgreSQL\n{relations}---\n\n# The order store is PostgreSQL\n\n## Context\n\nThe order service needs a store that holds a transaction across two tables.\n\n## Decision\n\nThe order store is PostgreSQL.\n\n## Consequences\n\nThe team operates one more service.\n"
    )
}

/// One scratch tree, with the published package every corpus vendors.
struct Tree {
    at: PathBuf,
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

    /// A scratch directory in no git work tree, which is where a tier in a
    /// repository of its own stands for this comparison: it asks git nothing.
    fn bare(label: &str) -> Tree {
        let base = std::env::temp_dir().join(format!(
            "headwater-cli-schemes-{}-{label}",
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

    /// One corpus at `at`: the package, the overlay additions given, and the
    /// rest of the consumer declaration given.
    fn corpus(&self, at: &str, add: &str, more: &str, consumer: &str) {
        self.declare(at, consumer);
        self.write(
            &format!("{at}/.headwater/overlay.yml"),
            &format!("add:\n{add}{more}"),
        );
        let root = self.at.join(at);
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
        self.resolve(at);
    }

    /// The consumer declaration of the corpus at `at`, with the block given
    /// after the package pin.
    fn declare(&self, at: &str, consumer: &str) {
        let (name, version, digest) = &self.package;
        self.write(
            &format!("{at}/.headwater/taxonomy.yml"),
            &format!(
                "taxonomy:\n  package: {name}\n  version: {version}\n  digest: {digest}\n  overlay: .headwater/overlay.yml\ncorpus:\n  root: doc\n{consumer}"
            ),
        );
    }

    fn resolve(&self, at: &str) {
        let resolved = headwater(&self.at.join(at), &["taxonomy", "resolve"]);
        assert_eq!(resolved.code, Some(0), "`{at}` resolves: {resolved:?}");
    }

    /// The tier at [`TIER`], with one pin, one anchor kind and one relation
    /// for each name, which is the tagged form, and one record with an edge
    /// into `SVC-1` of each pin. Each pin sits at `harvest/<name>.json`, and
    /// the export there is the one given.
    fn tier(&self, pins: &[(&str, &str)]) {
        let mut add = String::from(
            "  identifier_schemes.adr_id.namespace: TIER\n  identifier_schemes.decision_id:\n    pattern: \"{namespace}-DR-{seq:04d}\"\n    namespace: HW\n    allocation: reconcile-first\n",
        );
        for (pin, export) in pins {
            add.push_str(&format!(
                "  anchors.service_in_{pin}: {{resolver: export-{pin}}}\n  relations.uses_service_in_{pin}:\n    family: association\n    from: [decision_record]\n    to:   [service_in_{pin}]\n    cardinality: many\n    created_by: author\n"
            ));
            self.write(&format!("{TIER}/harvest/{pin}.json"), export);
        }
        let names: Vec<&str> = pins.iter().map(|(pin, _)| *pin).collect();
        self.corpus(TIER, &add, "", &self.pins(&names));
        self.write(
            &format!("{TIER}/doc/adr/0001-the-order-store.md"),
            &record(&names),
        );
        // The claim of the record, which `identifier.claim.missing` asks for.
        self.write(
            &format!("{TIER}/.headwater/ids/adr_id/TIER-ADR-0001"),
            "doc/adr/0001-the-order-store.md\n",
        );
    }

    /// The `harvests` block that pins the export now at each path.
    fn pins(&self, names: &[&str]) -> String {
        let mut block = String::from("harvests:\n");
        for pin in names {
            let at = format!("harvest/{pin}.json");
            let digest = headwater_hash::digest(
                &std::fs::read(self.at.join(TIER).join(&at)).expect("the export reads"),
            );
            block.push_str(&format!(
                "  {pin}:\n    at: {at}\n    digest: {digest}\n    channel: the tier's nightly harvest job\n    resolver: export-{pin}\n"
            ));
        }
        block
    }

    /// Put another export at the path of one pin, and move the pin's digest
    /// to it. The lock does not hold the pin, so nothing is resolved again.
    fn repin(&self, names: &[&str], pin: &str, export: &str) {
        self.write(&format!("{TIER}/harvest/{pin}.json"), export);
        self.declare(TIER, &self.pins(names));
    }

    fn write(&self, relative: &str, text: &str) {
        let path = self.at.join(relative);
        std::fs::create_dir_all(path.parent().expect("it has a parent"))
            .expect("the directory is made");
        std::fs::write(path, text).expect("the file writes");
    }

    /// `headwater check --strict --no-cache` over the tier, at the fixed
    /// date. Strict, because a plain run exits 0 over an error.
    fn check(&self) -> Ran {
        headwater(
            &self.at.join(TIER),
            &["check", "--strict", "--no-cache", "--now", NOW],
        )
    }
}

/// `HEADWATER_KEEP_SCHEMES_TREE`, set to any value, leaves each tree under
/// the temporary directory, so that a person can run a verb over it by hand.
impl Drop for Tree {
    fn drop(&mut self) {
        if std::env::var_os("HEADWATER_KEEP_SCHEMES_TREE").is_none() {
            let _ = std::fs::remove_dir_all(&self.base);
        }
    }
}

/// The decisive fixture of #2221. One tier, one pin and one edge into it, in
/// no git work tree, and four exports at the pinned path in turn.
///
/// A 1.4 export whose scheme no scheme of the tier meets passes. One whose
/// scheme spells `HW-DR-0001` from the namespace `H` is one error that names
/// the pin, the tier and both schemes. The first export at version 1.3 with
/// no schemes is one error that names the pin and says its schemes cannot be
/// compared: it reports no clash, and the edge still binds. A 1.4 export
/// that leaves the member out is the same error.
///
/// The third step is the one a green suite forgets, because every export a
/// tier pinned before this change is below 1.4.
#[test]
fn a_pin_whose_schemes_clash_is_an_error_and_a_pin_that_states_none_is_a_finding_and_never_a_pass()
{
    let tree = Tree::bare("decisive");
    let clear = export("1.4", Some(&[BETA]));
    tree.tier(&[("a", &clear)]);
    let ran = tree.check();
    assert_eq!(ran.code, Some(0), "a disjoint pin passes: {ran:?}");
    assert!(ran.moved().is_empty(), "{ran:?}");

    // The HW-DR-0099 case.
    tree.repin(&["a"], "a", &export("1.4", Some(&[SPELLS_HW])));
    let ran = tree.check();
    assert_ne!(ran.code, Some(0), "a clash fails a strict run: {ran:?}");
    let clashes = ran.findings(CLASH);
    assert_eq!(clashes.len(), 1, "one pair of schemes clashes: {ran:?}");
    for part in [
        "the pinned export `harvests.a` at `harvest/a.json`",
        "this corpus",
        "`identifier_schemes.scheme_0.pattern` of the pinned export `harvests.a` at `harvest/a.json` is `{namespace}W-DR-{seq:04d}` in namespace `H`",
        "`identifier_schemes.decision_id.pattern` of this corpus is `{namespace}-DR-{seq:04d}` in namespace `HW`",
    ] {
        assert!(clashes[0].contains(part), "{part}: {}", clashes[0]);
    }
    assert!(ran.findings(UNSTATED).is_empty(), "{ran:?}");
    assert!(
        ran.findings(UNRESOLVED).is_empty(),
        "the edge still binds: {ran:?}"
    );

    // The same documents, from an export that predates the member.
    for (version, schemes) in [
        ("1.3", None),
        ("1.4", None),
        ("1.3", Some(&[SPELLS_HW][..])),
    ] {
        tree.repin(&["a"], "a", &export(version, schemes));
        let ran = tree.check();
        assert_ne!(
            ran.code,
            Some(0),
            "a pin that states no schemes is never a pass ({version}): {ran:?}"
        );
        let unstated = ran.findings(UNSTATED);
        assert_eq!(unstated.len(), 1, "{version}: {ran:?}");
        for part in [
            "`harvests.a` pins an export at `harvest/a.json`",
            "states no identifier schemes",
            "its schemes cannot be compared",
            "export version 1.4 or later",
        ] {
            assert!(unstated[0].contains(part), "{part}: {}", unstated[0]);
        }
        assert!(
            ran.findings(CLASH).is_empty(),
            "nothing was compared, so nothing clashes ({version}): {ran:?}"
        );
        assert!(
            ran.findings(UNRESOLVED).is_empty() && ran.findings(UNREAD).is_empty(),
            "the export read, and the edge still binds ({version}): {ran:?}"
        );
    }

    // And back: the rule is about the file at the path, on every run.
    tree.repin(&["a"], "a", &clear);
    let ran = tree.check();
    assert_eq!(ran.code, Some(0), "{ran:?}");
}

/// Clause 2 of the bar, the second pair: two pins whose schemes can spell one
/// identifier are one error that names both pins, though neither meets a
/// scheme of the tier. And clause 5: the tagged form, one anchor kind and one
/// relation for each pin, passes with 1.4 exports and no edit.
#[test]
fn two_pins_whose_schemes_clash_are_an_error_that_names_both_and_the_tagged_form_passes() {
    let tree = Tree::bare("two-pins");
    let gamma = export("1.4", Some(&[("GAMMA", "{namespace}-SVC-{seq:04d}")]));
    tree.tier(&[("a", &export("1.4", Some(&[BETA]))), ("b", &gamma)]);
    let ran = tree.check();
    assert_eq!(ran.code, Some(0), "the tagged form passes: {ran:?}");
    assert!(ran.moved().is_empty(), "{ran:?}");

    tree.repin(
        &["a", "b"],
        "b",
        &export("1.4", Some(&[("BET", "{namespace}A-DR-{seq:04d}")])),
    );
    let ran = tree.check();
    assert_ne!(ran.code, Some(0), "{ran:?}");
    let clashes = ran.findings(CLASH);
    assert_eq!(clashes.len(), 1, "{ran:?}");
    for part in [
        "the pinned export `harvests.a` at `harvest/a.json`",
        "the pinned export `harvests.b` at `harvest/b.json`",
        "`{namespace}-DR-{seq:04d}` in namespace `BETA`",
        "`{namespace}A-DR-{seq:04d}` in namespace `BET`",
        "between: [harvest/a.json, harvest/b.json]",
    ] {
        assert!(clashes[0].contains(part), "{part}: {}", clashes[0]);
    }
    assert!(!clashes[0].contains("this corpus"), "{}", clashes[0]);

    // A pin that did not read is the other rule's, and it is not compared
    // and not reported twice.
    tree.write(&format!("{TIER}/harvest/b.json"), "not an export\n");
    let ran = tree.check();
    assert_eq!(ran.findings(UNREAD).len(), 1, "{ran:?}");
    assert!(
        ran.findings(CLASH).is_empty() && ran.findings(UNSTATED).is_empty(),
        "{ran:?}"
    );
}

/// The exception of the repository file reaches a pin. In a git work tree
/// each side is named by its path from the top level, and an `allow:` entry
/// for the pair hides the clash and is listed.
#[test]
fn an_allow_entry_of_the_repository_file_names_a_pin_by_its_path_from_the_top_level() {
    let tree = Tree::new("allow");
    tree.tier(&[("a", &export("1.4", Some(&[SPELLS_HW])))]);
    let ran = tree.check();
    let clashes = ran.findings(CLASH);
    assert_eq!(clashes.len(), 1, "{ran:?}");
    for part in ["the corpus `tier`", "between: [tier, tier/harvest/a.json]"] {
        assert!(clashes[0].contains(part), "{part}: {}", clashes[0]);
    }

    tree.write(
        ".headwater/corpora.yml",
        &format!(
            "allow:\n  - rule: {CLASH}\n    between: [tier/harvest/a.json, tier]\n    until: 2027-06-30\n    reason: accepted_deviation\n    note: the source renames its scheme next quarter\n"
        ),
    );
    let ran = tree.check();
    assert_eq!(ran.code, Some(0), "{ran:?}");
    assert!(ran.findings(CLASH).is_empty(), "{ran:?}");
    let hidden = ran.hidden(CLASH);
    assert_eq!(hidden.len(), 1, "{ran:?}");
    assert!(
        hidden[0].contains("suppressed at .headwater/corpora.yml:2 as accepted_deviation"),
        "{}",
        hidden[0]
    );
}

/// Clause 8 of the bar. The pinned file is in the read set with its digest,
/// so a gate names it when the export is replaced by one whose scheme
/// clashes, and no new input is needed for that.
#[test]
fn a_gate_names_the_pinned_export_when_one_with_a_clashing_scheme_replaces_it() {
    let tree = Tree::bare("gate");
    tree.tier(&[("a", &export("1.4", Some(&[BETA])))]);
    let root = tree.at.join(TIER);
    let read_set = tree.base.join("clean.readset");
    let read_set = read_set.to_str().expect("the read set path is UTF-8");
    let ran = headwater(
        &root,
        &["check", "--no-cache", "--now", NOW, "--read-set", read_set],
    );
    assert!(ran.moved().is_empty(), "{ran:?}");
    let gate = || headwater(&root, &["gate", "--read-set", read_set, "--now", NOW]);
    let still = gate();
    assert!(
        !still.out.contains("harvest/a.json"),
        "over an unchanged tree no reason names the export: {still:?}"
    );

    tree.write(
        &format!("{TIER}/harvest/a.json"),
        &export("1.4", Some(&[SPELLS_HW])),
    );
    let moved = gate();
    assert_ne!(moved.code, Some(0), "{moved:?}");
    assert!(
        moved.out.contains("harvest/a.json"),
        "the gate names the export: {moved:?}"
    );
}

/// The overlay additions of a publishing corpus: the package's scheme under
/// the namespace `PUB`, one more scheme, and two export profiles: `full`, and
/// `partner`, which filters out every `proposed` decision and counts what it withholds.
fn publisher(committed: bool) -> (String, String) {
    (
        "  identifier_schemes.adr_id.namespace: PUB\n  identifier_schemes.decision_id:\n    pattern: \"{namespace}-DR-{seq:04d}\"\n    namespace: BETA\n    allocation: reconcile-first\n".to_string(),
        format!(
            "add_to:\n  projections:\n    - kind: graph_export\n      profile: full\n      format: json\n      output: exports/full.json\n      committed: {committed}\n    - kind: graph_export\n      profile: partner\n      format: json\n      output: exports/partner.json\n      committed: false\n      filter: {{exclude: {{status: [proposed]}}}}\n      tombstone: counted\n"
        ),
    )
}

/// The `name`, `pattern`, `namespace` and `spells` of each scheme an export
/// states, in its order.
fn stated_schemes(value: &headwater_yaml::Value) -> Vec<(String, String, String, String)> {
    value
        .as_map()
        .and_then(|map| map.get("identifier_schemes"))
        .and_then(|schemes| schemes.value.as_seq())
        .expect("the export states `identifier_schemes`")
        .iter()
        .map(|scheme| {
            let field = |key: &str| text_at(&scheme.value, &[key]).expect("the field is there");
            (
                field("name"),
                field("pattern"),
                field("namespace"),
                field("spells"),
            )
        })
        .collect()
}

fn parsed(text: &str) -> headwater_yaml::Value {
    headwater_yaml::load(text).expect("the export parses").value
}

fn text_at(value: &headwater_yaml::Value, path: &[&str]) -> Option<String> {
    let mut at = value;
    for key in path {
        at = &at.as_map()?.get(key)?.value;
    }
    at.as_scalar().map(|scalar| scalar.text.clone())
}

/// Clauses 1 and 6 of the bar, from the writer's side. `headwater export`
/// states every scheme of the corpus, and a template built from each element
/// is the template the lock gives. It states the digest of the lock file. It
/// states the commit in a work tree with one commit and no change, and the
/// reason in each other case: a change under the root, a root git ignores, no
/// work tree, and a committed export that `generate` wrote.
#[test]
fn an_export_states_the_schemes_of_its_corpus_the_lock_digest_and_the_commit_or_why_not() {
    let tree = Tree::new("writer");
    let (add, more) = publisher(false);
    tree.corpus("pub", &add, &more, "");
    let root = tree.at.join("pub");
    let exported = || {
        let ran = headwater(&root, &["export", "--format", "json", "--profile", "full"]);
        assert_eq!(ran.code, Some(0), "{ran:?}");
        parsed(&ran.out)
    };

    // The schemes.
    let value = exported();
    assert_eq!(text_at(&value, &["export_version"]).as_deref(), Some("1.4"));
    assert_eq!(text_at(&value, &["version"]).as_deref(), Some("1.4"));
    let stated = stated_schemes(&value);
    assert_eq!(
        stated,
        vec![
            (
                "adr_id".to_string(),
                "{namespace}-ADR-{seq:04d}".to_string(),
                "PUB".to_string(),
                "PUB-ADR-{seq:04d}".to_string()
            ),
            (
                "decision_id".to_string(),
                "{namespace}-DR-{seq:04d}".to_string(),
                "BETA".to_string(),
                "BETA-DR-{seq:04d}".to_string()
            ),
        ],
        "every scheme of the corpus, sorted by name"
    );
    // A filtered profile states every scheme too (owner, 2026-12-04, on
    // #2221): a scheme it left out would be a clash that nothing reports.
    let filtered = headwater(
        &root,
        &["export", "--format", "json", "--profile", "partner"],
    );
    assert_eq!(filtered.code, Some(0), "{filtered:?}");
    let filtered = parsed(&filtered.out);
    assert_eq!(
        text_at(&filtered, &["profile", "filtered"]).as_deref(),
        Some("true"),
        "the second profile filters"
    );
    assert_eq!(
        stated_schemes(&filtered),
        stated,
        "a filtered profile states the schemes the full one states"
    );
    let lock = headwater_lock::at(&root).expect("the lock reads");
    let declared = lock
        .taxonomy
        .get("identifier_schemes")
        .and_then(|node| node.value.as_map())
        .expect("the lock declares schemes");
    assert_eq!(declared.entries().len(), stated.len());
    let probes = ["PUB-ADR-0001", "BETA-DR-0001", "HW-DR-0001", "BETA-DR-001"];
    for (name, pattern, namespace, _) in &stated {
        let body = declared
            .get(name)
            .and_then(|node| node.value.as_map())
            .expect("the lock declares the scheme");
        let of = |key: &str| {
            body.get(key)
                .and_then(|node| node.value.as_scalar())
                .map(|scalar| scalar.text.clone())
                .unwrap_or_default()
        };
        let from_lock =
            headwater_meta::identifier::Template::parse(&of("pattern"), &of("namespace"))
                .expect("the lock's pattern reads");
        let from_export = headwater_meta::identifier::Template::parse(pattern, namespace)
            .expect("the export's pattern reads");
        for probe in probes {
            assert_eq!(
                from_lock.admits(probe),
                from_export.admits(probe),
                "`{name}` admits `{probe}` the same from both"
            );
        }
        assert!(
            !from_lock.disjoint(&from_export),
            "`{name}` from the export meets itself from the lock"
        );
    }

    // The lock digest.
    let lock_bytes = std::fs::read(root.join(".headwater/taxonomy.lock")).expect("the lock reads");
    assert_eq!(
        text_at(&value, &["source", "lock"]),
        Some(headwater_hash::digest(&lock_bytes)),
        "`source.lock` is the SHA-256 of the lock file"
    );
    assert_eq!(text_at(&value, &["source", "lock_absent"]), None);

    // No commit yet.
    assert_eq!(text_at(&value, &["source", "commit"]), None);
    assert_eq!(
        text_at(&value, &["source", "commit_absent"]).as_deref(),
        Some("the repository of the corpus root has no commit")
    );

    // One commit, and no change.
    git(&tree.at, &["add", "-A"]);
    git(&tree.at, &["commit", "--quiet", "-m", "the corpus"]);
    let head = git(&tree.at, &["rev-parse", "HEAD"]);
    let value = exported();
    assert_eq!(text_at(&value, &["source", "commit"]), Some(head.clone()));
    assert_eq!(text_at(&value, &["source", "commit_absent"]), None);

    // A change under the root, tracked and then untracked.
    for (path, text) in [
        ("pub/.headwater/overlay.yml", None),
        ("pub/doc/note.txt", Some("a new file\n")),
    ] {
        let at = tree.at.join(path);
        let kept = std::fs::read_to_string(&at).ok();
        match text {
            Some(text) => tree.write(path, text),
            None => tree.write(
                path,
                &format!("{}\n# a comment\n", kept.clone().expect("it reads")),
            ),
        }
        let value = exported();
        assert_eq!(text_at(&value, &["source", "commit"]), None, "{path}");
        assert_eq!(
            text_at(&value, &["source", "commit_absent"]).as_deref(),
            Some("the work tree has a change under the corpus root that no commit holds"),
            "{path}"
        );
        match kept {
            Some(kept) => tree.write(path, &kept),
            None => std::fs::remove_file(&at).expect("the file leaves"),
        }
    }
    // A change beside the root is not a change of this corpus.
    tree.write("beside.txt", "another corpus\n");
    assert_eq!(text_at(&exported(), &["source", "commit"]), Some(head));

    // A root that git ignores.
    tree.write(".gitignore", "/pub/\n");
    git(&tree.at, &["rm", "-r", "--quiet", "--cached", "pub"]);
    let value = exported();
    assert_eq!(text_at(&value, &["source", "commit"]), None);
    assert_eq!(
        text_at(&value, &["source", "commit_absent"]).as_deref(),
        Some("the corpus root is in no git work tree, or git ignores it")
    );
}

/// Clause 6, the two cases with no work tree. An export from a corpus in no
/// git work tree states the reason, and a committed export that `generate`
/// wrote states its own reason and the same lock digest.
#[test]
fn an_export_outside_a_work_tree_and_a_committed_export_each_state_why_they_name_no_commit() {
    let tree = Tree::bare("no-work-tree");
    let (add, more) = publisher(true);
    tree.corpus("pub", &add, &more, "");
    let root = tree.at.join("pub");
    let lock = headwater_hash::digest(
        &std::fs::read(root.join(".headwater/taxonomy.lock")).expect("the lock reads"),
    );

    let ran = headwater(&root, &["export", "--format", "json", "--profile", "full"]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    let value = parsed(&ran.out);
    assert_eq!(text_at(&value, &["source", "lock"]), Some(lock.clone()));
    assert_eq!(text_at(&value, &["source", "commit"]), None);
    assert_eq!(
        text_at(&value, &["source", "commit_absent"]).as_deref(),
        Some("the corpus root is in no git work tree, or git ignores it")
    );

    let generated = headwater(&root, &["generate"]);
    assert_eq!(generated.code, Some(0), "{generated:?}");
    let written =
        std::fs::read_to_string(root.join("exports/full.json")).expect("the export is written");
    let value = parsed(&written);
    assert_eq!(text_at(&value, &["source", "lock"]), Some(lock));
    assert_eq!(text_at(&value, &["source", "commit"]), None);
    let why = text_at(&value, &["source", "commit_absent"]).expect("it says why");
    assert!(
        why.contains("`headwater generate` wrote this export")
            && why.contains("cannot name the commit that holds it"),
        "{why}"
    );
    // And the gate that holds the file by byte passes over it.
    let held = headwater(&root, &["generate", "--check"]);
    assert_eq!(held.code, Some(0), "{held:?}");
}

/// The export a publisher writes is one a tier can pin: the reader takes the
/// schemes the writer states. The publisher's schemes are clear of the
/// tier's, so the pin passes, and the pin is of a real 1.4 export and not of
/// one this file typed.
#[test]
fn a_tier_reads_the_schemes_of_an_export_the_binary_wrote() {
    let tree = Tree::bare("round-trip");
    let (add, more) = publisher(false);
    tree.corpus("pub", &add, &more, "");
    tree.write(
        "pub/doc/adr/0001-the-ledger.md",
        &record(&[]).replace("TIER-ADR-0001", "PUB-ADR-0001"),
    );
    let ran = headwater(
        &tree.at.join("pub"),
        &["export", "--format", "json", "--profile", "full"],
    );
    assert_eq!(ran.code, Some(0), "{ran:?}");
    assert!(ran.out.contains("\"PUB-ADR-0001\""), "{}", ran.out);

    tree.tier(&[("a", &ran.out)]);
    tree.write(
        &format!("{TIER}/doc/adr/0001-the-order-store.md"),
        &record(&["a"]).replace("- SVC-1", "- PUB-ADR-0001"),
    );
    let checked = tree.check();
    assert_eq!(checked.code, Some(0), "{checked:?}");
    assert!(checked.moved().is_empty(), "{checked:?}");

    // The publisher moves its second scheme onto the tier's, exports again,
    // and the tier that pins the new file is told.
    tree.write(
        "pub/.headwater/overlay.yml",
        &format!(
            "add:\n{}{more}",
            add.replace("namespace: BETA", "namespace: HW")
        ),
    );
    tree.resolve("pub");
    let ran = headwater(
        &tree.at.join("pub"),
        &["export", "--format", "json", "--profile", "full"],
    );
    assert_eq!(ran.code, Some(0), "{ran:?}");
    tree.repin(&["a"], "a", &ran.out);
    let checked = tree.check();
    let clashes = checked.findings(CLASH);
    assert_eq!(clashes.len(), 1, "{checked:?}");
    assert!(
        clashes[0]
            .contains("`identifier_schemes.decision_id.pattern` of the pinned export `harvests.a`"),
        "{}",
        clashes[0]
    );
}
