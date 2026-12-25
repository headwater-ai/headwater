// SPDX-License-Identifier: Apache-2.0
//! Assembly recipes are source declarations, not generated artifacts.

use headwater_resolve::{assembly, flatten, package};
use std::path::PathBuf;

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

    for (label, text) in [("maintained", source), ("published", sealed)] {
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
