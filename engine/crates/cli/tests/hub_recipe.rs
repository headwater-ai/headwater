// SPDX-License-Identifier: Apache-2.0
//! A hub's recipe lives in the hub's own folder and pins upstream by digest.
//!
//! An organization's hub vendors `headwater/standard` unedited and keeps its
//! assembly recipe in a folder it owns, `hub/acme/`, with `from.digest` beside
//! `from.package`. `headwater taxonomy publish --assembly hub/acme` finds
//! upstream by the recipe's `from.package` name, verifies it against
//! `from.digest` before it reads anything of it, and publishes the flattened
//! package (HW-DR-0145, its second amendment of HW-DR-0053, and the `publish`
//! row of `docs/interfaces/headwater-taxonomy.md`).
//!
//! Before this, `assembly::read` held every recipe to the package that carries
//! it, so the only loop was to copy upstream, add a recipe directory to the
//! copy, and publish the copy. A copy with an added directory can never satisfy
//! a digest pin, so nothing showed whether the rest of the copy was edited too.
//!
//! The overlay in these cases adds one relation between kinds of two selected
//! bundles, which every engine since the assembly overlay landed admits, so
//! the cases prove the digest pin and nothing about what a hub layer may do.

use std::path::{Path, PathBuf};
use std::process::Command;

fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../..")
        .canonicalize()
        .expect("the repository root resolves")
}

/// This repository's vendored release of `headwater/standard`, the upstream a
/// hub vendors. It carries a release record, so `vendor` installs it as is.
fn upstream() -> PathBuf {
    repository().join(".headwater/packages/headwater-standard")
}

/// The digest of a published directory, read from its own release record.
fn digest_of(directory: &Path) -> String {
    headwater_resolve::release::at(directory)
        .expect("the release record reads")
        .digest
}

/// The `version` a package manifest declares.
fn version_of(directory: &Path) -> String {
    let manifest = headwater_resolve::package::manifest_at(directory).expect("the manifest reads");
    manifest
        .get("version")
        .and_then(|node| node.value.as_scalar())
        .map(|scalar| scalar.text.clone())
        .expect("the manifest declares a version")
}

/// A scratch tree that removes itself, named for the case that made it.
struct Root(PathBuf);

