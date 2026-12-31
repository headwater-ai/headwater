// SPDX-License-Identifier: Apache-2.0
//! `headwater taxonomy publish`, from the state an adopter is actually in.
//!
//! # The defect this file exists for
//!
//! The library guarantee is held one crate down, in
//! `headwater-resolve/tests/publish.rs`: a publish that cannot read what its
//! manifest declares leaves `--out` exactly as it found it. The message a person
//! reads is a different component. `main.rs` prints `headwater: nothing was
//! published` for every error the library returns, with no knowledge of whether
//! a byte was written, so that line was a claim about the disk that no code
//! established. [#271] is the issue where it was false: three files and an empty
//! `bundles/` under a directory the run said it had not written to, and a second
//! run refused by the verb's own precondition catching the first run's
//! leftovers.
//!
//! A correctness root can be completely right and still produce a broken result,
//! and only running the next component reveals it. So this case runs the built
//! binary and reads standard error and the disk, rather than calling the library
//! that the case below it already covers.
//!
//! # The root it runs over
//!
//! This repository's own maintained source of `headwater/standard` —
//! `taxonomy-source/headwater-standard/` since #336 moved it out of
//! `.headwater/packages/` — copied to where `--package` looks a package up, and nothing
//! else. That is the state `headwater init` sends a newcomer into: its refusal
//! says *"package headwater/standard is not under `.headwater/packages/`, and nothing here
//! fetches one"*, and the copy that line invites carries a manifest whose
//! `contents.bundles` climbs out with `../..` into a library that the copy left
//! behind. `.headwater/packages/headwater-standard/` itself is no longer this fixture,
//! because #336 also made it a vendored artifact whose manifest carries the
//! library inside it rather than climbing out to reach one.
//!
//! [#271]: https://github.com/headwater-ai/headwater/issues/271

use headwater_resolve::{assembly, flatten, package};
use std::path::{Path, PathBuf};
use std::process::Command;

fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../..")
        .canonicalize()
        .expect("the repository root resolves")
}

/// A scratch tree that removes itself, named for the case that made it.
struct Root(PathBuf);

