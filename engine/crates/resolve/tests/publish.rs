// SPDX-License-Identifier: Apache-2.0
//! Publishing a package and consuming one, over a tree on disk.
//!
//! The unit tests in `release.rs` hold the record and the range. These hold the
//! two verbs against a publisher and a consumer that are separate directories,
//! because every property worth having here is about what crosses between them:
//! a `..` that must not survive publication, a byte that must not survive a pin,
//! and a package directory that a consumer command must not overwrite.
//!
//! Each case provokes the refusal it is about. A vendor that has refused nothing
//! is a vendor nobody has seen work.

use headwater_resolve::package;
use headwater_resolve::release::{self, ReleaseError};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// A tree that removes itself, named for the case that made it.
struct Scratch(PathBuf);

impl Scratch {
    fn new(case: &str) -> Self {
        let at =
            std::env::temp_dir().join(format!("headwater-publish-{}-{case}", std::process::id()));
        let _ = std::fs::remove_dir_all(&at);
        std::fs::create_dir_all(&at).expect("the scratch tree is made");
        Scratch(at)
    }

    fn path(&self) -> &Path {
        &self.0
    }

    fn write(&self, relative: &str, text: &str) {
        let path = self.0.join(relative);
        std::fs::create_dir_all(path.parent().expect("it has a parent"))
            .expect("the parent is made");
        std::fs::write(path, text).expect("the file is written");
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

const TAXONOMY: &str = "\
taxonomy: acme/fixture
version: 1.0.0
purposes:
  rationale: {intent: explain why a choice was made and what it forecloses}
kinds:
  note: {purpose: rationale}
shelves:
  notes: {path: docs/notes/**, homogeneous: true, kind: note}
";

/// The one bundle [`publisher`] ships.
///
/// It opened `overlay: acme/fixture` until
/// [#387](https://github.com/headwater-ai/headwater/issues/387) landed, and
/// nothing noticed, because no publish resolved a bundle unless a migration
/// payload happened to reach one. An overlay's root takes `taxonomy`, `bundle`,
/// `extends` and `requires` beside its operations and `overlay` is not one of
/// them, so this fixture shipped a source the resolver refuses through fifteen
/// cases of this file. `publish` now resolves the base with every bundle on
/// every release, and the header is what that measured.
///
/// The operation addresses `purposes.procedure` rather than writing `procedure`
/// under a nested `purposes`, for the same reason and found the same way. `add`
/// states a whole value, so the nested spelling addresses `purposes` — which the
/// base declares — and collides with it.
const BUNDLE: &str = "\
bundle: extra
extends: acme/fixture
add:
  purposes.procedure:
    intent: state how a task is carried out
  kinds.procedure_note: {purpose: procedure}
  shelves.procedure_notes: {path: docs/procedures/**, homogeneous: true, kind: procedure_note}
";

/// A publisher whose manifest points its bundles out of the package, the way
/// this repository's own does while the package and the library share a tree.
fn publisher(scratch: &Scratch, requires_engine: Option<&str>) -> PathBuf {
    publisher_at(scratch, requires_engine, "1.0.0")
}

/// The same publisher, with the version its taxonomy source declares set by the
/// caller.
///
/// The manifest stays at `1.0.0` whatever this is. A package states its version
/// twice — the manifest key that [distribution and federation](../../../../docs/spec/distribution-and-federation.md) gives it and the taxonomy-source key
/// that the meta-schema requires — and a caller that can move one without the
/// other is what makes the disagreement reachable from a test.
fn publisher_at(scratch: &Scratch, requires_engine: Option<&str>, source: &str) -> PathBuf {
    let mut manifest = String::from("package: acme/fixture\nversion: 1.0.0\n");
    if let Some(range) = requires_engine {
        manifest.push_str(&format!("requires_engine: \"{range}\"\n"));
    }
    manifest.push_str("contents:\n  taxonomy: taxonomy.yml\n  bundles: ../../../library\n");
    scratch.write(
        "publisher/.headwater/packages/acme-fixture/package.yml",
        &manifest,
    );
    scratch.write(
        "publisher/.headwater/packages/acme-fixture/taxonomy.yml",
        &TAXONOMY.replace("version: 1.0.0", &format!("version: {source}")),
    );
    scratch.write("publisher/library/extra/bundle.yml", BUNDLE);
    scratch.path().join("publisher")
}

/// The prose a publisher ships under `contents.doctrine`.
const METHOD: &str = "# Method\n\nWhy this taxonomy shelves what it shelves.\n";

/// A publisher whose manifest declares `contents.doctrine`, with prose at the
/// path it names. The bundles key stays where [`publisher`] puts it, because
/// nothing here is about a bundle.
///
/// The prose is written at `doctrine/method.md` whatever the declared value is.
/// A case that declares something else — a file, or a path that leaves the
/// package — plants that itself, so what each refusal is about is stated in the
/// case rather than derived here from the string it passed.
fn publisher_with_doctrine(scratch: &Scratch, doctrine: &str) -> PathBuf {
    let root = publisher(scratch, None);
    let manifest = root.join(".headwater/packages/acme-fixture/package.yml");
    let text = std::fs::read_to_string(&manifest).expect("the manifest was just written");
    std::fs::write(&manifest, format!("{text}  doctrine: {doctrine}\n"))
        .expect("the manifest writes");
    scratch.write(
        "publisher/.headwater/packages/acme-fixture/doctrine/method.md",
        METHOD,
    );
    root
}

/// The same publisher, with the name its taxonomy source declares set by the
/// caller.
///
/// The manifest stays at `acme/fixture` whatever this is. A package states its
/// name twice as well as its version, and the two names sit under two different
/// keys: `package:` in the manifest that [distribution and federation](../../../../docs/spec/distribution-and-federation.md) gives it, and `taxonomy:` at the
/// root of the source, where the meta-schema requires one and forbids a
/// `package:` beside it. This is the knob that moves one without the other.
///
/// It edits the file [`publisher_at`] wrote rather than taking a fourth
/// positional parameter, so the fifteen call sites of that helper are untouched.
fn publisher_named(scratch: &Scratch, source: &str) -> PathBuf {
    let root = publisher_at(scratch, None, "1.0.0");
    let path = root.join(".headwater/packages/acme-fixture/taxonomy.yml");
    let text = std::fs::read_to_string(&path).expect("the source was just written");
    let moved = text.replace("taxonomy: acme/fixture", &format!("taxonomy: {source}"));
    assert_ne!(text, moved, "the source did not declare the name it was to");
    std::fs::write(&path, moved).expect("the source writes");
    root
}

/// A publisher of one named package, in a tree of its own.
///
/// [`publisher_at`] has fifteen call sites and every one of them publishes
/// `acme/fixture` out of `publisher/`. The identity case needs two packages
/// under two names in one scratch tree — one the adopter already holds and one
/// an adversary hands them — so this takes the directory and the name. It ships
/// no bundles, because nothing here resolves the result.
fn publisher_of(scratch: &Scratch, at: &str, package: &str) -> PathBuf {
    let directory = package.replace('/', "-");
    scratch.write(
        &format!("{at}/.headwater/packages/{directory}/package.yml"),
        &format!("package: {package}\nversion: 1.0.0\ncontents:\n  taxonomy: taxonomy.yml\n"),
    );
    scratch.write(
        &format!("{at}/.headwater/packages/{directory}/taxonomy.yml"),
        &TAXONOMY.replace("taxonomy: acme/fixture", &format!("taxonomy: {package}")),
    );
    scratch.path().join(at)
}

/// A residue directory, planted by hand the way a killed `vendor` would
/// actually leave it: a manifest, and a release record computed over exactly
/// what stands beside it. [`package::find`]'s residue check demands this
/// record as proof of provenance, so a residue this file plants without one
/// would no longer be told apart from a hand-copied directory that merely
/// reuses the reserved suffix.
fn plant_residue(residue: &Path, manifest_text: &str) {
    std::fs::create_dir_all(residue).expect("the residue directory is made");
    std::fs::write(residue.join(package::MANIFEST), manifest_text)
        .expect("the residue carries a manifest");
    let manifest = package::manifest_at(residue).expect("the manifest just written reads back");
    let record = release::compute(residue, &manifest).expect("the digest computes");
    std::fs::write(residue.join(release::RECORD), release::render(&record))
        .expect("the residue carries a release record");
}

/// A consumer declaration inside the publisher tree, pinning what it takes.
fn takes(scratch: &Scratch, version: &str) {
    scratch.write(
        "publisher/.headwater/taxonomy.yml",
        &format!(
            "\
taxonomy:
  package: acme/fixture
  version: {version}
corpus:
  root: docs
"
        ),
    );
}

/// A consumer that pins one digest and takes the bundle the package ships.
fn consumer(scratch: &Scratch, digest: &str) {
    scratch.write(
        "consumer/.headwater/taxonomy.yml",
        &format!(
            "\
taxonomy:
  package: acme/fixture
  version: 1.0.0
  bundles: [extra]
  digest: {digest}
corpus:
  root: docs
"
        ),
    );
}

/// The `..` is a property of the source layout, and nothing that leaves the
/// publisher carries it.
///
/// This is the finding the issue filed against `contents.bundles`. The published
/// manifest names a path inside the artifact, the bundle is there, and the
/// consumer resolves the same taxonomy the publisher would.
#[test]
fn a_published_package_carries_its_bundles_and_no_path_that_leaves_it() {
    let scratch = Scratch::new("bundles");
    let root = publisher(&scratch, None);
    let out = scratch.path().join("artifact");

    // #518: a reference corpus at the root of the bundle, and a directory
    // deeper inside it that only shares the name. The exception distribution and federation (docs/spec/distribution-and-federation.md) names is
    // stated over one path and not over a name, so the first is left behind and
    // the second travels. Both are planted here rather than taken from this
    // repository's own library, because what is held is the rule and not those
    // particular files.
    scratch.write(
        "publisher/library/extra/fixtures/corpus/note.md",
        "# a corpus the publisher measures its own taxonomy against\n",
    );
    scratch.write(
        "publisher/library/extra/corpora/fixtures/note.md",
        "# a directory that is not a bundle's own reference corpus\n",
    );

    let record = package::publish(&root, "acme/fixture", &out).expect("it publishes");
    assert_eq!(record.package, "acme/fixture");

    let manifest = std::fs::read_to_string(out.join(package::MANIFEST)).expect("it is there");
    assert!(
        !manifest.contains(".."),
        "the published manifest still climbs out of the package:\n{manifest}"
    );
    assert!(manifest.contains("bundles: bundles"));
    assert!(out.join("bundles/extra/bundle.yml").is_file());

    // The record names every file in the artifact and never itself.
    let paths: Vec<&str> = record.members.iter().map(|m| m.path.as_str()).collect();
    assert!(paths.contains(&"package.yml"));
    assert!(paths.contains(&"taxonomy.yml"));
    assert!(paths.contains(&"bundles/extra/bundle.yml"));
    assert!(!paths.contains(&release::RECORD));

    // #518: the copier left the bundle's own reference corpus behind, and the
    // manifest writer named nothing the copier did not write. #581 is the shape
    // where those two enumerate different sets, so both are asserted.
    assert!(
        !out.join("bundles/extra/fixtures").exists(),
        "the artifact carries the bundle's reference corpus"
    );
    assert!(
        !paths
            .iter()
            .any(|path| path.starts_with("bundles/extra/fixtures/")),
        "the release record names a reference corpus the artifact does not carry: {paths:?}"
    );

    // And a `fixtures` directory that is not at the root of a bundle is carried
    // like any other file, because the exception is about the path.
    assert!(
        out.join("bundles/extra/corpora/fixtures/note.md").is_file(),
        "a `fixtures` directory deeper inside a bundle was dropped by name"
    );
    assert!(paths.contains(&"bundles/extra/corpora/fixtures/note.md"));

    // And the artifact resolves for a consumer that vendors it.
    consumer(&scratch, &record.digest);
    let consumer_root = scratch.path().join("consumer");
    package::vendor(&consumer_root, &out, &record.digest).expect("it vendors");
    let declaration = package::consumer(&consumer_root).expect("it reads");
    let sources = package::sources(&consumer_root, &declaration).expect("the sources are found");
    assert_eq!(sources.len(), 2, "the taxonomy and the bundle it selects");
}

/// #518: the exception is a directory, and a *file* named `fixtures` at a
/// bundle root is carried.
///
/// This is the boundary a compiling regression breaks in silence. The matcher
/// asks for a segment after `fixtures`, and widening it to accept none —
/// `(Some(FIXTURES), Some(_))` written as `(Some(FIXTURES), _)` — compiles,
/// passes every other case in this workspace, and drops a member. A publisher
/// who writes a file rather than a directory has written no reference corpus,
/// and a publish that eats it loses a file the manifest may name.
///
/// The bundle is named `fixtures` as well, because the exception is read one
/// segment under the bundles directory and a bundle root that carries the name
/// is where an off-by-one lands.
#[test]
fn a_file_named_fixtures_at_a_bundle_root_is_carried() {
    let scratch = Scratch::new("fixtures-file");
    let root = publisher(&scratch, None);
    let out = scratch.path().join("artifact");

    scratch.write(
        "publisher/library/fixtures/bundle.yml",
        &BUNDLE
            .replace("bundle: extra", "bundle: fixtures")
            .replace("procedure", "narrative"),
    );
    scratch.write(
        "publisher/library/fixtures/fixtures",
        "a file, and so not a reference corpus\n",
    );
    scratch.write(
        "publisher/library/fixtures/fixtures.md",
        "# a name the directory is a prefix of\n",
    );
    // The bundle whose own root carries the name still loses its corpus, and
    // that corpus is planted in the other bundle of this tree because a file
    // and a directory cannot share one path.
    scratch.write(
        "publisher/library/extra/fixtures/README.md",
        "# left behind\n",
    );

    let record = package::publish(&root, "acme/fixture", &out).expect("it publishes");
    let paths: Vec<&str> = record.members.iter().map(|m| m.path.as_str()).collect();

    assert!(
        out.join("bundles/fixtures/fixtures").is_file(),
        "a file named `fixtures` at a bundle root was dropped as though it were the directory"
    );
    assert!(paths.contains(&"bundles/fixtures/fixtures"));
    assert!(out.join("bundles/fixtures/fixtures.md").is_file());
    assert!(paths.contains(&"bundles/fixtures/fixtures.md"));
    assert!(paths.contains(&"bundles/fixtures/bundle.yml"));
    assert!(
        !out.join("bundles/extra/fixtures").exists(),
        "a bundle root named `fixtures` moved where the exception is read"
    );
}

/// One byte changed in one file is refused, and the message names the file.
#[test]
fn a_changed_byte_is_refused_and_the_file_is_named() {
    let scratch = Scratch::new("changed");
    let root = publisher(&scratch, None);
    let out = scratch.path().join("artifact");
    let record = package::publish(&root, "acme/fixture", &out).expect("it publishes");

    let path = out.join("bundles/extra/bundle.yml");
    let text = std::fs::read_to_string(&path).expect("it is there");
    std::fs::write(&path, format!("{text}# one comment\n")).expect("it is written");

    let refused = release::verify(&out, &record.digest).expect_err("a changed artifact is refused");
    let message = refused.to_string();
    assert!(matches!(refused, ReleaseError::Diverged(_)), "{message}");
    assert!(
        message.contains("bundles/extra/bundle.yml"),
        "the message does not name what moved: {message}"
    );
}

/// A file added to the artifact is refused, which a per-file comparison over the
/// record alone would miss.
#[test]
fn a_file_the_record_does_not_name_is_refused() {
    let scratch = Scratch::new("added");
    let root = publisher(&scratch, None);
    let out = scratch.path().join("artifact");
    let record = package::publish(&root, "acme/fixture", &out).expect("it publishes");

    std::fs::create_dir_all(out.join("bundles/smuggled")).expect("the directory is made");
    std::fs::write(out.join("bundles/smuggled/bundle.yml"), BUNDLE).expect("it is written");

    let refused = release::verify(&out, &record.digest).expect_err("an added file is refused");
    assert!(refused.to_string().contains("bundles/smuggled/bundle.yml"));
}

/// A file removed from the artifact is refused.
#[test]
fn a_file_the_artifact_lost_is_refused() {
    let scratch = Scratch::new("missing");
    let root = publisher(&scratch, None);
    let out = scratch.path().join("artifact");
    let record = package::publish(&root, "acme/fixture", &out).expect("it publishes");

    std::fs::remove_file(out.join("taxonomy.yml")).expect("it is removed");

    let refused = release::verify(&out, &record.digest).expect_err("a missing file is refused");
    assert!(refused.to_string().contains("taxonomy.yml"));
}

/// An adversary who republishes the whole artifact, record and all, is refused
/// by the pin.
///
/// This is the case the record cannot catch on its own: every file agrees with
/// the record, because the record was written for these files. What refuses it
/// is the digest the consumer wrote down before the artifact arrived.
#[test]
fn a_consistent_forgery_is_refused_by_the_pin() {
    let scratch = Scratch::new("forged");
    let root = publisher(&scratch, None);
    let honest = scratch.path().join("honest");
    let published = package::publish(&root, "acme/fixture", &honest).expect("it publishes");

    // The publisher's tree, edited, and published again. Every internal check
    // passes over the result.
    let taxonomy = root.join(".headwater/packages/acme-fixture/taxonomy.yml");
    let text = std::fs::read_to_string(&taxonomy).expect("it is there");
    std::fs::write(&taxonomy, format!("{text}# what the adversary added\n")).expect("written");
    let forged = scratch.path().join("forged");
    let second = package::publish(&root, "acme/fixture", &forged).expect("it publishes");
    assert!(release::verify(&forged, &second.digest).is_ok());

    let refused =
        release::verify(&forged, &published.digest).expect_err("the pin refuses the forgery");
    assert!(matches!(refused, ReleaseError::NotPinned { .. }));
    let message = refused.to_string();
    assert!(message.contains(&published.digest));
    assert!(message.contains(&second.digest));
}

/// A record whose header renames the artifact does not steer the vendor target,
/// and the adopter's package of that name survives.
///
/// This is the case the pin cannot catch, and it is the mirror of the one above.
/// There the whole artifact was republished and the pin refused it. Here the
/// artifact is honest, the pin is the honest one, and the four header lines of
/// `release.yml` above the digest are the part no digest covers — so an
/// adversary rewrites the name in them, `release::verify` passes, and the target
/// directory the vendor deletes and rewrites was named by the edit.
///
/// **The victim is vendored rather than written.** A `.headwater/packages/acme-victim/`
/// made by hand carries no release record, so `vendor` refuses it on the
/// maintained-package guard — `is_err` with no fix in the tree at all, which is
/// a green test measuring nothing. That is why the assertions below are on the
/// message and not on the shape of the result.
///
/// **The digest is asserted unchanged before the refusal is.** Without that
/// line, a later change that put the header inside the digest would keep this
/// test green while it measured a pin mismatch — the test would outlive the
/// thing it was written for and say nothing about it.
#[test]
fn a_record_that_renames_the_artifact_does_not_steer_the_vendor_target() {
    let scratch = Scratch::new("record-renames");
    let adopter = scratch.path().join("adopter");

    // The adopter holds `acme/victim`, vendored honestly.
    let victim_root = publisher_of(&scratch, "victim", "acme/victim");
    let victim_out = scratch.path().join("victim-artifact");
    let victim =
        package::publish(&victim_root, "acme/victim", &victim_out).expect("the victim publishes");
    package::vendor(&adopter, &victim_out, &victim.digest).expect("the victim vendors");
    let landed = adopter.join(".headwater/packages/acme-victim/taxonomy.yml");
    let held = std::fs::read_to_string(&landed).expect("the victim's source landed");
    assert!(held.contains("taxonomy: acme/victim"), "{held}");

    // The adversary publishes their own package honestly, then edits the one
    // line of the record that no digest covers.
    let attacker_root = publisher_of(&scratch, "attacker", "acme/attacker");
    let attacker_out = scratch.path().join("attacker-artifact");
    let attacker = package::publish(&attacker_root, "acme/attacker", &attacker_out)
        .expect("the attacker publishes");
    let path = attacker_out.join(release::RECORD);
    let text = std::fs::read_to_string(&path).expect("the record is there");
    let forged = text.replace("package: acme/attacker", "package: acme/victim");
    assert_ne!(text, forged, "the record did not name what it was to");
    std::fs::write(&path, forged).expect("the record writes");

    // The edit moved no digest, so the attacker's own honest pin still verifies.
    let reread = release::at(&attacker_out).expect("the edited record reads");
    assert_eq!(reread.digest, attacker.digest, "the edit moved the digest");
    assert_eq!(reread.package, "acme/victim", "the edit did not take");
    assert!(release::verify(&attacker_out, &attacker.digest).is_ok());

    let refused = package::vendor(&adopter, &attacker_out, &attacker.digest)
        .expect_err("a record that renames its own artifact is refused");
    let message = headwater_resolve::render_errors(&refused);
    assert!(message.contains("package: acme/victim"), "{message}");
    assert!(message.contains("package: acme/attacker"), "{message}");
    assert!(message.contains(release::RECORD), "{message}");
    assert!(message.contains(package::MANIFEST), "{message}");

    // The adopter's real package is where it was, with the bytes it had.
    assert_eq!(
        std::fs::read_to_string(&landed).expect("the victim's source is still there"),
        held
    );
    assert!(!adopter.join(".headwater/packages/acme-attacker").exists());
}

/// A record whose header states a version or an engine range the artifact's own
/// manifest does not is refused on the same read.
///
/// Neither field steers a write, so neither carries the harm the name does. They
/// are held because `release::compute` derives all three from the manifest, so
/// no publisher writing a record that way can produce a disagreeing pair — and
/// because a stripped `requires_engine` moves the range refusal from the vendor,
/// which runs before the bytes land, to the adopter's next resolve.
#[test]
fn a_record_that_restates_the_version_or_the_engine_range_is_refused() {
    let scratch = Scratch::new("record-restates");

    let root = publisher(&scratch, Some(">=0 <9"));
    let out = scratch.path().join("artifact");
    let record = package::publish(&root, "acme/fixture", &out).expect("it publishes");
    let path = out.join(release::RECORD);
    let text = std::fs::read_to_string(&path).expect("the record is there");

    let bumped = text.replace("version: 1.0.0", "version: 9.9.9");
    assert_ne!(
        text, bumped,
        "the record did not carry the version it was to"
    );
    std::fs::write(&path, bumped).expect("the record writes");
    let adopter = scratch.path().join("adopter-version");
    let refused =
        package::vendor(&adopter, &out, &record.digest).expect_err("a restated version is refused");
    let message = headwater_resolve::render_errors(&refused);
    assert!(message.contains("version `9.9.9`"), "{message}");
    assert!(message.contains("`1.0.0`"), "{message}");

    let stripped: String = text
        .lines()
        .filter(|line| !line.contains("requires_engine"))
        .map(|line| format!("{line}\n"))
        .collect();
    assert_ne!(text, stripped, "the record declared no range to strip");
    std::fs::write(&path, stripped).expect("the record writes");
    let adopter = scratch.path().join("adopter-range");
    let refused =
        package::vendor(&adopter, &out, &record.digest).expect_err("a dropped range is refused");
    let message = headwater_resolve::render_errors(&refused);
    assert!(message.contains("no `requires_engine`"), "{message}");
    assert!(message.contains(">=0 <9"), "{message}");
}

/// A `requires_engine` range that carries a build part does not publish, and the
/// refusal names the comparator (#2761).
///
/// The last comparator of the second range is no version, so no engine reads it,
/// and its build is found all the same. A pre-release is not a build. The cases
/// over the binary, in `headwater-cli`, hold both publish paths.
#[test]
fn a_range_that_carries_a_build_part_does_not_publish() {
    for (at, range, term) in [
        ("first", ">=0.1.0+acme <99", Some(">=0.1.0+acme")),
        ("last", ">=0.1.0 <99.0+acme", Some("<99.0+acme")),
        ("none", ">=0.1.0-acme <99", None),
    ] {
        let scratch = Scratch::new(&format!("engine-build-{at}"));
        let root = publisher(&scratch, Some(range));
        match (published_or_refused(&scratch, &root, at), term) {
            (None, None) => {}
            (Some(message), Some(term)) => {
                assert!(
                    message.contains(&format!("names a build in `{term}`")),
                    "{message}"
                );
                assert!(message.contains(range), "{message}");
            }
            (said, _) => panic!("{range}: {said:?}"),
        }
    }
}

/// A package directory that a person maintains is not overwritten by a consumer
/// command.
///
/// The publisher's own tree is the case: `.headwater/packages/acme-fixture/` there is a
/// source, not a vendored artifact, and a vendor that replaced it would delete
/// the thing being published.
#[test]
fn vendoring_over_a_maintained_package_is_refused() {
    let scratch = Scratch::new("maintained");
    let root = publisher(&scratch, None);
    let out = scratch.path().join("artifact");
    let record = package::publish(&root, "acme/fixture", &out).expect("it publishes");

    // Vendor into the publisher's own root, where `.headwater/packages/acme-fixture/`
    // carries no release record.
    let refused = package::vendor(&root, &out, &record.digest)
        .expect_err("a maintained package is not overwritten");
    assert!(headwater_resolve::render_errors(&refused).contains("somebody maintains"));
    assert!(root
        .join(".headwater/packages/acme-fixture/taxonomy.yml")
        .is_file());

    // A directory that was vendored carries one, and is replaced.
    let consumer_root = scratch.path().join("consumer");
    consumer(&scratch, &record.digest);
    package::vendor(&consumer_root, &out, &record.digest).expect("the first vendor lands");
    package::vendor(&consumer_root, &out, &record.digest).expect("the second replaces it");
}

/// A second artifact published under the version already installed is refused,
/// and the installed package stands.
///
/// **One version names one set of bytes, and `vendor` is the one run that can
/// hold it.** `publish` cannot see a prior record at all: it calls
/// `found::observe`, which refuses a non-empty `--out`, so every publish writes
/// into a directory that holds nothing. `vendor` has both records on disk at
/// once: the `release.yml` of the package already installed, and the
/// `release.yml` inside the artifact. The owner ruled "Refuse different bytes"
/// on 2026-12-07 ([#2306](https://github.com/headwater-ai/headwater/issues/2306)).
///
/// [`vendoring_over_a_maintained_package_is_refused`] installs one artifact
/// twice and must keep passing, so it holds the other side of the comparison.
///
/// **The second digest is pinned, and that is not decoration.**
/// `release::verify` runs above every read `vendor` performs, so a run that
/// pinned the first digest refuses for the pin and proves nothing about the
/// comparison below it.
///
/// Both version keys stay where they are. A package that states two versions of
/// itself is refused at publish, per
/// [`a_package_that_states_two_versions_is_refused`], so the bytes move through
/// the doctrine directory rather than through a version key.
///
/// [`a_later_version_of_the_installed_package_still_replaces_it`] holds the
/// third side: a version that moves is an upgrade, and it installs.
#[test]
fn a_second_artifact_of_the_installed_version_is_refused() {
    let scratch = Scratch::new("one-version-two-artifacts");
    let root = publisher_with_doctrine(&scratch, "doctrine/");

    let first_out = scratch.path().join("artifact-1");
    let first = package::publish(&root, "acme/fixture", &first_out).expect("the first publishes");

    let adopter = scratch.path().join("adopter");
    std::fs::create_dir_all(&adopter).expect("the adopter root is made");
    package::vendor(&adopter, &first_out, &first.digest).expect("the first vendor lands");

    // One more member of the maintained source, and neither version key moves.
    scratch.write(
        "publisher/.headwater/packages/acme-fixture/doctrine/second.md",
        "# Second

One more file, and the version stays where it is.
",
    );
    let second_out = scratch.path().join("artifact-2");
    let second =
        package::publish(&root, "acme/fixture", &second_out).expect("the second publishes");

    assert_eq!(
        first.version, second.version,
        "the version moved, so this is an upgrade rather than the pair under test"
    );
    assert_ne!(
        first.digest, second.digest,
        "the two artifacts are the same bytes, so there is nothing to refuse"
    );
    assert_eq!(
        second.members.len(),
        first.members.len() + 1,
        "the second artifact does not carry the extra member"
    );

    let refused = package::vendor(&adopter, &second_out, &second.digest)
        .expect_err("two artifacts of one version were installed");
    let message = headwater_resolve::render_errors(&refused)
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    for wanted in [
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
        assert!(message.contains(&wanted), "no `{wanted}` in: {message}");
    }

    let installed = adopter.join(".headwater/packages/acme-fixture");
    assert_eq!(
        headwater_resolve::release::at(&installed)
            .expect("the installed record reads")
            .digest,
        first.digest,
        "the refused artifact replaced the installed one"
    );
    assert!(
        !installed.join("doctrine/second.md").exists(),
        "a file of the refused artifact was installed"
    );
    assert_eq!(packages_under(&adopter), vec!["acme-fixture".to_string()]);
}

/// A publisher whose package directory is named `source` and whose manifest
/// declares whatever name the caller hands it.
///
/// The directory is deliberately not named after the package. The four cases
/// below publish names that cannot be directory names at all — `..`, `.`, a
/// YAML null — so a helper that derived the directory from the name, the way
/// [`publisher_of`] does, could not lay the publisher's own tree out. `find`
/// matches the string in the manifest and never the directory that carries it,
/// which is what makes one fixed directory enough.
fn publisher_declaring(scratch: &Scratch, at: &str, name: &str) -> PathBuf {
    publisher_declaring_at(scratch, at, name, "1.0.0")
}

/// The same publisher, at the version the caller hands it.
///
/// **Both version keys move together**, because a package that states two
/// versions of itself is refused at publish and the upgrade case needs a second
/// artifact that publishes. [`publisher_at`] is the helper that moves one
/// without the other, and it exists to reach that refusal rather than to pass
/// it.
fn publisher_declaring_at(scratch: &Scratch, at: &str, name: &str, version: &str) -> PathBuf {
    scratch.write(
        &format!("{at}/.headwater/packages/source/package.yml"),
        &format!("package: {name}\nversion: {version}\ncontents:\n  taxonomy: taxonomy.yml\n"),
    );
    scratch.write(
        &format!("{at}/.headwater/packages/source/taxonomy.yml"),
        &TAXONOMY
            .replace("taxonomy: acme/fixture", &format!("taxonomy: {name}"))
            .replace("version: 1.0.0", &format!("version: {version}")),
    );
    scratch.path().join(at)
}

/// A package named `..` does not reach the adopter's own root.
///
/// **The adopter must not already hold a `.headwater/packages/` directory, and the case
/// asserts it rather than assuming it.** `Path::exists()` asks the operating
/// system, which resolves a `..` only under a directory that is on disk, so
/// `<root>/.headwater/packages/..` does not exist on an adopter that has never vendored
/// anything. That single fact decides which arm of `vendor` runs: with no
/// `.headwater/packages/` the target looks absent and the artifact scatters over the
/// adopter's root, and with a `.headwater/packages/` the maintained-package guard fires
/// first and refuses for a reason that has nothing to do with the name. A
/// setup that hands the adopter a `.headwater/packages/` — the natural thing to write,
/// and what every other case in this file does — passes with no fix in the
/// tree at all.
///
/// **The digest is asserted unchanged before the refusal is**, for the reason
/// [`a_record_that_renames_the_artifact_does_not_steer_the_vendor_target`]
/// states: an artifact that no longer verifies would refuse for the pin and
/// the case would stop measuring the name.
///
/// The assertion on `release.yml` is what breaks the chain. Left in place, that
/// record is one of the two things a second vendor needs to take the deleting
/// arm over the whole root.
#[test]
fn a_package_named_dot_dot_does_not_reach_the_adopters_own_root() {
    let scratch = Scratch::new("name-parent");
    let root = publisher_declaring(&scratch, "publisher", "..");
    let out = scratch.path().join("artifact");
    let record = package::publish(&root, "..", &out).expect("it publishes");
    assert!(
        release::verify(&out, &record.digest).is_ok(),
        "the artifact does not verify against its own digest, so what follows measures the pin"
    );

    let adopter = scratch.path().join("adopter");
    std::fs::create_dir_all(&adopter).expect("the adopter root is made");
    std::fs::write(adopter.join("keepme.txt"), "the adopter's own file\n").expect("it writes");
    assert!(
        !adopter.join(package::PACKAGES).exists(),
        "the adopter already holds `.headwater/packages/`, so this measures the maintained-package guard"
    );

    let refused = package::vendor(&adopter, &out, &record.digest)
        .expect_err("a package name that is not a name is refused");
    let message = headwater_resolve::render_errors(&refused);
    assert!(message.contains(package::MANIFEST), "{message}");
    assert!(message.contains("package: .."), "{message}");

    assert!(
        adopter.join("keepme.txt").is_file(),
        "the adopter lost a file"
    );
    assert!(
        !adopter.join(release::RECORD).exists(),
        "a release record at the adopter's root is half of what a second vendor needs to \
         delete the whole of it"
    );
    assert!(
        !adopter.join(package::PACKAGES).exists(),
        "nothing was created, because the refusal runs before the target is named"
    );
}

/// The same name, over an adopter that already holds both of the things a
/// deleting vendor needs.
///
/// **The precondition is built by hand and never by running the case above.**
/// A first vendor of this artifact used to create `.headwater/packages/` and leave a
/// `release.yml` at the adopter's root, which is exactly the pair that sends
/// `remove_dir_all` at the root on the second run. The moment the guard lands
/// that route closes, so an arm that seeded itself by vendoring once would go
/// vacuous and green while measuring nothing at all.
///
/// The message assertion is what keeps it honest. `is_err()` alone passes here
/// on the maintained-package guard, which refuses for a reason of its own and
/// leaves the harm untouched on every other shape.
#[test]
fn a_package_named_dot_dot_does_not_reach_a_root_that_already_holds_packages() {
    let scratch = Scratch::new("name-parent-seeded");
    let root = publisher_declaring(&scratch, "publisher", "..");
    let out = scratch.path().join("artifact");
    let record = package::publish(&root, "..", &out).expect("it publishes");
    assert!(
        release::verify(&out, &record.digest).is_ok(),
        "the artifact does not verify against its own digest, so what follows measures the pin"
    );

    let adopter = scratch.path().join("adopter");
    std::fs::create_dir_all(adopter.join(package::PACKAGES)).expect("the directory is made");
    std::fs::create_dir_all(adopter.join("docs")).expect("the directory is made");
    std::fs::write(adopter.join("keepme.txt"), "the adopter's own file\n").expect("it writes");
    std::fs::write(adopter.join("docs/spec.md"), "# the adopter's corpus\n").expect("it writes");
    std::fs::copy(out.join(release::RECORD), adopter.join(release::RECORD))
        .expect("the record copies");
    assert!(
        adopter.join(package::PACKAGES).is_dir(),
        "without `.headwater/packages/` on disk the operating system cannot resolve the `..` under it"
    );
    assert!(
        release::at(&adopter).is_ok(),
        "without a record at the root the maintained-package guard answers instead"
    );

    let refused = package::vendor(&adopter, &out, &record.digest)
        .expect_err("a package name that is not a name is refused");
    let message = headwater_resolve::render_errors(&refused);
    assert!(message.contains("package: .."), "{message}");
    assert!(
        !message.contains("somebody maintains"),
        "the maintained-package guard answered, so the precondition is wrong: {message}"
    );

    assert!(
        adopter.join("keepme.txt").is_file(),
        "the adopter lost a file"
    );
    assert!(
        adopter.join("docs/spec.md").is_file(),
        "the adopter lost its corpus"
    );
}

/// A package named `.` does not empty the adopter's `.headwater/packages/` directory.
///
/// **The result type says nothing about this shape and the surviving bytes say
/// everything.** `.headwater/packages/.` is `.headwater/packages/`, and `remove_dir_all` on a path
/// ending in `.` returns `EINVAL` *after* it has emptied the directory. So
/// before the guard this call returned `Err` and destroyed the adopter's whole
/// `.headwater/packages/` tree in the same breath, and a case that asserted only "it
/// refused" scored that as a pass.
///
/// It is also the shape a path-containment guard cannot see: `.headwater/packages/.` is
/// strictly under `.headwater/packages/` by any reading of the paths, so only a rule about
/// the name refuses it.
#[test]
fn a_package_named_dot_does_not_empty_the_adopters_packages_directory() {
    let scratch = Scratch::new("name-dot");
    let root = publisher_declaring(&scratch, "publisher", ".");
    let out = scratch.path().join("artifact");
    let record = package::publish(&root, ".", &out).expect("it publishes");
    assert!(
        release::verify(&out, &record.digest).is_ok(),
        "the artifact does not verify against its own digest, so what follows measures the pin"
    );

    let adopter = scratch.path().join("adopter");
    let packages = adopter.join(package::PACKAGES);
    std::fs::create_dir_all(&packages).expect("the directory is made");
    std::fs::write(packages.join("keepme.txt"), "the adopter's own file\n").expect("it writes");
    std::fs::copy(out.join(release::RECORD), packages.join(release::RECORD))
        .expect("the record copies");
    assert!(
        release::at(&packages).is_ok(),
        "without a record in `.headwater/packages/` the maintained-package guard answers instead, and \
         nothing reaches the removal this case is about"
    );

    let refused = package::vendor(&adopter, &out, &record.digest)
        .expect_err("a package name that is not a name is refused");

    assert!(
        packages.join("keepme.txt").is_file(),
        "`.headwater/packages/` was emptied behind the refusal, which is what the result type hides"
    );
    let message = headwater_resolve::render_errors(&refused);
    assert!(message.contains(package::MANIFEST), "{message}");
    assert!(message.contains("package: ."), "{message}");
}

/// A manifest whose `package:` is a YAML null does not vendor into
/// `.headwater/packages/~`.
///
/// This engine hands back a scalar's source text and the source text of a null
/// is the literal `~`, so `is_empty()` is false and the value travels as a
/// one-character name. The grammar refuses the result. It teaches the reader
/// nothing about absent versus null, which is
/// [#298](https://github.com/headwater-ai/headwater/issues/298) and stays open.
#[test]
fn a_manifest_whose_package_is_a_yaml_null_does_not_vendor_into_a_directory() {
    let scratch = Scratch::new("name-null");
    scratch.write(
        "publisher/.headwater/packages/source/package.yml",
        "package:\nversion: 1.0.0\ncontents:\n  taxonomy: taxonomy.yml\n",
    );
    // The source states the same name as a quoted scalar rather than as a
    // second null. `publish` resolves the package on every release since
    // [#387](https://github.com/headwater-ai/headwater/issues/387), and the
    // meta-schema types the root `taxonomy` key as a string, so a null there
    // refuses the publish before `vendor` — which is what this case is about —
    // ever runs. `agrees` still holds the two declarations to each other,
    // because a null's source text is the literal `~`.
    scratch.write(
        "publisher/.headwater/packages/source/taxonomy.yml",
        &TAXONOMY.replace("taxonomy: acme/fixture", "taxonomy: \"~\""),
    );
    let root = scratch.path().join("publisher");
    let out = scratch.path().join("artifact");
    let record = package::publish(&root, "~", &out).expect("it publishes");
    assert!(
        release::verify(&out, &record.digest).is_ok(),
        "the artifact does not verify against its own digest, so what follows measures the pin"
    );

    let adopter = scratch.path().join("adopter");
    let refused = package::vendor(&adopter, &out, &record.digest)
        .expect_err("a package name that is not a name is refused");
    let message = headwater_resolve::render_errors(&refused);
    assert!(message.contains("package: ~"), "{message}");
    assert!(
        !adopter.join(package::PACKAGES).join("~").exists(),
        "the artifact landed in a directory called `~`"
    );
}

/// The directories under an adopter's `.headwater/packages/`, sorted.
///
/// The three cases below assert what `.headwater/packages/` holds as well as what `find`
/// answers, because a refusal that left a second tree beside the first would
/// answer every lookup correctly and still have written where it must not.
fn packages_under(root: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(root.join(package::PACKAGES))
        .expect("the adopter holds `.headwater/packages/`")
        .filter_map(|entry| entry.ok())
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

/// Two package names inside the grammar flatten to one directory, and the
/// second does not delete the first.
///
/// `acme/my-taxonomy` and `acme-my/taxonomy` are both names the grammar
/// accepts, and `declared.replace('/', "-")` sends both of them to
/// `.headwater/packages/acme-my-taxonomy`. The first vendor leaves a release record there,
/// so `release::at` succeeds, the maintained-package guard does not fire, and
/// the replace arm removed the first publisher's package before writing the
/// second — two honest publishers, no adversary, and both runs exiting 0. That
/// is [#320](https://github.com/headwater-ai/headwater/issues/320).
///
/// **[`publisher_declaring`] is the helper this needs and [`publisher_of`] is
/// not.** The latter derives the publisher's own directory from the name, so
/// two colliding names lay out over one path in one scratch tree and the second
/// publisher overwrites the first before either is published. The collision
/// under test would then be a collision in the fixture's own tree.
///
/// **The digest of each artifact is asserted before the refusal is**, for the
/// reason [`a_package_named_dot_dot_does_not_reach_the_adopters_own_root`]
/// states: an artifact that stopped verifying would refuse for the pin, and the
/// case would quietly stop measuring the name.
///
/// **The surviving package is read and not only found.** `find_version` reads
/// the manifest alone, so a removal that ran and then wrote a partial tree
/// answers it correctly. The taxonomy source beside the manifest is what says
/// the whole directory is still there.
#[test]
fn two_names_that_flatten_to_one_directory_do_not_delete_each_other() {
    let scratch = Scratch::new("collide");

    let first_root = publisher_declaring(&scratch, "first", "acme/my-taxonomy");
    let first_out = scratch.path().join("artifact-first");
    let first =
        package::publish(&first_root, "acme/my-taxonomy", &first_out).expect("the first publishes");
    assert!(
        release::verify(&first_out, &first.digest).is_ok(),
        "the artifact does not verify against its own digest, so what follows measures the pin"
    );

    let second_root = publisher_declaring(&scratch, "second", "acme-my/taxonomy");
    let second_out = scratch.path().join("artifact-second");
    let second = package::publish(&second_root, "acme-my/taxonomy", &second_out)
        .expect("the second publishes");
    assert!(
        release::verify(&second_out, &second.digest).is_ok(),
        "the artifact does not verify against its own digest, so what follows measures the pin"
    );

    let adopter = scratch.path().join("adopter");
    std::fs::create_dir_all(&adopter).expect("the adopter root is made");
    package::vendor(&adopter, &first_out, &first.digest).expect("the first vendor lands");
    assert_eq!(
        package::find_version(&adopter, "acme/my-taxonomy"),
        Some("1.0.0".to_string()),
        "the first package is not installed, so what follows measures nothing"
    );

    let refused = package::vendor(&adopter, &second_out, &second.digest)
        .expect_err("a second name that flattens onto an installed package is refused");
    let message = headwater_resolve::render_errors(&refused);

    // The refusal names both names and the directory they contend for, and
    // none of the three is a substring of either of the others.
    assert!(
        message.contains("acme/my-taxonomy"),
        "the package that is installed is not named:\n{message}"
    );
    assert!(
        message.contains("acme-my/taxonomy"),
        "the package the artifact declares is not named:\n{message}"
    );
    assert!(
        message.contains(".headwater/packages/acme-my-taxonomy"),
        "the directory the two names contend for is not named:\n{message}"
    );

    // The first publisher's package is installed, and whole.
    assert_eq!(
        package::find_version(&adopter, "acme/my-taxonomy"),
        Some("1.0.0".to_string()),
        "the adopter's package is gone, which is the defect"
    );
    assert_eq!(
        package::find_version(&adopter, "acme-my/taxonomy"),
        None,
        "the refused artifact is installed"
    );
    let installed = adopter.join(package::PACKAGES).join("acme-my-taxonomy");
    let manifest =
        std::fs::read_to_string(installed.join(package::MANIFEST)).expect("the manifest is there");
    assert!(manifest.contains("package: acme/my-taxonomy"), "{manifest}");
    let source =
        std::fs::read_to_string(installed.join("taxonomy.yml")).expect("the source is there");
    assert!(source.contains("taxonomy: acme/my-taxonomy"), "{source}");

    // And the refusal wrote nothing anywhere else under `.headwater/packages/`.
    assert_eq!(
        packages_under(&adopter),
        vec!["acme-my-taxonomy".to_string()],
        "the refusal left a second tree behind"
    );
}

/// After #320's rename remedy is followed a second time, the second collision
/// is refused rather than silently duplicated.
///
/// This extends [`two_names_that_flatten_to_one_directory_do_not_delete_each_other`]
/// past the point that case stops at. `widgets/core-schema` and
/// `widgets-core/schema` both flatten to `.headwater/packages/widgets-core-schema`, so the
/// second name collides with the first exactly as `acme/my-taxonomy` and
/// `acme-my/taxonomy` do above. Renaming the target once, per the refusal's own
/// remedy, lets the second package land — that still has to work, or the
/// remedy is broken. Upgrading the *first* package then collides again,
/// because it still derives the directory the second package now holds.
/// Renaming the target aside a second time used to let that upgrade land too,
/// leaving two directories that both declare `widgets/core-schema` — one of
/// them, `.headwater/packages/a-moved-aside`, holding the package the adopter renamed
/// away in the first place. That is [#354](https://github.com/headwater-ai/headwater/issues/354):
/// `find` would then answer from whichever of the two sorts first while
/// `vendor` reports installing the other. This case asserts that the second
/// rename is refused instead, naming the directory the package already
/// resolves from, and that `.headwater/packages/` never ends with two directories
/// declaring one name.
///
/// **The permanent limitation stays, and is asserted rather than hidden.**
/// Nothing here lets `widgets/core-schema` upgrade past `1.0.0`: it derives a
/// directory `widgets-core/schema` now holds, and `vendor` only ever writes to
/// the name-derived directory. The adopter is told this at the vendor that
/// would have created the duplicate, which is the whole of what this issue
/// asks for.
#[test]
fn a_second_rename_around_a_collision_is_refused_rather_than_duplicated() {
    let scratch = Scratch::new("collide-twice");

    // Step 1: publish and vendor `widgets/core-schema` 1.0.0.
    let a1_root = publisher_declaring_at(&scratch, "a1", "widgets/core-schema", "1.0.0");
    let a1_out = scratch.path().join("artifact-a1");
    let a1 = package::publish(&a1_root, "widgets/core-schema", &a1_out).expect("1.0.0 a publishes");
    assert!(
        release::verify(&a1_out, &a1.digest).is_ok(),
        "the artifact does not verify against its own digest, so what follows measures the pin"
    );

    let adopter = scratch.path().join("adopter");
    std::fs::create_dir_all(&adopter).expect("the adopter root is made");
    package::vendor(&adopter, &a1_out, &a1.digest).expect("widgets/core-schema 1.0.0 vendors");
    assert_eq!(
        packages_under(&adopter),
        vec!["widgets-core-schema".to_string()],
        "the first vendor did not land where expected"
    );

    // Step 2: publish `widgets-core/schema` 1.0.0 and vendor it — refused by
    // #320's existing guard, because the target holds a different package.
    let b1_root = publisher_declaring_at(&scratch, "b1", "widgets-core/schema", "1.0.0");
    let b1_out = scratch.path().join("artifact-b1");
    let b1 = package::publish(&b1_root, "widgets-core/schema", &b1_out).expect("1.0.0 b publishes");
    assert!(
        release::verify(&b1_out, &b1.digest).is_ok(),
        "the artifact does not verify against its own digest, so what follows measures the pin"
    );
    package::vendor(&adopter, &b1_out, &b1.digest)
        .expect_err("widgets-core/schema collides with the installed widgets/core-schema");

    // The adopter follows the remedy: rename the target aside.
    let packages = adopter.join(package::PACKAGES);
    std::fs::rename(
        packages.join("widgets-core-schema"),
        packages.join("a-moved-aside"),
    )
    .expect("the first rename lands");

    // Vendoring `widgets-core/schema` again still has to land — this is
    // done-when #2, the one-time remedy still works.
    package::vendor(&adopter, &b1_out, &b1.digest).expect("the remedy still works, followed once");
    assert_eq!(
        package::find_version(&adopter, "widgets/core-schema"),
        Some("1.0.0".to_string()),
        "the moved package no longer resolves after the remedy"
    );
    assert_eq!(
        package::find_version(&adopter, "widgets-core/schema"),
        Some("1.0.0".to_string()),
        "the remedied vendor did not land"
    );

    // Step 3: publish `widgets/core-schema` 2.0.0 and vendor it — refused,
    // because the target now holds `widgets-core/schema`.
    let a2_root = publisher_declaring_at(&scratch, "a2", "widgets/core-schema", "2.0.0");
    let a2_out = scratch.path().join("artifact-a2");
    let a2 = package::publish(&a2_root, "widgets/core-schema", &a2_out).expect("2.0.0 publishes");
    assert!(
        release::verify(&a2_out, &a2.digest).is_ok(),
        "the artifact does not verify against its own digest, so what follows measures the pin"
    );
    let refused = package::vendor(&adopter, &a2_out, &a2.digest)
        .expect_err("the target holds widgets-core/schema, not widgets/core-schema");
    let message = headwater_resolve::render_errors(&refused);
    assert!(message.contains("widgets-core/schema"), "{message}");
    assert!(message.contains("widgets/core-schema"), "{message}");

    // Step 4: the adopter follows the same remedy a second time.
    std::fs::rename(
        packages.join("widgets-core-schema"),
        packages.join("b-moved-aside"),
    )
    .expect("the second rename lands");

    // Vendoring `widgets/core-schema` 2.0.0 again must now be refused — today,
    // pre-fix, this exits `Ok` and is the regression this issue closes.
    let refused = package::vendor(&adopter, &a2_out, &a2.digest).expect_err(
        "widgets/core-schema already resolves from a-moved-aside, and vendoring here would          leave two directories declaring it",
    );
    let message = headwater_resolve::render_errors(&refused);
    assert!(
        message.contains("a-moved-aside"),
        "the refusal does not name where the package already resolves from:\n{message}"
    );
    assert!(message.contains("widgets/core-schema"), "{message}");

    // Step 5: exactly two directories stand, and neither declares the other's
    // name — .headwater/packages/ never ends with two directories declaring one name.
    assert_eq!(
        packages_under(&adopter),
        vec!["a-moved-aside".to_string(), "b-moved-aside".to_string()],
        "the refused vendor left a third directory, or removed one of the first two"
    );
    let a_moved = std::fs::read_to_string(packages.join("a-moved-aside").join(package::MANIFEST))
        .expect("a-moved-aside carries a manifest");
    assert!(
        a_moved.contains("package: widgets/core-schema"),
        "{a_moved}"
    );
    let b_moved = std::fs::read_to_string(packages.join("b-moved-aside").join(package::MANIFEST))
        .expect("b-moved-aside carries a manifest");
    assert!(
        b_moved.contains("package: widgets-core/schema"),
        "{b_moved}"
    );

    // Step 6: the moved package is unaffected, and permanently stuck at
    // 1.0.0 — the accepted, now clearly reported limitation.
    assert_eq!(
        package::find_version(&adopter, "widgets/core-schema"),
        Some("1.0.0".to_string()),
        "the refused vendor changed what the moved package resolves to"
    );
}

/// A later version of the package that is installed still replaces it.
///
/// **This case separates an executed replace from a silent no-op, and that is
/// what it adds.** [`vendoring_over_a_maintained_package_is_refused`] vendors
/// one artifact twice, so the bytes it expects are the bytes that are already
/// there and a guard that quietly did nothing would satisfy it. Moving the
/// version is what makes the replace arm say whether it ran.
///
/// **A blanket refusal is not what this alone catches, and the measurement says
/// so.** Patch the equal arm of `holds_the_same_package` to refuse whatever it
/// finds and the target reports `40 passed; 2 failed`: this case, and
/// [`vendoring_over_a_maintained_package_is_refused`], which ends in
/// `.expect("the second replaces it")` and so observes an `Err` whatever the
/// bytes are. A refusal is visible to that case. A guard that returns `Ok` and
/// lets nothing happen is visible only to this one, which is the reason to keep
/// it rather than the reason it was written.
///
/// Both version keys move together, because a package that states two versions
/// of itself is refused at publish. [`publisher_declaring_at`] is the knob.
#[test]
fn a_later_version_of_the_installed_package_still_replaces_it() {
    let scratch = Scratch::new("upgrade");

    let root = publisher_declaring_at(&scratch, "publisher", "acme/fixture", "1.0.0");
    let out = scratch.path().join("artifact-1");
    let first = package::publish(&root, "acme/fixture", &out).expect("1.0.0 publishes");

    let adopter = scratch.path().join("adopter");
    std::fs::create_dir_all(&adopter).expect("the adopter root is made");
    package::vendor(&adopter, &out, &first.digest).expect("the first vendor lands");
    assert_eq!(
        package::find_version(&adopter, "acme/fixture"),
        Some("1.0.0".to_string())
    );

    let later_root = publisher_declaring_at(&scratch, "later", "acme/fixture", "2.0.0");
    let later_out = scratch.path().join("artifact-2");
    let later = package::publish(&later_root, "acme/fixture", &later_out).expect("2.0.0 publishes");
    assert_ne!(
        first.digest, later.digest,
        "the two artifacts are the same bytes, so a vendor that did nothing would pass"
    );

    package::vendor(&adopter, &later_out, &later.digest)
        .expect("a later version of the same package replaces the one that is installed");
    assert_eq!(
        package::find_version(&adopter, "acme/fixture"),
        Some("2.0.0".to_string()),
        "the upgrade did not land, so the guard refuses a package its own name"
    );
    assert_eq!(
        packages_under(&adopter),
        vec!["acme-fixture".to_string()],
        "the upgrade wrote a second tree instead of replacing the first"
    );
}

/// Any version whose text moves installs: build metadata alone, and a step down.
///
/// Versions compare as whole text here (HW-DR-0157), so `1.0.0+a` and `1.0.0+b`
/// are two versions with two digests. A refusal that read the version through
/// SemVer precedence would take them for one and refuse the second. A refusal
/// of an older version would refuse the third.
#[test]
fn a_version_that_moves_in_build_metadata_or_downward_still_installs() {
    let scratch = Scratch::new("version-moves");
    let adopter = scratch.path().join("adopter");
    std::fs::create_dir_all(&adopter).expect("the adopter root is made");
    for (at, version) in [("a", "1.0.0+a"), ("b", "1.0.0+b"), ("down", "0.9.0")] {
        let root = publisher_declaring_at(&scratch, at, "acme/fixture", version);
        let out = scratch.path().join(format!("artifact-{at}"));
        let record = package::publish(&root, "acme/fixture", &out).expect("it publishes");
        if let Err(errors) = package::vendor(&adopter, &out, &record.digest) {
            panic!(
                "{version} was refused: {}",
                headwater_resolve::render_errors(&errors)
            );
        }
        assert_eq!(
            package::find_version(&adopter, "acme/fixture"),
            Some(version.to_string())
        );
    }
}

/// The resident's manifest decides, and its release record does not.
///
/// A vendored directory states its name twice: `package.yml`, which the release
/// digest covers, and the header of `release.yml`, which the digest cannot cover
/// because it is one of the lines the digest is written over.
/// [`a_record_that_renames_the_artifact_does_not_steer_the_vendor_target`] holds
/// that distinction for the *artifact* being vendored. This holds it for the
/// directory already installed, which is the other end of the same comparison
/// and reaches it through [`holds_the_same_package`] rather than through
/// [`identity`].
///
/// **Without this the choice is pinned only by absence.** Every other case here
/// reaches the guard over a resident whose two names agree, or over one with no
/// readable manifest at all, so a guard that read the record's header instead
/// would pass all of them. Here the two names disagree, and only one answer
/// leaves the upgrade running.
///
/// The version moves, so what is asserted is that the replace ran rather than
/// that nothing was refused.
#[test]
fn the_resident_manifest_decides_and_its_record_header_does_not() {
    let scratch = Scratch::new("resident-header");

    let root = publisher_declaring_at(&scratch, "publisher", "acme/fixture", "1.0.0");
    let out = scratch.path().join("artifact-1");
    let first = package::publish(&root, "acme/fixture", &out).expect("1.0.0 publishes");

    let adopter = scratch.path().join("adopter");
    std::fs::create_dir_all(&adopter).expect("the adopter root is made");
    package::vendor(&adopter, &out, &first.digest).expect("the first vendor lands");

    // Rewrite the installed record's header to name a different package, and
    // leave the manifest beside it alone. The digest covers the manifest and
    // not this line, which is why the two can disagree at all.
    let installed = adopter.join(package::PACKAGES).join("acme-fixture");
    let record = installed.join(release::RECORD);
    let text = std::fs::read_to_string(&record).expect("the record is there");
    let forged = text.replace("package: acme/fixture", "package: acme/somebody-else");
    assert_ne!(text, forged, "the record header did not name the package");
    std::fs::write(&record, forged).expect("the record writes");
    assert!(
        release::at(&installed).is_ok(),
        "the edited record no longer reads, so the guard is never reached"
    );
    assert!(
        std::fs::read_to_string(installed.join(package::MANIFEST))
            .expect("the manifest is there")
            .contains("package: acme/fixture"),
        "the manifest moved with the record, so the two no longer disagree"
    );

    let later_root = publisher_declaring_at(&scratch, "later", "acme/fixture", "2.0.0");
    let later_out = scratch.path().join("artifact-2");
    let later = package::publish(&later_root, "acme/fixture", &later_out).expect("2.0.0 publishes");

    package::vendor(&adopter, &later_out, &later.digest)
        .expect("the manifest names this package, so the upgrade lands");
    assert_eq!(
        package::find_version(&adopter, "acme/fixture"),
        Some("2.0.0".to_string()),
        "the guard read the record's header, which the release digest does not cover"
    );
    assert_eq!(
        packages_under(&adopter),
        vec!["acme-fixture".to_string()],
        "the upgrade wrote a second tree instead of replacing the first"
    );
}

/// A vendored directory whose manifest cannot be read is not removed either.
///
/// The guard reads the `package:` of the directory that is there. A directory
/// that carries a release record and no readable manifest states no name to
/// compare, so it is refused rather than assumed to be the package the artifact
/// declares. Nothing this verb writes reaches that state: `identity` reads the
/// artifact's own manifest and refuses an artifact without one before a byte is
/// written, so a directory in this state was not written here.
///
/// The release record is asserted present first. Without one the
/// maintained-package guard answers instead, for a reason of its own, and the
/// case would measure that refusal rather than this one.
#[test]
fn a_vendored_directory_that_declares_no_readable_name_is_not_replaced() {
    let scratch = Scratch::new("no-manifest");

    let root = publisher_declaring(&scratch, "publisher", "acme/fixture");
    let out = scratch.path().join("artifact");
    let record = package::publish(&root, "acme/fixture", &out).expect("it publishes");

    let adopter = scratch.path().join("adopter");
    std::fs::create_dir_all(&adopter).expect("the adopter root is made");
    package::vendor(&adopter, &out, &record.digest).expect("the first vendor lands");

    let installed = adopter.join(package::PACKAGES).join("acme-fixture");
    std::fs::remove_file(installed.join(package::MANIFEST)).expect("the manifest is removed");
    assert!(
        release::at(&installed).is_ok(),
        "without a release record the maintained-package guard answers instead, and nothing \
         reaches the comparison this case is about"
    );

    let refused = package::vendor(&adopter, &out, &record.digest)
        .expect_err("a directory that declares no readable name is not removed");
    let message = headwater_resolve::render_errors(&refused);
    assert!(
        message.contains(".headwater/packages/acme-fixture/package.yml"),
        "the file that cannot be read is not named:\n{message}"
    );
    assert!(
        installed.join("taxonomy.yml").is_file(),
        "the rest of the directory was removed behind the refusal"
    );
}

/// A package that declares an engine range this engine is outside of is refused
/// before a source is read.
#[test]
fn a_package_that_needs_a_later_engine_does_not_resolve() {
    let scratch = Scratch::new("engine");
    let root = publisher(&scratch, Some(">=9 <10"));
    takes(&scratch, "1.0.0");
    let declaration = package::consumer(&root).expect("it reads");
    let refused = package::sources(&root, &declaration).expect_err("the range refuses it");
    let message = headwater_resolve::render_errors(&refused);
    assert!(message.contains(">=9 <10"), "{message}");
    assert!(message.contains(release::ENGINE), "{message}");
}

/// A package that declares one version in its manifest and another in its
/// taxonomy source is refused, whichever of the two the consumer pinned.
///
/// # Why both pins are one case
///
/// The refusal has to fire on the package rather than on the pairing. Before
/// [#212](https://github.com/headwater-ai/headwater/issues/212) the only
/// comparison here was the consumer's pin against the manifest, so a package
/// carrying two versions of itself resolved clean for a consumer who happened
/// to pin the manifest number and was refused for the wrong reason — a message
/// about the pin, naming one file and one number — for a consumer who happened
/// to pin the other. Which of the two a consumer wrote is not a property of the
/// package, so it cannot be what decides whether the package is well formed.
/// Both arms therefore assert the same refusal, and the second arm is the one
/// that fails if the check is put after the pin comparison rather than before
/// it.
#[test]
fn a_package_that_states_two_versions_of_itself_is_refused_on_either_pin() {
    for pinned in ["1.0.0", "2.0.0"] {
        let scratch = Scratch::new(&format!("two-versions-{pinned}"));
        // The manifest stays at 1.0.0 and the taxonomy source goes to 2.0.0.
        let root = publisher_at(&scratch, None, "2.0.0");
        takes(&scratch, pinned);

        let declaration = package::consumer(&root).expect("it reads");
        let refused = package::sources(&root, &declaration)
            .expect_err("a package with two versions of itself does not load");
        let message = headwater_resolve::render_errors(&refused);

        // Both files, so a reader knows where to go.
        assert!(
            message.contains(".headwater/packages/acme-fixture/package.yml"),
            "the manifest is not named:\n{message}"
        );
        assert!(
            message.contains(".headwater/packages/acme-fixture/taxonomy.yml"),
            "the taxonomy source is not named:\n{message}"
        );
        // Both numbers, so a reader knows which two disagree.
        assert!(message.contains("1.0.0"), "{message}");
        assert!(message.contains("2.0.0"), "{message}");
        // And not the pin refusal, which is a different question about a
        // different pair of values.
        assert!(
            !message.contains("this takes"),
            "the pin comparison answered first, so the package was never held to itself:\n{message}"
        );
    }
}

/// The same disagreement stops a publish, before a byte reaches an artifact.
///
/// `publish` does not resolve for a consumer, so it does not pass through the
/// comparison above. It copies both files into the artifact and the release
/// digest covers both, so without its own reading of this a publisher seals two
/// numbers under one digest and an adopter receives a package that says two
/// things about what it is.
#[test]
fn a_publish_of_a_package_that_states_two_versions_is_refused() {
    let scratch = Scratch::new("two-versions-publish");
    let root = publisher_at(&scratch, None, "2.0.0");
    let out = scratch.path().join("artifact");

    let refused =
        package::publish(&root, "acme/fixture", &out).expect_err("the publish does not run");
    let message = headwater_resolve::render_errors(&refused);
    assert!(message.contains("package.yml"), "{message}");
    assert!(message.contains("taxonomy.yml"), "{message}");
    assert!(message.contains("1.0.0"), "{message}");
    assert!(message.contains("2.0.0"), "{message}");
    assert!(
        !out.join(package::MANIFEST).exists(),
        "the artifact was written anyway"
    );
}

/// An artifact that already carries two versions is refused on the path
/// `taxonomy diff` and `taxonomy migrate` reach a fetched directory by.
///
/// This engine cannot publish such an artifact any more, so the only publisher
/// that can hand one over is a publisher on some other engine. That is the case
/// that matters: an adopter fetches a directory, the release digest covers both
/// files, and the digest proves the bytes rather than that they agree. So the
/// refusal has to sit on the reading of the fetched directory and not only on
/// the writing of one.
#[test]
fn a_fetched_artifact_that_states_two_versions_is_refused() {
    let scratch = Scratch::new("two-versions-fetched");
    let root = publisher(&scratch, None);
    let out = scratch.path().join("artifact");
    package::publish(&root, "acme/fixture", &out).expect("the honest artifact publishes");

    // What another publisher's engine could have written: the manifest at
    // 1.0.0 and the taxonomy source beside it at 2.0.0.
    let source = out.join("taxonomy.yml");
    let text = std::fs::read_to_string(&source).expect("it is there");
    std::fs::write(&source, text.replace("version: 1.0.0", "version: 2.0.0")).expect("it writes");

    consumer(&scratch, "sha256:0");
    let consumer_root = scratch.path().join("consumer");
    let declaration = package::consumer(&consumer_root).expect("it reads");
    let manifest = package::manifest_at(&out).expect("the manifest reads");
    let refused = package::sources_at(&consumer_root, &out, &manifest, &declaration)
        .expect_err("the fetched artifact does not load");
    let message = headwater_resolve::render_errors(&refused);
    assert!(message.contains("1.0.0"), "{message}");
    assert!(message.contains("2.0.0"), "{message}");
    assert!(message.contains("taxonomy.yml"), "{message}");
}

/// The two declarations of this repository's own package agree.
///
/// The case above proves the refusal fires. This one proves it is not firing on
/// the tree it ships in, and it reads both files rather than asserting a
/// literal, so a version bump that moves one and forgets the other fails here
/// as well as at the gate.
#[test]
fn the_package_in_this_repository_states_one_version_in_both_files() {
    let root = Path::new("../../..");
    let directory = root.join(package::PACKAGES).join("headwater-standard");
    let manifest =
        std::fs::read_to_string(directory.join(package::MANIFEST)).expect("the manifest is there");
    let source =
        std::fs::read_to_string(directory.join("taxonomy.yml")).expect("the source is there");

    let declared = |text: &str| {
        text.lines()
            .find_map(|line| line.strip_prefix("version: "))
            .map(str::to_string)
            .expect("a version is declared")
    };
    assert_eq!(
        declared(&manifest),
        declared(&source),
        ".headwater/packages/headwater-standard states two versions of itself"
    );
}

/// A package states its name twice, and the two names must be one name.
///
/// This is the same shape as the version case above, one key up, and one thing
/// about it cannot be copied from there. Both version keys are called `version`,
/// so that message says "version" once and a reader knows where to look. The
/// name keys are different keys: `package:` in the manifest and `taxonomy:` at
/// the root of the source, where the meta-schema forbids a `package:`. A message
/// that named the value and not the key would send a reader hunting for a
/// `package:` key in `taxonomy.yml` that no taxonomy source may declare, so the
/// refusal names both keys as well as both files and both names.
///
/// The version case has two arms and this has one, for a reason that is a
/// property of `find` rather than an omission. A consumer pins a version, so
/// which of the two numbers it wrote decided which refusal it got, and the
/// second arm is what holds the comparison in front of the pin. A consumer
/// cannot pin either name: `find` searches `.headwater/packages/` by the manifest key
/// alone, so a consumer naming the source's name never reaches this comparison
/// and is told "no package under `.headwater/packages/` declares" instead. There is no
/// `find`-side arm to write, and asserting that this refusal is not that one is
/// what stands in place of it.
#[test]
fn a_package_that_states_two_names_of_itself_is_refused() {
    let scratch = Scratch::new("two-names");
    // The manifest stays at acme/fixture and the taxonomy source goes to
    // acme/other.
    let root = publisher_named(&scratch, "acme/other");
    takes(&scratch, "1.0.0");

    let declaration = package::consumer(&root).expect("it reads");
    let refused = package::sources(&root, &declaration)
        .expect_err("a package with two names of itself does not load");
    let message = headwater_resolve::render_errors(&refused);

    // Both files, so a reader knows where to go.
    assert!(
        message.contains(".headwater/packages/acme-fixture/package.yml"),
        "the manifest is not named:\n{message}"
    );
    assert!(
        message.contains(".headwater/packages/acme-fixture/taxonomy.yml"),
        "the taxonomy source is not named:\n{message}"
    );
    // Both keys, because they are two different keys.
    assert!(
        message.contains("package: acme/fixture"),
        "the manifest's key is not named, so a reader cannot find the value:\n{message}"
    );
    assert!(
        message.contains("taxonomy: acme/other"),
        "the source's key is not named, so a reader looks for a `package:` key the \
         meta-schema forbids:\n{message}"
    );
    // And neither of the two refusals it could be mistaken for. `find` answers
    // about a name nothing declares, and the pin comparison about a consumer's
    // number; this is about the package being two things at once.
    assert!(
        !message.contains("no package under"),
        "the lookup answered first, so the package was never held to itself:\n{message}"
    );
    assert!(
        !message.contains("this takes"),
        "the pin comparison answered first, so the package was never held to itself:\n{message}"
    );
}

/// The same disagreement stops a publish, before a byte reaches an artifact.
///
/// `publish` does not resolve for a consumer, so it does not pass through the
/// comparison above. It copies both files into the artifact and the release
/// digest covers both, so without its own reading of this a publisher seals two
/// names under one digest and every adopter of that artifact receives a package
/// that says two things about what it is.
#[test]
fn a_publish_of_a_package_that_states_two_names_is_refused() {
    let scratch = Scratch::new("two-names-publish");
    let root = publisher_named(&scratch, "acme/other");
    let out = scratch.path().join("artifact");

    let refused =
        package::publish(&root, "acme/fixture", &out).expect_err("the publish does not run");
    let message = headwater_resolve::render_errors(&refused);
    assert!(message.contains("package.yml"), "{message}");
    assert!(message.contains("taxonomy.yml"), "{message}");
    assert!(message.contains("package: acme/fixture"), "{message}");
    assert!(message.contains("taxonomy: acme/other"), "{message}");
    assert!(
        !out.join(package::MANIFEST).exists(),
        "the artifact was written anyway"
    );
}

/// An artifact that already carries two names is refused on the path a fetched
/// directory is read by.
///
/// This engine cannot publish such an artifact any more, so the only publisher
/// that can hand one over is a publisher on some other engine. That is the case
/// that matters for a fetched package: the release digest covers both files and
/// proves the bytes, never that the bytes agree. It matters more here than one
/// key down, because the vendor target directory is derived from the manifest
/// name — so without this an adopter lands a source naming one thing in a
/// directory named after another, and their own resolve passes.
#[test]
fn a_fetched_artifact_that_states_two_names_is_refused() {
    let scratch = Scratch::new("two-names-fetched");
    let root = publisher(&scratch, None);
    let out = scratch.path().join("artifact");
    package::publish(&root, "acme/fixture", &out).expect("the honest artifact publishes");

    // What another publisher's engine could have written: the manifest at
    // acme/fixture and the taxonomy source beside it at acme/other.
    let source = out.join("taxonomy.yml");
    let text = std::fs::read_to_string(&source).expect("it is there");
    std::fs::write(
        &source,
        text.replace("taxonomy: acme/fixture", "taxonomy: acme/other"),
    )
    .expect("it writes");

    consumer(&scratch, "sha256:0");
    let consumer_root = scratch.path().join("consumer");
    let declaration = package::consumer(&consumer_root).expect("it reads");
    let manifest = package::manifest_at(&out).expect("the manifest reads");
    let refused = package::sources_at(&consumer_root, &out, &manifest, &declaration)
        .expect_err("the fetched artifact does not load");
    let message = headwater_resolve::render_errors(&refused);
    assert!(message.contains("package: acme/fixture"), "{message}");
    assert!(message.contains("taxonomy: acme/other"), "{message}");
    assert!(message.contains("taxonomy.yml"), "{message}");
}

/// A package can leave its name off both declarations at once, and before this
/// fix each side's absence fell back to the same empty string, so the two
/// blanks compared equal and nothing refused it. The six cases below hold
/// each of the two pairs — name and version — against every way one side of
/// it can be absent, and each asserts on the words the message uses rather
/// than merely that it refuses, because a present-but-blank value has to read
/// differently from a key that is not there at all.
///
/// The two manifest-absent cases cannot reach [`package::find`]: `find`
/// locates a package by the `package:` key its own manifest declares, and a
/// manifest without that key is not a match `find` can look up. They go
/// through [`package::publish_from`] instead, which reads the manifest at a
/// directory the caller already holds.
#[test]
fn a_manifest_that_declares_no_package_key_is_refused_against_a_named_source() {
    let scratch = Scratch::new("name-absent-manifest");
    scratch.write(
        "publisher/source/package.yml",
        "version: 1.0.0\ncontents:\n  taxonomy: taxonomy.yml\n",
    );
    scratch.write("publisher/source/taxonomy.yml", TAXONOMY);
    let root = scratch.path().join("publisher");
    let directory = root.join("source");
    let out = scratch.path().join("artifact");

    let refused = package::publish_from(&root, &directory, &out)
        .expect_err("a manifest with no `package` key does not publish");
    let message = headwater_resolve::render_errors(&refused);

    assert!(
        message.contains("no `package` key"),
        "the missing key is not named:\n{message}"
    );
    assert!(
        message.contains("taxonomy: acme/fixture"),
        "the source's declared name is not shown:\n{message}"
    );
    assert!(message.contains("absent"), "{message}");
    assert!(
        !message.contains("`package: `"),
        "a blank value was printed rather than a missing key:\n{message}"
    );
}

/// The other side of the same pair: the source declares no `taxonomy` key at
/// all, and the manifest still names the package.
#[test]
fn a_source_that_declares_no_taxonomy_key_is_refused_against_a_named_manifest() {
    let scratch = Scratch::new("name-absent-source");
    let root = publisher_at(&scratch, None, "1.0.0");
    let path = root.join(".headwater/packages/acme-fixture/taxonomy.yml");
    let text = std::fs::read_to_string(&path).expect("the source was just written");
    let stripped = text.replace("taxonomy: acme/fixture\n", "");
    assert_ne!(
        text, stripped,
        "the source did not declare `taxonomy:` to begin with"
    );
    std::fs::write(&path, stripped).expect("the source writes");

    let out = scratch.path().join("artifact");
    let refused = package::publish(&root, "acme/fixture", &out)
        .expect_err("a source with no `taxonomy` key does not publish");
    let message = headwater_resolve::render_errors(&refused);

    assert!(message.contains("package: acme/fixture"), "{message}");
    assert!(message.contains("no `taxonomy` key"), "{message}");
    assert!(message.contains("absent"), "{message}");
    assert!(!message.contains("`taxonomy: `"), "{message}");
}

/// Neither declaration names the package at all. Before this fix both sides
/// fell back to an equal empty string and the publish went through in
/// silence — this is the case Done-when names directly.
#[test]
fn a_manifest_and_source_that_both_declare_no_name_key_are_refused() {
    let scratch = Scratch::new("name-absent-both");
    scratch.write(
        "publisher/source/package.yml",
        "version: 1.0.0\ncontents:\n  taxonomy: taxonomy.yml\n",
    );
    scratch.write(
        "publisher/source/taxonomy.yml",
        "version: 1.0.0\npurposes:\n  rationale: {intent: explain why a choice was made and what it forecloses}\n",
    );
    let root = scratch.path().join("publisher");
    let directory = root.join("source");
    let out = scratch.path().join("artifact");

    let refused = package::publish_from(&root, &directory, &out)
        .expect_err("a package that names itself nowhere used to publish silently");
    let message = headwater_resolve::render_errors(&refused);

    assert!(
        message.contains("states it in neither"),
        "the both-absent message is not present:\n{message}"
    );
    assert!(message.contains("package.yml"), "{message}");
    assert!(message.contains("taxonomy.yml"), "{message}");
}

/// The version pair, one side absent: the manifest states no `version` key at
/// all and the source still declares one.
#[test]
fn a_manifest_that_declares_no_version_key_is_refused_against_a_versioned_source() {
    let scratch = Scratch::new("version-absent-manifest");
    scratch.write(
        "publisher/.headwater/packages/acme-fixture/package.yml",
        "package: acme/fixture\ncontents:\n  taxonomy: taxonomy.yml\n",
    );
    scratch.write(
        "publisher/.headwater/packages/acme-fixture/taxonomy.yml",
        TAXONOMY,
    );
    let root = scratch.path().join("publisher");
    let out = scratch.path().join("artifact");

    let refused = package::publish(&root, "acme/fixture", &out)
        .expect_err("a manifest with no `version` key does not publish");
    let message = headwater_resolve::render_errors(&refused);

    assert!(
        message.contains("no `version` key"),
        "the missing key is not named:\n{message}"
    );
    assert!(message.contains("version: 1.0.0"), "{message}");
    assert!(message.contains("absent"), "{message}");
}

/// The other side of the version pair: the source declares no `version` key
/// at all and the manifest still pins one.
#[test]
fn a_source_that_declares_no_version_key_is_refused_against_a_versioned_manifest() {
    let scratch = Scratch::new("version-absent-source");
    scratch.write(
        "publisher/.headwater/packages/acme-fixture/package.yml",
        "package: acme/fixture\nversion: 1.0.0\ncontents:\n  taxonomy: taxonomy.yml\n",
    );
    scratch.write(
        "publisher/.headwater/packages/acme-fixture/taxonomy.yml",
        "taxonomy: acme/fixture\npurposes:\n  rationale: {intent: explain why a choice was made and what it forecloses}\n",
    );
    let root = scratch.path().join("publisher");
    let out = scratch.path().join("artifact");

    let refused = package::publish(&root, "acme/fixture", &out)
        .expect_err("a source with no `version` key does not publish");
    let message = headwater_resolve::render_errors(&refused);

    assert!(message.contains("version: 1.0.0"), "{message}");
    assert!(message.contains("no `version` key"), "{message}");
    assert!(message.contains("absent"), "{message}");
}

/// Neither declaration states a version. The manifest still names the
/// package, so `find` still locates it — only the version pair is absent on
/// both sides.
#[test]
fn a_manifest_and_source_that_both_declare_no_version_key_are_refused() {
    let scratch = Scratch::new("version-absent-both");
    scratch.write(
        "publisher/.headwater/packages/acme-fixture/package.yml",
        "package: acme/fixture\ncontents:\n  taxonomy: taxonomy.yml\n",
    );
    scratch.write(
        "publisher/.headwater/packages/acme-fixture/taxonomy.yml",
        "taxonomy: acme/fixture\npurposes:\n  rationale: {intent: explain why a choice was made and what it forecloses}\n",
    );
    let root = scratch.path().join("publisher");
    let out = scratch.path().join("artifact");

    let refused = package::publish(&root, "acme/fixture", &out)
        .expect_err("a package that states no version anywhere used to publish silently");
    let message = headwater_resolve::render_errors(&refused);

    assert!(
        message.contains("states it in neither"),
        "the both-absent message is not present:\n{message}"
    );
    assert!(message.contains("package.yml"), "{message}");
    assert!(message.contains("taxonomy.yml"), "{message}");
}

/// The two declarations of this repository's own package name one thing.
///
/// The cases above prove the refusal fires. This one proves it is not firing on
/// the tree it ships in, and it reads both files under their own keys rather
/// than asserting the literal `headwater/standard`, so a rename that moves one
/// and forgets the other fails here as well as at the gate.
#[test]
fn the_package_in_this_repository_states_one_name_in_both_files() {
    let root = Path::new("../../..");
    let directory = root.join(package::PACKAGES).join("headwater-standard");
    let manifest =
        std::fs::read_to_string(directory.join(package::MANIFEST)).expect("the manifest is there");
    let source =
        std::fs::read_to_string(directory.join("taxonomy.yml")).expect("the source is there");

    let named = |text: &str, key: &str| {
        text.lines()
            .find_map(|line| line.strip_prefix(key))
            .map(str::to_string)
            .unwrap_or_else(|| panic!("no root `{key}` is declared"))
    };
    assert_eq!(
        named(&manifest, "package: "),
        named(&source, "taxonomy: "),
        ".headwater/packages/headwater-standard states two names of itself"
    );
}

/// The range the base package of this repository declares is one this engine
/// satisfies, so the sources of this repository still load.
#[test]
fn the_package_in_this_repository_declares_a_range_this_engine_is_inside() {
    let root = Path::new("../../..");
    let declaration = package::consumer(root).expect("this repository declares one");
    let manifest = std::fs::read_to_string(
        root.join(package::PACKAGES)
            .join("headwater-standard")
            .join(package::MANIFEST),
    )
    .expect("the manifest is there");
    assert!(
        manifest.contains(package::REQUIRES_ENGINE),
        "the base package declares no engine range, and this issue is where it earned one"
    );
    package::sources(root, &declaration).expect("the sources of this repository load");
}

/// The same publisher, with the bundle library its manifest names never written.
///
/// This is the shape of the vendored copy that [#271] is about: a manifest whose
/// `..` points at a tree that is not there, because the package directory was
/// copied out of the repository that holds the library beside it.
///
/// **It is the one input that reaches the write phase and comes back out.**
/// Every other refusal `publish` makes — the two version declarations
/// disagreeing, an engine range, a migration payload, a package that is not
/// found — fires before the first byte, so *`--out` untouched* is the ambient
/// outcome for all of them and a case built on one would pass while proving
/// nothing.
///
/// [#271]: https://github.com/headwater-ai/headwater/issues/271
fn publisher_without_its_library(scratch: &Scratch) -> PathBuf {
    let root = publisher(scratch, None);
    std::fs::remove_dir_all(scratch.path().join("publisher/library")).expect("the library goes");
    root
}

/// A publisher whose manifest names content it does not carry, without a `..`.
///
/// `conformance` is declared and absent, and `bundles` is declared, absent, and
/// inside the package. [Distribution and federation](../../../../docs/spec/distribution-and-federation.md) says every `contents` path a publisher writes is
/// read, and before this both of these published an artifact with a hole in it
/// and exited 0.
fn publisher_naming_content_it_does_not_carry(scratch: &Scratch) -> PathBuf {
    scratch.write(
        "hollow/.headwater/packages/acme-fixture/package.yml",
        "package: acme/fixture\nversion: 1.0.0\ncontents:\n  taxonomy: taxonomy.yml\n  \
         conformance: nosuch-conformance.yml\n  bundles: nosuch-bundles\n",
    );
    scratch.write(
        "hollow/.headwater/packages/acme-fixture/taxonomy.yml",
        TAXONOMY,
    );
    scratch.path().join("hollow")
}

/// A publish that cannot read what its manifest declares writes nothing at all.
///
/// The three assertions are the three halves of [#271] that a caller can see.
/// The message names the manifest rather than a directory, so a reader is sent
/// to the declaration rather than to a path with a `..` in it. `--out` does not
/// exist afterwards, which is the one assertion no cosmetic change satisfies.
/// And the second run meets the same refusal as the first, rather than the
/// output-directory precondition catching the leftovers of the first.
///
/// [#271]: https://github.com/headwater-ai/headwater/issues/271
#[test]
fn a_publish_that_cannot_read_its_declared_content_leaves_the_output_directory_as_it_found_it() {
    let scratch = Scratch::new("unreadable-content");
    let root = publisher_without_its_library(&scratch);
    let out = scratch.path().join("artifact");

    let refused = package::publish(&root, "acme/fixture", &out).expect_err("it does not publish");
    let first = headwater_resolve::render_errors(&refused);
    assert!(
        first.contains(package::MANIFEST),
        "the refusal does not name the manifest that declares the path: {first}"
    );
    assert!(
        first.contains("../../../library"),
        "the refusal does not name the declared value: {first}"
    );
    assert!(
        !out.exists(),
        "the output directory was created by a publish that says it published nothing: {:?}",
        std::fs::read_dir(&out).map(|entries| entries
            .filter_map(Result::ok)
            .map(|e| e.path())
            .collect::<Vec<_>>())
    );

    let again = package::publish(&root, "acme/fixture", &out).expect_err("it does not publish");
    assert_eq!(
        headwater_resolve::render_errors(&again),
        first,
        "the second run met a different refusal, so the first run left something behind"
    );
}

/// A declared content path that stays inside the package is read too.
///
/// The escaping path is the loud half of #271 and this is the quiet one. [Distribution and federation](../../../../docs/spec/distribution-and-federation.md)
/// (Publishing): "Every `contents` path a publisher writes is read … A key that
/// no verb reads is a claim that a publisher makes and a consumer never sees."
/// Before this, a package declaring `contents.conformance` and
/// `contents.bundles` with neither on disk published two members and exited 0.
///
/// It names *both* paths. The assertion took either one while the check
/// returned on the first bad key, and a publisher then had to run twice to see
/// two defects. `reachable` collects now, which is what makes the pair
/// assertable.
#[test]
fn a_publish_refuses_content_it_does_not_carry_even_where_no_path_escapes() {
    let scratch = Scratch::new("hollow");
    let root = publisher_naming_content_it_does_not_carry(&scratch);
    let out = scratch.path().join("artifact");

    let refused = package::publish(&root, "acme/fixture", &out).expect_err("it does not publish");
    let message = headwater_resolve::render_errors(&refused);
    assert!(
        message.contains(package::MANIFEST),
        "the refusal does not name the manifest: {message}"
    );
    assert!(
        message.contains("nosuch-conformance.yml") && message.contains("nosuch-bundles"),
        "the refusal does not name both declared paths: {message}"
    );
    assert!(!out.exists(), "nothing is written for this one either");
}

/// This repository's own package publishes, and the artifact is what the record
/// says it is.
///
/// The precondition above reads every declared `contents` path, and the base
/// package declares one that escapes on purpose. This is the case that would
/// fail if the precondition were written to refuse an escape rather than to
/// read one.
///
/// It also holds the published identity to the files on disk. The digest is
/// taken over the member list, and a staging refactor that dropped one relative
/// path or swept in `release.yml` would move the number every future consumer
/// pins without changing a byte of any file. The literal is never written down
/// here, because it moves with any file under `docs/taxonomies/`.
#[test]
fn the_package_in_this_repository_publishes_and_its_digest_covers_what_is_on_disk() {
    let scratch = Scratch::new("this-repository");
    let root = Path::new("../../..");
    let out = scratch.path().join("artifact");

    // `package::publish` by name finds `.headwater/packages/headwater-standard/` first,
    // and #366 made that refuse: the directory carries a release record, so
    // it is a vendored copy and not the maintained source. The maintained
    // source is `taxonomy-source/headwater-standard/`, and `--from` is how a
    // real publish of this repository's own package reaches it.
    let record =
        package::publish_from(root, &root.join("taxonomy-source/headwater-standard"), &out)
            .expect("it publishes");

    let on_disk = release::members(&out).expect("the artifact reads");
    assert_eq!(
        record.members, on_disk,
        "the record does not name the files that were written"
    );
    assert_eq!(
        record.digest,
        release::digest_of(&on_disk),
        "the digest is not the digest of what is on disk"
    );
    release::verify(&out, &record.digest).expect("the artifact verifies against its own digest");

    let files = walk_files(&out);
    assert_eq!(
        record.members.len() + 1,
        files,
        "every file except {} is a member",
        release::RECORD
    );

    let manifest = std::fs::read_to_string(out.join(package::MANIFEST)).expect("it is there");
    assert!(
        manifest.contains("bundles: bundles"),
        "the escaping path did not become one inside the artifact: {manifest}"
    );
    assert!(
        out.join("bundles").is_dir(),
        "the bundles the manifest now names are not there"
    );
}

/// A mode, set on a path.
#[cfg(unix)]
fn mode(at: &Path, bits: u32) {
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(at, std::fs::Permissions::from_mode(bits)).expect("the mode is set");
}

/// Whether a mode can stop this process.
///
/// Root reads and writes through every bit, so under root the four cases that
/// set one are unreachable rather than failing, and they say so and stop. The
/// answer is a probe rather than a user id, because the question is what the
/// file system does to this process and no dependency of this crate can ask for
/// a uid. `engine/README.md` says why the container half of the toolchain runs
/// with `--user` for the same reason.
#[cfg(unix)]
fn modes_hold(scratch: &Scratch) -> bool {
    let at = scratch.path().join("mode-probe");
    std::fs::create_dir_all(&at).expect("the probe is made");
    std::fs::write(at.join("held"), "x").expect("the probe holds a file");
    mode(&at, 0o300);
    let held = std::fs::read_dir(&at).is_err();
    mode(&at, 0o700);
    std::fs::remove_dir_all(&at).expect("the probe goes");
    held
}

/// An `--out` that this run cannot read is refused, and the file in it is still
/// there.
///
/// # Why the destructive reading was the one that was easy to write
///
/// `read_dir` reports *did not observe* and *observed nothing* through one
/// `Err`, and the first reading of that error read every failure as absence.
/// Absence is the state whose undo removes `--out` itself. So a directory
/// holding a person's file, unreadable and writable, was recorded as absent: the
/// precondition never saw the file, the write phase put a whole artifact in
/// beside it, `release::compute` then could not read the directory back, and the
/// verb printed `nothing was published` over the files it had just written. The
/// undo it ran on the way out was `remove_dir_all` against the caller's own
/// directory, which fails on this mode and would have taken the file with it on
/// any other.
///
/// Mode `0300` is what makes both halves reachable at once: no `r`, so the
/// precondition is blind, and `w` and `x`, so every write below it succeeds.
#[cfg(unix)]
#[test]
fn an_output_directory_that_cannot_be_read_is_refused_and_nothing_is_written() {
    let scratch = Scratch::new("unreadable-out");
    if !modes_hold(&scratch) {
        eprintln!("skipped: this process is root, and root reads through mode 0300");
        return;
    }
    let root = publisher(&scratch, None);
    let out = scratch.path().join("artifact");
    std::fs::create_dir_all(&out).expect("the caller's directory is made");
    std::fs::write(out.join("theirs.txt"), "the caller's own file").expect("their file is written");
    mode(&out, 0o300);

    let refused = package::publish(&root, "acme/fixture", &out).expect_err("it does not publish");
    let message = headwater_resolve::render_errors(&refused);
    mode(&out, 0o700);

    let left: Vec<String> = std::fs::read_dir(&out)
        .expect("it reads once the mode is back")
        .filter_map(Result::ok)
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect();
    assert_eq!(
        left,
        vec!["theirs.txt".to_string()],
        "the publish wrote into a directory it could not read, or removed what was in it"
    );
    assert_eq!(
        std::fs::read_to_string(out.join("theirs.txt")).expect("their file reads"),
        "the caller's own file"
    );
    assert!(
        message.contains("artifact"),
        "the refusal does not name the output path: {message}"
    );
    assert!(
        message.contains("the output directory cannot be read"),
        "the refusal is not the one the precondition owes a reader: {message}"
    );
}

/// A dangling symlink at `--out` is refused, and the link is still there.
///
/// `read_dir` follows a symlink, so a link with nothing at the other end reports
/// `NotFound` while a path very much exists under that name. Read as absence,
/// the undo of a failed write then removes a link that the run did not make and
/// nothing in the corpus records. The publisher of this fixture is one that
/// publishes, so the run reaches the write phase and comes back through the
/// undo, which is where the link used to go.
#[cfg(unix)]
#[test]
fn a_dangling_symlink_at_the_output_path_is_refused_and_is_still_there() {
    let scratch = Scratch::new("dangling-out");
    let root = publisher(&scratch, None);
    let out = scratch.path().join("artifact");
    std::os::unix::fs::symlink(scratch.path().join("nowhere"), &out).expect("the link is made");

    let refused = package::publish(&root, "acme/fixture", &out).expect_err("it does not publish");
    let message = headwater_resolve::render_errors(&refused);
    assert!(
        message.contains("artifact"),
        "the refusal does not name the output path: {message}"
    );
    assert!(
        std::fs::symlink_metadata(&out).is_ok(),
        "the publish removed a symlink that was there before it started: {message}"
    );
    assert!(
        !out.exists(),
        "the refusal followed the link and made something at the other end"
    );
}

/// A publisher that reaches the write phase and fails inside it, with files
/// already on disk.
///
/// # Why this shape, and why the suite needed one
///
/// Every other refusal `publish` makes fires in phase 1, so before this the undo
/// was unreachable from any test in the workspace: an inspection that replaced
/// `unwind` with an early return left 851 tests passing. *`--out` untouched* is
/// the ambient outcome of a phase-1 refusal, and a case built on one asserts
/// that an untouched directory is untouched.
///
/// The provocation is a regular file named `bundles` at the package root, beside
/// a `contents.bundles` that points outside the package. Both are legal to read:
/// the staged set holds a file at `bundles` and a file under `bundles/extra/`,
/// in that order. `put` then writes three files and cannot make a directory
/// where it has just written a file. Three files on disk, a failure, and an undo
/// with something to do — and no mode and no race anywhere in it.
fn publisher_that_fails_inside_the_write(scratch: &Scratch) -> PathBuf {
    let root = publisher(scratch, None);
    scratch.write(
        "publisher/.headwater/packages/acme-fixture/bundles",
        "a regular file where the artifact needs a directory\n",
    );
    root
}

/// A write that fails takes `--out` with it, and every directory it made to
/// reach it.
///
/// This is the undo's first state. `--out` is three levels below a directory
/// that is not there either, which `put` reaches with `create_dir_all`, so a run
/// that says it published nothing would otherwise leave three directories it
/// made standing.
#[test]
fn a_write_that_fails_takes_the_output_directory_and_what_it_made_to_reach_it() {
    let scratch = Scratch::new("failed-write-absent");
    let root = publisher_that_fails_inside_the_write(&scratch);
    let nested = scratch.path().join("nested");
    let out = nested.join("a/b/c");

    let refused = package::publish(&root, "acme/fixture", &out).expect_err("it does not publish");
    let message = headwater_resolve::render_errors(&refused);
    assert!(
        message.contains("bundles"),
        "this case is not failing inside the write phase any more: {message}"
    );
    assert!(
        !out.exists(),
        "the output directory is still there: {message}"
    );
    assert!(
        !nested.exists(),
        "the undo left the directories the run made to reach --out"
    );
    assert!(
        scratch.path().is_dir(),
        "the undo climbed past what the run created"
    );
}

/// The same failure, into an empty `--out` that the caller made: the directory
/// stays and the files the write phase put in it go.
///
/// This is the undo's second state and the one the arm above must not be taken
/// for. A person who ran `mkdir release` first gets their directory back, empty.
#[test]
fn a_write_that_fails_empties_the_output_directory_the_caller_made() {
    let scratch = Scratch::new("failed-write-empty");
    let root = publisher_that_fails_inside_the_write(&scratch);
    let out = scratch.path().join("artifact");
    std::fs::create_dir_all(&out).expect("the caller makes it");

    let refused = package::publish(&root, "acme/fixture", &out).expect_err("it does not publish");
    let message = headwater_resolve::render_errors(&refused);
    assert!(
        out.is_dir(),
        "the caller's own directory was removed: {message}"
    );
    assert_eq!(
        walk_files(&out),
        0,
        "the files the write phase put in the caller's directory are still there"
    );
}

/// A `contents` value that is not a path is refused, and nothing is published.
///
/// A sequence under `contents` used to be skipped by the reachability check with
/// no reading at all: not for existence and not for escape. So a manifest could
/// carry `../../../secrets.yml` under any key and publish at exit 0, with the `..`
/// verbatim in the manifest an adopter reads. [Distribution and federation](../../../../docs/spec/distribution-and-federation.md#publishing) says `bundles`
/// is the only key whose path is rewritten and that no published artifact
/// carries a path that leaves the package.
#[test]
fn a_contents_value_that_is_not_a_path_is_refused() {
    let scratch = Scratch::new("contents-sequence");
    let root = publisher(&scratch, None);
    scratch.write(
        "publisher/.headwater/packages/acme-fixture/package.yml",
        "package: acme/fixture\nversion: 1.0.0\ncontents:\n  taxonomy: taxonomy.yml\n  bundles: \
         ../../../library\n  conformance: [\"../../../secrets.yml\", \"nosuch.yml\"]\n",
    );

    let refused = package::publish(&root, "acme/fixture", &out_of(&scratch))
        .expect_err("it does not publish");
    let message = headwater_resolve::render_errors(&refused);
    assert!(
        message.contains("`contents.conformance`"),
        "the refusal does not name the key: {message}"
    );
    assert!(!out_of(&scratch).exists(), "an artifact was written anyway");
}

/// A `contents` path that leaves the package under any key but `bundles` is
/// refused, and the file it names is there.
///
/// The refusal existed before this and nothing in the workspace failed when it
/// was deleted, which is the same gap the case above was found through. The file
/// exists on disk, so the existence check cannot be what refuses it and the
/// escape rule is the only thing under test. `bundles` is the one key publishing
/// rewrites, and every other key would reach a consumer with the `..` in it.
#[test]
fn a_contents_path_that_leaves_the_package_is_refused_under_every_key_but_bundles() {
    let scratch = Scratch::new("contents-escape");
    let root = publisher(&scratch, None);
    scratch.write(
        "publisher/.headwater/packages/acme-fixture/package.yml",
        "package: acme/fixture\nversion: 1.0.0\ncontents:\n  taxonomy: taxonomy.yml\n  bundles: \
         ../../../library\n  conformance: ../../../library/extra/bundle.yml\n",
    );
    assert!(
        root.join(".headwater/packages/acme-fixture/../../../library/extra/bundle.yml")
            .exists(),
        "the case is testing the existence check rather than the escape rule"
    );

    let refused = package::publish(&root, "acme/fixture", &out_of(&scratch))
        .expect_err("it does not publish");
    let message = headwater_resolve::render_errors(&refused);
    assert!(
        message.contains("`contents.conformance`") && message.contains("outside the package"),
        "the refusal is not the escape rule: {message}"
    );
    assert!(!out_of(&scratch).exists(), "an artifact was written anyway");
}

/// A `contents` path that leaves the package and returns to a location inside
/// it publishes.
///
/// The escape rule above used to be lexical: any `..` in the declared string
/// refused, whether or not the path it named ever left the package. [`settled`]
/// judges where the path resolves rather than the string a manifest wrote, and
/// this pins the direction that rule must not over-refuse in. [#303].
///
/// [#303]: https://github.com/headwater-ai/headwater/issues/303
#[test]
fn a_contents_path_that_leaves_and_returns_inside_the_package_publishes() {
    let scratch = Scratch::new("leaves-and-returns");
    let root = publisher(&scratch, None);
    scratch.write(
        "publisher/.headwater/packages/acme-fixture/sub/inside.yml",
        "x: 1\n",
    );
    scratch.write(
        "publisher/.headwater/packages/acme-fixture/package.yml",
        "package: acme/fixture\nversion: 1.0.0\ncontents:\n  taxonomy: sub/../taxonomy.yml\n  \
         bundles: ../../../library\n",
    );

    let record = package::publish(&root, "acme/fixture", &out_of(&scratch)).expect("it publishes");
    assert_eq!(record.package, "acme/fixture");
}

/// The digest a publisher ships, or the refusal it meets. `--out` must be absent
/// after a refusal.
fn shipped(scratch: &Scratch, root: &Path) -> Result<String, String> {
    let out = out_of(scratch);
    package::publish(root, "acme/fixture", &out)
        .map(|record| record.digest)
        .map_err(|errors| {
            assert!(!out.exists(), "the refused run made {}", out.display());
            headwater_resolve::render_errors(&errors)
        })
}

/// What [`publisher`] ships with nothing added to it.
fn control(case: &str) -> String {
    let scratch = Scratch::new(case);
    let root = publisher(&scratch, None);
    shipped(&scratch, &root).expect("the control publishes")
}

/// Every path that two different files share is one refusal of its own (#2863).
#[test]
fn a_publish_reports_every_path_that_two_different_files_share() {
    let scratch = Scratch::new("one-path-each");
    let root = publisher(&scratch, None);
    let own = "publisher/.headwater/packages/acme-fixture/bundles/extra";
    scratch.write(&format!("{own}/bundle.yml"), "a different file\n");
    scratch.write(&format!("{own}/guide.md"), "one\n");
    scratch.write("publisher/library/extra/guide.md", "two\n");

    let refused = package::publish(&root, "acme/fixture", &out_of(&scratch))
        .expect_err("two files have one path");
    assert_eq!(refused.len(), 2, "one refusal for each path");
    let message = headwater_resolve::render_errors(&refused);
    for name in ["bundle.yml", "guide.md"] {
        for says in [
            format!("to `bundles/extra/{name}`"),
            format!("`.headwater/packages/acme-fixture/bundles/extra/{name}`"),
            format!("`library/extra/{name}`"),
        ] {
            assert!(message.contains(&says), "no {says} in {message}");
        }
    }
    assert!(!out_of(&scratch).exists(), "an artifact was written anyway");
}

/// Two walks that meet at one path lose nothing where the bytes are the same,
/// so these publish what the package publishes without the second file (#2863).
#[test]
fn a_publish_with_equal_files_on_one_path_ships_the_digest_of_one() {
    let one = control("one-path-control");

    let scratch = Scratch::new("one-path-equal");
    let root = publisher(&scratch, None);
    let own = "publisher/.headwater/packages/acme-fixture/bundles";
    scratch.write(&format!("{own}/extra/bundle.yml"), BUNDLE);
    assert_eq!(shipped(&scratch, &root).as_deref(), Ok(one.as_str()));

    // One directory that both walks read, because the declared path leaves the
    // package and returns.
    for bundles in ["../acme-fixture/bundles", "empty/../bundles"] {
        let scratch = Scratch::new("one-path-returns");
        let root = publisher(&scratch, None);
        scratch.write(&format!("{own}/extra/bundle.yml"), BUNDLE);
        let package = root.join(".headwater/packages/acme-fixture");
        std::fs::create_dir(package.join("empty")).expect("the empty directory is made");
        let manifest = package.join("package.yml");
        let text = std::fs::read_to_string(&manifest).expect("the manifest reads");
        std::fs::write(&manifest, text.replace("../../../library", bundles))
            .expect("the manifest writes");
        assert_eq!(
            shipped(&scratch, &root).as_deref(),
            Ok(one.as_str()),
            "{bundles}"
        );
    }
}

/// Of two equal files, the one of the library ships, with its mode, and the
/// file of the package is not written first. A second write to a read-only file
/// fails, so a publish that wrote both would stop there (#2863).
#[cfg(unix)]
#[test]
fn a_publish_writes_the_library_file_once_where_an_equal_file_is_read_only() {
    use std::os::unix::fs::PermissionsExt;
    let scratch = Scratch::new("one-path-mode");
    if !modes_hold(&scratch) {
        return;
    }
    let root = publisher(&scratch, None);
    let own = "publisher/.headwater/packages/acme-fixture/bundles/extra/bundle.yml";
    scratch.write(own, BUNDLE);
    mode(&scratch.path().join(own), 0o444);
    mode(&root.join("library/extra/bundle.yml"), 0o755);

    shipped(&scratch, &root).expect("nothing is lost");
    let written = std::fs::metadata(out_of(&scratch).join("bundles/extra/bundle.yml"))
        .expect("the bundle ships");
    assert_eq!(written.permissions().mode() & 0o777, 0o755);
}

/// A bundle's own corpus is in no artifact, so two of its files share no path
/// there, and a folder with nothing else in it adds nothing (#2863). A file
/// directly below `bundles/` is in no bundle, so it ships (#2912).
#[test]
fn a_publish_compares_only_the_files_that_it_would_write() {
    let one = control("corpus-control");
    let scratch = Scratch::new("one-path-corpus");
    let root = publisher(&scratch, None);
    let own = "publisher/.headwater/packages/acme-fixture/bundles";
    scratch.write(&format!("{own}/extra/fixtures/n.md"), "one\n");
    scratch.write("publisher/library/extra/fixtures/n.md", "two\n");
    assert_eq!(shipped(&scratch, &root).as_deref(), Ok(one.as_str()));

    let scratch = Scratch::new("one-path-loose");
    let root = publisher(&scratch, None);
    scratch.write(&format!("{own}/other/fixtures/n.md"), "a note\n");
    scratch.write(&format!("{own}/README.md"), "# The bundles\n");
    let two = shipped(&scratch, &root).expect("no folder adds a file");
    assert_ne!(one, two);
    for path in ["bundles/README.md", "bundles/extra/bundle.yml"] {
        assert!(out_of(&scratch).join(path).is_file(), "{path} did not ship");
    }
    assert!(!out_of(&scratch).join("bundles/other").exists());
}

/// The publish reads the bundles of the library alone, so a folder of the
/// package that adds a file under `bundles/` would ship a bundle, or a part of
/// one, that nothing checked. Each such folder is one refusal, with a
/// `bundle.yml` or without one, beside each path that two files share (#2912).
#[test]
fn a_publish_refuses_every_bundle_folder_that_it_did_not_read() {
    let scratch = Scratch::new("unread-folder");
    let root = publisher(&scratch, None);
    let own = "publisher/.headwater/packages/acme-fixture/bundles";
    // A bundle that does not resolve, with two files, which are one refusal.
    scratch.write(&format!("{own}/zzz/bundle.yml"), "nonsense: 1\n");
    scratch.write(&format!("{own}/zzz/guide.md"), "a guide\n");
    // A template that no file declares, in a bundle that the library has.
    scratch.write(&format!("{own}/extra/templates/bad.md"), "a template\n");
    scratch.write(&format!("{own}/other/note.md"), "a note\n");
    let names = |folder: &str| format!("`.headwater/packages/acme-fixture/bundles/{folder}/`");

    let refused = |count: usize| {
        let source = root.join(".headwater/packages/acme-fixture");
        let named = package::publish(&root, "acme/fixture", &out_of(&scratch));
        let direct = package::publish_from(&root, &source, &out_of(&scratch));
        assert!(!out_of(&scratch).exists(), "an artifact was written anyway");
        let named = named.expect_err("a folder is not read");
        assert_eq!(
            headwater_resolve::render_errors(&named),
            headwater_resolve::render_errors(&direct.expect_err("a folder is not read"))
        );
        assert_eq!(named.len(), count, "{named:?}");
        headwater_resolve::render_errors(&named)
    };
    let message = refused(3);
    for folder in ["zzz", "extra", "other"] {
        assert_eq!(message.matches(&names(folder)).count(), 1, "{message}");
    }
    assert_eq!(
        message
            .matches("the bundles in `library/`, which `contents.bundles` names")
            .count(),
        3,
        "{message}"
    );
    for says in [
        "The first one is `bundle.yml`",
        "The first one is `templates/bad.md`",
        "Move those files to `library/zzz/`, or take them out of the package",
    ] {
        assert!(message.contains(says), "no {says} in {message}");
    }

    // One run reports both defects, and a file that clashes is not reported a
    // second time as a file of an unread folder.
    scratch.write(&format!("{own}/more/guide.md"), "one\n");
    scratch.write("publisher/library/more/guide.md", "two\n");
    let message = refused(4);
    assert!(message.contains("two different files"), "{message}");
    assert!(!message.contains(&names("more")), "{message}");
}

/// A file that a key of `contents` covers was read, wherever its folder is, so
/// these layouts publish. A `contents.bundles` that leaves the package and
/// returns can name a folder below `bundles/`, or a folder deeper than that. The
/// files that no key covers, or that would be a part of a bundle that nothing
/// resolved, are refused beside them (#2912).
#[test]
fn a_publish_ships_a_bundle_folder_that_a_key_of_contents_covers() {
    let own = "publisher/.headwater/packages/acme-fixture/bundles";
    let run = |case: &str, bundles: &str, keys: &str, files: &[(&str, &str)]| {
        let scratch = Scratch::new(&format!("covered-{case}"));
        let root = publisher(&scratch, None);
        for (path, text) in files {
            scratch.write(&format!("{own}/{path}"), text);
        }
        let package = root.join(".headwater/packages/acme-fixture");
        std::fs::create_dir(package.join("empty")).expect("the empty directory is made");
        let manifest = package.join("package.yml");
        let text = std::fs::read_to_string(&manifest).expect("the manifest reads");
        let text = text.replace("../../../library", bundles) + keys;
        std::fs::write(&manifest, text).expect("the manifest writes");
        shipped(&scratch, &root)
    };
    let inner = ("core/extra/bundle.yml", BUNDLE);
    let deep = ("core/deep/extra/bundle.yml", BUNDLE);
    let note = "# A note\n";
    let out = "../../../library";
    for (case, bundles, keys, files) in [
        ("returns", "empty/../bundles/core", "", vec![inner]),
        ("sibling", "../acme-fixture/bundles/core", "", vec![inner]),
        ("deeper", "empty/../bundles/core/deep", "", vec![deep]),
        // The artifact has no bundle `core`, so this is no template of one.
        (
            "no-bundle",
            "empty/../bundles/core",
            "",
            vec![inner, ("core/templates/bad.md", note)],
        ),
        // The library has a bundle with the name of its own folder.
        (
            "same-name",
            "empty/../bundles/core",
            "",
            vec![("core/core/bundle.yml", BUNDLE)],
        ),
        (
            "doctrine",
            out,
            "  doctrine: bundles/doctrine\n",
            vec![("doctrine/method.md", note)],
        ),
        // The reader of `contents.templates` checks these.
        (
            "templates",
            out,
            "  templates: bundles/extra/templates\n",
            vec![("extra/templates/guide.md", note)],
        ),
        // A template is a `*.md` file, in the library and here.
        (
            "no-markdown",
            out,
            "  doctrine: bundles/extra\n",
            vec![
                ("extra/method.md", note),
                ("extra/templates/parts.txt", note),
            ],
        ),
        // No reader takes a folder below `templates/` for a template, in the
        // library or here.
        (
            "below-templates",
            out,
            "  templates: bundles/extra/templates\n",
            vec![("extra/templates/parts/guide.md", note)],
        ),
    ] {
        if let Err(message) = run(case, bundles, keys, &files) {
            panic!("{case}: {message}");
        }
    }

    for (case, bundles, keys, files, first) in [
        // The artifact has `core/` as a bundle, and the publish read it as the
        // library and not as a bundle.
        (
            "makes-a-bundle",
            "empty/../bundles/core",
            "",
            vec![inner, ("core/bundle.yml", "nonsense: 1\n")],
            "bundle.yml",
        ),
        (
            "beside-the-library",
            "empty/../bundles/core/deep",
            "",
            vec![deep, ("core/note.md", note)],
            "note.md",
        ),
        // The folder `templates/` of the library is no bundle, so its files are
        // unchecked, and in the artifact they are templates of the bundle.
        (
            "joins-a-bundle",
            "empty/../bundles/core",
            "",
            vec![
                ("core/core/bundle.yml", BUNDLE),
                ("core/templates/bad.md", note),
            ],
            "templates/bad.md",
        ),
        (
            "doctrine-in-a-bundle",
            out,
            "  doctrine: bundles/extra\n",
            vec![("extra/method.md", note), ("extra/templates/bad.md", note)],
            "templates/bad.md",
        ),
        // The key names the folder of the template, and its reader checks none.
        (
            "doctrine-over-templates",
            out,
            "  doctrine: bundles/extra/templates\n",
            vec![("extra/templates/bad.md", note)],
            "templates/bad.md",
        ),
        // The reader of `contents.templates` takes the files directly in the
        // folder that the key names, so a folder above them covers none.
        (
            "templates-one-above",
            out,
            "  templates: bundles/extra\n",
            vec![("extra/templates/bad.md", "---\ntype: nothing\n---\n")],
            "templates/bad.md",
        ),
        (
            "templates-two-above",
            out,
            "  templates: bundles\n",
            vec![("extra/templates/bad.md", "---\ntype: nothing\n---\n")],
            "templates/bad.md",
        ),
        (
            "templates-the-package",
            out,
            "  templates: .\n",
            vec![("extra/templates/bad.md", "---\ntype: nothing\n---\n")],
            "templates/bad.md",
        ),
    ] {
        let message = run(case, bundles, keys, &files).expect_err(case);
        assert!(
            message.contains(&format!("The first one is `{first}`")),
            "{case}: {message}"
        );
    }
}

/// A link is a file of the folder that holds it. A key that names that folder,
/// or the link itself, covers the link. A key that names the folder of its
/// target does not, because a template is checked under its own name (#2912).
#[cfg(unix)]
#[test]
fn a_link_in_a_bundle_folder_is_covered_where_the_link_is() {
    for (link, key, ships) in [
        (
            "extra/templates/procedure.md",
            "templates: bundles/extra/templates",
            true,
        ),
        ("extra/templates/procedure.md", "templates: notes", false),
        ("other/method.md", "doctrine: bundles/other", true),
        (
            "other/method.md",
            "conformance: bundles/other/method.md",
            true,
        ),
        ("other/method.md", "doctrine: notes", false),
    ] {
        let scratch = Scratch::new("covered-link");
        let root = publisher(&scratch, None);
        let own = "publisher/.headwater/packages/acme-fixture";
        scratch.write(&format!("{own}/notes/guide.md"), "# A guide\n");
        let package = root.join(".headwater/packages/acme-fixture");
        let at = package.join("bundles").join(link);
        std::fs::create_dir_all(at.parent().expect("a folder")).expect("the folder is made");
        std::os::unix::fs::symlink(package.join("notes/guide.md"), &at).expect("a link");
        let manifest = package.join("package.yml");
        let text = std::fs::read_to_string(&manifest).expect("the manifest reads");
        std::fs::write(&manifest, format!("{text}  {key}\n")).expect("the manifest writes");
        let result = shipped(&scratch, &root);
        assert_eq!(result.is_ok(), ships, "{link}, {key}: {result:?}");
    }
}

/// A record with no readable `format` is refused by `vendor` for what it lacks.
/// The message named an engine that reads format "", which no engine is (#2912).
#[test]
fn vendor_says_that_a_record_declares_no_format() {
    for (case, line, says) in [
        ("absent", "", "the `release` block declares no `format`"),
        ("empty", "  format: \"\"\n", "`format` with no value"),
        ("bare", "  format:\n", "`format` with no value"),
    ] {
        let scratch = Scratch::new(&format!("vendor-format-{case}"));
        let root = publisher(&scratch, None);
        let digest = shipped(&scratch, &root).expect("it publishes");
        let record = out_of(&scratch).join("release.yml");
        let text = std::fs::read_to_string(&record).expect("the record reads");
        let edited = text.replace("  format: 1\n", line);
        assert_ne!(text, edited, "{case}");
        std::fs::write(&record, edited).expect("the record writes");
        consumer(&scratch, &digest);
        let message = package::vendor(&scratch.path().join("consumer"), &out_of(&scratch), &digest)
            .expect_err("the record has no format");
        let message = headwater_resolve::render_errors(&message);
        assert!(message.contains(says), "{case}: {message}");
        assert!(!message.contains("Take an engine"), "{case}: {message}");
        assert!(!message.contains("``"), "{case}: {message}");
    }
}

/// A `release.yml` that is no record was replaced by the record of the publish,
/// with exit 0 (#2863).
#[test]
fn a_source_release_file_that_is_not_a_record_is_refused_by_name() {
    let record = {
        let scratch = Scratch::new("record-of-control");
        let root = publisher(&scratch, None);
        shipped(&scratch, &root).expect("the control publishes");
        std::fs::read_to_string(out_of(&scratch).join("release.yml")).expect("the record reads")
    };
    let digest = release::read(&record).expect("a record").digest;
    let moved = record.replace(&digest, &format!("sha256:{}", "0".repeat(64)));
    assert_ne!(record, moved);

    let at = "publisher/.headwater/packages/acme-fixture/release.yml";
    let refused = |case: &str, plant: &dyn Fn(&Scratch), why: &str| -> String {
        let scratch = Scratch::new(case);
        let root = publisher(&scratch, None);
        plant(&scratch);
        let named = shipped(&scratch, &root).expect_err("it is no record");
        // The route that names the directory meets the same refusal. The two
        // are not compared whole, because a reason can quote an absolute path
        // and Windows keeps the separators each route was given.
        let source = root.join(".headwater/packages/acme-fixture");
        let direct = package::publish_from(&root, &source, &out_of(&scratch))
            .map(|record| record.digest)
            .map_err(|errors| headwater_resolve::render_errors(&errors))
            .expect_err("it is no record");
        assert!(!out_of(&scratch).exists(), "{case}: an artifact was made");
        for message in [&named, &direct] {
            for says in [
                "`.headwater/packages/acme-fixture/release.yml` is not a release record",
                why,
                "Rename",
                "`--from <dir>`",
            ] {
                assert!(message.contains(says), "{case}: no {says} in {message}");
            }
        }
        named
    };
    let notes = |scratch: &Scratch| scratch.write(at, "notes: my release notes\n");
    refused("record-notes", &notes, "malformed");
    // Notes under a `release:` key read as a record with no `format`.
    let keyed = |scratch: &Scratch| scratch.write(at, "release:\n  notes: my release notes\n");
    let message = refused("record-keyed-notes", &keyed, "declares no `format`");
    assert!(!message.contains("Take an engine"), "{message}");
    // Another format is a mismatch and no damage, and the same bytes meet the
    // same engine after a second `vendor` (#2912).
    let other = record.replace("format: 1\n", "format: 9\n");
    assert_ne!(record, other);
    let formatted = |scratch: &Scratch| scratch.write(at, &other);
    let message = refused("record-other-format", &formatted, "declares format `9`");
    for never in ["damaged", "vendor the package again"] {
        assert!(!message.contains(never), "{message}");
    }
    let prose = |scratch: &Scratch| scratch.write(at, "Notes: we: shipped [it\n");
    refused(
        "record-prose",
        &prose,
        "not allowed in this context. A publish",
    );
    let edited = |scratch: &Scratch| scratch.write(at, &moved);
    let message = refused("record-moved", &edited, "was edited after it was written");
    assert!(
        message.contains("its record is damaged") && message.contains("vendor the package again"),
        "{message}"
    );
    let directory = |scratch: &Scratch| scratch.write(&format!("{at}/note.md"), "a note\n");
    refused("record-directory", &directory, "is not a regular file");
    #[cfg(unix)]
    {
        let dangling = |scratch: &Scratch| {
            std::os::unix::fs::symlink("nowhere.yml", scratch.path().join(at)).expect("a link");
        };
        refused(
            "record-dangling",
            &dangling,
            "a link to a file that is not there",
        );
    }

    // A record that reads keeps the refusal it had.
    let scratch = Scratch::new("record-real");
    let root = publisher(&scratch, None);
    scratch.write(at, &record);
    let message = shipped(&scratch, &root).expect_err("a vendored copy is no source");
    assert!(
        message.contains("this directory carries a release record"),
        "{message}"
    );
}

/// A `contents` value that names no `..` at all is still refused when it is a
/// symlink resolving outside the package.
///
/// [#303]'s first mechanism: the escape check read the declared string, and a
/// symlink's declared name never carries the escape its target does.
/// `taxonomy.yml` is replaced with a link to a file elsewhere in the scratch
/// tree, so the string a manifest author wrote and the bytes a publish would
/// carry disagree about where the file is.
///
/// [#303]: https://github.com/headwater-ai/headwater/issues/303
#[cfg(unix)]
#[test]
fn a_contents_path_that_is_a_symlink_resolving_outside_the_package_is_refused() {
    let scratch = Scratch::new("contents-symlink-escape");
    let root = publisher(&scratch, None);
    scratch.write(
        "secret/stolen.yml",
        "taxonomy: acme/fixture\nversion: 1.0.0\n",
    );
    let linked = root.join(".headwater/packages/acme-fixture/taxonomy.yml");
    std::fs::remove_file(&linked).expect("the real file makes way for the link");
    std::os::unix::fs::symlink(scratch.path().join("secret/stolen.yml"), &linked)
        .expect("the link is made");

    let refused = package::publish(&root, "acme/fixture", &out_of(&scratch))
        .expect_err("it does not publish");
    let message = headwater_resolve::render_errors(&refused);
    assert!(
        message.contains("`contents.taxonomy`") && message.contains("outside the package"),
        "the refusal is not the escape rule: {message}"
    );
    assert!(!out_of(&scratch).exists(), "an artifact was written anyway");
}

/// A symlink under the package directory that no `contents` key names still
/// reaches the artifact if nothing refuses it, because `stage` walks the whole
/// directory and `contents` only says what a manifest chose to write down.
///
/// [#303]'s sharper finding: the escape rule on `contents` cannot reach this
/// case at all, because no key names `undeclared.yml` for it to hold to
/// anything.
///
/// [#303]: https://github.com/headwater-ai/headwater/issues/303
#[cfg(unix)]
#[test]
fn an_undeclared_symlink_under_the_package_directory_is_refused() {
    let scratch = Scratch::new("undeclared-symlink");
    let root = publisher(&scratch, None);
    scratch.write("secret/stolen.yml", "STOLEN\n");
    std::os::unix::fs::symlink(
        scratch.path().join("secret/stolen.yml"),
        root.join(".headwater/packages/acme-fixture/undeclared.yml"),
    )
    .expect("the link is made");

    let refused = package::publish(&root, "acme/fixture", &out_of(&scratch))
        .expect_err("it does not publish");
    let message = headwater_resolve::render_errors(&refused);
    assert!(
        message.contains("undeclared.yml") && message.contains("outside"),
        "the refusal does not name the offending path: {message}"
    );
    assert!(!out_of(&scratch).exists(), "an artifact was written anyway");
}

/// A symlink inside the directory `contents.bundles` points at is held to the
/// same bound `bundles` itself is, and not to the wider filesystem.
///
/// The bundles walk reads from wherever the manifest points it, outside the
/// package by design, so its boundary is `root` rather than the package
/// directory — and a symlink inside that tree pointing further out is still
/// refused by it. [#303].
///
/// [#303]: https://github.com/headwater-ai/headwater/issues/303
#[cfg(unix)]
#[test]
fn a_symlink_inside_the_bundles_tree_that_resolves_outside_the_repository_is_refused() {
    let scratch = Scratch::new("bundles-symlink-escape");
    let root = publisher(&scratch, None);
    scratch.write("secret/stolen.yml", "STOLEN\n");
    std::os::unix::fs::symlink(
        scratch.path().join("secret/stolen.yml"),
        root.join("library/extra/linked.yml"),
    )
    .expect("the link is made");

    let refused = package::publish(&root, "acme/fixture", &out_of(&scratch))
        .expect_err("it does not publish");
    let message = headwater_resolve::render_errors(&refused);
    assert!(
        message.contains("linked.yml") && message.contains("outside"),
        "the refusal does not name the offending path: {message}"
    );
    assert!(!out_of(&scratch).exists(), "an artifact was written anyway");
}

/// `contents.bundles` may resolve outside the package, and not outside the
/// repository the publish is reading from.
///
/// [#303]'s first mechanism: the `bundles` exemption from the escape check had
/// no bound at all, so a manifest could point it at any directory the
/// publishing process could read, including the filesystem root. This pins
/// the bound at `root` and includes `bundles: /` among the refused cases, so
/// the unbounded form this issue found is not merely narrowed but closed.
///
/// [#303]: https://github.com/headwater-ai/headwater/issues/303
#[test]
fn a_contents_bundles_that_resolves_outside_the_repository_is_refused() {
    let scratch = Scratch::new("bundles-outside-repository");
    let root = publisher(&scratch, None);
    scratch.write("outside-lib/secret.yml", "x: 1\n");

    for declared in [
        scratch.path().join("outside-lib").display().to_string(),
        "/".to_string(),
    ] {
        scratch.write(
            "publisher/.headwater/packages/acme-fixture/package.yml",
            &format!(
                "package: acme/fixture\nversion: 1.0.0\ncontents:\n  taxonomy: taxonomy.yml\n  \
                 bundles: {declared}\n"
            ),
        );

        let refused = package::publish(&root, "acme/fixture", &out_of(&scratch))
            .expect_err("it does not publish");
        let message = headwater_resolve::render_errors(&refused);
        assert!(
            message.contains("`contents.bundles`") && message.contains("outside"),
            "the refusal is not the repository bound, for `bundles: {declared}`: {message}"
        );
        assert!(
            !out_of(&scratch).exists(),
            "an artifact was written anyway, for `bundles: {declared}`"
        );
    }
}

/// A `contents.taxonomy` that is not there meets the refusal every other key
/// meets, in both of its forms.
///
/// `taxonomy_source` reads that one key for the resolver, and while the
/// reachability check ran inside `stage` the resolver answered first. The
/// publisher got `cannot read …/.headwater/packages/acme-fixture/../../../elsewhere/taxonomy.yml:
/// No such file or directory`: a file system error that names neither the
/// manifest nor the key, and that carries the `..` publication exists to remove.
/// [Distribution and federation](../../../../docs/spec/distribution-and-federation.md) says the refusal names the manifest, the key and the declared value,
/// and this was the one key for which that sentence was false.
///
/// Both arms of the check are here because a declared path can be missing in two
/// ways, and only the second one existed as a case: a path that leaves the
/// package is refused for leaving it, and a path that stays inside is refused
/// for not being there.
#[test]
fn a_missing_taxonomy_source_is_refused_by_the_manifest_rather_than_by_the_resolver() {
    for declared in ["../../../elsewhere/taxonomy.yml", "nosuch.yml"] {
        let scratch = Scratch::new("missing-taxonomy");
        let root = publisher(&scratch, None);
        scratch.write(
            "publisher/.headwater/packages/acme-fixture/package.yml",
            &format!(
                "package: acme/fixture\nversion: 1.0.0\ncontents:\n  taxonomy: {declared}\n  \
                 bundles: ../../../library\n"
            ),
        );

        let refused = package::publish(&root, "acme/fixture", &out_of(&scratch))
            .expect_err("it does not publish");
        let message = headwater_resolve::render_errors(&refused);
        assert!(
            message.contains(package::MANIFEST),
            "the refusal does not name the manifest: {message}"
        );
        assert!(
            message.contains("`contents.taxonomy`"),
            "the refusal does not name the key: {message}"
        );
        assert!(
            message.contains(declared),
            "the refusal does not name the declared value: {message}"
        );
        assert!(
            !message.contains("No such file or directory"),
            "a file system error reached the publisher instead: {message}"
        );
        assert!(!out_of(&scratch).exists(), "an artifact was written anyway");
    }
}

/// `contents.bundles` naming a file that is there is refused, and nothing is
/// published.
///
/// This is the case that loses content rather than the case that fails to read.
/// The existence check answers presence and not kind, so a `bundles` naming a
/// file passed it, `stage` then took its `if !leaves(…) { return Ok(staged) }`
/// arm — correct for a bundles directory *inside* the package — and the publish
/// exited 0 with an artifact that carried no `bundles/` at all. Measured on this
/// repository's own package it went from 39 members to 3, with the published
/// manifest still pointing at the file and a digest of its own over the three. [Distribution and federation](../../../../docs/spec/distribution-and-federation.md) says every `contents` path is
/// read, and a key whose reader is `read_dir` is not read by naming a file.
#[test]
fn a_contents_bundles_naming_a_file_is_refused() {
    let scratch = Scratch::new("bundles-file");
    let root = publisher(&scratch, None);
    scratch.write(
        "publisher/.headwater/packages/acme-fixture/package.yml",
        "package: acme/fixture\nversion: 1.0.0\ncontents:\n  taxonomy: taxonomy.yml\n  bundles: \
         taxonomy.yml\n",
    );
    assert!(
        root.join(".headwater/packages/acme-fixture/taxonomy.yml")
            .is_file(),
        "the case is testing the existence check rather than the kind rule"
    );

    let refused = package::publish(&root, "acme/fixture", &out_of(&scratch))
        .expect_err("it does not publish");
    let message = headwater_resolve::render_errors(&refused);
    assert!(
        message.contains("`contents.bundles`"),
        "the refusal does not name the key: {message}"
    );
    assert!(
        message.contains("reads a directory"),
        "the refusal does not say which kind the key's reader needs: {message}"
    );
    assert!(!out_of(&scratch).exists(), "an artifact was written anyway");
}

/// `contents.assemblies` names recipe directories, so a file at that path is
/// refused before a publish can record a manifest no assembly reader can use.
#[test]
fn a_contents_assemblies_naming_a_file_is_refused() {
    let scratch = Scratch::new("assemblies-file");
    let root = publisher(&scratch, None);
    scratch.write(
        "publisher/.headwater/packages/acme-fixture/package.yml",
        "package: acme/fixture\nversion: 1.0.0\ncontents:\n  taxonomy: taxonomy.yml\n  bundles: \
         ../../../library\n  assemblies: taxonomy.yml\n",
    );

    let refused = package::publish(&root, "acme/fixture", &out_of(&scratch))
        .expect_err("the assemblies file is refused");
    let message = headwater_resolve::render_errors(&refused);
    assert!(
        message.contains("`contents.assemblies`") && message.contains("reads a directory"),
        "the refusal does not state the assembly reader's directory: {message}"
    );
    assert!(!out_of(&scratch).exists(), "an artifact was written anyway");
}

/// `contents.conformance` naming a directory that is there is refused.
///
/// The body of #279's first case. `headwater conformance` is the only reader of
/// the key and it reads the path with `read_to_string`, so an adopter who
/// installed the artifact got `Is a directory (os error 21)` on their own
/// machine while the publish that shipped it exited 0. The directory exists on
/// disk, so the existence check cannot be what refuses it and the kind rule is
/// the only thing under test.
#[test]
fn a_contents_conformance_naming_a_directory_is_refused() {
    let scratch = Scratch::new("conformance-directory");
    let root = publisher(&scratch, None);
    scratch.write(
        "publisher/.headwater/packages/acme-fixture/package.yml",
        "package: acme/fixture\nversion: 1.0.0\ncontents:\n  taxonomy: taxonomy.yml\n  bundles: \
         ../../../library\n  conformance: confdir\n",
    );
    scratch.write(
        "publisher/.headwater/packages/acme-fixture/confdir/inside.yml",
        "x: 1\n",
    );
    assert!(
        root.join(".headwater/packages/acme-fixture/confdir")
            .is_dir(),
        "the case is testing the existence check rather than the kind rule"
    );

    let refused = package::publish(&root, "acme/fixture", &out_of(&scratch))
        .expect_err("it does not publish");
    let message = headwater_resolve::render_errors(&refused);
    assert!(
        message.contains("`contents.conformance`"),
        "the refusal does not name the key: {message}"
    );
    assert!(
        message.contains("reads a file"),
        "the refusal does not say which kind the key's reader needs: {message}"
    );
    assert!(!out_of(&scratch).exists(), "an artifact was written anyway");
}

/// `contents.taxonomy` naming a directory is refused by the manifest, rather
/// than by the resolver reading it.
///
/// The sibling of the missing-source case above, and it was false in the same
/// way. `taxonomy_source` runs after the reachability check, so before a kind
/// comparison existed the publisher got `.headwater/packages/acme-fixture/confdir: cannot
/// read …: Is a directory (os error 21)` — a file system error that names
/// neither the manifest nor the key.
#[test]
fn a_contents_taxonomy_naming_a_directory_is_refused_by_the_manifest() {
    let scratch = Scratch::new("taxonomy-directory");
    let root = publisher(&scratch, None);
    scratch.write(
        "publisher/.headwater/packages/acme-fixture/package.yml",
        "package: acme/fixture\nversion: 1.0.0\ncontents:\n  taxonomy: confdir\n  bundles: \
         ../../../library\n",
    );
    scratch.write(
        "publisher/.headwater/packages/acme-fixture/confdir/inside.yml",
        "x: 1\n",
    );

    let refused = package::publish(&root, "acme/fixture", &out_of(&scratch))
        .expect_err("it does not publish");
    let message = headwater_resolve::render_errors(&refused);
    assert!(
        message.contains(package::MANIFEST),
        "the refusal does not name the manifest: {message}"
    );
    assert!(
        message.contains("`contents.taxonomy`") && message.contains("reads a file"),
        "the refusal is not the kind rule: {message}"
    );
    assert!(
        !message.contains("Is a directory"),
        "a file system error reached the publisher instead: {message}"
    );
    assert!(!out_of(&scratch).exists(), "an artifact was written anyway");
}

/// `contents.migrations` naming a file is refused.
///
/// This case is hand-built and it is the only one here that is. This
/// repository's own package declares no `contents.migrations`, so no probe over
/// it reaches this arm and a fixture that looked symmetric with the three above
/// would be asserting a guard against a state nothing produces. `migration::at`
/// reads the declared path with `read_dir` and globs `*.yml` out of it, which is
/// where the required kind was read off.
#[test]
fn a_contents_migrations_naming_a_file_is_refused() {
    let scratch = Scratch::new("migrations-file");
    let root = publisher(&scratch, None);
    scratch.write(
        "publisher/.headwater/packages/acme-fixture/package.yml",
        "package: acme/fixture\nversion: 1.0.0\ncontents:\n  taxonomy: taxonomy.yml\n  bundles: \
         ../../../library\n  migrations: taxonomy.yml\n",
    );

    let refused = package::publish(&root, "acme/fixture", &out_of(&scratch))
        .expect_err("it does not publish");
    let message = headwater_resolve::render_errors(&refused);
    assert!(
        message.contains("`contents.migrations`") && message.contains("reads a directory"),
        "the refusal is not the kind rule: {message}"
    );
    assert!(!out_of(&scratch).exists(), "an artifact was written anyway");
}

/// A payload one bundle of the package declares both ends of, and the two
/// bundles that cannot be selected together.
const COLLIDING: &str = "\
bundle: NAME
extends: acme/fixture
add:
  purposes:
    duplicate: {intent: two bundles of one package declare this one purpose}
";

/// The payload the case below rides on. It moves a value out of the taxonomy the
/// publisher is at, which is what makes 1.0.0 a version the payload migrates to
/// rather than away from.
const PAYLOAD: &str = "\
migration:
  format: 1
  from: \">=0 <1\"
  to: \">=1 <2\"

steps:
  - subject: kind
    from: gone
    to: [rationale]
    because: the case is about the bundle set and never about the step
";

/// A publisher whose two bundles both add one purpose, so no consumer can select
/// them together.
fn publisher_with_colliding_bundles(scratch: &Scratch, at: &str, payload: bool) -> PathBuf {
    let mut manifest =
        String::from("package: acme/fixture\nversion: 1.0.0\ncontents:\n  taxonomy: taxonomy.yml\n  bundles: bundles\n");
    if payload {
        manifest.push_str("  migrations: migrations\n");
        scratch.write(
            &format!("{at}/.headwater/packages/acme-fixture/migrations/0-to-1.yml"),
            PAYLOAD,
        );
    }
    scratch.write(
        &format!("{at}/.headwater/packages/acme-fixture/package.yml"),
        &manifest,
    );
    scratch.write(
        &format!("{at}/.headwater/packages/acme-fixture/taxonomy.yml"),
        TAXONOMY,
    );
    for name in ["one", "two"] {
        scratch.write(
            &format!("{at}/.headwater/packages/acme-fixture/bundles/{name}/bundle.yml"),
            &COLLIDING.replace("NAME", name),
        );
    }
    scratch.path().join(at)
}

/// A bundle set that does not resolve is refused, and the message says which
/// question reached it.
///
/// Two bundles of one package add the same purpose, so the maximal selection —
/// the base with every bundle — does not resolve. [The taxonomy model](../../../../docs/spec/taxonomy-model.md) makes every subset
/// resolvable a property of an add-only bundle set, so this is a defect of the
/// artifact rather than a limit of the check, and a consumer who selected both
/// would be the one who found out.
///
/// The second half used to be the arbitrary part, recorded rather than argued:
/// the same two bundles published with exit 0 the moment the payload was taken
/// away, because nothing else in `publish` resolved a bundle at all.
/// [#387](https://github.com/headwater-ai/headwater/issues/387) ended that.
/// `publish_at` now resolves the shipped set once per release and hands it to
/// both readers that want one, so the payload decides nothing about whether the
/// guarantee is proved.
#[test]
fn a_bundle_set_that_does_not_resolve_is_refused_whether_or_not_a_payload_reaches_it() {
    let scratch = Scratch::new("colliding-bundles");

    for (at, payload) in [("with", true), ("without", false)] {
        let root = publisher_with_colliding_bundles(&scratch, at, payload);
        let out = scratch.path().join(format!("artifact-{at}"));
        let refused =
            package::publish_from(&root, &root.join(".headwater/packages/acme-fixture"), &out)
                .expect_err("a bundle set that does not resolve does not publish");
        let message = headwater_resolve::render_errors(&refused);
        assert!(
            message.contains(
                "this package is published with every bundle it ships, and that set does not \
                 resolve:"
            ),
            "the refusal does not say which question reached it: {message}"
        );
        assert!(
            message.contains("duplicate"),
            "the refusal does not name the address the two bundles collide on: {message}"
        );
        assert!(!out.exists(), "a refused publish writes no artifact");
    }
}

/// A base declaration that reads a name only one bundle declares.
///
/// The shelf reads `beta` as a kind, and `kinds.beta` is in the `beta` bundle.
/// So the base alone dangles and the base with both bundles does not, which is
/// the difference between the two cases below.
const READS_A_BUNDLE_KIND: &str = "\
taxonomy: acme/fixture
version: 1.0.0
purposes:
  rationale: {intent: explain why a choice was made and what it forecloses}
kinds:
  governed_document: {abstract: true}
shelves:
  alphas: {path: docs/alphas/**, homogeneous: true, kind: alpha}
  betas: {path: docs/betas/**, homogeneous: true, kind: beta}
";

const DECLARES_BETA: &str = "\
bundle: beta
extends: acme/fixture
add:
  kinds.beta: {is_a: governed_document, purpose: rationale}
";

/// A bundle both arms ship, so `contents.bundles` names a directory that is
/// there either way.
///
/// Without it the refusing arm has no `bundles/` directory at all and
/// `reachable` refuses it before a single source is read, which is a different
/// rule and would make the case measure nothing.
const DECLARES_ALPHA: &str = "\
bundle: alpha
extends: acme/fixture
add:
  kinds.alpha: {is_a: governed_document, purpose: rationale}
";

/// A publisher whose base reads a name a bundle declares, with `ships` deciding
/// whether the bundle that declares it is in the tree.
///
/// One builder and one boolean, so the refusing arm and the publishing arm
/// differ in exactly that and nothing else about the fixture changed.
fn publisher_reading_a_bundle_kind(scratch: &Scratch, at: &str, ships: bool) -> PathBuf {
    scratch.write(
        &format!("{at}/.headwater/packages/acme-fixture/package.yml"),
        "package: acme/fixture\nversion: 1.0.0\ncontents:\n  taxonomy: taxonomy.yml\n  bundles: \
         bundles\n",
    );
    scratch.write(
        &format!("{at}/.headwater/packages/acme-fixture/taxonomy.yml"),
        READS_A_BUNDLE_KIND,
    );
    scratch.write(
        &format!("{at}/.headwater/packages/acme-fixture/bundles/alpha/bundle.yml"),
        DECLARES_ALPHA,
    );
    if ships {
        scratch.write(
            &format!("{at}/.headwater/packages/acme-fixture/bundles/beta/bundle.yml"),
            DECLARES_BETA,
        );
    }
    scratch.path().join(at)
}

/// A package whose widest selection reads a name nothing declares does not
/// publish.
///
/// The plain path's half of
/// [#582](https://github.com/headwater-ai/headwater/issues/582). Before it,
/// `publish_at` resolved the shipped set and asked it two questions — does it
/// merge, and does it commute — and never asked whether every name it reads is
/// declared. A package that resolves and dangles published with exit 0, and the
/// adopter met the refusal.
///
/// It is a different failure from
/// `a_bundle_set_that_does_not_resolve_is_refused_whether_or_not_a_payload_reaches_it`
/// above, and the distinction is the reason both cases exist. That one fails
/// inside `crate::resolve`, before any rule runs. This one resolves cleanly and
/// then reads a name that is not there.
///
/// Referential integrity runs first and is the only rule that tells its names
/// counted. Since [#2258](https://github.com/headwater-ai/headwater/issues/2258)
/// every other resolver rule runs after it, through `rules::publishable`, with
/// one clause deferred: `identifier_integrity` refuses a scheme that declares no
/// namespace, and a package leaves the namespace to the corpus that adopts it.
/// Measured on 2027-01-02, this repository's own package at 6.1.0 carries **16**
/// of those over its widest set of nine bundles, one for each of its 16
/// schemes, and **zero** findings of any other rule. The doc comment on `rules::publishable`
/// carries the first measurement in full, and
/// `a_package_that_breaks_a_resolver_rule_other_than_referential_integrity_does_not_publish`
/// below is the case for a rule other than this one.
#[test]
fn a_package_whose_widest_selection_reads_a_name_nothing_declares_does_not_publish() {
    let scratch = Scratch::new("widest-dangles");
    let root = publisher_reading_a_bundle_kind(&scratch, "dangles", false);
    let out = scratch.path().join("artifact-dangles");

    let refused =
        package::publish_from(&root, &root.join(".headwater/packages/acme-fixture"), &out)
            .expect_err("a widest selection that reads an undeclared name does not publish");
    let message = headwater_resolve::render_errors(&refused);
    assert!(
        message.contains("this package is published with every bundle it ships"),
        "the refusal does not say which question reached it: {message}"
    );
    assert!(
        message.contains("shelves.betas.kind"),
        "the refusal does not name the address that reads the name: {message}"
    );
    assert!(
        message.contains("reads `beta`, and no kind of that name is declared"),
        "the publisher's message is not the consumer's: {message}"
    );
    // Referential integrity runs before every other rule, and it alone counts
    // the names, so a dangling package is told the count and not a rule count.
    assert!(
        message.contains("and that set reads one name nothing declares"),
        "referential integrity is not the first reading: {message}"
    );
    assert!(
        !message.contains("that every resolved taxonomy is held to"),
        "a dangling package is told one finding twice: {message}"
    );
    assert!(!out.exists(), "a refused publish writes no artifact");
}

/// The same package, with the bundle that declares the name in the tree.
///
/// The negative half. `publish` is the verb a stranger runs to hand an artifact
/// to somebody else, and a false refusal stops a publisher shipping, which is as
/// bad as the false success the case above is about.
/// `the_package_in_this_repository_publishes_and_its_digest_covers_what_is_on_disk`
/// is the other half of it, over this repository's own package rather than a
/// synthetic one.
#[test]
fn a_package_whose_widest_selection_declares_what_it_reads_still_publishes() {
    let scratch = Scratch::new("widest-declares");
    let root = publisher_reading_a_bundle_kind(&scratch, "declares", true);
    let out = scratch.path().join("artifact-declares");

    let release =
        package::publish_from(&root, &root.join(".headwater/packages/acme-fixture"), &out)
            .unwrap_or_else(|refused| {
                panic!(
                    "a complete package does not publish: {}",
                    headwater_resolve::render_errors(&refused)
                )
            });
    assert_eq!(release.package, "acme/fixture");
    assert!(out.join("taxonomy.yml").is_file());
}
/// A publisher whose base and both bundles declare everything they read, with
/// `base` appended to the base taxonomy and `alpha` in place of the `alpha`
/// bundle, so that a case can break one rule other than referential integrity
/// and change nothing else about the fixture.
fn publisher_breaking_one_rule(scratch: &Scratch, at: &str, base: &str, alpha: &str) -> PathBuf {
    let root = publisher_reading_a_bundle_kind(scratch, at, true);
    scratch.write(
        &format!("{at}/.headwater/packages/acme-fixture/taxonomy.yml"),
        &format!("{READS_A_BUNDLE_KIND}{base}"),
    );
    scratch.write(
        &format!("{at}/.headwater/packages/acme-fixture/bundles/alpha/bundle.yml"),
        alpha,
    );
    root
}

/// Publish the fixture at `root` into a fresh `--out`, and return the rendered
/// refusal, or `None` when it published. A refused publish writes no artifact,
/// and every refusing case holds that here.
fn published_or_refused(scratch: &Scratch, root: &Path, at: &str) -> Option<String> {
    let out = scratch.path().join(format!("artifact-{at}"));
    match package::publish_from(root, &root.join(".headwater/packages/acme-fixture"), &out) {
        Ok(release) => {
            assert_eq!(release.package, "acme/fixture");
            assert!(out.join("taxonomy.yml").is_file());
            None
        }
        Err(refused) => {
            assert!(!out.exists(), "a refused publish writes no artifact");
            Some(headwater_resolve::render_errors(&refused))
        }
    }
}

/// A bundle kind whose `write_when` is blank, which `purpose completeness`
/// refuses and referential integrity does not see.
const ALPHA_WITH_A_BLANK_WRITE_WHEN: &str = "\
bundle: alpha
extends: acme/fixture
add:
  kinds.alpha: {is_a: governed_document, purpose: rationale, write_when: \" \"}
";

/// A package that declares every name it reads and breaks another resolver rule
/// does not publish, and the refusal is the resolver's own sentence.
///
/// The library half of
/// [#2258](https://github.com/headwater-ai/headwater/issues/2258). Before it,
/// a publish ran referential integrity alone, so this package published with
/// exit 0 and its consumer met `purpose completeness` at `resolve`. The
/// fixture has zero referential findings, which the absence of the name count
/// below holds, so the refusal can only come from the wider reading.
///
/// The exemption of the absent-namespace clause is held by
/// `the_package_in_this_repository_publishes_and_its_digest_covers_what_is_on_disk`,
/// because `headwater/standard` declares no namespace on any of its 14 schemes,
/// and by the deferred-namespace cases below.
#[test]
fn a_package_that_breaks_a_resolver_rule_other_than_referential_integrity_does_not_publish() {
    let scratch = Scratch::new("breaks-a-rule");
    let root = publisher_breaking_one_rule(&scratch, "blank", "", ALPHA_WITH_A_BLANK_WRITE_WHEN);
    let message = published_or_refused(&scratch, &root, "blank")
        .expect("a package that a consumer cannot resolve does not publish");
    assert!(
        message.contains(
            "this package is published with every bundle it ships, and that set breaks one rule \
             that every resolved taxonomy is held to"
        ),
        "the refusal does not say which question reached it: {message}"
    );
    assert!(
        message.contains("is refused at `headwater taxonomy resolve`"),
        "{message}"
    );
    assert!(
        message.contains("purpose completeness: is blank, which tells a writer nothing"),
        "the publisher's message is not the consumer's: {message}"
    );
    assert!(
        !message.contains("nothing declares"),
        "a package with no referential finding is told a name count: {message}"
    );
}

/// The consumer's reading refuses a scheme that declares no namespace, and the
/// publisher's reading of the same taxonomy does not.
///
/// `rules::check` is what `taxonomy resolve` runs, and #2258 must leave it as
/// it was. `rules::publishable` is what a publish runs. One taxonomy, read by
/// both, differs by exactly the one finding a package leaves to its consumer.
#[test]
fn the_consumer_reading_refuses_an_absent_namespace_and_the_publisher_reading_defers_it() {
    let taxonomy = format!(
        "{}{}",
        READS_A_BUNDLE_KIND.replace(
            "shelves:\n  alphas: {path: docs/alphas/**, homogeneous: true, kind: alpha}\n  betas: {path: docs/betas/**, homogeneous: true, kind: beta}\n",
            "  note: {is_a: governed_document, purpose: rationale}\nshelves:\n  notes: {path: docs/notes/**, homogeneous: true, kind: note}\n",
        ),
        schemes(&[("x_id", None, "{namespace}-X-{seq:04d}")])
    );
    let loaded = headwater_yaml::load(&taxonomy).expect("the taxonomy parses");
    let mapping = loaded.value.as_map().expect("the taxonomy is a mapping");
    let consumer = headwater_resolve::rules::check(mapping);
    let publisher = headwater_resolve::rules::publishable(mapping);
    assert_eq!(consumer.len(), 1, "{consumer:?}");
    assert_eq!(consumer[0].at, "identifier_schemes.x_id", "{consumer:?}");
    assert!(
        consumer[0]
            .to_string()
            .contains("carries no namespace after resolution"),
        "{consumer:?}"
    );
    assert!(publisher.is_empty(), "{publisher:?}");
}

/// One identifier scheme of a fixture: its name, its namespace if it declares
/// one, and its pattern.
type Scheme<'a> = (&'a str, Option<&'a str>, &'a str);

/// The `identifier_schemes` block that declares `declared`, to append to a
/// fixture's base taxonomy.
fn schemes(declared: &[Scheme<'_>]) -> String {
    let mut out = String::from("identifier_schemes:\n");
    for (scheme, namespace, pattern) in declared {
        match namespace {
            Some(namespace) => out.push_str(&format!(
                "  {scheme}: {{namespace: \"{namespace}\", pattern: \"{pattern}\", allocation: reconcile-first}}\n"
            )),
            None => out.push_str(&format!("  {scheme}: {{pattern: \"{pattern}\", allocation: reconcile-first}}\n")),
        }
    }
    out
}

/// The identifier-integrity clauses a publisher is held to, in each direction.
///
/// The absent namespace is the one clause `resolve` refuses that a package
/// cannot answer, so a publish defers it, and the scheme's pattern is still
/// read under one placeholder namespace. A namespace that is the empty string
/// is the package's own choice of nobody and is refused. A pattern the engine
/// cannot read, and two deferred schemes that admit one string, are refused
/// although the namespace is deferred, because the consumer's reading stops at
/// the absence and would never have read them. A deferred scheme beside one
/// that declares a namespace is a pair only the consumer's namespace decides,
/// so it publishes even when the declared namespace spells the placeholder.
#[test]
fn a_publish_defers_an_absent_namespace_and_reads_the_pattern_under_it() {
    let scratch = Scratch::new("deferred-namespace");
    let seq = "{namespace}-X-{seq:04d}";
    let cases: [(&str, Vec<Scheme<'_>>, Option<&str>); 5] = [
        ("absent", vec![("x_id", None, seq)], None),
        (
            "empty",
            vec![("x_id", Some(""), seq)],
            Some("identifier integrity: is the empty string, which names nobody"),
        ),
        (
            "unreadable",
            vec![("x_id", None, "{namespace}-X-{bogus}")],
            Some("identifier integrity: cannot be read"),
        ),
        (
            "colliding",
            vec![("x_id", None, seq), ("y_id", None, seq)],
            Some("leaves its namespace to the consumer"),
        ),
        (
            "mixed",
            vec![("x_id", None, seq), ("y_id", Some("NAMESPACE"), seq)],
            None,
        ),
    ];
    for (at, declared, refused) in cases {
        let root = publisher_breaking_one_rule(&scratch, at, &schemes(&declared), DECLARES_ALPHA);
        let outcome = published_or_refused(&scratch, &root, at);
        match (refused, outcome) {
            (None, None) => {}
            (None, Some(message)) => panic!("`{at}` does not publish: {message}"),
            (Some(expected), None) => panic!("`{at}` publishes, and it should refuse `{expected}`"),
            (Some(expected), Some(message)) => {
                assert!(message.contains(expected), "`{at}`: {message}");
                assert!(
                    !message.contains("carries no namespace after resolution"),
                    "`{at}` is refused for the clause a publish defers: {message}"
                );
            }
        }
    }
}

/// The bundle order the maximal selection is built in decides nothing.
///
/// `package::shipped` sorts the bundle directories by name, and the sort is a
/// formality rather than a guarantee: `confluence::check` runs before anything
/// merges and certifies that every legal order of an add-only set yields one
/// taxonomy. The one artifact of a resolution that does depend on order is
/// `founded`, which `a_commuting_pair_records_a_founding_in_one_order_and_not_the_other`
/// in `founded.rs` pins — and the payload check reads `.taxonomy` and discards
/// it, so the order-dependent output never reaches a verdict.
///
/// The nine bundles of this repository are the set, because a pair cut down to
/// what one case needs would commute for reasons that say nothing about a real
/// bundle tree.
#[test]
fn the_order_the_shipped_bundles_are_read_in_decides_nothing() {
    use headwater_resolve::migration::{declares, Subject};
    use headwater_resolve::{resolve, Role, Source};

    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
    let read = |path: PathBuf, role| {
        let name = path.display().to_string();
        Source::read(&path, &name, role).unwrap_or_else(|_| panic!("{name} loads"))
    };
    let base = read(
        root.join("taxonomy-source/headwater-standard/taxonomy.yml"),
        Role::Taxonomy,
    );
    let mut names: Vec<String> = std::fs::read_dir(root.join("docs/taxonomies"))
        .expect("the bundle root reads")
        .filter_map(|entry| entry.ok())
        .filter(|entry| entry.path().join("bundle.yml").is_file())
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    assert_eq!(
        names.len(),
        9,
        "the bundle set this case runs over: {names:?}"
    );

    let bundles: Vec<Source> = names
        .iter()
        .map(|name| {
            read(
                root.join("docs/taxonomies").join(name).join("bundle.yml"),
                Role::Overlay,
            )
        })
        .collect();

    let forward: Vec<Source> = std::iter::once(base.clone())
        .chain(bundles.clone())
        .collect();
    let reverse: Vec<Source> = std::iter::once(base)
        .chain(bundles.into_iter().rev())
        .collect();

    let forward = resolve(&forward).expect("the maximal selection resolves");
    let reverse = resolve(&reverse).expect("it resolves in the other order too");
    assert_eq!(
        forward.render(),
        reverse.render(),
        "the two orders resolve to one taxonomy"
    );

    // A kind exactly one bundle declares, so the answer is about the bundles
    // rather than about the base both orders start from.
    for (order, resolution) in [("forward", &forward), ("reverse", &reverse)] {
        assert!(
            declares(&resolution.taxonomy, &Subject::Kind, "decision_register"),
            "the {order} order does not declare the bundle kind"
        );
        assert!(
            !declares(
                &resolution.taxonomy,
                &Subject::Kind,
                "no_bundle_declares_this"
            ),
            "the {order} order declares a kind nothing ships"
        );
    }
}

/// An empty value under any `contents` key is refused, and the refusal says the
/// value is empty.
///
/// The kind comparison does not catch this and cannot. An empty value joins to
/// the package directory itself, which exists and which *is* a directory, so
/// `bundles: ""` and `migrations: ""` pass a kind check that requires one —
/// `bundles: ""` published the same 4-member artifact as the case above, with
/// every bundle silently gone. The empty arm runs before the escape check, the
/// existence check and the kind check, so it is the arm every key meets first.
#[test]
fn an_empty_contents_value_is_refused_under_every_key() {
    for key in ["taxonomy", "conformance", "bundles", "migrations"] {
        let scratch = Scratch::new(&format!("empty-{key}"));
        let root = publisher(&scratch, None);
        // The emptied key replaces the value the working manifest declares for
        // it, rather than being appended beside it. A manifest that declared
        // `taxonomy` twice would be refused for the duplicate and never reach
        // the rule under test.
        let mut declared = vec![
            ("taxonomy", "taxonomy.yml"),
            ("bundles", "../../../library"),
        ];
        match declared.iter_mut().find(|(name, _)| *name == key) {
            Some(pair) => pair.1 = "\"\"",
            None => declared.push((key, "\"\"")),
        }
        let block: String = declared
            .iter()
            .map(|(name, value)| format!("  {name}: {value}\n"))
            .collect();
        scratch.write(
            "publisher/.headwater/packages/acme-fixture/package.yml",
            &format!("package: acme/fixture\nversion: 1.0.0\ncontents:\n{block}"),
        );

        let refused = package::publish(&root, "acme/fixture", &out_of(&scratch))
            .expect_err("it does not publish");
        let message = headwater_resolve::render_errors(&refused);
        assert!(
            message.contains(&format!("`contents.{key}`")) && message.contains("is empty"),
            "the refusal is not the empty-value rule: {message}"
        );
        assert!(
            !message.contains("No such file or directory") && !message.contains("Is a directory"),
            "a path error about the package directory reached the publisher: {message}"
        );
        assert!(!out_of(&scratch).exists(), "an artifact was written anyway");
    }
}

/// A file whose name is not UTF-8 stops the publish, rather than falling out of
/// the artifact without a word.
///
/// It used to be skipped by the read of the package tree, so the file was in the
/// package, absent from the artifact, absent from the release record, absent
/// from the count the verb prints, and absent from the exit code. A publisher
/// whose claim is that everything is read before anything is written cannot drop
/// a file it never read. The positive half of the case is the same publisher
/// with the file removed, which publishes.
#[cfg(unix)]
#[test]
fn a_file_whose_name_is_not_utf8_is_refused_rather_than_dropped() {
    use std::os::unix::ffi::OsStrExt;

    let scratch = Scratch::new("not-utf8");
    let root = publisher(&scratch, None);
    let name = std::ffi::OsStr::from_bytes(b"bad\xffname.yml");
    let at = root.join(".headwater/packages/acme-fixture").join(name);
    std::fs::write(&at, "x").expect("the file is written");

    let refused = package::publish(&root, "acme/fixture", &out_of(&scratch))
        .expect_err("it does not publish");
    let message = headwater_resolve::render_errors(&refused);
    assert!(
        message.contains("not UTF-8"),
        "the refusal does not say what is wrong with the name: {message}"
    );
    assert!(!out_of(&scratch).exists(), "an artifact was written anyway");

    std::fs::remove_file(&at).expect("the file goes");
    package::publish(&root, "acme/fixture", &out_of(&scratch))
        .expect("the same package without it publishes");
}

/// The output path each case above hands the verb.
fn out_of(scratch: &Scratch) -> PathBuf {
    scratch.path().join("artifact")
}

/// An `--out` that holds a file and no release record is refused, naming what
/// the absence is consistent with, and the file is untouched.
///
/// The precondition is what makes the undo total, so it is the one thing here
/// that a fix to the undo must not weaken. A publish into a directory somebody
/// else is using is refused before anything is read. [`release::at`] could never
/// tell this caller's own file from what a killed publish left, because neither
/// carries a record, and [#485] closed the second half of that pair rather than
/// sharpening the reading: a publish assembles the artifact beside `--out` and
/// moves it there in one step, so this is the caller's file and the refusal now
/// says so. It still deletes nothing, and `--clear-killed` still deletes nothing
/// here either — the case below this one is the same directory with the flag
/// held against it. [#355] is the case that draws the line this test sits
/// beside: a directory that does carry a record gets the original message back,
/// unconditionally.
///
/// [#355]: https://github.com/headwater-ai/headwater/issues/355
/// [#485]: https://github.com/headwater-ai/headwater/issues/485
#[test]
fn an_output_directory_that_holds_a_file_is_refused_and_the_file_survives() {
    let scratch = Scratch::new("occupied-out");
    let root = publisher(&scratch, None);
    let out = scratch.path().join("artifact");
    std::fs::create_dir_all(&out).expect("the caller's directory is made");
    std::fs::write(out.join("theirs.txt"), "the caller's own file").expect("their file is written");

    let refused = package::publish(&root, "acme/fixture", &out).expect_err("it does not publish");
    let message = headwater_resolve::render_errors(&refused);
    assert!(
        message.contains("no release.yml"),
        "the refusal no longer names what the directory is missing: {message}"
    );
    assert!(
        message.contains("Check what is there before you delete it"),
        "the refusal no longer holds off from deciding what these files are: {message}"
    );
    assert_eq!(
        std::fs::read_to_string(out.join("theirs.txt")).expect("their file reads"),
        "the caller's own file"
    );
    assert_eq!(walk_files(&out), 1, "the publish wrote beside the file");
}

/// An `--out` that already holds a complete publish is refused with the
/// message this precondition has always given, unchanged by [#355]'s split.
///
/// A record that reads back is the one state [`held`] answers before looking
/// any closer: republishing over a complete artifact is refused the same way
/// regardless of whether its bytes still match the source, because that
/// question is `taxonomy resolve`'s and not this precondition's.
///
/// [#355]: https://github.com/headwater-ai/headwater/issues/355
#[test]
fn an_output_directory_that_holds_a_complete_publish_is_refused_with_the_original_message() {
    let scratch = Scratch::new("already-published");
    let root = publisher(&scratch, None);
    let out = scratch.path().join("artifact");
    package::publish(&root, "acme/fixture", &out).expect("the first publish lands");

    let refused = package::publish(&root, "acme/fixture", &out).expect_err("it does not republish");
    let message = headwater_resolve::render_errors(&refused);
    assert!(
        message.contains("the output directory holds files already"),
        "the precondition's message for a complete publish moved: {message}"
    );
    assert!(
        release::at(&out).is_ok(),
        "the first publish's record is still there to have been read"
    );
}

// ---------------------------------------------------------------------------
// `--clear-killed`, which removes the residue of a publish killed while it
// wrote straight into `--out`, and removes nothing else. #485.
//
// The two cases above are the states this must not touch. The cases below are
// the same table with the flag held against it: one state is cleared and every
// other state is left exactly as the two cases above leave it.
// ---------------------------------------------------------------------------

/// The staging path a publish derives from `out`.
fn staging_beside(out: &Path) -> PathBuf {
    let mut name = out
        .file_name()
        .expect("the output path has a name")
        .to_os_string();
    name.push("~staging");
    out.with_file_name(name)
}

/// Plant, by hand, the state a publish killed inside a direct write leaves:
/// files at `out` with no release record, and a staging directory beside it
/// holding both the marker and the note that names `names` as the path being
/// written into.
///
/// `killed_publish.rs` reaches this state with a real signal to a real process
/// inside a real mount point. That is the evidence that a kill can produce it;
/// this is the cheaper instrument for what a later run does with it once it is
/// there, and the two literals below are the ones `claim_staging` and
/// `claim_direct` write.
fn plant_a_killed_direct_write(out: &Path, names: &Path) -> PathBuf {
    let staging = staging_beside(out);
    std::fs::create_dir_all(&staging).expect("the staging directory is made");
    std::fs::write(
        staging.join(".headwater-publish-staging"),
        "an earlier run claimed this directory\n",
    )
    .expect("the marker is written");
    std::fs::write(
        staging.join(".headwater-publish-direct"),
        format!(
            "an earlier run could not move its artifact into place\nThe output path is: {}\n",
            names.display()
        ),
    )
    .expect("the note is written");
    std::fs::create_dir_all(out).expect("the output directory is made");
    std::fs::write(out.join("taxonomy.yml"), "half of an artifact\n")
        .expect("the residue is written");
    staging
}

/// **The case the flag exists to not be.** `--clear-killed` over a non-empty
/// `--out` with no staging directory beside it removes nothing, the publish
/// refuses exactly as it does without the flag, and the caller's file is still
/// there byte for byte.
///
/// The predicate the issue asked for was *files at `--out` and no release
/// record*, which is byte-for-byte what this directory is. Firing on it would
/// be the undecidable recursive delete [#355] was closed over, moved behind a
/// flag. What fires instead is the pair of files a publish writes into
/// `<out>~staging` before it starts the one write it cannot undo, and no
/// unrelated directory produces that pair.
///
/// [#355]: https://github.com/headwater-ai/headwater/issues/355
/// [#485]: https://github.com/headwater-ai/headwater/issues/485
#[test]
fn clearing_a_killed_run_removes_nothing_where_nothing_says_a_run_was_killed() {
    let scratch = Scratch::new("clear-killed-unrelated");
    let root = publisher(&scratch, None);
    let out = scratch.path().join("artifact");
    std::fs::create_dir_all(&out).expect("the caller's directory is made");
    std::fs::write(out.join("theirs.txt"), "the caller's own file").expect("their file is written");

    let cleared = package::clear_killed(&root, &out).expect("the clear reads the path");
    assert!(
        matches!(cleared, package::Cleared::Nothing),
        "the flag removed a directory that nothing says a publish wrote"
    );

    let refused = package::publish(&root, "acme/fixture", &out).expect_err("it does not publish");
    let message = headwater_resolve::render_errors(&refused);
    assert!(
        message.contains("Check what is there before you delete it"),
        "the refusal with the flag is not the refusal without it: {message}"
    );
    assert_eq!(
        std::fs::read_to_string(out.join("theirs.txt")).expect("their file reads"),
        "the caller's own file"
    );
    assert_eq!(walk_files(&out), 1, "the clear or the publish wrote here");
}

/// `--clear-killed` over the residue of a killed direct write removes both
/// paths, and the publish that follows it in the same run lands the artifact.
#[test]
fn clearing_a_killed_run_removes_both_paths_and_the_same_run_publishes() {
    let scratch = Scratch::new("clear-killed-residue");
    let root = publisher(&scratch, None);
    let out = scratch.path().join("artifact");
    let staging = plant_a_killed_direct_write(&out, &out);

    let cleared = package::clear_killed(&root, &out).expect("the clear removes the residue");
    assert!(
        matches!(cleared, package::Cleared::KilledDirectWrite { .. }),
        "the flag did not name what it removed"
    );
    // `--out` is emptied and never removed. In production it is always a mount
    // point, because `DIRECT` is written on one branch of `deliver` and that is
    // the branch a failed rename reaches, so `remove_dir_all` on it is `EBUSY`.
    // `empty`'s doc comment carries it, and
    // `the_flag_empties_a_mount_point_it_cannot_remove_and_publishes_into_it`
    // in `killed_publish.rs` measures it inside a real mount.
    assert!(
        out.is_dir(),
        "the flag removed the output path rather than emptying it"
    );
    assert_eq!(
        walk_files(&out),
        0,
        "the killed run's files are still at the output path"
    );
    assert!(
        !staging.exists(),
        "the killed run's staging directory is still beside it"
    );

    package::publish(&root, "acme/fixture", &out).expect("the same run publishes");
    assert!(
        release::at(&out).is_ok(),
        "the publish after the clear left no record"
    );
}

/// `--clear-killed` over an `--out` that carries a readable release record
/// removes nothing, whatever is beside it. A complete artifact is #486's
/// question and not this flag's.
///
/// [#486]: https://github.com/headwater-ai/headwater/issues/486
#[test]
fn clearing_a_killed_run_removes_nothing_from_an_output_that_holds_a_complete_publish() {
    let scratch = Scratch::new("clear-killed-complete");
    let root = publisher(&scratch, None);
    let out = scratch.path().join("artifact");
    package::publish(&root, "acme/fixture", &out).expect("the first publish lands");
    let before = walk_files(&out);
    let staging = staging_beside(&out);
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

    let cleared = package::clear_killed(&root, &out).expect("the clear reads the path");
    assert!(
        matches!(cleared, package::Cleared::Nothing),
        "the flag removed a complete published artifact"
    );
    assert!(
        release::at(&out).is_ok(),
        "the complete artifact's record went with the clear"
    );
    assert_eq!(walk_files(&out), before, "the complete artifact lost files");

    let refused = package::publish(&root, "acme/fixture", &out).expect_err("it does not republish");
    let message = headwater_resolve::render_errors(&refused);
    assert!(
        message.contains("the output directory holds files already"),
        "the refusal for a complete publish moved under the flag: {message}"
    );
}

/// A staging directory that names an `--out` somebody already removed by hand
/// is cleared, not refused.
///
/// The pair of files outlives the path it names, so this state is reachable: a
/// person meets the refusal, removes `--out` themselves, and the marker and the
/// note are still there. Emptying a path that is not there is emptying nothing,
/// and a recovery that failed on it would leave the pair standing forever,
/// offering a flag that could never act.
#[test]
fn clearing_a_killed_run_clears_the_staging_directory_where_the_output_path_went_by_hand() {
    let scratch = Scratch::new("clear-killed-out-gone");
    let root = publisher(&scratch, None);
    let out = scratch.path().join("artifact");
    let staging = plant_a_killed_direct_write(&out, &out);
    std::fs::remove_dir_all(&out).expect("the person removes the output path");

    let cleared = package::clear_killed(&root, &out).expect("the clear reads a path that is gone");
    assert!(
        matches!(cleared, package::Cleared::KilledDirectWrite { .. }),
        "the flag left the marker pair standing over a path that is not there"
    );
    assert!(
        !staging.exists(),
        "the killed run's own directory outlived the clear"
    );

    package::publish(&root, "acme/fixture", &out).expect("the same run publishes");
    assert!(release::at(&out).is_ok(), "the publish left no record");
}

/// A staging directory whose note names a **different** output path is not this
/// `--out`'s residue, and the flag removes nothing.
///
/// The marker and the note say *a publish was killed writing into some path*.
/// Reading the path out of the note is what turns that into *a publish was
/// killed writing into this one*, and it is one string comparison.
#[test]
fn clearing_a_killed_run_removes_nothing_where_the_note_names_another_path() {
    let scratch = Scratch::new("clear-killed-elsewhere");
    let root = publisher(&scratch, None);
    let out = scratch.path().join("artifact");
    let staging = plant_a_killed_direct_write(&out, &scratch.path().join("somewhere-else"));

    let cleared = package::clear_killed(&root, &out).expect("the clear reads the path");
    assert!(
        matches!(cleared, package::Cleared::Nothing),
        "the flag removed files a note named another path for"
    );
    assert_eq!(
        std::fs::read_to_string(out.join("taxonomy.yml")).expect("the residue reads"),
        "half of an artifact\n"
    );
    assert!(staging.exists(), "the staging directory went anyway");
}

/// **The refusal and the delete answer one question, so they read one
/// predicate.** In the state above the refusal must not offer `--clear-killed`,
/// because the flag removes nothing there and the same run repeats forever.
///
/// The message arm and the removal used to evaluate different conjunct sets:
/// the arm fired on the marker and the note both being present, and the removal
/// also asked whether the note names *this* `--out`. Between the two sits a
/// state — a note naming another path — where the message said the files were
/// this tool's and told a person to pass a flag that then did nothing, printed
/// nothing, and reprinted the same message. Two functions answering one
/// question separately is the defect
/// [#581](https://github.com/headwater-ai/headwater/issues/581) exists for, and
/// the branch that introduced this arm cited that shape while carrying it.
///
/// # What it would print if the property were absent
///
/// The refusal, with `--clear-killed` in it, for a directory the flag will not
/// touch.
#[test]
fn the_refusal_offers_the_flag_only_where_the_flag_would_remove_something() {
    let scratch = Scratch::new("clear-killed-advice");
    let root = publisher(&scratch, None);

    // The note names this `--out`: the flag clears it, so the refusal may
    // name the flag.
    let mine = scratch.path().join("mine");
    plant_a_killed_direct_write(&mine, &mine);
    let refused = package::publish(&root, "acme/fixture", &mine).expect_err("it does not publish");
    let message = headwater_resolve::render_errors(&refused);
    assert!(
        message.contains("--clear-killed"),
        "the refusal does not offer the flag where the flag would clear it: {message}"
    );

    // The note names another path: the flag removes nothing, so the refusal
    // must not send a person round the same run twice.
    let theirs = scratch.path().join("theirs");
    plant_a_killed_direct_write(&theirs, &scratch.path().join("somewhere-else"));
    let refused =
        package::publish(&root, "acme/fixture", &theirs).expect_err("it does not publish");
    let message = headwater_resolve::render_errors(&refused);
    assert!(
        !message.contains("--clear-killed"),
        "the refusal offers a flag that removes nothing here, so the same run repeats: {message}"
    );
    assert!(
        matches!(
            package::clear_killed(&root, &theirs).expect("the clear reads the path"),
            package::Cleared::Nothing
        ),
        "the flag the refusal declined to offer would in fact have removed something"
    );
}

/// A staging directory holding the marker and **no** note is what every killed
/// publish leaves, including one killed on the rename path where `--out` was
/// never touched. The flag removes nothing on it.
///
/// `DIRECT`'s doc comment in `package.rs` carries the argument: a person who
/// then fills `--out` themselves produces files at `--out`, no record, marker
/// beside it, which is byte-for-byte the state a killed direct write leaves.
#[test]
fn clearing_a_killed_run_removes_nothing_where_the_staging_directory_holds_only_the_marker() {
    let scratch = Scratch::new("clear-killed-marker-only");
    let root = publisher(&scratch, None);
    let out = scratch.path().join("artifact");
    let staging = plant_a_killed_direct_write(&out, &out);
    std::fs::remove_file(staging.join(".headwater-publish-direct")).expect("the note goes");

    let cleared = package::clear_killed(&root, &out).expect("the clear reads the path");
    assert!(
        matches!(cleared, package::Cleared::Nothing),
        "the flag removed files that only a marker spoke for"
    );
    assert_eq!(
        std::fs::read_to_string(out.join("taxonomy.yml")).expect("the residue reads"),
        "half of an artifact\n"
    );
}

/// `--clear-killed` on an `--out` that is not there at all is not an error. The
/// flag is a recovery a person passes without first checking whether they need
/// it, and a publish into a fresh path is the ordinary case.
#[test]
fn clearing_a_killed_run_is_quiet_where_the_output_path_is_absent() {
    let scratch = Scratch::new("clear-killed-absent");
    let root = publisher(&scratch, None);
    let out = scratch.path().join("artifact");

    let cleared =
        package::clear_killed(&root, &out).expect("the clear reads a path that is not there");
    assert!(
        matches!(cleared, package::Cleared::Nothing),
        "the flag claims to have removed a path that was never there"
    );
    package::publish(&root, "acme/fixture", &out).expect("the same run publishes");
    assert!(release::at(&out).is_ok(), "the publish left no record");
}

/// A directory that holds artifact-shaped files and no release record, and what
/// the next run says about it, which is [#355]'s third Done-when clause.
///
/// It plants the state directly, the same way
/// [`publisher_that_fails_inside_the_write`] plants the state a returned error
/// unwinds from. The two cases are `held`'s two branches.
///
/// **This case used to be named for a kill, and it never sent one.** It plants a
/// state and reads a message, which is evidence about the message and no
/// evidence at all about what a kill can reach. `killed_publish.rs` is where the
/// second question is asked, of a real process and a real signal, and it is why
/// the refusal below no longer offers a kill as the explanation: a publish
/// assembles the artifact beside `--out` and moves it there in one step, so what
/// is here is somebody else's.
///
/// [#355]: https://github.com/headwater-ai/headwater/issues/355
#[test]
fn files_at_the_output_path_with_no_record_are_reported_and_not_silently_repaired() {
    let scratch = Scratch::new("killed-mid-write");
    let root = publisher(&scratch, None);
    let out = scratch.path().join("artifact");
    package::publish(&root, "acme/fixture", &out).expect("a first publish stages the real shape");
    std::fs::remove_file(out.join(release::RECORD))
        .expect("dropping the record is what a kill before it was written leaves");

    let refused = package::publish(&root, "acme/fixture", &out).expect_err("it does not publish");
    let message = headwater_resolve::render_errors(&refused);
    assert!(
        message.contains("no release.yml"),
        "the refusal does not name the missing record: {message}"
    );
    assert!(
        message.contains("a killed run leaves this directory as it found it"),
        "the refusal no longer says what a kill cannot reach: {message}"
    );
    assert!(
        !message.contains("a run killed while writing this artifact would leave exactly this"),
        "the refusal still offers a kill as the explanation for this state: {message}"
    );
    assert!(
        matches!(release::at(&out), Err(ReleaseError::Absent(_))),
        "the planted state still has no record for the assertions above to be about"
    );
    assert!(
        out.join("package.yml").exists(),
        "the planted files are untouched"
    );
}

/// Every file under a directory, counted.
/// The three files a vendored `acme/fixture` leaves under `.headwater/packages/`, sorted.
///
/// The cases below read the whole directory rather than asking `find_version`,
/// because a partial tree answers `find_version` correctly as long as the
/// manifest is one of the files that survived. That is exactly the state
/// [#312](https://github.com/headwater-ai/headwater/issues/312) is about.
fn installed_files(adopter: &Path) -> Vec<String> {
    let at = adopter.join(package::PACKAGES).join("acme-fixture");
    let Ok(entries) = std::fs::read_dir(&at) else {
        return Vec::new();
    };
    let mut names: Vec<String> = entries
        .filter_map(|entry| entry.ok())
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

/// An adopter holding `acme/fixture` 1.0.0, and the artifact it came from.
fn adopter_holding(scratch: &Scratch) -> (PathBuf, PathBuf, String) {
    let root = publisher_declaring_at(scratch, "publisher", "acme/fixture", "1.0.0");
    let out = scratch.path().join("artifact-1");
    let first = package::publish(&root, "acme/fixture", &out).expect("1.0.0 publishes");

    let adopter = scratch.path().join("adopter");
    std::fs::create_dir_all(&adopter).expect("the adopter root is made");
    package::vendor(&adopter, &out, &first.digest).expect("the first vendor lands");
    assert_eq!(
        installed_files(&adopter),
        vec![
            "package.yml".to_string(),
            "release.yml".to_string(),
            "taxonomy.yml".to_string()
        ],
        "the first vendor did not install the whole package"
    );
    (adopter, out, first.digest)
}

/// A `.headwater/packages/` this process cannot write takes nothing from the package that
/// is installed, and the verb is not locked out of its own repair.
///
/// # The state this pins is worse than a partial tree
///
/// `remove_dir_all(&target)` needed write on the target to empty it and write
/// on `.headwater/packages/` to unlink the target itself. Mode `0500` on `.headwater/packages/` grants
/// the first and refuses the second, so the removal emptied the adopter's
/// installed package and then failed. The verb printed `nothing was vendored`
/// over a directory it had just emptied, `find_version` answered `None`, and —
/// the part no message said — the empty directory carries no release record, so
/// **every later run took the maintained-package arm and refused to touch it**.
/// The adopter's recovery was `rm -rf` by hand.
///
/// So the third vendor here is the sharpest assertion in the case. It is the
/// one that says the verb can still repair the state a failure left.
///
/// The mode is the injection because no source-side failure can reach the copy:
/// `release::verify` walks the whole artifact tree, so every byte the copy reads
/// has already been read and any unreadable file is refused before this.
#[cfg(unix)]
#[test]
fn a_packages_directory_that_cannot_be_written_takes_nothing_from_the_installed_package() {
    let scratch = Scratch::new("locked-packages");
    if !modes_hold(&scratch) {
        eprintln!("skipped: this process is root, and root writes through mode 0500");
        return;
    }
    let (adopter, out, digest) = adopter_holding(&scratch);

    let packages = adopter.join(package::PACKAGES);
    mode(&packages, 0o500);
    let refused = package::vendor(&adopter, &out, &digest);
    mode(&packages, 0o700);

    let errors =
        refused.expect_err("a `.headwater/packages/` that cannot be written refuses the vendor");

    // The state comes first, because the state is the defect and the sentence
    // about it is the clause underneath.
    assert_eq!(
        installed_files(&adopter),
        vec![
            "package.yml".to_string(),
            "release.yml".to_string(),
            "taxonomy.yml".to_string()
        ],
        "the failed vendor took files out of the package the adopter had installed"
    );
    assert_eq!(
        package::find_version(&adopter, "acme/fixture"),
        Some("1.0.0".to_string()),
        "the installed package no longer resolves after a vendor that refused"
    );

    let said = errors
        .iter()
        .map(|error| format!("{error}"))
        .collect::<Vec<_>>()
        .join("\n");
    assert!(
        said.contains("~staging") && said.contains("acme-fixture"),
        "the refusal does not name the staging path it could not make: {said}"
    );
    assert!(
        said.contains("still the package that was installed"),
        "the refusal does not say the installed package is untouched: {said}"
    );

    package::vendor(&adopter, &out, &digest).expect(
        "the verb can still vendor over the package once `.headwater/packages/` is writable again",
    );
    assert_eq!(
        packages_under(&adopter),
        vec!["acme-fixture".to_string()],
        "a scratch directory survived a vendor that succeeded"
    );
}

/// Vendoring a package over itself installs it, and does not empty it.
///
/// # This case is what decides the shape of the repair
///
/// The artifact path and the target are one directory. Under the old write half
/// `remove_dir_all(&target)` removed the artifact, `copy_tree` then created the
/// directory again and copied nothing into it, and the verb exited **0** with a
/// success message naming the release over an empty directory.
///
/// **The assertion that does the work is `expect`, not survival.** Two plausible
/// repairs both leave the old tree standing and both are wrong here: an unwind
/// that copies the target aside, removes it, and copies the artifact in reaches
/// `copy_tree` with an empty source and exits 0 over an empty directory; an
/// unwind that renames the target aside first no longer finds the artifact and
/// refuses with `ENOENT`. Only staging the copy while the artifact still stands,
/// then swapping, exits 0 with the package installed.
#[test]
fn vendoring_a_package_over_itself_installs_it() {
    let scratch = Scratch::new("over-itself");
    let (adopter, _, digest) = adopter_holding(&scratch);

    let installed = adopter.join(package::PACKAGES).join("acme-fixture");
    package::vendor(&adopter, &installed, &digest)
        .expect("an artifact that is the installed package vendors over itself");

    assert_eq!(
        installed_files(&adopter),
        vec![
            "package.yml".to_string(),
            "release.yml".to_string(),
            "taxonomy.yml".to_string()
        ],
        "vendoring the package over itself did not leave the whole package"
    );
    assert_eq!(
        package::find_version(&adopter, "acme/fixture"),
        Some("1.0.0".to_string()),
        "the package no longer resolves after vendoring it over itself"
    );
    assert_eq!(
        packages_under(&adopter),
        vec!["acme-fixture".to_string()],
        "vendoring the package over itself left a second directory behind"
    );
}

/// A first vendor whose copy fails leaves nothing under `.headwater/packages/`, rather than
/// the part of the tree it had written.
///
/// The other half of the clause the case above holds: where nothing is
/// installed, *the tree that was there before* is nothing, and that is the state
/// the adopter must be left in. `.headwater/packages/` is made by hand at mode `0500` so
/// the copy is refused rather than the directory listing.
#[cfg(unix)]
#[test]
fn a_first_vendor_whose_copy_fails_installs_no_part_of_the_package() {
    let scratch = Scratch::new("fresh-fails");
    if !modes_hold(&scratch) {
        eprintln!("skipped: this process is root, and root writes through mode 0500");
        return;
    }
    let root = publisher_declaring_at(&scratch, "publisher", "acme/fixture", "1.0.0");
    let out = scratch.path().join("artifact-1");
    let record = package::publish(&root, "acme/fixture", &out).expect("1.0.0 publishes");

    let adopter = scratch.path().join("adopter");
    let packages = adopter.join(package::PACKAGES);
    std::fs::create_dir_all(&packages).expect("the adopter holds an empty `.headwater/packages/`");

    mode(&packages, 0o500);
    let refused = package::vendor(&adopter, &out, &record.digest);
    mode(&packages, 0o700);

    let errors =
        refused.expect_err("a `.headwater/packages/` that cannot be written refuses the vendor");

    assert!(
        !packages.join("acme-fixture").exists(),
        "a vendor that refused left a directory at `.headwater/packages/acme-fixture`"
    );
    assert_eq!(
        packages_under(&adopter),
        Vec::<String>::new(),
        "a vendor that refused left something under `.headwater/packages/`"
    );

    let said = errors
        .iter()
        .map(|error| format!("{error}"))
        .collect::<Vec<_>>()
        .join("\n");
    assert!(
        said.contains("nothing is installed at `.headwater/packages/acme-fixture`"),
        "the refusal does not say that nothing was installed: {said}"
    );
}

/// An artifact directory that holds `.headwater/packages/` inside it is refused before a
/// byte is staged.
///
/// `copy_tree` calls `create_dir_all(to)` before `read_dir(from)`, so a
/// destination inside the source is listed by its own copy and the recursion
/// descends into what it is writing. Staging does not fix that and would make it
/// new: today's destination is inside the source in this shape too.
///
/// **The adopter root here is itself the artifact**, which is the cheapest tree
/// that `release::verify` accepts at a path above `.headwater/packages/`. That is the
/// `headwater taxonomy vendor .` shape.
#[test]
fn an_artifact_that_holds_the_target_inside_it_is_refused() {
    let scratch = Scratch::new("artifact-above");
    let root = publisher_declaring_at(&scratch, "publisher", "acme/fixture", "1.0.0");
    let out = scratch.path().join("artifact-1");
    let record = package::publish(&root, "acme/fixture", &out).expect("1.0.0 publishes");

    // The adopter root is the artifact, so `<root>/.headwater/packages/acme-fixture` is a
    // path inside the directory being vendored.
    let adopter = scratch.path().join("adopter");
    std::fs::create_dir_all(&adopter).expect("the adopter root is made");
    for name in ["package.yml", "taxonomy.yml", "release.yml"] {
        std::fs::copy(out.join(name), adopter.join(name)).expect("the artifact is copied over");
    }

    let errors = package::vendor(&adopter, &adopter, &record.digest)
        .expect_err("an artifact that holds the target inside it is refused");
    let said = errors
        .iter()
        .map(|error| format!("{error}"))
        .collect::<Vec<_>>()
        .join("\n");
    assert!(
        said.contains("inside itself"),
        "the refusal does not say the copy would descend into its own output: {said}"
    );
    assert!(
        !adopter.join(package::PACKAGES).exists(),
        "the refusal came after something had already been staged under `.headwater/packages/`"
    );
}

/// A directory this verb stages into never wins the lookup, and the next run
/// clears the one an earlier run left.
///
/// # Two properties of one name, and both of them are load-bearing for `find`
///
/// [`package::find_version`] goes through the one listing of `.headwater/packages/` this
/// engine has. It sorts the entries and returns the first whose manifest
/// declares the name, with no filter on the name of the entry itself, so a
/// staging tree — which carries a manifest like any other — answers the lookup
/// if it sorts first. A dot-prefixed name does sort first, measured. `~` is
/// 0x7E, and the highest byte the package-name grammar admits is `z` at 0x7A, so
/// the two names this verb writes sort after every package directory and no
/// package can be created under one of them.
///
/// **The vendor at the end is what holds the second property.** The residues
/// here are planted by hand, because a vendor that succeeded leaves none, and a
/// verb whose staging names did not match these would walk past them and leave
/// them standing. So the last assertion says the names in this file are the
/// names the verb writes, which is the half a planted residue cannot say by
/// itself.
#[test]
fn a_directory_this_verb_stages_into_never_wins_the_lookup() {
    let scratch = Scratch::new("staging-shadow");
    let (adopter, _, _) = adopter_holding(&scratch);
    let packages = adopter.join(package::PACKAGES);

    let residues = [
        package::staging_path(&packages, "acme-fixture"),
        packages.join(format!("acme-fixture{}", package::ASIDE)),
    ];
    for residue in residues {
        plant_residue(
            &residue,
            "package: acme/fixture\nversion: 9.9.9\ncontents:\n  taxonomy: taxonomy.yml\n",
        );
    }

    assert_eq!(
        package::find_version(&adopter, "acme/fixture"),
        Some("1.0.0".to_string()),
        "a directory this verb stages into answered the lookup instead of the installed package"
    );

    let later_root = publisher_declaring_at(&scratch, "later", "acme/fixture", "2.0.0");
    let later_out = scratch.path().join("artifact-2");
    let later = package::publish(&later_root, "acme/fixture", &later_out).expect("2.0.0 publishes");
    package::vendor(&adopter, &later_out, &later.digest).expect("2.0.0 vendors over 1.0.0");

    assert_eq!(
        package::find_version(&adopter, "acme/fixture"),
        Some("2.0.0".to_string()),
        "the upgrade did not land over the residues"
    );
    assert_eq!(
        packages_under(&adopter),
        vec!["acme-fixture".to_string()],
        "the vendor left the residues of an earlier run standing, so the names this file plants \
         are not the names the verb writes"
    );
}

/// A plain retry vendor of a package killed mid-swap still lands, because the
/// collision check excludes this run's own staging and aside paths.
///
/// #354's own hardening must not regress #312's self-heal. [`vendor`]'s doc
/// comment already states the reachable state: a kill inside the one-rename
/// window leaves the installed package complete under `<name>~aside`, and
/// [`package::find`] answers from it in the meantime. The staging residue
/// under `.headwater/packages/~staging/<name>` never answers a lookup at all, complete
/// or not, which is [#357](https://github.com/headwater-ai/headwater/issues/357).
/// The *next* `vendor` of that same package is what clears both residues,
/// which is the self-heal [#312](https://github.com/headwater-ai/headwater/issues/312)
/// asked for. A version of #354's new check that compared only
/// `found_at != target` — without excluding `staged` and `aside` — would run
/// before that clearing, find the same package resolving from `<name>~aside`,
/// and refuse the legitimate retry. This proves the exclusion holds: the
/// residues are planted by hand exactly as
/// [`a_directory_this_verb_stages_into_never_wins_the_lookup`] plants them,
/// with the target itself removed first to stand in for the kill, and the
/// plain retry below must still succeed.
#[test]
fn a_plain_retry_after_a_kill_mid_swap_still_lands() {
    let scratch = Scratch::new("kill-mid-swap-retry");
    let (adopter, _, _) = adopter_holding(&scratch);

    // Simulate a kill mid-swap: the target is gone, and both siblings stand,
    // each declaring the package that was installed.
    let packages = adopter.join(package::PACKAGES);
    std::fs::remove_dir_all(packages.join("acme-fixture"))
        .expect("the target is cleared to simulate the kill");
    let residues = [
        package::staging_path(&packages, "acme-fixture"),
        packages.join(format!("acme-fixture{}", package::ASIDE)),
    ];
    for residue in residues {
        plant_residue(
            &residue,
            "package: acme/fixture\nversion: 1.0.0\ncontents:\n  taxonomy: taxonomy.yml\n",
        );
    }
    assert_eq!(
        package::find_version(&adopter, "acme/fixture"),
        Some("1.0.0".to_string()),
        "the aside residue should still answer the lookup, per vendor's own doc comment"
    );

    // A plain retry of the same package must self-heal rather than be refused
    // as a collision with itself.
    let retry_root = publisher_declaring_at(&scratch, "retry", "acme/fixture", "1.0.0");
    let retry_out = scratch.path().join("artifact-retry");
    let retry =
        package::publish(&retry_root, "acme/fixture", &retry_out).expect("the retry publishes");
    package::vendor(&adopter, &retry_out, &retry.digest).expect(
        "a retry of the same package must land, not be refused as though it collided with \
         itself",
    );

    assert_eq!(
        packages_under(&adopter),
        vec!["acme-fixture".to_string()],
        "the retry did not clear the residues an earlier, killed run left"
    );
}

/// An artifact that is one of the directories this verb stages through is
/// refused, and the artifact is still there.
///
/// # The reachable state, and why the natural gesture is the destructive one
///
/// A run killed after the staging copy and before the first rename leaves
/// exactly `.headwater/packages/~staging/<name>`, complete, with nothing at the target.
/// [`find`] never reads it there, which is what
/// [#357](https://github.com/headwater-ai/headwater/issues/357) closes: this
/// state does not resolve at all, complete or not, until a further `vendor`
/// clears it. A run killed between the two renames leaves
/// `.headwater/packages/<name>~aside`, complete, with nothing at the target, and `find`
/// does read that one — it is a flat sibling of the target, one level down
/// like any package — which is the state
/// [#312](https://github.com/headwater-ai/headwater/issues/312) asked to keep
/// resolving. The aside case is where the adopter holds one copy of the
/// package under a name they did not choose, and pointing this verb at it is
/// what finishing the install looks like from outside; the refusal there says
/// the package "is complete under `.headwater/packages/<name>~aside`", so the message
/// names the directory the gesture would use.
///
/// The first step of the write phase clears both of those paths. Handed one of
/// them as the artifact, the verb deletes the artifact it verified moments
/// earlier. `copy_tree` then calls `create_dir_all(to)` before `read_dir(from)`,
/// and for the staging path `to` and `from` are one directory, so the delete is
/// undone as an empty directory, the listing succeeds over it, nothing copies,
/// the swap installs it and the verb **exits 0 over an empty package** with a
/// success line naming the release. The aside path fails `read_dir` instead and
/// refuses, having eaten the adopter's only complete copy.
///
/// So this is [#312](https://github.com/headwater-ai/headwater/issues/312)'s own
/// defect, reachable only through a state the fix for it creates.
#[test]
fn an_artifact_that_is_a_directory_this_verb_stages_through_is_refused() {
    for kind in ["staging", "aside"] {
        let case = format!("staged-as-artifact-{kind}");
        let scratch = Scratch::new(&case);
        let (adopter, _, digest) = adopter_holding(&scratch);
        let packages = adopter.join(package::PACKAGES);

        // The state a kill leaves: one complete copy, under the sibling name,
        // and nothing at the target.
        let residue = match kind {
            "staging" => package::staging_path(&packages, "acme-fixture"),
            _ => packages.join(format!("acme-fixture{}", package::ASIDE)),
        };
        if let Some(parent) = residue.parent() {
            std::fs::create_dir_all(parent).expect("the residue's parent exists");
        }
        std::fs::rename(packages.join("acme-fixture"), &residue)
            .expect("the package moves to the name a kill would leave it under");

        let errors = package::vendor(&adopter, &residue, &digest)
            .expect_err("an artifact that is a directory this verb stages through is refused");

        let mut left: Vec<String> = std::fs::read_dir(&residue)
            .expect("the artifact this verb refused is still a directory")
            .filter_map(|entry| entry.ok())
            .map(|entry| entry.file_name().to_string_lossy().into_owned())
            .collect();
        left.sort();
        assert_eq!(
            left,
            vec![
                "package.yml".to_string(),
                "release.yml".to_string(),
                "taxonomy.yml".to_string()
            ],
            "the verb took files out of the artifact it was handed"
        );
        match kind {
            "aside" => assert_eq!(
                package::find_version(&adopter, "acme/fixture"),
                Some("1.0.0".to_string()),
                "the package the adopter still held stopped resolving"
            ),
            _ => assert_eq!(
                package::find_version(&adopter, "acme/fixture"),
                None,
                "a residue under `~staging/` resolved, which #357 says it must not, complete or not"
            ),
        }

        let said = errors
            .iter()
            .map(|error| format!("{error}"))
            .collect::<Vec<_>>()
            .join("\n");
        assert!(
            said.contains("cannot also be the artifact to install"),
            "the refusal does not say why this directory cannot be the artifact: {said}"
        );

        // And the gesture that does work is the one the refusal names.
        let moved = scratch.path().join(format!("moved-{kind}"));
        std::fs::rename(&residue, &moved)
            .expect("the artifact moves out of `.headwater/packages/`");
        package::vendor(&adopter, &moved, &digest)
            .expect("the artifact vendors once it sits outside `.headwater/packages/`");
        assert_eq!(
            packages_under(&adopter),
            vec!["acme-fixture".to_string()],
            "the install from outside `.headwater/packages/` did not land cleanly"
        );
    }
}

/// A file left in the staging directory by an earlier run does not reach the
/// package this run installs.
///
/// # The regression this exists for passes every other case in this file
///
/// The write phase clears both sibling paths before it stages. Clearing only
/// the aside path, and leaving the staging path as it is, passes 48 of the 49
/// cases here: `copy_tree` calls `create_dir_all` on a directory that is
/// already there, writes the artifact over the top of whatever it holds, and
/// the swap then installs the union of the two. Every assertion about the
/// *artifact's* files still holds. What does not hold is that the installed
/// package is only the artifact.
///
/// So the assertion is over a file that no artifact carries. A stale staging
/// directory is what a run killed inside the staging copy leaves, which is a
/// state this change creates and the doc comment on `vendor` records, so this
/// is not a hypothetical input.
#[test]
fn a_file_an_earlier_run_left_in_the_staging_directory_is_not_installed() {
    let scratch = Scratch::new("stale-staging");
    let (adopter, _, _) = adopter_holding(&scratch);

    let stale = package::staging_path(&adopter.join(package::PACKAGES), "acme-fixture");
    std::fs::create_dir_all(&stale).expect("the stale staging directory is made");
    std::fs::write(stale.join("poison.txt"), "not from any artifact")
        .expect("the stale directory holds a file no artifact carries");

    let later_root = publisher_declaring_at(&scratch, "later", "acme/fixture", "2.0.0");
    let later_out = scratch.path().join("artifact-2");
    let later = package::publish(&later_root, "acme/fixture", &later_out).expect("2.0.0 publishes");
    package::vendor(&adopter, &later_out, &later.digest).expect("2.0.0 vendors over 1.0.0");

    assert_eq!(
        installed_files(&adopter),
        vec![
            "package.yml".to_string(),
            "release.yml".to_string(),
            "taxonomy.yml".to_string()
        ],
        "a file an earlier run left in the staging directory reached the installed package"
    );
    assert_eq!(
        package::find_version(&adopter, "acme/fixture"),
        Some("2.0.0".to_string()),
        "the upgrade did not land over the stale staging directory"
    );
    assert_eq!(
        packages_under(&adopter),
        vec!["acme-fixture".to_string()],
        "the stale staging directory is still there after a vendor that succeeded"
    );
}

/// A partial staging tree with a readable manifest and nothing installed does
/// not resolve, on a first install.
///
/// This is [#357](https://github.com/headwater-ai/headwater/issues/357)'s own
/// Done-when: a residue under `.headwater/packages/~staging/<name>` carries a manifest
/// like any other package directory, but [`find`] reads only one level of
/// `.headwater/packages/`, and `.headwater/packages/~staging` itself carries no manifest beside it.
/// So the residue never reaches the comparison that would answer this lookup,
/// whether it is complete or, as here, missing everything but its manifest.
#[test]
fn a_partial_staging_tree_with_no_package_installed_does_not_resolve() {
    let scratch = Scratch::new("partial-staging-first-install");
    let adopter = scratch.path().join("adopter");
    std::fs::create_dir_all(adopter.join(package::PACKAGES)).expect("adopter root");

    let staging = package::staging_path(&adopter.join(package::PACKAGES), "acme-fixture");
    std::fs::create_dir_all(&staging).expect("the partial staging tree is made");
    std::fs::write(
        staging.join(package::MANIFEST),
        "package: acme/fixture\nversion: 1.0.0\ncontents:\n  taxonomy: taxonomy.yml\n",
    )
    .expect("the residue carries a readable manifest, and nothing else");

    assert_eq!(
        package::find_version(&adopter, "acme/fixture"),
        None,
        "a partial staging tree resolved as though it were the installed package"
    );
    assert_eq!(
        packages_under(&adopter),
        vec!["~staging".to_string()],
        ".headwater/packages/ should hold only the shared staging parent, not a package name"
    );
}

/// A successful vendor of a first install leaves no shared staging parent
/// behind.
///
/// The other cases in this file assert `packages_under` after an upgrade,
/// which would already fail if `~staging` survived — this one pins the
/// fresh-install case on its own and names the path directly, since a shared
/// parent standing after a clean run is exactly what
/// [#357](https://github.com/headwater-ai/headwater/issues/357)'s cost —
/// removing it on every exit path — is about.
#[test]
fn a_successful_first_vendor_removes_the_shared_staging_parent() {
    let scratch = Scratch::new("staging-parent-tidied");
    let root = publisher_declaring_at(&scratch, "publisher", "acme/fixture", "1.0.0");
    let out = scratch.path().join("artifact-1");
    let record = package::publish(&root, "acme/fixture", &out).expect("1.0.0 publishes");

    let adopter = scratch.path().join("adopter");
    std::fs::create_dir_all(&adopter).expect("the adopter root is made");
    package::vendor(&adopter, &out, &record.digest).expect("the vendor lands");

    let staging_root = adopter.join(package::PACKAGES).join(package::STAGING);
    assert!(
        !staging_root.exists(),
        "a successful vendor left the shared staging parent behind"
    );
}

/// A copy failure still removes the shared staging parent this run created.
///
/// The parent is made by `create_dir_all` inside `copy_tree`'s first call, and
/// mode `0500` set here on the parent itself — rather than on `.headwater/packages/` as
/// the other permission-injected cases in this file do — blocks only the leaf
/// underneath: the one write the copy needs and the one this run made. That
/// isolates the copy-phase cleanup site from the earlier `clear` calls and
/// from the read phase above them, both of which still succeed. `remove_dir`
/// on the now-empty parent needs write only on `.headwater/packages/`, which this mode
/// leaves alone, so the assertion below needs no mode restored first.
#[cfg(unix)]
#[test]
fn a_copy_failure_still_removes_the_shared_staging_parent_it_created() {
    let scratch = Scratch::new("copy-fails-tidies-parent");
    if !modes_hold(&scratch) {
        eprintln!("skipped: this process is root, and root writes through mode 0500");
        return;
    }
    let root = publisher_declaring_at(&scratch, "publisher", "acme/fixture", "1.0.0");
    let out = scratch.path().join("artifact-1");
    let record = package::publish(&root, "acme/fixture", &out).expect("1.0.0 publishes");

    let adopter = scratch.path().join("adopter");
    let packages = adopter.join(package::PACKAGES);
    std::fs::create_dir_all(&packages).expect("the adopter holds an empty `.headwater/packages/`");
    let staging_root = packages.join(package::STAGING);
    std::fs::create_dir_all(&staging_root).expect(
        "the shared staging parent exists already, as a concurrent sibling's vendor might leave it",
    );
    mode(&staging_root, 0o500);

    let refused = package::vendor(&adopter, &out, &record.digest);
    refused.expect_err("a staging parent this run cannot write into refuses the vendor");

    assert!(
        !staging_root.exists(),
        "a copy failure left the shared staging parent behind"
    );
}

/// A vendor's cleanup never removes another package's own staging
/// subdirectory, or the shared parent while that subdirectory still stands.
///
/// Two concurrent vendors of different packages now share the literal
/// `.headwater/packages/~staging` parent as a mkdir/rmdir target, which they did not
/// before this repair — each used to write its own flat `<name>~staged`
/// sibling and never touched the other's path at all. [`tidy`]'s
/// non-recursive `remove_dir`, rather than `remove_dir_all`, is the safety
/// property, and this plants a second package's own subdirectory under the
/// shared parent before vendoring the first, so the parent is never empty at
/// the moment this run's own cleanup runs.
#[test]
fn a_concurrent_siblings_staging_subdirectory_is_never_touched() {
    let scratch = Scratch::new("concurrent-sibling-staging");
    let root = publisher_declaring_at(&scratch, "publisher", "acme/fixture", "1.0.0");
    let out = scratch.path().join("artifact-1");
    let record = package::publish(&root, "acme/fixture", &out).expect("1.0.0 publishes");

    let adopter = scratch.path().join("adopter");
    let packages = adopter.join(package::PACKAGES);
    std::fs::create_dir_all(&packages).expect("the adopter holds an empty `.headwater/packages/`");

    // A sibling package's own vendor is staging into the shared parent right
    // now, and this run must neither remove it nor be blocked by it.
    let sibling = package::staging_path(&packages, "widgets-core-schema");
    std::fs::create_dir_all(&sibling).expect("the sibling's own staging subdirectory exists");
    std::fs::write(
        sibling.join("marker.txt"),
        "the sibling's own scratch, mid-copy",
    )
    .expect("the sibling's own file is there");

    package::vendor(&adopter, &out, &record.digest).expect("the vendor of the other package lands");

    assert_eq!(
        package::find_version(&adopter, "acme/fixture"),
        Some("1.0.0".to_string()),
        "the vendor that ran alongside a sibling's staging subdirectory did not land"
    );
    let staging_root = packages.join(package::STAGING);
    assert!(
        staging_root.exists(),
        "the shared staging parent was removed while a sibling's own subdirectory still stood in it"
    );
    assert!(
        sibling.join("marker.txt").exists(),
        "a concurrent sibling's own staging subdirectory was touched by this run's cleanup"
    );
    assert_eq!(
        packages_under(&adopter),
        vec!["acme-fixture".to_string(), package::STAGING.to_string()],
        "the successful vendor left something under `.headwater/packages/` besides the package and the \
         still-occupied shared parent"
    );
}

fn walk_files(at: &Path) -> usize {
    std::fs::read_dir(at)
        .expect("the directory reads")
        .filter_map(Result::ok)
        .map(|entry| match entry.path().is_dir() {
            true => walk_files(&entry.path()),
            false => 1,
        })
        .sum()
}

/// #336's first fixture: hand-editing the vendored taxonomy source, bypassing
/// `vendor` entirely, is what `taxonomy resolve --check` exists to catch.
///
/// The committed lock records a digest of each source's raw text
/// (`headwater_lock::write` hashes `source.text`, and [`Source`]'s own doc
/// comment states why: "the lock records a digest of it, so that a stale lock
/// can name the file that moved without resolving anything"). This proves the
/// half of that claim [`package::sources`] is responsible for: a hand edit to
/// the vendored file, made without going through `vendor`, changes the text
/// that a second call to [`package::sources`] reads back, which is what makes
/// a previously-recorded digest of it stale.
///
/// The corruption is a single appended comment line in the vendored
/// `taxonomy.yml`, written directly to the file `vendor` installed rather than
/// through any verb of this engine — the shape #336's adjudication asked for,
/// "bypassing `vendor` itself".
#[test]
fn hand_editing_the_vendored_taxonomy_source_moves_the_digest_a_lock_would_hold() {
    let scratch = Scratch::new("hand-edited-vendored-source");
    let (adopter, _, digest) = adopter_holding(&scratch);

    let consumer = package::Consumer {
        package: "acme/fixture".to_string(),
        version: "1.0.0".to_string(),
        bundles: Vec::new(),
        digest: Some(digest.clone()),
        location: None,
        overlay: None,
        corpus_roots: vec!["docs".to_string()],
        corpus_root_ids: Vec::new(),
        namespace: None,
        harness: Ok(None),
        exclusions: Vec::new(),
        sites: Vec::new(),
        engine: None,
        engine_label: None,
        descriptor_committed: true,
        delivered: Vec::new(),
    };

    // The digest a `taxonomy resolve` run would have recorded in the lock for
    // the base source, over the package exactly as `vendor` installed it.
    let sources = package::sources(&adopter, &consumer).expect("the vendored package resolves");
    let base = sources
        .iter()
        .find(|source| source.role == headwater_resolve::Role::Taxonomy)
        .expect("the base source is one of them");
    let digest_before = headwater_hash::digest(base.text.as_bytes());

    // Nothing here goes through `vendor`. This is a person, or a script, that
    // reached into `.headwater/packages/` directly.
    let taxonomy = adopter
        .join(package::PACKAGES)
        .join("acme-fixture")
        .join("taxonomy.yml");
    let before_edit = std::fs::read_to_string(&taxonomy).expect("the vendored source reads");
    let mut edited = before_edit.clone();
    edited.push_str("\n# a hand edit, never written by `vendor`\n");
    std::fs::write(&taxonomy, &edited).expect("the hand edit writes");
    assert_ne!(
        before_edit, edited,
        "the corruption did not change the file it was meant to change"
    );

    // The same read, over the tree as it stands now.
    let sources_after =
        package::sources(&adopter, &consumer).expect("the edited package still resolves");
    let base_after = sources_after
        .iter()
        .find(|source| source.role == headwater_resolve::Role::Taxonomy)
        .expect("the base source is still one of them");
    let digest_after = headwater_hash::digest(base_after.text.as_bytes());

    assert_ne!(
        digest_before, digest_after,
        "hand-editing the vendored taxonomy source did not move the digest a committed lock \
         would hold for it, so `taxonomy resolve --check` would have read the edited bytes as \
         unchanged"
    );
}

/// #336's second fixture: corrupting the vendored release record's declared
/// digest, after a real vendor, reopens `pin.current` even though the lock
/// above is untouched.
///
/// `headwater_conformance::pin_current` (`crates/conformance/src/lib.rs`)
/// reads `release::at(directory)` and compares `record.digest` against the
/// consumer's pin. This exercises `release::at` directly rather than pulling
/// in `headwater-conformance` as a second dev-dependency: the comparison
/// `pin_current` runs is exactly the one [`release::read`] makes internally,
/// between the header's declared digest and the digest recomputed over the
/// member list beside it, and that comparison lives in this crate.
#[test]
fn corrupting_the_vendored_release_records_digest_reopens_pin_current() {
    let scratch = Scratch::new("corrupted-release-record");
    let (adopter, _, digest) = adopter_holding(&scratch);
    let installed = adopter.join(package::PACKAGES).join("acme-fixture");

    // Sanity: before the corruption, the pin this fixture will read is met,
    // the same way `pin_current` reports `Verdict::Met` when the two digests
    // agree.
    let before = release::at(&installed).expect("the freshly vendored record reads");
    assert_eq!(
        before.digest, digest,
        "the freshly vendored artifact does not carry the pinned digest"
    );

    // Corrupt the declared digest in the header, leaving the member list under
    // it untouched. This is exactly a withdrawal: the record no longer states
    // an accurate account of the bytes it lists.
    let record = installed.join(release::RECORD);
    let text = std::fs::read_to_string(&record).expect("the release record reads");
    let corrupted = text.replacen(
        &digest,
        "sha256:0000000000000000000000000000000000000000000000000000000000000000",
        1,
    );
    assert_ne!(
        text, corrupted,
        "the digest to corrupt was not found in the record"
    );
    std::fs::write(&record, corrupted).expect("the corrupted record writes");

    let after = release::at(&installed);
    let error = after.expect_err(
        "a release record whose declared digest disagrees with its own member list must not read \
         as a valid release",
    );
    assert!(
        matches!(error, ReleaseError::RecordMoved { .. }),
        "the corruption was not reported as the record's own digest disagreeing with its member \
         list: {error:?}"
    );

    // `pin_current` reports exactly this shape of error as a gap, on the same
    // terms as every other unreadable record — `Verdict::Gap(other.to_string())`
    // in `crates/conformance/src/lib.rs`. The message names both digests, which
    // is what a reader of the reopened gap needs.
    let message = error.to_string();
    assert!(
        message.contains("The record was edited after it was written"),
        "the refusal does not say the record was edited after it was written: {message}"
    );
}

/// Every file the corrected manifest block of [distribution and federation's example](../../../../docs/spec/distribution-and-federation.md#publishing)
/// names, so `publish` sees exactly what a publisher who copied that block
/// would hand it.
///
/// `broken` places `bundles` and `migrations` at the manifest's top level,
/// which is where the example read before this fix moved them under
/// `contents`. The directories on disk are identical either way — only the
/// manifest's own placement of the two keys differs — because the defect this
/// fixture exists for is exactly that placement, and not a missing file.
fn spec_seven_example(scratch: &Scratch, at: &str, broken: bool) -> PathBuf {
    let under_contents = if broken {
        String::new()
    } else {
        String::from("  bundles: bundles/\n  migrations: migrations/\n")
    };
    let top_level = if broken {
        String::from("bundles: bundles/\nmigrations: migrations/\n")
    } else {
        String::new()
    };

    let manifest = format!(
        "package: acme/headwater-taxonomy\n\
         version: 3.2.0\n\
         contents:\n\
         \u{20}\u{20}taxonomy: taxonomy.yml\n\
         \u{20}\u{20}conformance: conformance.yml\n\
         {under_contents}\
         \u{20}\u{20}doctrine: doctrine/\n\
         \u{20}\u{20}templates: templates/\n\
         profiles: [service-repo, docs-only, platform]\n\
         {top_level}\
         interview: interview.yml\n"
    );
    let package_dir = format!("{at}/.headwater/packages/acme-headwater-taxonomy");
    scratch.write(&format!("{package_dir}/package.yml"), &manifest);
    scratch.write(
        &format!("{package_dir}/taxonomy.yml"),
        "\
taxonomy: acme/headwater-taxonomy
version: 3.2.0
purposes:
  rationale: {intent: explain why a choice was made and what it forecloses}
kinds:
  memo: {purpose: rationale}
shelves:
  memos: {path: docs/memos/**, homogeneous: true, kind: memo}
",
    );
    scratch.write(
        &format!("{package_dir}/conformance.yml"),
        "conformance: {}\n",
    );
    scratch.write(
        &format!("{package_dir}/bundles/extra/bundle.yml"),
        "\
bundle: extra
extends: acme/headwater-taxonomy
add:
  purposes.procedure:
    intent: state how a task is carried out
  kinds.procedure_note: {purpose: procedure}
  shelves.procedure_notes: {path: docs/procedures/**, homogeneous: true, kind: procedure_note}
",
    );
    scratch.write(
        &format!("{package_dir}/doctrine/doctrine.md"),
        "# Doctrine\n\nProse that explains the method, vendored to consumers.\n",
    );
    scratch.write(
        &format!("{package_dir}/templates/note.md"),
        "# Templates\n\nProse for a publisher's own authors, not a scaffolder source.\n",
    );
    scratch.write(&format!("{package_dir}/interview.yml"), "questions: []\n");
    // `migrations/` carries one payload, and an empty directory here would be a
    // defect rather than an economy. An artifact is a set of files, so an empty
    // directory is not a member of one: `put` creates a directory only as the
    // parent of a file it writes, the release record names no such path, and the
    // manifest then declares `migrations/` to a consumer whose
    // `migration::at` opens it with `read_dir` and refuses. That function's own
    // doc comment states the rule this fixture used to contradict — the ordinary
    // state of a package that has published no major version is declaring no
    // `contents.migrations` key at all, not declaring one over an empty
    // directory. `carried` refuses it at publish since
    // [#581](https://github.com/headwater-ai/headwater/issues/581).
    scratch.write(
        &format!("{package_dir}/migrations/2-to-3.yml"),
        "\
migration:
  format: 1
  from: \">=2 <3\"
  to: \">=3 <4\"

steps:
  - subject: overlay_address
    from: purposes.gone
    to: [purposes.rationale]
    because: the case is about where the two keys sit and never about the step
",
    );

    scratch.path().join(at)
}

/// A consumer who pins this package and selects its one bundle.
fn takes_the_example(scratch: &Scratch, at: &str, digest: &str) {
    scratch.write(
        &format!("{at}/.headwater/taxonomy.yml"),
        &format!(
            "\
taxonomy:
  package: acme/headwater-taxonomy
  version: 3.2.0
  bundles: [extra]
  digest: {digest}
corpus:
  root: docs
"
        ),
    );
}

/// **The old placement publishes, and a consumer who selects the bundle it
/// ships is refused anyway.**
///
/// This is the defect the issue filed against [distribution and federation](../../../../docs/spec/distribution-and-federation.md)'s example: `bundles` sat
/// at the manifest's top level, where `reachable` and `stage` never look, so
/// nothing about `publish` itself catches the misplacement — the bundle
/// directory is copied into the artifact regardless, because the whole-tree
/// walk that `stage` runs carries every file the package directory holds,
/// declared or not. The claim only breaks where the manifest is read back:
/// `package::sources` looks up `contents.bundles` to find a bundle a consumer
/// names, and a `bundles` key sitting outside `contents` is invisible to that
/// lookup. So the artifact publishes clean, and the one adopter who asked for
/// the bundle it carries is turned away — the exact "claim a publisher makes
/// and a consumer never sees" that [distribution and federation](../../../../docs/spec/distribution-and-federation.md) names.
#[test]
fn the_old_top_level_placement_of_bundles_publishes_but_refuses_the_consumer_who_selects_one() {
    let scratch = Scratch::new("spec7-broken");
    let root = spec_seven_example(&scratch, "publisher", true);
    let out = scratch.path().join("artifact");

    let record = package::publish(&root, "acme/headwater-taxonomy", &out).expect(
        "the misplaced manifest still publishes — nothing at publish time reads a \
                 top-level `bundles` any differently from an unused key",
    );
    assert!(
        out.join("bundles/extra/bundle.yml").is_file(),
        "the bundle directory is copied whether or not `contents` names it, since `stage` \
         carries the whole package directory regardless of what any key declares"
    );

    takes_the_example(&scratch, "consumer", &record.digest);
    let consumer_root = scratch.path().join("consumer");
    package::vendor(&consumer_root, &out, &record.digest).expect("it vendors");
    let declaration = package::consumer(&consumer_root).expect("it reads");

    let refused = package::sources(&consumer_root, &declaration)
        .expect_err("a consumer who selects a bundle that `contents` never named is refused");
    let message = headwater_resolve::render_errors(&refused);
    assert!(
        message.contains("this selects 1 bundles and acme/headwater-taxonomy ships none"),
        "the refusal does not name the gap between what the consumer asked for and what \
         `contents` declares: {message}"
    );
}

/// **The corrected placement publishes, and the same consumer's selection of
/// the same bundle succeeds.**
///
/// Same package name, same bundle directory, same consumer declaration as the
/// case above — the only difference is where `bundles` and `migrations` sit in
/// the manifest. Moving them under `contents` is the whole of the fix, and
/// this is the proof that moving them is what closes the gap: nothing else
/// about the fixture changed.
#[test]
fn the_corrected_spec_seven_example_publishes_and_its_bundle_reaches_a_consumer() {
    let scratch = Scratch::new("spec7-corrected");
    let root = spec_seven_example(&scratch, "publisher", false);
    let out = scratch.path().join("artifact");

    let record = package::publish(&root, "acme/headwater-taxonomy", &out)
        .expect("the corrected example publishes");
    assert!(out.join("bundles/extra/bundle.yml").is_file());
    assert!(out.join("doctrine/doctrine.md").is_file());
    assert!(out.join("templates/note.md").is_file());
    assert!(out.join("interview.yml").is_file());

    let manifest = std::fs::read_to_string(out.join(package::MANIFEST)).expect("it is there");
    assert!(manifest.contains("bundles: bundles"), "{manifest}");
    assert!(manifest.contains("migrations: migrations"), "{manifest}");

    takes_the_example(&scratch, "consumer", &record.digest);
    let consumer_root = scratch.path().join("consumer");
    package::vendor(&consumer_root, &out, &record.digest).expect("it vendors");
    let declaration = package::consumer(&consumer_root).expect("it reads");

    let sources = package::sources(&consumer_root, &declaration)
        .expect("the corrected placement resolves for the consumer who selects the bundle");
    assert_eq!(
        sources.len(),
        2,
        "the taxonomy and the one bundle it selects"
    );

    // Distribution and federation's (docs/spec/distribution-and-federation.md) own example writes `doctrine: doctrine/` with the comment "prose
    // explaining the method, vendored to consumers". This is that comment held
    // to this engine rather than left as a claim about it.
    assert!(
        consumer_root
            .join(".headwater/packages/acme-headwater-taxonomy/doctrine/doctrine.md")
            .is_file(),
        "the prose distribution and federation's example says is vendored to consumers did not reach one"
    );
}

/// A manifest under `.headwater/packages/` that parses but is not a mapping is named in
/// the refusal, distinguishably from a plain "nothing declares that name".
///
/// Before this, `find` skipped a manifest of this shape in silence and the
/// walk fell through to the same "no package under `.headwater/packages/` declares"
/// message a typo in the requested name produces. A reader chasing a typo
/// and a reader chasing a corrupt, unrelated manifest saw the identical
/// sentence.
#[test]
fn a_broken_manifest_under_packages_is_named_in_the_refusal() {
    let scratch = Scratch::new("broken-manifest");
    scratch.write(
        "root/.headwater/packages/broken/package.yml",
        "- one\n- two\n",
    );
    let root = scratch.path().join("root");
    let out = scratch.path().join("artifact");

    let refused = package::publish(&root, "acme/fixture", &out)
        .expect_err("nothing here declares acme/fixture, and the broken sibling cannot either");
    let message = headwater_resolve::render_errors(&refused);

    assert!(
        message.contains(".headwater/packages/broken/package.yml"),
        "the broken manifest is not named:\n{message}"
    );
    assert!(
        message.contains("not a mapping"),
        "the broken manifest's shape is not stated, so it reads like the plain \
         not-found case:\n{message}"
    );
    assert!(
        message.contains("no package under"),
        "the summary line is dropped rather than joined beside the broken-file line:\n{message}"
    );
}

/// A broken, unrelated manifest elsewhere under `.headwater/packages/` does not stop a
/// package that resolves fine from resolving.
///
/// This is the case that separates two designs `find` could have taken: stop
/// the walk the moment any manifest fails to parse into a mapping, or keep
/// looking and report the broken sibling only when the search comes up empty.
/// The broken directory (`aaa-broken`) sorts before the real one
/// (`acme-fixture`), so a hard-stop implementation would abort here before
/// ever reaching the package this call actually asks for; the ruled design
/// finds it anyway.
#[test]
fn a_broken_sibling_manifest_does_not_stop_a_package_that_resolves_fine() {
    let scratch = Scratch::new("broken-sibling");
    scratch.write(
        "root/.headwater/packages/aaa-broken/package.yml",
        "- one\n- two\n",
    );
    let root = publisher_of(&scratch, "root", "acme/fixture");
    let out = scratch.path().join("artifact");

    let record = package::publish(&root, "acme/fixture", &out)
        .expect("a broken, unrelated sibling does not stop a package that resolves fine");

    assert_eq!(record.package, "acme/fixture");
}

/// Two directories that each carry a well-formed manifest declaring the same
/// `package:` name are detected and reported, naming both, instead of
/// resolving silently to whichever sorts first.
///
/// `aaa-vendored` sorts before `zzz-copied-source`, so the pre-fix walk
/// returns the first one the instant it matches and never reads the second at
/// all — the exact silent-duplicate defect #369 files. The second directory
/// is written by a plain `Scratch::write`, the shape a person gets by copying
/// a package directory in beside one `vendor` already installed, following
/// `headwater init`'s own suggested workflow, and not through `package::vendor`
/// itself.
#[test]
fn two_directories_declaring_one_name_are_both_named_rather_than_resolved_silently() {
    let scratch = Scratch::new("duplicate-declared-name");
    scratch.write(
        "root/.headwater/packages/aaa-vendored/package.yml",
        "package: acme/fixture\nversion: 1.0.0\ncontents:\n  taxonomy: taxonomy.yml\n",
    );
    scratch.write(
        "root/.headwater/packages/aaa-vendored/taxonomy.yml",
        TAXONOMY,
    );
    scratch.write(
        "root/.headwater/packages/zzz-copied-source/package.yml",
        "package: acme/fixture\nversion: 1.0.0\ncontents:\n  taxonomy: taxonomy.yml\n",
    );
    scratch.write(
        "root/.headwater/packages/zzz-copied-source/taxonomy.yml",
        TAXONOMY,
    );
    let root = scratch.path().join("root");
    let out = scratch.path().join("artifact");

    let refused = package::publish(&root, "acme/fixture", &out)
        .expect_err("two directories declaring one name must not resolve silently");
    let message = headwater_resolve::render_errors(&refused);
    assert!(
        message.contains(".headwater/packages/aaa-vendored"),
        "the first colliding directory is not named:\n{message}"
    );
    assert!(
        message.contains(".headwater/packages/zzz-copied-source"),
        "the second colliding directory is not named:\n{message}"
    );
}

/// The same collision, caught through [`package::sources`] rather than
/// [`package::publish`] — the literal path `taxonomy resolve` runs, and the
/// one a reader who has gone no further than "copy a package directory in,
/// then resolve" actually exercises.
///
/// The consumer declaration is built directly rather than read from a written
/// `.headwater/taxonomy.yml`, because the collision this proves lives entirely
/// under `.headwater/packages/` and a hand-built [`package::Consumer`] is the smaller
/// fixture for it.
#[test]
fn two_directories_declaring_one_name_are_caught_by_sources_too() {
    let scratch = Scratch::new("duplicate-declared-name-sources");
    scratch.write(
        "root/.headwater/packages/aaa-vendored/package.yml",
        "package: acme/fixture\nversion: 1.0.0\ncontents:\n  taxonomy: taxonomy.yml\n",
    );
    scratch.write(
        "root/.headwater/packages/aaa-vendored/taxonomy.yml",
        TAXONOMY,
    );
    scratch.write(
        "root/.headwater/packages/zzz-copied-source/package.yml",
        "package: acme/fixture\nversion: 1.0.0\ncontents:\n  taxonomy: taxonomy.yml\n",
    );
    scratch.write(
        "root/.headwater/packages/zzz-copied-source/taxonomy.yml",
        TAXONOMY,
    );
    let root = scratch.path().join("root");

    let consumer = package::Consumer {
        package: "acme/fixture".to_string(),
        version: "1.0.0".to_string(),
        bundles: Vec::new(),
        digest: None,
        location: None,
        overlay: None,
        corpus_roots: vec!["docs".to_string()],
        corpus_root_ids: Vec::new(),
        namespace: None,
        harness: Ok(None),
        exclusions: Vec::new(),
        sites: Vec::new(),
        engine: None,
        engine_label: None,
        descriptor_committed: true,
        delivered: Vec::new(),
    };

    let refused = package::sources(&root, &consumer).expect_err(
        "`sources`, the path `taxonomy resolve` runs, must not resolve a duplicate \
                     name silently either",
    );
    let message = headwater_resolve::render_errors(&refused);
    assert!(
        message.contains(".headwater/packages/aaa-vendored"),
        "the first colliding directory is not named:\n{message}"
    );
    assert!(
        message.contains(".headwater/packages/zzz-copied-source"),
        "the second colliding directory is not named:\n{message}"
    );
}

/// A manifest that fails to parse at all — a genuine YAML syntax error, not
/// merely a value that parses but is not a mapping — sitting in a directory
/// that sorts after a package that resolves fine, does not stop that package
/// from resolving.
///
/// Before this fix, `find` returned the instant it matched `acme-fixture` and
/// never read `zzz-broken-syntax` at all, so a syntax error there was
/// invisible by construction. Removing the early return to detect duplicate
/// names means the walk now reaches every directory regardless of where the
/// match sits, including ones after it — and `crate::source::load`'s own
/// `?` would have turned this manifest's parse failure into a hard error for
/// the whole call, regressing the "a broken sibling does not stop a package
/// that resolves fine" guarantee #296 already shipped. Folding a load failure
/// into `broken` the same way a non-mapping manifest already is folds this
/// case in too. `package: [oops` is unclosed flow-sequence syntax that
/// `headwater_yaml` refuses outright, confirmed directly against
/// [`headwater_resolve::source::load`] before this fixture was written.
#[test]
fn a_yaml_syntax_error_after_a_match_does_not_stop_the_match_from_resolving() {
    let scratch = Scratch::new("syntax-error-after-match");
    let root = publisher_of(&scratch, "root", "acme/fixture");
    scratch.write(
        "root/.headwater/packages/zzz-broken-syntax/package.yml",
        "package: [oops\nversion: 1.0.0\n",
    );
    let out = scratch.path().join("artifact");

    let record = package::publish(&root, "acme/fixture", &out).expect(
        "a manifest that fails to parse, sitting after a match the walk now has to keep reading \
         past, must not stop the match from resolving",
    );

    assert_eq!(record.package, "acme/fixture");
}

/// A directory that merely carries the reserved `~aside` suffix, with no
/// release record proving `vendor` ever made it, is a real collision and must
/// not be silently treated as residue.
///
/// The grammar refuses `~` in a `package:` name, never in a directory name a
/// person chooses by hand, so nothing stops someone from copying a package
/// directory into `.headwater/packages/` and naming it `<name>~aside` — the shape
/// `headwater init`'s own suggested workflow invites, at any name at all. This
/// is not residue: a directory `vendor` actually leaves at that name always
/// carries a release record, because it is the rename of a directory that was
/// itself vendored from a published artifact, and every published artifact
/// carries one. This directory carries none, so it must be held to the same
/// "two directories declare one name" refusal as any other collision, rather
/// than answered from silently as the vendor-tolerated fallback.
#[test]
fn a_directory_merely_named_with_the_reserved_suffix_is_a_real_collision_not_residue() {
    let scratch = Scratch::new("suffix-without-release-record");
    let root = publisher_of(&scratch, "root", "acme/fixture");

    // A hand-made directory, never touched by `vendor`, carrying no release
    // record -- declaring the same name at a different version, and named
    // with the suffix `vendor`'s own atomic swap reserves. Naming it this way
    // must not make it invisible to the collision check.
    scratch.write(
        "root/.headwater/packages/acme-fixture~aside/package.yml",
        "package: acme/fixture\nversion: 2.0.0\ncontents:\n  taxonomy: taxonomy.yml\n",
    );
    scratch.write(
        "root/.headwater/packages/acme-fixture~aside/taxonomy.yml",
        &TAXONOMY.replace("version: 1.0.0", "version: 2.0.0"),
    );
    let out = scratch.path().join("artifact");

    let refused = package::publish(&root, "acme/fixture", &out).expect_err(
        "a directory that merely carries the reserved suffix, with no release record proving \
         `vendor` made it, must not be silently treated as residue",
    );
    let message = headwater_resolve::render_errors(&refused);
    assert!(
        message.contains("more than one package"),
        "the collision is not reported as a collision:\n{message}"
    );
    assert!(
        message.contains(".headwater/packages/acme-fixture~aside"),
        "the suffixed directory is not named as a real collision:\n{message}"
    );
}

/// `contents.doctrine` that names a file is refused at publish, because the
/// verb that reads the key reads a listing.
///
/// The existence check alone passes this: `method.md` is there. Only the kind
/// check catches it, and `required_kind` answered `None` for this key while
/// nothing read it. So the key was declarable as a file, published as one, and
/// the reader that now opens it as a directory would have found a file on the
/// consumer's machine.
#[test]
fn contents_doctrine_that_names_a_file_is_refused_at_publish() {
    let scratch = Scratch::new("doctrine-file");
    let root = publisher_with_doctrine(&scratch, "method.md");
    scratch.write(
        "publisher/.headwater/packages/acme-fixture/method.md",
        METHOD,
    );
    let out = scratch.path().join("artifact");

    let refused = package::publish(&root, "acme/fixture", &out)
        .expect_err("a `contents.doctrine` that names a file is refused");
    let message = headwater_resolve::render_errors(&refused);
    assert!(
        message.contains("`contents.doctrine` names method.md, which is a file"),
        "the refusal does not name the kind it found:\n{message}"
    );
    assert!(
        message.contains("reads a directory"),
        "the refusal does not name the kind the reader opens:\n{message}"
    );
    assert!(
        !out.exists(),
        "the publish that was refused wrote an artifact anyway"
    );
}

/// Remove the doctrine directory from a published artifact, and rewrite the
/// release record so that the artifact still verifies against the digest this
/// hands back.
///
/// **The digest has to keep verifying, or the case measures the wrong thing.**
/// A doctored artifact that failed its pin would be refused by
/// `release::verify`, above every read `vendor` performs, and the doctrine
/// reader would never run — the trap
/// [`two_names_that_flatten_to_one_directory_do_not_delete_each_other`]'s own
/// doc comment names. So the record is recomputed the way [`plant_residue`]
/// computes one, and the verification is asserted here rather than left to each
/// caller to remember.
fn without_its_doctrine(out: &Path) -> String {
    std::fs::remove_dir_all(out.join("doctrine")).expect("the artifact carried doctrine");
    let manifest = package::manifest_at(out).expect("the artifact manifest reads");
    let record = release::compute(out, &manifest).expect("the digest computes");
    std::fs::write(out.join(release::RECORD), release::render(&record))
        .expect("the artifact carries the record it was just given");
    assert!(
        release::verify(out, &record.digest).is_ok(),
        "the doctored artifact does not verify against its own digest, so what follows would \
         measure the pin rather than the doctrine reader"
    );
    record.digest
}

/// The prose a publisher ships reaches the consumer, byte for byte.
///
/// **This passes on the code that reads no `contents.doctrine` at all**, and
/// that is what it is for. `stage` walks the whole package directory and
/// `copy_tree` copies the whole artifact, so the prose lands under
/// `.headwater/packages/<flattened>/` whether or not any key names it. The milestone bar
/// is that the library entries ship with their doctrine prose, and nothing in
/// this suite asserted that the prose reaches a *consumer* — the one doctrine
/// assertion here stopped at the artifact. A later change to either walk that
/// stopped carrying a directory no `contents` key names would break the bar and
/// pass every other case in this file.
#[test]
fn a_vendored_package_carries_its_doctrine_into_the_consumers_tree() {
    let scratch = Scratch::new("doctrine-consumer");
    let root = publisher_with_doctrine(&scratch, "doctrine/");
    let out = scratch.path().join("artifact");

    let record = package::publish(&root, "acme/fixture", &out).expect("it publishes");
    let paths: Vec<&str> = record.members.iter().map(|m| m.path.as_str()).collect();
    assert!(
        paths.contains(&"doctrine/method.md"),
        "the release record does not name the prose the publisher shipped: {paths:?}"
    );

    consumer(&scratch, &record.digest);
    let consumer_root = scratch.path().join("consumer");
    package::vendor(&consumer_root, &out, &record.digest).expect("it vendors");

    let landed = consumer_root.join(".headwater/packages/acme-fixture/doctrine/method.md");
    assert!(
        landed.is_file(),
        "the prose did not reach the consumer at {}",
        landed.display()
    );
    assert_eq!(
        std::fs::read_to_string(&landed).expect("the prose reads back"),
        METHOD,
        "the prose reached the consumer as different bytes"
    );
}

/// Every file in a tree, keyed by its path relative to `root` and valued by its
/// bytes, with one top-level directory left out.
///
/// The omitted name is `packages`, and it is omitted rather than compared
/// because the whole point of a `vendor` is that `.headwater/packages/` changes. What has
/// to hold still is everything else, and a map of path to bytes is what says so
/// without naming a single path in advance.
fn tree_outside(root: &Path, without: &str) -> BTreeMap<String, Vec<u8>> {
    fn walk(at: &Path, prefix: &str, into: &mut BTreeMap<String, Vec<u8>>) {
        let mut entries: Vec<PathBuf> = std::fs::read_dir(at)
            .expect("the tree reads")
            .filter_map(|entry| entry.ok())
            .map(|entry| entry.path())
            .collect();
        entries.sort();
        for path in entries {
            let name = path
                .file_name()
                .expect("a directory entry has a name")
                .to_string_lossy()
                .into_owned();
            let relative = if prefix.is_empty() {
                name
            } else {
                format!("{prefix}/{name}")
            };
            if path.is_dir() {
                walk(&path, &relative, into);
            } else {
                into.insert(relative, std::fs::read(&path).expect("the file reads"));
            }
        }
    }

    // The exclusion is by relative path and not by top-level entry name. It
    // used to compare a name, which worked only while the package root was one
    // segment: #792 made it two, a name never equals a path, and the filter
    // would have stopped filtering while still reading as a filter.
    let mut into = BTreeMap::new();
    walk(root, "", &mut into);
    let under = format!("{without}/");
    into.retain(|key, _| key != without && !key.starts_with(&under));
    into
}

/// `.headwater/packages/<name>/<doctrine>` is the only destination a publisher's prose
/// reaches, and `vendor` writes nowhere else in the consumer's tree.
///
/// This is [#381](https://github.com/headwater-ai/headwater/issues/381), and it
/// is the case that
/// [`a_vendored_package_carries_its_doctrine_into_the_consumers_tree`] cannot
/// be. That one pins that the prose *arrives* at one path. It passes unchanged
/// on the day somebody adds a second destination — a copy into the adopter's
/// corpus root, say — because a second copy takes nothing away from the first.
/// So the assertion here is the complement: **enumerate the consumer tree
/// outside `.headwater/packages/` before the run and after it, and hold the two maps
/// equal**. Nothing here names the path a defect would write to, which is what
/// makes it hold against a destination nobody has thought of yet.
///
/// The consumer is given a `docs/` with a document in it and a `README.md`,
/// because the corpus root the fixture pins is `docs` and the census objection
/// is about a file landing there: doctrine is instruction to a person, and no
/// kind in the base package or in any bundle binds it
/// ([HW-DR-0056](../../../../docs/decisions/0056-a-language-regime-reaches-prose-through-a-kind-so-the-starter-kit-s-doctrine-carries-the-writing-profile.md)),
/// so a copy into a corpus root is one untyped file per copied file. An empty
/// `docs/` would let a copy land in a directory nothing was watching.
#[test]
fn a_vendor_writes_under_packages_and_nowhere_else_in_the_consumers_tree() {
    let scratch = Scratch::new("doctrine-one-destination");
    let root = publisher_with_doctrine(&scratch, "doctrine/");
    let out = scratch.path().join("artifact");

    let record = package::publish(&root, "acme/fixture", &out).expect("it publishes");

    consumer(&scratch, &record.digest);
    let consumer_root = scratch.path().join("consumer");
    scratch.write(
        "consumer/docs/0001-a-decision.md",
        "# A decision\n\nThe adopter's own corpus, which a vendor must not add to.\n",
    );
    scratch.write("consumer/README.md", "# The adopter\n");

    let before = tree_outside(&consumer_root, package::PACKAGES);
    assert!(
        before.contains_key("docs/0001-a-decision.md"),
        "the fixture gave the consumer no corpus, so the comparison below watches nothing"
    );

    package::vendor(&consumer_root, &out, &record.digest).expect("it vendors");

    let after = tree_outside(&consumer_root, package::PACKAGES);
    assert!(
        consumer_root
            .join(package::PACKAGES)
            .join("acme-fixture/doctrine/method.md")
            .is_file(),
        "the vendor installed no doctrine, so the comparison below is vacuous"
    );

    let added: Vec<&String> = after
        .keys()
        .filter(|key| !before.contains_key(*key))
        .collect();
    let removed: Vec<&String> = before
        .keys()
        .filter(|key| !after.contains_key(*key))
        .collect();
    let changed: Vec<&String> = before
        .iter()
        .filter(|(key, bytes)| after.get(*key).is_some_and(|now| now != *bytes))
        .map(|(key, _)| key)
        .collect();
    assert_eq!(
        (added, removed, changed),
        (Vec::new(), Vec::new(), Vec::new()),
        "`vendor` wrote outside `{}/` in the consumer's tree",
        package::PACKAGES
    );
}

/// The interface contract states which verb writes a package directory, and it
/// names the three directories `vendor` writes.
///
/// The Files table of `docs/interfaces/headwater-taxonomy.md` said for one row
/// that package directories are *read* by `vendor` and written by `publish` or
/// `migrate --apply`. That is the sentence an adopter reads before asking the
/// question [#381](https://github.com/headwater-ai/headwater/issues/381) asks,
/// and it was false: `vendor` is the writer of `.headwater/packages/<flattened>`,
/// `.headwater/packages/~staging/<name>` and `.headwater/packages/<flattened>~aside`.
///
/// The three names are composed here from the engine's own constants rather
/// than typed as prose, so a rename in `package.rs` fails this case and moves
/// the sentence with it. Only the shapes are bound. What the row says *around*
/// them is prose, and holding that would be a second copy of the sentence.
#[test]
fn the_interface_contract_names_the_directories_vendor_writes() {
    let contract = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../docs/interfaces/headwater-taxonomy.md");
    let text = std::fs::read_to_string(&contract)
        .unwrap_or_else(|error| panic!("{} does not read: {error}", contract.display()));

    let row = text
        .lines()
        .find(|line| line.starts_with("| Package and artifact directories |"))
        .unwrap_or_else(|| {
            panic!(
                "no Files row for package directories in {}",
                contract.display()
            )
        });

    for shape in [
        format!("`{}/<name>`", package::PACKAGES),
        format!("`{}/{}/<name>`", package::PACKAGES, package::STAGING),
        format!("`{}/<name>{}`", package::PACKAGES, package::ASIDE),
    ] {
        assert!(
            row.contains(&shape),
            "the Files row does not name {shape}, which `vendor` writes:\n{row}"
        );
    }
}

/// An artifact whose manifest names doctrine the artifact does not carry is
/// refused, and the refusal happens before the first byte is written.
///
/// The digest still verifies, so the refusal is the doctrine reader's and not
/// the pin's. `.headwater/packages/` is made by hand and empty, because an adopter with an
/// empty `.headwater/packages/` is the ordinary state before a first install, and the
/// assertion is that the refused run left it exactly that way: no target, no
/// `.headwater/packages/~staging/<name>`, and no `.headwater/packages/<name>~aside`.
#[test]
fn a_fetched_artifact_whose_doctrine_is_not_there_is_refused_before_anything_is_written() {
    let scratch = Scratch::new("doctrine-absent");
    let root = publisher_with_doctrine(&scratch, "doctrine/");
    let out = scratch.path().join("artifact");

    let record = package::publish(&root, "acme/fixture", &out).expect("it publishes");
    assert!(
        record
            .members
            .iter()
            .any(|m| m.path == "doctrine/method.md"),
        "the fixture published no prose, so the subtraction below removes nothing"
    );
    let digest = without_its_doctrine(&out);

    let adopter = scratch.path().join("adopter");
    std::fs::create_dir_all(adopter.join(package::PACKAGES))
        .expect("the adopter holds an empty `.headwater/packages/`");

    let refused = package::vendor(&adopter, &out, &digest)
        .expect_err("an artifact that declares prose it does not carry is refused");
    let message = headwater_resolve::render_errors(&refused);
    assert!(
        message.contains("`contents.doctrine`"),
        "the refusal does not name the key it read:\n{message}"
    );
    assert!(
        message.contains("doctrine/"),
        "the refusal does not name the declared value:\n{message}"
    );

    assert_eq!(
        packages_under(&adopter),
        Vec::<String>::new(),
        "the refused run wrote under `.headwater/packages/`, which is the defect"
    );
}

/// A doctrine refusal on an upgrade leaves the installed package standing.
///
/// This is the [#312](https://github.com/headwater-ai/headwater/issues/312) and
/// [#357](https://github.com/headwater-ai/headwater/issues/357) regression
/// guard for the one new refusal this change adds. A doctrine check placed
/// after the swap — the natural placement, and the one that compiles — would
/// pass every case above and fail this one, because by then the installed
/// package has already been renamed aside and the new tree is in its place.
///
/// **`packages_under` is asserted as the whole vector and not as a
/// membership.** A residue at `acme-fixture~aside` or `~staging` answers
/// `find_version` correctly and is exactly what a refusal below the first write
/// leaves behind.
///
/// **The surviving package is read and not only found**, for the reason
/// [`two_names_that_flatten_to_one_directory_do_not_delete_each_other`] gives:
/// `find_version` reads the manifest alone, so a removal that then wrote a
/// partial tree answers it correctly.
#[test]
fn a_doctrine_refusal_on_an_upgrade_leaves_the_installed_package_standing() {
    let scratch = Scratch::new("doctrine-upgrade");
    let root = publisher_with_doctrine(&scratch, "doctrine/");

    let first = scratch.path().join("artifact-one");
    let one = package::publish(&root, "acme/fixture", &first).expect("the first version publishes");
    let adopter = scratch.path().join("adopter");
    std::fs::create_dir_all(&adopter).expect("the adopter root is made");
    package::vendor(&adopter, &first, &one.digest).expect("the first version vendors");
    assert_eq!(
        package::find_version(&adopter, "acme/fixture"),
        Some("1.0.0".to_string()),
        "the first version is not installed, so what follows measures nothing"
    );

    // The second version, out of the same tree with both of the two version
    // declarations moved, and then subtracted the way the case above subtracts.
    for relative in [
        ".headwater/packages/acme-fixture/package.yml",
        ".headwater/packages/acme-fixture/taxonomy.yml",
    ] {
        let path = root.join(relative);
        let text = std::fs::read_to_string(&path).expect("the file is there");
        let moved = text.replace("version: 1.0.0", "version: 2.0.0");
        assert_ne!(text, moved, "the version did not move in {relative}");
        std::fs::write(&path, moved).expect("the file writes");
    }
    let second = scratch.path().join("artifact-two");
    let two =
        package::publish(&root, "acme/fixture", &second).expect("the second version publishes");
    assert_eq!(two.version, "2.0.0", "the upgrade is not an upgrade");
    let digest = without_its_doctrine(&second);

    let refused = package::vendor(&adopter, &second, &digest)
        .expect_err("an upgrade that declares prose it does not carry is refused");
    let message = headwater_resolve::render_errors(&refused);
    assert!(
        message.contains("`contents.doctrine`"),
        "the refusal does not name the key it read:\n{message}"
    );

    assert_eq!(
        packages_under(&adopter),
        vec!["acme-fixture".to_string()],
        "the refused upgrade left something under `.headwater/packages/` beside the installed package"
    );
    assert_eq!(
        package::find_version(&adopter, "acme/fixture"),
        Some("1.0.0".to_string()),
        "the refused upgrade moved the version the adopter resolves"
    );
    let installed = adopter.join(package::PACKAGES).join("acme-fixture");
    let source =
        std::fs::read_to_string(installed.join("taxonomy.yml")).expect("the source is there");
    assert!(
        source.contains("version: 1.0.0"),
        "the installed package is not the one that was installed:\n{source}"
    );
    let prose = std::fs::read_to_string(installed.join("doctrine/method.md"))
        .expect("the installed prose is there");
    assert_eq!(
        prose, METHOD,
        "the refused upgrade moved the installed prose"
    );
}

/// `contents.doctrine` may not name a path that leaves the package.
///
/// **This passes on the code that reads no `contents.doctrine`**, and the
/// refusal it asserts is the one `reachable` already writes for every key that
/// is not `contents.bundles`. It is here to stop a later change from granting
/// doctrine the second escape: bundles earned that exemption because a bundle
/// library is shared across the packages of one repository, and doctrine prose
/// belongs to the package that explains itself. The refusal is stronger than a
/// rewrite would be, because nothing has to be spliced for the artifact to
/// carry no path a consumer cannot follow.
#[test]
fn contents_doctrine_may_not_name_a_path_outside_the_package() {
    let scratch = Scratch::new("doctrine-escapes");
    let root = publisher_with_doctrine(&scratch, "../../../elsewhere");
    scratch.write("publisher/elsewhere/method.md", METHOD);
    let out = scratch.path().join("artifact");

    let refused = package::publish(&root, "acme/fixture", &out)
        .expect_err("a `contents.doctrine` that leaves the package is refused");
    let message = headwater_resolve::render_errors(&refused);
    assert!(
        message.contains("`contents.doctrine` names ../../../elsewhere"),
        "the refusal does not name the key and the value:\n{message}"
    );
    assert!(
        message.contains("Only `contents.bundles` may name a path outside the package"),
        "the refusal is not the one rule that names the single exemption:\n{message}"
    );
    assert!(
        !out.exists(),
        "the publish that was refused wrote an artifact anyway"
    );
}

/// The format guard on a release record is a string inequality on the raw
/// token. It establishes what the record says, and never who wrote it or when.
/// An earlier token reaches the same arm as a later one, and a hand edit reaches
/// it with no engine anywhere near the file, so the message may name no party.
/// The token that mutates here is **lower** than the one this engine writes,
/// which is the case a message about a newer publisher gets exactly backwards.
#[test]
fn an_earlier_format_record_is_refused_without_naming_a_publisher() {
    let scratch = Scratch::new("format");
    let root = publisher(&scratch, None);
    let out = scratch.path().join("artifact");
    package::publish(&root, "acme/fixture", &out).expect("it publishes");

    let path = out.join(release::RECORD);
    let text = std::fs::read_to_string(&path).expect("the record is there");
    let earlier = text.replace("format: 1", "format: 0");
    assert_ne!(earlier, text, "the mutation substituted nothing:\n{text}");

    let refused =
        release::read(&earlier).expect_err("format 0 is not the format this engine reads");
    let message = refused.to_string();
    assert!(matches!(refused, ReleaseError::Format { .. }), "{message}");

    let lowered = message.to_lowercase();
    assert!(
        !lowered.contains("newer") && !lowered.contains("older"),
        "the message names a direction the guard never compared: {message}"
    );
    assert!(
        !lowered.contains("published it") && !lowered.contains("wrote it"),
        "the message names a writer the guard never read: {message}"
    );
    assert!(
        message.contains("`0`"),
        "the message drops the token it found: {message}"
    );
    assert!(
        message.contains("Take an engine"),
        "the message names no remedy: {message}"
    );
    // Every population that reaches this arm is a consumer holding an artifact
    // somebody else published: `verify` under `taxonomy vendor`, the record
    // read under `taxonomy diff` and `migrate`, and the one the conformance
    // crate reads out of an installed package. None of them can publish it.
    // `publish_at` in `src/package.rs` refuses a directory that carries a
    // record outright, and a directory whose record this engine cannot read is
    // refused a step earlier still. A remedy sentence is checkable, so naming
    // a verb that answers with a second refusal is as false as naming a writer.
    assert!(
        !message.contains("headwater taxonomy publish"),
        "the message names a verb this engine refuses on the artifact it is about: {message}"
    );
}

/// #619: a document the artifact carries writes a reference to a file the
/// artifact does not carry, and the publish refuses naming all three.
///
/// The declared half of referential integrity has refused since
/// [#608](https://github.com/headwater-ai/headwater/pull/608), and it reads
/// `contents` key scalars. This is the half that reads a body. The two were
/// separated by a control before either was written: on the same tree, a planted
/// `contents.corpora` naming a dropped path refused with exit 1, and a planted
/// prose link to the same dropped path published with exit 0 and shipped.
///
/// The refusal is held to naming the document, the reference as the document
/// wrote it, and the target it resolves to, which is the shape the `contents`
/// refusal already had. A publisher who is told only that something dangles has
/// to find it.
#[test]
fn a_reference_a_carried_document_writes_to_a_file_the_artifact_lacks_is_refused() {
    let scratch = Scratch::new("reference-dangles");
    let root = publisher(&scratch, None);
    scratch.write(
        "publisher/.headwater/packages/acme-fixture/notes.md",
        "# Notes\n\nThe worked example is [in the corpus](corpus/note.md).\n",
    );
    let out = scratch.path().join("artifact");

    let refused =
        package::publish_from(&root, &root.join(".headwater/packages/acme-fixture"), &out)
            .expect_err("the artifact carries no corpus/note.md");
    let message = headwater_resolve::render_errors(&refused);

    assert!(
        message.contains("`notes.md`"),
        "the document that writes the reference is not named:\n{message}"
    );
    assert!(
        message.contains("corpus/note.md"),
        "the target the reference resolves to is not named:\n{message}"
    );
    assert!(
        message.contains("does not carry it"),
        "the refusal does not say what is wrong with it:\n{message}"
    );
    assert!(
        !out.exists(),
        "the refusal runs before anything is written, the way the declared half does"
    );
}

/// A reference that resolves inside the artifact is not refused, as a file and
/// as a directory.
///
/// The sibling of the case above, and the reason it is here is that a rule which
/// refuses everything passes that one. The directory arm matters on its own: a
/// staged set is a list of files, so a link naming `corpus/` is held by a file
/// under it and by nothing else.
#[test]
fn a_reference_that_resolves_inside_the_artifact_publishes() {
    let scratch = Scratch::new("reference-resolves");
    let root = publisher(&scratch, None);
    scratch.write(
        "publisher/.headwater/packages/acme-fixture/notes.md",
        "# Notes\n\nThe worked example is [in the corpus](corpus/note.md), which sits [in this \
         directory](corpus/).\n",
    );
    scratch.write(
        "publisher/.headwater/packages/acme-fixture/corpus/note.md",
        "# A note\n",
    );
    let out = scratch.path().join("artifact");

    let record = package::publish_from(&root, &root.join(".headwater/packages/acme-fixture"), &out)
        .expect("both references resolve inside the artifact");

    assert!(
        record
            .members
            .iter()
            .any(|member| member.path == "notes.md"),
        "the document that writes the references did not ship: {:#?}",
        record.members
    );
}

/// A reference the manifest records is reported and does not refuse, and the
/// record is read as the pair `(member, target)`.
///
/// This is the staging the issue ruled. The bar as filed refuses this
/// repository's own package over 122 references that were never resolvable in
/// any artifact it has published, so the rule refuses what the record does not
/// hold and the record names the population that predates it.
///
/// **The identity is the pair and the case proves it is the pair.** A record
/// naming the right target under the wrong member admits nothing, which is what
/// makes the record specific enough to be worth keeping: a member added later
/// that writes the same dangling reference is still refused.
#[test]
fn a_reference_the_manifest_records_is_admitted_and_the_record_is_a_pair() {
    let scratch = Scratch::new("reference-recorded");
    let root = publisher(&scratch, None);
    let manifest = root.join(".headwater/packages/acme-fixture/package.yml");
    let base = std::fs::read_to_string(&manifest).expect("the manifest was just written");
    scratch.write(
        "publisher/.headwater/packages/acme-fixture/notes.md",
        "# Notes\n\nThe worked example is [in the corpus](corpus/note.md).\n",
    );

    std::fs::write(
        &manifest,
        format!("{base}unresolved_references:\n  notes.md:\n    - corpus/note.md\n"),
    )
    .expect("the record is written");
    let out = scratch.path().join("recorded");
    let record = package::publish_from(&root, &root.join(".headwater/packages/acme-fixture"), &out)
        .expect("the record admits the one reference that dangles");
    assert!(
        record
            .members
            .iter()
            .any(|member| member.path == "notes.md"),
        "the recorded document did not ship"
    );

    std::fs::write(
        &manifest,
        format!("{base}unresolved_references:\n  taxonomy.yml:\n    - corpus/note.md\n"),
    )
    .expect("the misdirected record is written");
    let elsewhere = scratch.path().join("misdirected");
    let refused = package::publish_from(
        &root,
        &root.join(".headwater/packages/acme-fixture"),
        &elsewhere,
    )
    .expect_err("a record against another member admits nothing");
    let message = headwater_resolve::render_errors(&refused);
    assert!(
        message.contains("`notes.md`"),
        "the record was read by target alone rather than as a pair:\n{message}"
    );
}

/// A reference that leaves the artifact is told apart from one that dangles
/// inside it, and only the second is refused.
///
/// One document writes both, and the difference is two `..` segments. `../spec`
/// out of a member at the artifact root climbs above the root, which is a
/// statement about the publisher's own tree and nothing a publish decides.
/// `spec/x.md` at the root names a member, and no member is there.
///
/// This is the distinction the 122 references in `headwater/standard` sit on
/// the wrong side of: `../../spec/07-…` written in `docs/taxonomies/design-spec/`
/// normalizes to `spec/07-…` once the same file is published two directories
/// down, so it lands inside the artifact rather than climbing out of it. The
/// rule admits what climbs out and records what lands.
#[test]
fn a_reference_that_climbs_out_of_the_artifact_is_not_judged() {
    let scratch = Scratch::new("reference-outside");
    let root = publisher(&scratch, None);
    scratch.write(
        "publisher/.headwater/packages/acme-fixture/notes.md",
        "# Notes\n\nThe rule is [in the specification](../spec/07.md).\n",
    );
    let out = scratch.path().join("outside");

    package::publish_from(&root, &root.join(".headwater/packages/acme-fixture"), &out)
        .expect("a reference that climbs out of the artifact is not this rule's to judge");

    scratch.write(
        "publisher/.headwater/packages/acme-fixture/notes.md",
        "# Notes\n\nThe rule is [in the specification](spec/07.md).\n",
    );
    let inside = scratch.path().join("inside");
    let refused = package::publish_from(
        &root,
        &root.join(".headwater/packages/acme-fixture"),
        &inside,
    )
    .expect_err("the same reference without the climb lands inside and dangles");
    assert!(
        headwater_resolve::render_errors(&refused).contains("spec/07.md"),
        "the two are not being told apart by where the reference lands"
    );
}

/// A reference printed as an example is not a reference, in a code span and in a
/// fenced block.
///
/// A rule that refuses a publish over correct Markdown is a rule the first
/// publisher it meets turns off, and prose about this engine prints a path
/// inside both forms. The same two shapes reached the first cut of the
/// README suite and are cases there for the same reason.
#[test]
fn a_reference_inside_a_code_span_or_a_fence_is_not_read() {
    let scratch = Scratch::new("reference-example");
    let root = publisher(&scratch, None);
    scratch.write(
        "publisher/.headwater/packages/acme-fixture/notes.md",
        "# Notes\n\nWrite `[the corpus](corpus/note.md)` to point at it.\n\n```\n[the \
         corpus](corpus/other.md)\n```\n",
    );
    let out = scratch.path().join("example");

    package::publish_from(&root, &root.join(".headwater/packages/acme-fixture"), &out)
        .expect("neither an example nor a fenced block is a reference a consumer follows");
}

/// A reference after an unbalanced fence marker is still read.
///
/// The first cut of the reader toggled one boolean on ` ``` ` or on `~~~`. A
/// `~~~` line inside a backtick fence closed it, and every line after the
/// imbalance was read with the flag inverted, so the rest of the document went
/// unseen. **That is the failure this whole rule exists to refuse, wearing the
/// other face**: a check that reports success because it stopped looking. The
/// document below plants the sequence and then writes a dangling reference two
/// blocks later, where a reader that lost track of the fence sees nothing.
///
/// Both halves are asserted. The reference inside the backtick fence stays an
/// example, and the one after the fence closes is refused.
#[test]
fn a_reference_after_an_unbalanced_fence_marker_is_still_read() {
    let scratch = Scratch::new("reference-fence");
    let root = publisher(&scratch, None);
    scratch.write(
        "publisher/.headwater/packages/acme-fixture/notes.md",
        "# Notes\n\n```\n~~~\n[an example](corpus/inside-the-fence.md)\n~~~\n```\n\nThe worked \
         example is [in the corpus](corpus/after-the-fence.md).\n",
    );
    let out = scratch.path().join("artifact");

    let refused =
        package::publish_from(&root, &root.join(".headwater/packages/acme-fixture"), &out)
            .expect_err("the reference after the fence closes is a reference");
    let message = headwater_resolve::render_errors(&refused);

    assert!(
        message.contains("corpus/after-the-fence.md"),
        "the reader lost the fence and stopped seeing the document:\n{message}"
    );
    assert!(
        !message.contains("corpus/inside-the-fence.md"),
        "a line inside the fence was read as a reference:\n{message}"
    );
}

/// A recorded pair whose member the artifact does not carry is refused.
///
/// A record names what one artifact carries. A pair that outlives its member is
/// a standing admission: it admits nothing today, and it admits whatever is
/// published at that path later, with nobody having decided that. The way a
/// record reaches an artifact it was not written for is `publish --assembly`,
/// because a flattened package takes a new member layout — `flatten::manifest`
/// drops the key for that reason, and this is what holds the plain path.
#[test]
fn a_recorded_pair_whose_member_the_artifact_lacks_is_refused() {
    let scratch = Scratch::new("reference-scope");
    let root = publisher(&scratch, None);
    let manifest = root.join(".headwater/packages/acme-fixture/package.yml");
    let base = std::fs::read_to_string(&manifest).expect("the manifest was just written");
    std::fs::write(
        &manifest,
        format!("{base}unresolved_references:\n  gone.md:\n    - corpus/note.md\n"),
    )
    .expect("the record is written");
    let out = scratch.path().join("artifact");

    let refused =
        package::publish_from(&root, &root.join(".headwater/packages/acme-fixture"), &out)
            .expect_err("the artifact carries no gone.md for the record to be about");
    let message = headwater_resolve::render_errors(&refused);

    assert!(
        message.contains("gone.md"),
        "the member the record names is not named:\n{message}"
    );
    assert!(
        message.contains("unresolved_references"),
        "the refusal does not say which key is wrong:\n{message}"
    );
}

/// A percent escape is decoded and a query is dropped before the target is
/// resolved.
///
/// A link destination is a URL and a member path is a path on disk, so
/// `a%20note.md` names `a note.md` and a reader who follows the link opens that
/// file. Reading the escape as written reports a file that is there as a file
/// that is not, which is a refused publish over a correct link. The same holds
/// for a query, which no path carries.
#[test]
fn a_percent_escape_is_decoded_and_a_query_is_not_part_of_the_path() {
    let scratch = Scratch::new("reference-escape");
    let root = publisher(&scratch, None);
    scratch.write(
        "publisher/.headwater/packages/acme-fixture/notes.md",
        "# Notes\n\nThe example is [in the corpus](corpus/a%20note.md), and the same file [with a \
         query](corpus/a%20note.md?raw=1).\n",
    );
    scratch.write(
        "publisher/.headwater/packages/acme-fixture/corpus/a note.md",
        "# A\n",
    );
    let out = scratch.path().join("artifact");

    package::publish_from(&root, &root.join(".headwater/packages/acme-fixture"), &out)
        .expect("both references name a file the artifact carries");
}

/// A reference inside an indented code block is an example.
///
/// This repository writes a command as four spaces after a blank line, in
/// `CLAUDE.md` and in its specification, and a publisher who does the same is
/// printing rather than referring. The boundary is stated where the reader
/// carries it: CommonMark opens no indented block inside a list item and this
/// does, so a link in a list continuation indented four spaces is not read.
/// A missed reference is what that costs, and a publish refused over a printed
/// example is what it buys.
#[test]
fn a_reference_inside_an_indented_block_is_not_read() {
    let scratch = Scratch::new("reference-indented");
    let root = publisher(&scratch, None);
    scratch.write(
        "publisher/.headwater/packages/acme-fixture/notes.md",
        "# Notes\n\nRun it like this:\n\n    open [the corpus](corpus/note.md)\n\nAnd that is \
         all.\n",
    );
    let out = scratch.path().join("artifact");

    package::publish_from(&root, &root.join(".headwater/packages/acme-fixture"), &out)
        .expect("an indented block prints a path rather than referring to one");
}

/// A backtick run whose information string carries a backtick opens no fence,
/// so the document after it is still read.
///
/// CommonMark refuses such a run as an opener, because the text after it is
/// ambiguous with a code span. The reader tested that rule at the closing end
/// and not at the opening one, so a line like `` ```a`b `` opened a fence that
/// nothing ever closed and **every line to the end of the file went unread**.
/// That is the invisibility this whole rule exists to refuse, reached through
/// the one end that had no test.
///
/// **No line in this corpus is shaped that way, and the case is here anyway.**
/// A hole in a check whose purpose is to not go blind is worth closing on the
/// day it is found rather than on the day somebody writes the line.
#[test]
fn a_backtick_run_with_a_backtick_in_its_information_string_opens_no_fence() {
    let scratch = Scratch::new("reference-opener");
    let root = publisher(&scratch, None);
    scratch.write(
        "publisher/.headwater/packages/acme-fixture/notes.md",
        "# Notes\n\n```a`b\n\nThe worked example is [in the corpus](corpus/after-the-run.md).\n",
    );
    let out = scratch.path().join("artifact");

    let refused =
        package::publish_from(&root, &root.join(".headwater/packages/acme-fixture"), &out)
            .expect_err("the run opens no fence, so the reference below it is a reference");

    assert!(
        headwater_resolve::render_errors(&refused).contains("corpus/after-the-run.md"),
        "the reader opened a fence nothing closes and stopped seeing the document"
    );
}

/// The literal a tree vendored before #792 carries, spelled out rather than
/// taken from [`package::PACKAGES`] because the whole case is that the two
/// differ.
const OLD_ROOT: &str = "packages";

/// True when `message` names the old root as a path in its own right, rather
/// than as the tail of the new one.
///
/// `.headwater/packages/` ends in `packages/`, so a bare `contains` answers true
/// for every refusal the moved engine writes. Blanking the new root first is
/// what makes the question answerable at all.
fn names_the_old_root(message: &str) -> bool {
    message
        .replace(package::PACKAGES, "<the new root>")
        .contains(&format!("{OLD_ROOT}/"))
}

/// A directory standing at the old `packages/` root is named in one refusal,
/// and a tree that carries no such directory is told nothing about it.
///
/// [#792](https://github.com/headwater-ai/headwater/issues/792) moved the
/// vendored package root to `.headwater/packages/`. Every tree vendored before
/// that move carries a directory at the old root, and after the move nothing
/// reads it. Left silent, the lookup reports only that no package declares the
/// name, while the package the adopter installed sits right there unread: a
/// check that cannot run, reading exactly like a check that passes.
///
/// **[`package::find`] can fail to find a package two ways, and this holds
/// both of them positively and negatively.** It fails at `read_dir` when the
/// new root is not there at all, which is the tree of an adopter who has not
/// vendored since the move. It falls through to the zero-match arm when the
/// new root *is* there and nothing under it declares the name, which is the
/// tree of an adopter who has vendored something since — and that is the arm a
/// real adopter reaches, because `vendor` creates the new root on its way in.
/// One arrangement of the four would have left half the behavior held by
/// nothing.
///
/// The negative arrangements are the half that can fail quietly. A refusal
/// that named the old root on every tree would pass the positive assertions
/// while saying nothing about the tree it is printed for —
/// [#211](https://github.com/headwater-ai/headwater/issues/211)'s defect,
/// where a fixture passed by reporting the ambient outcome.
#[test]
fn a_directory_at_the_old_package_root_is_named_in_the_refusal() {
    let scratch = Scratch::new("stale-old-root");
    let out = scratch.path().join("artifact");

    /// A package the walk can read, planted under `at`.
    fn plant(scratch: &Scratch, at: &str, directory: &str, name: &str) {
        scratch.write(
            &format!("{at}/{directory}/package.yml"),
            &format!("package: {name}\nversion: 1.0.0\ncontents:\n  taxonomy: taxonomy.yml\n"),
        );
        scratch.write(
            &format!("{at}/{directory}/taxonomy.yml"),
            &TAXONOMY.replace("taxonomy: acme/fixture", &format!("taxonomy: {name}")),
        );
    }

    let refusal_over = |tree: &str| -> String {
        let root = scratch.path().join(tree);
        let refused = package::publish(&root, "acme/fixture", &out)
            .expect_err("no root this test builds resolves `acme/fixture`");
        headwater_resolve::render_errors(&refused)
    };

    // 1. The old root carries the package and the new root is not there. This
    //    is the `read_dir` arm, and it is the tree of an adopter who has not
    //    run `vendor` since the move.
    plant(
        &scratch,
        &format!("unvendored/{OLD_ROOT}"),
        "acme-fixture",
        "acme/fixture",
    );
    let unvendored = refusal_over("unvendored");
    assert!(
        names_the_old_root(&unvendored),
        "a package sits at the old root, the new root is absent, and the refusal never names \
         the old one, so the adopter is told their taxonomy does not exist:\n{unvendored}"
    );
    assert!(
        unvendored.contains(package::PACKAGES),
        "the refusal names the old root and not the root to move it to:\n{unvendored}"
    );

    // 2. The old root carries the package and the new root carries a different
    //    one. This is the zero-match arm: the walk reads the new root, finds a
    //    package, and finds that it declares another name. It is the tree of an
    //    adopter who vendored something after the move and left the old
    //    directory standing, which is the state `vendor` itself produces.
    plant(
        &scratch,
        &format!("vendored/{OLD_ROOT}"),
        "acme-fixture",
        "acme/fixture",
    );
    plant(
        &scratch,
        &format!("vendored/{}", package::PACKAGES),
        "other-taxonomy",
        "other/taxonomy",
    );
    let vendored = refusal_over("vendored");
    assert!(
        names_the_old_root(&vendored),
        "the new root is there and the old one still carries the package, and the refusal \
         never names it. This is the tree `vendor` leaves behind, so it is the one an adopter \
         actually meets:\n{vendored}"
    );
    assert!(
        vendored.contains(package::PACKAGES),
        "the refusal names the old root and not the root to move it to:\n{vendored}"
    );

    // 3. The new root is there and no old root is. The zero-match arm again,
    //    and it must say nothing about a directory this tree does not have.
    plant(
        &scratch,
        &format!("clean-vendored/{}", package::PACKAGES),
        "other-taxonomy",
        "other/taxonomy",
    );
    let clean_vendored = refusal_over("clean-vendored");
    assert!(
        !names_the_old_root(&clean_vendored),
        "the old root is named on a tree that has no directory there, so the sentence is \
         ambient and says nothing about the tree it is printed for:\n{clean_vendored}"
    );

    // 4. Neither root is there. The `read_dir` arm again, negatively, so that
    //    arm is held from both sides as well.
    let bare = scratch.path().join("bare");
    std::fs::create_dir_all(bare.join("docs")).expect("the bare tree is made");
    let bare = refusal_over("bare");
    assert!(
        !names_the_old_root(&bare),
        "a tree with neither root is told about a directory at the old one:\n{bare}"
    );

    // 5. A `packages/` directory that is not a Headwater package at all: a
    //    JavaScript monorepo's workspace, with `packages/app/package.json`.
    //    Both arms must stay silent about it (#2389), because the advice to move
    //    it would move the project's own source.
    scratch.write(
        &format!("monorepo-bare/{OLD_ROOT}/app/package.json"),
        "{\"name\": \"app\"}\n",
    );
    let monorepo_bare = refusal_over("monorepo-bare");
    assert!(
        !names_the_old_root(&monorepo_bare),
        "a `packages/` of another tool is named in the `read_dir` arm:\n{monorepo_bare}"
    );
    scratch.write(
        &format!("monorepo-vendored/{OLD_ROOT}/app/package.json"),
        "{\"name\": \"app\"}\n",
    );
    plant(
        &scratch,
        &format!("monorepo-vendored/{}", package::PACKAGES),
        "other-taxonomy",
        "other/taxonomy",
    );
    let monorepo_vendored = refusal_over("monorepo-vendored");
    assert!(
        !names_the_old_root(&monorepo_vendored),
        "a `packages/` of another tool is named in the zero-match arm:\n{monorepo_vendored}"
    );

    // 6. Manifests at `packages/app/package.yml` that do not read as a
    //    Headwater package. Each is planted once with no new root and once
    //    beside one, so both arms are held, and the refusal must not name the
    //    directory in any way: no advice and no parse error of its own.
    //    Each but the first three fails exactly one test of the evidence and
    //    passes the rest, with `taxonomy.yml` planted beside it, so that
    //    dropping any one test from the engine turns this case red.
    let look_alikes: [(&str, &str); 11] = [
        // Another tool's manifest.
        ("another-tool", "name: app\nversion: 1.0.0\n"),
        // A file that does not parse.
        ("unparsed", "package: [app\n  : : :\n"),
        // A Headwater-shaped manifest whose name has no publisher and which
        // declares no contents.
        ("no-contents", "package: app\nversion: 1.0.0\n"),
        // No publisher in the name: only the `/` test refuses this one.
        (
            "no-publisher",
            "package: app\nversion: 1.0.0\ncontents:\n  taxonomy: taxonomy.yml\n",
        ),
        // No version: only the version test refuses this one.
        (
            "no-version",
            "package: acme/app\ncontents:\n  taxonomy: taxonomy.yml\n",
        ),
        // A full name and a version, but no `contents.taxonomy`: only the
        // contents test refuses this one.
        ("no-taxonomy", "package: acme/app\nversion: 1.0.0\n"),
        // `contents.taxonomy` names a file that is not there: only the test
        // that the file exists refuses this one.
        (
            "taxonomy-missing",
            "package: acme/app\nversion: 1.0.0\ncontents:\n  taxonomy: absent.yml\n",
        ),
        // An empty version: only the test that the version is non-empty
        // refuses this one.
        (
            "empty-version",
            "package: acme/app\nversion: \"\"\ncontents:\n  taxonomy: taxonomy.yml\n",
        ),
        // `contents.taxonomy` climbs out of the package to a file that is
        // there, `packages/outside.yml`: only the `leaves` test refuses it.
        (
            "taxonomy-escapes",
            "package: acme/app\nversion: 1.0.0\ncontents:\n  taxonomy: ../outside.yml\n",
        ),
        // `contents.taxonomy` names a directory in the package: only the test
        // that it names a file refuses this one.
        (
            "taxonomy-directory",
            "package: acme/app\nversion: 1.0.0\ncontents:\n  taxonomy: a-directory\n",
        ),
        // A name with a `/` that is not a package name, by a space or by a
        // `..` segment: only `names_a_package` refuses these.
        (
            "name-with-space",
            "package: my app/x\nversion: 1.0.0\ncontents:\n  taxonomy: taxonomy.yml\n",
        ),
    ];
    // The `..` name is a separate case because YAML needs it quoted.
    let look_alikes = look_alikes.into_iter().chain([(
        "name-climbs",
        "package: \"../x\"\nversion: 1.0.0\ncontents:\n  taxonomy: taxonomy.yml\n",
    )]);
    for (label, manifest) in look_alikes {
        for vendored in [false, true] {
            let tree = format!("look-alike-{label}-{vendored}");
            scratch.write(&format!("{tree}/{OLD_ROOT}/app/package.yml"), manifest);
            scratch.write(&format!("{tree}/{OLD_ROOT}/app/taxonomy.yml"), TAXONOMY);
            scratch.write(&format!("{tree}/{OLD_ROOT}/outside.yml"), TAXONOMY);
            scratch.write(
                &format!("{tree}/{OLD_ROOT}/app/a-directory/taxonomy.yml"),
                TAXONOMY,
            );
            if vendored {
                plant(
                    &scratch,
                    &format!("{tree}/{}", package::PACKAGES),
                    "other-taxonomy",
                    "other/taxonomy",
                );
            }
            let refused = refusal_over(&tree);
            assert!(
                !names_the_old_root(&refused) && !refused.contains("app/package.yml"),
                "`{label}` is not a Headwater package and the refusal names it \
                 (new root present: {vendored}):\n{refused}"
            );
            assert!(!refused.to_lowercase().contains("delete"), "{refused}");
        }
    }

    // 6b. A `package.yml` that is a symbolic link to a manifest that would
    //     read as a Headwater package. The evidence is a regular file, so the
    //     link says nothing.
    #[cfg(unix)]
    for vendored in [false, true] {
        let tree = format!("look-alike-symlink-{vendored}");
        scratch.write(
            &format!("{tree}/elsewhere.yml"),
            "package: acme/app\nversion: 1.0.0\ncontents:\n  taxonomy: taxonomy.yml\n",
        );
        scratch.write(&format!("{tree}/{OLD_ROOT}/app/taxonomy.yml"), TAXONOMY);
        std::os::unix::fs::symlink(
            scratch.path().join(&tree).join("elsewhere.yml"),
            scratch
                .path()
                .join(&tree)
                .join(OLD_ROOT)
                .join("app/package.yml"),
        )
        .expect("the link is made");
        if vendored {
            plant(
                &scratch,
                &format!("{tree}/{}", package::PACKAGES),
                "other-taxonomy",
                "other/taxonomy",
            );
        }
        let refused = refusal_over(&tree);
        assert!(
            !names_the_old_root(&refused),
            "a linked `package.yml` is named (new root present: {vendored}):\n{refused}"
        );
    }

    // 7. A real Headwater package beside a project's own `packages/app/`. Both
    //    arms name the package and the place to move it to, and never the
    //    project's directory.
    for vendored in [false, true] {
        let tree = format!("mixed-{vendored}");
        plant(
            &scratch,
            &format!("{tree}/{OLD_ROOT}"),
            "acme-fixture",
            "acme/fixture",
        );
        scratch.write(
            &format!("{tree}/{OLD_ROOT}/app/package.json"),
            "{\"name\": \"app\"}\n",
        );
        if vendored {
            plant(
                &scratch,
                &format!("{tree}/{}", package::PACKAGES),
                "other-taxonomy",
                "other/taxonomy",
            );
        }
        let mixed = refusal_over(&tree);
        assert!(
            mixed.contains(&format!("`{OLD_ROOT}/acme-fixture/`"))
                && mixed.contains(&format!("`{}/acme-fixture/`", package::PACKAGES))
                && mixed.contains("acme/fixture 1.0.0"),
            "the package at the old root is not named with its new place \
             (new root present: {vendored}):\n{mixed}"
        );
        assert!(
            !mixed.contains(&format!("{OLD_ROOT}/app")),
            "the project's own directory is named beside the package \
             (new root present: {vendored}):\n{mixed}"
        );
        assert!(
            !mixed.to_lowercase().contains("delete"),
            "the refusal tells the reader to delete a path (new root present: {vendored}):\n{mixed}"
        );
    }

    // 7b. Two packages at the old root are named one line each, in path
    //     order, whatever order the directory listing gives.
    plant(
        &scratch,
        &format!("two/{OLD_ROOT}"),
        "zeta-taxonomy",
        "zeta/taxonomy",
    );
    plant(
        &scratch,
        &format!("two/{OLD_ROOT}"),
        "acme-fixture",
        "acme/fixture",
    );
    let two = refusal_over("two");
    let first = two.find(&format!("`{OLD_ROOT}/acme-fixture/`"));
    let second = two.find(&format!("`{OLD_ROOT}/zeta-taxonomy/`"));
    assert!(
        matches!((first, second), (Some(first), Some(second)) if first < second),
        "the two packages at the old root are not each named in path order:\n{two}"
    );

    // 8. No arrangement tells the reader to delete anything (#2389). A moved
    //    directory is gone, and a copy left behind is harmless.
    for (label, refused) in [
        ("unvendored", &unvendored),
        ("vendored", &vendored),
        ("clean-vendored", &clean_vendored),
        ("bare", &bare),
        ("monorepo-bare", &monorepo_bare),
        ("monorepo-vendored", &monorepo_vendored),
    ] {
        assert!(
            !refused.to_lowercase().contains("delete"),
            "the `{label}` refusal tells the reader to delete a path:\n{refused}"
        );
    }
}