impl Root {
    fn new(label: &str) -> Root {
        let at = std::env::temp_dir().join(format!(
            "headwater-cli-hub-recipe-{}-{label}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&at);
        std::fs::create_dir_all(&at).expect("the scratch tree is made");
        Root(at)
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for Root {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn write(path: &Path, text: &str) {
    std::fs::create_dir_all(path.parent().expect("the file has a parent"))
        .expect("the parent is made");
    std::fs::write(path, text).expect("the fixture file is written");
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

/// Run the binary with `cwd` as its working directory and `root` as `--root`.
fn run(cwd: &Path, root: &Path, arguments: &[&str]) -> (Option<i32>, String, String) {
    let output = Command::new(env!("CARGO_BIN_EXE_headwater"))
        .current_dir(cwd)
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

/// The recipe a hub keeps in its own folder.
fn recipe(version: &str, upstream_version: &str, digest: &str) -> String {
    format!(
        "assembly: acme\npackage: acme/taxonomy\nversion: {version}\nfrom:\n  package: headwater/standard@{upstream_version}\n  digest: {digest}\n  bundles: [design-spec, evidence-and-obligation, decision-record]\noverlay: overlay.yml\n"
    )
}

/// A relation between a kind of `design-spec` and a kind of `decision-record`.
const OVERLAY: &str = "add:\n  relations.acme_tracks:\n    family: evidence\n    from: [design_spec]\n    to: [obligation_record]\n    cardinality: many\n    created_by: author\n";

/// A hub that vendored `artifact` unedited, with `hub/acme/` pinning it.
fn hub(root: &Root, artifact: &Path) -> PathBuf {
    let hub = root.path().join("hub-repository");
    std::fs::create_dir_all(&hub).expect("the hub is made");
    let digest = digest_of(artifact);
    let (code, _stdout, stderr) = run(
        &hub,
        &hub,
        &[
            "taxonomy",
            "vendor",
            artifact.to_str().expect("the artifact path is UTF-8"),
            "--expect",
            &digest,
        ],
    );
    assert_eq!(code, Some(0), "the hub vendors upstream unedited: {stderr}");
    write(
        &hub.join("hub/acme/assembly.yml"),
        &recipe("1.0.0", &version_of(artifact), &digest),
    );
    write(&hub.join("hub/acme/overlay.yml"), OVERLAY);
    hub
}

fn publish(hub: &Path, out: &Path, extra: &[&str]) -> (Option<i32>, String, String) {
    let out = out.to_str().expect("the output path is UTF-8");
    let mut arguments = vec![
        "taxonomy",
        "publish",
        "--assembly",
        "hub/acme",
        "--out",
        out,
    ];
    arguments.extend_from_slice(extra);
    run(hub, hub, &arguments)
}

fn vendored(hub: &Path) -> PathBuf {
    hub.join(".headwater/packages/headwater-standard")
}

#[test]
fn a_hub_recipe_outside_the_package_publishes_over_an_unedited_vendored_upstream_and_refuses_an_edited_one(
) {
    let root = Root::new("publishes");
    let hub = hub(&root, &upstream());
    let digest = digest_of(&upstream());

    let out = root.path().join("acme-1.0.0");
    let (code, stdout, stderr) = publish(&hub, &out, &[]);
    assert_eq!(code, Some(0), "{stderr}");
    assert!(stdout.contains("published acme/taxonomy 1.0.0"), "{stdout}");
    let manifest = std::fs::read_to_string(out.join("package.yml")).expect("the manifest reads");
    assert!(manifest.contains("form: flattened"), "{manifest}");
    assert!(
        manifest.contains(&format!("package_digest: \"{digest}\"")),
        "the flattened manifest records the release it was derived from: {manifest}"
    );
    let taxonomy = std::fs::read_to_string(out.join("taxonomy.yml")).expect("the taxonomy reads");
    assert!(
        taxonomy.contains("acme_tracks"),
        "the overlay reached the artifact"
    );

    // One changed byte in the vendored taxonomy is refused, names the file,
    // and writes nothing at `--out`.
    let edited = vendored(&hub).join("taxonomy.yml");
    let original = std::fs::read(&edited).expect("the vendored taxonomy reads");
    let mut bytes = original.clone();
    let at = bytes
        .iter()
        .position(|byte| *byte == b'a')
        .expect("the taxonomy holds an `a`");
    bytes[at] = b'b';
    assert_eq!(
        bytes.iter().zip(&original).filter(|(a, b)| a != b).count(),
        1
    );
    std::fs::write(&edited, &bytes).expect("the vendored taxonomy is edited");
    let one_byte = root.path().join("acme-one-byte");
    let (code, stdout, stderr) = publish(&hub, &one_byte, &[]);
    assert_eq!(
        code,
        Some(1),
        "one changed byte publishes: {stdout}{stderr}"
    );
    assert!(
        stderr.contains("taxonomy.yml was published as"),
        "the refusal names the file that moved: {stderr}"
    );
    assert!(
        !one_byte.exists(),
        "a refused publish wrote at --out: {}",
        one_byte.display()
    );

    // An edit that leaves the taxonomy as YAML no reader can parse. A refusal
    // that names a parse error would prove the taxonomy was read before the
    // digest was checked.
    let mut bytes = original;
    bytes.extend_from_slice(b"\n: [unclosed\n");
    std::fs::write(&edited, bytes).expect("the vendored taxonomy is edited");

    let refused = root.path().join("acme-refused");
    let (code, stdout, stderr) = publish(&hub, &refused, &[]);
    assert_eq!(
        code,
        Some(1),
        "an edited upstream publishes: {stdout}{stderr}"
    );
    assert!(stderr.contains("nothing was published"), "{stderr}");
    assert!(
        stderr.contains("taxonomy.yml was published as"),
        "the refusal names the file that moved: {stderr}"
    );
    assert!(
        stderr.contains(&digest),
        "the refusal names the pinned digest: {stderr}"
    );
    assert!(
        !refused.exists(),
        "a refused publish wrote at --out: {}",
        refused.display()
    );
}

/// Every file under `directory`, by its path from there, sorted.
fn files_of(directory: &Path) -> Vec<String> {
    let members = headwater_resolve::release::members(directory).expect("the files read");
    let mut paths: Vec<String> = members.into_iter().map(|member| member.path).collect();
    // The walk leaves the record file out, because no digest covers it.
    if directory.join("release.yml").exists() {
        paths.push("release.yml".to_string());
    }
    paths.sort();
    paths
}

/// The declarations at `key` of a YAML file, or the whole file with no key, in
/// one spelling, so that two files are compared by value.
fn values(path: &Path, key: Option<&str>) -> String {
    let text = std::fs::read_to_string(path).expect("the file reads");
    let loaded = headwater_yaml::load(&text).expect("the file loads");
    let map = loaded.value.as_map().expect("a mapping");
    let found = match key {
        Some(key) => &map.get(key).expect("the key is there").value,
        None => &loaded.value,
    };
    headwater_resolve::render::value(found)
}

/// `text` with the character after the first `needle` inside the top-level
/// block `key` changed.
fn one_byte_in(text: &str, key: &str, needle: &str) -> String {
    let block = text.find(&format!("\n{key}:\n")).expect("the block");
    let at = block + text[block..].find(needle).expect("the needle") + needle.len();
    let with = if &text[at..=at] == "0" { "1" } else { "0" };
    let mut edited = text.to_string();
    edited.replace_range(at..=at, with);
    edited
}

/// `headwater/standard` as shipped, published again for engines from 0.16.0.
fn upstream_from_0_16(root: &Root) -> PathBuf {
    let source = root.path().join("upstream-source");
    copy(&upstream(), &source);
    std::fs::remove_file(source.join("release.yml")).expect("the record goes");
    let manifest = source.join("package.yml");
    let text = std::fs::read_to_string(&manifest).expect("the manifest reads");
    let mut stated = 0;
    let lines: Vec<&str> = text
        .lines()
        .map(|line| {
            if line.starts_with("requires_engine:") {
                stated += 1;
                "requires_engine: \">=0.16.0 <2\""
            } else {
                line
            }
        })
        .collect();
    assert_eq!(stated, 1, "the manifest states one range");
    write(&manifest, &format!("{}\n", lines.join("\n")));
    let artifact = root.path().join("upstream-artifact");
    let (code, _stdout, stderr) = run(
        root.path(),
        root.path(),
        &[
            "taxonomy",
            "publish",
            "--from",
            source.to_str().expect("UTF-8"),
            "--out",
            artifact.to_str().expect("UTF-8"),
        ],
    );
    assert_eq!(code, Some(0), "upstream publishes: {stderr}");
    artifact
}

/// A hub over a release whose `requires_engine` names a build (#2761).
///
/// An engine before the refusal could publish such a release, so the case
/// writes its record by hand. The release still installs. The hub cannot edit
/// a package that its recipe pins by digest, so the message says where the
/// change goes, and the hub writes nothing.
#[test]
fn a_hub_recipe_over_a_release_whose_engine_range_names_a_build_is_refused_and_says_who_changes_it()
{
    let root = Root::new("upstream-names-a-build");
    let artifact = upstream_from_0_16(&root);
    let manifest = artifact.join("package.yml");
    let text = std::fs::read_to_string(&manifest).expect("the manifest reads");
    let range = ">=0.16.0+acme <2";
    write(&manifest, &text.replacen(">=0.16.0 <2", range, 1));
    let mut record = headwater_resolve::release::at(&artifact).expect("the record reads");
    record.requires_engine = Some(range.to_string());
    record.members = headwater_resolve::release::members(&artifact).expect("the members read");
    record.digest = headwater_resolve::release::digest_of(&record.members);
    write(
        &artifact.join("release.yml"),
        &headwater_resolve::release::render(&record),
    );

    let hub = hub(&root, &artifact);
    let out = root.path().join("acme-1.0.0");
    let (code, _stdout, stderr) = publish(&hub, &out, &[]);
    let said = stderr.split_whitespace().collect::<Vec<_>>().join(" ");
    assert_eq!(code, Some(1), "{stderr}");
    assert!(!out.exists(), "a refused publish wrote");
    assert!(
        said.contains("names a build in `>=0.16.0+acme`"),
        "{stderr}"
    );
    assert!(
        said.contains("The recipe pins this package by digest"),
        "{stderr}"
    );
}

/// The decisive case of the second form of a flattened package (HW-DR-0194).
///
/// `one_file: true` in the recipe of a hub puts the taxonomy, the conformance
/// rules and the release record into the generated manifest. Upstream here is
/// the shipped `headwater/standard`, published again with a range that admits
/// engines that cannot read the form. The range that ships has excluded them
/// since 5.13.1, so a test over it would pass with no raise at all.
#[test]
fn a_hub_recipe_can_publish_its_flattened_package_as_one_manifest() {
    let root = Root::new("one-manifest");
    let upstream = upstream_from_0_16(&root);
    let hub = hub(&root, &upstream);
    let several = root.path().join("several");
    let (code, _stdout, stderr) = publish(&hub, &several, &[]);
    assert_eq!(code, Some(0), "{stderr}");
    let doctrine = |files: &[String]| -> Vec<String> {
        let inside = |file: &&String| file.starts_with("doctrine/acme/");
        files.iter().filter(inside).cloned().collect()
    };
    let before = files_of(&several);
    for file in ["taxonomy.yml", "conformance.yml", "release.yml"] {
        assert!(before.iter().any(|found| found == file), "{before:?}");
    }

    let at = hub.join("hub/acme/assembly.yml");
    let written = std::fs::read_to_string(&at).expect("the recipe reads");
    write(&at, &format!("{written}one_file: true\n"));
    let out = root.path().join("one");
    let (code, _stdout, stderr) = publish(&hub, &out, &[]);
    assert_eq!(code, Some(0), "{stderr}");
    let mut expected = doctrine(&before);
    assert!(!expected.is_empty(), "{before:?}");
    expected.push("package.yml".to_string());
    assert_eq!(files_of(&out), expected);

    // The two forms declare the same things.
    let manifest = out.join("package.yml");
    assert_eq!(
        values(&manifest, Some("taxonomy")),
        values(&several.join("taxonomy.yml"), None)
    );
    assert_eq!(
        values(&manifest, Some("conformance")),
        values(&several.join("conformance.yml"), Some("conformance"))
    );

    // No engine that cannot read the form is in the range, although upstream
    // admits some.
    let range = |directory: &Path| {
        let manifest = headwater_resolve::package::manifest_at(directory).expect("it reads");
        let node = manifest.get("requires_engine").expect("it states a range");
        node.value.as_scalar().expect("a scalar").text.clone()
    };
    let admits = |range: &str, engine: &str| {
        headwater_resolve::release::satisfies(range, engine).expect("the range reads")
    };
    assert!(admits(&range(&upstream), "0.16.0"));
    assert!(!admits(&range(&out), "0.16.0"), "{}", range(&out));
    assert!(!admits(&range(&out), "0.17.9"), "{}", range(&out));
    assert!(admits(&range(&out), headwater_resolve::release::ENGINE));

    // Every verb of a consumer takes it, and refuses one changed byte.
    let digest = digest_of(&out);
    let spoke = root.path().join("consumer");
    write(
        &spoke.join(".headwater/taxonomy.yml"),
        &format!(
            "taxonomy:\n  package: acme/taxonomy\n  version: 1.0.0\n  digest: {digest}\ncorpus:\n  namespace: ACME\n  root: docs\n"
        ),
    );
    std::fs::create_dir_all(spoke.join("docs")).expect("the corpus root is made");
    let vendor = |from: &Path| {
        let from = from.to_str().expect("the artifact path is UTF-8");
        run(
            &spoke,
            &spoke,
            &["taxonomy", "vendor", from, "--expect", &digest],
        )
    };
    let gates = [
        &["check", "--strict"][..],
        &["conformance", "--level", "L0"],
    ];
    let (code, _stdout, stderr) = vendor(&out);
    assert_eq!(code, Some(0), "{stderr}");
    let (code, _stdout, stderr) = run(&spoke, &spoke, &["taxonomy", "resolve"]);
    assert_eq!(code, Some(0), "{stderr}");
    for gate in gates {
        let (code, stdout, stderr) = run(&spoke, &spoke, gate);
        assert_eq!(code, Some(0), "{gate:?}: {stdout}{stderr}");
    }

    let installed = spoke.join(".headwater/packages/acme-taxonomy/package.yml");
    let text = std::fs::read_to_string(&installed).expect("the installed manifest reads");
    for (block, needle) in [
        ("taxonomy", "intent: "),
        ("conformance", "title: "),
        ("release", "digest: sha256:"),
    ] {
        let edited = one_byte_in(&text, block, needle);
        let fetched = root.path().join(format!("fetched-{block}"));
        copy(&out, &fetched);
        write(&fetched.join("package.yml"), &edited);
        let (code, _stdout, stderr) = vendor(&fetched);
        assert_eq!(code, Some(1), "vendor took an edit of {block}: {stderr}");

        write(&installed, &edited);
        for gate in gates {
            let (code, stdout, _stderr) = run(&spoke, &spoke, gate);
            assert_eq!(
                code,
                Some(1),
                "{gate:?} passed an edit of {block}: {stdout}"
            );
        }
        write(&installed, &text);
    }
}

/// A hub that states the upstream release in its own version, `5.10.1-acme.1`,
/// publishes an artifact that every consumer verb reads (#2371, HW-DR-0157).
///
/// The version is a SemVer 2.0.0 pre-release. Every verb that compares text
/// took it before, and the one that reads a range did not, so a consumer could
/// take the release and could not measure the next one.
#[test]
fn a_hub_version_that_is_a_pre_release_is_vendored_resolved_checked_and_measured() {
    const VERSION: &str = "5.10.1-acme.1";
    let root = Root::new("pre-release");
    let hub = hub(&root, &upstream());
    let at_version = |version: &str| {
        write(
            &hub.join("hub/acme/assembly.yml"),
            &recipe(version, &version_of(&upstream()), &digest_of(&upstream())),
        );
        let out = root.path().join(format!("acme-{version}"));
        let (code, _stdout, stderr) = publish(&hub, &out, &[]);
        assert_eq!(code, Some(0), "{version}: {stderr}");
        assert_eq!(version_of(&out), version);
        out
    };
    let out = at_version(VERSION);
    let artifact = out.to_str().expect("the artifact path is UTF-8");

    let spoke = root.path().join("consumer");
    write(
        &spoke.join(".headwater/taxonomy.yml"),
        &format!(
            "taxonomy:\n  package: acme/taxonomy\n  version: {VERSION}\n  digest: {}\n  overlay: .headwater/overlay.yml\ncorpus:\n  root: docs\n",
            digest_of(&out)
        ),
    );
    write(&spoke.join(".headwater/overlay.yml"), "namespace: ACME\n");
    write(&spoke.join("docs/README.md"), "# The corpus\n");
    for arguments in [
        &["taxonomy", "vendor", artifact][..],
        &["taxonomy", "resolve"],
        &["check"],
    ] {
        let (code, stdout, stderr) = run(&spoke, &spoke, arguments);
        assert_eq!(code, Some(0), "{arguments:?}: {stdout}{stderr}");
    }

    let measured = |artifact: &str, to: &str| {
        run(
            &spoke,
            &spoke,
            &[
                "taxonomy",
                "diff",
                artifact,
                "--to",
                to,
                "--now",
                "2026-08-01",
            ],
        )
    };
    for to in [VERSION, "=5.10.1-acme.1", ">=5.10.1-acme.1 <6"] {
        let (code, stdout, stderr) = measured(artifact, to);
        assert_eq!(code, Some(0), "--to {to}: {stderr}");
        for dimension in [
            "classification",
            "instance_validity",
            "consequence",
            "projection",
            "identifier",
            "addressability",
        ] {
            assert!(
                stdout.contains(dimension),
                "--to {to} measures {dimension}: {stdout}"
            );
        }
    }
    for (to, below) in [
        ("5.10.1", true),
        (">=5.10.1 <6", true),
        (">=5.10 <6", false),
    ] {
        let (code, stdout, stderr) = measured(artifact, to);
        assert_eq!(code, Some(1), "--to {to}: {stdout}");
        assert!(
            stderr.contains("the artifact declares 5.10.1-acme.1"),
            "{stderr}"
        );
        assert!(
            stderr.contains("names a pre-release of the same three numbers"),
            "{stderr}"
        );
        assert!(stderr.contains("Write `=5.10.1-acme.1`"), "{stderr}");
        assert_eq!(stderr.contains("it sorts below 5.10.1"), below, "{stderr}");
        assert!(!stderr.contains("wrong directory"), "{stderr}");
    }
    // Another version is another directory, as it was for a plain release.
    let (code, _stdout, stderr) = measured(artifact, "5.10.1-acme.2");
    assert_eq!(code, Some(1), "{stderr}");
    assert!(stderr.contains("wrong directory"), "{stderr}");

    // Build metadata orders nothing, and `--to` still asserts which artifact
    // this is, because two builds are two releases with two digests.
    let built = at_version("5.10.1+acme.1");
    let built = built.to_str().expect("the artifact path is UTF-8");
    for to in ["5.10.1+acme.1", "=5.10.1+acme.1", "5.10.1", ">=5.10 <6"] {
        let (code, _stdout, stderr) = measured(built, to);
        assert_eq!(code, Some(0), "--to {to}: {stderr}");
    }
    for to in ["5.10.1+acme.2", "=5.10.1+acme.2"] {
        let (code, _stdout, stderr) = measured(built, to);
        assert_eq!(code, Some(1), "--to {to} names another build");
        assert!(
            stderr.contains("5.10.1+acme.2 is another artifact"),
            "{stderr}"
        );
    }
}

#[test]
fn a_bare_value_that_names_a_recipe_directory_is_read_as_a_path() {
    let root = Root::new("bare");
    let hub = hub(&root, &upstream());

    // From inside `hub/`, `acme` holds no separator and names a directory with
    // an `assembly.yml`, so it is the recipe there and not a name under the
    // package's `contents.assemblies`, which has no `acme`.
    let out = root.path().join("out");
    let (code, stdout, stderr) = run(
        &hub.join("hub"),
        &hub,
        &[
            "taxonomy",
            "publish",
            "--assembly",
            "acme",
            "--out",
            out.to_str().expect("UTF-8"),
        ],
    );
    assert_eq!(code, Some(0), "{stderr}");
    assert!(stdout.contains("published acme/taxonomy 1.0.0"), "{stdout}");
}

#[test]
fn a_hub_recipe_that_pins_another_release_is_refused_with_both_digests() {
    let root = Root::new("another-release");
    let hub = hub(&root, &upstream());
    let actual = digest_of(&upstream());
    let wrong = format!("sha256:{}", "0".repeat(64));
    write(
        &hub.join("hub/acme/assembly.yml"),
        &recipe("1.0.0", &version_of(&upstream()), &wrong),
    );

    let out = root.path().join("out");
    let (code, _stdout, stderr) = publish(&hub, &out, &[]);
    assert_eq!(code, Some(1), "{stderr}");
    assert!(stderr.contains(&wrong), "{stderr}");
    assert!(stderr.contains(&actual), "{stderr}");
    assert!(!out.exists(), "a refused publish wrote at --out");

    // The right digest and the wrong version: the digest holds, and the recipe
    // is then held to the manifest of the release it pinned.
    write(
        &hub.join("hub/acme/assembly.yml"),
        &recipe("1.0.0", "9.9.9", &actual),
    );
    let (code, _stdout, stderr) = publish(&hub, &out, &[]);
    assert_eq!(code, Some(1), "{stderr}");
    assert!(
        stderr.contains("headwater/standard@9.9.9") && stderr.contains("pins by digest"),
        "{stderr}"
    );
    assert!(!out.exists(), "a refused publish wrote at --out");
}

#[test]
fn a_hub_recipe_given_upstream_by_from_verifies_it_there_before_it_reads_the_manifest() {
    let root = Root::new("from");
    let hub = hub(&root, &upstream());

    // A second copy of upstream, not under `.headwater/packages/`, whose manifest
    // no YAML reader can parse. The vendored copy is unedited, so a publish that
    // ignored `--from` would publish, and one that read the manifest before the
    // digest would name a parse error rather than the file that moved.
    // It sits inside the hub, because a package's `contents.bundles` resolves
    // inside the repository that publishes it.
    let elsewhere = hub.join("upstream-copy");
    copy(&upstream(), &elsewhere);
    let manifest = elsewhere.join("package.yml");
    let mut bytes = std::fs::read(&manifest).expect("the manifest reads");
    bytes.extend_from_slice(b"\n: [unclosed\n");
    std::fs::write(&manifest, bytes).expect("the manifest is edited");

    let out = root.path().join("out");
    let (code, stdout, stderr) =
        publish(&hub, &out, &["--from", elsewhere.to_str().expect("UTF-8")]);
    assert_eq!(code, Some(1), "{stdout}{stderr}");
    assert!(
        stderr.contains("package.yml was published as"),
        "the refusal names the moved manifest, which it never parsed: {stderr}"
    );
    assert!(!out.exists(), "a refused publish wrote at --out");

    // The same `--from` over an unedited copy publishes.
    copy(&upstream(), &elsewhere);
    let (code, stdout, stderr) =
        publish(&hub, &out, &["--from", elsewhere.to_str().expect("UTF-8")]);
    assert_eq!(code, Some(0), "{stderr}");
    assert!(stdout.contains("published acme/taxonomy 1.0.0"), "{stdout}");
}

#[test]
fn a_hub_recipe_without_a_digest_is_refused() {
    let root = Root::new("no-digest");
    let hub = hub(&root, &upstream());
    let path = hub.join("hub/acme/assembly.yml");
    let text = std::fs::read_to_string(&path).expect("the recipe reads");
    let without: String = text
        .lines()
        .filter(|line| !line.trim_start().starts_with("digest:"))
        .map(|line| format!("{line}\n"))
        .collect();
    write(&path, &without);

    let out = root.path().join("out");
    let (code, _stdout, stderr) = publish(&hub, &out, &[]);
    assert_eq!(code, Some(1), "{stderr}");
    assert!(
        stderr.contains("the digest is what ties the recipe to those bytes"),
        "{stderr}"
    );
    assert!(!out.exists(), "a refused publish wrote at --out");
}

#[test]
fn a_hub_recipe_is_held_to_the_bundles_of_the_release_it_pins() {
    let root = Root::new("bundles");
    let hub = hub(&root, &upstream());
    let path = hub.join("hub/acme/assembly.yml");
    let text = std::fs::read_to_string(&path).expect("the recipe reads");
    let named = text.replacen("decision-record]", "decision-record, no-such-bundle]", 1);
    assert_ne!(named, text, "the recipe lists `decision-record` last");
    write(&path, &named);

    let out = root.path().join("out");
    let (code, _stdout, stderr) = publish(&hub, &out, &[]);
    assert_eq!(code, Some(1), "{stderr}");
    assert!(
        stderr.contains("`from.bundles` names `no-such-bundle`, which is not one bundle directory")
            || stderr.contains("`from.bundles` names `no-such-bundle`, but"),
        "{stderr}"
    );
    assert!(!out.exists(), "a refused publish wrote at --out");
}

#[test]
fn a_recipe_inside_its_package_that_pins_a_digest_is_refused() {
    let root = Root::new("inside-digest");
    let source = root.path().join("source");
    copy(&upstream(), &source);
    let path = source.join("assemblies/starter/assembly.yml");
    let text = std::fs::read_to_string(&path).expect("the starter recipe reads");
    let pinned = text.replacen(
        "  bundles:",
        &format!("  digest: {}\n  bundles:", digest_of(&upstream())),
        1,
    );
    assert_ne!(pinned, text, "the starter recipe has a `bundles:` line");
    write(&path, &pinned);

    let out = root.path().join("out");
    let (code, _stdout, stderr) = run(
        root.path(),
        root.path(),
        &[
            "taxonomy",
            "publish",
            "--assembly",
            "starter",
            "--from",
            source.to_str().expect("UTF-8"),
            "--out",
            out.to_str().expect("UTF-8"),
        ],
    );
    assert_eq!(code, Some(1), "{stderr}");
    assert!(
        stderr.contains("cannot pin the release's digest"),
        "{stderr}"
    );
    assert!(!out.exists(), "a refused publish wrote at --out");
}

/// Every file of the hub outside the vendored packages, with its bytes.
fn hub_files(hub: &Path) -> Vec<(String, Vec<u8>)> {
    fn walk(base: &Path, at: &Path, out: &mut Vec<(String, Vec<u8>)>) {
        for entry in std::fs::read_dir(at).expect("the directory reads") {
            let path = entry.expect("the entry reads").path();
            let relative = path
                .strip_prefix(base)
                .expect("inside the hub")
                .to_string_lossy()
                .replace('\\', "/");
            if relative.starts_with(".headwater/packages") {
                continue;
            }
            match path.is_dir() {
                true => walk(base, &path, out),
                false => out.push((relative, std::fs::read(&path).expect("the file reads"))),
            }
        }
    }
    let mut out = Vec::new();
    walk(hub, hub, &mut out);
    out.sort();
    out
}

#[test]
fn an_upstream_upgrade_changes_the_recipe_pin_and_version_and_no_other_hub_file() {
    let root = Root::new("upgrade");
    let hub = hub(&root, &upstream());
    let (code, _stdout, stderr) = publish(&hub, &root.path().join("acme-1.0.0"), &[]);
    assert_eq!(code, Some(0), "{stderr}");

    // The next upstream release: the same package at a new version, published
    // by its maintainer from source, as the hub would fetch it.
    let old_version = version_of(&upstream());
    let (major_minor, patch) = old_version
        .rsplit_once('.')
        .expect("the version is three numbers");
    let patch: u64 = patch.parse().expect("the patch is a number");
    let new_version = format!("{major_minor}.{}", patch + 1);
    let source = root.path().join("upstream-source");
    copy(&upstream(), &source);
    std::fs::remove_file(source.join("release.yml")).expect("the record goes");
    for file in ["package.yml", "taxonomy.yml"] {
        let path = source.join(file);
        let text = std::fs::read_to_string(&path).expect("the file reads");
        let bumped = text.replacen(
            &format!("\nversion: {old_version}\n"),
            &format!("\nversion: {new_version}\n"),
            1,
        );
        assert_ne!(bumped, text, "{file} declares `version: {old_version}`");
        write(&path, &bumped);
    }
    let next = root.path().join("upstream-next");
    let (code, _stdout, stderr) = run(
        root.path(),
        root.path(),
        &[
            "taxonomy",
            "publish",
            "--from",
            source.to_str().expect("UTF-8"),
            "--out",
            next.to_str().expect("UTF-8"),
        ],
    );
    assert_eq!(
        code,
        Some(0),
        "the next upstream release publishes: {stderr}"
    );
    let new_digest = digest_of(&next);
    let old_digest = digest_of(&upstream());
    assert_ne!(new_digest, old_digest);

    let before = hub_files(&hub);
    let (code, _stdout, stderr) = run(
        &hub,
        &hub,
        &[
            "taxonomy",
            "vendor",
            next.to_str().expect("UTF-8"),
            "--expect",
            &new_digest,
        ],
    );
    assert_eq!(code, Some(0), "the hub vendors the next release: {stderr}");

    // The recipe that still pins the old release is refused over the new one.
    let (code, _stdout, stderr) = publish(&hub, &root.path().join("stale"), &[]);
    assert_eq!(code, Some(1), "a stale pin publishes: {stderr}");
    assert!(
        stderr.contains(&old_digest) && stderr.contains(&new_digest),
        "{stderr}"
    );

    // The upgrade is three lines of the recipe.
    let path = hub.join("hub/acme/assembly.yml");
    let text = std::fs::read_to_string(&path).expect("the recipe reads");
    let upgraded = text
        .replacen("version: 1.0.0", "version: 1.1.0", 1)
        .replacen(
            &format!("headwater/standard@{old_version}"),
            &format!("headwater/standard@{new_version}"),
            1,
        )
        .replacen(&old_digest, &new_digest, 1);
    write(&path, &upgraded);
    let changed: Vec<(&str, &str)> = text
        .lines()
        .zip(upgraded.lines())
        .filter(|(old, new)| old != new)
        .collect();
    assert_eq!(text.lines().count(), upgraded.lines().count());
    assert_eq!(
        changed
            .iter()
            .map(|(old, _)| old.split(':').next().unwrap_or("").trim())
            .collect::<Vec<_>>(),
        ["version", "package", "digest"],
        "{changed:?}"
    );

    let after = hub_files(&hub);
    let moved: Vec<&str> = before
        .iter()
        .zip(&after)
        .filter(|(old, new)| old != new)
        .map(|(old, _)| old.0.as_str())
        .collect();
    assert_eq!(
        before.iter().map(|(name, _)| name).collect::<Vec<_>>(),
        after.iter().map(|(name, _)| name).collect::<Vec<_>>(),
        "the upgrade added or removed a hub file"
    );
    assert_eq!(moved, ["hub/acme/assembly.yml"]);

    let out = root.path().join("acme-1.1.0");
    let (code, stdout, stderr) = publish(&hub, &out, &[]);
    assert_eq!(code, Some(0), "{stderr}");
    assert!(stdout.contains("published acme/taxonomy 1.1.0"), "{stdout}");
    let manifest = std::fs::read_to_string(out.join("package.yml")).expect("the manifest reads");
    assert!(
        manifest.contains(&format!("package_digest: \"{new_digest}\"")),
        "{manifest}"
    );
}

/// A bundle that holds an `override`, as WS5 (#2342) refuses it in a publish.
const BUNDLE_REWRITE: &str =
    "\noverride:\n  purposes.rationale.intent: explain why a choice was made\n";

/// The lead of WS5's refusal of such a bundle.
const BUNDLE_RULE: &str = "holds no `override` and no `remove`";

#[test]
fn the_digest_pin_is_refused_before_a_bundle_that_overrides_is_read_and_the_bundle_rule_fires_once_the_pin_holds(
) {
    let root = Root::new("order");
    let hub = hub(&root, &upstream());
    let digest = digest_of(&upstream());
    let bundle = vendored(&hub).join("bundles/decision-record/bundle.yml");
    let mut text = std::fs::read_to_string(&bundle).expect("the vendored bundle reads");
    text.push_str(BUNDLE_REWRITE);
    write(&bundle, &text);

    // The recipe still pins the release as it was published. The digest pin
    // runs before upstream is read, so the edited bundle is refused as an
    // edit, and WS5's bundle rule never sees it.
    let edited = root.path().join("acme-edited");
    let (code, stdout, stderr) = publish(&hub, &edited, &[]);
    assert_eq!(
        code,
        Some(1),
        "an edited upstream publishes: {stdout}{stderr}"
    );
    assert!(
        stderr.contains("bundle.yml was published as"),
        "the digest pin names the edited bundle: {stderr}"
    );
    assert!(
        !stderr.contains(BUNDLE_RULE),
        "the bundle was read before the digest held: {stderr}"
    );
    assert!(!edited.exists(), "a refused publish wrote at --out");

    // A release that holds the same bundle, as an engine before #2342 could
    // publish it: the record now describes these bytes, and the recipe pins
    // that record. The digest holds, so the bundle rule is what refuses.
    let mut record =
        headwater_resolve::release::at(&vendored(&hub)).expect("the vendored record reads");
    record.members =
        headwater_resolve::release::members(&vendored(&hub)).expect("the members read");
    record.digest = headwater_resolve::release::digest_of(&record.members);
    assert_ne!(record.digest, digest);
    write(
        &vendored(&hub).join("release.yml"),
        &headwater_resolve::release::render(&record),
    );
    write(
        &hub.join("hub/acme/assembly.yml"),
        &recipe("1.0.0", &version_of(&upstream()), &record.digest),
    );
    let rewritten = root.path().join("acme-rewritten");
    let (code, stdout, stderr) = publish(&hub, &rewritten, &[]);
    assert_eq!(
        code,
        Some(1),
        "a pinned release whose bundle overrides publishes: {stdout}{stderr}"
    );
    assert!(
        stderr.contains(BUNDLE_RULE),
        "the bundle rule refuses once the pin holds: {stderr}"
    );
    assert!(
        !stderr.contains("was published as"),
        "the pin refused a release that matches it: {stderr}"
    );
    assert!(!rewritten.exists(), "a refused publish wrote at --out");
}

/// Rewrite the hub's recipe to select `bundles` and carry no hub layer.
///
/// The layer goes because its relation reads kinds of `design-spec` and
/// `decision-record`, and a selection without them would be refused for the
/// layer's names rather than for the selection.
fn selects(hub: &Path, bundles: &str) {
    let at = hub.join("hub/acme/assembly.yml");
    let text = std::fs::read_to_string(&at).expect("the recipe reads");
    let rewritten: Vec<String> = text
        .lines()
        .filter(|line| !line.starts_with("overlay:"))
        .map(|line| match line.trim_start().starts_with("bundles:") {
            true => format!("  bundles: [{bundles}]"),
            false => line.to_string(),
        })
        .collect();
    write(&at, &(rewritten.join("\n") + "\n"));
}

/// A hub recipe outside its package is told which bundle completes its
/// selection, for both refusals an incomplete selection meets (#2381).
///
/// Before #2381 `for_publish` returned nothing for a recipe directory, so the
/// hub, which is the adopter that reported the purpose refusal, read neither
/// hint. The edited-upstream half holds the order: an upstream that fails the
/// digest is never read for advice, so only the digest refusal prints.
#[test]
fn a_hub_recipe_with_an_incomplete_selection_is_told_which_bundle_to_add() {
    let root = Root::new("incomplete-selection");
    let hub = hub(&root, &upstream());

    // No name dangles, and `purposes.obligation` is unserved.
    selects(&hub, "evidence-and-obligation, requirement-verification");
    let (code, stdout, stderr) = publish(&hub, &root.path().join("unserved"), &[]);
    assert_eq!(code, Some(1), "{stdout}{stderr}");
    assert!(
        stderr.contains("`purposes.obligation`: purpose completeness"),
        "the refusal is the purpose one: {stderr}"
    );
    assert!(
        stderr.contains("`decision-record` serves 1 of the 1: `obligation`"),
        "the hub is told which bundle serves it: {stderr}"
    );
    assert!(
        stderr.contains("`from.bundles:` in hub/acme/assembly.yml"),
        "in the recipe the hub edits: {stderr}"
    );
    assert!(
        stderr.contains(
            "bundles: [evidence-and-obligation, requirement-verification, decision-record]"
        ),
        "with the line to write: {stderr}"
    );

    // `requirement-verification` reads names only `evidence-and-obligation`
    // declares.
    selects(&hub, "requirement-verification");
    let (code, stdout, stderr) = publish(&hub, &root.path().join("dangling"), &[]);
    assert_eq!(code, Some(1), "{stdout}{stderr}");
    assert!(stderr.contains("referential integrity"), "{stderr}");
    assert!(
        stderr.contains("`evidence-and-obligation` declares"),
        "the hub is told which bundle declares the names: {stderr}"
    );
    assert!(
        stderr.contains("`from.bundles:` in hub/acme/assembly.yml"),
        "in the recipe the hub edits: {stderr}"
    );

    // One edited byte upstream: the digest refusal alone.
    selects(&hub, "evidence-and-obligation, requirement-verification");
    let edited = vendored(&hub).join("taxonomy.yml");
    let mut bytes = std::fs::read(&edited).expect("the vendored taxonomy reads");
    let at = bytes
        .iter()
        .position(|byte| *byte == b'a')
        .expect("the taxonomy holds an `a`");
    bytes[at] = b'b';
    std::fs::write(&edited, &bytes).expect("the vendored taxonomy is edited");
    let (code, stdout, stderr) = publish(&hub, &root.path().join("edited"), &[]);
    assert_eq!(code, Some(1), "{stdout}{stderr}");
    assert!(
        stderr.contains("taxonomy.yml was published as"),
        "the digest refusal: {stderr}"
    );
    assert!(
        !stderr.contains("this bundle selection is incomplete"),
        "an upstream that fails its digest is never read for advice: {stderr}"
    );
}