impl Root {
    /// An empty tree, for a case whose root is this repository itself.
    fn scratch(label: &str) -> Root {
        let at = std::env::temp_dir().join(format!(
            "headwater-cli-publish-{}-{label}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&at);
        std::fs::create_dir_all(&at).expect("the scratch tree is made");
        Root(at)
    }

    /// This repository's package and the bundle library it points at, copied,
    /// with one regular file named `bundles` added at the package root.
    ///
    /// This root publishes right up to the write phase and fails inside it: the
    /// staged set holds a file at `bundles` and files under `bundles/`, so `put`
    /// writes part of the artifact and then cannot make a directory where it has
    /// just written a file. It is the only provocation in this file that reaches
    /// the undo, and no mode and no race is in it. See the fixture of the same
    /// shape in `headwater-resolve/tests/publish.rs` for why the suite needed
    /// one.
    fn colliding(label: &str) -> Root {
        let root = Root::scratch(label);
        copy(
            &repository().join("taxonomy-source/headwater-standard"),
            &root.0.join(".headwater/packages/headwater-standard"),
        );
        copy(
            &repository().join("docs/taxonomies"),
            &root.0.join("docs/taxonomies"),
        );
        std::fs::write(
            root.0
                .join(".headwater/packages/headwater-standard/bundles"),
            "a regular file where the artifact needs a directory\n",
        )
        .expect("the colliding file is written");
        root
    }

    /// This repository's maintained source, copied to where `--package` looks
    /// a package up, with no library beside it.
    fn copied(label: &str) -> Root {
        let root = Root::scratch(label);
        copy(
            &repository().join("taxonomy-source/headwater-standard"),
            &root.0.join(".headwater/packages/headwater-standard"),
        );
        assert!(
            !root.0.join("docs/taxonomies").exists(),
            "the library the manifest points at must not be in the copy"
        );
        root
    }

    fn publish(&self, out: &Path) -> (Option<i32>, String) {
        publish_from(&self.0, out)
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

/// `taxonomy publish` over a root the caller names, as a person types it.
fn publish_from(root: &Path, out: &Path) -> (Option<i32>, String) {
    let output = Command::new(env!("CARGO_BIN_EXE_headwater"))
        .args(["taxonomy", "publish", "--package", "headwater/standard"])
        .arg("--out")
        .arg(out)
        .arg("--root")
        .arg(root)
        .output()
        .expect("the binary runs");
    (
        output.status.code(),
        String::from_utf8_lossy(&output.stderr).into_owned(),
    )
}

/// `taxonomy publish --from` over this repository's own maintained source.
///
/// `--package headwater/standard` now finds `.headwater/packages/headwater-standard/`,
/// and #366 made that refuse: the directory carries a release record, so it
/// was vendored rather than maintained by hand. `taxonomy-source/headwater-standard/`
/// is the maintained source, and this is the real, substantial artifact this
/// case needs — not a synthetic one — so it names that directory with `--from`
/// rather than switching to a smaller fixture.
fn publish_real_source_into(out: &Path) -> (Option<i32>, String) {
    let output = Command::new(env!("CARGO_BIN_EXE_headwater"))
        .arg("taxonomy")
        .arg("publish")
        .arg("--from")
        .arg(repository().join("taxonomy-source/headwater-standard"))
        .arg("--out")
        .arg(out)
        .arg("--root")
        .arg(repository())
        .output()
        .expect("the binary runs");
    (
        output.status.code(),
        String::from_utf8_lossy(&output.stderr).into_owned(),
    )
}

/// `taxonomy publish --from` over the maintained source, with or without
/// `--json`, and both streams kept apart: the document is on one, and an
/// account of a refusal is on the other.
fn publish_real_source(out: &Path, json: bool) -> (Option<i32>, String, String) {
    let mut command = Command::new(env!("CARGO_BIN_EXE_headwater"));
    command
        .arg("taxonomy")
        .arg("publish")
        .arg("--from")
        .arg(repository().join("taxonomy-source/headwater-standard"))
        .arg("--out")
        .arg(out)
        .arg("--root")
        .arg(repository());
    if json {
        command.arg("--json");
    }
    let output = command.output().expect("the binary runs");
    (
        output.status.code(),
        String::from_utf8_lossy(&output.stdout).into_owned(),
        String::from_utf8_lossy(&output.stderr).into_owned(),
    )
}

/// Which shape of source `assembly_source` writes.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Arm {
    /// Every declared path carries what a reader of it opens.
    Sound,
    /// The recipe names a bundle the package does not ship.
    UnselectableBundle,
    /// Three declared directories exist and hold no file: `doctrine`,
    /// `templates`, and `glossary`, which is a key no table in this engine
    /// names.
    ///
    /// This is the state a *correct* stager still produces, on both publish
    /// paths: `reachable` passes it, because each directory is there and is a
    /// directory, and the walk that carries bytes then carries none. The
    /// manifest reaches a consumer naming three paths the artifact does not
    /// hold.
    ///
    /// **Three keys rather than one, deliberately.** Two guarding cases over
    /// `doctrine` alone would pass a `carried` narrowed to the two keys this
    /// issue happened to be about, so nothing would hold the generality the
    /// issue asks for. `templates` is a second key `required_kind` names,
    /// `glossary` is a key it does not, and the pair of them is what makes
    /// "every key the manifest declares" a measurement. It also pins that every
    /// bad key is reported and not the first.
    UnwrittenMembers,
    /// The recipe's glue relation is multinuclear and still names a nucleus,
    /// which `relation coherence` refuses and referential integrity does not
    /// see. The plain publish never reads an assembly's overlay, so only the
    /// assembly path can refuse it (#2258).
    BreaksARule,
    /// The recipe selects `alpha` alone, so `shelves.betas.kind` reads `beta`
    /// and only the `beta` bundle declares it.
    ///
    /// **This arm declares no overlay, and that is the whole reason it
    /// measures anything.** The overlay every other arm carries is
    /// `relations.connects {from: [alpha], to: [beta]}`, and once `beta` is not
    /// selected that relation reads a kind nothing declares, which is a
    /// referential refusal of its own. An arm that narrowed the selection and
    /// kept the overlay would be refused for the relation and not for the
    /// shelf, so it would say nothing about the name the selection leaves
    /// dangling.
    IncompleteSelection,
    /// The recipe selects `charter`, which declares `purposes.stewardship`,
    /// and not `steward`, whose kind is the only one that serves it. Nothing
    /// dangles, and purpose completeness refuses the purpose (#2381). The two
    /// bundles are written for this arm alone, so no other arm's package
    /// changes.
    UnservedPurpose,
}

/// A source package with one named assembly, small enough to make the publish
/// boundary visible in isolation from the real one.
///
/// It carries the shapes the shipped starter does not: an assembly overlay, a
/// templates directory, an arm that names a bundle the package does not ship,
/// and an arm whose declared doctrine directory is empty.
/// `the_shipped_starter_recipe_publishes_vendors_and_resolves` is the case that
/// runs the same verb over the real source.
///
/// **It declares `contents.conformance` and `contents.glossary`, and both are
/// deliberate.** Until #581 no fixture in this file declared a file-valued
/// `contents` key beyond `taxonomy`, so nothing here ever asked whether a
/// flattened artifact carries one; `headwater/standard` declares one and the
/// flattened starter did not carry it. `glossary` is a key **no table in this
/// engine names** — `required_kind` returns `None` for it — so it is what holds
/// the claim that a flattened package carries every declared member rather than
/// the members somebody listed in Rust.
fn assembly_source(root: &Root, arm: Arm) -> PathBuf {
    let source = root.path().join("source/acme-fixture");
    write(
        &source.join("package.yml"),
        "package: acme/fixture\nversion: 1.0.0\ncontents:\n  taxonomy: taxonomy.yml\n  conformance: conformance.yml\n  glossary: glossary.yml\n  bundles: bundles\n  assemblies: assemblies\n  doctrine: doctrine\n  templates: templates\n",
    );
    write(
        &source.join("glossary.yml"),
        "glossary:\n  headwater: the system this fixture is a fixture of\n",
    );
    write(
        &source.join("conformance.yml"),
        "conformance:\n  format: 1\n  rules:\n    - name: pin.current\n      title: The pin names the package that is installed\n      decided_by: tree\n      statement: The pin names a version and a digest that the installed artifact carries.\n      remediation: Publish the package, write the printed digest into the pin, and vendor it.\n  levels:\n    - name: L0\n      title: Pointed at\n      rules: [pin.current]\n",
    );
    write(
        &source.join("taxonomy.yml"),
        "taxonomy: acme/fixture\nversion: 1.0.0\npurposes:\n  behavior: {intent: state what the system does}\nkinds:\n  governed_document: {abstract: true}\n  specification: {is_a: governed_document, purpose: behavior}\nshelves:\n  specifications: {path: docs/specifications/**, homogeneous: true, kind: specification}\n  alphas: {path: docs/alphas/**, homogeneous: true, kind: alpha}\n  betas: {path: docs/betas/**, homogeneous: true, kind: beta}\ncore:\n  requires:\n    - purpose: behavior\n",
    );
    write(
        &source.join("bundles/alpha/bundle.yml"),
        "bundle: alpha\nextends: acme/fixture@1.0.0\nrequires: []\nadd:\n  kinds.alpha: {is_a: governed_document, purpose: behavior}\n",
    );
    write(
        &source.join("bundles/beta/bundle.yml"),
        "bundle: beta\nextends: acme/fixture@1.0.0\nrequires: []\nadd:\n  kinds.beta: {is_a: governed_document, purpose: behavior}\n",
    );
    let selected = match arm {
        Arm::UnselectableBundle => "[alpha, missing]",
        Arm::IncompleteSelection => "[alpha]",
        Arm::UnservedPurpose => "[alpha, beta, charter]",
        Arm::Sound | Arm::UnwrittenMembers | Arm::BreaksARule => "[alpha, beta]",
    };
    let glue = match arm {
        Arm::IncompleteSelection => "",
        Arm::Sound
        | Arm::UnselectableBundle
        | Arm::UnwrittenMembers
        | Arm::BreaksARule
        | Arm::UnservedPurpose => "overlay: overlay.yml\n",
    };
    write(
        &source.join("assemblies/starter/assembly.yml"),
        &format!(
            "assembly: starter\npackage: acme/starter\nversion: 2.0.0\nfrom:\n  package: acme/fixture@1.0.0\n  bundles: {selected}\n{glue}"
        ),
    );
    let blank = match arm {
        Arm::BreaksARule => "    nuclearity: multinuclear\n",
        Arm::Sound
        | Arm::UnselectableBundle
        | Arm::UnwrittenMembers
        | Arm::IncompleteSelection
        | Arm::UnservedPurpose => "",
    };
    write(
        &source.join("assemblies/starter/overlay.yml"),
        &format!(
            "add:\n  relations.connects:\n    family: derivation\n    from: [alpha]\n    to: [beta]\n    nucleus: from\n    inverse: connected_by\n    reciprocal: required\n    created_by: scaffold\n{blank}"
        ),
    );
    match arm {
        Arm::UnwrittenMembers => {
            for key in ["doctrine", "templates", "glossary"] {
                std::fs::create_dir_all(source.join(key))
                    .expect("the empty declared directory is made");
            }
            // The scalar has to name the directory rather than the file the
            // sound arm writes, or `reachable` refuses this arm for the kind
            // rather than `carried` refusing it for the absence, and the case
            // would report on the wrong rule.
            write(
                &source.join("package.yml"),
                "package: acme/fixture\nversion: 1.0.0\ncontents:\n  taxonomy: taxonomy.yml\n  conformance: conformance.yml\n  glossary: glossary\n  bundles: bundles\n  assemblies: assemblies\n  doctrine: doctrine\n  templates: templates\n",
            );
        }
        Arm::Sound
        | Arm::UnselectableBundle
        | Arm::IncompleteSelection
        | Arm::BreaksARule
        | Arm::UnservedPurpose => {
            write(&source.join("doctrine/guide.md"), "# Fixture doctrine\n");
            write(&source.join("templates/decision.md"), "# Decision\n");
        }
    }
    if arm == Arm::UnservedPurpose {
        write(
            &source.join("bundles/charter/bundle.yml"),
            "bundle: charter\nextends: acme/fixture@1.0.0\nrequires: []\nadd:\n  purposes.stewardship: {intent: state who tends the corpus}\n",
        );
        write(
            &source.join("bundles/steward/bundle.yml"),
            "bundle: steward\nextends: acme/fixture@1.0.0\nrequires: []\nadd:\n  kinds.steward_note: {is_a: governed_document, purpose: stewardship}\n",
        );
    }
    source
}

fn write(path: &Path, text: &str) {
    std::fs::create_dir_all(path.parent().expect("the file has a parent"))
        .expect("the parent is made");
    std::fs::write(path, text).expect("the fixture file is written");
}

fn publish_assembly_from(root: &Path, source: &Path, out: &Path) -> (Option<i32>, String, String) {
    let output = Command::new(env!("CARGO_BIN_EXE_headwater"))
        .args(["taxonomy", "publish", "--assembly", "starter", "--from"])
        .arg(source)
        .arg("--out")
        .arg(out)
        .arg("--root")
        .arg(root)
        .output()
        .expect("the binary runs");
    (
        output.status.code(),
        String::from_utf8_lossy(&output.stdout).into_owned(),
        String::from_utf8_lossy(&output.stderr).into_owned(),
    )
}

/// `taxonomy publish --from` over a source the caller names, with no recipe.
///
/// The plain stager, beside `publish_assembly_from`'s flattening one. The two
/// reach `--out` by different functions and #581 is a defect of both, so a case
/// about what an artifact carries needs one call of each.
fn publish_plain_from(root: &Path, source: &Path, out: &Path) -> (Option<i32>, String, String) {
    let output = Command::new(env!("CARGO_BIN_EXE_headwater"))
        .args(["taxonomy", "publish", "--from"])
        .arg(source)
        .arg("--out")
        .arg(out)
        .arg("--root")
        .arg(root)
        .output()
        .expect("the binary runs");
    (
        output.status.code(),
        String::from_utf8_lossy(&output.stdout).into_owned(),
        String::from_utf8_lossy(&output.stderr).into_owned(),
    )
}

/// Run a consumer verb against the root that holds its authored pin.
/// The rule `headwater check` reports a pin that no longer names the vendored
/// bytes under.
const PIN_RULE: &str = "taxonomy.pin.diverged";

/// What its finding says, which the report prints only when the rule fires:
/// the rule id alone is also in the list of rules every run prints.
const PIN_FINDING: &str = "does not hash to it";

fn consumer_run(root: &Path, arguments: &[&str]) -> (Option<i32>, String, String) {
    let output = Command::new(env!("CARGO_BIN_EXE_headwater"))
        .args(arguments)
        .arg("--root")
        .arg(root)
        .output()
        .expect("the binary runs");
    (
        output.status.code(),
        String::from_utf8_lossy(&output.stdout).into_owned(),
        String::from_utf8_lossy(&output.stderr).into_owned(),
    )
}

/// A consumer takes the flattened package as a package, rather than repeating
/// the source assembly's bundle selection.
fn flattened_consumer(root: &Root, digest: &str) -> PathBuf {
    let consumer = root.path().join("consumer");
    write(
        &consumer.join(".headwater/taxonomy.yml"),
        &format!(
            "taxonomy:\n  package: acme/starter\n  version: 2.0.0\n  digest: {digest}\ncorpus:\n  root: docs\n"
        ),
    );
    consumer
}

impl Drop for Root {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn copy(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).expect("the destination is made");
    for entry in std::fs::read_dir(from).expect("the source reads") {
        let entry = entry.expect("the entry reads").path();
        let name = entry.file_name().expect("it has a name");
        match entry.is_dir() {
            true => copy(&entry, &to.join(name)),
            false => {
                std::fs::copy(&entry, to.join(name)).expect("the file copies");
            }
        }
    }
}

#[test]
fn a_named_assembly_publishes_one_flattened_package() {
    let root = Root::scratch("assembly-publishes");
    let source = assembly_source(&root, Arm::Sound);
    let out = root.path().join("release");

    let (code, stdout, stderr) = publish_assembly_from(root.path(), &source, &out);
    assert_eq!(code, Some(0), "{stderr}");
    assert!(stdout.contains("published acme/starter 2.0.0"), "{stdout}");
    assert!(
        out.join("release.yml").is_file(),
        "no release record was written"
    );
    let manifest = std::fs::read_to_string(out.join("package.yml")).expect("the manifest reads");
    assert!(manifest.contains("package: acme/starter"), "{manifest}");
    assert!(manifest.contains("taxonomy: taxonomy.yml"), "{manifest}");
    assert!(manifest.contains("form: flattened"), "{manifest}");
    assert!(
        !out.join("bundles").exists(),
        "a flattened package carries bundles"
    );
    assert!(out.join("doctrine/starter/guide.md").is_file());
    assert!(out.join("templates/starter/decision.md").is_file());
}

/// A recipe directory can be named `x#1`, which has the shape of an address
/// with a fragment, and it publishes by name. A name that no recipe has is not
/// printed in the refusal, and an ordinary one is (#2735).
#[test]
fn a_recipe_name_of_the_shape_of_an_address_publishes_and_an_absent_one_is_not_printed() {
    let root = Root::scratch("assembly-odd-name");
    let source = assembly_source(&root, Arm::Sound);
    std::fs::rename(
        source.join("assemblies/starter"),
        source.join("assemblies/x#1"),
    )
    .expect("the recipe is renamed");
    let at = source.join("assemblies/x#1/assembly.yml");
    let text = std::fs::read_to_string(&at).expect("the recipe reads");
    write(
        &at,
        &text.replacen("assembly: starter\n", "assembly: \"x#1\"\n", 1),
    );
    let publish = |name: &str, out: &Path| {
        let output = Command::new(env!("CARGO_BIN_EXE_headwater"))
            .args(["taxonomy", "publish", "--assembly", name, "--from"])
            .arg(&source)
            .arg("--out")
            .arg(out)
            .arg("--root")
            .arg(root.path())
            .output()
            .expect("the binary runs");
        (
            output.status.code(),
            String::from_utf8_lossy(&output.stderr).into_owned(),
        )
    };
    let out = root.path().join("release");
    let (code, stderr) = publish("x#1", &out);
    assert_eq!(code, Some(0), "{stderr}");
    assert!(out.join("release.yml").is_file(), "nothing was published");

    let refused = root.path().join("refused");
    for name in ["nosuch#SEC", "?sig=SEC", "u:SEC@h.test"] {
        let (code, stderr) = publish(name, &refused);
        assert_eq!(code, Some(1), "{name}: {stderr}");
        for part in ["SEC", "sig", "h.test", "nosuch"] {
            assert!(!stderr.contains(part), "{name} printed {part}: {stderr}");
        }
        // The reason differs by host: Windows reads the `u:` of the last name
        // as a drive, so there it is not one directory name.
        assert!(
            stderr.contains("`[not shown]` is not") && stderr.contains("`contents.assemblies`"),
            "{stderr}"
        );
    }
    let (code, stderr) = publish("nosuch", &refused);
    assert_eq!(code, Some(1), "{stderr}");
    assert!(stderr.contains("`nosuch`"), "{stderr}");
    assert!(!refused.exists(), "a refused publish wrote");
}

/// A version the engine cannot order is refused at publish, with and without
/// `--assembly` (#2396, owner ruling of 2026-12-14). No range selects it, so a
/// release of it could never be resolved, migrated to or required.
///
/// `banana` is not a version in either form HW-DR-0157 reads, and
/// `5.10.1-acme.01` is a SemVer pre-release whose numeric identifier has a
/// leading zero, which SemVer 2.0.0 forbids. Each refusal names the version and
/// the file that declares it, and writes nothing to `--out`.
#[test]
fn a_version_the_engine_cannot_order_is_refused_at_publish() {
    for (label, version) in [("banana", "banana"), ("leading-zero", "5.10.1-acme.01")] {
        let root = Root::scratch(&format!("unorderable-plain-{label}"));
        let source = assembly_source(&root, Arm::Sound);
        for name in ["package.yml", "taxonomy.yml"] {
            let at = source.join(name);
            let text = std::fs::read_to_string(&at).expect("the source reads");
            assert!(text.contains("version: 1.0.0\n"), "{name} states 1.0.0");
            write(
                &at,
                &text.replacen("version: 1.0.0\n", &format!("version: {version}\n"), 1),
            );
        }
        let out = root.path().join("release");
        let (code, _stdout, stderr) = publish_plain_from(root.path(), &source, &out);
        assert_eq!(code, Some(1), "plain publish of {version}: {stderr}");
        assert!(!out.exists(), "plain publish of {version} wrote --out");
        assert!(stderr.contains(version), "{stderr}");
        assert!(stderr.contains("package.yml"), "{stderr}");
        assert!(stderr.contains("no range can select it"), "{stderr}");

        let root = Root::scratch(&format!("unorderable-assembly-{label}"));
        let source = assembly_source(&root, Arm::Sound);
        let at = source.join("assemblies/starter/assembly.yml");
        let text = std::fs::read_to_string(&at).expect("the recipe reads");
        assert!(text.contains("version: 2.0.0\n"), "the recipe states 2.0.0");
        write(
            &at,
            &text.replacen("version: 2.0.0\n", &format!("version: {version}\n"), 1),
        );
        let out = root.path().join("release");
        let (code, _stdout, stderr) = publish_assembly_from(root.path(), &source, &out);
        assert_eq!(code, Some(1), "assembly publish of {version}: {stderr}");
        assert!(!out.exists(), "assembly publish of {version} wrote --out");
        assert!(stderr.contains(version), "{stderr}");
        assert!(stderr.contains("assembly.yml"), "{stderr}");
        assert!(stderr.contains("no range can select it"), "{stderr}");
    }
}

/// `requires_engine` of a source, replaced or added after the version line.
fn state_engine_range(source: &Path, range: &str) {
    let at = source.join("package.yml");
    let text = std::fs::read_to_string(&at).expect("the manifest reads");
    let mut lines: Vec<String> = text
        .lines()
        .filter(|line| !line.starts_with("requires_engine:"))
        .map(str::to_string)
        .collect();
    let version = lines
        .iter()
        .position(|line| line.starts_with("version:"))
        .expect("the manifest states a version");
    lines.insert(version + 1, format!("requires_engine: \"{range}\""));
    write(&at, &format!("{}\n", lines.join("\n")));
}

/// A `requires_engine` range that names a build is refused at publish, with
/// and without `--assembly` (#2761).
///
/// No comparison reads the text after a `+`, so such a package goes to every
/// build of the version while its publisher believes that it goes to one. The
/// `engine` key of a corpus is refused for the same reason (HW-DR-0195). A
/// flattened package takes the range of its source, so both paths refuse it.
///
/// The term stands first, last and alone in the range. The one-file source
/// also breaks the floor of its form, and the message has to name the build,
/// because the publisher repairs that term either way. The last two ranges
/// have a pre-release and no build, and they publish.
#[test]
fn a_requires_engine_range_that_names_a_build_is_refused_at_publish() {
    let refused = |label: &str, term: &str, (code, stderr): (Option<i32>, String), out: &Path| {
        let said = stderr.split_whitespace().collect::<Vec<_>>().join(" ");
        assert_eq!(code, Some(1), "{label}: {stderr}");
        assert!(!out.exists(), "{label} wrote --out");
        assert!(
            said.contains(&format!("names a build in `{term}`")),
            "{label}: {stderr}"
        );
        assert!(said.contains("`requires_engine: "), "{label}: {stderr}");
        assert!(said.contains("package.yml"), "{label}: {stderr}");
        assert!(
            said.contains("Take that text out of the range"),
            "{label}: {stderr}"
        );
        // A package has no such key, and a range with no build was not refused.
        assert!(!said.contains("engine_label"), "{label}: {stderr}");
        assert!(!said.contains("the first engine"), "{label}: {stderr}");
        // The source is the publisher's own, and no recipe pins it by digest.
        assert!(!said.contains("by digest"), "{label}: {stderr}");
    };
    for (label, range, term) in [
        ("first", ">=0.1.0+acme <99", ">=0.1.0+acme"),
        ("last", ">=0.1.0 <99.0.0+acme.2", "<99.0.0+acme.2"),
        ("alone", "=0.18.0+acme", "=0.18.0+acme"),
        ("pre-release", ">=0.1.0-a+b <99", ">=0.1.0-a+b"),
        // Two numbers and a build are not a version, so no engine reads this
        // comparator, and it carries a build part.
        ("two-numbers", ">=0.1+acme <99", ">=0.1+acme"),
    ] {
        let root = Root::scratch(&format!("engine-build-{label}"));
        let source = assembly_source(&root, Arm::Sound);
        state_engine_range(&source, range);
        let out = root.path().join("plain");
        let (code, _stdout, stderr) = publish_plain_from(root.path(), &source, &out);
        refused(&format!("plain, {label}"), term, (code, stderr), &out);
        let out = root.path().join("flattened");
        let (code, _stdout, stderr) = publish_assembly_from(root.path(), &source, &out);
        refused(&format!("assembly, {label}"), term, (code, stderr), &out);

        let source = one_file_source(&root, "1.0.0", "");
        state_engine_range(&source, range);
        let out = root.path().join("one-file");
        let (code, _stdout, stderr) = publish_plain_from(root.path(), &source, &out);
        refused(&format!("one file, {label}"), term, (code, stderr), &out);
    }

    for (label, range) in [
        ("one", ">=0.1.0-acme <99"),
        ("two", ">=0.1.0-a.1 <99.0.0-b"),
    ] {
        let root = Root::scratch(&format!("engine-pre-release-{label}"));
        let source = assembly_source(&root, Arm::Sound);
        state_engine_range(&source, range);
        let out = root.path().join("plain");
        let (code, _stdout, stderr) = publish_plain_from(root.path(), &source, &out);
        assert_eq!(code, Some(0), "plain publish of {range}: {stderr}");
        assert_eq!(record_at(&out).requires_engine.as_deref(), Some(range));
        let out = root.path().join("flattened");
        let (code, _stdout, stderr) = publish_assembly_from(root.path(), &source, &out);
        assert_eq!(code, Some(0), "assembly publish of {range}: {stderr}");
        assert_eq!(record_at(&out).requires_engine.as_deref(), Some(range));
    }
}

/// `vendor` over a package that lost its release record says that the record
/// is absent, and it names both causes (#2761).
///
/// The message said that somebody maintains the package, and here `vendor`
/// installed it. The record is `release.yml` in the first package and the last
/// block of `package.yml` in the others, one of which has a doctrine file
/// beside it. The refusal changes no file, and the remedy it gives works: the
/// directory goes out of `.headwater/packages/`, and the next run installs.
#[test]
fn vendor_over_a_package_with_no_release_record_names_both_causes_and_a_remedy_that_works() {
    for label in ["directory", "one-file", "one-file-doctrine"] {
        let root = Root::scratch(&format!("vendor-no-record-{label}"));
        let artifact = root.path().join("artifact");
        let source = match label {
            "directory" => assembly_source(&root, Arm::Sound),
            "one-file" => one_file_source(&root, "1.0.0", ""),
            _ => {
                let source = one_file_source(&root, "1.0.0", "  doctrine: doctrine\n");
                write(&source.join("doctrine/guide.md"), "# Doctrine\n");
                source
            }
        };
        let (code, _stdout, stderr) = publish_plain_from(root.path(), &source, &artifact);
        assert_eq!(code, Some(0), "{label}: {stderr}");
        let digest = headwater_resolve::release::at(&artifact)
            .expect("the published record reads")
            .digest;
        let consumer = root.path().join("consumer");
        write(
            &consumer.join(".headwater/taxonomy.yml"),
            &format!(
                "taxonomy:\n  package: acme/fixture\n  version: 1.0.0\n  digest: {digest}\n  bundles: []\ncorpus:\n  root: docs\n"
            ),
        );
        let (code, _stdout, stderr) = vendor_expecting(&consumer, &artifact, &digest);
        assert_eq!(code, Some(0), "{label}: {stderr}");

        let manifest = installed_manifest(&consumer);
        let directory = manifest.parent().expect("it has a directory").to_path_buf();
        if label == "directory" {
            std::fs::remove_file(directory.join("release.yml")).expect("the record is deleted");
        } else {
            let text = std::fs::read_to_string(&manifest).expect("the manifest reads");
            let at = text.rfind("\nrelease:\n").expect("the record is a block");
            write(&manifest, &text[..=at]);
        }
        let before = snapshot(&consumer);

        let (code, _stdout, stderr) = vendor_expecting(&consumer, &artifact, &digest);
        let said = stderr.split_whitespace().collect::<Vec<_>>().join(" ");
        assert_eq!(code, Some(1), "{label}: {stderr}");
        for part in [
            ".headwater/packages/acme-fixture",
            "carries no release record",
            "the record was deleted",
            "somebody maintains the package by hand",
            "Move the directory out of `.headwater/packages/`",
        ] {
            assert!(said.contains(part), "{label}: no `{part}` in {stderr}");
        }
        assert!(
            !said.contains("rather than one that was vendored"),
            "{label}: {stderr}"
        );
        assert_eq!(before, snapshot(&consumer), "{label}: the refusal wrote");

        std::fs::rename(&directory, root.path().join("moved")).expect("the directory moves out");
        let (code, _stdout, stderr) = vendor_expecting(&consumer, &artifact, &digest);
        assert_eq!(code, Some(0), "{label}: the remedy: {stderr}");
        let installed = headwater_resolve::release::at(&directory).expect("the record reads");
        assert_eq!(installed.digest, digest, "{label}");
    }
}

/// Every key the source declares reaches the flattened artifact, not five of them.
///
/// `flatten::contents` copies through every `contents` key it does not filter,
/// and `flatten::assets` writes two. `conformance` is on one side of that gap
/// and not the other, so before #581 the flattened manifest named a rule set
/// the artifact did not hold and `headwater conformance` failed on the machine
/// of whoever vendored it.
#[test]
fn a_flattened_package_carries_the_conformance_rule_set_its_source_declared() {
    let root = Root::scratch("assembly-conformance");
    let source = assembly_source(&root, Arm::Sound);
    let out = root.path().join("release");

    let (code, _stdout, stderr) = publish_assembly_from(root.path(), &source, &out);
    assert_eq!(code, Some(0), "{stderr}");

    let manifest = std::fs::read_to_string(out.join("package.yml")).expect("the manifest reads");
    assert!(
        manifest.contains("conformance: conformance.yml"),
        "{manifest}"
    );
    assert!(
        out.join("conformance.yml").is_file(),
        "the manifest declares a conformance rule set the artifact does not carry"
    );
    // The key no table in this engine names. `required_kind` returns `None` for
    // it, so nothing in the fix knows what a `glossary` is, and it travels
    // anyway. That is the difference between "every declared member" and "the
    // members somebody remembered to list".
    assert!(manifest.contains("glossary: glossary.yml"), "{manifest}");
    assert!(
        out.join("glossary.yml").is_file(),
        "a `contents` key no table names did not travel, so the fix is a list rather than a rule"
    );
    let record = std::fs::read_to_string(out.join("release.yml")).expect("the release reads");
    for member in ["conformance.yml", "glossary.yml"] {
        assert!(
            record.contains(member),
            "the release record does not name {member}: {record}"
        );
    }
}

/// The conformance rules of `acme/fixture`, as a block, with a title the caller
/// chooses. The title is what says which file a verb read.
fn rules_titled(title: &str) -> String {
    format!(
        "conformance:\n  format: 1\n  rules:\n    - name: pin.current\n      title: {title}\n      decided_by: tree\n      statement: The pin names the installed artifact.\n      remediation: Vendor the published artifact.\n  levels:\n    - name: L0\n      title: Pointed at\n      rules: [pin.current]\n"
    )
}

/// Title of the rule that only the manifest of the source holds.
const MANIFEST_RULE: &str = "The rule the manifest holds";

/// Title of the rule that only `conformance.yml` of the source holds.
const FILE_RULE: &str = "The rule the named file holds";

/// `acme/fixture` with a `conformance:` block in its `package.yml`, and with
/// `line` as its `contents.conformance` line, or with none.
fn rules_in_the_manifest(root: &Root, line: &str) -> PathBuf {
    let source = assembly_source(root, Arm::Sound);
    write(
        &source.join("package.yml"),
        &format!(
            "package: acme/fixture\nversion: 1.0.0\ncontents:\n  taxonomy: taxonomy.yml\n{line}  bundles: bundles\n  assemblies: assemblies\n{}",
            rules_titled(MANIFEST_RULE)
        ),
    );
    write(&source.join("conformance.yml"), &rules_titled(FILE_RULE));
    source
}

/// Install `artifact` by its digest, resolve, and run `headwater conformance`.
///
/// `bundles` is the selection the consumer writes. A plain `acme/fixture` needs
/// its two, because its shelves name kinds that only the bundles declare.
///
/// Each verb before the last one has to exit 0 here, so a case reads the result
/// of `conformance` alone.
fn conformance_of_the_installed(
    consumer: &Path,
    package: &str,
    version: &str,
    bundles: &str,
    artifact: &Path,
) -> (Option<i32>, String, String) {
    let digest = record_at(artifact).digest;
    write(
        &consumer.join(".headwater/taxonomy.yml"),
        &format!(
            "taxonomy:\n  package: {package}\n  version: {version}\n  digest: {digest}\n  bundles: {bundles}\ncorpus:\n  root: docs\n"
        ),
    );
    let (code, _stdout, stderr) = vendor_expecting(consumer, artifact, &digest);
    assert_eq!(code, Some(0), "the artifact does not install: {stderr}");
    let (code, _stdout, stderr) = consumer_run(consumer, &["taxonomy", "resolve"]);
    assert_eq!(code, Some(0), "{stderr}");
    consumer_run(consumer, &["conformance", "--level", "L0"])
}

/// `contents.conformance: package.yml` on the flattening publish path (#2732).
///
/// The generated manifest already carries the block. Before this case, the
/// source `package.yml` also traveled as the member the key names, and it
/// replaced the generated one. The publish exited 0, and `vendor` then refused
/// an artifact whose manifest and release record named two packages.
#[test]
fn an_assembly_whose_source_holds_the_conformance_rules_in_its_manifest_installs_and_conformance_reads_them(
) {
    for (label, named) in [("bare", "package.yml"), ("dotted", "./package.yml")] {
        let root = Root::scratch(&format!("assembly-rules-in-manifest-{label}"));
        let source = rules_in_the_manifest(&root, &format!("  conformance: {named}\n"));
        let out = root.path().join("release");
        let (code, _stdout, stderr) = publish_assembly_from(root.path(), &source, &out);
        assert_eq!(code, Some(0), "{named}: {stderr}");

        let (code, stdout, stderr) = conformance_of_the_installed(
            &root.path().join("consumer"),
            "acme/starter",
            "2.0.0",
            "[]",
            &out,
        );
        assert_eq!(code, Some(0), "{named}: {stderr}");
        assert!(stdout.contains(MANIFEST_RULE), "{named}: {stdout}");

        let manifest = std::fs::read_to_string(out.join("package.yml")).expect("it reads");
        for line in [
            "package: acme/starter\n",
            "version: 2.0.0\n",
            "  conformance: package.yml\n",
        ] {
            assert!(manifest.contains(line), "{named}: {line:?}: {manifest}");
        }
        let mut files = relative_files(&out);
        files.sort();
        assert_eq!(files, ["package.yml", "release.yml", "taxonomy.yml"]);
    }
}

/// `contents.conformance: package.yml` on the plain publish path (#2732).
///
/// The source has no bundle and no assembly, so the artifact is the smallest
/// one: the manifest that holds the rules, the taxonomy and the release record.
#[test]
fn a_package_that_holds_the_conformance_rules_in_its_manifest_installs_as_three_files() {
    let root = Root::scratch("plain-rules-in-manifest");
    let source = root.path().join("source/acme-fixture");
    write(
        &source.join("package.yml"),
        &format!(
            "package: acme/fixture\nversion: 1.0.0\ncontents:\n  taxonomy: taxonomy.yml\n  conformance: package.yml\n{}",
            rules_titled(MANIFEST_RULE)
        ),
    );
    write(
        &source.join("taxonomy.yml"),
        "taxonomy: acme/fixture\nversion: 1.0.0\npurposes:\n  rationale: {intent: explain why a choice was made and what it forecloses}\nkinds:\n  memo: {purpose: rationale}\nshelves:\n  memos: {path: docs/memos/**, homogeneous: true, kind: memo}\n",
    );
    let out = root.path().join("release");
    let (code, _stdout, stderr) = publish_plain_from(root.path(), &source, &out);
    assert_eq!(code, Some(0), "{stderr}");
    let mut files = relative_files(&out);
    files.sort();
    assert_eq!(files, ["package.yml", "release.yml", "taxonomy.yml"]);

    let (code, stdout, stderr) = conformance_of_the_installed(
        &root.path().join("consumer"),
        "acme/fixture",
        "1.0.0",
        "[]",
        &out,
    );
    assert_eq!(code, Some(0), "{stderr}");
    assert!(stdout.contains(MANIFEST_RULE), "{stdout}");
}

/// The `contents.conformance` line decides whether a verb reads the block.
///
/// With no line, `conformance` refuses and names the key. With a line that
/// names another file, that file decides. Both hold on both publish paths, and
/// no publish says a word about the block that nothing reads.
#[test]
fn a_conformance_block_in_the_manifest_is_read_only_where_the_contents_line_names_it() {
    for (label, line) in [
        ("absent", ""),
        ("other", "  conformance: conformance.yml\n"),
    ] {
        for assembly in [false, true] {
            let case = format!("rules-line-{label}-{assembly}");
            let root = Root::scratch(&case);
            let source = rules_in_the_manifest(&root, line);
            let out = root.path().join("release");
            let ((code, _stdout, stderr), package, version, bundles) = if assembly {
                let run = publish_assembly_from(root.path(), &source, &out);
                (run, "acme/starter", "2.0.0", "[]")
            } else {
                let run = publish_plain_from(root.path(), &source, &out);
                (run, "acme/fixture", "1.0.0", "[alpha, beta]")
            };
            assert_eq!(code, Some(0), "{case}: {stderr}");
            assert!(!stderr.contains("conformance"), "{case}: {stderr}");

            let (code, stdout, stderr) = conformance_of_the_installed(
                &root.path().join("consumer"),
                package,
                version,
                bundles,
                &out,
            );
            if line.is_empty() {
                assert_eq!(code, Some(1), "{case}: {stdout}");
                assert!(
                    stderr.contains("`contents.conformance`"),
                    "{case}: {stderr}"
                );
            } else {
                assert_eq!(code, Some(0), "{case}: {stderr}");
                assert!(stdout.contains(FILE_RULE), "{case}: {stdout}");
                assert!(!stdout.contains(MANIFEST_RULE), "{case}: {stdout}");
            }
        }
    }
}

/// The source of a package that is one file: the manifest holds the taxonomy
/// and the conformance rules, and `extra` is more `contents` lines.
///
/// The engine floor is this engine, which is the highest that a publish of the
/// form asks for (HW-DR-0194).
fn one_file_source(root: &Root, version: &str, extra: &str) -> PathBuf {
    let source = root.path().join(format!("source-{version}/acme-fixture"));
    write(
        &source.join("package.yml"),
        &format!(
            "# The package of the acme hub.\npackage: acme/fixture\nversion: {version}\nrequires_engine: \">={}\"\ncontents:\n  taxonomy: package.yml\n  conformance: package.yml\n{extra}{ONE_FILE_TAXONOMY}{}",
            headwater_resolve::release::ENGINE,
            rules_titled(MANIFEST_RULE)
        )
        .replace("{version}", version),
    );
    source
}

const ONE_FILE_TAXONOMY: &str = "taxonomy:\n  taxonomy: acme/fixture\n  version: {version}\n  purposes:\n    rationale: {intent: explain why a choice was made and what it forecloses}\n  kinds:\n    memo: {purpose: rationale}\n  shelves:\n    memos: {path: docs/memos/**, homogeneous: true, kind: memo}\n";

/// Publish a one-file source, and give the directory and the digest it states.
fn one_file_release(root: &Root, version: &str, extra: &str) -> (PathBuf, String) {
    let source = one_file_source(root, version, extra);
    let out = root.path().join(format!("release-{version}"));
    let (code, _stdout, stderr) = publish_plain_from(root.path(), &source, &out);
    assert_eq!(code, Some(0), "{stderr}");
    let record = headwater_resolve::release::at(&out).expect("the published record reads");
    (out, record.digest)
}

/// The installed manifest of `acme/fixture` in `consumer`.
fn installed_manifest(consumer: &Path) -> PathBuf {
    consumer.join(".headwater/packages/acme-fixture/package.yml")
}

/// A consumer that pins and installs the one-file release, resolves it, and
/// passes `check --strict` and `conformance --level L0`.
fn one_file_consumer(root: &Root, artifact: &Path, digest: &str) -> PathBuf {
    let consumer = root.path().join("consumer");
    write(
        &consumer.join(".headwater/taxonomy.yml"),
        &format!(
            "taxonomy:\n  package: acme/fixture\n  version: 1.0.0\n  digest: {digest}\n  bundles: []\ncorpus:\n  root: docs\n"
        ),
    );
    std::fs::create_dir_all(consumer.join("docs")).expect("the corpus root is made");
    let (code, _stdout, stderr) = vendor_expecting(&consumer, artifact, digest);
    assert_eq!(code, Some(0), "{stderr}");
    let (code, _stdout, stderr) = consumer_run(&consumer, &["taxonomy", "resolve"]);
    assert_eq!(code, Some(0), "{stderr}");
    let (code, stdout, stderr) = consumer_run(&consumer, &["check", "--strict"]);
    assert_eq!(code, Some(0), "{stdout}{stderr}");
    let (code, stdout, stderr) = consumer_run(&consumer, &["conformance", "--level", "L0"]);
    assert_eq!(code, Some(0), "{stdout}{stderr}");
    assert!(stdout.contains(MANIFEST_RULE), "{stdout}");
    consumer
}

/// The edits of the decisive case: a name, the text to find, and the text that
/// replaces its last occurrence.
fn one_byte_edits(text: &str) -> Vec<(&'static str, String)> {
    let last = |needle: &str, with: &str| {
        let at = text.rfind(needle).unwrap_or_else(|| panic!("{needle:?}"));
        let mut edited = text.to_string();
        edited.replace_range(at..at + needle.len(), with);
        edited
    };
    // The first hexadecimal digit of the last digest under `after`.
    let digit = |after: &str| {
        let from = text.rfind(after).unwrap_or_else(|| panic!("{after:?}"));
        let start = from + text[from..].find("sha256:").expect("a digest follows") + 7;
        let mut edited = text.to_string();
        let old = &text[start..=start];
        edited.replace_range(start..=start, if old == "0" { "1" } else { "0" });
        edited
    };
    vec![
        ("a comment of the manifest", last("acme hub.", "acme hub!")),
        ("the taxonomy", last("explain why", "explain whY")),
        ("the conformance rules", last("Vendor the", "Vendor thE")),
        ("the release digest", digit("\n  digest: ")),
        ("a member digest", digit("\n      digest: ")),
        (
            "a space in the record",
            last("  members:\n", "  members: \n"),
        ),
    ]
}

/// What `check` says about a one-file package whose bytes are `edited`, against
/// the contract of `taxonomy.pin.diverged` (#2761).
///
/// The digest covers the text above the record, which is as long as `source`.
/// Where that text is the pinned text, the finding names the pin and the reason
/// that the record does not hold, and it gives no computed digest and no file.
/// Where that text moved, it gives the digest of the bytes, and it names the
/// file only while the record holds.
fn assert_the_pin_finding(
    what: &str,
    stdout: &str,
    pin: &str,
    source: &str,
    edited: &str,
    block: &str,
) {
    const HASHED: &str = "the vendored bytes hash to";
    const MOVED: &str = "member moved: package.yml was published as";
    // The report wraps its text and prints a line end of the message as `\n`,
    // so neither is compared.
    let said = stdout.replace("\\n", " ");
    let said = said.split_whitespace().collect::<Vec<_>>().join(" ");
    let (above, record) = edited.split_at(source.len());
    assert!(
        said.contains(&format!("the pin is {pin} and the")),
        "{what}: {stdout}"
    );
    if above == source {
        let reason = match what {
            "the release digest" => "declares the digest",
            "a member digest" => "its own member list hashes to",
            "a space in the record" => "is not the text that a publish writes",
            "the whole block, which is cut" => "no `release:` block ends a package.yml",
            _ => panic!("{what} is not an edit of the record"),
        };
        assert!(
            said.contains("the package holds its release record in package.yml: "),
            "{what}: {stdout}"
        );
        assert!(said.contains(reason), "{what}: {stdout}");
        assert!(!said.contains(HASHED), "{what}: {stdout}");
        assert!(!said.contains("moved:"), "{what}: {stdout}");
        return;
    }
    // The digest that a publish of the edited text states.
    let root = Root::scratch("one-file-republished");
    let from = root.path().join("source/acme-fixture");
    write(&from.join("package.yml"), above);
    let out = root.path().join("release");
    let (code, _stdout, stderr) = publish_plain_from(root.path(), &from, &out);
    assert_eq!(code, Some(0), "{what}: {stderr}");
    let computed = headwater_resolve::release::at(&out)
        .expect("the republished record reads")
        .digest;
    assert_ne!(computed, pin, "{what}");
    assert!(
        said.contains(&format!("{HASHED} {computed}")),
        "{what}: {stdout}"
    );
    let holds = record == block;
    assert_eq!(said.contains(MOVED), holds, "{what}: {stdout}");
    assert_eq!(said.contains("moved:"), holds, "{what}: {stdout}");
}

/// The decisive case of HW-DR-0194: a package that is one file, and one byte
/// changed in each of its three blocks and in the lines of the manifest.
///
/// `vendor` refuses the changed file as an artifact. `check --strict` and
/// `conformance` refuse it as an installed package. The record block is inside
/// the file that states the digest, so three of the edits are in it.
#[test]
fn a_package_that_is_one_file_is_refused_when_one_byte_of_any_block_moves() {
    let root = Root::scratch("one-file");
    let (out, digest) = one_file_release(&root, "1.0.0", "");
    assert_eq!(relative_files(&out), ["package.yml"]);

    // The text of the source is there byte for byte, with the block under it.
    let source = std::fs::read_to_string(root.path().join("source-1.0.0/acme-fixture/package.yml"))
        .expect("the source reads");
    let text = std::fs::read_to_string(out.join("package.yml")).expect("the artifact reads");
    let block = text.strip_prefix(&source).expect("the source text is kept");
    assert!(block.starts_with("release:\n  format: 2\n"), "{block}");

    let consumer = one_file_consumer(&root, &out, &digest);
    let installed = installed_manifest(&consumer);
    assert_eq!(std::fs::read_to_string(&installed).expect("it reads"), text);
    // The lock names the manifest as the source, with a digest of the file.
    let lock =
        std::fs::read_to_string(consumer.join(".headwater/taxonomy.lock")).expect("the lock reads");
    assert!(
        lock.contains(".headwater/packages/acme-fixture/package.yml")
            && lock.contains(&headwater_hash::digest(text.as_bytes())),
        "{lock}"
    );
    assert_eq!(
        relative_files(installed.parent().expect("it has a parent")),
        ["package.yml"]
    );

    let mut edits = one_byte_edits(&text);
    edits.push(("the whole block, which is cut", source.clone()));
    // Three edits are above the record, and four are in it, the cut included.
    let (above, in_record): (Vec<_>, Vec<_>) = edits
        .iter()
        .cloned()
        .partition(|(_, edited)| !edited.starts_with(&source));
    assert_eq!((above.len(), in_record.len()), (3, 4));
    // Each edit of the record again, under a taxonomy that moved too.
    let moved = &above[1].1[..source.len()];
    for (what, edited) in &in_record {
        edits.push((what, format!("{moved}{}", &edited[source.len()..])));
    }
    for (what, edited) in edits {
        let fetched = root.path().join("fetched");
        write(&fetched.join("package.yml"), &edited);
        let adopter = root.path().join("adopter");
        let (code, _stdout, stderr) = vendor_expecting(&adopter, &fetched, &digest);
        assert_eq!(code, Some(1), "vendor took an edit of {what}: {stderr}");
        assert!(!installed_manifest(&adopter).exists(), "{what}: {stderr}");

        write(&installed, &edited);
        let (code, stdout, stderr) = consumer_run(&consumer, &["check", "--strict"]);
        assert_eq!(code, Some(1), "check passed an edit of {what}: {stderr}");
        assert!(
            stdout.contains("taxonomy.pin.diverged"),
            "{what}: {stdout}{stderr}"
        );
        assert_the_pin_finding(what, &stdout, &digest, &source, &edited, block);
        let (code, stdout, stderr) = consumer_run(&consumer, &["conformance", "--level", "L0"]);
        assert_eq!(code, Some(1), "conformance passed an edit of {what}");
        // The run ends before a rule is read out of a file nobody verified.
        assert!(!stdout.contains(MANIFEST_RULE), "{what}: {stdout}{stderr}");
        write(&installed, &text);
    }

    // Damage in the record alone that stops the manifest from loading. No
    // directory then declares the package, so the finding says that it computed
    // no digest, and it does not say what is wrong with the record.
    let at = source.len() + block.find("  members:\n").expect("the block has members");
    for (what, damage) in [
        ("a tab", &b"\tx: 1\n"[..]),
        ("a second key", b"  format: 2\n"),
        ("an open quote", b"  x: \"\n"),
        ("a byte that is not UTF-8", b"  # \xff\n"),
    ] {
        let mut edited = text.clone().into_bytes();
        edited.splice(at..at, damage.iter().copied());
        std::fs::write(&installed, &edited).expect("the manifest is written");
        let (code, stdout, stderr) = consumer_run(&consumer, &["check", "--strict"]);
        assert_eq!(code, Some(1), "check passed {what}: {stderr}");
        let said = stdout.split_whitespace().collect::<Vec<_>>().join(" ");
        assert!(
            said.contains(&format!(
                "the pin is {digest} and no digest of the vendored bytes was computed: no package directory"
            )),
            "{what}: {stdout}"
        );
        assert!(!said.contains("release record"), "{what}: {stdout}");
    }
    // A renamed key leaves no record, so the digest covers the whole file. The
    // finding gives that digest, and it says nothing about a record.
    for key in ["releas:", "Release:", "releases:"] {
        let edited = format!("{source}{}", block.replacen("release:", key, 1));
        write(&installed, &edited);
        let (code, stdout, stderr) = consumer_run(&consumer, &["check", "--strict"]);
        assert_eq!(code, Some(1), "check passed the key {key}: {stderr}");
        let said = stdout.split_whitespace().collect::<Vec<_>>().join(" ");
        let whole = headwater_hash::content_digest(edited.as_bytes());
        let members = headwater_resolve::release::members(installed.parent().expect("a parent"))
            .expect("the members read");
        assert_eq!(members.len(), 1, "{key}");
        assert_eq!(members[0].digest, whole, "{key}");
        assert!(
            said.contains(&format!(
                "the pin is {digest} and the vendored bytes hash to {}",
                headwater_resolve::release::digest_of(&members)
            )),
            "{key}: {stdout}"
        );
        assert!(!said.contains("release record"), "{key}: {stdout}");
        assert!(!said.contains("moved:"), "{key}: {stdout}");
    }
    write(&installed, &text);

    // A file beside the manifest that the record names no member for.
    let beside = installed.with_file_name("extra.md");
    write(&beside, "a note\n");
    let (code, stdout, _stderr) = consumer_run(&consumer, &["check", "--strict"]);
    assert_eq!(code, Some(1), "{stdout}");
    assert!(stdout.contains("extra.md"), "{stdout}");
    let (code, _stdout, stderr) = consumer_run(&consumer, &["conformance"]);
    assert_eq!(code, Some(1), "{stderr}");
    assert!(stderr.contains("extra.md"), "{stderr}");
    std::fs::remove_file(&beside).expect("the note is removed");

    let (code, stdout, stderr) = consumer_run(&consumer, &["check", "--strict"]);
    assert_eq!(code, Some(0), "{stdout}{stderr}");

    // A package maintained in place has no record and no pin, and its rules
    // are read.
    let declaration = consumer.join(".headwater/taxonomy.yml");
    let pinned = std::fs::read_to_string(&declaration).expect("the declaration reads");
    let unpinned: String = pinned
        .lines()
        .filter(|line| !line.contains(&digest))
        .map(|line| format!("{line}\n"))
        .collect();
    write(&declaration, &unpinned);
    write(&installed, &source);
    let (code, stdout, stderr) = consumer_run(&consumer, &["conformance"]);
    assert_eq!(code, Some(0), "{stdout}{stderr}");
    assert!(stdout.contains(MANIFEST_RULE), "{stdout}{stderr}");
}

/// The payload of the major version that the next case moves to.
const ONE_FILE_PAYLOAD: &str = "migration:\n  format: 1\n  from: \">=1 <2\"\n  to: \">=2 <3\"\n\nsteps:\n  - subject: kind\n    from: memo\n    to: [note]\n    because: the word names what the document is\n";

/// `taxonomy diff`, `taxonomy migrate` and `publish --check` read the form.
///
/// The later version declares a migration payload, so its artifact is two
/// files: a payload is a file of its own in this form too.
#[test]
fn diff_and_migrate_and_publish_check_read_a_package_that_is_one_file() {
    let root = Root::scratch("one-file-verbs");
    let (out, digest) = one_file_release(&root, "1.0.0", "");
    let consumer = one_file_consumer(&root, &out, &digest);
    write(
        &consumer.join("docs/memos/one.md"),
        "---\ntitle: One\n---\n\n# One\n\nThe reason for the choice.\n",
    );

    let next = one_file_source(&root, "2.0.0", "  migrations: migrations\n");
    let manifest = next.join("package.yml");
    let text = std::fs::read_to_string(&manifest).expect("the source reads");
    write(
        &manifest,
        &text
            .replace("    memo: {purpose", "    note: {purpose")
            .replace("kind: memo}", "kind: note}"),
    );
    write(&next.join("migrations/1-to-2.yml"), ONE_FILE_PAYLOAD);
    let later = root.path().join("release-2");
    let (code, _stdout, stderr) = publish_plain_from(root.path(), &next, &later);
    assert_eq!(code, Some(0), "{stderr}");
    let mut files: Vec<String> = relative_files(&later)
        .iter()
        .map(|file| file.replace('\\', "/"))
        .collect();
    files.sort();
    assert_eq!(files, ["migrations/1-to-2.yml", "package.yml"]);
    let later_text = later.to_str().expect("the path is UTF-8");

    let (code, stdout, stderr) = consumer_run(
        &consumer,
        &["taxonomy", "diff", later_text, "--to", ">=2 <3"],
    );
    assert_eq!(code, Some(0), "{stdout}{stderr}");
    assert!(stdout.contains("2.0.0 (the artifact)"), "{stdout}{stderr}");
    assert!(
        stdout.contains("kind  memo") || stdout.contains("kind memo"),
        "{stdout}{stderr}"
    );
    let (code, stdout, stderr) = consumer_run(&consumer, &["taxonomy", "migrate", later_text]);
    assert_eq!(code, Some(0), "{stdout}{stderr}");
    assert!(stdout.contains("memo"), "{stdout}{stderr}");

    // An edited record is refused by both, with no pin to compare it with.
    let edited = std::fs::read_to_string(later.join("package.yml"))
        .expect("it reads")
        .replace("  members:\n", "  members: \n");
    write(&later.join("package.yml"), &edited);
    for verb in ["diff", "migrate"] {
        let (code, stdout, _stderr) = consumer_run(&consumer, &["taxonomy", verb, later_text]);
        assert_ne!(code, Some(0), "{verb} read an edited record: {stdout}");
    }

    let source = root.path().join("source-1.0.0/acme-fixture");
    let compare = |expected: i32| {
        let (code, stdout, stderr) = consumer_run(
            &consumer,
            &[
                "taxonomy",
                "publish",
                "--check",
                "--from",
                source.to_str().expect("the path is UTF-8"),
            ],
        );
        assert_eq!(code, Some(expected), "{stdout}{stderr}");
        format!("{stdout}{stderr}")
    };
    assert!(compare(0).contains(&digest));
    let manifest = source.join("package.yml");
    let text = std::fs::read_to_string(&manifest).expect("the source reads");
    write(&manifest, &text.replace("acme hub.", "acme hub!"));
    assert!(compare(1).contains("package.yml"));
}

/// A key that no taxonomy declares is refused inside the `taxonomy:` block, at
/// its line of `package.yml`.
#[test]
fn an_unknown_key_in_the_taxonomy_block_is_refused_at_its_line_of_the_manifest() {
    let root = Root::scratch("one-file-unknown-key");
    let source = one_file_source(&root, "1.0.0", "");
    let manifest = source.join("package.yml");
    let text = std::fs::read_to_string(&manifest)
        .expect("the source reads")
        .replace("  kinds:\n", "  kindz: {}\n  kinds:\n");
    write(&manifest, &text);
    let line = 1 + text
        .lines()
        .position(|line| line == "  kindz: {}")
        .expect("the key is there");
    let out = root.path().join("release");
    let (code, _stdout, stderr) = publish_plain_from(root.path(), &source, &out);
    assert_eq!(code, Some(1), "{stderr}");
    let place = format!("package.yml `kindz` ({line}:3)");
    assert!(stderr.contains(&place), "{stderr}");
    assert!(!out.exists(), "{stderr}");
}

/// A declared directory with no file in it is the case a correct stager still
/// produces, and it is why the guard is general rather than a second key check.
///
/// `reachable` admits each of these: the directory is there and it is a
/// directory. The walk that carries bytes then carries none, because a directory
/// with no file in it has nothing to copy. Both these cases were measured at
/// exit 0 before #581, with the manifest naming a path the artifact did not
/// hold, on both publish paths.
///
/// **Three keys are asserted, and `glossary` is the one that matters most.**
/// `required_kind` names `doctrine` and `templates` and does not name
/// `glossary`, so a guard narrowed to the keys this issue was about would pass a
/// case over `doctrine` alone. Asserting all three at once also pins that every
/// bad key is reported rather than the first.
#[test]
fn a_flattened_manifest_may_not_name_a_member_the_artifact_does_not_carry() {
    let root = Root::scratch("assembly-unwritten");
    let source = assembly_source(&root, Arm::UnwrittenMembers);
    let out = root.path().join("release");

    let (code, _stdout, stderr) = publish_assembly_from(root.path(), &source, &out);
    assert_eq!(code, Some(1), "{stderr}");
    for key in ["doctrine", "templates", "glossary"] {
        assert!(stderr.contains(&format!("`contents.{key}`")), "{stderr}");
    }
    // The namespaced form, which is what the flattened manifest declares and
    // what a consumer would have opened.
    assert!(stderr.contains("doctrine/starter"), "{stderr}");
    assert!(stderr.contains("templates/starter"), "{stderr}");
    assert!(
        !out.exists(),
        "the refused run left partial output at {out:?}"
    );
}

#[test]
fn a_published_manifest_may_not_name_a_member_the_artifact_does_not_carry() {
    let root = Root::scratch("plain-unwritten");
    let source = assembly_source(&root, Arm::UnwrittenMembers);
    let out = root.path().join("release");

    let (code, _stdout, stderr) = publish_plain_from(root.path(), &source, &out);
    assert_eq!(code, Some(1), "{stderr}");
    for key in ["doctrine", "templates", "glossary"] {
        assert!(stderr.contains(&format!("`contents.{key}`")), "{stderr}");
    }
    assert!(
        !out.exists(),
        "the refused run left partial output at {out:?}"
    );
}

/// A key a flattened manifest drops is a key the publisher is told about.
///
/// `flatten::DROPPED` is the ruling — `bundles`, `assemblies` and `migrations`
/// state the source package's composition and version line, and a flattened
/// package inherits neither. The ruling is not in question here. What this pins
/// is that the loss is **reported**, because a publisher who declared
/// `migrations` and receives an artifact without it has lost something they
/// asked for, and #581 is the issue that refuses exactly that in the other
/// direction.
///
/// The source carries a real payload, so the case fails if the drop ever becomes
/// a silent one again: before this, the identical source produced an artifact
/// byte-identical to one declaring no migrations at all.
#[test]
fn a_flattened_publish_names_every_contents_key_it_drops() {
    let root = Root::scratch("assembly-drops");
    let source = assembly_source(&root, Arm::Sound);
    write(
        &source.join("package.yml"),
        "package: acme/fixture\nversion: 1.0.0\ncontents:\n  taxonomy: taxonomy.yml\n  conformance: conformance.yml\n  glossary: glossary.yml\n  bundles: bundles\n  assemblies: assemblies\n  migrations: migrations\n  doctrine: doctrine\n  templates: templates\n",
    );
    write(
        &source.join("migrations/0-to-1.yml"),
        "migration:\n  format: 1\n  from: \">=0 <1\"\n  to: \">=1 <2\"\n\nsteps:\n  - subject: overlay_address\n    from: purposes.gone\n    to: [purposes.behavior]\n    because: the case is about what a flattened manifest drops\n",
    );
    let out = root.path().join("release");

    let (code, _stdout, stderr) = publish_assembly_from(root.path(), &source, &out);
    assert_eq!(code, Some(0), "{stderr}");

    let manifest = std::fs::read_to_string(out.join("package.yml")).expect("the manifest reads");
    // The `contents` block alone. `distribution.derived_from` carries a
    // `bundles:` of its own — the selection this package was flattened from —
    // and that one is provenance rather than a path, so a search over the whole
    // manifest would read it as a declaration and never fail.
    let contents = manifest
        .split_once("contents:")
        .and_then(|(_, rest)| rest.split_once("\ndistribution:"))
        .map(|(block, _)| block.to_string())
        .unwrap_or_else(|| panic!("the flattened manifest has no contents block: {manifest}"));
    for key in ["bundles", "assemblies", "migrations"] {
        assert!(
            !contents.contains(&format!("{key}:")),
            "the flattened `contents` declares `{key}`: {contents}"
        );
        assert!(
            !out.join(key).exists(),
            "the flattened artifact carries `{key}`, which the manifest does not declare"
        );
    }

    // `migrations` is the one the publisher is told about, because it is the one
    // nothing in the artifact represents. `bundles` is resolved into
    // `taxonomy.yml` and `assemblies` is recorded under
    // `distribution.derived_from`, so both are absorbed rather than lost.
    assert!(
        stderr.contains("`contents.migrations`"),
        "the publish dropped a declared payload and said nothing: {stderr}"
    );
    assert!(
        stderr.contains("has no reader here"),
        "the message does not say why the payload was dropped: {stderr}"
    );

    // The absorbed keys stay quiet. A line printed by every flattening publish —
    // and every assembly source declares `bundles`, or there would be no
    // assembly — is a line nobody reads on the publish that loses something.
    for key in ["bundles", "assemblies"] {
        assert!(
            !stderr.contains(&format!("`contents.{key}`")),
            "an absorbed key was reported as a loss: {stderr}"
        );
    }
}

/// The publish that loses nothing says nothing.
///
/// The companion to the case above, and the one that makes its signal worth
/// anything. This repository's own starter recipe is published from a source
/// declaring `bundles` and `assemblies` and no `migrations`, which is the
/// ordinary shape, and its standard error carries no drop notice at all.
#[test]
fn a_flattened_publish_that_loses_nothing_reports_no_drop() {
    let root = Root::scratch("assembly-no-drops");
    let source = assembly_source(&root, Arm::Sound);
    let out = root.path().join("release");

    let (code, _stdout, stderr) = publish_assembly_from(root.path(), &source, &out);
    assert_eq!(code, Some(0), "{stderr}");
    assert!(
        !stderr.contains("nothing in the flattened package carries it"),
        "a publish that loses nothing printed a drop notice: {stderr}"
    );
}

/// The flattened artifact crosses the entire publisher-consumer boundary.
///
/// The source selection has two bundles, but the consumer names no bundles at
/// all. It pins the release digest before `taxonomy vendor` reads the fetched
/// directory, resolves the installed package, and compares the installed
/// taxonomy with the source assembly after identity is removed. This is the
/// batteries-included consumption form: its declarations are the composer's
/// declarations, but bundle choice is no longer part of the consumer's state.
#[test]
fn a_flattened_assembly_is_pinned_vendored_and_resolved_without_bundle_selection() {
    let root = Root::scratch("assembly-consumer");
    let source = assembly_source(&root, Arm::Sound);
    let artifact = root.path().join("release");
    let (code, _stdout, stderr) = publish_assembly_from(root.path(), &source, &artifact);
    assert_eq!(code, Some(0), "{stderr}");

    let release = headwater_resolve::release::read(
        &std::fs::read_to_string(artifact.join("release.yml")).expect("the release reads"),
    )
    .expect("the published record reads");
    let consumer = flattened_consumer(&root, &release.digest);
    let declaration = package::consumer(&consumer).expect("the consumer declaration reads");
    assert!(
        declaration.bundles.is_empty(),
        "a flattened consumer carries no bundle selection: {:?}",
        declaration.bundles
    );

    let (code, _stdout, stderr) = consumer_run(
        &consumer,
        &[
            "taxonomy",
            "vendor",
            artifact.to_str().expect("the artifact is UTF-8"),
        ],
    );
    assert_eq!(code, Some(0), "{stderr}");
    let installed = consumer.join(".headwater/packages/acme-starter");
    assert!(
        installed.join("release.yml").is_file(),
        "the artifact was not vendored"
    );

    let (code, _stdout, stderr) = consumer_run(&consumer, &["taxonomy", "resolve"]);
    assert_eq!(code, Some(0), "{stderr}");
    assert!(
        consumer.join(".headwater/taxonomy.lock").is_file(),
        "a resolved consumer has a lock"
    );

    let source_manifest = package::manifest_at(&source).expect("the source manifest reads");
    let recipe = assembly::read(root.path(), &source, &source_manifest, "starter")
        .expect("the source assembly reads");
    let source_resolution = assembly::resolve(root.path(), &source, &source_manifest, &recipe)
        .expect("the source assembly resolves");
    let installed_manifest =
        package::manifest_at(&installed).expect("the installed manifest reads");
    let installed_flattened = flatten::Flattened {
        manifest: installed_manifest,
        taxonomy: std::fs::read_to_string(installed.join("taxonomy.yml"))
            .expect("the installed taxonomy reads"),
        assets: Vec::new(),
        // `equivalent` compares taxonomy declarations and reads neither of
        // these. This value is read back off an installed artifact rather than
        // produced by a publish, so there is no run behind it whose dropped keys
        // this could name.
        dropped: Vec::new(),
    };
    assert!(
        flatten::equivalent(&source_resolution, &installed_flattened, &recipe),
        "the flattened consumer differs from the source assembly after identity is removed"
    );
}

/// The recipe this repository ships, over the whole publisher-consumer boundary.
///
/// The two cases above prove the mechanism over `acme/fixture`, which is a
/// fixture written to make the boundary visible. This is the first case here to
/// run `--assembly` over the real maintained source, and its subject is the
/// artifact [the vision and scope](../../../../docs/spec/vision-and-scope.md) deliverable 6 promises an adopter:
/// `taxonomy-source/headwater-standard/assemblies/starter/assembly.yml`,
/// published as `headwater/starter`, vendored into a tree that names no bundle,
/// and resolved to a lock.
///
/// It takes the identity and the version out of the recipe rather than writing
/// either one down, so a bump of the starter moves this case with it and never
/// past it.
///
/// **The overlay is the assertion, not scaffolding.** The one answer a
/// batteries-included consumer still owes is the identifier namespace, which no
/// package may hold because a constant a publisher wrote would be minted by
/// every adopter at once. So the consumer below declares two namespace lines and
/// nothing else, and a lock at the end of it is the measurement that the
/// flattened starter needs no other answer.
#[test]
fn the_shipped_starter_recipe_publishes_vendors_and_resolves() {
    let root = Root::scratch("shipped-starter");
    let source = repository().join("taxonomy-source/headwater-standard");
    let artifact = root.path().join("release");

    let source_manifest = package::manifest_at(&source).expect("the source manifest reads");
    let recipe = assembly::read(&repository(), &source, &source_manifest, "starter")
        .expect("the shipped starter recipe reads");
    assert_eq!(recipe.from.bundles.len(), 3, "{:?}", recipe.from.bundles);
    assert!(
        recipe.overlay.is_none(),
        "the shipped recipe declares an overlay, and its three bundles resolve without a hub \
         layer"
    );

    let (code, stdout, stderr) = publish_assembly_from(&repository(), &source, &artifact);
    assert_eq!(code, Some(0), "{stderr}");
    assert!(
        stdout.contains(&format!("published {} {}", recipe.package, recipe.version)),
        "{stdout}"
    );
    let manifest =
        std::fs::read_to_string(artifact.join("package.yml")).expect("the manifest reads");
    assert!(
        manifest.contains(&format!("package: {}", recipe.package)),
        "{manifest}"
    );
    assert!(manifest.contains("form: flattened"), "{manifest}");
    assert!(
        !artifact.join("bundles").exists(),
        "a flattened package carries bundles"
    );
    assert!(
        artifact.join("doctrine/starter/starter.md").is_file(),
        "the doctrine this package declares did not reach the flattened artifact"
    );

    let release = headwater_resolve::release::read(
        &std::fs::read_to_string(artifact.join("release.yml")).expect("the release reads"),
    )
    .expect("the published record reads");
    let consumer = root.path().join("consumer");
    write(
        &consumer.join(".headwater/taxonomy.yml"),
        &format!(
            "taxonomy:\n  package: {}\n  version: {}\n  digest: {}\n  overlay: .headwater/overlay.yml\ncorpus:\n  root: docs\n",
            recipe.package, recipe.version, release.digest
        ),
    );
    write(
        &consumer.join(".headwater/overlay.yml"),
        "add:\n  identifier_schemes.decision_id.namespace: ACME\n  identifier_schemes.obligation_record_id.namespace: ACME\n",
    );
    std::fs::create_dir_all(consumer.join("docs")).expect("the corpus root is made");

    let declaration = package::consumer(&consumer).expect("the consumer declaration reads");
    assert!(
        declaration.bundles.is_empty(),
        "a flattened consumer carries no bundle selection: {:?}",
        declaration.bundles
    );

    let (code, _stdout, stderr) = consumer_run(
        &consumer,
        &[
            "taxonomy",
            "vendor",
            artifact.to_str().expect("the artifact is UTF-8"),
        ],
    );
    assert_eq!(code, Some(0), "{stderr}");
    assert!(
        consumer
            .join(".headwater/packages/headwater-starter/doctrine/starter/starter.md")
            .is_file(),
        "the doctrine did not arrive with the vendored package"
    );
    // HW-DR-0084 promises that the doctrine names `outside_root` once the
    // engine reads it, and #1191 is the page that broke that promise. The
    // adopter receives the promise here, in the vendored doctrine, so the
    // assertion reads this copy and not the source.
    let doctrine = std::fs::read_to_string(
        consumer.join(".headwater/packages/headwater-starter/doctrine/starter/starter.md"),
    )
    .expect("the vendored doctrine is readable");
    assert!(
        doctrine.contains("outside_root"),
        "the starter doctrine does not name `outside_root`, the second route a language regime has to prose (HW-DR-0084)"
    );
    assert!(
        !doctrine.contains("reaches prose only through the kinds that bind it"),
        "the starter doctrine still says a kind is the only route a language regime has to prose"
    );

    let (code, _stdout, stderr) = consumer_run(&consumer, &["taxonomy", "resolve"]);
    assert_eq!(code, Some(0), "{stderr}");
    assert!(
        consumer.join(".headwater/taxonomy.lock").is_file(),
        "a resolved flattened starter has a lock"
    );

    // The verb that reads `contents.conformance`, run against the vendored
    // flattened package rather than against the lock. #581 is the reason it is
    // here: `vendor` and `resolve` both exited 0 over an artifact whose manifest
    // named a rule set it did not carry, and this is the first reader that opens
    // the path. `headwater conformance` also verifies the installed bytes
    // against the release record, so hand-placing the file cannot satisfy it.
    assert!(
        consumer
            .join(".headwater/packages/headwater-starter/conformance.yml")
            .is_file(),
        "the conformance rule set did not arrive with the vendored package"
    );
    let (code, stdout, stderr) = consumer_run(&consumer, &["conformance"]);
    assert_eq!(code, Some(0), "{stderr}");
    assert!(stdout.contains("L1"), "{stdout}");
}

/// **Which verb an adopter runs decides whether a hand edit to a vendored
/// package is found.** `headwater conformance --level L0` recomputes the digest
/// of every installed member and refuses; `headwater taxonomy resolve` exits 0
/// over the same tree, because it compares the version the manifest declares
/// against the version the consumer pinned and reads no digest at all
/// (`headwater_resolve::package::sources`).
///
/// This is [#517](https://github.com/headwater-ai/headwater/issues/517)'s only
/// surviving complaint. The recheck it asked for landed in `c09625a` on
/// 2026-08-25, eleven days before the issue was filed, so what remains is the
/// pairing: the recheck exists and the verb an adopter is most likely to put in
/// a build does not perform it. `resolve` still reads no digest, and
/// [#1186](https://github.com/headwater-ai/headwater/issues/1186) put the
/// recheck in the two verbs an adopter's commit hook and CI do run:
/// `check --strict` reports `taxonomy.pin.diverged` as an error, and
/// `taxonomy validate` refuses with exit 1, in both arms below.
///
/// The conformance crate holds the same pairing at the library level. This case
/// is the CLI half of it, because an exit status is what a build reads, and a
/// library call that returns `Ok` is not the same claim as a process that
/// returns 0.
///
/// **The order is the assertion.** Publish, then pin, then vendor, then resolve,
/// and the hand edit lands after the publish that computed the pinned digest. A
/// resolve before the publish would move the sources with the record and both
/// sides of the comparison would agree.
///
/// The edited member is a doctrine file, which is a member of the release and
/// names no path in the lock's `sources:` list. That is the same shape as
/// `conformance.yml` in this repository's own package, and it is the shape that
/// no other gate covers.
///
/// **Two arms, because the two numbers fail differently.** A pin that no longer
/// names the installed bytes is a gap in a reading, so a plain run exits 0 with
/// `pin.current` in its report and `--level L0` is what turns that into a
/// non-zero exit. Installed bytes that no longer match their own record refuse
/// ahead of every reading and at every level, because a rule set read out of a
/// diverged package is a rule set the run cannot trust. Only the first arm is
/// the one `--level` decides, and a sentence that credited `--level` with both
/// would be wrong about the second.
#[test]
fn a_pin_that_no_longer_names_the_installed_bytes_fails_check_validate_and_conformance_and_not_resolve(
) {
    let root = Root::scratch("pin-recheck-pairing");
    let source = repository().join("taxonomy-source/headwater-standard");
    let artifact = root.path().join("release");

    let (code, _stdout, stderr) = publish_assembly_from(&repository(), &source, &artifact);
    assert_eq!(code, Some(0), "{stderr}");
    let release = headwater_resolve::release::read(
        &std::fs::read_to_string(artifact.join("release.yml")).expect("the release reads"),
    )
    .expect("the published record reads");

    let source_manifest = package::manifest_at(&source).expect("the source manifest reads");
    let recipe = assembly::read(&repository(), &source, &source_manifest, "starter")
        .expect("the shipped starter recipe reads");
    let consumer = root.path().join("consumer");
    write(
        &consumer.join(".headwater/taxonomy.yml"),
        &format!(
            "taxonomy:\n  package: {}\n  version: {}\n  digest: {}\n  overlay: .headwater/overlay.yml\ncorpus:\n  root: docs\n",
            recipe.package, recipe.version, release.digest
        ),
    );
    write(
        &consumer.join(".headwater/overlay.yml"),
        "add:\n  identifier_schemes.decision_id.namespace: ACME\n  identifier_schemes.obligation_record_id.namespace: ACME\n",
    );
    std::fs::create_dir_all(consumer.join("docs")).expect("the corpus root is made");

    let (code, _stdout, stderr) = consumer_run(
        &consumer,
        &[
            "taxonomy",
            "vendor",
            artifact.to_str().expect("the artifact is UTF-8"),
        ],
    );
    assert_eq!(code, Some(0), "{stderr}");

    // Both verbs agree over the tree `vendor` wrote. Without this, a later
    // non-zero could be anything the fixture got wrong.
    let (code, _stdout, stderr) = consumer_run(&consumer, &["taxonomy", "resolve"]);
    assert_eq!(code, Some(0), "{stderr}");
    let (code, _stdout, stderr) = consumer_run(&consumer, &["conformance", "--level", "L0"]);
    assert_eq!(
        code,
        Some(0),
        "the freshly vendored tree does not reach L0: {stderr}"
    );
    // The two everyday verbs are clean over the same tree, so that a later 1
    // from either is the drift and not the fixture.
    let (code, stdout, stderr) = consumer_run(&consumer, &["check", "--strict"]);
    assert_eq!(
        code,
        Some(0),
        "the freshly vendored tree fails `check --strict`: {stdout}\n{stderr}"
    );
    assert!(!stdout.contains(PIN_FINDING), "{stdout}");
    let (code, _stdout, stderr) = consumer_run(&consumer, &["taxonomy", "validate"]);
    assert_eq!(
        code,
        Some(0),
        "the freshly vendored tree fails `validate`: {stderr}"
    );
    // The read set of the clean run carries the pin and every vendored member,
    // so a gate over a later tree sees either move. Over the same tree it
    // carries.
    let read_set = root.path().join("clean.readset");
    let read_set = read_set.to_str().expect("the read set path is UTF-8");
    let (code, _stdout, stderr) = consumer_run(&consumer, &["check", "--read-set", read_set]);
    assert_eq!(code, Some(0), "{stderr}");
    let recorded = std::fs::read_to_string(read_set).expect("the read set reads");
    for needle in [
        ".headwater/taxonomy.yml",
        ".headwater/packages/headwater-starter/doctrine/starter/starter.md",
    ] {
        assert!(
            recorded.contains(needle),
            "the read set does not list `{needle}`: {recorded}"
        );
    }
    // The gate never carries this verdict, because six corpus-grained rules
    // are barriers, so what it names as moved is the assertion and its exit
    // status is not.
    let (_code, stdout, _stderr) = consumer_run(&consumer, &["gate", "--read-set", read_set]);
    for moved in [".headwater/taxonomy.yml", "starter.md"] {
        assert!(
            !stdout.contains(moved),
            "the gate names `{moved}` over the tree the read set was taken from: {stdout}"
        );
    }

    // ---- Arm one: the pin moved and the bytes did not. ------------------
    //
    // `pin.current` reports a gap, so `--level L0` is what turns the report
    // into a non-zero exit and a plain run still exits 0 with the gap in the
    // report. The resolver exits 0 over the same tree because it never reads a
    // digest.
    let stale = "sha256:0000000000000000000000000000000000000000000000000000000000000000";
    let authored = consumer.join(".headwater/taxonomy.yml");
    let pin = std::fs::read_to_string(&authored).expect("the authored pin reads");
    write(&authored, &pin.replace(&release.digest, stale));

    let (code, _stdout, stderr) = consumer_run(&consumer, &["taxonomy", "resolve"]);
    assert_eq!(
        code,
        Some(0),
        "the resolver read the pinned digest, so this pairing no longer holds: {stderr}"
    );
    let (code, stdout, stderr) = consumer_run(&consumer, &["conformance"]);
    assert_eq!(code, Some(0), "a plain run moved its exit status: {stderr}");
    assert!(
        stdout.contains("pin.current"),
        "the report does not name the reading that found the stale pin: {stdout}"
    );
    let (code, stdout, stderr) = consumer_run(&consumer, &["conformance", "--level", "L0"]);
    assert_ne!(code, Some(0), "a stale pin reached L0: {stdout}\n{stderr}");
    assert!(
        format!("{stdout}\n{stderr}").contains("pin.current"),
        "the refusal does not name the reading: {stdout}\n{stderr}"
    );
    // The commit gate carries the recheck: the pin as written, and the digest
    // of the bytes on disk, which is still the published one.
    let (code, stdout, stderr) = consumer_run(&consumer, &["check", "--strict"]);
    assert_eq!(
        code,
        Some(1),
        "a stale pin passed `check --strict`: {stdout}\n{stderr}"
    );
    for needle in [PIN_RULE, PIN_FINDING, stale, release.digest.as_str()] {
        assert!(
            stdout.contains(needle),
            "`check` does not say `{needle}`: {stdout}"
        );
    }
    let (code, _stdout, stderr) = consumer_run(&consumer, &["taxonomy", "validate"]);
    assert_eq!(code, Some(1), "a stale pin passed `validate`: {stderr}");
    let (_code, stdout, _stderr) = consumer_run(&consumer, &["gate", "--read-set", read_set]);
    assert!(
        stdout.contains(".headwater/taxonomy.yml"),
        "the gate does not name the moved pin: {stdout}"
    );
    for needle in [stale, release.digest.as_str()] {
        assert!(
            stderr.contains(needle),
            "`validate` does not say `{needle}`: {stderr}"
        );
    }

    // ---- Arm two: the bytes moved and the pin did not. -------------------
    //
    // The hand edit lands after the publish that computed the pinned digest and
    // after the vendor that installed the bytes it names.
    write(&authored, &pin);
    let installed =
        consumer.join(".headwater/packages/headwater-starter/doctrine/starter/starter.md");
    let carried = std::fs::read_to_string(&installed).expect("the installed doctrine reads");
    std::fs::write(
        &installed,
        format!("{carried}\n<!-- hand-edited after vendor, never through `vendor` -->\n"),
    )
    .expect("the hand edit writes");

    let (code, _stdout, stderr) = consumer_run(&consumer, &["taxonomy", "resolve"]);
    assert_eq!(
        code,
        Some(0),
        "the resolver refused the edited tree, so this pairing no longer holds: {stderr}"
    );

    // The commit gate sees the edit: the pin, a computed digest that is not
    // the pin, and the member that moved.
    let (code, stdout, stderr) = consumer_run(&consumer, &["check", "--strict"]);
    assert_eq!(
        code,
        Some(1),
        "an edited member passed `check --strict`: {stdout}\n{stderr}"
    );
    for needle in [
        PIN_RULE,
        PIN_FINDING,
        release.digest.as_str(),
        "doctrine/starter/starter.md",
    ] {
        assert!(
            stdout.contains(needle),
            "`check` does not say `{needle}`: {stdout}"
        );
    }
    let computed = headwater_resolve::release::digest_of(
        &headwater_resolve::release::members(
            &consumer.join(".headwater/packages/headwater-starter"),
        )
        .expect("the installed members read"),
    );
    assert_ne!(computed, release.digest, "the hand edit moved no byte");
    assert!(
        stdout.contains(&computed),
        "`check` does not name the digest it computed, `{computed}`: {stdout}"
    );
    let (code, _stdout, stderr) = consumer_run(&consumer, &["taxonomy", "validate"]);
    assert_eq!(
        code,
        Some(1),
        "an edited member passed `validate`: {stderr}"
    );
    let (_code, stdout, _stderr) = consumer_run(&consumer, &["gate", "--read-set", read_set]);
    assert!(
        stdout.contains("doctrine/starter/starter.md"),
        "the gate does not name the member that moved: {stdout}"
    );
    for needle in [
        release.digest.as_str(),
        computed.as_str(),
        "doctrine/starter/starter.md",
    ] {
        assert!(
            stderr.contains(needle),
            "`validate` does not say `{needle}`: {stderr}"
        );
    }

    // Moved bytes are refused ahead of every reading and at every level: a rule
    // set read out of a package whose bytes no longer match its record is a rule
    // set nothing can trust, so the run ends rather than reports. `--level` is
    // therefore not what makes this one non-zero, which is the difference
    // between this arm and the one above.
    for arguments in [
        vec!["conformance"],
        vec!["conformance", "--level", "L0"],
        vec!["conformance", "--level", "L1"],
    ] {
        let (code, stdout, stderr) = consumer_run(&consumer, &arguments);
        assert_eq!(
            code,
            Some(1),
            "an edited member passed `{arguments:?}`: {stdout}\n{stderr}"
        );
        let said = format!("{stdout}\n{stderr}");
        assert!(
            said.contains("doctrine/starter/starter.md"),
            "the refusal does not name the member that moved: {said}"
        );
        assert!(
            said.contains("no longer match"),
            "the refusal does not say the bytes moved: {said}"
        );
    }
}

#[test]
fn an_invalid_assembly_refuses_before_it_creates_output() {
    let root = Root::scratch("assembly-refuses");
    let source = assembly_source(&root, Arm::UnselectableBundle);
    let out = root.path().join("release");

    let (code, _stdout, stderr) = publish_assembly_from(root.path(), &source, &out);
    assert_eq!(code, Some(1), "{stderr}");
    assert!(stderr.contains("`missing`"), "{stderr}");
    assert!(stderr.contains("nothing was published"), "{stderr}");
    assert!(
        !out.exists(),
        "the refused run left partial output at {out:?}"
    );
}

/// A `contents` key can name the file that the publish generates. The bytes of
/// one replaced the other, and the exit status was 0 (#2755).
#[test]
fn an_assembly_with_two_members_on_one_path_is_refused_and_leaves_the_output_as_it_was() {
    let root = Root::scratch("assembly-one-path");
    let source = assembly_source(&root, Arm::Sound);
    let manifest = source.join("package.yml");
    let text = std::fs::read_to_string(&manifest).expect("the manifest reads");
    let clash = text.replace("glossary: glossary.yml", "glossary: taxonomy.yml");
    assert_ne!(text, clash);
    write(&manifest, &clash);

    let absent = root.path().join("absent");
    let empty = root.path().join("empty");
    std::fs::create_dir(&empty).expect("the empty output is made");
    for out in [&absent, &empty] {
        let (code, _stdout, stderr) = publish_assembly_from(root.path(), &source, out);
        assert_eq!(code, Some(1), "{stderr}");
        for says in [
            "`contents.taxonomy`",
            "`contents.glossary`",
            "`taxonomy.yml`",
            "nothing was published",
        ] {
            assert!(stderr.contains(says), "no {says} in {stderr}");
        }
    }
    assert!(!absent.exists(), "the refused run made {absent:?}");
    let left = std::fs::read_dir(&empty).expect("the empty output is still there");
    assert_eq!(left.count(), 0, "the refused run wrote in {empty:?}");
    for staging in ["absent~staging", "empty~staging"] {
        assert!(!root.path().join(staging).exists(), "{staging} is left");
    }
}

/// A plain publish puts an outside `contents.bundles` at `bundles/`, where the
/// package can hold a file of its own. The library's file replaced it, and the
/// exit status was 0 (#2863). With equal bytes nothing is lost, and it publishes.
#[test]
fn a_plain_publish_with_two_files_on_one_path_is_refused_and_leaves_the_output_as_it_was() {
    let root = Root::scratch("plain-one-path");
    let source = root.path().join(".headwater/packages/acme-fixture");
    write(
        &source.join("package.yml"),
        "package: acme/fixture\nversion: 1.0.0\ncontents:\n  taxonomy: taxonomy.yml\n  \
         bundles: ../../../library\n",
    );
    write(
        &source.join("taxonomy.yml"),
        "taxonomy: acme/fixture\nversion: 1.0.0\npurposes:\n  rationale: {intent: explain why a \
         choice was made}\nkinds:\n  note: {purpose: rationale}\nshelves:\n  notes: {path: \
         docs/notes/**, homogeneous: true, kind: note}\n",
    );
    let bundle = "bundle: extra\nextends: acme/fixture\nadd:\n  purposes.procedure: {intent: \
                  state how a task is carried out}\n  kinds.procedure_note: {purpose: \
                  procedure}\n  shelves.procedure_notes: {path: docs/procedures/**, \
                  homogeneous: true, kind: procedure_note}\n";
    write(&root.path().join("library/extra/bundle.yml"), bundle);
    let own = source.join("bundles/extra/bundle.yml");
    write(&own, "a different file\n");

    let absent = root.path().join("absent");
    let empty = root.path().join("empty");
    std::fs::create_dir(&empty).expect("the empty output is made");
    for out in [&absent, &empty] {
        let (code, _stdout, stderr) = publish_plain_from(root.path(), &source, out);
        assert_eq!(code, Some(1), "{stderr}");
        for says in [
            "to `bundles/extra/bundle.yml`",
            "`.headwater/packages/acme-fixture/bundles/extra/bundle.yml`",
            "`library/extra/bundle.yml`",
            "nothing was published",
        ] {
            assert!(stderr.contains(says), "no {says} in {stderr}");
        }
    }
    assert!(!absent.exists(), "the refused run made {absent:?}");
    let left = std::fs::read_dir(&empty).expect("the empty output is still there");
    assert_eq!(left.count(), 0, "the refused run wrote in {empty:?}");
    for staging in ["absent~staging", "empty~staging"] {
        assert!(!root.path().join(staging).exists(), "{staging} is left");
    }

    write(&own, bundle);
    let (code, _stdout, stderr) = publish_plain_from(root.path(), &source, &absent);
    assert_eq!(code, Some(0), "{stderr}");
    let shipped = std::fs::read_to_string(absent.join("bundles/extra/bundle.yml"));
    assert_eq!(shipped.expect("the bundle ships"), bundle);
}

/// An assembly whose flattened taxonomy declares a projection the generator
/// refuses does not publish, and the same recipe with an output the generator
/// reads does (#1743).
///
/// The flattened taxonomy is what an assembly ships, so it is what the gate
/// reads. The second half holds the gate to the extension and not to the
/// presence of a `projections` key: the one edit between the two runs is
/// `.txt` to `.md`.
#[test]
fn an_assembly_whose_projection_the_generator_refuses_does_not_publish() {
    for (output, refused) in [("{shelf}/README.txt", true), ("{shelf}/README.md", false)] {
        let root = Root::scratch("assembly-projection");
        let source = assembly_source(&root, Arm::Sound);
        let taxonomy = source.join("taxonomy.yml");
        let text = std::fs::read_to_string(&taxonomy).expect("the taxonomy reads");
        write(
            &taxonomy,
            &format!(
                "{text}projections:\n  - {{kind: shelf_index, for: [specifications], output: \"{output}\"}}\n"
            ),
        );
        let out = root.path().join("release");

        let (code, stdout, stderr) = publish_assembly_from(root.path(), &source, &out);
        if refused {
            assert_eq!(code, Some(1), "{stdout}\n{stderr}");
            assert!(stderr.contains("nothing was published"), "{stderr}");
            assert!(stderr.contains("projections.0.output"), "{stderr}");
            assert!(stderr.contains("README.txt"), "{stderr}");
            assert!(
                stderr.contains("assemblies/starter/assembly.yml"),
                "the refusal names the recipe: {stderr}"
            );
            assert!(
                !out.exists(),
                "the refused run left partial output at {out:?}"
            );

            // The other two routes the CLI takes to a publish carry the gate as
            // well: `--from` with no recipe, and a recipe of a package that
            // `--package` finds under `.headwater/packages/`.
            let plain = root.path().join("plain");
            let (code, stdout, stderr) = publish_plain_from(root.path(), &source, &plain);
            assert_eq!(code, Some(1), "{stdout}\n{stderr}");
            assert!(
                stderr.contains("this taxonomy: `projections.0.output`"),
                "the plain `--from` publish names the declaration: {stderr}"
            );
            assert!(!plain.exists(), "{stderr}");

            copy(
                &source,
                &root.path().join(".headwater/packages/acme-fixture"),
            );
            let found = root.path().join("found");
            let output = Command::new(env!("CARGO_BIN_EXE_headwater"))
                .args(["taxonomy", "publish", "--package", "acme/fixture"])
                .args(["--assembly", "starter", "--out"])
                .arg(&found)
                .arg("--root")
                .arg(root.path())
                .output()
                .expect("the binary runs");
            let stderr = String::from_utf8_lossy(&output.stderr);
            assert_eq!(output.status.code(), Some(1), "{stderr}");
            assert!(
                stderr.contains("this taxonomy: `projections.0.output`"),
                "the `--package --assembly` publish names the declaration: {stderr}"
            );
            assert!(!found.exists(), "{stderr}");
        } else {
            assert_eq!(code, Some(0), "{stdout}\n{stderr}");
            assert!(out.join("taxonomy.yml").exists(), "{stdout}");
        }
    }
}

/// A projection that only a bundle declares is refused at publish as well
/// (#1743).
///
/// The base reads clean, so a gate that read the source taxonomy alone would
/// pass this package. The gate reads the widest set, which is every bundle the
/// package ships, because each of them reaches some consumer.
#[test]
fn a_projection_only_a_bundle_declares_is_refused_at_publish() {
    let root = Root::scratch("bundle-projection");
    let source = assembly_source(&root, Arm::Sound);
    let bundle = source.join("bundles/beta/bundle.yml");
    let text = std::fs::read_to_string(&bundle).expect("the bundle reads");
    write(
        &bundle,
        &format!(
            "{text}  projections:\n    - {{kind: shelf_index, for: [betas], output: \"{{shelf}}/README.txt\"}}\n"
        ),
    );
    let out = root.path().join("plain");

    let (code, stdout, stderr) = publish_plain_from(root.path(), &source, &out);
    assert_eq!(code, Some(1), "{stdout}\n{stderr}");
    assert!(
        stderr.contains("this taxonomy: `projections.0.output`") && stderr.contains("README.txt"),
        "the refusal names the declaration a bundle added: {stderr}"
    );
    assert!(!out.exists(), "{stderr}");
}

/// An assembly whose selected bundle declares a projection the generator
/// refuses does not publish (#1743, the parent's veto of PR #1749).
///
/// The base reads clean, so a gate that read the base source on the assembly
/// path would pass this recipe. The gate there reads the flattened taxonomy,
/// which is what ships and which carries what `beta` added.
#[test]
fn an_assembly_whose_selected_bundle_declares_a_refused_projection_does_not_publish() {
    let root = Root::scratch("assembly-bundle-projection");
    let source = assembly_source(&root, Arm::Sound);
    let bundle = source.join("bundles/beta/bundle.yml");
    let text = std::fs::read_to_string(&bundle).expect("the bundle reads");
    write(
        &bundle,
        &format!(
            "{text}  projections:\n    - {{kind: shelf_index, for: [betas], output: \"{{shelf}}/README.txt\"}}\n"
        ),
    );
    let out = root.path().join("release");

    let (code, stdout, stderr) = publish_assembly_from(root.path(), &source, &out);
    assert_eq!(code, Some(1), "{stdout}\n{stderr}");
    assert!(stderr.contains("nothing was published"), "{stderr}");
    assert!(
        stderr.contains("this taxonomy: `projections.0.output`") && stderr.contains("README.txt"),
        "the refusal names the declaration the selected bundle added: {stderr}"
    );
    assert!(
        !out.exists(),
        "the refused run left partial output at {out:?}"
    );
}

/// Publish refuses whatever the generator's reader refuses, and not only the
/// output extension of #1344, and it reports every refusal rather than the
/// first (#1743, the first verify of PR #1749).
///
/// The first arm declares one verb index with a `.md` output, which the
/// extension rule passes, and `committed: false`, which the reader refuses for
/// a reason of its own. The second arm adds a `.txt` projection in front of
/// it, so the refusal must name both `projections.0` and `projections.1`.
#[test]
fn publish_refuses_every_projection_the_generator_refuses_and_names_each_one() {
    // A `verb_index`, because a `shelf_index` takes `committed: false` since
    // HW-DR-0154 and a verb index is still read in the tree.
    let committed = "  - {kind: verb_index, output: \"docs/verbs.md\", committed: false}\n";
    let extension =
        "  - {kind: shelf_index, for: [specifications], output: \"{shelf}/README.txt\"}\n";
    for (label, declared, named) in [
        (
            "committed-only",
            committed.to_string(),
            vec!["projections.0"],
        ),
        (
            "two-refused",
            format!("{extension}{committed}"),
            vec!["projections.0.output", "projections.1"],
        ),
    ] {
        let root = Root::scratch(label);
        let source = assembly_source(&root, Arm::Sound);
        let taxonomy = source.join("taxonomy.yml");
        let text = std::fs::read_to_string(&taxonomy).expect("the taxonomy reads");
        write(&taxonomy, &format!("{text}projections:\n{declared}"));
        let out = root.path().join("plain");

        let (code, stdout, stderr) = publish_plain_from(root.path(), &source, &out);
        assert_eq!(code, Some(1), "{label}: {stdout}\n{stderr}");
        assert!(
            stderr.contains("nothing was published"),
            "{label}: {stderr}"
        );
        assert!(
            stderr.contains("committed"),
            "{label}: the refusal names the `committed` reason: {stderr}"
        );
        for name in named {
            assert!(
                stderr.contains(&format!("this taxonomy: `{name}")),
                "{label}: the refusal names `{name}`: {stderr}"
            );
        }
        assert!(!out.exists(), "{label}: {stderr}");
    }
}

/// A recipe whose selection leaves a name dangling is refused at the publish.
///
/// This is [#582](https://github.com/headwater-ai/headwater/issues/582), and
/// before it the same run exited 0 and printed `published acme/starter 2.0.0`.
/// The artifact it wrote was refused at the consumer's own `taxonomy resolve`,
/// so the publisher was told the handoff was good and the adopter found out it
/// was not.
///
/// **The case lives here rather than in `resolve/tests/publish.rs`, which is
/// where #582's own second clause puts it.** The assembly fixtures are here:
/// `assembly_source` already carries a source package with a recipe and a
/// broken/working boolean, and `an_invalid_assembly_refuses_before_it_creates
/// _output` above already asserts the exit status, the message and the disk over
/// it. A third assembly fixture in the other file would be a second enumeration
/// of one thing. The plain publish path has its own case, over there, beside the
/// widest-set refusal it belongs to.
///
/// Four assertions. The exit status is the one that moved. The recipe path and
/// the selection are what tell a publisher which line to edit. `beta` is the
/// name the omission left dangling, and it is also the bundle the advice names,
/// which is [#579](https://github.com/headwater-ai/headwater/issues/579)'s
/// recipe half arriving here. `!out.exists()` is the same disk claim every
/// refusal on this path makes.
/// An assembly whose flattened taxonomy breaks a resolver rule other than
/// referential integrity does not publish (#2258).
///
/// The glue relation of the recipe declares `nuclearity: multinuclear` and
/// keeps `nucleus: from`. Every name still resolves, so the referential reading
/// passes it, and before #2258 the flattened artifact published with exit 0 and
/// its consumer met `relation coherence` at `taxonomy resolve`. The plain publish of the same
/// source passes, because it never reads the recipe's overlay: the assembly
/// path is the only one that can refuse this.
#[test]
fn an_assembly_whose_flattened_taxonomy_breaks_a_resolver_rule_does_not_publish() {
    let root = Root::scratch("assembly-breaks-a-rule");
    let source = assembly_source(&root, Arm::BreaksARule);
    let out = root.path().join("release");

    let (code, _stdout, stderr) = publish_assembly_from(root.path(), &source, &out);
    assert_eq!(code, Some(1), "{stderr}");
    assert!(stderr.contains("nothing was published"), "{stderr}");
    assert!(
        stderr.contains(
            "this recipe selects [alpha, beta], and that selection breaks one rule that every \
             resolved taxonomy is held to"
        ),
        "the refusal names the recipe's selection and the count of rules: {stderr}"
    );
    assert!(
        stderr.contains(
            "`relations.connects.nucleus`: relation coherence: names `from`, and a multinuclear \
             relation has no nucleus"
        ),
        "the refusal is the resolver's own sentence: {stderr}"
    );
    assert!(
        !out.exists(),
        "the refused run left partial output at {out:?}"
    );
}

#[test]
fn an_assembly_whose_selection_omits_a_bundle_another_bundle_needs_does_not_publish() {
    let root = Root::scratch("assembly-incomplete");
    let source = assembly_source(&root, Arm::IncompleteSelection);
    let out = root.path().join("release");

    let (code, _stdout, stderr) = publish_assembly_from(root.path(), &source, &out);
    assert_eq!(code, Some(1), "{stderr}");
    assert!(stderr.contains("nothing was published"), "{stderr}");
    assert!(
        stderr.contains("assembly.yml"),
        "the refusal names the recipe file to edit: {stderr}"
    );
    assert!(
        stderr.contains("[alpha]"),
        "the refusal names the selection: {stderr}"
    );
    assert!(
        stderr.contains("`beta`"),
        "the refusal names the dangling name: {stderr}"
    );
    assert!(
        stderr.contains("shelves.betas.kind"),
        "the refusal names the address that reads it: {stderr}"
    );
    // #579's recipe half. The consumer path already names the bundle to add;
    // a publisher who narrows a recipe is in the same position and, before
    // this, was told nothing at all.
    assert!(
        stderr.contains("`beta` declares 1 of the 1"),
        "the advice names the bundle to add back: {stderr}"
    );
    assert!(
        stderr.contains("`from.bundles:`"),
        "the advice names the key a publisher edits, not the consumer's: {stderr}"
    );
    assert!(
        !stderr.contains(".headwater/taxonomy.yml"),
        "the advice sends a publisher to the recipe and never to a consumer declaration: {stderr}"
    );
    assert!(
        !out.exists(),
        "the refused run left partial output at {out:?}"
    );
}

/// A recipe that leaves a purpose unserved is told which bundle serves it, on
/// standard error, and the publish still refuses (#2381).
///
/// `main.rs` prints whatever `for_publish` returns, so this is the case that
/// holds the print at the verb for the recipe inside its package.
#[test]
fn an_assembly_whose_selection_leaves_a_purpose_unserved_names_the_bundle_that_serves_it() {
    let root = Root::scratch("assembly-unserved");
    let source = assembly_source(&root, Arm::UnservedPurpose);
    let out = root.path().join("release");

    let (code, stdout, stderr) = publish_assembly_from(root.path(), &source, &out);
    assert_eq!(code, Some(1), "{stderr}");
    assert!(stderr.contains("nothing was published"), "{stderr}");
    assert!(
        stderr.contains(
            "`purposes.stewardship`: purpose completeness: is declared and no concrete kind \
             serves it"
        ),
        "the refusal is the one it always was: {stderr}"
    );
    assert!(
        stderr.contains("No kind serves one purpose that the findings above name"),
        "the advice reaches the publisher: {stderr}"
    );
    assert!(
        stderr.contains("`steward` serves 1 of the 1: `stewardship`"),
        "and names the bundle that serves it: {stderr}"
    );
    assert!(
        stderr.contains("bundles: [alpha, beta, charter, steward]"),
        "and the line to write: {stderr}"
    );
    assert!(
        stderr.contains("`from.bundles:`") && !stderr.contains(".headwater/taxonomy.yml"),
        "in the recipe, never a consumer declaration: {stderr}"
    );
    assert!(
        !stdout.contains("No kind serves"),
        "the advice is on standard error alone: {stdout}"
    );
    assert!(!out.exists(), "the refused run left output at {out:?}");
}

/// The same recipe with the selection complete still publishes.
///
/// The negative half, and it matters more than the positive: `publish` is the
/// verb a stranger runs to hand an artifact to somebody else, and a false
/// refusal stops a publisher shipping. `assembly_source`'s sound arm ships a
/// taxonomy that shares no name with `headwater/standard`, so this says the new
/// check admits a library nothing like this repository's.
///
/// `the_shipped_starter_recipe_publishes_vendors_and_resolves` is the other
/// half, over the real maintained source and the recipe an adopter is invited to
/// copy.
#[test]
fn an_assembly_whose_selection_is_complete_still_publishes() {
    let root = Root::scratch("assembly-complete");
    let source = assembly_source(&root, Arm::Sound);
    let out = root.path().join("release");

    let (code, stdout, stderr) = publish_assembly_from(root.path(), &source, &out);
    assert_eq!(code, Some(0), "{stderr}");
    assert!(stdout.contains("published acme/starter 2.0.0"), "{stdout}");
}

/// `nothing was published` and the disk agree, and the second run is the proof.
///
/// Three assertions, and the second is the one no wording change satisfies. The
/// third is what an adopter met: before this, the second run said *the output
/// directory holds files already*, so the person had to delete a directory the
/// tool had told them it never wrote to.
#[test]
fn a_publish_that_says_nothing_was_published_wrote_nothing() {
    let root = Root::copied("says-nothing");
    let out = root.path().join("release");

    let (code, first) = root.publish(&out);
    assert_eq!(code, Some(1), "{first}");
    assert!(
        first.contains("headwater: nothing was published"),
        "{first}"
    );
    assert!(
        first.contains("package.yml"),
        "the refusal does not name the manifest that declares the path: {first}"
    );
    assert!(
        first.contains("../../docs/taxonomies"),
        "the refusal does not name the declared value: {first}"
    );
    assert!(
        !out.exists(),
        "the run that published nothing left {:?}",
        std::fs::read_dir(&out).map(|entries| entries
            .filter_map(Result::ok)
            .map(|entry| entry.file_name())
            .collect::<Vec<_>>())
    );

    let (code, again) = root.publish(&out);
    assert_eq!(code, Some(1), "{again}");
    assert_eq!(
        again, first,
        "the second run met a different refusal, so the first left something behind"
    );
}

/// A mode, set on a path.
#[cfg(unix)]
fn mode(at: &Path, bits: u32) {
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(at, std::fs::Permissions::from_mode(bits)).expect("the mode is set");
}

/// Whether a mode can stop this process. See the note of the same name in
/// `headwater-resolve/tests/publish.rs`, and `engine/README.md` on why the
/// container half of the toolchain runs with `--user`.
#[cfg(unix)]
fn modes_hold(root: &Root) -> bool {
    let at = root.path().join("mode-probe");
    std::fs::create_dir_all(&at).expect("the probe is made");
    std::fs::write(at.join("held"), "x").expect("the probe holds a file");
    mode(&at, 0o300);
    let held = std::fs::read_dir(&at).is_err();
    mode(&at, 0o700);
    std::fs::remove_dir_all(&at).expect("the probe goes");
    held
}

/// `nothing was published` over a directory that could not be read, with a whole
/// artifact written into it.
///
/// This is the same claim as the case above and the state that reached it is the
/// narrower one. The root here is this repository, so the publish would
/// otherwise succeed and the write phase has every file of a real artifact to
/// put somewhere. `--out` is a directory holding a person's file at mode `0300`:
/// no `r`, so the precondition could not see the file, and `w` and `x`, so every
/// write below it lands. Read as absence, that published the artifact beside
/// their file, failed reading the directory back, printed `nothing was
/// published`, and ran an undo whose one instruction is to remove `--out`.
///
/// A verb that says it wrote nothing and wrote 39 files is the defect the issue
/// is named for. This is that defect through a doorway the `--out` precondition
/// does not cover, so the assertion is the disk rather than the wording.
#[cfg(unix)]
#[test]
fn a_publish_into_a_directory_it_cannot_read_writes_nothing_into_it() {
    let holder = Root::scratch("unreadable-out");
    if !modes_hold(&holder) {
        eprintln!("skipped: this process is root, and root reads through mode 0300");
        return;
    }
    let out = holder.path().join("release");
    std::fs::create_dir_all(&out).expect("the caller's directory is made");
    std::fs::write(out.join("theirs.txt"), "the caller's own file").expect("their file is written");
    mode(&out, 0o300);

    let (code, message) = publish_real_source_into(&out);
    mode(&out, 0o700);

    let left: Vec<String> = std::fs::read_dir(&out)
        .expect("it reads once the mode is back")
        .filter_map(|entry| entry.ok())
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect();
    assert_eq!(
        left,
        vec!["theirs.txt".to_string()],
        "the run published into a directory it could not read: {message}"
    );
    assert_eq!(code, Some(1), "{message}");
    assert!(
        message.contains("the output directory cannot be read"),
        "the refusal does not say why the directory was refused: {message}"
    );
}

/// An empty `--out` that the caller made is emptied again, not removed.
///
/// The precondition takes an empty directory as well as an absent one, so the
/// undo has two states to return to and this is the second. A person who ran
/// `mkdir release` first gets their directory back, empty.
///
/// **The root here is the colliding one and it used to be the copied one.** With
/// the copied root this case failed in phase 1, so `--out` was never written to
/// and the assertion was that an untouched empty directory is empty: it held
/// with the undo deleted. The root below reaches the write phase, so what is
/// removed between the failure and these lines is a part of an artifact that was
/// really on disk.
#[test]
fn an_output_directory_the_caller_made_is_left_empty_rather_than_removed() {
    let root = Root::colliding("caller-made");
    let out = root.path().join("release");
    std::fs::create_dir_all(&out).expect("the caller makes it");

    let (code, message) = root.publish(&out);
    assert_eq!(code, Some(1), "{message}");
    assert!(
        message.contains("headwater: nothing was published"),
        "{message}"
    );
    assert!(out.is_dir(), "the caller's own directory was removed");
    assert_eq!(
        std::fs::read_dir(&out)
            .expect("it reads")
            .filter_map(Result::ok)
            .count(),
        0,
        "the directory the caller made is not empty again: {message}"
    );
}

/// A write that fails leaves neither `--out` nor the directories the run made to
/// reach it, and the line a person reads is true of the disk.
///
/// `--out` is three levels below a directory that is not there either. `put`
/// reaches it with `create_dir_all`, so before this the verb printed `nothing
/// was published` and left three directories it had made standing.
#[test]
fn a_failed_write_leaves_neither_the_output_directory_nor_the_path_to_it() {
    let root = Root::colliding("nested-out");
    let nested = root.path().join("nested");
    let out = nested.join("a/b/c");

    let (code, message) = root.publish(&out);
    assert_eq!(code, Some(1), "{message}");
    assert!(
        message.contains("headwater: nothing was published"),
        "{message}"
    );
    assert!(
        !out.exists(),
        "the output directory is still there: {message}"
    );
    assert!(
        !nested.exists(),
        "the run that published nothing left the directories it made: {message}"
    );
}

/// #336's `--from <dir>`, exercised as a person would type it: two flags that
/// name the same thing are refused together, and `--from` alone publishes a
/// directory `--package` would never find under `.headwater/packages/`.
///
/// The directory this hands `--from` is `taxonomy-source/headwater-standard/`
/// itself, in this repository's own tree rather than a copy of it, precisely
/// because the point of the flag is that it reads a manifest `find` would never
/// walk to (it does not sit under `.headwater/packages/` at all). A copy would test the
/// read and hide the one thing worth proving: this path bypasses the lookup by
/// name entirely.
#[test]
fn from_and_package_together_are_refused_and_from_alone_publishes_the_relocated_source() {
    let source = repository().join("taxonomy-source/headwater-standard");
    let out_root = Root::scratch("from-flag");
    let out = out_root.path().join("release");

    let both = Command::new(env!("CARGO_BIN_EXE_headwater"))
        .args(["taxonomy", "publish", "--package", "headwater/standard"])
        .arg("--from")
        .arg(&source)
        .arg("--out")
        .arg(&out)
        .arg("--root")
        .arg(repository())
        .output()
        .expect("the binary runs");
    assert_eq!(both.status.code(), Some(1));
    let both_err = String::from_utf8_lossy(&both.stderr);
    assert!(
        both_err.contains("--package") && both_err.contains("--from"),
        "the refusal does not name both flags: {both_err}"
    );
    assert!(!out.exists(), "the refused run wrote into --out anyway");

    let from_alone = Command::new(env!("CARGO_BIN_EXE_headwater"))
        .args(["taxonomy", "publish"])
        .arg("--from")
        .arg(&source)
        .arg("--out")
        .arg(&out)
        .arg("--root")
        .arg(repository())
        .output()
        .expect("the binary runs");
    let stdout = String::from_utf8_lossy(&from_alone.stdout).into_owned();
    assert_eq!(
        from_alone.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&from_alone.stderr)
    );
    assert!(
        stdout.contains("published headwater/standard"),
        "the run did not report a publish: {stdout}"
    );
    assert!(
        out.join("release.yml").is_file(),
        "publishing `--from` a directory outside `.headwater/packages/` wrote no release record"
    );
}

/// The vendored bundles this repository ships agree with a fresh publish of
/// its own maintained source, file for file and byte for byte.
///
/// #407: `taxonomy-source/headwater-standard/package.yml` declares `bundles:
/// ../../docs/taxonomies`, and `headwater taxonomy publish` copies that
/// directory into `bundles/` inside the artifact `taxonomy vendor` later
/// installs at `.headwater/packages/headwater-standard/bundles/`. Nothing re-takes that
/// snapshot or compares it against the source it was taken from, so six of
/// seventy-two files drifted before anyone noticed. Until #350 (2026-09-25)
/// this repository's corpus left out all of `docs/taxonomies/**`. Since then
/// the doctrines and the library README are corpus content and the fixtures
/// are not, and no rule compares a source with its vendored copy. Every rule
/// that reads the lock reads `bundle.yml`, never `doctrine.md` or a fixtures
/// `README.md`.
///
/// This is the comparison the issue's Done-when names, run against the real
/// publisher rather than a description of it: publish this repository's own
/// maintained source with [`publish_real_source_into`], the same call
/// [`from_and_package_together_are_refused_and_from_alone_publishes_the_relocated_source`]
/// makes, and diff the `bundles/` that publish just wrote against
/// `.headwater/packages/headwater-standard/bundles/`, the copy this repository ships. A
/// path present on one side and not the other, or a path whose bytes differ,
/// is exactly the drift #407 found by grepping for two deleted paths by
/// hand.
#[test]
fn the_vendored_bundles_agree_with_a_fresh_publish_of_the_maintained_source() {
    let root = Root::scratch("vendored-bundles");
    let out = root.path().join("release");

    let (code, message) = publish_real_source_into(&out);
    assert_eq!(
        code,
        Some(0),
        "the publish this comparison depends on failed: {message}"
    );

    let fresh = out.join("bundles");
    let vendored = repository().join(".headwater/packages/headwater-standard/bundles");

    let mut fresh_paths = relative_files(&fresh);
    let mut vendored_paths = relative_files(&vendored);
    fresh_paths.sort();
    vendored_paths.sort();

    let only_in_fresh: Vec<&String> = fresh_paths
        .iter()
        .filter(|p| !vendored_paths.contains(p))
        .collect();
    let only_in_vendored: Vec<&String> = vendored_paths
        .iter()
        .filter(|p| !fresh_paths.contains(p))
        .collect();
    let differing: Vec<&String> = fresh_paths
        .iter()
        .filter(|p| vendored_paths.contains(p))
        .filter(|p| {
            std::fs::read(fresh.join(p)).expect("the fresh file reads")
                != std::fs::read(vendored.join(p)).expect("the vendored file reads")
        })
        .collect();

    assert!(
        only_in_fresh.is_empty() && only_in_vendored.is_empty() && differing.is_empty(),
        ".headwater/packages/headwater-standard/bundles/ has drifted from docs/taxonomies/, the source \
         taxonomy-source/headwater-standard/package.yml declares.\n\
         only in a fresh publish, missing from the vendored copy: {only_in_fresh:?}\n\
         only in the vendored copy, missing from a fresh publish: {only_in_vendored:?}\n\
         present on both sides with different bytes: {differing:?}\n\
         Republish and revendor: `headwater taxonomy publish --from \
         taxonomy-source/headwater-standard --out <dir> && headwater taxonomy vendor <dir>`"
    );
}

/// `taxonomy publish --from <dir> --check` over a root the caller names, with
/// any further arguments after it.
fn publish_check(root: &Path, from: &Path, extra: &[&str]) -> (Option<i32>, String, String) {
    // Each run gets a private temporary directory of its own through
    // `TMPDIR`, which `std::env::temp_dir` reads, so this helper can say that
    // the run left nothing there on every path it took: a pass, a divergence
    // and a refusal alike. A directory shared with the other cases of this
    // binary could not say it, because they run at the same time.
    static RUN: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let tmp = std::env::temp_dir().join(format!(
        "headwater-cli-publish-{}-check-tmp-{}",
        std::process::id(),
        RUN.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    ));
    let _ = std::fs::remove_dir_all(&tmp);
    std::fs::create_dir_all(&tmp).expect("the private temporary directory is made");
    let output = Command::new(env!("CARGO_BIN_EXE_headwater"))
        .args(["taxonomy", "publish", "--check", "--from"])
        .arg(from)
        .args(extra)
        .arg("--root")
        .arg(root)
        .env("TMPDIR", &tmp)
        .output()
        .expect("the binary runs");
    let left = relative_files(&tmp);
    let _ = std::fs::remove_dir_all(&tmp);
    let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
    assert!(
        left.is_empty(),
        "`--check` left its scratch publish behind: {left:?}\nstderr: {stderr}"
    );
    (
        output.status.code(),
        String::from_utf8_lossy(&output.stdout).into_owned(),
        stderr,
    )
}

/// A scratch root that is both a publisher and a consumer of
/// `headwater/standard`, in the shape this repository is: the maintained
/// source under `taxonomy-source/`, the library its `bundles` scalar climbs
/// out to at `docs/taxonomies/`, and the vendored artifact under
/// `.headwater/packages/`.
fn publisher_and_consumer(label: &str) -> Root {
    let root = Root::scratch(label);
    for path in [
        "taxonomy-source/headwater-standard",
        ".headwater/packages/headwater-standard",
        "docs/taxonomies",
    ] {
        copy(&repository().join(path), &root.path().join(path));
    }
    std::fs::copy(
        repository().join(".headwater/taxonomy.yml"),
        root.path().join(".headwater/taxonomy.yml"),
    )
    .expect("the declaration copies");
    root
}

/// Every file under a root with its bytes, so a case can say the tree did not
/// move.
fn snapshot(root: &Path) -> Vec<(String, Vec<u8>)> {
    let mut files: Vec<(String, Vec<u8>)> = relative_files(root)
        .into_iter()
        .map(|path| {
            let bytes = std::fs::read(root.join(&path)).expect("the file reads");
            (path, bytes)
        })
        .collect();
    files.sort();
    files
}

/// #1139: a source `taxonomy.yml` changed without a republish leaves the
/// vendored copy stale, and before `--check` nothing said so. The bundles
/// comparison above covers `bundles/` alone, so an edit to `taxonomy.yml`,
/// `conformance.yml`, `package.yml` or `doctrine/` passed every gate.
///
/// The control comes first: a root whose vendored copy is a fresh publish of
/// its source passes, so a check that always fails does not pass this case.
/// Then one comment line in the source's `taxonomy.yml` fails the check, the
/// failure names the file, and the run leaves every file of the tree as it
/// was, because a check that writes is a publish.
#[test]
fn a_source_taxonomy_changed_without_a_republish_fails_publish_check_and_names_the_file() {
    let root = publisher_and_consumer("check-stale-taxonomy");
    let source = root.path().join("taxonomy-source/headwater-standard");

    let (code, stdout, stderr) = publish_check(root.path(), &source, &[]);
    assert_eq!(
        code,
        Some(0),
        "a vendored copy that is a fresh publish of its source must pass the check.\nstdout: {stdout}\nstderr: {stderr}"
    );

    let taxonomy = source.join("taxonomy.yml");
    let mut text = std::fs::read_to_string(&taxonomy).expect("the source taxonomy reads");
    text.push_str("# an edit nobody republished\n");
    std::fs::write(&taxonomy, text).expect("the source taxonomy is edited");
    let before = snapshot(root.path());

    let (code, stdout, stderr) = publish_check(root.path(), &source, &[]);
    assert_eq!(
        code,
        Some(1),
        "a source edited without a republish must fail the check.\nstdout: {stdout}\nstderr: {stderr}"
    );
    assert!(
        stderr.contains("taxonomy.yml"),
        "the failure must name the member that moved: {stderr}"
    );
    assert!(
        !stderr.contains("bundles/"),
        "only the edited member moved, so no bundle may be named: {stderr}"
    );
    // The edit kept the version, so the four steps alone would end in the
    // refusal of `vendor` (#2306).
    let said = stderr.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(
        said.contains("Where the source changed, give it a new version first"),
        "the steps lead to a refusal and the text does not say so: {stderr}"
    );
    assert_eq!(
        before,
        snapshot(root.path()),
        "`--check` changed a file in the tree it was checking"
    );
}

/// `--check` runs the publish that `taxonomy publish` runs, so it refuses a
/// source whose projection the generator refuses, and says so rather than
/// reporting a stale vendored copy (#1743).
///
/// The edit also moves `taxonomy.yml`, so a check without the gate fails too.
/// What tells the two apart is the reason: the gate names the declaration.
#[test]
fn publish_check_refuses_a_source_whose_projection_the_generator_refuses() {
    let root = publisher_and_consumer("check-projection");
    let source = root.path().join("taxonomy-source/headwater-standard");
    let taxonomy = source.join("taxonomy.yml");
    let text = std::fs::read_to_string(&taxonomy).expect("the source taxonomy reads");
    let from = "output: \"{shelf}/README.md\"}";
    assert!(text.contains(from), "the source still declares `{from}`");
    std::fs::write(
        &taxonomy,
        text.replacen(from, "output: \"{shelf}/README.txt\"}", 1),
    )
    .expect("the source taxonomy is edited");

    let (code, stdout, stderr) = publish_check(root.path(), &source, &[]);
    assert_eq!(code, Some(1), "{stdout}\n{stderr}");
    assert!(
        stderr.contains("projections.0.output") && stderr.contains("README.txt"),
        "the refusal names the declaration and the value: {stderr}"
    );
}

/// `--check` refuses what the publish refuses: two different files at one path,
/// and a `release.yml` that is no record (#2863).
#[test]
fn publish_check_refuses_a_source_that_would_lose_a_file() {
    let root = publisher_and_consumer("check-loses-a-file");
    let source = root.path().join("taxonomy-source/headwater-standard");
    let own = source.join("bundles/decision-record/bundle.yml");
    write(&own, "a different file\n");
    let (code, stdout, stderr) = publish_check(root.path(), &source, &[]);
    assert_eq!(code, Some(1), "{stdout}\n{stderr}");
    assert!(
        stderr.contains("to `bundles/decision-record/bundle.yml`"),
        "{stderr}"
    );
    std::fs::remove_file(&own).expect("the second file goes");

    write(&source.join("release.yml"), "notes: my release notes\n");
    let (code, stdout, stderr) = publish_check(root.path(), &source, &[]);
    assert_eq!(code, Some(1), "{stdout}\n{stderr}");
    assert!(
        stderr.contains("`taxonomy-source/headwater-standard/release.yml` is not a release record"),
        "{stderr}"
    );
}

/// `--check` compares against a directory it writes to itself, so an `--out`
/// is a request it cannot honor, and a `--package` source is by construction
/// the vendored copy it would be compared with.
#[test]
fn publish_check_refuses_out_package_and_a_missing_from() {
    let root = publisher_and_consumer("check-refusals");
    let source = root.path().join("taxonomy-source/headwater-standard");
    let out = root.path().join("release");

    let (code, _, stderr) = publish_check(
        root.path(),
        &source,
        &["--out", out.to_str().expect("utf-8")],
    );
    assert_eq!(code, Some(1), "`--check --out` must be refused: {stderr}");
    assert!(stderr.contains("--out"), "{stderr}");
    assert!(
        !out.exists(),
        "a refused `--check --out` wrote the artifact"
    );

    let output = Command::new(env!("CARGO_BIN_EXE_headwater"))
        .args([
            "taxonomy",
            "publish",
            "--check",
            "--package",
            "headwater/standard",
        ])
        .arg("--root")
        .arg(root.path())
        .output()
        .expect("the binary runs");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(
        output.status.code(),
        Some(1),
        "`--check --package` must be refused: {stderr}"
    );
    assert!(stderr.contains("`--package`"), "{stderr}");

    let output = Command::new(env!("CARGO_BIN_EXE_headwater"))
        .args(["taxonomy", "publish", "--check"])
        .arg("--root")
        .arg(root.path())
        .output()
        .expect("the binary runs");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(
        output.status.code(),
        Some(1),
        "`--check` without `--from` must be refused: {stderr}"
    );
    assert!(
        stderr.contains("Name the source with `--from <dir>`"),
        "{stderr}"
    );
}

/// A root with a source and no vendored copy of it has nothing to compare, and
/// the refusal names the package it looked for.
#[test]
fn publish_check_with_no_vendored_copy_is_refused_and_names_the_package() {
    let root = publisher_and_consumer("check-no-vendored");
    std::fs::remove_dir_all(root.path().join(".headwater/packages/headwater-standard"))
        .expect("the vendored copy is removed");
    let source = root.path().join("taxonomy-source/headwater-standard");

    let (code, stdout, stderr) = publish_check(root.path(), &source, &[]);
    assert_eq!(
        code,
        Some(1),
        "no vendored copy must fail the check.\nstdout: {stdout}\nstderr: {stderr}"
    );
    assert!(stderr.contains("headwater/standard"), "{stderr}");
}

/// Replace the one line of a file that starts with `prefix` (after its
/// indentation) with `line`, keeping the indentation.
fn replace_line(path: &Path, prefix: &str, line: &str) {
    let text = std::fs::read_to_string(path).expect("the file reads");
    let mut hit = false;
    let edited: Vec<String> = text
        .lines()
        .map(|each| {
            let body = each.trim_start();
            match !hit && body.starts_with(prefix) {
                true => {
                    hit = true;
                    format!("{}{line}", &each[..each.len() - body.len()])
                }
                false => each.to_string(),
            }
        })
        .collect();
    assert!(hit, "no line of {} starts with {prefix}", path.display());
    std::fs::write(path, edited.join("\n") + "\n").expect("the file is written");
}

/// A member the source gained since the last publish is one the vendored copy
/// lacks, and a member the source lost is one the vendored copy still carries.
/// Each is named on its own line, and the digest over the member list moves.
#[test]
fn a_member_the_source_adds_or_drops_is_named_on_its_own_line() {
    let root = publisher_and_consumer("check-added");
    let source = root.path().join("taxonomy-source/headwater-standard");
    std::fs::write(
        source.join("doctrine/extra.md"),
        "# Extra\n\nA page nobody published.\n",
    )
    .expect("the added member is written");
    let (code, stdout, stderr) = publish_check(root.path(), &source, &[]);
    assert_eq!(code, Some(1), "stdout: {stdout}\nstderr: {stderr}");
    assert!(
        stderr.contains(
            "doctrine/extra.md: a fresh publish writes it, and the vendored copy lacks it"
        ),
        "{stderr}"
    );
    assert!(stderr.contains("the vendored digest is"), "{stderr}");

    let root = publisher_and_consumer("check-dropped");
    let source = root.path().join("taxonomy-source/headwater-standard");
    std::fs::remove_file(
        root.path()
            .join("docs/taxonomies/diataxis-site/templates/tutorial.md"),
    )
    .expect("the dropped member is removed");
    let (code, stdout, stderr) = publish_check(root.path(), &source, &[]);
    assert_eq!(code, Some(1), "stdout: {stdout}\nstderr: {stderr}");
    assert!(
        stderr.contains(
            "bundles/diataxis-site/templates/tutorial.md: the vendored copy carries it, and a fresh publish does not write it"
        ),
        "{stderr}"
    );
    assert!(stderr.contains("the vendored digest is"), "{stderr}");
}

/// The vendored record is compared by what it states and not by its bytes. A
/// field it states that a fresh publish does not state fails the check with
/// every member agreeing, and a comment header an engine release rewords
/// passes it.
#[test]
fn the_vendored_record_is_compared_by_what_it_states_and_not_by_its_bytes() {
    let root = publisher_and_consumer("check-record-field");
    let source = root.path().join("taxonomy-source/headwater-standard");
    let record = root
        .path()
        .join(".headwater/packages/headwater-standard/release.yml");
    replace_line(&record, "version:", "version: 0.0.1");
    let (code, stdout, stderr) = publish_check(root.path(), &source, &[]);
    assert_eq!(
        code,
        Some(1),
        "a vendored record that states another version must fail.\nstdout: {stdout}\nstderr: {stderr}"
    );
    assert!(stderr.contains("release.yml:"), "{stderr}");

    let root = publisher_and_consumer("check-record-header");
    let source = root.path().join("taxonomy-source/headwater-standard");
    let record = root
        .path()
        .join(".headwater/packages/headwater-standard/release.yml");
    let text = std::fs::read_to_string(&record).expect("the record reads");
    std::fs::write(
        &record,
        format!("# a header an engine release reworded\n{text}"),
    )
    .expect("the header is edited");
    let (code, stdout, stderr) = publish_check(root.path(), &source, &[]);
    assert_eq!(
        code,
        Some(0),
        "a reworded comment header alone must pass.\nstdout: {stdout}\nstderr: {stderr}"
    );
}

/// A vendored file edited by hand fails the check too, and the message says
/// what is known rather than that the source changed.
#[test]
fn a_hand_edited_vendored_copy_fails_and_the_message_does_not_blame_the_source() {
    let root = publisher_and_consumer("check-hand-edited");
    let source = root.path().join("taxonomy-source/headwater-standard");
    let vendored = root
        .path()
        .join(".headwater/packages/headwater-standard/taxonomy.yml");
    let mut text = std::fs::read_to_string(&vendored).expect("the vendored taxonomy reads");
    text.push_str("# a hand edit\n");
    std::fs::write(&vendored, text).expect("the vendored taxonomy is edited");
    let (code, stdout, stderr) = publish_check(root.path(), &source, &[]);
    assert_eq!(code, Some(1), "stdout: {stdout}\nstderr: {stderr}");
    assert!(
        stderr.contains("taxonomy.yml: the vendored bytes are"),
        "{stderr}"
    );
    assert!(
        stderr.contains("or somebody edited the vendored copy"),
        "the message must not say the source changed when it may not have: {stderr}"
    );
}

/// `--from` naming the vendored copy has no source to compare, and a directory
/// that declares the name with no release record is not a vendored copy.
#[test]
fn publish_check_refuses_the_vendored_copy_as_its_source_and_a_copy_with_no_record() {
    let root = publisher_and_consumer("check-from-vendored");
    let vendored = root.path().join(".headwater/packages/headwater-standard");
    let (code, stdout, stderr) = publish_check(root.path(), &vendored, &[]);
    assert_eq!(code, Some(1), "stdout: {stdout}\nstderr: {stderr}");
    assert!(stderr.contains("names the vendored copy"), "{stderr}");

    let root = publisher_and_consumer("check-no-record");
    let source = root.path().join("taxonomy-source/headwater-standard");
    std::fs::remove_file(
        root.path()
            .join(".headwater/packages/headwater-standard/release.yml"),
    )
    .expect("the record is removed");
    let (code, stdout, stderr) = publish_check(root.path(), &source, &[]);
    assert_eq!(code, Some(1), "stdout: {stdout}\nstderr: {stderr}");
    assert!(
        stderr.contains("carries no readable release record"),
        "{stderr}"
    );
}

/// What CI runs: this repository's own source against its own vendored copy.
#[test]
fn this_repository_passes_publish_check_on_its_own_source() {
    let (code, stdout, stderr) = publish_check(
        &repository(),
        &repository().join("taxonomy-source/headwater-standard"),
        &[],
    );
    assert_eq!(
        code,
        Some(0),
        "the vendored copy of headwater/standard is not a fresh publish of \
         taxonomy-source/headwater-standard.\nstdout: {stdout}\nstderr: {stderr}"
    );
}

/// #518: an artifact carries no bundle reference corpus, and the publisher
/// keeps every one of its own.
///
/// [Distribution and federation](../../../../docs/spec/distribution-and-federation.md)'s Publishing section rules that publication takes the package
/// directory whole, and it names one exception: a `fixtures/` directory at the
/// root of a bundle. Those corpora are how a publisher measures its own
/// taxonomy against prose it controls. No consumer verb opens one, and before
/// this exception they were 71 of the 102 members of this repository's own
/// release record.
///
/// This runs the real publisher over the maintained source rather than a
/// description of it, and it holds the publisher's side as well, because the
/// exception is about what the artifact carries and it must delete nothing.
#[test]
fn a_fresh_publish_carries_no_bundle_fixtures_and_the_publisher_keeps_its_own() {
    let root = Root::scratch("bundle-fixtures");
    let out = root.path().join("release");

    let (code, message) = publish_real_source_into(&out);
    assert_eq!(
        code,
        Some(0),
        "the publish this case depends on failed: {message}"
    );

    let mut carried: Vec<String> = relative_files(&out.join("bundles"))
        .into_iter()
        .filter(|path| path.split('/').nth(1) == Some("fixtures"))
        .collect();
    carried.sort();
    assert!(
        carried.is_empty(),
        "the artifact carries {} bundle fixture files that no consumer verb opens: {carried:#?}",
        carried.len()
    );

    assert!(
        repository()
            .join("docs/taxonomies/standards-spec/fixtures/README.md")
            .is_file(),
        "the exception is about the artifact. The publisher's own reference corpora stay where \
         they are"
    );
}

/// #518: no file the artifact carries links at a path inside the bundle tree
/// that the artifact does not carry.
///
/// A publish decides the shape of `bundles/`, and this case is the reason that
/// decision is not free. Dropping each bundle's own corpus left fifteen links
/// across seven carried files pointing at `fixtures/README.md`,
/// `fixtures/n8n/README.md` and `../<bundle>/fixtures/README.md`. Every one of
/// them resolved in the publisher's tree and in the artifact before, and none
/// resolved in the artifact after. **Nothing else in this repository can see
/// that.** The referential integrity a publish runs reads `contents` key
/// scalars and never a carried file's body, `release::verify` compares the
/// record against the bytes and reads no body either. The artifact is outside
/// the corpus, and so is every `fixtures/` directory under `docs/taxonomies/`.
/// `link.fragment.unresolved` has read the source doctrines since #350
/// (2026-09-25), and each of these links resolves there.
///
/// **The population is enumerated and never listed.** Every `.md` file in the
/// artifact, every inline link in it, and every target that lands inside
/// `bundles/` after the `..` segments are resolved. A link that climbs out of
/// the artifact is passed over here, because this case asks only about the
/// bundle tree a publish reshapes. It is no longer passed over anywhere:
/// #633 ruled that a doctrine reference to a document the artifact does not
/// carry is written as an absolute URL, and
/// `every_relative_link_a_carried_file_writes_resolves_inside_the_artifact`
/// below judges both classes — the target inside `bundles/` that is missing,
/// and the target that climbs clear of the artifact root.
///
/// A code span and a fenced block are read past, because this repository
/// prints a link as an example inside both, and a check that reddens on correct
/// Markdown is a check the first person it annoys turns off.
#[test]
fn no_file_the_artifact_carries_links_into_a_bundle_tree_it_does_not_carry() {
    let root = Root::scratch("bundle-links");
    let out = root.path().join("release");

    let (code, message) = publish_real_source_into(&out);
    assert_eq!(
        code,
        Some(0),
        "the publish this case depends on failed: {message}"
    );

    let mut read = 0usize;
    let mut dangling: Vec<String> = Vec::new();
    for member in relative_files(&out) {
        if !member.ends_with(".md") {
            continue;
        }
        let text = std::fs::read_to_string(out.join(&member)).expect("a member reads");
        let directory = Path::new(&member)
            .parent()
            .unwrap_or(Path::new(""))
            .to_owned();
        for target in markdown_links(&text) {
            let body = target.split('#').next().unwrap_or_default();
            if body.is_empty() || body.contains("://") {
                continue;
            }
            let Some(at) = inside_the_artifact(&directory, body) else {
                continue;
            };
            if !at.starts_with("bundles") {
                continue;
            }
            read += 1;
            if !out.join(&at).exists() {
                dangling.push(format!("{member} -> {target}"));
            }
        }
    }

    // A scanner that reads nothing passes everything, and this one reads the
    // real library rather than a fixture, so it says how much it saw.
    assert!(
        read > 0,
        "the scanner found no link into the bundle tree at all, so it held nothing"
    );
    assert!(
        dangling.is_empty(),
        "{} of the {read} links into the bundle tree do not resolve inside the artifact. Every \
         one of them resolves in `docs/taxonomies/`, so the publish carried the prose and left \
         the target behind:\n{dangling:#?}",
        dangling.len()
    );
}

/// #633: every relative link a carried `.md` file writes resolves to a file the
/// artifact carries, so a consumer who vendors this package receives no dead
/// relative link at all.
///
/// This is the bound the ruling on #633 needs, and it is wider than the two
/// cases around it. The ruling says a doctrine reference to a document the
/// artifact does not carry is written as an absolute URL. An absolute URL is
/// read past here, so the only relative link that reaches the assertions is one
/// the artifact is expected to resolve.
///
/// **Two classes, and each returns by a different route.** A target that lands
/// inside `bundles/` and is missing is the class the sibling case above already
/// holds. A target that climbs clear of the artifact root is the class nothing
/// read before this case: `../../spec/07-…` written from
/// `bundles/<name>/doctrine.md` normalizes past the artifact root, so the #619
/// publish rule never sees it (the target is not inside the artifact),
/// `link.fragment.unresolved` never opens the file (the artifact is outside
/// the corpus, and in the source doctrine, which the rule has read since #350,
/// the same link resolves), and `inside_the_artifact` returns `None` for it,
/// which every other walker in this file reads as "skip". It measures 0 today
/// and it is asserted as a bound rather than recorded as a count, because the
/// way the defect this issue repairs comes back is one doctrine author writing
/// one `../../` link that nothing else in this repository can see.
///
/// A `bundle.yml` is out of scope here on purpose. Three of the fifty-two pairs
/// #633 repaired were written in a YAML comment, and
/// `the_real_package_records_exactly_the_references_it_carries` below walks
/// every member rather than the `.md` ones, so the record holds those.
#[test]
fn every_relative_link_a_carried_file_writes_resolves_inside_the_artifact() {
    let root = Root::scratch("relative-links");
    let out = root.path().join("release");

    let (code, message) = publish_real_source_into(&out);
    assert_eq!(
        code,
        Some(0),
        "the publish this case depends on failed: {message}"
    );

    let mut read = 0usize;
    let mut dangling: Vec<String> = Vec::new();
    let mut escaping: Vec<String> = Vec::new();
    for member in relative_files(&out) {
        if !member.ends_with(".md") {
            continue;
        }
        let text = std::fs::read_to_string(out.join(&member)).expect("a member reads");
        let directory = Path::new(&member)
            .parent()
            .unwrap_or(Path::new(""))
            .to_owned();
        for target in markdown_links(&text) {
            let body = target.split('#').next().unwrap_or_default();
            if body.is_empty() || body.contains("://") || body.starts_with("mailto:") {
                continue;
            }
            read += 1;
            let Some(at) = inside_the_artifact(&directory, body) else {
                escaping.push(format!("{member} -> {target}"));
                continue;
            };
            if !out.join(&at).exists() {
                dangling.push(format!("{member} -> {target}"));
            }
        }
    }

    // A scanner that reads nothing passes everything, and this one reads the
    // real library rather than a fixture, so it says how much it saw.
    assert!(
        read > 0,
        "the scanner found no relative link in any carried file, so it held nothing"
    );
    assert!(
        escaping.is_empty(),
        "{} of the {read} relative links a carried file writes climb clear of the artifact root. \
         #633 ruled that a reference to a document the artifact does not carry is written as an \
         absolute URL, and nothing else in this repository reads these:\n{escaping:#?}",
        escaping.len()
    );
    assert!(
        dangling.is_empty(),
        "{} of the {read} relative links a carried file writes name a path the artifact does not \
         carry:\n{dangling:#?}",
        dangling.len()
    );
}

/// #619: the real package publishes, and the population its manifest records is
/// exactly the population the artifact carries.
///
/// Two clauses of the issue meet in one case. The first is that `headwater
/// taxonomy publish` still exits 0 on this repository's own package, proved on
/// the maintained source rather than on a fixture, because the bar as filed
/// refused it: 122 references over 51 pairs, none of them resolvable in any
/// artifact this project has published. The second is that the record which
/// admits them is held to the artifact in both directions.
///
/// **Both directions, and each one catches a different mistake.** A recorded
/// pair the artifact does not dangle is a line somebody repaired and forgot to
/// delete, and a record that outlives its population is a record that quietly
/// admits a reference nobody looked at. A dangling pair the record does not hold
/// cannot reach here at all — publish refuses it — so that half of the equality
/// is a statement that the engine and this walker agree about what dangles,
/// which is the reason this walker is written here rather than called out of the
/// crate under test.
///
/// The walker reads every member and not only the `.md` ones, because two
/// `bundle.yml` files in this library write a link inside a comment.
#[test]
fn the_real_package_records_exactly_the_references_it_carries() {
    let root = Root::scratch("recorded-references");
    let out = root.path().join("release");

    let (code, message) = publish_real_source_into(&out);
    assert_eq!(
        code,
        Some(0),
        "the maintained source no longer publishes, which is the clause this case holds: {message}"
    );

    let members: Vec<String> = relative_files(&out);
    let mut dangling: Vec<(String, String)> = Vec::new();
    let mut read = 0usize;
    for member in &members {
        let Ok(text) = std::fs::read_to_string(out.join(member)) else {
            continue;
        };
        let directory = Path::new(member)
            .parent()
            .unwrap_or(Path::new(""))
            .to_owned();
        for written in markdown_links(&text) {
            let target = written.split('#').next().unwrap_or_default();
            if target.is_empty() || target.contains("://") || target.starts_with("mailto:") {
                continue;
            }
            let Some(at) = inside_the_artifact(&directory, target) else {
                continue;
            };
            read += 1;
            if !out.join(&at).exists() {
                dangling.push((member.clone(), at.display().to_string()));
            }
        }
    }
    dangling.sort();
    dangling.dedup();

    assert!(
        read > 0,
        "the walker resolved no reference at all, so it held nothing"
    );

    let recorded = recorded_references(&out.join("package.yml"));
    assert_eq!(
        recorded,
        dangling,
        "the manifest records {} pairs and the artifact carries {} of {read} resolved references \
         that resolve nowhere. A pair on the left and not on the right is a repair nobody deleted \
         the record of; a pair on the right and not on the left could not have published at all",
        recorded.len(),
        dangling.len()
    );

    // The publish said so on standard error, and the count it printed is the
    // one this walker derived. `dropped` is the other line that reaches here
    // and it names a `contents` key, so a substring of the count alone would
    // pass on the wrong line.
    //
    // #633 emptied the record, and an empty record prints no line at all rather
    // than a line reporting zero. So the assertion is on the account either way:
    // a population is reported when there is one, and nothing is said when there
    // is none. Reading only the first half here would let the account disappear
    // from a run that still ships a population.
    let account = "references that resolve nowhere inside it";
    if recorded.is_empty() {
        assert!(
            !message.contains(account),
            "the manifest records nothing and the publish still reported a population: {message}"
        );
    } else {
        assert!(
            message.contains(&format!(
                "the artifact records {} {account}",
                recorded.len()
            )),
            "the publish did not report the population it shipped: {message}"
        );
    }
}

/// The `(member, target)` pairs a manifest records under
/// `unresolved_references`, sorted.
///
/// Read by hand rather than through the engine's loader, so what this case
/// compares is the file as written and not the engine's reading of it. The block
/// is a mapping of sequences at a fixed indentation, which is the whole shape
/// the key takes.
fn recorded_references(manifest: &Path) -> Vec<(String, String)> {
    let text = std::fs::read_to_string(manifest).expect("the published manifest reads");
    let mut pairs = Vec::new();
    let mut member: Option<String> = None;
    let mut inside = false;
    for line in text.lines() {
        if line.starts_with("unresolved_references:") {
            inside = true;
            continue;
        }
        if !inside {
            continue;
        }
        if line.starts_with('#') || line.trim().is_empty() {
            continue;
        }
        match line.strip_prefix("    - ") {
            Some(target) => match &member {
                Some(at) => pairs.push((at.clone(), target.trim().to_string())),
                None => panic!("a recorded target with no member above it: {line}"),
            },
            None => match line.strip_prefix("  ").map(str::trim_end) {
                Some(key) if key.ends_with(':') && !key.starts_with(' ') => {
                    member = Some(key.trim_end_matches(':').to_string());
                }
                // Anything at the left margin ends the block.
                _ => break,
            },
        }
    }
    pairs.sort();
    pairs
}

/// #619: a flattened package inherits no record of another artifact's
/// references.
///
/// `flatten::manifest` copies every source key it does not replace, and
/// `unresolved_references` rode through on the first cut. The starter recipe
/// then shipped four members and a record of 51 pairs naming members like
/// `bundles/README.md` that its artifact does not hold, and the publish printed
/// the count of them. **That is a standing admission**: a recipe inherits
/// permission to dangle a reference it does not contain, and the first
/// assembly that writes a real one at a recorded path is admitted by it.
///
/// A flattened package takes a new member layout — `doctrine` lands at
/// `doctrine/<recipe>/` and the bundle tree is absorbed — so not one recorded
/// member of the source is carried, and the key is dropped rather than
/// filtered. What the recipe's own publish finds is what its own record would
/// hold, and today that is nothing at all.
#[test]
fn the_shipped_starter_recipe_inherits_no_record_of_another_artifacts_references() {
    let root = Root::scratch("starter-record");
    let source = repository().join("taxonomy-source/headwater-standard");
    let artifact = root.path().join("release");

    let (code, _stdout, stderr) = publish_assembly_from(&repository(), &source, &artifact);
    assert_eq!(code, Some(0), "{stderr}");

    let carried = std::fs::read_to_string(artifact.join("package.yml"))
        .expect("the flattened manifest reads");
    assert!(
        !carried.contains(headwater_resolve::package::RECORDED_REFERENCES),
        "the flattened manifest inherited a record written for another artifact:\n{carried}"
    );
    assert!(
        recorded_references(&artifact.join("package.yml")).is_empty(),
        "the flattened artifact records a pair it cannot be about"
    );
    assert!(
        !stderr.contains("resolve nowhere inside it"),
        "the publish reported a population this artifact does not carry: {stderr}"
    );

    // The assertions above are all satisfied by a source that records nothing,
    // and after #633 the maintained source is one. So the control is a copy of
    // that source with a record planted back into it: the plain publish of the
    // copy carries the pair, and the flattened publish of the same copy carries
    // none. That is the difference this case is about, and the maintained source
    // can no longer show it.
    let planted = root.path().join("planted");
    let source = planted.join("source/headwater-standard");
    copy_tree(
        &repository().join("taxonomy-source/headwater-standard"),
        &source,
    );
    // `contents.bundles` names `../../docs/taxonomies` from the source
    // directory, so the copy has to sit two levels under a tree that carries
    // one.
    let bundles = planted.join("docs/taxonomies");
    copy_tree(&repository().join("docs/taxonomies"), &bundles);

    let readme = bundles.join("README.md");
    let mut body = std::fs::read_to_string(&readme).expect("the copied README reads");
    body.push_str("\n[a planted reference](../../spec/distribution-and-federation.md)\n");
    std::fs::write(&readme, body).expect("the copied README writes");
    let manifest = source.join("package.yml");
    let mut declared = std::fs::read_to_string(&manifest).expect("the copied manifest reads");
    declared.push_str(&format!(
        "\n{}:\n  bundles/README.md:\n    - spec/distribution-and-federation.md\n",
        headwater_resolve::package::RECORDED_REFERENCES
    ));
    std::fs::write(&manifest, declared).expect("the copied manifest writes");

    let plain = root.path().join("plain");
    // The root is the copy and not the repository: a publish refuses a
    // `contents.bundles` that resolves outside the tree it is reading.
    let (code, _stdout, stderr) = publish_plain_from(&planted, &source, &plain);
    assert_eq!(
        code,
        Some(0),
        "the planted source no longer publishes: {stderr}"
    );
    assert_eq!(
        recorded_references(&plain.join("package.yml")),
        vec![(
            "bundles/README.md".to_string(),
            "spec/distribution-and-federation.md".to_string()
        )],
        "the plant did not reach the plain artifact, so the control holds nothing"
    );

    let flattened = root.path().join("planted-recipe");
    let (code, _stdout, stderr) = publish_assembly_from(&planted, &source, &flattened);
    assert_eq!(code, Some(0), "{stderr}");
    let carried = std::fs::read_to_string(flattened.join("package.yml"))
        .expect("the flattened manifest reads");
    assert!(
        !carried.contains(headwater_resolve::package::RECORDED_REFERENCES),
        "a recipe flattened from a source that records a pair inherited the record:\n{carried}"
    );
}

/// Every file under `from`, copied to `to`, directories made as they are met.
fn copy_tree(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).expect("the destination directory is made");
    for entry in std::fs::read_dir(from).expect("the source directory reads") {
        let entry = entry.expect("an entry reads");
        let target = to.join(entry.file_name());
        if entry.file_type().expect("a file type reads").is_dir() {
            copy_tree(&entry.path(), &target);
        } else {
            std::fs::copy(entry.path(), &target).expect("a file copies");
        }
    }
}

/// The destination of every inline Markdown link on a line that is not inside a
/// fenced block, with a code span removed first and a CommonMark link title
/// dropped.
fn markdown_links(text: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut fenced = false;
    for line in text.lines() {
        let opener = line.trim_start();
        if opener.starts_with("```") || opener.starts_with("~~~") {
            fenced = !fenced;
            continue;
        }
        if fenced {
            continue;
        }
        let mut outside = String::new();
        let mut spanned = false;
        for character in line.chars() {
            match character {
                '`' => spanned = !spanned,
                _ if !spanned => outside.push(character),
                _ => {}
            }
        }
        let characters: Vec<char> = outside.chars().collect();
        let mut at = 0;
        while at < characters.len() {
            if characters[at] != '[' {
                at += 1;
                continue;
            }
            let Some(close) = (at..characters.len()).find(|index| characters[*index] == ']') else {
                break;
            };
            if characters.get(close + 1) != Some(&'(') {
                at = close + 1;
                continue;
            }
            let Some(end) = (close + 2..characters.len()).find(|index| characters[*index] == ')')
            else {
                break;
            };
            let destination: String = characters[close + 2..end].iter().collect();
            let destination = destination
                .split_whitespace()
                .next()
                .unwrap_or_default()
                .trim_start_matches('<')
                .trim_end_matches('>');
            if !destination.is_empty() {
                found.push(destination.to_string());
            }
            at = end + 1;
        }
    }
    found
}

/// Where a relative link written in `directory` lands inside the artifact, or
/// `None` where it climbs out of it.
///
/// The resolution is lexical, because the artifact carries no symlink a publish
/// left dereferenced and the question is where the text points.
fn inside_the_artifact(directory: &Path, target: &str) -> Option<PathBuf> {
    let mut at = PathBuf::new();
    for part in directory.join(target).components() {
        match part {
            std::path::Component::ParentDir => {
                if !at.pop() {
                    return None;
                }
            }
            std::path::Component::CurDir => {}
            std::path::Component::Normal(name) => at.push(name),
            _ => return None,
        }
    }
    Some(at)
}

/// Every regular file under `root`, as a path relative to it, in no
/// particular order.
/// #353: the digest a publisher hands on is readable without a text search.
///
/// The prose run prints it inside a paragraph. `--json` writes one document
/// whose `digest` member is the same number, and the number both are held to is
/// the one in the record on disk, so this holds the document to the artifact
/// and not only to the other rendering. The member list is held to the record
/// the same way, and `version` names the document's own shape rather than the
/// engine, which is what `json.rs` asks of every document this binary writes.
#[test]
fn a_json_publish_carries_the_digest_a_consumer_pins() {
    let base = Path::new(env!("CARGO_TARGET_TMPDIR")).join("publish-json");
    let _ = std::fs::remove_dir_all(&base);
    let prose_out = base.join("prose");
    let json_out = base.join("json");

    let (code, prose, stderr) = publish_real_source(&prose_out, false);
    assert_eq!(code, Some(0), "{stderr}");
    let (code, document, stderr) = publish_real_source(&json_out, true);
    assert_eq!(code, Some(0), "{stderr}");
    // #619 put one account on this stream that a successful run makes, and
    // `dropped` above it has had the same shape since #580: both are things the
    // publisher asked for that the artifact represents differently, and both are
    // printed in either output mode so a `--json` caller is not the one reader
    // who never hears them. So the guard subtracts the account it expects rather
    // than being dropped — anything else here on a run that succeeded is still a
    // defect, and standard output is still one document.
    let unaccounted: Vec<&str> = stderr
        .lines()
        .filter(|line| !line.contains("references that resolve nowhere inside it"))
        .filter(|line| !line.contains(headwater_resolve::package::RECORDED_REFERENCES))
        .filter(|line| !line.trim().is_empty())
        .collect();
    assert!(
        unaccounted.is_empty(),
        "a JSON run that succeeded accounts for nothing on standard error beyond the population \
         the artifact records: {unaccounted:#?}"
    );

    let record = std::fs::read_to_string(json_out.join("release.yml")).expect("the record reads");
    let record = headwater_resolve::release::read(&record).expect("the record parses");

    let value = headwater_yaml::load(&document)
        .unwrap_or_else(|errors| panic!("the document does not parse: {errors:?}\n{document}"))
        .value;
    let map = value.as_map().expect("the document is an object");
    let text = |key: &str| -> Option<String> {
        map.get(key)
            .and_then(|spanned| spanned.value.as_scalar())
            .map(headwater_yaml::core_schema::as_str)
            .map(str::to_string)
    };

    assert_eq!(
        text("version").as_deref(),
        Some(headwater_resolve::release::DOCUMENT),
        "the document names its own shape"
    );
    assert_eq!(text("digest").as_deref(), Some(record.digest.as_str()));
    assert_eq!(text("out").as_deref(), json_out.to_str());

    let package = map
        .get("package")
        .and_then(|spanned| spanned.value.as_map())
        .expect("a `package` member");
    let identity = |key: &str| -> Option<String> {
        package
            .get(key)
            .and_then(|spanned| spanned.value.as_scalar())
            .map(headwater_yaml::core_schema::as_str)
            .map(str::to_string)
    };
    assert_eq!(identity("name").as_deref(), Some(record.package.as_str()));
    assert_eq!(
        identity("version").as_deref(),
        Some(record.version.as_str())
    );
    assert_eq!(identity("requires_engine"), record.requires_engine);

    let members = map
        .get("members")
        .and_then(|spanned| spanned.value.as_seq())
        .expect("a `members` member");
    assert_eq!(members.len(), record.members.len());
    for (written, recorded) in members.iter().zip(&record.members) {
        let member = written.value.as_map().expect("a member is an object");
        let field = |key: &str| -> Option<&str> {
            member
                .get(key)
                .and_then(|spanned| spanned.value.as_scalar())
                .map(headwater_yaml::core_schema::as_str)
        };
        assert_eq!(field("path"), Some(recorded.path.as_str()));
        assert_eq!(field("digest"), Some(recorded.digest.as_str()));
    }

    // The prose run and the JSON run published one artifact twice, and the
    // paragraph a person reads carries the number the document carries.
    assert!(prose.contains(&record.digest), "{prose}");
}

fn relative_files(root: &Path) -> Vec<String> {
    fn walk(base: &Path, dir: &Path, into: &mut Vec<String>) {
        for entry in std::fs::read_dir(dir).expect("the directory reads") {
            let entry = entry.expect("the entry reads").path();
            if entry.is_dir() {
                walk(base, &entry, into);
            } else {
                into.push(
                    entry
                        .strip_prefix(base)
                        .expect("every entry is under base")
                        .to_string_lossy()
                        .into_owned(),
                );
            }
        }
    }
    let mut into = Vec::new();
    walk(root, root, &mut into);
    into
}

// ---------------------------------------------------------------------------
// `--clear-killed`. #485.
// ---------------------------------------------------------------------------

/// `taxonomy publish --clear-killed`, as a person types it, over a root the
/// caller names.
fn publish_clearing_killed(root: &Path, out: &Path) -> (Option<i32>, String) {
    let output = Command::new(env!("CARGO_BIN_EXE_headwater"))
        .args(["taxonomy", "publish", "--package", "headwater/standard"])
        .arg("--clear-killed")
        .arg("--out")
        .arg(out)
        .arg("--root")
        .arg(root)
        .output()
        .expect("the binary runs");
    (
        output.status.code(),
        String::from_utf8_lossy(&output.stderr).into_owned(),
    )
}

/// **The decisive case.** The flag over a non-empty `--out` with no staging
/// directory beside it exits 1 with the refusal a run without the flag gives,
/// and the file that was there is still there byte for byte.
///
/// The exit status is asserted as 1 and not merely as non-zero, because clap
/// exits 2 on an argument it does not know: a case that took non-zero for a
/// refusal would pass against a binary that never grew the flag at all. That is
/// the shape this whole file exists for.
#[test]
fn the_flag_over_an_unrelated_directory_refuses_and_every_file_survives() {
    let root = Root::copied("clear-killed-unrelated");
    let out = root.path().join("artifact");
    std::fs::create_dir_all(&out).expect("the caller's directory is made");
    std::fs::write(out.join("theirs.txt"), "the caller's own file").expect("their file is written");

    let (status, message) = publish_clearing_killed(root.path(), &out);
    assert_eq!(status, Some(1), "the flag did not refuse: {message}");
    assert!(
        message.contains("nothing was published"),
        "the refusal is not the publish's own: {message}"
    );
    assert_eq!(
        std::fs::read_to_string(out.join("theirs.txt")).expect("their file reads"),
        "the caller's own file"
    );
    assert_eq!(
        relative_files(&out),
        vec!["theirs.txt".to_string()],
        "the flag wrote or removed something under the caller's directory"
    );
}

/// The flag over the residue of a killed direct write clears both paths and
/// publishes the real artifact in the same run, exit 0.
///
/// It publishes this repository's own maintained source with `--from`, which is
/// the one invocation in this file that reaches exit 0, so the case measures
/// the whole run rather than a clear followed by a refusal for another reason.
#[test]
fn the_flag_over_a_killed_runs_residue_clears_it_and_publishes() {
    let root = Root::scratch("clear-killed-residue");
    let out = root.path().join("artifact");
    let mut name = out.file_name().expect("it has a name").to_os_string();
    name.push("~staging");
    let staging = out.with_file_name(name);
    std::fs::create_dir_all(&staging).expect("the staging directory is made");
    std::fs::write(
        staging.join(".headwater-publish-staging"),
        "an earlier run claimed this directory\n",
    )
    .expect("the marker is written");
    std::fs::write(
        staging.join(".headwater-publish-direct"),
        format!("an earlier run\nThe output path is: {}\n", out.display()),
    )
    .expect("the note is written");
    std::fs::create_dir_all(&out).expect("the output directory is made");
    std::fs::write(out.join("taxonomy.yml"), "half of an artifact\n")
        .expect("the residue is written");

    let output = Command::new(env!("CARGO_BIN_EXE_headwater"))
        .arg("taxonomy")
        .arg("publish")
        .arg("--clear-killed")
        .arg("--from")
        .arg(repository().join("taxonomy-source/headwater-standard"))
        .arg("--out")
        .arg(&out)
        .arg("--root")
        .arg(repository())
        .output()
        .expect("the binary runs");
    let message = String::from_utf8_lossy(&output.stderr).into_owned();
    assert_eq!(
        output.status.code(),
        Some(0),
        "the clear and the publish did not land in one run: {message}"
    );
    assert!(
        !staging.exists(),
        "the killed run's staging directory outlived the clear: {message}"
    );
    assert!(
        headwater_resolve::release::at(&out).is_ok(),
        "the publish after the clear left no record: {message}"
    );
    assert!(
        message.contains("~staging"),
        "the run does not say what it removed: {message}"
    );
}

/// One step of the maintenance loop the shipped manifest instructs.
#[derive(Debug, PartialEq, Eq)]
enum Step {
    /// A `headwater …` command line, `<scratch-dir>` still unsubstituted.
    Run(Vec<String>),
    /// The hand edit that no verb performs: write the digest `publish` printed
    /// into `.headwater/taxonomy.yml` as `taxonomy.digest`. [Distribution and federation](../../../../docs/spec/distribution-and-federation.md) keeps this
    /// step out of the engine deliberately, so an instruction block that omits
    /// it omits the one step a reader cannot infer from a verb.
    Pin,
}

/// The steps `taxonomy-source/headwater-standard/package.yml` instructs, taken
/// out of its header comment in the order it states them.
///
/// The indented block is the whole grammar: a line under `#` and four spaces is
/// a step, a step that opens `headwater ` is a command, and any other step is
/// the hand-written pin. Nothing else in that file is indented, and a step this
/// function cannot classify fails the case rather than being skipped — a parser
/// that quietly dropped a step would report a loop shorter than the one that
/// ships.
fn maintenance_loop(manifest: &str) -> Vec<Step> {
    manifest
        .lines()
        .filter_map(|line| line.strip_prefix("#    "))
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(|line| match line.strip_prefix("headwater ") {
            Some(rest) => Step::Run(rest.split_whitespace().map(str::to_string).collect()),
            None => {
                assert!(
                    line.contains("taxonomy.digest"),
                    "the instruction block carries a step this case cannot run: {line}"
                );
                Step::Pin
            }
        })
        .collect()
}

/// The binary, run from a directory, with the arguments exactly as a person
/// reading the instruction block would type them.
///
/// No `--root`, because the block states none. The working directory is what
/// makes `--from taxonomy-source/headwater-standard` mean what the block says
/// it means, and a case that passed `--root` would be testing its own
/// substitution rather than the sentence.
fn run_at(cwd: &Path, arguments: &[String]) -> (Option<i32>, String, String) {
    let output = Command::new(env!("CARGO_BIN_EXE_headwater"))
        .args(arguments)
        .current_dir(cwd)
        .output()
        .expect("the binary runs");
    (
        output.status.code(),
        String::from_utf8_lossy(&output.stdout).into_owned(),
        String::from_utf8_lossy(&output.stderr).into_owned(),
    )
}

/// The digest a `publish` run printed, off its own standard output.
fn printed_digest(stdout: &str) -> String {
    stdout
        .lines()
        .find_map(|line| line.trim().strip_prefix("digest "))
        .unwrap_or_else(|| panic!("the publish printed no digest: {stdout}"))
        .trim()
        .to_string()
}

/// The version the shipped manifest declares, read rather than written down.
///
/// The case below copies this repository's real `taxonomy-source/` into its
/// scratch consumer, so a version literal here would be a second copy of a
/// number that moves whenever the package is republished. It was one, and a
/// republish to 4.2.1 reddened this case over a pin that named 4.2.0 against a
/// source that declared 4.2.1.
fn declared_version(manifest: &str) -> String {
    manifest
        .lines()
        .find_map(|line| line.strip_prefix("version:"))
        .unwrap_or_else(|| panic!("the shipped manifest declares no version: {manifest}"))
        .trim()
        .to_string()
}

/// Rewrite `taxonomy.digest` in a consumer declaration. This is the hand edit,
/// performed by the case because no verb performs it.
fn pin_digest(consumer: &Path, digest: &str) {
    let at = consumer.join(".headwater/taxonomy.yml");
    let declaration = std::fs::read_to_string(&at).expect("the consumer declaration reads");
    let rewritten = declaration
        .lines()
        .map(|line| match line.trim_start().starts_with("digest:") {
            true => format!("  digest: {digest}"),
            false => line.to_string(),
        })
        .collect::<Vec<_>>()
        .join("\n");
    std::fs::write(&at, format!("{rewritten}\n")).expect("the pin is written");
}

/// **The instruction block that ships inside the published artifact, executed.**
///
/// `the_shipped_starter_recipe_publishes_vendors_and_resolves` and
/// `a_pin_that_no_longer_names_the_installed_bytes_is_refused_by_conformance_and_not_by_resolve`
/// both run the publish/pin/vendor/resolve order, and both hardcode it. So both
/// stay green while the document that instructs a maintainer states a different
/// order. This case takes the order out of the document.
///
/// [#516](https://github.com/headwater-ai/headwater/issues/516) is why it
/// exists. On the order `publish → pin → vendor → resolve` the digest is typed
/// once. That is only true if the shipped instructions state that order, and
/// until this case ran nothing had ever executed them. Since #1063,
/// `vendor --expect` records a caller-supplied digest where no pin is declared,
/// and it never replaces a declared one, so this order is unchanged by it.
///
/// **The provocation is a source that actually changed**, because that is the
/// only state in which the two orders differ. On an unchanged source the
/// artifact carries the digest already pinned, and `vendor` exits 0 wherever
/// the pin step sits. A maintainer opens this block only after editing the
/// source, which is exactly the state that makes the block wrong.
///
/// Green only if every step of the block exits 0, in the block's own order.
/// Against a block that puts the pin after `vendor`, or leaves it to a sentence
/// underneath, the `vendor` step exits 1 against the stale pin.
///
/// `taxonomy-source/headwater-standard/package.yml` ships inside the published
/// artifact, so an adopter of `headwater/standard` reads this same block.
#[test]
fn the_shipped_maintenance_loop_runs_as_written_over_a_source_that_changed() {
    let root = Root::scratch("shipped-maintenance-loop");
    let consumer = root.path().join("consumer");

    // A consumer laid out the way this repository is, because the block names
    // `taxonomy-source/headwater-standard` by that relative path and the
    // manifest reaches its bundle library with `../../docs/taxonomies`.
    copy(
        &repository().join("taxonomy-source/headwater-standard"),
        &consumer.join("taxonomy-source/headwater-standard"),
    );
    copy(
        &repository().join("docs/taxonomies"),
        &consumer.join("docs/taxonomies"),
    );
    std::fs::create_dir_all(consumer.join(".headwater")).expect("the block directory is made");
    std::fs::copy(
        repository().join(".headwater/overlay.yml"),
        consumer.join(".headwater/overlay.yml"),
    )
    .expect("the overlay copies");

    let manifest = std::fs::read_to_string(
        repository().join("taxonomy-source/headwater-standard/package.yml"),
    )
    .expect("the shipped manifest reads");
    let steps = maintenance_loop(&manifest);

    // ---- The state a maintainer is in before they edit anything. ---------
    //
    // Published, pinned, vendored and resolved once by hand, off the source as
    // it stands. Every assertion below is about the second pass, so this pass
    // has to be sound or the case would prove nothing.
    let before = root.path().join("release-before");
    let (code, stdout, stderr) = run_at(
        &consumer,
        &[
            "taxonomy".to_string(),
            "publish".to_string(),
            "--from".to_string(),
            "taxonomy-source/headwater-standard".to_string(),
            "--out".to_string(),
            before.to_str().expect("the path is UTF-8").to_string(),
        ],
    );
    assert_eq!(code, Some(0), "{stderr}");
    write(
        &consumer.join(".headwater/taxonomy.yml"),
        &format!(
            "taxonomy:\n  package: headwater/standard\n  version: {}\n  digest: {}\n  bundles: [design-spec, evidence-and-obligation, decision-record, requirement-verification]\n  overlay: .headwater/overlay.yml\ncorpus:\n  root: docs\n",
            declared_version(&manifest),
            printed_digest(&stdout)
        ),
    );
    for arguments in [
        vec![
            "taxonomy".to_string(),
            "vendor".to_string(),
            before.to_str().expect("the path is UTF-8").to_string(),
        ],
        vec!["taxonomy".to_string(), "resolve".to_string()],
    ] {
        let (code, _stdout, stderr) = run_at(&consumer, &arguments);
        assert_eq!(code, Some(0), "the settled state is not sound: {stderr}");
    }

    // ---- The edit that sends a maintainer to the instruction block. ------
    //
    // A comment appended to the authored taxonomy source, which moves the
    // digest, and a new version with it. A change ships as a new version, and
    // `vendor` refuses different bytes under the version already installed
    // (#2306), so the edit moves every authored file that states the version.
    let source = consumer.join("taxonomy-source/headwater-standard/taxonomy.yml");
    let authored = std::fs::read_to_string(&source).expect("the authored source reads");
    std::fs::write(
        &source,
        format!("{authored}\n# an edit to the authored source, which moves the digest\n"),
    )
    .expect("the edit writes");
    let was = declared_version(&manifest);
    // The next minor version, so it stays inside the `to` range of every
    // migration payload the source carries.
    let mut parts = was.split('.');
    let major = parts.next().expect("the version has a major part");
    let minor: u32 = parts
        .next()
        .and_then(|part| part.parse().ok())
        .expect("the version has a numeric minor part");
    let bumped = format!("{major}.{}.0", minor + 1);
    for (file, before, after) in [
        (
            "taxonomy-source/headwater-standard/package.yml",
            format!("\nversion: {was}\n"),
            format!("\nversion: {bumped}\n"),
        ),
        (
            "taxonomy-source/headwater-standard/taxonomy.yml",
            format!("\nversion: {was}\n"),
            format!("\nversion: {bumped}\n"),
        ),
        (
            "taxonomy-source/headwater-standard/assemblies/starter/assembly.yml",
            format!("headwater/standard@{was}"),
            format!("headwater/standard@{bumped}"),
        ),
        (
            ".headwater/taxonomy.yml",
            format!("\n  version: {was}\n"),
            format!("\n  version: {bumped}\n"),
        ),
    ] {
        let at = consumer.join(file);
        let text = std::fs::read_to_string(&at).expect("the file that states the version reads");
        assert_eq!(
            text.matches(&before).count(),
            1,
            "{file} does not state version {was} once, so this bump missed it"
        );
        std::fs::write(&at, text.replace(&before, &after)).expect("the bump writes");
    }

    // ---- The block, run as written. --------------------------------------
    let scratch = root.path().join("release-after");
    let mut printed = String::new();
    for step in &steps {
        match step {
            Step::Pin => pin_digest(&consumer, &printed_digest(&printed)),
            Step::Run(arguments) => {
                let arguments: Vec<String> = arguments
                    .iter()
                    .map(|argument| match argument.as_str() {
                        "<scratch-dir>" => scratch.to_str().expect("the path is UTF-8").to_string(),
                        other => other.to_string(),
                    })
                    .collect();
                let (code, stdout, stderr) = run_at(&consumer, &arguments);
                assert_eq!(
                    code,
                    Some(0),
                    "the shipped instruction block does not run as written. `headwater {}` \
                     refused after the source changed:\n{stderr}",
                    arguments.join(" ")
                );
                printed = stdout;
            }
        }
    }

    // Read after the run and not before it, so that a block missing the pin
    // step fails at the step that refuses rather than at a guard: the account a
    // maintainer needs is `vendor`'s own message about the digest it was given.
    assert!(
        steps.contains(&Step::Pin),
        "the instruction block ran green without stating a pin step, so this case no longer \
         holds the order it exists for: {steps:?}"
    );

    // The loop ended somewhere real: the vendored bytes are the ones the second
    // publish wrote, and the pin names them. `pin.current` is the reading that
    // says so, and `--level L0` is what turns a gap in it into an exit status.
    let (code, stdout, stderr) = run_at(
        &consumer,
        &[
            "conformance".to_string(),
            "--level".to_string(),
            "L0".to_string(),
        ],
    );
    assert_eq!(
        code,
        Some(0),
        "the loop ran to the end and left a pin that does not name the installed bytes: \
         {stdout}\n{stderr}"
    );
}

/// `acme/fixture` 4.2.0 as a publisher maintains it, in a tree of its own.
fn fixture_publisher(root: &Root) -> PathBuf {
    let publisher = root.path().join("publisher");
    write(
        &publisher.join(".headwater/packages/acme-fixture/package.yml"),
        "package: acme/fixture\nversion: 4.2.0\ncontents:\n  taxonomy: taxonomy.yml\n  doctrine: doctrine/\n",
    );
    write(
        &publisher.join(".headwater/packages/acme-fixture/taxonomy.yml"),
        "taxonomy: acme/fixture\nversion: 4.2.0\npurposes:\n  rationale: {intent: explain why a choice was made and what it forecloses}\nkinds:\n  memo: {purpose: rationale}\nshelves:\n  memos: {path: docs/memos/**, homogeneous: true, kind: memo}\n",
    );
    write(
        &publisher.join(".headwater/packages/acme-fixture/doctrine/method.md"),
        "# Method\n\nWhy this taxonomy shelves what it shelves.\n",
    );
    publisher
}

/// Publish `acme/fixture` out of `publisher` into `out`, and read the record.
fn publish_fixture(publisher: &Path, out: &Path) -> headwater_resolve::release::Release {
    let (code, _stdout, stderr) = consumer_run(
        publisher,
        &[
            "taxonomy",
            "publish",
            "--package",
            "acme/fixture",
            "--out",
            out.to_str().expect("the path is UTF-8"),
        ],
    );
    assert_eq!(code, Some(0), "{stderr}");
    record_at(out)
}

/// `taxonomy vendor <artifact> --expect <digest>` in `adopter`.
fn vendor_expecting(
    adopter: &Path,
    artifact: &Path,
    digest: &str,
) -> (Option<i32>, String, String) {
    consumer_run(
        adopter,
        &[
            "taxonomy",
            "vendor",
            artifact.to_str().expect("the path is UTF-8"),
            "--expect",
            digest,
        ],
    )
}

/// **One version names one set of bytes, out of the built binary (#2306).**
///
/// The owner ruled "Refuse different bytes" on 2026-12-07. The library half is
/// held in `headwater-resolve/tests/publish.rs`. The contract promises what a
/// person sees and what the tree holds afterwards, so this case runs the
/// binary, reads both streams, and compares the whole adopter tree. That
/// comparison covers the installed package, a leftover `~staging` or `~aside`
/// directory, and `.headwater/taxonomy.yml`.
///
/// **The declaration names the package and pins no digest**, which is the state
/// in which a `vendor --expect` that succeeds writes the pin. Without it, a
/// refusal that came after that write would leave the tree equal.
///
/// **Both counts are read off the two release records rather than typed here.**
/// The two differ, so a refusal that printed one of them twice fails.
#[test]
fn a_second_artifact_of_the_installed_version_is_refused_and_the_tree_stands() {
    let root = Root::scratch("one-version-two-artifacts");
    let publisher = fixture_publisher(&root);
    let first_out = root.path().join("artifact-1");
    let first = publish_fixture(&publisher, &first_out);

    let adopter = root.path().join("adopter");
    std::fs::create_dir_all(&adopter).expect("the adopter root is made");
    let (code, _stdout, stderr) = vendor_expecting(&adopter, &first_out, &first.digest);
    assert_eq!(code, Some(0), "{stderr}");
    write(
        &adopter.join(".headwater/taxonomy.yml"),
        "taxonomy:\n  package: acme/fixture\n  version: 4.2.0\ncorpus:\n  root: docs\n",
    );

    // One more member of the maintained source. Neither version key moves: a
    // package that states two versions of itself is refused at publish.
    write(
        &publisher.join(".headwater/packages/acme-fixture/doctrine/second.md"),
        "# Second\n\nOne more file, and the version stays where it is.\n",
    );
    let second_out = root.path().join("artifact-2");
    let second = publish_fixture(&publisher, &second_out);
    assert_eq!(
        first.version, second.version,
        "this is an upgrade, not the pair under test"
    );
    assert_ne!(
        first.digest, second.digest,
        "the two artifacts are one set of bytes"
    );
    assert_ne!(
        first.members.len(),
        second.members.len(),
        "the two counts are equal, so a refusal that printed one of them twice would pass"
    );

    let before = tree(&adopter);
    let (code, stdout, stderr) = vendor_expecting(&adopter, &second_out, &second.digest);

    assert_eq!(
        code,
        Some(1),
        "different bytes were installed under a version already installed:\n{stdout}"
    );
    assert!(
        tree(&adopter) == before,
        "the refused run changed the adopter tree: {:?} before and {:?} after",
        before.keys().collect::<Vec<_>>(),
        tree(&adopter).keys().collect::<Vec<_>>()
    );
    assert_eq!(stdout, "", "a refusal writes nothing on standard output");

    // The text wraps to a width, so it is read with the wrapping taken out.
    let said = stderr.split_whitespace().collect::<Vec<_>>().join(" ");
    for wanted in [
        "nothing was vendored".to_string(),
        "acme/fixture".to_string(),
        "4.2.0".to_string(),
        format!(
            "The installed artifact is {} ({} files)",
            first.digest,
            first.members.len()
        ),
        format!(
            "The artifact to install is {} ({} files)",
            second.digest,
            second.members.len()
        ),
        "as a new version".to_string(),
    ] {
        assert!(
            said.contains(&wanted),
            "the refusal does not say `{wanted}`:\n{stderr}"
        );
    }
}

/// An edit in place, which leaves the member count where it was.
///
/// This is the usual shape of a republish: one line of one file moves, as a
/// raise of the engine floor does. The case above adds a file, so a comparison
/// of the two counts in place of the two digests satisfies it. That comparison
/// installs the artifact here.
#[test]
fn an_edit_that_keeps_the_member_count_is_refused_at_the_installed_version() {
    let root = Root::scratch("one-version-same-count");
    let publisher = fixture_publisher(&root);
    let first_out = root.path().join("artifact-1");
    let first = publish_fixture(&publisher, &first_out);

    let adopter = root.path().join("adopter");
    std::fs::create_dir_all(&adopter).expect("the adopter root is made");
    let (code, _stdout, stderr) = vendor_expecting(&adopter, &first_out, &first.digest);
    assert_eq!(code, Some(0), "{stderr}");

    write(
        &publisher.join(".headwater/packages/acme-fixture/doctrine/method.md"),
        "# Method\n\nWhy this taxonomy shelves what it shelves!\n",
    );
    let second_out = root.path().join("artifact-2");
    let second = publish_fixture(&publisher, &second_out);
    assert_eq!(first.version, second.version, "the version moved");
    assert_eq!(
        first.members.len(),
        second.members.len(),
        "the counts differ, so this is the case above again"
    );
    assert_ne!(first.digest, second.digest, "the edit reached no member");

    let before = tree(&adopter);
    let (code, stdout, stderr) = vendor_expecting(&adopter, &second_out, &second.digest);
    assert_eq!(
        code,
        Some(1),
        "different bytes were installed under a version already installed:\n{stdout}"
    );
    assert!(
        tree(&adopter) == before,
        "the refused run changed the adopter tree"
    );
    let said = stderr.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(
        said.contains("is already installed here with different bytes"),
        "the run refused for another reason:\n{stderr}"
    );
}

/// The other half of the rule: the same bytes under the same version pass.
///
/// The second artifact is a second publish of one source into another
/// directory, so the case compares two records rather than one path with
/// itself.
#[test]
fn identical_bytes_at_the_installed_version_are_vendored_again() {
    let root = Root::scratch("one-version-one-artifact-twice");
    let publisher = fixture_publisher(&root);
    let first_out = root.path().join("artifact-1");
    let first = publish_fixture(&publisher, &first_out);
    let second_out = root.path().join("artifact-2");
    let second = publish_fixture(&publisher, &second_out);
    assert_eq!(first.digest, second.digest, "one source gave two digests");

    let adopter = root.path().join("adopter");
    std::fs::create_dir_all(&adopter).expect("the adopter root is made");
    let (code, _stdout, stderr) = vendor_expecting(&adopter, &first_out, &first.digest);
    assert_eq!(code, Some(0), "{stderr}");
    let before = tree(&adopter);

    let (code, stdout, stderr) = vendor_expecting(&adopter, &second_out, &second.digest);
    assert_eq!(code, Some(0), "identical bytes were refused:\n{stderr}");
    assert!(stdout.contains(&first.digest), "{stdout}");
    assert!(
        tree(&adopter) == before,
        "the same bytes left a different tree"
    );
}

/// The repair that `taxonomy.pin.diverged` names still works.
///
/// That finding tells an adopter whose installed copy was edited by hand to
/// vendor the pinned artifact again. The installed release record still states
/// the pinned digest, so the two records agree and the run restores the file. A
/// refusal that hashed the installed directory instead would refuse here, and
/// the adopter would have no way back.
#[test]
fn an_installed_file_edited_by_hand_is_restored_by_the_pinned_artifact() {
    let root = Root::scratch("one-version-hand-edit");
    let publisher = fixture_publisher(&root);
    let out = root.path().join("artifact");
    let record = publish_fixture(&publisher, &out);

    let adopter = root.path().join("adopter");
    std::fs::create_dir_all(&adopter).expect("the adopter root is made");
    let (code, _stdout, stderr) = vendor_expecting(&adopter, &out, &record.digest);
    assert_eq!(code, Some(0), "{stderr}");
    let settled = tree(&adopter);
    write(
        &adopter.join(".headwater/packages/acme-fixture/doctrine/method.md"),
        "# Method\n\nAn edit by hand.\n",
    );
    assert!(tree(&adopter) != settled, "the edit reached no file");

    let (code, _stdout, stderr) = vendor_expecting(&adopter, &out, &record.digest);
    assert_eq!(code, Some(0), "the repair was refused:\n{stderr}");
    assert!(
        tree(&adopter) == settled,
        "the repair did not restore the installed package"
    );
}

/// The release record a publish wrote, read back off `--out`.
fn record_at(out: &Path) -> headwater_resolve::release::Release {
    headwater_resolve::release::read(
        &std::fs::read_to_string(out.join("release.yml")).expect("the release reads"),
    )
    .expect("the published record reads")
}

/// Every file under `dir`, by its path relative to `dir`, with its bytes.
fn tree(dir: &Path) -> std::collections::BTreeMap<PathBuf, Vec<u8>> {
    let mut files = std::collections::BTreeMap::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(at) = stack.pop() {
        for entry in std::fs::read_dir(&at).expect("the directory reads") {
            let path = entry.expect("the entry reads").path();
            if path.is_dir() {
                stack.push(path);
            } else {
                let bytes = std::fs::read(&path).expect("the file reads");
                files.insert(
                    path.strip_prefix(dir).expect("under dir").to_path_buf(),
                    bytes,
                );
            }
        }
    }
    files
}

/// Pack a published artifact directory into the zip `release-taxonomy.yml`
/// uploads: every member at the root of the archive, deflated.
fn zipped(artifact: &Path) -> Vec<u8> {
    use std::io::Write;
    let mut writer = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let options = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);
    for (path, bytes) in tree(artifact) {
        let name = path.to_str().expect("the path is UTF-8").replace('\\', "/");
        writer.start_file(name, options).expect("the member starts");
        writer.write_all(&bytes).expect("the member writes");
    }
    writer.finish().expect("the archive closes").into_inner()
}

