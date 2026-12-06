// SPDX-License-Identifier: Apache-2.0
//! Every publisher verb, over a package that this repository does not consume.
//!
//! # Why this target exists
//!
//! Until #2199 every case of `publish`, `vendor`, `diff` and `conformance` ran
//! over `headwater/standard` or over an assembly of it. A verb can hold a
//! property of that one package as if it were a property of every package, and
//! no case over the one package can show that. So these cases run the built
//! binary over `taxonomy-source/headwater-decision-records/`, which is the
//! second package this repository publishes. Its manifest declares no bundle
//! library, no assembly and no migration, and its taxonomy shares no
//! declaration with the standard one.
//!
//! # What the cases read from the package, and what they do not
//!
//! The package name, the version, the digest and the conformance rule names all
//! come from the files of the package or from the release record that `publish`
//! wrote. No case holds one of them as a constant, so a release of the package
//! moves no line here, and a checkout that changed the line endings of the
//! source changes the digest on both sides of every comparison.
//!
//! The cases do know the shape of the taxonomy: the shelf is `doc/adr/`, the
//! scheme is `adr_id`, and `deprecated` is a status. A change to one of those
//! in the package is a change to what an adopter's records must say, and a red
//! case here is the right notice of it.
//!
//! # The comparison the engine refuses
//!
//! #2199 asked for `taxonomy diff` of the second package against
//! `headwater/standard`. The engine refuses that comparison before it measures
//! a dimension, because two packages are not two versions of one. The last
//! case holds the refusal in both directions, and for `taxonomy migrate`, which
//! refuses in the same words. The dimensions are asserted over two versions of
//! the second package instead.

use headwater_yaml::Value;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Where the second package is authored, from the repository root.
const SOURCE: &str = "taxonomy-source/headwater-decision-records";

/// The clock every dated run reads, so that no case moves with the calendar.
const NOW: &str = "2026-12-03";

/// The six dimensions `taxonomy diff` reports, in the order it reports them.
const DIMENSIONS: [&str; 6] = [
    "classification",
    "instance_validity",
    "consequence",
    "projection",
    "identifier",
    "addressability",
];

fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../..")
        .canonicalize()
        .expect("the repository root resolves")
}

/// A scratch tree that removes itself, named for the case that made it.
struct Scratch(PathBuf);

