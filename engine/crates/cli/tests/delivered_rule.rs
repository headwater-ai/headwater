// SPDX-License-Identifier: Apache-2.0
//! A rule file that a hub generated and delivered to a consumer
//! ([#2557](https://github.com/headwater-ai/headwater/issues/2557)).
//!
//! A hub writes a rule file with a real `agent_rules` projection, and a tool
//! of the organization delivers the bytes to a consumer. No declaration of the
//! consumer writes that path, so `headwater generate --check` named the file
//! as a marked file that nothing writes. The consumer states the file and the
//! package of the hub in the `delivered` block of its declaration.
//!
//! # The assertion that matters
//!
//! The first case holds a second marked file beside the stated one, which no
//! entry names. It is still an orphan in the run that accepts the stated file.
//! A fix that dropped the orphan rule for a rule directory would pass every
//! other line of the case and fail there.
//!
//! No case types a marker. Each delivered file is what the hub's engine wrote.

use std::path::{Path, PathBuf};
use std::process::Command;

const DECLARATION: &str = ".headwater/taxonomy.yml";
const LOCK: &str = ".headwater/taxonomy.lock";

/// The rule file that the hub generates, and the path it is delivered to.
const RULE: &str = ".github/instructions/api-design.instructions.md";

/// A second path, which holds the same delivered bytes.
const OTHER: &str = ".github/instructions/other.instructions.md";

/// The package that every tree here installs, which stands for the hub.
const HUB: &str = "headwater/standard";

const ACCEPTED: &str = "delivered by another repository, and not written here";
const REFUSED: &str = "stated as delivered, and refused";
const ORPHANED: &str = "marked, and written by no declaration";

/// The namespaces every tree declares, with no projection.
const OVERLAY: &str = "add:\n  identifier_schemes.standard_id.namespace: SCR\n  identifier_schemes.functional_spec_id.namespace: SCR\n  identifier_schemes.technical_spec_id.namespace: SCR\n  identifier_schemes.decision_id.namespace: SCR\n";

/// The projection of the hub: rule files for the `standards` shelf.
const PROJECTION: &str = "add_to:\n  projections:\n    - kind: agent_rules\n      for: [standards]\n      output: \".github/instructions/{name}.instructions.md\"\n      budget: {per_file: 600, aggregate: 8192}\n";

fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../..")
        .canonicalize()
        .expect("the repository root resolves")
}

#[derive(Debug)]
struct Ran {
    code: Option<i32>,
    out: String,
    err: String,
}

impl Ran {
    fn said(&self) -> String {
        format!("{}{}", self.out, self.err)
    }
}

/// A scratch tree that removes itself. The label keeps two cases apart,
/// because cargo runs them as threads of one process.
struct Root(PathBuf);