/// Serve `body` at `/x.zip` on 127.0.0.1, with `/moved` answering 302 to it,
/// for as long as the test process lives. Returns the base URL.
fn serve_artifact(body: Vec<u8>) -> String {
    use std::io::{Read, Write};
    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("a loopback port binds");
    let base = format!("http://{}", listener.local_addr().expect("the port reads"));
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { continue };
            let mut request = [0_u8; 4096];
            let read = stream.read(&mut request).unwrap_or(0);
            let line = String::from_utf8_lossy(&request[..read]).to_string();
            let path = line.split_whitespace().nth(1).unwrap_or("").to_string();
            let (head, payload): (String, &[u8]) = match path.as_str() {
                "/moved" => (
                    "HTTP/1.1 302 Found\r\nLocation: /x.zip\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
                        .to_string(),
                    &[],
                ),
                "/x.zip" => (
                    format!(
                        "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                        body.len()
                    ),
                    &body,
                ),
                _ => (
                    "HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
                        .to_string(),
                    &[],
                ),
            };
            let _ = stream.write_all(head.as_bytes());
            let _ = stream.write_all(payload);
        }
    });
    base
}

/// Publish `acme/fixture` 4.2.0 under `root` and return the artifact
/// directory with its record.
#[cfg(feature = "fetch")]
fn published_fixture(root: &Root) -> (PathBuf, headwater_resolve::release::Release) {
    let publisher = root.path().join("publisher");
    write(
        &publisher.join(".headwater/packages/acme-fixture/package.yml"),
        "package: acme/fixture\nversion: 4.2.0\ncontents:\n  taxonomy: taxonomy.yml\n  doctrine: doctrine/\n",
    );
    write(
        &publisher.join(".headwater/packages/acme-fixture/taxonomy.yml"),
        "taxonomy: acme/fixture\nversion: 4.2.0\npurposes:\n  rationale: {intent: explain why a choice was made and what it forecloses}\nkinds:\n  memo: {purpose: rationale}\nshelves:\n  memos: {path: docs/memos/**, homogeneous: true, kind: memo}\n",
    );
    write(
        &publisher.join(".headwater/packages/acme-fixture/doctrine/method.md"),
        "# Method\n\nWhy this taxonomy shelves what it shelves.\n",
    );
    let artifact = root.path().join("artifact");
    let (code, _stdout, stderr) = consumer_run(
        &publisher,
        &[
            "taxonomy",
            "publish",
            "--package",
            "acme/fixture",
            "--out",
            artifact.to_str().expect("the path is UTF-8"),
        ],
    );
    assert_eq!(code, Some(0), "{stderr}");
    let record = record_at(&artifact);
    (artifact, record)
}