impl Scratch {
    fn new(label: &str) -> Scratch {
        let at = std::env::temp_dir().join(format!(
            "headwater-cli-second-package-{}-{label}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&at);
        std::fs::create_dir_all(&at).expect("the scratch tree is made");
        Scratch(at)
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// One run of the binary: its exit status, and the two streams kept apart.
#[derive(Debug)]
struct Ran {
    code: Option<i32>,
    out: String,
    err: String,
}

/// Run a verb against the repository at `root`.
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

fn utf8(path: &Path) -> &str {
    path.to_str().expect("the path is UTF-8")
}

fn write(path: &Path, text: &str) {
    std::fs::create_dir_all(path.parent().expect("the file has a directory"))
        .expect("the directory is made");
    std::fs::write(path, text).expect("the file is written");
}

fn read(path: &Path) -> String {
    std::fs::read_to_string(path)
        .unwrap_or_else(|error| panic!("{} reads: {error}", path.display()))
}

fn yaml(path: &Path) -> Value {
    headwater_yaml::load(&read(path))
        .unwrap_or_else(|errors| panic!("{} parses: {errors:?}", path.display()))
        .value
}

/// A member of a parsed document, by the keys that lead to it.
fn at<'a>(value: &'a Value, path: &[&str]) -> &'a Value {
    path.iter().fold(value, |value, key| {
        &value
            .as_map()
            .and_then(|map| map.get(key))
            .unwrap_or_else(|| panic!("the document has `{}`: {value:?}", path.join(".")))
            .value
    })
}

/// A scalar member of a parsed document, as text.
fn word(value: &Value, path: &[&str]) -> String {
    let scalar = at(value, path)
        .as_scalar()
        .unwrap_or_else(|| panic!("`{}` is a scalar", path.join(".")));
    headwater_yaml::core_schema::as_str(scalar).to_string()
}

/// The scalar `key` of each entry of a list member.
fn each(value: &Value, path: &[&str], key: &[&str]) -> Vec<String> {
    at(value, path)
        .as_seq()
        .unwrap_or_else(|| panic!("`{}` is a list", path.join(".")))
        .iter()
        .map(|entry| word(&entry.value, key))
        .collect()
}

/// What the authored manifest says the package is: its name and its version.
fn identity() -> (String, String) {
    let manifest = yaml(&repository().join(SOURCE).join("package.yml"));
    (word(&manifest, &["package"]), word(&manifest, &["version"]))
}

/// Publish the package at `source` into `out`, and return the digest that the
/// release record states.
fn publish(source: &Path, out: &Path, name: &str, version: &str) -> String {
    let ran = run(
        &repository(),
        &[
            "taxonomy",
            "publish",
            "--from",
            utf8(source),
            "--out",
            utf8(out),
        ],
    );
    assert_eq!(ran.code, Some(0), "{ran:?}");
    assert!(
        ran.out.contains(&format!("published {name} {version}")),
        "{ran:?}"
    );
    let digest = word(&yaml(&out.join("release.yml")), &["release", "digest"]);
    assert!(
        ran.out.contains(&format!("digest {digest}")),
        "`publish` prints the digest its release record states: {ran:?}"
    );
    digest
}

/// One decision record of the consumer, as a person would have written it.
fn record(number: u32, slug: &str, status: &str, title: &str) -> (String, String) {
    (
        format!("doc/adr/{number:04}-{slug}.md"),
        format!(
            "---\nid: ACME-ADR-{number:04}\nstatus: {status}\ndate: 2026-01-15\nsummary: {title}\n---\n\n# {title}\n\n## Context\n\nThe order service needs a store that holds a transaction across two tables.\n\n## Decision\n\n{title}.\n\n## Consequences\n\nThe team operates one more service, and a schema change needs a migration.\n"
        ),
    )
}

/// The record that stands at `deprecated`, which is the status the break case
/// removes.
const DEPRECATED_RECORD: &str = "doc/adr/0002-keep-orders-in-flat-files.md";

/// The record that stands at `accepted`, which no case removes.
const ACCEPTED_RECORD: &str = "doc/adr/0001-use-postgresql-for-the-order-store.md";

/// A consumer of the published artifact, in the state an adopter reaches: the
/// pin names the artifact, the overlay supplies only the namespace, the package
/// is vendored, the lock is resolved, two records are on the shelf, and the
/// projections are generated.
fn consumer(
    scratch: &Scratch,
    artifact: &Path,
    name: &str,
    version: &str,
    digest: &str,
) -> PathBuf {
    let consumer = scratch.path().join("consumer");
    write(
        &consumer.join(".headwater/taxonomy.yml"),
        &format!(
            "taxonomy:\n  package: {name}\n  version: {version}\n  digest: {digest}\n  overlay: .headwater/overlay.yml\ncorpus:\n  root: doc\n"
        ),
    );
    write(
        &consumer.join(".headwater/overlay.yml"),
        "add:\n  identifier_schemes.adr_id.namespace: ACME\n",
    );
    for (number, slug, status, title) in [
        (
            1,
            "use-postgresql-for-the-order-store",
            "accepted",
            "The order store is PostgreSQL",
        ),
        (
            2,
            "keep-orders-in-flat-files",
            "deprecated",
            "Orders stay in flat files",
        ),
    ] {
        let (path, text) = record(number, slug, status, title);
        write(&consumer.join(&path), &text);
        write(
            &consumer.join(format!(".headwater/ids/adr_id/ACME-ADR-{number:04}")),
            &format!("{path}\n"),
        );
    }
    assert!(consumer.join(ACCEPTED_RECORD).is_file());
    assert!(consumer.join(DEPRECATED_RECORD).is_file());

    let vendored = run(&consumer, &["taxonomy", "vendor", utf8(artifact)]);
    assert_eq!(vendored.code, Some(0), "{vendored:?}");
    let resolved = run(&consumer, &["taxonomy", "resolve"]);
    assert_eq!(resolved.code, Some(0), "{resolved:?}");
    let generated = run(&consumer, &["generate"]);
    assert_eq!(generated.code, Some(0), "{generated:?}");
    consumer
}

/// Publish the second package as authored, and stand a consumer on it.
fn adopted(scratch: &Scratch) -> (PathBuf, PathBuf, String, String, String) {
    let (name, version) = identity();
    let artifact = scratch.path().join("release");
    let digest = publish(&repository().join(SOURCE), &artifact, &name, &version);
    let consumer = consumer(scratch, &artifact, &name, &version, &digest);
    (consumer, artifact, name, version, digest)
}

fn copy_tree(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).expect("the copy's directory is made");
    for entry in std::fs::read_dir(from).expect("the source lists") {
        let entry = entry.expect("the entry reads");
        let target = to.join(entry.file_name());
        if entry.file_type().expect("the entry has a type").is_dir() {
            copy_tree(&entry.path(), &target);
        } else {
            std::fs::copy(entry.path(), &target).expect("the file copies");
        }
    }
}

/// A copy of the authored source at a later version, with `edit` applied to its
/// taxonomy source, published under `label`. The version moves in both files
/// that state it, and a copy that states it nowhere is a panic and not a
/// republish of the same version.
fn republish(
    scratch: &Scratch,
    label: &str,
    name: &str,
    from: &str,
    to: &str,
    edit: impl Fn(String) -> String,
) -> PathBuf {
    let source = scratch.path().join(format!("source-{label}"));
    copy_tree(&repository().join(SOURCE), &source);
    let stated = format!("version: {from}");
    for file in ["package.yml", "taxonomy.yml"] {
        let text = read(&source.join(file));
        assert_eq!(
            text.lines()
                .filter(|line| line.trim_end() == stated)
                .count(),
            1,
            "{file} states `{stated}` on one line"
        );
        let moved = text.replacen(&stated, &format!("version: {to}"), 1);
        let moved = if file == "taxonomy.yml" {
            edit(moved)
        } else {
            moved
        };
        std::fs::write(source.join(file), moved).expect("the copy is written");
    }
    let artifact = scratch.path().join(format!("release-{label}"));
    publish(&source, &artifact, name, to);
    artifact
}

/// The version after `version` at one part: 0 is the major part, and 2 is the
/// patch part. Every part after the one that moves is 0, as a release writes it.
fn later(version: &str, part: usize) -> String {
    let mut parts: Vec<u64> = version
        .split('.')
        .map(|part| part.parse().expect("each part of the version is a number"))
        .collect();
    assert_eq!(parts.len(), 3, "`{version}` has three parts");
    parts[part] += 1;
    for after in &mut parts[part + 1..] {
        *after = 0;
    }
    format!("{}.{}.{}", parts[0], parts[1], parts[2])
}

/// `taxonomy diff --json` over `candidate`, as one parsed document.
fn diff_json(consumer: &Path, candidate: &Path) -> Value {
    let ran = run(
        consumer,
        &["taxonomy", "diff", utf8(candidate), "--now", NOW, "--json"],
    );
    assert_eq!(ran.code, Some(0), "{ran:?}");
    headwater_yaml::load(&ran.out)
        .unwrap_or_else(|errors| panic!("stdout is one JSON document: {errors:?}\n{ran:?}"))
        .value
}

/// Every directory name under `root`, at any depth.
fn directory_names(root: &Path, into: &mut Vec<String>) {
    for entry in std::fs::read_dir(root).expect("the tree lists") {
        let entry = entry.expect("the entry reads");
        if entry.file_type().expect("the entry has a type").is_dir() {
            into.push(entry.file_name().to_string_lossy().into_owned());
            directory_names(&entry.path(), into);
        }
    }
}

/// The decisive case of #2199. The real second package publishes, a consumer
/// that holds no copy of `headwater/standard` vendors it by its digest and
/// resolves it, `conformance` reports each rule the package's own rule set
/// declares, and a republish that moves only the version preserves all six
/// dimensions.
#[test]
fn a_second_package_runs_through_every_publisher_verb() {
    let scratch = Scratch::new("every-verb");
    let (consumer, artifact, name, version, digest) = adopted(&scratch);

    // The package is the second one, and it is authored on its own: the
    // manifest selects no bundle, flattens no assembly and names no other
    // package.
    assert_ne!(name, "headwater/standard");
    let manifest = yaml(&repository().join(SOURCE).join("package.yml"));
    let contents: Vec<&str> = at(&manifest, &["contents"])
        .as_map()
        .expect("`contents` is a mapping")
        .iter()
        .map(|entry| entry.key.value.as_str())
        .collect();
    for absent in ["bundles", "assemblies", "migrations"] {
        assert!(
            !contents.contains(&absent),
            "the second package declares `contents.{absent}`, so it is no longer authored in one file: {contents:?}"
        );
    }
    let keys: Vec<&str> = manifest
        .as_map()
        .expect("the manifest is a mapping")
        .iter()
        .map(|entry| entry.key.value.as_str())
        .collect();
    for absent in ["requires", "from"] {
        assert!(
            !keys.contains(&absent),
            "the second package declares `{absent}`, so it depends on another package: {keys:?}"
        );
    }

    // publish: the artifact carries the manifest's files and nothing else.
    let members = each(
        &yaml(&artifact.join("release.yml")),
        &["release", "members"],
        &["path"],
    );
    assert_eq!(members, ["conformance.yml", "package.yml", "taxonomy.yml"]);

    // vendor: the package arrived under its own name, with its release record,
    // and no directory of the standard package is anywhere in the tree.
    let directory = name.replace('/', "-");
    assert!(
        consumer
            .join(".headwater/packages")
            .join(&directory)
            .join("release.yml")
            .is_file(),
        "`vendor` wrote no release record under .headwater/packages/{directory}"
    );
    let mut names = Vec::new();
    directory_names(scratch.path(), &mut names);
    assert!(
        !names.iter().any(|name| name == "headwater-standard"),
        "the scratch tree holds a copy of the standard package: {names:?}"
    );

    // resolve: the lock names the second package, and the records it types
    // pass every check the lock declares.
    let lock = yaml(&consumer.join(".headwater/taxonomy.lock"));
    assert!(
        format!("{lock:?}").contains(&name),
        "the lock does not name {name}"
    );
    let validated = run(&consumer, &["taxonomy", "validate"]);
    assert_eq!(validated.code, Some(0), "{validated:?}");
    assert!(
        validated.out.contains(&format!("{name} is valid")),
        "{validated:?}"
    );
    let checked = run(&consumer, &["check", "--strict", "--now", NOW]);
    assert_eq!(checked.code, Some(0), "{checked:?}");
    assert!(
        checked.out.contains("2 typed decision_record"),
        "{checked:?}"
    );
    assert!(checked.out.contains("\n  0 findings"), "{checked:?}");

    // conformance: the report is about this package at the digest the consumer
    // pinned, and it reads every rule the package's own file declares.
    let rule_set = yaml(&repository().join(SOURCE).join("conformance.yml"));
    let declared = each(&rule_set, &["conformance", "rules"], &["name"]);
    assert!(!declared.is_empty(), "the rule set declares no rule");
    let levels = each(&rule_set, &["conformance", "levels"], &["name"]);
    // A rule that no level names moves no level, so the report would read it
    // and the level an adopter quotes would not.
    let leveled: Vec<String> = at(&rule_set, &["conformance", "levels"])
        .as_seq()
        .expect("`levels` is a list")
        .iter()
        .flat_map(|level| {
            at(&level.value, &["rules"])
                .as_seq()
                .expect("a level lists its rules")
                .iter()
                .map(|rule| word(&rule.value, &[]))
                .collect::<Vec<_>>()
        })
        .collect();
    for rule in &declared {
        assert!(
            leveled.contains(rule),
            "`{rule}` is declared and no level of the package names it: {leveled:?}"
        );
    }
    let report = run(&consumer, &["conformance", "--now", NOW]);
    assert_eq!(report.code, Some(0), "{report:?}");
    assert!(
        report.out.contains(&format!("{name} {version}")),
        "{report:?}"
    );
    for rule in &declared {
        assert!(
            report.out.contains(&format!("\n  {rule} met\n")),
            "`{rule}` is declared by the package and is not reported met: {report:?}"
        );
    }
    let json = run(&consumer, &["conformance", "--now", NOW, "--json"]);
    assert_eq!(json.code, Some(0), "{json:?}");
    let document = headwater_yaml::load(&json.out)
        .unwrap_or_else(|errors| panic!("stdout is one JSON document: {errors:?}\n{json:?}"))
        .value;
    assert_eq!(word(&document, &["package", "name"]), name);
    assert_eq!(word(&document, &["package", "digest"]), digest);
    assert_eq!(each(&document, &["readings"], &["rule", "name"]), declared);
    assert_eq!(
        Some(&word(&document, &["reached"])),
        levels.last(),
        "a consumer with every rule met reaches the last level the package declares"
    );

    // diff: a republish that moves only the version moves no dimension.
    let next = later(&version, 2);
    let candidate = republish(&scratch, "version-only", &name, &version, &next, |text| {
        text
    });
    let document = diff_json(&consumer, &candidate);
    assert_eq!(word(&document, &["package"]), name);
    assert_eq!(word(&document, &["from"]), version);
    assert_eq!(word(&document, &["to"]), next);
    assert_eq!(word(&document, &["bump"]), "no_major");
    for dimension in DIMENSIONS {
        assert_eq!(
            word(&document, &["dimensions", dimension, "outcome"]),
            "preserved",
            "`{dimension}`: {document:?}"
        );
    }

    // The component after `diff` is the upgrade it measured. The consumer pins
    // the candidate, vendors it over the installed copy and resolves, and the
    // records and the rule set read as they did before.
    let next_digest = word(
        &yaml(&candidate.join("release.yml")),
        &["release", "digest"],
    );
    assert_ne!(next_digest, digest, "a version is inside the digest");
    let pin = consumer.join(".headwater/taxonomy.yml");
    // First a pin that names a digest nobody published, with the lock still
    // current. The package puts `pin.current` on its first level, so this
    // repository reaches no level at all.
    let installed = read(&pin);
    let nobody = format!("sha256:{}", "0".repeat(64));
    assert_ne!(nobody, digest);
    std::fs::write(&pin, installed.replace(&digest, &nobody)).expect("the pin is written");
    let unpinned = run(&consumer, &["conformance", "--now", NOW]);
    assert!(
        unpinned.out.contains("\n  pin.current gap\n")
            && unpinned.out.contains("\n  lock.current met\n"),
        "a pin nobody published is a gap of `pin.current` alone: {unpinned:?}"
    );
    assert!(
        unpinned.out.contains("\nno level reached, against "),
        "a repository whose pin names no installed artifact reached a level: {unpinned:?}"
    );
    std::fs::write(&pin, &installed).expect("the pin is restored");
    let pinned = read(&pin)
        .replace(&format!("version: {version}"), &format!("version: {next}"))
        .replace(&digest, &next_digest);
    std::fs::write(&pin, pinned).expect("the pin is written");
    let stale = run(&consumer, &["conformance", "--now", NOW]);
    assert!(
        !stale.out.contains("\n  pin.current met\n"),
        "the pin names an artifact that is not installed, and `pin.current` passed it: {stale:?}"
    );
    for verb in [
        &["taxonomy", "vendor", utf8(&candidate)][..],
        &["taxonomy", "resolve"][..],
        // The corpus descriptor states the lock, so an upgrade owes a regenerate.
        &["generate"][..],
        &["generate", "--check"][..],
        &["check", "--strict", "--now", NOW][..],
    ] {
        let ran = run(&consumer, verb);
        assert_eq!(ran.code, Some(0), "{verb:?}: {ran:?}");
    }
    let report = run(&consumer, &["conformance", "--now", NOW]);
    assert_eq!(report.code, Some(0), "{report:?}");
    assert!(report.out.contains(&format!("{name} {next}")), "{report:?}");
    for rule in &declared {
        assert!(
            report.out.contains(&format!("\n  {rule} met\n")),
            "`{rule}` is not met after the upgrade: {report:?}"
        );
    }
}

/// A republish that removes a status one record carries breaks the dimensions
/// that read a record, names that record, and names no other.
#[test]
fn a_status_the_second_package_removes_breaks_the_record_that_carries_it() {
    let scratch = Scratch::new("one-break");
    let (consumer, _artifact, name, version, _digest) = adopted(&scratch);

    let candidate = republish(
        &scratch,
        "no-deprecated",
        &name,
        &version,
        &later(&version, 0),
        |text| {
            // `deprecated` leaves the vocabulary, the guidance and the lifecycle.
            let kept: Vec<&str> = text
                .lines()
                .filter(|line| {
                    let line = line.trim();
                    !line.starts_with("- {value: deprecated,") && !line.starts_with("deprecated: ")
                })
                .collect();
            assert_eq!(
                text.lines().count() - kept.len(),
                2,
                "the vocabulary line and the guidance line of `deprecated` are both in the source"
            );
            let joined = kept.join("\n") + "\n";
            let was = "transitions: {proposed: [accepted, deprecated], accepted: [deprecated, superseded]}";
            assert!(
                joined.contains(was),
                "the lifecycle reads as this case expects"
            );
            joined.replace(
                was,
                "transitions: {proposed: [accepted], accepted: [superseded]}",
            )
        },
    );
    let document = diff_json(&consumer, &candidate);
    assert_eq!(word(&document, &["package"]), name);
    assert_eq!(word(&document, &["bump"]), "major");

    for dimension in ["instance_validity", "consequence"] {
        assert_eq!(
            word(&document, &["dimensions", dimension, "outcome"]),
            "broken",
            "`{dimension}`: {document:?}"
        );
        let breaks = each(&document, &["dimensions", dimension, "breaks"], &["at"]);
        assert!(
            breaks.contains(&format!("facet.value.not_permitted at {DEPRECATED_RECORD}")),
            "`{dimension}` names the record that carries the removed status: {breaks:?}"
        );
        assert!(
            !breaks.iter().any(|at| at.contains(ACCEPTED_RECORD)),
            "`{dimension}` names a record that the change did not reach: {breaks:?}"
        );
    }
    // The shelf index marks a record that stands at a retained terminal state,
    // and a status the vocabulary no longer holds is no such state. So the
    // index loses its `(deprecated)` mark, and the projection dimension names
    // the index and not the record.
    assert_eq!(
        word(&document, &["dimensions", "projection", "outcome"]),
        "broken",
        "{document:?}"
    );
    assert_eq!(
        each(&document, &["dimensions", "projection", "breaks"], &["at"]),
        ["doc/adr/README.md"]
    );
    for dimension in ["classification", "identifier", "addressability"] {
        assert_eq!(
            word(&document, &["dimensions", dimension, "outcome"]),
            "preserved",
            "`{dimension}`: {document:?}"
        );
    }
    // The change is a major one and the artifact ships no payload for it.
    assert_eq!(word(&document, &["missing_payload", "documents"]), "1");
}

/// The lifecycle of the `adr` regime as the second package ships it, and as the
/// case below rewrites it once `superseded` is gone.
const ADR_TRANSITIONS: &str =
    "transitions: {proposed: [accepted, deprecated], accepted: [deprecated, superseded]}";
const ADR_TRANSITIONS_WITHOUT_SUPERSEDED: &str =
    "transitions: {proposed: [accepted, deprecated], accepted: [deprecated]}";

/// The relation-coherence sentence that a taxonomy with no `superseded` state
/// and a `supersedes` relation that still writes it earns, at either verb.
const WRITES_A_STATE_THE_REGIME_NEVER_NAMES: &str = "relation coherence: writes `superseded`, and \
     `kinds.decision_record` at the `to` end binds the `adr` lifecycle regime, which never names \
     it";

/// A package that `taxonomy resolve` refuses is refused at `taxonomy publish`,
/// with the resolver's own sentence, and nothing is written.
///
/// The defect of #2258. The copy removes `superseded` from the vocabulary, the
/// guidance and the `adr` regime, and leaves `relations.supersedes.on_target`
/// writing it. Before the fix, `publish` ran one of the eighteen resolver
/// rules, referential integrity, and exited 0 on this copy, and the consumer
/// that vendored the artifact met the refusal at `resolve`. The second half of
/// the case takes the sentence from a real `resolve` of the same defect, made
/// by a consumer overlay over the unedited artifact, and asserts that `publish`
/// prints that sentence byte for byte, so the two verbs are held to one
/// wording and not to a string typed here.
#[test]
fn a_package_that_resolve_refuses_is_refused_at_publish_with_the_resolvers_message() {
    let scratch = Scratch::new("publish-refuses");
    let (name, version) = identity();
    let to = later(&version, 0);

    let source = scratch.path().join("source-no-superseded");
    copy_tree(&repository().join(SOURCE), &source);
    let stated = format!("version: {version}");
    for file in ["package.yml", "taxonomy.yml"] {
        let text = read(&source.join(file));
        assert_eq!(
            text.lines()
                .filter(|line| line.trim_end() == stated)
                .count(),
            1,
            "{file} states `{stated}` on one line"
        );
        let mut moved = text.replacen(&stated, &format!("version: {to}"), 1);
        if file == "taxonomy.yml" {
            let kept: Vec<&str> = moved
                .lines()
                .filter(|line| {
                    let line = line.trim();
                    !line.starts_with("- {value: superseded,") && !line.starts_with("superseded: ")
                })
                .collect();
            assert_eq!(
                moved.lines().count() - kept.len(),
                2,
                "the vocabulary line and the guidance line of `superseded` are both in the source"
            );
            let joined = kept.join("\n") + "\n";
            assert!(
                joined.contains(ADR_TRANSITIONS),
                "the lifecycle reads as this case expects"
            );
            assert!(
                joined.contains("on_target: {set_state: superseded}"),
                "the relation still writes the state the copy removes"
            );
            moved = joined.replace(ADR_TRANSITIONS, ADR_TRANSITIONS_WITHOUT_SUPERSEDED);
        }
        std::fs::write(source.join(file), moved).expect("the copy is written");
    }

    let out = scratch.path().join("release-no-superseded");
    let refused = run(
        &repository(),
        &[
            "taxonomy",
            "publish",
            "--from",
            utf8(&source),
            "--out",
            utf8(&out),
        ],
    );
    assert_eq!(refused.code, Some(1), "{refused:?}");
    assert!(
        refused.err.contains("nothing was published"),
        "{refused:?}"
    );
    assert!(
        !refused.out.contains(&format!("published {name}")),
        "{refused:?}"
    );
    assert!(
        refused.err.contains(WRITES_A_STATE_THE_REGIME_NEVER_NAMES),
        "{refused:?}"
    );
    assert!(
        refused
            .err
            .contains("A consumer of this artifact is refused at `headwater taxonomy resolve`"),
        "{refused:?}"
    );
    assert!(!out.exists(), "a refused publish writes no artifact");

    // The same defect, made by a consumer over the unedited artifact, and the
    // sentence `resolve` prints for it.
    let (consumer, _artifact, _name, _version, _digest) = adopted(&scratch);
    write(
        &consumer.join(".headwater/overlay.yml"),
        &format!(
            "add:\n  identifier_schemes.adr_id.namespace: ACME\noverride:\n  vocabularies.adr_status:\n    - {{value: proposed, role: initial}}\n    - {{value: accepted, role: live}}\n    - {{value: deprecated, role: terminal-retained}}\n  regimes.lifecycle.adr.{ADR_TRANSITIONS_WITHOUT_SUPERSEDED}\nremove:\n  - facets.status.guidance.superseded\n"
        ),
    );
    let resolved = run(&consumer, &["taxonomy", "resolve"]);
    assert_eq!(resolved.code, Some(1), "{resolved:?}");
    let said: Vec<&str> = resolved
        .err
        .lines()
        .filter(|line| line.contains(WRITES_A_STATE_THE_REGIME_NEVER_NAMES))
        .collect();
    assert_eq!(said.len(), 1, "{resolved:?}");
    assert!(
        refused.err.lines().any(|line| line == said[0]),
        "`publish` and `resolve` print one sentence for one defect: resolve said {:?}, publish \
         said {:?}",
        said[0],
        refused.err
    );
}

/// How `taxonomy diff` ends its refusal of an artifact of another package.
const NOT_A_DIFF: &str = "none of the six dimensions is a question about them";

/// How `taxonomy migrate` ends the same refusal.
const NOT_A_MIGRATION: &str = "a migration between them is not a rename of anything";

/// The refusal both verbs print for an artifact of another package: status 1,
/// nothing on standard output, both package names in the message, and the
/// clause `why` that says which verb refused.
fn assert_refuses_another_package(ran: &Ran, takes: &str, publishes: &str, why: &str) {
    assert!(ran.err.contains(why), "{ran:?}");
    assert_eq!(ran.code, Some(1), "{ran:?}");
    assert!(
        ran.out.is_empty(),
        "a refused run measured nothing, so it writes nothing to standard output: {ran:?}"
    );
    assert!(
        ran.err.contains(&format!(
            "this repository takes `{takes}` and the artifact publishes `{publishes}`"
        )),
        "{ran:?}"
    );
    assert!(
        ran.err.contains("Two packages are not two versions of one"),
        "{ran:?}"
    );
}

/// `taxonomy diff` measures two versions of one package, and it refuses an
/// artifact of another package before it measures a dimension. #2199 asked for
/// the second package diffed against `headwater/standard`, and this is what the
/// engine answers, from each side. `taxonomy migrate` refuses in the same way.
#[test]
fn an_artifact_of_another_package_is_refused_from_either_side() {
    let scratch = Scratch::new("cross-package");
    let (consumer, artifact, name, _version, _digest) = adopted(&scratch);

    let standard_source = repository().join("taxonomy-source/headwater-standard");
    let standard_manifest = yaml(&standard_source.join("package.yml"));
    let standard = word(&standard_manifest, &["package"]);
    let standard_version = word(&standard_manifest, &["version"]);
    assert_ne!(standard, name);
    let standard_artifact = scratch.path().join("release-standard");
    publish(
        &standard_source,
        &standard_artifact,
        &standard,
        &standard_version,
    );

    // The standard artifact, from the consumer of the second package.
    for form in [&["--now", NOW][..], &["--now", NOW, "--json"][..]] {
        let mut arguments = vec!["taxonomy", "diff", utf8(&standard_artifact)];
        arguments.extend_from_slice(form);
        assert_refuses_another_package(&run(&consumer, &arguments), &name, &standard, NOT_A_DIFF);
    }
    let migrated = run(
        &consumer,
        &["taxonomy", "migrate", utf8(&standard_artifact)],
    );
    assert_refuses_another_package(&migrated, &name, &standard, NOT_A_MIGRATION);

    // The second package's artifact, from a repository that takes the standard
    // package, which is this one. Both verbs refuse before they write.
    let repository = repository();
    for form in [&["--now", NOW][..], &["--now", NOW, "--json"][..]] {
        let mut arguments = vec!["taxonomy", "diff", utf8(&artifact)];
        arguments.extend_from_slice(form);
        assert_refuses_another_package(&run(&repository, &arguments), &standard, &name, NOT_A_DIFF);
    }
    let migrated = run(&repository, &["taxonomy", "migrate", utf8(&artifact)]);
    assert_refuses_another_package(&migrated, &standard, &name, NOT_A_MIGRATION);
}

/// The rules a consumer's records are held to are the second package's own. A
/// record that stands at `draft`, which is a status of `headwater/standard` and
/// not of this package, and that leaves out every section this package
/// requires, fails a strict check on each count, and each finding names the
/// record.
#[test]
fn a_record_that_breaks_the_second_package_is_reported_by_its_rules() {
    let scratch = Scratch::new("broken-record");
    let (consumer, _artifact, _name, _version, _digest) = adopted(&scratch);

    let (path, text) = record(3, "ship-on-fridays", "draft", "Releases ship on Fridays");
    let cut = text
        .find("## Context")
        .expect("the record has the sections this case removes");
    write(&consumer.join(&path), &text[..cut]);
    write(
        &consumer.join(".headwater/ids/adr_id/ACME-ADR-0003"),
        &format!("{path}\n"),
    );
    let generated = run(&consumer, &["generate"]);
    assert_eq!(generated.code, Some(0), "{generated:?}");

    let checked = run(&consumer, &["check", "--strict", "--now", NOW]);
    assert_eq!(checked.code, Some(1), "{checked:?}");
    assert!(
        checked.out.contains("3 typed decision_record"),
        "{checked:?}"
    );
    let findings: Vec<&str> = checked
        .out
        .split("\n  doc/adr/")
        .skip(1)
        .filter(|finding| finding.starts_with("0003-ship-on-fridays.md"))
        .collect();
    for (rule, says) in [
        ("facet.value.not_permitted: ", "`draft`"),
        ("section.required.missing: ", "`Context`"),
        ("section.required.missing: ", "`Decision`"),
        ("section.required.missing: ", "`Consequences`"),
    ] {
        assert!(
            findings
                .iter()
                .any(|finding| finding.contains(rule) && finding.contains(says)),
            "no finding on {path} is `{rule}` about {says}: {checked:?}"
        );
    }
    // The two records that keep the rules draw no finding.
    for kept in [ACCEPTED_RECORD, DEPRECATED_RECORD] {
        assert!(
            !checked.out.contains(&format!("\n  {kept}")),
            "{kept} draws a finding: {checked:?}"
        );
    }
}

/// One record of the consumer with `relations` added to its front matter.
fn related(
    number: u32,
    slug: &str,
    status: &str,
    title: &str,
    relations: &str,
) -> (String, String) {
    let (path, text) = record(number, slug, status, title);
    let close = "\n---\n\n# ";
    assert_eq!(
        text.matches(close).count(),
        1,
        "the front matter closes once"
    );
    (
        path,
        text.replacen(close, &format!("\nrelations:\n{relations}---\n\n# "), 1),
    )
}

/// The package declares `supersedes` with `reciprocal: required`. A record that
/// supersedes another fails a strict check until the record it replaced names
/// it back, and it passes once that record does.
#[test]
fn a_record_that_supersedes_another_owes_the_reciprocal_half() {
    let scratch = Scratch::new("one-sided-edge");
    let (consumer, _artifact, _name, _version, _digest) = adopted(&scratch);

    let (old, old_text) = record(3, "deploy-by-hand", "superseded", "Deploys are run by hand");
    let (new, new_text) = related(
        4,
        "deploy-from-the-pipeline",
        "accepted",
        "Deploys run from the pipeline",
        "  supersedes:\n    - ACME-ADR-0003\n",
    );
    for (number, path, text) in [(3, &old, &old_text), (4, &new, &new_text)] {
        write(&consumer.join(path), text);
        write(
            &consumer.join(format!(".headwater/ids/adr_id/ACME-ADR-{number:04}")),
            &format!("{path}\n"),
        );
    }
    let generated = run(&consumer, &["generate"]);
    assert_eq!(generated.code, Some(0), "{generated:?}");
    let checked = run(&consumer, &["check", "--strict", "--now", NOW]);
    assert_eq!(checked.code, Some(1), "{checked:?}");
    let finding = checked
        .out
        .split("\n  doc/adr/")
        .skip(1)
        .find(|finding| finding.contains("relation.reciprocity.missing: "))
        .unwrap_or_else(|| panic!("no finding is `relation.reciprocity.missing`: {checked:?}"));
    assert!(
        finding.starts_with("0004-deploy-from-the-pipeline.md"),
        "the finding is on the record that declares the edge: {finding}"
    );
    assert!(
        finding.contains("`superseded_by`") && finding.contains("0003-deploy-by-hand.md"),
        "the finding names the half that is owed and the record that owes it: {finding}"
    );

    // The record that was replaced names its successor, and the corpus is clean.
    let (_, old_text) = related(
        3,
        "deploy-by-hand",
        "superseded",
        "Deploys are run by hand",
        "  superseded_by:\n    - ACME-ADR-0004\n",
    );
    write(&consumer.join(&old), &old_text);
    let generated = run(&consumer, &["generate"]);
    assert_eq!(generated.code, Some(0), "{generated:?}");
    let checked = run(&consumer, &["check", "--strict", "--now", NOW]);
    assert_eq!(checked.code, Some(0), "{checked:?}");
    assert!(checked.out.contains("\n  0 findings"), "{checked:?}");
}

/// The package's lifecycle declares `retain_terminal: true`. A change that
/// deletes the record at `deprecated` is refused, and a change that deletes the
/// record at `accepted`, which is no terminal status, is not.
#[test]
fn a_change_that_deletes_a_record_at_a_terminal_status_is_refused() {
    let scratch = Scratch::new("deleted-record");
    let (consumer, _artifact, _name, _version, _digest) = adopted(&scratch);

    let refused = |deleted: &str, label: &str| {
        let prior = scratch.path().join(format!("prior-{label}.md"));
        let kept = read(&consumer.join(deleted));
        write(&prior, &kept);
        std::fs::remove_file(consumer.join(deleted)).expect("the record is deleted");
        let generated = run(&consumer, &["generate"]);
        assert_eq!(generated.code, Some(0), "{generated:?}");
        let manifest = scratch.path().join(format!("change-{label}"));
        write(
            &manifest,
            &format!("headwater change 1\nprior\t{deleted}\t{}\n", utf8(&prior)),
        );
        let checked = run(
            &consumer,
            &["check", "--now", NOW, "--change", utf8(&manifest)],
        );
        assert_eq!(
            checked.code,
            Some(0),
            "an advisory run reports and exits 0: {checked:?}"
        );
        assert!(
            checked.out.contains("a change was read: 1 documents named"),
            "{checked:?}"
        );
        // The record goes back, so that the next deletion is the only change.
        write(&consumer.join(deleted), &kept);
        checked
            .out
            .split("\n  doc/adr/")
            .skip(1)
            .find(|finding| finding.contains("lifecycle.deletion.not_permitted: "))
            .map(str::to_string)
    };

    let finding = refused(DEPRECATED_RECORD, "deprecated").expect(
        "the deletion of a record at `deprecated` draws `lifecycle.deletion.not_permitted`",
    );
    assert!(
        DEPRECATED_RECORD.ends_with(finding.split_whitespace().next().expect("a path")),
        "the finding is on the deleted record: {finding}"
    );
    assert!(
        finding.contains("`deprecated`") && finding.contains("`adr`"),
        "the finding names the status and the regime: {finding}"
    );
    assert_eq!(
        refused(ACCEPTED_RECORD, "accepted"),
        None,
        "`accepted` is not a terminal status, so its record may go"
    );
}