impl Root {
    fn scratch(label: &str) -> Root {
        let at = std::env::temp_dir().join(format!(
            "headwater-cli-delivered-rule-{}-{label}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&at);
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

/// Run a verb, hold its exit status, and give what it said.
fn exits(root: &Path, arguments: &[&str], code: i32) -> Ran {
    let ran = run(root, arguments);
    assert_eq!(ran.code, Some(code), "`{}`: {ran:?}", arguments.join(" "));
    ran
}

fn write(path: &Path, text: &str) {
    std::fs::create_dir_all(path.parent().expect("the path has a parent"))
        .expect("the parent is made");
    std::fs::write(path, text).expect("the file is written");
}

fn read(path: &Path) -> String {
    std::fs::read_to_string(path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}

fn copy_tree(from: &Path, to: &Path) {
    for entry in std::fs::read_dir(from).expect("the directory reads") {
        let entry = entry.expect("the entry reads");
        let target = to.join(entry.file_name());
        match entry.file_type().expect("the type reads").is_dir() {
            true => copy_tree(&entry.path(), &target),
            false => {
                std::fs::create_dir_all(to).expect("the directory is made");
                std::fs::copy(entry.path(), &target).expect("the file is copied");
            }
        }
    }
}

/// The real maintained source, published into `<root>/release`, and the
/// version and digest a consumer pins it by.
fn publish(root: &Root) -> (PathBuf, String, String) {
    let artifact = root.0.join("release");
    let output = Command::new(env!("CARGO_BIN_EXE_headwater"))
        .arg("taxonomy")
        .arg("publish")
        .arg("--from")
        .arg(repository().join("taxonomy-source/headwater-standard"))
        .arg("--out")
        .arg(&artifact)
        .arg("--root")
        .arg(repository())
        .output()
        .expect("the binary runs");
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let release = headwater_resolve::release::read(
        &std::fs::read_to_string(artifact.join("release.yml")).expect("the release reads"),
    )
    .expect("the published record reads");
    let manifest =
        std::fs::read_to_string(artifact.join("package.yml")).expect("the manifest reads");
    let version = manifest
        .lines()
        .find_map(|line| line.strip_prefix("version: "))
        .expect("the manifest declares a version")
        .trim()
        .to_string();
    (artifact, version, release.digest)
}

/// The Beacon corpus of the `standards-spec` entry at `tree`, with the
/// package installed and the lock resolved. `projections` is the `add_to`
/// block of its overlay, or nothing. The API design standard governs
/// `src/api/**`, so a tree that declares [`PROJECTION`] writes [`RULE`].
fn assemble(published: &(PathBuf, String, String), tree: &Path, projections: &str) {
    let (artifact, version, digest) = published;
    copy_tree(
        &repository().join("docs/taxonomies/standards-spec/fixtures/corpus/docs"),
        &tree.join("docs"),
    );
    let standard = tree.join("docs/standards/api-design.md");
    let text = read(&standard);
    assert!(text.contains("relations:\n"), "{text}");
    write(
        &standard,
        &text.replacen(
            "relations:\n",
            "relations:\n  governs:\n    - src/api/**\n",
            1,
        ),
    );
    write(&tree.join("src/api/x.rs"), "fn main() {}\n");
    write(
        &tree.join(".headwater/overlay.yml"),
        &format!("{OVERLAY}{projections}"),
    );
    write(
        &tree.join(DECLARATION),
        &format!(
            "taxonomy:\n  package: {HUB}\n  version: {version}\n  digest: {digest}\n  bundles: [standards-spec]\n  overlay: .headwater/overlay.yml\ncorpus:\n  root: docs\n"
        ),
    );
    exits(
        tree,
        &[
            "taxonomy",
            "vendor",
            artifact.to_str().expect("the artifact is UTF-8"),
        ],
        0,
    );
    exits(tree, &["taxonomy", "resolve"], 0);
}

/// A hub that generated [`RULE`], and a consumer that declares no projection.
/// The answer is the consumer and the bytes that the hub's engine wrote, which
/// nothing has delivered yet.
fn hub_and_consumer(root: &Root) -> (PathBuf, String) {
    let published = publish(root);
    let hub = root.0.join("hub");
    assemble(&published, &hub, PROJECTION);
    exits(&hub, &["generate"], 0);
    let bytes = read(&hub.join(RULE));
    assert!(
        bytes.contains("headwater:generated"),
        "the hub's engine marked the rule file\n{bytes}"
    );
    let consumer = root.0.join("consumer");
    assemble(&published, &consumer, "");
    exits(&consumer, &["generate"], 0);
    (consumer, bytes)
}

/// The `delivered` block with one entry for each `(path, by)`.
fn statement(entries: &[(&str, &str)]) -> String {
    let mut block = String::from("delivered:\n");
    for (path, by) in entries {
        block.push_str(&format!("  - path: {path}\n    by: {by}\n"));
    }
    block
}

/// Write the declaration of `tree` as `base` and then `block`.
fn state(tree: &Path, base: &str, block: &str) {
    write(&tree.join(DECLARATION), &format!("{base}{block}"));
}

/// Whether `out` has `heading`, then `path` on the next line, then a line that
/// holds every one of `words`.
fn names(out: &str, heading: &str, path: &str, words: &[&str]) -> bool {
    let lines: Vec<&str> = out.lines().collect();
    let Some(start) = lines.iter().position(|line| *line == heading) else {
        return false;
    };
    lines[start + 1..]
        .iter()
        .take_while(|line| line.starts_with(' '))
        .collect::<Vec<_>>()
        .windows(2)
        .any(|pair| pair[0].trim() == path && words.iter().all(|word| pair[1].contains(word)))
}

#[test]
fn a_rule_file_that_a_hub_generated_is_accepted_where_the_consumer_states_it_and_a_marked_file_that_no_entry_names_is_still_an_orphan(
) {
    let root = Root::scratch("decisive");
    let (consumer, bytes) = hub_and_consumer(&root);
    let base = read(&consumer.join(DECLARATION));
    let lock = read(&consumer.join(LOCK));
    write(&consumer.join(RULE), &bytes);

    // The adopter's reproduction: with no statement, both runs fail on the
    // delivered file.
    let checked = exits(&consumer, &["generate", "--check"], 1);
    assert!(
        names(
            &checked.out,
            ORPHANED,
            RULE,
            &["no declaration writes this path"]
        ),
        "with no statement the delivered file is an orphan\n{checked:?}"
    );
    exits(&consumer, &["generate"], 1);

    // With the statement, both runs pass, name the file and its hub, and
    // leave the bytes.
    state(&consumer, &base, &statement(&[(RULE, HUB)]));
    for arguments in [&["generate"][..], &["generate", "--check"][..]] {
        let ran = exits(&consumer, arguments, 0);
        assert!(
            names(&ran.out, ACCEPTED, RULE, &[HUB, "did not write this file"]),
            "`{}` names the accepted file and its hub\n{ran:?}",
            arguments.join(" ")
        );
        assert!(!ran.out.contains(ORPHANED), "{ran:?}");
        assert_eq!(read(&consumer.join(RULE)), bytes, "the bytes do not move");
    }

    // The statement is not a source of the lock: nothing reports a stale
    // lock, and a resolve writes the same lock.
    let strict = run(&consumer, &["check", "--strict"]);
    assert!(!strict.said().contains("taxonomy.lock.stale"), "{strict:?}");
    exits(&consumer, &["taxonomy", "resolve"], 0);
    assert_eq!(read(&consumer.join(LOCK)), lock, "the lock does not move");

    // The assertion that matters. A second marked file, which no entry names,
    // is an orphan in the run that accepts the stated one.
    write(&consumer.join(OTHER), &bytes);
    let checked = exits(&consumer, &["generate", "--check"], 1);
    assert!(
        names(
            &checked.out,
            ORPHANED,
            OTHER,
            &["no declaration writes this path"]
        ),
        "the file that no entry names is an orphan\n{checked:?}"
    );
    assert!(
        !names(&checked.out, ORPHANED, RULE, &[]),
        "the stated file is not an orphan\n{checked:?}"
    );
    assert!(
        names(&checked.out, ACCEPTED, RULE, &[HUB]),
        "the stated file is still named as accepted\n{checked:?}"
    );
    let refused = exits(&consumer, &["generate"], 1);
    assert!(
        names(&refused.out, ORPHANED, OTHER, &[]),
        "a write refuses on the same file\n{refused:?}"
    );
    assert_eq!(
        read(&consumer.join(OTHER)),
        bytes,
        "a refused write deletes nothing"
    );

    // An entry for each file accepts both.
    state(&consumer, &base, &statement(&[(RULE, HUB), (OTHER, HUB)]));
    let both = exits(&consumer, &["generate", "--check"], 0);
    assert!(names(&both.out, ACCEPTED, RULE, &[HUB]), "{both:?}");
    assert!(names(&both.out, ACCEPTED, OTHER, &[HUB]), "{both:?}");
}

#[test]
fn an_entry_that_the_tree_does_not_bear_out_is_refused_and_named() {
    let root = Root::scratch("refused");
    let (consumer, bytes) = hub_and_consumer(&root);
    let base = read(&consumer.join(DECLARATION));
    write(&consumer.join(RULE), &bytes);

    // A hub that no installed package carries. The file is not accepted, so
    // it is an orphan too.
    state(&consumer, &base, &statement(&[(RULE, "acme/absent")]));
    for arguments in [&["generate", "--check"][..], &["generate"][..]] {
        let ran = exits(&consumer, arguments, 1);
        assert!(
            names(
                &ran.out,
                REFUSED,
                RULE,
                &[
                    "`delivered`",
                    "by: acme/absent",
                    "no package named `acme/absent`"
                ]
            ),
            "an unknown hub is refused, with the key and the value\n{ran:?}"
        );
        assert!(names(&ran.out, ORPHANED, RULE, &[]), "{ran:?}");
        assert!(!ran.out.contains(ACCEPTED), "{ran:?}");
        assert_eq!(read(&consumer.join(RULE)), bytes);
    }

    // A stated path that holds a file a person wrote.
    let authored = "---\napplyTo: \"src/**\"\n---\nWritten by a person.\n";
    write(&consumer.join(RULE), authored);
    state(&consumer, &base, &statement(&[(RULE, HUB)]));
    for arguments in [&["generate", "--check"][..], &["generate"][..]] {
        let ran = exits(&consumer, arguments, 1);
        assert!(
            names(
                &ran.out,
                REFUSED,
                RULE,
                &["`delivered`", "no file with a generated-file marker"]
            ),
            "an unmarked file at a stated path is refused\n{ran:?}"
        );
        assert!(!ran.out.contains(ACCEPTED), "{ran:?}");
        assert_eq!(read(&consumer.join(RULE)), authored);
    }

    // A stated path that holds no file.
    std::fs::remove_file(consumer.join(RULE)).expect("the file is removed");
    let ran = exits(&consumer, &["generate", "--check"], 1);
    assert!(
        names(
            &ran.out,
            REFUSED,
            RULE,
            &["`delivered`", "no file with a generated-file marker"]
        ),
        "a stated path with no file is refused\n{ran:?}"
    );
    // A refused entry refuses the run before its first write, so a file that
    // the run would write is not written.
    let descriptor = consumer.join(".headwater/corpus.json");
    std::fs::remove_file(&descriptor).expect("the descriptor is removed");
    let ran = exits(&consumer, &["generate"], 1);
    assert!(
        ran.err.contains("refused before its first write"),
        "{ran:?}"
    );
    // The closing sentence of each run is about the entry. No marked file is
    // in this tree, so a sentence about one is false.
    for ran in [&ran, &exits(&consumer, &["generate", "--check"], 1)] {
        assert!(
            ran.err
                .contains("states 1 entry that this tree does not bear out")
                && ran.err.contains(RULE),
            "{ran:?}"
        );
        assert!(!ran.err.contains("a marked file is committed"), "{ran:?}");
    }
    assert!(
        !descriptor.exists(),
        "a refused run writes nothing\n{ran:?}"
    );
    assert!(!consumer.join(RULE).exists(), "a run writes no stated file");

    // With the delivered file back, the same entry is accepted, and the run
    // writes what it owes.
    write(&consumer.join(RULE), &bytes);
    exits(&consumer, &["generate"], 0);
    assert!(descriptor.exists());
    exits(&consumer, &["generate", "--check"], 0);
}

#[test]
fn a_stated_path_that_a_declaration_of_this_repository_writes_is_refused_and_names_both() {
    let root = Root::scratch("declared");
    let published = publish(&root);
    let hub = root.0.join("hub");
    assemble(&published, &hub, PROJECTION);
    exits(&hub, &["generate"], 0);
    exits(&hub, &["generate", "--check"], 0);
    let bytes = read(&hub.join(RULE));
    let base = read(&hub.join(DECLARATION));

    state(&hub, &base, &statement(&[(RULE, HUB)]));
    for arguments in [&["generate", "--check"][..], &["generate"][..]] {
        let ran = exits(&hub, arguments, 1);
        assert!(
            names(
                &ran.out,
                REFUSED,
                RULE,
                &[
                    "`delivered`",
                    "`agent_rules` declaration",
                    "names the same path"
                ]
            ),
            "the entry and the declaration are both named\n{ran:?}"
        );
        assert!(!ran.out.contains(ACCEPTED), "{ran:?}");
        assert_eq!(read(&hub.join(RULE)), bytes);
    }
}

/// Each refused entry is reported, and not the first one alone.
#[test]
fn two_entries_with_no_marked_file_are_both_refused_and_named() {
    let root = Root::scratch("both");
    let (consumer, _) = hub_and_consumer(&root);
    let base = read(&consumer.join(DECLARATION));
    let (first, second) = ("docs/standards/a.md", "docs/standards/b.md");
    state(&consumer, &base, &statement(&[(first, HUB), (second, HUB)]));
    for arguments in [&["generate", "--check"][..], &["generate"][..]] {
        let ran = exits(&consumer, arguments, 1);
        for path in [first, second] {
            assert!(
                names(
                    &ran.out,
                    REFUSED,
                    path,
                    &["no file with a generated-file marker"]
                ),
                "`{path}` is refused for the file\n{ran:?}"
            );
        }
        assert!(
            ran.err
                .contains("states 2 entries that this tree does not bear out")
                && ran.err.contains(first)
                && ran.err.contains(second),
            "{ran:?}"
        );
    }
}

/// Whether a `check` run reported a `generated.marker.unclaimed` finding. The
/// report wraps its lines, so the words of the finding are read with every
/// run of white space as one space. The name of the rule alone proves nothing,
/// because the coverage of every run lists it.
fn unclaimed(ran: &Ran) -> bool {
    ran.out
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .contains("no projection declaration of this taxonomy can write this path")
}

#[test]
fn a_stated_file_inside_the_corpus_root_passes_check_and_generate_check_together() {
    let root = Root::scratch("inside");
    let (consumer, bytes) = hub_and_consumer(&root);
    let base = read(&consumer.join(DECLARATION));
    let inside = "docs/standards/delivered.md";
    let clean = run(&consumer, &["check", "--strict"]);
    write(&consumer.join(inside), &bytes);

    let checked = run(&consumer, &["check", "--strict"]);
    assert!(
        unclaimed(&checked),
        "with no statement `check` reports the marked file\n{checked:?}"
    );
    assert_eq!(checked.code, Some(1), "{checked:?}");
    let generated = exits(&consumer, &["generate", "--check"], 1);
    assert!(
        names(&generated.out, ORPHANED, inside, &[]),
        "{generated:?}"
    );

    state(&consumer, &base, &statement(&[(inside, HUB)]));
    let checked = run(&consumer, &["check", "--strict"]);
    assert!(
        !unclaimed(&checked),
        "`check` does not report a file that `generate` accepts\n{checked:?}"
    );
    assert_eq!(checked.code, clean.code, "{checked:?}");
    let generated = exits(&consumer, &["generate", "--check"], 0);
    assert!(
        names(&generated.out, ACCEPTED, inside, &[HUB]),
        "{generated:?}"
    );

    // An entry that `generate` refuses is not one that `check` accepts.
    state(&consumer, &base, &statement(&[(inside, "acme/absent")]));
    let checked = run(&consumer, &["check", "--strict"]);
    assert!(
        unclaimed(&checked),
        "`check` reports the file of an entry whose hub is not installed\n{checked:?}"
    );
    exits(&consumer, &["generate", "--check"], 1);

    // A marked page in the root does not satisfy an entry for another page:
    // the entry is refused for its own path, and the marked page is an orphan.
    let absent = "docs/standards/nope.md";
    state(&consumer, &base, &statement(&[(absent, HUB)]));
    let generated = exits(&consumer, &["generate", "--check"], 1);
    assert!(
        names(
            &generated.out,
            REFUSED,
            absent,
            &["no file with a generated-file marker"]
        ),
        "{generated:?}"
    );
    assert!(
        names(&generated.out, ORPHANED, inside, &[]),
        "{generated:?}"
    );
    assert!(!generated.out.contains(ACCEPTED), "{generated:?}");
}

#[test]
fn a_delivered_block_that_the_engine_cannot_read_is_refused_and_named() {
    let root = Root::scratch("shape");
    let (consumer, bytes) = hub_and_consumer(&root);
    let base = read(&consumer.join(DECLARATION));
    write(&consumer.join(RULE), &bytes);

    let forms: [(&str, &str); 12] = [
        // A repeated path is refused where another entry stands between the
        // two, and the refusal names the later entry and the `by` of the first.
        (
            "delivered:\n  - path: a/b.md\n    by: headwater/standard\n  - path: a/c.md\n    by: headwater/standard\n  - path: a/b.md\n    by: acme/other\n",
            "`delivered[2]` names `a/b.md`, which an earlier entry names with `by: headwater/standard`",
        ),
        (
            "delivered:\n  - path: 'a\\b.md'\n    by: headwater/standard\n",
            "not the path of one file",
        ),
        (
            "delivered:\n  - path: a/b/\n    by: headwater/standard\n",
            "not the path of one file",
        ),
        ("delivered: true\n", "not a list"),
        ("delivered: []\n", "empty list"),
        ("delivered:\n  - a/b.md\n", "`delivered[0]` is not a mapping"),
        (
            "delivered:\n  - path: a/b.md\n",
            "`delivered[0]` has no `by`",
        ),
        (
            "delivered:\n  - by: headwater/standard\n",
            "`delivered[0]` has no `path`",
        ),
        (
            "delivered:\n  - path: a/b.md\n    by: headwater/standard\n    from: x\n",
            "`delivered[0]` holds `from`",
        ),
        (
            "delivered:\n  - path: \".github/instructions/*.md\"\n    by: headwater/standard\n",
            "never a pattern",
        ),
        (
            "delivered:\n  - path: a/b.md\n    by: headwater/standard\n  - path: a/b.md\n    by: headwater/standard\n",
            "`delivered[1]` names `a/b.md`",
        ),
        (
            "delivered:\n  - path: /a/b.md\n    by: headwater/standard\n",
            "not the path of one file",
        ),
    ];
    for (block, words) in forms {
        state(&consumer, &base, block);
        for arguments in [&["generate", "--check"][..], &["generate"][..]] {
            let ran = run(&consumer, arguments);
            assert_ne!(ran.code, Some(0), "{block}: {ran:?}");
            let said = ran.said();
            assert!(
                said.contains(DECLARATION) && said.contains(words),
                "{block}: the refusal names the declaration and says `{words}`\n{ran:?}"
            );
            assert!(!said.contains(ACCEPTED), "{block}: {ran:?}");
        }
        assert_eq!(read(&consumer.join(RULE)), bytes);
    }
}

/// A member whose value is null names nothing, so `taxonomy resolve` refuses
/// it with the words of a member that is not there (#2910).
#[test]
fn a_null_member_of_an_entry_is_refused_as_an_absent_one() {
    let root = Root::scratch("null-member");
    let (consumer, _) = hub_and_consumer(&root);
    let base = read(&consumer.join(DECLARATION));
    for (entry, words) in [
        (
            "path:\n    by: headwater/standard",
            "`delivered[0]` has no `path`",
        ),
        (
            "path: ~\n    by: headwater/standard",
            "`delivered[0]` has no `path`",
        ),
        ("path: a/b.md\n    by:", "`delivered[0]` has no `by`"),
        ("path: a/b.md\n    by: null", "`delivered[0]` has no `by`"),
    ] {
        state(&consumer, &base, &format!("delivered:\n  - {entry}\n"));
        let ran = exits(&consumer, &["taxonomy", "resolve"], 1);
        assert!(ran.said().contains(words), "{entry}: {ran:?}");
    }
}