/// #959: `vendor <location>` installs what `vendor <dir>` installs.
///
/// HW-DR-0075 lets the verb take a location on the condition that the fetch
/// changes nothing but where the bytes come from. So the same published
/// artifact is vendored twice, once by path and once from a zip served on
/// 127.0.0.1 behind a 302, and the two installed trees are compared byte for
/// byte. A wrong digest refuses after the fetch and leaves the package area
/// as it found it. The suite reaches no host but this one.
#[cfg(feature = "fetch")]
#[test]
fn a_location_vendors_the_bytes_the_same_artifact_vendors_by_path() {
    let root = Root::scratch("vendor-location");
    let (artifact, record) = published_fixture(&root);
    let base = serve_artifact(zipped(&artifact));

    let refused = root.path().join("refused");
    std::fs::create_dir_all(&refused).expect("the adopter root is made");
    let wrong = "sha256:0000000000000000000000000000000000000000000000000000000000000000";
    let location = format!("{base}/x.zip");
    let (code, _stdout, stderr) = consumer_run(
        &refused,
        &["taxonomy", "vendor", &location, "--expect", wrong],
    );
    assert_eq!(code, Some(1), "a wrong digest was accepted:\n{stderr}");
    assert!(
        stderr.contains(&location) && !stderr.contains("headwater-fetch-"),
        "the refusal names the temporary directory rather than the location:\n{stderr}"
    );
    assert!(
        !refused.join(package::PACKAGES).exists(),
        "a refused vendor wrote into the package area"
    );

    let by_path = root.path().join("by-path");
    std::fs::create_dir_all(&by_path).expect("the adopter root is made");
    let (code, _stdout, stderr) = consumer_run(
        &by_path,
        &[
            "taxonomy",
            "vendor",
            artifact.to_str().expect("the path is UTF-8"),
            "--expect",
            &record.digest,
        ],
    );
    assert_eq!(code, Some(0), "{stderr}");

    let by_location = root.path().join("by-location");
    std::fs::create_dir_all(&by_location).expect("the adopter root is made");
    let moved = format!("{base}/moved");
    let (code, stdout, stderr) = consumer_run(
        &by_location,
        &["taxonomy", "vendor", &moved, "--expect", &record.digest],
    );
    assert_eq!(code, Some(0), "{stderr}");
    assert!(
        stdout.contains(&moved),
        "the report does not name the location it fetched:\n{stdout}"
    );

    let installed_by_path = tree(&by_path.join(package::PACKAGES));
    assert!(
        !installed_by_path.is_empty(),
        "the path form installed nothing"
    );
    assert_eq!(
        installed_by_path,
        tree(&by_location.join(package::PACKAGES)),
        "a location installed other bytes than the same artifact by path"
    );
}

