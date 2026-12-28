// SPDX-License-Identifier: Apache-2.0
//! Assembly recipes are source declarations, not generated artifacts.

use headwater_resolve::{assembly, flatten, package};
use std::path::{Path, PathBuf};

struct Scratch(PathBuf);

impl Scratch {
    fn new(case: &str) -> Self {
        let at =
            std::env::temp_dir().join(format!("headwater-assembly-{}-{case}", std::process::id()));
        let _ = std::fs::remove_dir_all(&at);
        std::fs::create_dir_all(&at).expect("the scratch tree is made");
        Self(at)
    }

    fn write(&self, relative: &str, text: &str) {
        let at = self.0.join(relative);
        std::fs::create_dir_all(at.parent().expect("the file has a parent"))
            .expect("the parent is made");
        std::fs::write(at, text).expect("the file is written");
    }

    fn package(&self) -> PathBuf {
        self.0.join(".headwater/packages/acme-fixture")
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

const PACKAGE: &str = "\
package: acme/fixture
version: 1.0.0
contents:
  taxonomy: taxonomy.yml
  bundles: bundles
  assemblies: assemblies
  doctrine: doctrine
  templates: templates
";

const TAXONOMY: &str = "\
taxonomy: acme/fixture
version: 1.0.0
purposes:
  behavior: {intent: state what the system does}
kinds:
  governed_document: {abstract: true}
  specification: {is_a: governed_document, purpose: behavior}
core:
  requires:
    - purpose: behavior
";

const ALPHA: &str = "\
bundle: alpha
extends: acme/fixture@1.0.0
requires: []
add:
  kinds.alpha: {is_a: governed_document, purpose: behavior}
";

const BETA: &str = "\
bundle: beta
extends: acme/fixture@1.0.0
requires: []
add:
  kinds.beta: {is_a: governed_document, purpose: behavior}
";

const GLUE: &str = "\
add:
  relations.connects:
    family: derivation
    from: [alpha]
    to: [beta]
    inverse: connected_by
    reciprocal: required
    created_by: scaffold
";

const ASSEMBLY: &str = "\
assembly: starter
package: acme/starter
version: 2.0.0
from:
  package: acme/fixture@1.0.0
  bundles: [alpha, beta]
overlay: overlay.yml
";

fn publisher(scratch: &Scratch) {
    scratch.write(".headwater/packages/acme-fixture/package.yml", PACKAGE);
    scratch.write(".headwater/packages/acme-fixture/taxonomy.yml", TAXONOMY);
    scratch.write(
        ".headwater/packages/acme-fixture/bundles/alpha/bundle.yml",
        ALPHA,
    );
    scratch.write(
        ".headwater/packages/acme-fixture/bundles/beta/bundle.yml",
        BETA,
    );
    scratch.write(
        ".headwater/packages/acme-fixture/assemblies/starter/assembly.yml",
        ASSEMBLY,
    );
    scratch.write(
        ".headwater/packages/acme-fixture/assemblies/starter/overlay.yml",
        GLUE,
    );
    scratch.write(
        ".headwater/packages/acme-fixture/doctrine/guide.md",
        "# Fixture doctrine\n",
    );
    scratch.write(
        ".headwater/packages/acme-fixture/templates/decision.md",
        "# Decision\n",
    );
}

#[test]
fn a_flattened_assembly_has_its_own_identity_and_the_same_declarations() {
    let scratch = Scratch::new("flatten");
    publisher(&scratch);
    let directory = scratch.package();
    let manifest = package::manifest_at(&directory).expect("the manifest reads");
    let recipe =
        assembly::read(&scratch.0, &directory, &manifest, "starter").expect("the recipe reads");

    let flattened =
        flatten::materialize(&scratch.0, &directory, &manifest, &recipe).expect("it materializes");
    let resolution = assembly::resolve(&scratch.0, &directory, &manifest, &recipe)
        .expect("the recipe resolves again");

    assert!(flatten::equivalent(&resolution, &flattened, &recipe));
    assert!(flattened
        .taxonomy
        .starts_with("taxonomy: acme/starter\nversion: 2.0.0\n"));
    let contents = flattened
        .manifest
        .get("contents")
        .and_then(|value| value.value.as_map())
        .expect("the generated manifest has contents");
    assert!(contents.get("bundles").is_none());
    assert!(contents.get("assemblies").is_none());
    assert_eq!(
        contents
            .get("doctrine")
            .and_then(|value| value.value.as_scalar())
            .map(|value| value.text.as_str()),
        Some("doctrine/starter")
    );
    assert_eq!(
        flattened
            .assets
            .iter()
            .map(|asset| asset.path.as_str())
            .collect::<Vec<_>>(),
        ["doctrine/starter/guide.md", "templates/starter/decision.md"]
    );
    let distribution = flattened
        .manifest
        .get("distribution")
        .and_then(|value| value.value.as_map())
        .expect("the generated manifest states provenance");
    assert_eq!(
        distribution
            .get("form")
            .and_then(|value| value.value.as_scalar())
            .map(|value| value.text.as_str()),
        Some("flattened")
    );
    let derived = distribution
        .get("derived_from")
        .and_then(|value| value.value.as_map())
        .expect("the provenance names its inputs");
    for key in [
        "taxonomy_digest",
        "selection_digest",
        "recipe_digest",
        "overlay_digest",
        "bundles",
    ] {
        assert!(derived.get(key).is_some(), "the provenance has `{key}`");
    }
}

/// A `contents` key that names the source manifest is answered by the generated
/// one, so no asset may travel to `package.yml` and replace it (#2732).
///
/// The last arm is a neighbor: a file with the same name in a subdirectory is
/// not the manifest, and it travels as every other member does.
#[test]
fn a_contents_key_that_names_the_manifest_carries_no_asset_over_the_generated_one() {
    for (case, named, declared, travels) in [
        ("bare", "package.yml", "package.yml", false),
        ("dotted", "./package.yml", "package.yml", false),
        ("nested", "rules/package.yml", "rules/package.yml", true),
    ] {
        let scratch = Scratch::new(&format!("manifest-member-{case}"));
        publisher(&scratch);
        scratch.write(
            ".headwater/packages/acme-fixture/package.yml",
            &format!("{PACKAGE}  conformance: {named}\nconformance:\n  format: 1\n"),
        );
        scratch.write(
            ".headwater/packages/acme-fixture/rules/package.yml",
            "conformance:\n  format: 1\n",
        );
        let directory = scratch.package();
        let manifest = package::manifest_at(&directory).expect("the manifest reads");
        let recipe =
            assembly::read(&scratch.0, &directory, &manifest, "starter").expect("the recipe reads");
        let flattened = flatten::materialize(&scratch.0, &directory, &manifest, &recipe)
            .expect("it materializes");

        assert!(flattened.manifest.get("conformance").is_some(), "{case}");
        assert_eq!(
            flattened
                .manifest
                .get("contents")
                .and_then(|value| value.value.as_map())
                .and_then(|contents| contents.get("conformance"))
                .and_then(|value| value.value.as_scalar())
                .map(|value| value.text.as_str()),
            Some(declared),
            "{case}"
        );
        let carried: Vec<&str> = flattened
            .assets
            .iter()
            .map(|asset| asset.path.as_str())
            .filter(|path| path.ends_with("package.yml"))
            .collect();
        assert_eq!(
            carried,
            if travels { vec![declared] } else { vec![] },
            "{case}"
        );
    }
}

/// What the flattened manifest declares for `key`, and the path of each asset,
/// for a source whose manifest ends with the line `key: named`.
fn flattened_member(scratch: &Scratch, key: &str, named: &str) -> (String, Vec<String>) {
    scratch.write(
        ".headwater/packages/acme-fixture/package.yml",
        &format!("{PACKAGE}  {key}: {named}\nconformance:\n  format: 1\n"),
    );
    let directory = scratch.package();
    let manifest = package::manifest_at(&directory).expect("the manifest reads");
    let recipe =
        assembly::read(&scratch.0, &directory, &manifest, "starter").expect("the recipe reads");
    let flattened =
        flatten::materialize(&scratch.0, &directory, &manifest, &recipe).expect("it materializes");
    let declared = flattened
        .manifest
        .get("contents")
        .and_then(|value| value.value.as_map())
        .and_then(|contents| contents.get(key))
        .and_then(|value| value.value.as_scalar())
        .map(|value| value.text.clone())
        .expect("the generated manifest declares the key");
    let assets = flattened.assets.into_iter().map(|asset| asset.path);
    (declared, assets.collect())
}

/// The arm for the manifest reads the path and not the key, so a key that no
/// table in this engine names takes it too.
#[test]
fn a_key_no_table_names_that_names_the_manifest_carries_no_asset_either() {
    let scratch = Scratch::new("manifest-member-glossary");
    publisher(&scratch);
    let (declared, assets) = flattened_member(&scratch, "glossary", "./package.yml");
    assert_eq!(declared, "package.yml");
    assert!(
        !assets.iter().any(|path| path.ends_with("package.yml")),
        "{assets:?}"
    );
}

/// The arm reads the path as written and not the file it reaches, so a link to
/// the manifest under another name still travels as a copy under that name.
#[cfg(unix)]
#[test]
fn a_link_to_the_manifest_under_another_name_travels_under_that_name() {
    let scratch = Scratch::new("manifest-member-link");
    publisher(&scratch);
    std::os::unix::fs::symlink("package.yml", scratch.package().join("rules.yml"))
        .expect("the link is made");
    let (declared, assets) = flattened_member(&scratch, "conformance", "rules.yml");
    assert_eq!(declared, "rules.yml");
    assert!(assets.iter().any(|path| path == "rules.yml"), "{assets:?}");
}

/// The manifest is a file, so a key whose reader lists a directory is refused
/// for its kind, and the arm for the manifest does not run ahead of that check.
#[test]
fn a_directory_valued_key_that_names_the_manifest_is_refused_for_its_kind() {
    let scratch = Scratch::new("manifest-as-doctrine");
    publisher(&scratch);
    scratch.write(
        ".headwater/packages/acme-fixture/package.yml",
        &PACKAGE.replace("doctrine: doctrine", "doctrine: package.yml"),
    );
    let directory = scratch.package();
    let manifest = package::manifest_at(&directory).expect("the manifest reads");
    let recipe =
        assembly::read(&scratch.0, &directory, &manifest, "starter").expect("the recipe reads");
    let refused = flatten::materialize(&scratch.0, &directory, &manifest, &recipe)
        .expect_err("a file is not a directory of doctrine");
    let message = format!("{refused:?}");
    assert!(
        message.contains("`contents.doctrine` path `package.yml` is a file"),
        "{message}"
    );
}

/// A one-file source publishes an assembly in the form with a `release.yml`.
///
/// The generated manifest copies each top-level key of its source, and neither
/// the taxonomy of the source nor its release record is a block of the
/// artifact. The source here is the published one, so it has both.
#[test]
fn an_assembly_of_a_one_file_source_carries_neither_block_of_it() {
    let scratch = Scratch::new("one-file-source");
    publisher(&scratch);
    let block: String = TAXONOMY.lines().map(|line| format!("  {line}\n")).collect();
    let floor = headwater_resolve::release::ENGINE;
    let manifest = PACKAGE.replace("taxonomy: taxonomy.yml", "taxonomy: package.yml");
    scratch.write(
        ".headwater/packages/acme-fixture/package.yml",
        &format!("{manifest}requires_engine: \">={floor}\"\nx-note: kept\ntaxonomy:\n{block}"),
    );
    std::fs::remove_file(scratch.package().join("taxonomy.yml")).expect("it is removed");
    let shelves = ["specification", "alpha", "beta"].map(|kind| {
        format!("  shelves.{kind}: {{path: docs/{kind}/**, homogeneous: true, kind: {kind}}}\n")
    });
    scratch.write(
        ".headwater/packages/acme-fixture/assemblies/starter/overlay.yml",
        &format!("add:\n{}", shelves.concat()),
    );
    let path = scratch.package().join("package.yml");
    let source = std::fs::read_to_string(&path).expect("the source reads");
    let mut rest = headwater_resolve::release::members(&scratch.package()).expect("they read");
    rest.retain(|member| member.path != "package.yml");
    let (sealed, _) = headwater_resolve::one_file::sealed(&source, &rest).expect("it seals");

    for (label, text) in [("maintained", &source), ("published", &sealed)] {
        std::fs::write(&path, text).expect("the manifest is written");
        let out = scratch.0.join(format!("starter-{label}"));
        let gate = |_: &headwater_yaml::Mapping| Ok(());
        let published =
            package::publish_assembly_from(&scratch.0, &scratch.package(), "starter", &out, &gate);
        if let Err(errors) = published {
            panic!("{label}: {}", headwater_resolve::render_errors(&errors));
        }
        for file in ["package.yml", "taxonomy.yml", "release.yml"] {
            assert!(out.join(file).is_file(), "{label}: {file}");
        }
        let manifest = package::manifest_at(&out).expect("the manifest reads");
        let keys: Vec<&str> = manifest
            .iter()
            .map(|entry| entry.key.value.as_str())
            .collect();
        assert!(keys.contains(&"x-note"), "{label}: {keys:?}");
        for block in ["taxonomy", "release"] {
            assert!(!keys.contains(&block), "{label}: {keys:?}");
        }
        let record = headwater_resolve::release::at(&out).expect("the record reads");
        headwater_resolve::release::verify(&out, &record.digest).expect("it verifies");
    }

    // The form of the source does not select the form of the artifact, and the
    // recipe does. Neither block of the source is the block of the artifact.
    let taxonomy = std::fs::read_to_string(scratch.0.join("starter-published/taxonomy.yml"))
        .expect("the taxonomy reads");
    let recipe = "assemblies/starter/assembly.yml";
    let recipe = scratch.package().join(recipe);
    std::fs::write(&recipe, format!("{ASSEMBLY}one_file: true\n")).expect("the recipe changes");
    for (label, text) in [("maintained", &source), ("published", &sealed)] {
        std::fs::write(&path, text).expect("the manifest is written");
        let out = scratch.0.join(format!("one-{label}"));
        publish_starter(&scratch, &out).unwrap_or_else(|why| panic!("{label}: {why}"));
        assert_eq!(
            files(&out),
            [
                "doctrine/starter/guide.md",
                "package.yml",
                "templates/starter/decision.md"
            ]
        );
        let manifest = package::manifest_at(&out).expect("the manifest reads");
        assert_eq!(value_at(&manifest, "taxonomy"), whole(&taxonomy), "{label}");
        assert_eq!(value_at(&manifest, "x-note"), "kept", "{label}");
        let record = headwater_resolve::release::at(&out).expect("the record reads");
        assert_eq!(record.package, "acme/starter", "{label}");
        headwater_resolve::release::verify(&out, &record.digest).expect("it verifies");
    }
}

/// Publish the recipe `starter`, with the text of a refusal.
fn publish_starter(scratch: &Scratch, out: &Path) -> Result<(), String> {
    let gate = |_: &headwater_yaml::Mapping| Ok(());
    package::publish_assembly_from(&scratch.0, &scratch.package(), "starter", out, &gate)
        .map(|_| ())
        .map_err(|errors| headwater_resolve::render_errors(&errors))
}

/// Every file under `at`, by its path from there, in order.
fn files(at: &Path) -> Vec<String> {
    let members = headwater_resolve::release::members(at).expect("the files read");
    let mut paths: Vec<String> = members.into_iter().map(|member| member.path).collect();
    // The walk leaves the record file out.
    if at.join("release.yml").exists() {
        paths.push("release.yml".to_string());
    }
    paths.sort();
    paths
}

/// The value of one top-level key, in one spelling.
fn value_at(map: &headwater_yaml::Mapping, key: &str) -> String {
    let node = map.get(key).unwrap_or_else(|| panic!("no `{key}`"));
    headwater_resolve::render::value(&node.value)
}

/// The value of a whole file, in the same spelling.
fn whole(text: &str) -> String {
    headwater_resolve::render::value(&headwater_yaml::load(text).expect("it loads").value)
}

/// A publisher whose source has a shelf for each kind, no doctrine and no
/// templates, and a recipe that states `one_file: true`.
///
/// `contents` and `rest` are added to its manifest: lines of the `contents`
/// block, and top-level keys.
fn one_file_publisher(scratch: &Scratch, contents: &str, rest: &str) {
    publisher(scratch);
    let shelves = ["specification", "alpha", "beta"].map(|kind| {
        format!("  shelves.{kind}: {{path: docs/{kind}/**, homogeneous: true, kind: {kind}}}\n")
    });
    scratch.write(
        ".headwater/packages/acme-fixture/assemblies/starter/overlay.yml",
        &format!("add:\n{}", shelves.concat()),
    );
    scratch.write(
        ".headwater/packages/acme-fixture/assemblies/starter/assembly.yml",
        &format!("{ASSEMBLY}one_file: true\n"),
    );
    let manifest = PACKAGE.replace("  doctrine: doctrine\n  templates: templates\n", contents);
    scratch.write(
        ".headwater/packages/acme-fixture/package.yml",
        &format!("{manifest}{rest}"),
    );
}

/// A source with no doctrine and no templates publishes one file, and the
/// rules come from the file that `contents.conformance` names. The source here
/// also has a block under each of the three keys that no verb reads.
#[test]
fn a_recipe_with_one_file_publishes_the_manifest_alone_with_the_rules_the_source_names() {
    const RULES: &str = "conformance:\n  format: 1\n  # a comment\n  rules: [the-file]\n";
    let scratch = Scratch::new("one-manifest");
    let stale = "conformance:\n  rules: [the-block]\ntaxonomy:\n  a: b\nrelease:\n  a: b\n";
    one_file_publisher(&scratch, "  conformance: rules.yml\n", stale);
    scratch.write(
        ".headwater/packages/acme-fixture/rules.yml",
        &format!("{RULES}note: no verb reads this\n"),
    );
    let out = scratch.0.join("one");
    publish_starter(&scratch, &out).unwrap_or_else(|why| panic!("{why}"));
    assert_eq!(files(&out), ["package.yml"]);
    let manifest = package::manifest_at(&out).expect("the manifest reads");
    let mut keys: Vec<&str> = manifest.iter().map(|at| at.key.value.as_str()).collect();
    keys.sort_unstable();
    assert_eq!(
        keys,
        [
            "conformance",
            "contents",
            "distribution",
            "package",
            "release",
            "requires_engine",
            "taxonomy",
            "version"
        ]
    );
    let contents = value_at(&manifest, "contents");
    for key in ["taxonomy", "conformance"] {
        let line = format!("{key}: package.yml");
        assert!(contents.contains(&line), "{contents}");
    }
    let rules = headwater_yaml::load(RULES).expect("the rules load");
    let rules = rules.value.as_map().expect("a mapping");
    assert_eq!(
        value_at(&manifest, "conformance"),
        value_at(rules, "conformance")
    );

    // With the line that names the manifest, the block of the source decides.
    let path = scratch.package().join("package.yml");
    let source = std::fs::read_to_string(&path).expect("the source reads");
    std::fs::write(&path, source.replace("rules.yml", "package.yml")).expect("it is written");
    let out = scratch.0.join("two");
    publish_starter(&scratch, &out).unwrap_or_else(|why| panic!("{why}"));
    let manifest = package::manifest_at(&out).expect("the manifest reads");
    assert!(value_at(&manifest, "conformance").contains("the-block"));

    // With no such line, no verb reads the block, and the artifact has none.
    std::fs::write(&path, source.replace("  conformance: rules.yml\n", "")).expect("it is written");
    let out = scratch.0.join("three");
    publish_starter(&scratch, &out).unwrap_or_else(|why| panic!("{why}"));
    let manifest = package::manifest_at(&out).expect("the manifest reads");
    assert!(manifest.get("conformance").is_none());
}

/// What a source can hold that the form cannot, each refused before a write.
#[test]
fn a_source_that_the_one_file_form_cannot_hold_is_refused_and_nothing_is_written() {
    for (label, contents, says) in [
        (
            "record",
            "  extra: release.yml\n",
            "a member at `release.yml`",
        ),
        (
            "dot-record",
            "  extra: ./release.yml\n",
            "a member at `release.yml`",
        ),
        (
            "record-directory",
            "  extra: release.yml\n",
            "a member at `release.yml`",
        ),
        (
            "rules",
            "  conformance: norules.yml\n",
            "names `norules.yml`, and that file has no top-level `conformance:` block",
        ),
    ] {
        let scratch = Scratch::new(&format!("one-refused-{label}"));
        one_file_publisher(&scratch, contents, "");
        // A directory of that name puts a file below it into the artifact.
        let record = match label {
            "record-directory" => "release.yml/note.md",
            _ => "release.yml",
        };
        for file in [record, "norules.yml"] {
            scratch.write(
                &format!(".headwater/packages/acme-fixture/{file}"),
                "note: a file\n",
            );
        }
        let out = scratch.0.join("out");
        let why = publish_starter(&scratch, &out).expect_err(label);
        assert!(why.contains(says), "{label}: {why}");
        assert!(why.contains("assembly.yml"), "{label}: {why}");
        assert!(!out.exists(), "{label}: a refused publish wrote at --out");
    }
}

/// Two members at one path, where one file would replace the other. Each row
/// gives the lines added to `contents`, and what each clash in the message says.
#[test]
fn two_members_that_would_be_written_to_one_path_are_refused_and_both_are_named() {
    const TAXONOMY_CLASH: [&str; 3] = [
        "`taxonomy.yml`",
        "the flattened taxonomy, which `contents.taxonomy` names",
        "the file that `contents.glossary` carries",
    ];
    let rows: [(&str, &str, &[&[&str]]); 8] = [
        ("taxonomy", "  glossary: taxonomy.yml\n", &[&TAXONOMY_CLASH]),
        ("dot", "  glossary: ./taxonomy.yml\n", &[&TAXONOMY_CLASH]),
        // Every clash is in the message, and not the first alone.
        (
            "whole-package",
            "  everything: .\n",
            &[
                &[
                    "`package.yml`",
                    "the generated manifest",
                    "`contents.everything`",
                ],
                &[
                    "`taxonomy.yml`",
                    "`contents.taxonomy`",
                    "`contents.everything`",
                ],
                &[
                    "`release.yml`",
                    "the release record",
                    "`contents.everything`",
                ],
                &[
                    "`doctrine/starter/guide.md`",
                    "`contents.doctrine`",
                    "`contents.everything`",
                ],
            ],
        ),
        (
            "record",
            "  record: release.yml\n",
            &[&[
                "`release.yml`",
                "the release record",
                "the file that `contents.record` carries",
            ]],
        ),
        (
            "doctrine",
            "  other: doctrine/starter/guide.md\n",
            &[&[
                "`doctrine/starter/guide.md`",
                "`contents.doctrine`",
                "`contents.other`",
            ]],
        ),
        (
            "doctrine-dot",
            "  other: ./doctrine/./starter/guide.md\n",
            &[&[
                "`doctrine/starter/guide.md`",
                "`contents.doctrine`",
                "`contents.other`",
            ]],
        ),
        // The two files differ in their bytes and not in their length.
        (
            "same-length",
            "  other: doctrine/starter/guide.md\n",
            &[&[
                "`doctrine/starter/guide.md`",
                "`contents.doctrine`",
                "`contents.other`",
            ]],
        ),
        // Two keys that agree do not hide a third that does not.
        (
            "third",
            "  one: doctrine/starter/guide.md\n  two: doctrine/starter/guide.md\n",
            &[
                &["`contents.doctrine`", "`contents.one`"],
                &["`contents.doctrine`", "`contents.two`"],
            ],
        ),
    ];
    for (label, contents, clashes) in rows {
        let scratch = Scratch::new(&format!("one-path-{label}"));
        one_path_publisher(&scratch, contents);
        if label == "same-length" {
            scratch.write(
                ".headwater/packages/acme-fixture/doctrine/starter/guide.md",
                "# Fixture doctrinX\n",
            );
        }
        let out = scratch.0.join("out");
        let why = publish_starter(&scratch, &out).expect_err(label);
        assert_eq!(
            why.matches("would be written to").count(),
            clashes.len(),
            "{label}: {why}"
        );
        for clash in clashes {
            assert!(
                why.lines()
                    .any(|line| clash.iter().all(|says| line.contains(says))),
                "{label}: no line says {clash:?}: {why}"
            );
        }
        assert!(why.contains("assembly.yml"), "{label}: {why}");
        assert!(!out.exists(), "{label}: a refused publish wrote at --out");
        assert!(!scratch.0.join("out~staging").exists(), "{label}");
    }
}

/// A publisher in the form with a file for each part, with `contents` added to
/// its manifest, and the files that the rows name.
fn one_path_publisher(scratch: &Scratch, contents: &str) {
    let moved = "  doctrine: doctrine\n  templates: templates\n";
    one_file_publisher(scratch, &format!("{moved}{contents}"), "");
    scratch.write(
        ".headwater/packages/acme-fixture/assemblies/starter/assembly.yml",
        ASSEMBLY,
    );
    for (file, text) in [
        ("doctrine/starter/guide.md", "# Another guide\n"),
        ("guide/intro.md", "# Introduction\n"),
        ("release.yml", "note: a file\n"),
    ] {
        scratch.write(&format!(".headwater/packages/acme-fixture/{file}"), text);
    }
}

/// A repeated path alone is no clash: two keys can name one file, and a key
/// that names the manifest means the generated one.
#[test]
fn keys_that_name_one_file_on_purpose_still_publish_it() {
    let scratch = Scratch::new("one-path-shared");
    one_path_publisher(
        &scratch,
        "  one: guide/intro.md\n  two: ./guide/intro.md\n  three: guide\n  x: package.yml\n",
    );
    let out = scratch.0.join("out");
    publish_starter(&scratch, &out).unwrap_or_else(|why| panic!("{why}"));
    assert_eq!(
        files(&out),
        [
            "doctrine/starter/guide.md",
            "doctrine/starter/starter/guide.md",
            "guide/intro.md",
            "package.yml",
            "release.yml",
            "taxonomy.yml",
            "templates/starter/decision.md",
        ]
    );
    let intro = std::fs::read_to_string(out.join("guide/intro.md")).expect("it reads");
    assert_eq!(intro, "# Introduction\n");

    // `one_file: true` generates no `taxonomy.yml`, so a key can name that path.
    let scratch = Scratch::new("one-path-one-file");
    one_file_publisher(&scratch, "  glossary: taxonomy.yml\n", "");
    let out = scratch.0.join("out");
    publish_starter(&scratch, &out).unwrap_or_else(|why| panic!("{why}"));
    assert_eq!(files(&out), ["package.yml", "taxonomy.yml"]);
    let carried = std::fs::read_to_string(out.join("taxonomy.yml")).expect("it reads");
    assert_eq!(carried, TAXONOMY);

    // The manifest is generated in this form too.
    let scratch = Scratch::new("one-path-one-file-manifest");
    one_file_publisher(&scratch, "  everything: .\n", "");
    let why = publish_starter(&scratch, &scratch.0.join("out")).expect_err("a clash");
    assert!(why.contains("the generated manifest"), "{why}");
    assert!(!why.contains("the flattened taxonomy"), "{why}");
}

#[test]
fn equivalence_refuses_a_flattened_taxonomy_with_a_changed_declaration() {
    let scratch = Scratch::new("equivalence");
    publisher(&scratch);
    let directory = scratch.package();
    let manifest = package::manifest_at(&directory).expect("the manifest reads");
    let recipe =
        assembly::read(&scratch.0, &directory, &manifest, "starter").expect("the recipe reads");
    let resolution =
        assembly::resolve(&scratch.0, &directory, &manifest, &recipe).expect("the recipe resolves");
    let mut flattened =
        flatten::materialize(&scratch.0, &directory, &manifest, &recipe).expect("it materializes");
    flattened.taxonomy = flattened
        .taxonomy
        .replace("state what the system does", "changed");

    assert!(!flatten::equivalent(&resolution, &flattened, &recipe));
}

#[test]
fn an_assembly_resolves_the_base_bundles_then_its_glue_relation() {
    let scratch = Scratch::new("resolve");
    publisher(&scratch);
    let directory = scratch.package();
    let manifest = package::manifest_at(&directory).expect("the manifest reads");
    let recipe =
        assembly::read(&scratch.0, &directory, &manifest, "starter").expect("the recipe reads");

    let sources = assembly::sources(&scratch.0, &directory, &manifest, &recipe)
        .expect("the selected sources read");
    assert_eq!(sources.len(), 3);
    assert!(sources[0].name.ends_with("taxonomy.yml"));
    assert!(sources[1].name.ends_with("bundles/alpha/bundle.yml"));
    assert!(sources[2].name.ends_with("bundles/beta/bundle.yml"));

    let resolved = assembly::resolve(&scratch.0, &directory, &manifest, &recipe)
        .expect("the assembly resolves");
    assert_eq!(resolved.sources.len(), 4);
    assert!(resolved.sources[3].ends_with("assemblies/starter/overlay.yml"));
    assert!(resolved.taxonomy.get("relations").is_some());
}

/// The name of every source is root-relative and spelled with `/`, on every
/// platform (HW-OBL-0275, the `separator` class). The bundles sit two
/// directories below the package, so a name built with the host's separator
/// carries `\` on Windows, and a lock written there reads as stale against the
/// one committed from Linux. On Linux this case holds the exact names; the
/// Windows run of `engine-windows.yml` is what holds the separator.
#[test]
fn every_source_name_is_root_relative_and_slash_separated() {
    let scratch = Scratch::new("slash-names");
    publisher(&scratch);
    let directory = scratch.package();
    let manifest = package::manifest_at(&directory).expect("the manifest reads");
    let recipe =
        assembly::read(&scratch.0, &directory, &manifest, "starter").expect("the recipe reads");

    let sources = assembly::sources(&scratch.0, &directory, &manifest, &recipe)
        .expect("the selected sources read");
    let names: Vec<&str> = sources.iter().map(|source| source.name.as_str()).collect();
    assert_eq!(
        names,
        [
            ".headwater/packages/acme-fixture/taxonomy.yml",
            ".headwater/packages/acme-fixture/bundles/alpha/bundle.yml",
            ".headwater/packages/acme-fixture/bundles/beta/bundle.yml",
        ]
    );

    let resolved = assembly::resolve(&scratch.0, &directory, &manifest, &recipe)
        .expect("the assembly resolves");
    for name in &resolved.sources {
        assert!(
            !name.contains('\\'),
            "a resolved source is named with `\\`: {name}"
        );
    }
    assert_eq!(
        resolved.sources[3],
        ".headwater/packages/acme-fixture/assemblies/starter/overlay.yml"
    );
}

/// A refusal names the file it is about with `/` between the parts, on every
/// platform (HW-OBL-0275, the `separator` class). Each arm reaches one name
/// the resolver writes: the package manifest, the recipe as YAML, the recipe as
/// a mapping, and a bundle directory with no `bundle.yml`. The scratch root is
/// absolute, so each name is too, and the case reads the part below the root.
#[test]
fn a_refusal_names_its_file_with_a_slash_between_the_parts() {
    fn refused(case: &str, edit: impl Fn(&Scratch)) -> String {
        let scratch = Scratch::new(case);
        publisher(&scratch);
        edit(&scratch);
        let directory = scratch.package();
        let manifest = package::manifest_at(&directory).expect("the manifest reads");
        let errors = assembly::read(&scratch.0, &directory, &manifest, "starter")
            .err()
            .unwrap_or_else(|| panic!("{case}: the recipe is refused"));
        headwater_resolve::render_errors(&errors)
    }

    let manifest = refused("slash-manifest", |scratch| {
        std::fs::remove_dir_all(scratch.package().join("assemblies/starter"))
            .expect("the assembly is removed");
    });
    assert!(
        manifest.contains(".headwater/packages/acme-fixture/package.yml"),
        "the package manifest is not named with `/`:\n{manifest}"
    );

    let yaml = refused("slash-yaml", |scratch| {
        scratch.write(
            ".headwater/packages/acme-fixture/assemblies/starter/assembly.yml",
            "assembly: [\n",
        );
    });
    assert!(
        yaml.contains(".headwater/packages/acme-fixture/assemblies/starter/assembly.yml"),
        "the recipe that is not YAML is not named with `/`:\n{yaml}"
    );

    let mapping = refused("slash-mapping", |scratch| {
        scratch.write(
            ".headwater/packages/acme-fixture/assemblies/starter/assembly.yml",
            "- a list\n",
        );
    });
    assert!(
        mapping.contains(".headwater/packages/acme-fixture/assemblies/starter/assembly.yml"),
        "the recipe that is not a mapping is not named with `/`:\n{mapping}"
    );

    let scratch = Scratch::new("slash-package");
    publisher(&scratch);
    scratch.write(".headwater/packages/acme-fixture/package.yml", "- a list\n");
    let errors = package::manifest_at(&scratch.package())
        .expect_err("a manifest that is not a mapping is refused");
    let package = headwater_resolve::render_errors(&errors);
    assert!(
        package.contains(".headwater/packages/acme-fixture/package.yml"),
        "the manifest that is not a mapping is not named with `/`:\n{package}"
    );

    let bundle = refused("slash-bundle", |scratch| {
        std::fs::remove_file(scratch.package().join("bundles/alpha/bundle.yml"))
            .expect("the bundle recipe is removed");
    });
    assert!(
        bundle.contains(".headwater/packages/acme-fixture/bundles/alpha has no `bundle.yml`"),
        "the bundle directory is not named with `/`:\n{bundle}"
    );
}

/// A hub layer that `add`s a key the base declares is refused by the merge
/// precondition, as an adopter's overlay is, and `override` is the remedy
/// (HW-DR-0145). Before HW-DR-0145 both forms were refused as a restatement.
#[test]
fn an_assembly_overlay_add_over_a_declared_key_is_refused_and_override_is_the_remedy() {
    let scratch = Scratch::new("restate");
    publisher(&scratch);
    scratch.write(
        ".headwater/packages/acme-fixture/assemblies/starter/overlay.yml",
        "add:\n  purposes.behavior: {intent: a second statement}\n",
    );
    let directory = scratch.package();
    let manifest = package::manifest_at(&directory).expect("the manifest reads");
    let recipe =
        assembly::read(&scratch.0, &directory, &manifest, "starter").expect("the recipe reads");

    let refused = assembly::resolve(&scratch.0, &directory, &manifest, &recipe)
        .expect_err("an add over a declared key is refused");
    let text = headwater_resolve::render_errors(&refused);
    assert!(
        !text.contains("cannot restate"),
        "the refusal is still the narrow assembly rule: {text}"
    );
    assert!(
        text.contains("purposes.behavior"),
        "the refusal does not name the key the add collides with: {text}"
    );

    scratch.write(
        ".headwater/packages/acme-fixture/assemblies/starter/overlay.yml",
        "override:\n  purposes.behavior.intent: a second statement\n",
    );
    let resolved =
        assembly::resolve(&scratch.0, &directory, &manifest, &recipe).unwrap_or_else(|errors| {
            panic!(
                "the override resolves: {}",
                headwater_resolve::render_errors(&errors)
            )
        });
    assert!(
        resolved.render().contains("a second statement"),
        "the hub layer's override is not the result:\n{}",
        resolved.render()
    );
}

/// A relation whose `from` and `to` kinds come from one selected bundle was
/// refused before HW-DR-0145. The hub layer may add any declaration, so it
/// resolves.
#[test]
fn an_assembly_relation_between_kinds_of_one_bundle_resolves() {
    let scratch = Scratch::new("one-owner");
    publisher(&scratch);
    scratch.write(
        ".headwater/packages/acme-fixture/assemblies/starter/overlay.yml",
        GLUE.replace("to: [beta]", "to: [alpha]").as_str(),
    );
    let directory = scratch.package();
    let manifest = package::manifest_at(&directory).expect("the manifest reads");
    let recipe =
        assembly::read(&scratch.0, &directory, &manifest, "starter").expect("the recipe reads");

    let resolved =
        assembly::resolve(&scratch.0, &directory, &manifest, &recipe).unwrap_or_else(|errors| {
            panic!(
                "the one-bundle relation resolves: {}",
                headwater_resolve::render_errors(&errors)
            )
        });
    assert!(resolved.taxonomy.get("relations").is_some());
}

/// The recipe's overlay is the hub layer, so it applies after the bundles and
/// may override and remove what they add (HW-DR-0145). An overlay that
/// `assembly::resolve` did not mark as the hub layer would be tested against
/// each bundle, and both operations would be refused as not confluent.
#[test]
fn an_assembly_overlay_overrides_and_removes_what_a_selected_bundle_adds() {
    let scratch = Scratch::new("hub-over-bundle");
    publisher(&scratch);
    scratch.write(
        ".headwater/packages/acme-fixture/assemblies/starter/overlay.yml",
        "override:\n  kinds.alpha.is_a: specification\nremove:\n  - kinds.beta\n",
    );
    let directory = scratch.package();
    let manifest = package::manifest_at(&directory).expect("the manifest reads");
    let recipe =
        assembly::read(&scratch.0, &directory, &manifest, "starter").expect("the recipe reads");

    let resolved =
        assembly::resolve(&scratch.0, &directory, &manifest, &recipe).unwrap_or_else(|errors| {
            panic!(
                "the hub layer applies after the bundles: {}",
                headwater_resolve::render_errors(&errors)
            )
        });
    let text = resolved.render();
    assert!(text.contains("is_a: specification"), "{text}");
    assert!(!text.contains("  beta:"), "{text}");
}

/// An overlay the meta-schema refuses is named for what is wrong with it, and
/// not as an empty overlay, even when it holds no operation. The meta-schema
/// check runs before the count of operations for this reason.
#[test]
fn an_assembly_overlay_the_meta_schema_refuses_is_not_called_empty() {
    let scratch = Scratch::new("invalid-hub");
    publisher(&scratch);
    scratch.write(
        ".headwater/packages/acme-fixture/assemblies/starter/overlay.yml",
        "bogus: 1\n",
    );
    let directory = scratch.package();
    let manifest = package::manifest_at(&directory).expect("the manifest reads");
    let recipe =
        assembly::read(&scratch.0, &directory, &manifest, "starter").expect("the recipe reads");

    let refused = assembly::resolve(&scratch.0, &directory, &manifest, &recipe)
        .expect_err("an overlay with an unknown key is refused");
    let text = headwater_resolve::render_errors(&refused);
    assert!(text.contains("bogus"), "{text}");
    assert!(text.contains("assemblies/starter/overlay.yml"), "{text}");
    assert!(!text.contains("changes nothing"), "{text}");
}

/// An empty hub layer changes nothing, so it is refused and the refusal says
/// to declare no `overlay` key.
#[test]
fn an_empty_assembly_overlay_is_refused() {
    let scratch = Scratch::new("empty-hub");
    publisher(&scratch);
    scratch.write(
        ".headwater/packages/acme-fixture/assemblies/starter/overlay.yml",
        "add: {}\n",
    );
    let directory = scratch.package();
    let manifest = package::manifest_at(&directory).expect("the manifest reads");
    let recipe =
        assembly::read(&scratch.0, &directory, &manifest, "starter").expect("the recipe reads");

    let refused = assembly::resolve(&scratch.0, &directory, &manifest, &recipe)
        .expect_err("an empty overlay is refused");
    let text = headwater_resolve::render_errors(&refused);
    assert!(
        text.contains("an empty one changes nothing, so declare no `overlay` key"),
        "{text}"
    );
}

fn read(scratch: &Scratch) -> Result<assembly::Assembly, Vec<headwater_resolve::ResolveError>> {
    let directory = scratch.package();
    let manifest = package::manifest_at(&directory).expect("the manifest reads");
    assembly::read(&scratch.0, &directory, &manifest, "starter")
}

#[test]
fn a_recipe_reads_to_its_typed_source_package_and_overlay() {
    let scratch = Scratch::new("valid");
    publisher(&scratch);

    let found = read(&scratch).expect("the recipe reads");
    assert_eq!(found.name, "starter");
    assert_eq!(found.package, "acme/starter");
    assert_eq!(found.version, "2.0.0");
    assert_eq!(found.from.package, "acme/fixture");
    assert_eq!(found.from.version, "1.0.0");
    assert_eq!(found.from.bundles, ["alpha", "beta"]);
    assert_eq!(
        found.overlay,
        Some(scratch.package().join("assemblies/starter/overlay.yml"))
    );
}

#[test]
fn a_recipe_refuses_an_unknown_or_duplicate_bundle_before_resolution() {
    let scratch = Scratch::new("bundle");
    publisher(&scratch);
    let recipe = scratch.package().join("assemblies/starter/assembly.yml");
    std::fs::write(
        &recipe,
        ASSEMBLY.replace("[alpha, beta]", "[alpha, alpha, missing]"),
    )
    .expect("the recipe changes");

    let refused = read(&scratch).expect_err("the duplicate is refused");
    assert!(
        refused[0].to_string().contains("alpha")
            && refused[0].to_string().contains("more than once"),
        "the refusal does not name the duplicate: {}",
        refused[0]
    );

    std::fs::write(&recipe, ASSEMBLY.replace("[alpha, beta]", "[missing]"))
        .expect("the recipe changes again");
    let refused = read(&scratch).expect_err("the unknown bundle is refused");
    assert!(
        refused[0].to_string().contains("missing") && refused[0].to_string().contains("bundle.yml"),
        "the refusal does not name the unknown bundle: {}",
        refused[0]
    );
}

#[test]
fn a_recipe_refuses_malformed_fields_and_an_overlay_that_leaves_its_directory() {
    let scratch = Scratch::new("malformed");
    publisher(&scratch);
    let recipe = scratch.package().join("assemblies/starter/assembly.yml");
    std::fs::write(
        &recipe,
        ASSEMBLY.replace("acme/fixture@1.0.0", "acme/fixture"),
    )
    .expect("the recipe changes");
    let refused = read(&scratch).expect_err("the unpinned source is refused");
    assert!(
        refused[0].to_string().contains("owner/name@version"),
        "the refusal does not state the source-package form: {}",
        refused[0]
    );

    std::fs::write(&recipe, ASSEMBLY.replace("overlay.yml", "../overlay.yml"))
        .expect("the recipe changes again");
    let refused = read(&scratch).expect_err("the escaping overlay is refused");
    assert!(
        refused[0].to_string().contains("leaves this assembly"),
        "the refusal does not name the boundary: {}",
        refused[0]
    );

    for value in ["yes", "True", "1", "\"\"", "[true]", "{form: true}"] {
        std::fs::write(&recipe, format!("{ASSEMBLY}one_file: {value}\n"))
            .expect("the recipe changes again");
        let out = scratch.0.join("refused");
        let why = publish_starter(&scratch, &out).expect_err("the value is refused");
        assert!(
            why.contains("`one_file` is `true` or `false`"),
            "{value}: {why}"
        );
        assert!(!out.exists(), "{value}: a refused publish wrote at --out");
    }
    for (line, expected) in [
        ("", false),
        ("one_file: false\n", false),
        ("one_file: true\n", true),
    ] {
        std::fs::write(&recipe, format!("{ASSEMBLY}{line}")).expect("the recipe changes again");
        let read = read(&scratch).expect("the recipe reads");
        assert_eq!(read.one_file, expected, "{line:?}");
    }
}

#[test]
fn an_assemblies_directory_must_stay_inside_its_source_package() {
    let scratch = Scratch::new("directory");
    publisher(&scratch);
    scratch.write("outside/starter/assembly.yml", ASSEMBLY);
    let package = scratch.package().join("package.yml");
    std::fs::write(
        &package,
        PACKAGE.replace("assemblies: assemblies", "assemblies: ../../../outside"),
    )
    .expect("the manifest changes");

    let refused = read(&scratch).expect_err("the escaping directory is refused");
    assert!(
        refused[0].to_string().contains("contents.assemblies")
            && refused[0].to_string().contains("outside the package"),
        "the refusal does not state the package boundary: {}",
        refused[0]
    );
}