/// #1966: an archive whose `release.yml` nests past the loader's bound is
/// refused with an exit status, writes nothing, and leaves no temporary
/// directory behind.
///
/// Before the bound, a block list nested 20,000 deep overflowed the stack
/// while the record loaded, so the process died on a signal with the fetched
/// archive still unpacked under the temporary directory. The child runs with
/// its own `TMPDIR`, so the case can see what a run leaves there.
#[cfg(feature = "fetch")]
#[test]
fn a_release_nested_past_the_bound_is_refused_and_leaves_nothing() {
    let root = Root::scratch("vendor-deep-release");
    let (artifact, _record) = published_fixture(&root);
    let release = artifact.join("release.yml");
    let text = std::fs::read_to_string(&release).expect("the release reads");
    let deep = format!("{text}zz_deep:\n  {}1\n", "- ".repeat(20_000));
    std::fs::write(&release, deep).expect("the release writes");
    let base = serve_artifact(zipped(&artifact));

    let adopter = root.path().join("adopter");
    std::fs::create_dir_all(&adopter).expect("the adopter root is made");
    let temporary = root.path().join("tmp");
    std::fs::create_dir_all(&temporary).expect("the temporary directory is made");
    let location = format!("{base}/x.zip");
    let wrong = "sha256:0000000000000000000000000000000000000000000000000000000000000000";
    let output = Command::new(env!("CARGO_BIN_EXE_headwater"))
        .args(["taxonomy", "vendor", &location, "--expect", wrong])
        .arg("--root")
        .arg(&adopter)
        .env("TMPDIR", &temporary)
        .output()
        .expect("the binary runs");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(
        output.status.code(),
        Some(1),
        "a release nested past the bound did not refuse with a status:\n{stderr}"
    );
    assert!(
        stderr.contains("nest"),
        "the refusal does not name the depth bound:\n{stderr}"
    );
    assert!(
        !adopter.join(package::PACKAGES).exists(),
        "a refused vendor wrote into the package area"
    );
    let left: Vec<_> = std::fs::read_dir(&temporary)
        .expect("the temporary directory reads")
        .map(|entry| entry.expect("the entry reads").file_name())
        .collect();
    assert!(
        left.is_empty(),
        "the refused vendor left {left:?} in its temporary directory"
    );
}

/// #1968: an archive whose `release.yml` holds 200,000 keys is refused inside
/// the ceiling, writes nothing, and leaves no temporary directory behind.
///
/// The loader searched every key it had already read for a repeat of each new
/// one, so a record of many keys took time in proportion to the square of
/// their number. The ceiling is wall time in the `dev` profile (no
/// optimization), for the fetch, the unpack and the load together.
///
/// 200,000 keys: 179.1 s before the fix, 0.63 s after, on the build host. Ceiling 6 s.
#[cfg(feature = "fetch")]
#[test]
fn a_release_of_many_keys_is_refused_in_time_and_leaves_nothing() {
    let root = Root::scratch("vendor-wide-release");
    let (artifact, _record) = published_fixture(&root);
    let release = artifact.join("release.yml");
    let text = std::fs::read_to_string(&release).expect("the release reads");
    let keys: String = (0..WIDE_RELEASE_KEYS)
        .map(|index| format!("zz_k{index}: v\n"))
        .collect();
    std::fs::write(&release, format!("{text}{keys}")).expect("the release writes");
    let base = serve_artifact(zipped(&artifact));

    let adopter = root.path().join("adopter");
    std::fs::create_dir_all(&adopter).expect("the adopter root is made");
    let temporary = root.path().join("tmp");
    std::fs::create_dir_all(&temporary).expect("the temporary directory is made");
    let location = format!("{base}/x.zip");
    let wrong = "sha256:0000000000000000000000000000000000000000000000000000000000000000";
    let started = std::time::Instant::now();
    let output = Command::new(env!("CARGO_BIN_EXE_headwater"))
        .args(["taxonomy", "vendor", &location, "--expect", wrong])
        .arg("--root")
        .arg(&adopter)
        .env("TMPDIR", &temporary)
        .output()
        .expect("the binary runs");
    let took = started.elapsed();
    let stderr = String::from_utf8_lossy(&output.stderr);
    eprintln!("vendor-wide-release: took {took:?} (ceiling {WIDE_RELEASE_CEILING:?})");
    assert_eq!(
        output.status.code(),
        Some(1),
        "a release of many keys did not refuse with a status:\n{stderr}"
    );
    assert!(
        took < WIDE_RELEASE_CEILING,
        "a release of {WIDE_RELEASE_KEYS} keys took {took:?}, over the ceiling of {WIDE_RELEASE_CEILING:?}"
    );
    assert!(
        !adopter.join(package::PACKAGES).exists(),
        "a refused vendor wrote into the package area"
    );
    let left: Vec<_> = std::fs::read_dir(&temporary)
        .expect("the temporary directory reads")
        .map(|entry| entry.expect("the entry reads").file_name())
        .collect();
    assert!(
        left.is_empty(),
        "the refused vendor left {left:?} in its temporary directory"
    );
}

#[cfg(feature = "fetch")]
const WIDE_RELEASE_KEYS: usize = 200_000;
#[cfg(feature = "fetch")]
const WIDE_RELEASE_CEILING: std::time::Duration = std::time::Duration::from_secs(6);

/// #1113: a plain-http location reaches this machine even when the
/// environment names a proxy.
///
/// `headwater-fetch` admits plain http for a loopback host alone, because
/// nothing authenticates the bytes in transit. A proxy taken from
/// `HTTP_PROXY` or `ALL_PROXY` would decide for itself what `127.0.0.1`
/// means, so the gate would hold only in the code and not on the wire. A
/// second listener stands in for the proxy, counts every connection and
/// answers 502. The vendor must install the artifact and the proxy must see
/// no connection. The CLI runs as a subprocess so that no test thread sets a
/// variable another one reads.
#[cfg(feature = "fetch")]
#[test]
fn a_loopback_location_is_fetched_directly_under_a_proxy_environment() {
    use std::io::{Read, Write};
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Arc;

    let root = Root::scratch("vendor-proxy");
    let (artifact, record) = published_fixture(&root);
    let base = serve_artifact(zipped(&artifact));

    let proxy_listener = std::net::TcpListener::bind("127.0.0.1:0").expect("a loopback port binds");
    let proxy = format!(
        "http://{}",
        proxy_listener.local_addr().expect("the port reads")
    );
    let connections = Arc::new(AtomicUsize::new(0));
    let seen = Arc::clone(&connections);
    std::thread::spawn(move || {
        for stream in proxy_listener.incoming() {
            let Ok(mut stream) = stream else { continue };
            seen.fetch_add(1, Ordering::SeqCst);
            let mut request = [0_u8; 4096];
            let _ = stream.read(&mut request);
            let _ = stream.write_all(
                b"HTTP/1.1 502 Bad Gateway\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
            );
        }
    });

    let by_path = root.path().join("by-path");
    std::fs::create_dir_all(&by_path).expect("the adopter root is made");
    let (code, _stdout, stderr) = consumer_run(
        &by_path,
        &[
            "taxonomy",
            "vendor",
            artifact.to_str().expect("the path is UTF-8"),
            "--expect",
            &record.digest,
        ],
    );
    assert_eq!(code, Some(0), "{stderr}");

    // A scheme is case-insensitive, so `HTTP://` is the same plain-http
    // location and must skip the proxy in the same way.
    let upper = base.replacen("http://", "HTTP://", 1);
    for (case, location) in [
        ("lower", format!("{base}/x.zip")),
        ("upper", format!("{upper}/x.zip")),
    ] {
        let adopter = root.path().join(format!("adopter-{case}"));
        std::fs::create_dir_all(&adopter).expect("the adopter root is made");
        let output = Command::new(env!("CARGO_BIN_EXE_headwater"))
            .args(["taxonomy", "vendor", &location, "--expect", &record.digest])
            .arg("--root")
            .arg(&adopter)
            .env("HTTP_PROXY", &proxy)
            .env("http_proxy", &proxy)
            .env("ALL_PROXY", &proxy)
            .env("all_proxy", &proxy)
            .env_remove("NO_PROXY")
            .env_remove("no_proxy")
            .output()
            .expect("the binary runs");
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert_eq!(
            connections.load(Ordering::SeqCst),
            0,
            "the plain-http loopback request {location} went through the proxy:\n{stderr}"
        );
        assert_eq!(output.status.code(), Some(0), "{location}: {stderr}");
        assert_eq!(
            tree(&by_path.join(package::PACKAGES)),
            tree(&adopter.join(package::PACKAGES)),
            "{location} under a proxy environment installed other bytes than the artifact by path"
        );
    }
}

/// Git with nothing of the host's configuration, over the tree at `root`.
#[cfg(feature = "fetch")]
fn git(root: &Path, arguments: &[&str]) -> String {
    let output = Command::new("git")
        .arg("-C")
        .arg(root)
        .args([
            "-c",
            "user.name=Test",
            "-c",
            "user.email=test@example.invalid",
        ])
        .args([
            "-c",
            "core.hooksPath=/dev/null",
            "-c",
            "commit.gpgsign=false",
        ])
        .args(arguments)
        .output()
        .expect("git runs");
    assert!(
        output.status.success(),
        "git {arguments:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8_lossy(&output.stdout).into_owned()
}

/// An adopter of `acme/fixture` whose git ignores `.headwater/packages/` and
/// holds a lock, and a clone of it, which has no package folder.
#[cfg(feature = "fetch")]
fn cloned_adopter(root: &Root, artifact: &Path, digest: &str, location: &str) -> PathBuf {
    let origin = root.path().join("origin");
    write(
        &origin.join(".headwater/taxonomy.yml"),
        &format!(
            "taxonomy:\n  package: acme/fixture\n  version: 4.2.0\n  digest: {digest}\n  location: {location}\ncorpus:\n  root: docs\n"
        ),
    );
    write(
        &origin.join(".gitignore"),
        "/.headwater/packages/\n/.headwater/cache/\n",
    );
    write(&origin.join("docs/.gitkeep"), "");
    let (code, _stdout, stderr) = consumer_run(
        &origin,
        &[
            "taxonomy",
            "vendor",
            artifact.to_str().expect("the path is UTF-8"),
        ],
    );
    assert_eq!(code, Some(0), "{stderr}");
    let (code, _stdout, stderr) = consumer_run(&origin, &["taxonomy", "resolve"]);
    assert_eq!(code, Some(0), "{stderr}");
    git(&origin, &["init", "-q"]);
    git(&origin, &["add", "-A"]);
    git(&origin, &["commit", "-q", "-m", "adopt"]);
    let clone = root.path().join("clone");
    git(
        root.path(),
        &[
            "clone",
            "-q",
            origin.to_str().expect("the path is UTF-8"),
            clone.to_str().expect("the path is UTF-8"),
        ],
    );
    assert!(
        !clone.join(package::PACKAGES).exists(),
        "git carried the package folder"
    );
    clone
}

/// The text of a report with each run of white space as one space, because a
/// finding is wrapped to the width of a page.
#[cfg(feature = "fetch")]
fn unwrapped(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// #2577: a clone with no package folder installs the package with the one
/// command that `check` prints, from the location and the pin that its own
/// declaration states.
///
/// The command holds no placeholder and no location, so a reader pastes it as
/// it stands, and a declaration that somebody edited puts nothing in a shell.
#[cfg(feature = "fetch")]
#[test]
fn a_clone_with_no_package_folder_installs_from_the_location_and_pin_of_its_declaration() {
    let root = Root::scratch("vendor-declared-location");
    let (artifact, record) = published_fixture(&root);
    let location = format!("{}/x.zip", serve_artifact(zipped(&artifact)));
    let clone = cloned_adopter(&root, &artifact, &record.digest, &location);

    // `check` and each verb that reads the package name the whole command.
    let (code, stdout, stderr) = consumer_run(&clone, &["check", "--strict"]);
    assert_eq!(code, Some(1), "{stdout}\n{stderr}");
    let said = unwrapped(&stdout);
    assert!(
        said.contains("fix: install it with `headwater taxonomy vendor`,"),
        "`check` does not print the command:\n{stdout}"
    );
    assert!(!said.contains("vendor <"), "a placeholder:\n{stdout}");
    for words in [
        &["taxonomy", "resolve"][..],
        &["taxonomy", "resolve", "--check"],
        &["taxonomy", "validate"],
    ] {
        let (code, _stdout, stderr) = consumer_run(&clone, words);
        assert_eq!(code, Some(1), "{words:?}: {stderr}");
        assert!(
            unwrapped(&stderr).contains("Install it with `headwater taxonomy vendor`. "),
            "{words:?} does not print the command:\n{stderr}"
        );
        assert!(
            !stderr.contains('<') && !stderr.contains(&location),
            "{words:?} prints a placeholder or the location:\n{stderr}"
        );
    }

    // The one command, as printed.
    let (code, stdout, stderr) = consumer_run(&clone, &["taxonomy", "vendor"]);
    assert_eq!(code, Some(0), "{stdout}\n{stderr}");
    assert!(stdout.contains(&location), "{stdout}");
    assert!(stdout.contains(&record.digest), "{stdout}");

    let (code, _stdout, stderr) = consumer_run(&clone, &["taxonomy", "resolve", "--check"]);
    assert_eq!(code, Some(0), "{stderr}");
    let (code, stdout, stderr) = consumer_run(&clone, &["check", "--strict"]);
    assert_eq!(code, Some(0), "{stdout}\n{stderr}");
    assert_eq!(git(&clone, &["status", "--porcelain"]), "");
}

/// #2577: the server refuses a request with no credential. A clone with no
/// package folder installs with the one command, and `check --strict` passes.
///
/// `check`, `resolve` and `validate` with both variables set open no
/// connection and say nothing about them, and `vendor <dir>` does not read
/// them, so a credential with no origin does not stop it.
#[cfg(feature = "fetch")]
#[test]
fn a_private_location_installs_with_one_command() {
    use std::io::{Read, Write};
    use std::sync::{Arc, Mutex};
    const VALUE: &str = "Bearer made-up-value";

    let root = Root::scratch("vendor-private");
    let (artifact, record) = published_fixture(&root);
    let body = zipped(&artifact);
    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("a loopback port binds");
    let base = format!("http://{}", listener.local_addr().expect("the port reads"));
    let requests = Arc::new(Mutex::new(Vec::<String>::new()));
    let seen = Arc::clone(&requests);
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { continue };
            let mut request = [0_u8; 4096];
            let read = stream.read(&mut request).unwrap_or(0);
            let text = String::from_utf8_lossy(&request[..read]).to_string();
            let admitted = text
                .to_lowercase()
                .contains(&format!("authorization: {VALUE}\r\n").to_lowercase());
            seen.lock().expect("the record is whole").push(text);
            let (status, payload): (&str, &[u8]) = if admitted {
                ("200 OK", &body)
            } else {
                ("401 Unauthorized", &[])
            };
            let _ = stream.write_all(
                format!(
                    "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    payload.len()
                )
                .as_bytes(),
            );
            let _ = stream.write_all(payload);
        }
    });
    // A signed address is a credential in itself, so its query is not printed.
    let location = format!("{base}/x.zip");
    let signed = format!("{location}?signature=made-up-value");
    let clone = cloned_adopter(&root, &artifact, &record.digest, &signed);
    let run = |words: &[&str], variables: &[(&str, &str)]| {
        let mut command = Command::new(env!("CARGO_BIN_EXE_headwater"));
        command
            .args(words)
            .arg("--root")
            .arg(&clone)
            .env_remove("HEADWATER_VENDOR_AUTHORIZATION")
            .env_remove("HEADWATER_VENDOR_ORIGIN");
        for (name, value) in variables {
            command.env(name, value);
        }
        let output = command.output().expect("the binary runs");
        let text = format!(
            "{}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(!text.contains("made-up-value"), "{words:?}: {text}");
        (output.status.code(), text)
    };
    let both = [
        ("HEADWATER_VENDOR_AUTHORIZATION", VALUE),
        ("HEADWATER_VENDOR_ORIGIN", base.as_str()),
    ];

    // Without the credential the server refuses, and nothing lands.
    let (code, text) = run(&["taxonomy", "vendor"], &[]);
    assert_eq!(code, Some(1), "{text}");
    assert!(
        text.contains("401") && text.contains("HEADWATER_VENDOR_AUTHORIZATION"),
        "{text}"
    );
    assert!(!clone.join(package::PACKAGES).exists(), "something landed");

    // With it, another digest is still refused, and nothing lands.
    let other = "sha256:0000000000000000000000000000000000000000000000000000000000000000";
    let (code, text) = run(&["taxonomy", "vendor", "--expect", other], &both);
    assert_eq!(code, Some(1), "{text}");
    assert!(
        text.contains(&location) && text.contains(&record.digest) && text.contains(other),
        "{text}"
    );
    assert!(!clone.join(package::PACKAGES).exists(), "something landed");

    let (code, text) = run(&["taxonomy", "vendor"], &both);
    assert_eq!(code, Some(0), "{text}");
    assert!(text.contains(&location), "{text}");
    let fetches = requests.lock().expect("the record is whole").len();
    assert_eq!(fetches, 3);

    for words in [
        &["check", "--strict"][..],
        &["taxonomy", "resolve", "--check"],
        &["taxonomy", "validate"],
    ] {
        let (code, text) = run(words, &both);
        assert_eq!(code, Some(0), "{words:?}: {text}");
        assert!(!text.contains("HEADWATER_VENDOR"), "{words:?}: {text}");
    }
    assert_eq!(git(&clone, &["status", "--porcelain"]), "");
    let (code, text) = run(
        &[
            "taxonomy",
            "vendor",
            artifact.to_str().expect("the path is UTF-8"),
        ],
        &both[..1],
    );
    assert_eq!(code, Some(0), "{text}");
    assert_eq!(
        requests.lock().expect("the record is whole").len(),
        fetches,
        "a verb that fetches nothing opened a connection"
    );
}

/// The other half: one character of the pin moved, so the package at the
/// declared location is not the pinned one. Both digests are named, and
/// neither the package area nor the declaration moves.
#[cfg(feature = "fetch")]
#[test]
fn a_declared_location_that_serves_another_package_is_refused_with_both_digests() {
    let root = Root::scratch("vendor-declared-other-digest");
    let (artifact, record) = published_fixture(&root);
    let location = format!("{}/x.zip", serve_artifact(zipped(&artifact)));
    let clone = cloned_adopter(&root, &artifact, &record.digest, &location);

    let last = if record.digest.ends_with('0') {
        '1'
    } else {
        '0'
    };
    let mut wrong = record.digest.clone();
    wrong.pop();
    wrong.push(last);
    let at = clone.join(package::CONSUMER);
    let declaration = std::fs::read_to_string(&at)
        .expect("the declaration reads")
        .replace(&record.digest, &wrong);
    write(&at, &declaration);

    let (code, stdout, stderr) = consumer_run(&clone, &["taxonomy", "vendor"]);
    assert_eq!(code, Some(1), "{stdout}\n{stderr}");
    for digest in [&record.digest, &wrong] {
        assert!(stderr.contains(digest.as_str()), "no {digest}:\n{stderr}");
    }
    assert!(!clone.join(package::PACKAGES).exists(), "something landed");
    assert_eq!(
        std::fs::read_to_string(&at).expect("the declaration reads"),
        declaration
    );
}

/// The location is no source of the lock: the same declaration with the key
/// and without it gives the same bytes.
#[cfg(feature = "fetch")]
#[test]
fn a_declared_location_moves_no_byte_of_the_lock() {
    let root = Root::scratch("vendor-declared-lock");
    let (artifact, record) = published_fixture(&root);
    let location = "https://example.invalid/x.zip";
    let clone = cloned_adopter(&root, &artifact, &record.digest, location);
    let with = std::fs::read(clone.join(".headwater/taxonomy.lock")).expect("the lock reads");

    let origin = root.path().join("origin");
    let at = origin.join(package::CONSUMER);
    let line = format!("  location: {location}\n");
    let text = std::fs::read_to_string(&at).expect("the declaration reads");
    assert!(text.contains(&line));
    write(&at, &text.replace(&line, ""));
    let (code, _stdout, stderr) = consumer_run(&origin, &["taxonomy", "resolve", "--check"]);
    assert_eq!(code, Some(0), "the lock went stale:\n{stderr}");
    let (code, _stdout, stderr) = consumer_run(&origin, &["taxonomy", "resolve"]);
    assert_eq!(code, Some(0), "{stderr}");
    assert_eq!(
        with,
        std::fs::read(origin.join(".headwater/taxonomy.lock")).expect("the lock reads")
    );
}

/// A listener that counts what connects to it, for as long as the test
/// process lives.
#[cfg(feature = "fetch")]
fn counted() -> (String, std::sync::Arc<std::sync::atomic::AtomicUsize>) {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("a loopback port binds");
    let location = format!(
        "http://{}/x.zip",
        listener.local_addr().expect("the port reads")
    );
    let count = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let seen = std::sync::Arc::clone(&count);
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            seen.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            drop(stream);
        }
    });
    (location, count)
}

/// HW-REQ-0001: a declared location is text to every verb but `vendor`. The
/// listener it names counts no connection from `check`, `resolve` and
/// `validate`, with the package absent and with it installed. The last arm is
/// the control: `vendor` does reach the listener, so the count can move.
#[cfg(feature = "fetch")]
#[test]
fn no_verb_but_vendor_connects_to_a_declared_location() {
    use std::sync::atomic::Ordering;
    let root = Root::scratch("vendor-declared-quiet");
    let (artifact, record) = published_fixture(&root);
    let (location, count) = counted();
    let clone = cloned_adopter(&root, &artifact, &record.digest, &location);
    let origin = root.path().join("origin");
    for tree in [&clone, &origin] {
        for words in [
            &["check"][..],
            &["check", "--strict", "--no-cache"],
            &["taxonomy", "resolve"],
            &["taxonomy", "resolve", "--check"],
            &["taxonomy", "validate"],
        ] {
            consumer_run(tree, words);
        }
    }
    // With no lock, `check` prints the steps in place of a report.
    std::fs::remove_file(clone.join(".headwater/taxonomy.lock")).expect("the lock goes");
    let (_code, stdout, stderr) = consumer_run(&clone, &["check"]);
    let text = format!("{stdout}{stderr}");
    assert!(
        text.contains("1. headwater taxonomy vendor\n") && !text.contains("vendor <"),
        "the first step is the whole command:\n{text}"
    );
    assert_eq!(
        count.load(Ordering::SeqCst),
        0,
        "a verb opened a connection"
    );

    let (code, _stdout, stderr) = consumer_run(&clone, &["taxonomy", "vendor"]);
    assert_eq!(code, Some(1), "{stderr}");
    assert_ne!(
        count.load(Ordering::SeqCst),
        0,
        "`vendor` never reached the listener, so the zero above says nothing"
    );
}

/// What `vendor` with no argument needs, and what each absence prints. No arm
/// reaches the network: the location is a listener that counts.
#[cfg(feature = "fetch")]
#[test]
fn vendor_with_no_argument_refuses_what_the_declaration_does_not_state() {
    use std::sync::atomic::Ordering;
    let root = Root::scratch("vendor-declared-absent");
    let (location, count) = counted();
    let adopter = root.path().join("adopter");
    let at = adopter.join(package::CONSUMER);
    let any = "sha256:0000000000000000000000000000000000000000000000000000000000000000";

    std::fs::create_dir_all(&adopter).expect("the adopter root is made");
    let (code, _stdout, stderr) = consumer_run(&adopter, &["taxonomy", "vendor"]);
    assert_eq!(code, Some(1), "{stderr}");
    assert!(stderr.contains("`taxonomy.location`"), "{stderr}");

    let declare = |extra: &str| {
        write(
            &at,
            &format!(
                "taxonomy:\n  package: acme/fixture\n  version: 4.2.0\n{extra}corpus:\n  root: docs\n"
            ),
        );
    };
    declare(&format!("  digest: {any}\n"));
    let (code, _stdout, stderr) = consumer_run(&adopter, &["taxonomy", "vendor"]);
    assert_eq!(code, Some(1), "{stderr}");
    assert!(stderr.contains("`taxonomy.location`"), "{stderr}");

    // A location and no pin: the command that is left holds one placeholder.
    declare(&format!("  location: {location}\n"));
    let (code, _stdout, stderr) = consumer_run(&adopter, &["taxonomy", "vendor"]);
    assert_eq!(code, Some(1), "{stderr}");
    assert!(stderr.contains("nothing pins this artifact"), "{stderr}");
    let (code, _stdout, stderr) = consumer_run(&adopter, &["taxonomy", "resolve"]);
    assert_eq!(code, Some(1), "{stderr}");
    assert!(
        stderr.contains("`headwater taxonomy vendor --expect <digest>`"),
        "{stderr}"
    );

    // A declaration that does not read is refused for its own reason, and the
    // secret in it is on neither stream.
    declare(&format!(
        "  digest: {any}\n  location: https://user:SECRETPW@example.invalid/x.zip\n"
    ));
    for words in [&["taxonomy", "vendor"][..], &["taxonomy", "resolve"]] {
        let (code, stdout, stderr) = consumer_run(&adopter, words);
        assert_eq!(code, Some(1), "{words:?}: {stderr}");
        assert!(
            stderr.contains("`taxonomy.location`") && stderr.contains("user information"),
            "{words:?}: {stderr}"
        );
        assert!(!format!("{stdout}{stderr}").contains("SECRETPW"));
    }
    // With no lock, `check` sends the reader to `resolve`, which refuses above.
    let (code, stdout, stderr) = consumer_run(&adopter, &["check"]);
    assert_eq!(code, Some(1), "{stderr}");
    assert!(stderr.contains("`headwater taxonomy resolve`"), "{stderr}");
    assert!(!format!("{stdout}{stderr}").contains("SECRETPW"));
    assert_eq!(
        count.load(Ordering::SeqCst),
        0,
        "a refusal opened a connection"
    );
}

/// An argument takes the place of the declared location, and `--expect` pins
/// where the declaration does not.
#[cfg(feature = "fetch")]
#[test]
fn an_argument_wins_over_the_declared_location_and_expect_writes_the_absent_pin() {
    use std::sync::atomic::Ordering;
    let root = Root::scratch("vendor-declared-argument");
    let (artifact, record) = published_fixture(&root);
    let (declared, count) = counted();
    let clone = cloned_adopter(&root, &artifact, &record.digest, &declared);
    let (code, _stdout, stderr) = consumer_run(
        &clone,
        &[
            "taxonomy",
            "vendor",
            artifact.to_str().expect("the path is UTF-8"),
        ],
    );
    assert_eq!(code, Some(0), "{stderr}");
    assert_eq!(
        count.load(Ordering::SeqCst),
        0,
        "the key won over the argument"
    );

    let adopter = root.path().join("adopter");
    let at = adopter.join(package::CONSUMER);
    let served = format!("{}/x.zip", serve_artifact(zipped(&artifact)));
    write(
        &at,
        &format!(
            "taxonomy:\n  package: acme/fixture\n  version: 0.0.0\n  location: {served}\ncorpus:\n  root: docs\n"
        ),
    );
    let (code, _stdout, stderr) = consumer_run(
        &adopter,
        &["taxonomy", "vendor", "--expect", &record.digest],
    );
    assert_eq!(code, Some(0), "{stderr}");
    let consumer = package::consumer(&adopter).expect("the declaration reads");
    assert_eq!(consumer.digest.as_deref(), Some(record.digest.as_str()));
    assert_eq!(consumer.version, "4.2.0");
    let declaration = std::fs::read_to_string(&at).expect("the declaration reads");
    assert!(declaration.contains(&format!("  location: {served}\n")));
}

/// The pinned bytes at the declared location are of another package than the
/// declaration names. The step that is left would be the command that just
/// ran, so the run says which key disagrees and exits 1 instead.
#[cfg(feature = "fetch")]
#[test]
fn a_declared_location_of_another_package_names_both_and_prints_no_step() {
    let root = Root::scratch("vendor-declared-other-package");
    let (artifact, record) = published_fixture(&root);
    let location = format!("{}/x.zip", serve_artifact(zipped(&artifact)));
    let adopter = root.path().join("adopter");
    write(
        &adopter.join(package::CONSUMER),
        &format!(
            "taxonomy:\n  package: acme/typo\n  version: 4.2.0\n  digest: {}\n  location: {location}\ncorpus:\n  root: docs\n",
            record.digest
        ),
    );
    let (code, stdout, stderr) = consumer_run(&adopter, &["taxonomy", "vendor"]);
    assert_eq!(code, Some(1), "{stdout}\n{stderr}");
    for needle in ["acme/typo", "acme/fixture", "`taxonomy.package`"] {
        assert!(stderr.contains(needle), "no {needle}:\n{stderr}");
    }
    assert!(!stdout.contains("headwater taxonomy vendor"), "{stdout}");
}

/// The other half of the case above, which #2595 must not move: the
/// declaration states the digest and no `--expect` is given, so the artifact
/// is installed before the run exits 1, and the message says so.
#[cfg(feature = "fetch")]
#[test]
fn a_declared_pin_of_another_package_is_installed_before_the_exit() {
    let root = Root::scratch("vendor-declared-pin-other-package");
    let (artifact, record) = published_fixture(&root);
    let location = format!("{}/x.zip", serve_artifact(zipped(&artifact)));
    let adopter = root.path().join("adopter");
    write(
        &adopter.join(package::CONSUMER),
        &format!(
            "taxonomy:\n  package: acme/typo\n  version: 4.2.0\n  digest: {}\n  location: {location}\ncorpus:\n  root: docs\n",
            record.digest
        ),
    );
    let (code, stdout, stderr) = consumer_run(&adopter, &["taxonomy", "vendor"]);
    assert_eq!(code, Some(1), "{stdout}\n{stderr}");
    assert!(stderr.contains("The artifact is installed"), "{stderr}");
    assert!(adopter
        .join(package::PACKAGES)
        .join("acme-fixture/package.yml")
        .is_file());
}

/// An argument names the artifact, so nothing compares its package with the
/// one the declaration names, with `--expect` as without it. #2595 put a
/// comparison before the install for the declared location alone.
#[cfg(feature = "fetch")]
#[test]
fn an_argument_with_expect_installs_a_package_the_declaration_does_not_name() {
    let root = Root::scratch("vendor-argument-expect-other-package");
    let (artifact, record) = published_fixture(&root);
    let adopter = root.path().join("adopter");
    write(
        &adopter.join(package::CONSUMER),
        "taxonomy:\n  package: acme/typo\n  version: 4.2.0\ncorpus:\n  root: docs\n",
    );
    let artifact = artifact.to_str().expect("the path is UTF-8");
    let (code, stdout, stderr) = consumer_run(
        &adopter,
        &["taxonomy", "vendor", artifact, "--expect", &record.digest],
    );
    assert_eq!(code, Some(0), "{stdout}\n{stderr}");
    assert!(adopter
        .join(package::PACKAGES)
        .join("acme-fixture/package.yml")
        .is_file());
}

/// Every file under a directory with its bytes, by path from that directory.
#[cfg(feature = "fetch")]
fn tree_bytes(under: &Path) -> std::collections::BTreeMap<PathBuf, Vec<u8>> {
    fn walk(at: &Path, under: &Path, out: &mut std::collections::BTreeMap<PathBuf, Vec<u8>>) {
        let Ok(entries) = std::fs::read_dir(at) else {
            return;
        };
        for entry in entries {
            let path = entry.expect("the entry reads").path();
            if path.is_dir() {
                out.insert(
                    path.strip_prefix(under).expect("under").to_path_buf(),
                    Vec::new(),
                );
                walk(&path, under, out);
            } else {
                let bytes = std::fs::read(&path).expect("the file reads");
                out.insert(
                    path.strip_prefix(under).expect("under").to_path_buf(),
                    bytes,
                );
            }
        }
    }
    let mut out = std::collections::BTreeMap::new();
    walk(under, under, &mut out);
    out
}

/// `--expect` gives the digest, and the artifact at the declared location is of
/// another package than the declaration names. The digest is the caller's and
/// not the declaration's, so nothing says that these bytes are the ones this
/// repository wants: the run exits 1 before it writes anything (#2595).
#[cfg(feature = "fetch")]
#[test]
fn expect_over_a_declared_location_of_another_package_leaves_nothing() {
    let root = Root::scratch("vendor-expect-other-package");
    let (artifact, record) = published_fixture(&root);
    let expect = ["taxonomy", "vendor", "--expect", record.digest.as_str()];
    let refused = |adopter: &Path| {
        let (code, stdout, stderr) = consumer_run(adopter, &expect);
        assert_eq!(code, Some(1), "{stdout}\n{stderr}");
        for needle in ["acme/typo", "acme/fixture", "`taxonomy.package`"] {
            assert!(stderr.contains(needle), "no {needle}:\n{stderr}");
        }
        (stdout, stderr)
    };
    // Read after the tree, so that a run that wrote fails on what it wrote.
    let quiet = |(stdout, stderr): (String, String)| {
        assert!(!stderr.contains("is installed"), "{stderr}");
        assert!(!stdout.contains("vendored"), "{stdout}");
    };

    // No package folder before, and none after. The declaration states no
    // digest, which is where the run before #2595 wrote one.
    let adopter = root.path().join("adopter");
    let at = adopter.join(package::CONSUMER);
    let location = format!("{}/x.zip", serve_artifact(zipped(&artifact)));
    let declaration = format!(
        "taxonomy:\n  package: acme/typo\n  version: 4.2.0\n  location: {location}\ncorpus:\n  root: docs\n"
    );
    write(&at, &declaration);
    let printed = refused(&adopter);
    assert!(!adopter.join(package::PACKAGES).exists());
    assert_eq!(
        std::fs::read_to_string(&at).expect("the declaration reads"),
        declaration
    );
    quiet(printed);

    // A package folder that holds something keeps its file list and its bytes.
    let second = root.path().join("second");
    let at = second.join(package::CONSUMER);
    let location = format!("{}/x.zip", serve_artifact(zipped(&artifact)));
    let declaration = format!(
        "taxonomy:\n  package: acme/typo\n  version: 0.0.0\n  location: {location}\ncorpus:\n  root: docs\n"
    );
    write(&at, &declaration);
    let packages = second.join(package::PACKAGES);
    write(&packages.join("acme-other/keep.txt"), "kept\n");
    let before = tree_bytes(&packages);
    assert_eq!(before.len(), 2, "{before:?}");
    let printed = refused(&second);
    assert_eq!(tree_bytes(&packages), before);
    assert_eq!(
        std::fs::read_to_string(&at).expect("the declaration reads"),
        declaration
    );
    quiet(printed);

    // The declaration states the digest too. `--expect` still gave the one
    // this run holds the artifact to, so the run still writes nothing.
    let third = root.path().join("third");
    let at = third.join(package::CONSUMER);
    let location = format!("{}/x.zip", serve_artifact(zipped(&artifact)));
    let declaration = format!(
        "taxonomy:\n  package: acme/typo\n  version: 4.2.0\n  digest: {}\n  location: {location}\ncorpus:\n  root: docs\n",
        record.digest
    );
    write(&at, &declaration);
    let printed = refused(&third);
    assert!(!third.join(package::PACKAGES).exists());
    assert_eq!(
        std::fs::read_to_string(&at).expect("the declaration reads"),
        declaration
    );
    quiet(printed);
}

/// The help of `vendor` names each variable as `headwater-fetch` spells it.
/// The help holds the names as text, so that a binary built without the
/// `fetch` feature prints them, and this case is what ties the text to the
/// constants (#2595).
#[cfg(feature = "fetch")]
#[test]
fn the_help_of_vendor_names_the_variables_that_the_fetch_reads() {
    let root = Root::scratch("vendor-help-variables");
    std::fs::create_dir_all(root.path()).expect("the root is made");
    let (code, stdout, stderr) = consumer_run(root.path(), &["taxonomy", "vendor", "--help"]);
    assert_eq!(code, Some(0), "{stderr}");
    for name in [headwater_fetch::AUTHORIZATION, headwater_fetch::ORIGIN] {
        assert!(
            stdout.contains(&format!("`{name}`")),
            "no {name}:\n{stdout}"
        );
    }
}

/// An argument names the artifact and nothing gives a digest, over a
/// declaration that is there and does not read. The pin cannot be read, which
/// is not the same as a pin that is absent, so the refusal names the file and
/// its defect (#2595). It opens no connection, and the secret in the
/// declaration is on neither stream.
#[cfg(feature = "fetch")]
#[test]
fn an_argument_with_no_pin_names_the_defect_of_a_declaration_that_does_not_read() {
    let root = Root::scratch("vendor-unread-declaration-no-pin");
    let (artifact, record) = published_fixture(&root);
    let adopter = root.path().join("adopter");
    let at = adopter.join(package::CONSUMER);
    let declaration = format!(
        "taxonomy:\n  package: acme/fixture\n  version: 4.2.0\n  digest: {}\n  location: https://user:SECRETPW@example.invalid/x.zip\ncorpus:\n  root: docs\n",
        record.digest
    );
    write(&at, &declaration);
    let artifact = artifact.to_str().expect("the path is UTF-8");
    let (code, stdout, stderr) = consumer_run(&adopter, &["taxonomy", "vendor", artifact]);
    assert_eq!(code, Some(1), "{stdout}\n{stderr}");
    for needle in [
        package::CONSUMER,
        "`taxonomy.location`",
        "user information",
        "`--expect`",
    ] {
        assert!(stderr.contains(needle), "no {needle}:\n{stderr}");
    }
    assert_eq!(
        stderr.matches(package::CONSUMER).count(),
        1,
        "the file is named once:\n{stderr}"
    );
    assert!(!stderr.contains("nothing pins this artifact"), "{stderr}");
    assert!(!format!("{stdout}{stderr}").contains("SECRETPW"));
    assert!(!adopter.join(package::PACKAGES).exists());
    assert_eq!(
        std::fs::read_to_string(&at).expect("the declaration reads"),
        declaration
    );
}

/// An argument names the artifact, so `vendor` installs it over a declaration
/// that does not read, and it writes nothing there. With no argument the same
/// declaration is refused.
#[cfg(feature = "fetch")]
#[test]
fn an_argument_installs_over_a_declaration_that_does_not_read() {
    let root = Root::scratch("vendor-unread-declaration");
    let (artifact, record) = published_fixture(&root);
    let adopter = root.path().join("adopter");
    let at = adopter.join(package::CONSUMER);
    let declaration = "taxonomy:\n  package: acme/fixture\n  version: 4.2.0\n  location: file:///x.zip\ncorpus:\n  root: docs\n";
    write(&at, declaration);
    let expect = ["--expect", record.digest.as_str()];

    let (code, _stdout, stderr) =
        consumer_run(&adopter, &[&["taxonomy", "vendor"][..], &expect].concat());
    assert_eq!(code, Some(1), "{stderr}");
    assert!(stderr.contains("`taxonomy.location`"), "{stderr}");
    assert!(!adopter.join(package::PACKAGES).exists());

    let artifact = artifact.to_str().expect("the path is UTF-8");
    let (code, stdout, stderr) = consumer_run(
        &adopter,
        &[&["taxonomy", "vendor", artifact][..], &expect].concat(),
    );
    assert_eq!(code, Some(0), "{stdout}\n{stderr}");
    assert!(adopter
        .join(package::PACKAGES)
        .join("acme-fixture/package.yml")
        .is_file());
    assert_eq!(
        std::fs::read_to_string(&at).expect("the declaration reads"),
        declaration
    );
}
