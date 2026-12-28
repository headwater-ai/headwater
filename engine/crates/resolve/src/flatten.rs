// SPDX-License-Identifier: Apache-2.0
//! A named assembly rendered as one package with no runtime bundle selection.
//!
//! This module reads an assembly's sources and returns the complete bytes a
//! publisher later writes. It deliberately has no output path: publication owns
//! staging, atomic replacement, and release records. Keeping the derivation
//! here makes the equality a publisher promises testable before any byte is
//! written.

use crate::assembly::{self, Assembly};
use crate::error::{ResolveError, ResolveErrorKind};
use crate::merge;
use crate::one_file;
use crate::package::{self, ASSEMBLIES, BUNDLES, REQUIRES_ENGINE};
use crate::release;
use crate::source::Source;
use crate::Resolution;
use headwater_hash::digest;
use headwater_yaml::{Entry, Mapping, Scalar, Span, Spanned, Style, Value};
use std::collections::BTreeMap;
use std::path::{Component, Path, PathBuf};

/// The `contents` key that names the conformance rules, and the top-level key
/// that holds them in the file it names.
const CONFORMANCE: &str = "conformance";

/// The material a flattened package contains before publication writes it.
#[derive(Clone, Debug)]
pub struct Flattened {
    /// The generated `package.yml` tree.
    pub manifest: Mapping,
    /// The flattened taxonomy in the resolver's canonical form.
    ///
    /// It is the text of the generated `taxonomy.yml`. Where the recipe states
    /// `one_file: true` there is no such file, and the `taxonomy:` block of
    /// [`Flattened::manifest`] has the same declarations.
    pub taxonomy: String,
    /// Package-owned prose and templates, under assembly-namespaced paths.
    pub assets: Vec<Asset>,
    /// The `contents` keys the source declared that nothing in this package
    /// represents, in the order the source declared them.
    ///
    /// A publisher who declared one of these asked for something the artifact
    /// does not carry, so the verb names them. That is the same defect
    /// [#581](https://github.com/headwater-ai/headwater/issues/581) refuses in
    /// the other direction — a manifest naming a member the artifact lacks —
    /// and an artifact quietly lacking a member the source named is the same
    /// loss wearing the other face. [`DROPPED`] is the rule and this is what one
    /// run of it decided, so nothing downstream re-derives the list.
    ///
    /// A key [`DROPPED`] marks [`Fate::Absorbed`] is **not** here, because
    /// flattening is that transformation rather than a loss. A message that
    /// fired on every publish would be a message nobody reads on the one publish
    /// that loses something.
    pub dropped: Vec<String>,
}

/// One non-taxonomy file a flattened package carries.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Asset {
    /// The `contents` key of the source manifest that carries this file.
    pub key: String,
    /// The path below the generated package root, with `/` separators.
    pub path: String,
    /// The exact source bytes.
    pub bytes: Vec<u8>,
}

/// Resolve an assembly afresh and derive its flattened package without writing.
///
/// The returned package has its own identity and version, but its taxonomy has
/// the same declarations as the recipe resolution. `distribution.derived_from`
/// records the source taxonomy, each selected bundle, and the optional hub
/// layer by digest. Assets declared as doctrine or templates move below a directory
/// named for the assembly, so two flattened packages can live side by side.
/// Every other declared member travels at the relative path the source names,
/// unchanged, except the keys [`DROPPED`] names and a key that names
/// `package.yml`, which the generated manifest answers. [`members`] is the one
/// enumeration the generated manifest, the carried bytes and
/// [`Flattened::dropped`] all come from, and its doc comment carries the arms.
pub fn materialize(
    root: &Path,
    directory: &Path,
    source_manifest: &Mapping,
    recipe: &Assembly,
) -> Result<Flattened, Vec<ResolveError>> {
    let resolution = assembly::resolve(root, directory, source_manifest, recipe)?;
    let sources = assembly_sources(root, directory, source_manifest, recipe)?;
    let contents = members(directory, source_manifest, recipe, &recipe.at)?;
    let named = rewrite_identity(&resolution.taxonomy, &recipe.package, &recipe.version);
    let taxonomy = crate::render::render(&named);
    let assets = assets(&contents.members, &recipe.at)?;
    let mut manifest = manifest(source_manifest, recipe, &sources, &contents.members)?;
    if recipe.one_file {
        no_record_file(&assets, &recipe.at)?;
        manifest = one_manifest(manifest, contents.rules, named, recipe)?;
    }
    one_member_for_each_path(&assets, recipe)?;
    let flattened = Flattened {
        manifest,
        taxonomy,
        assets,
        dropped: contents.dropped,
    };
    if equivalent(&resolution, &flattened, recipe) {
        Ok(flattened)
    } else {
        Err(refusal(
            &recipe.at,
            "the generated flattened taxonomy differs from the assembly resolution after identity is removed",
        ))
    }
}

/// Whether a flattened taxonomy has the recipe resolution's declarations.
///
/// Identity is deliberately outside this comparison. A flattened package must
/// call itself `recipe.package@recipe.version`; its source package cannot. The
/// rest of the resolved taxonomy is the claim a batteries-included consumer
/// receives the same declarations as a composer.
pub fn equivalent(resolution: &Resolution, flattened: &Flattened, recipe: &Assembly) -> bool {
    let Ok(loaded) = Source::from_text(
        "flattened taxonomy",
        crate::source::Role::Taxonomy,
        &flattened.taxonomy,
    ) else {
        return false;
    };
    let Some(found) = loaded.root.value.as_map() else {
        return false;
    };
    merge::same(
        &Value::Map(normalize(&resolution.taxonomy, None)),
        &Value::Map(normalize(found, Some(recipe))),
    )
}

fn assembly_sources(
    root: &Path,
    directory: &Path,
    source_manifest: &Mapping,
    recipe: &Assembly,
) -> Result<Vec<Source>, Vec<ResolveError>> {
    let mut sources = assembly::sources(root, directory, source_manifest, recipe)?;
    if let Some(path) = &recipe.overlay {
        sources.push(assembly::hub_layer(root, path)?);
    }
    Ok(sources)
}

/// The generated manifest with the taxonomy and the conformance rules in it,
/// and with an engine range that admits only an engine that reads the form.
///
/// [`crate::package::write_artifact`] adds the release record under it, because
/// `contents.taxonomy` names `package.yml`.
///
/// A source can state each of the three blocks itself, and can state one that
/// no verb reads, such as a `conformance:` block beside
/// `contents.conformance: conformance.yml`. So none of them is copied from the
/// source, whatever the form of the source is.
fn one_manifest(
    generated: Mapping,
    rules: Option<Value>,
    taxonomy: Mapping,
    recipe: &Assembly,
) -> Result<Mapping, Vec<ResolveError>> {
    let refused = |why: String| {
        refusal(
            &recipe.at,
            &format!(
                "`{}: true` puts {} into one manifest, and {why}",
                assembly::ONE_FILE,
                recipe.package
            ),
        )
    };
    let range = one_file::raised(release::text_of(&generated, REQUIRES_ENGINE)).map_err(|why| {
        refused(format!(
            "{} cannot be read there: {why}",
            recipe.from.package
        ))
    })?;
    let replaced = [
        REQUIRES_ENGINE,
        CONFORMANCE,
        one_file::TAXONOMY,
        one_file::BLOCK,
    ];
    let mut entries: Vec<Entry> = generated
        .entries()
        .iter()
        .filter(|entry| !replaced.contains(&entry.key.value.as_str()))
        .cloned()
        .collect();
    // Under the identity, which `manifest` puts in the first two places.
    entries.insert(2, entry(REQUIRES_ENGINE, scalar(&range)));
    entries.extend(rules.map(|rules| entry(CONFORMANCE, rules)));
    entries.push(entry(one_file::TAXONOMY, Value::Map(taxonomy)));
    let manifest = Mapping::new(entries);
    // The writer seals the same text. A text that takes no record is refused
    // here, before anything at `--out` is read or moved.
    one_file::sealed(&crate::render::render(&manifest), &[]).map_err(refused)?;
    Ok(manifest)
}

/// Refuse a member at the path of the record file.
///
/// A `contents` key can name a file `release.yml`, and a vendored upstream has
/// one. Beside a manifest in this form, that file makes every reader take the
/// artifact for one in the other form ([`one_file::has_a_record_file`]).
fn no_record_file(assets: &[Asset], at: &Path) -> Result<(), Vec<ResolveError>> {
    let first = |path: &str| {
        Path::new(path)
            .components()
            .find(|part| !matches!(part, Component::CurDir))
            .map(|part| part.as_os_str().to_owned())
    };
    match assets
        .iter()
        .any(|asset| first(&asset.path).is_some_and(|name| name == release::RECORD))
    {
        false => Ok(()),
        true => Err(refusal(
            at,
            &format!(
                "`{}: true` puts the release record into `package.yml`, and the source package \
                 declares a member at `{}`. An artifact with a file of that name is read as one \
                 that has its record there",
                assembly::ONE_FILE,
                release::RECORD
            ),
        )),
    }
}

/// Refuse two members that the publish would write to one path.
///
/// The files are staged by their paths, so the later one would replace the
/// other with no message (#2755). A file at the path of a generated file is
/// refused whatever its bytes are. Two assets at one path are refused only
/// where their bytes differ, because two keys can name one file on purpose.
/// Every clash is reported, because each one is a separate edit.
fn one_member_for_each_path(assets: &[Asset], recipe: &Assembly) -> Result<(), Vec<ResolveError>> {
    let mut written: BTreeMap<PathBuf, (String, Option<&[u8]>)> = BTreeMap::new();
    let mut generated = |path: &str, what: &str| {
        written.insert(PathBuf::from(path), (what.to_string(), None));
    };
    generated(package::MANIFEST, "the generated manifest");
    if !recipe.one_file {
        generated(
            "taxonomy.yml",
            "the flattened taxonomy, which `contents.taxonomy` names",
        );
        generated(release::RECORD, "the release record");
    }
    let mut clashes = Vec::new();
    for asset in assets {
        // `./taxonomy.yml` and `taxonomy.yml` are one path.
        let path: PathBuf = Path::new(&asset.path)
            .components()
            .filter(|part| !matches!(part, Component::CurDir))
            .collect();
        let carried = format!("the file that `contents.{}` carries", asset.key);
        match written.get(&path) {
            None => {
                written.insert(path, (carried, Some(&asset.bytes)));
            }
            Some((_, Some(bytes))) if *bytes == asset.bytes.as_slice() => {}
            Some((first, _)) => clashes.extend(refusal(
                &recipe.at,
                &format!(
                    "two members of this package would be written to `{}`: {first}, and {carried}. \
                     One would replace the other. Give the member another path, or take its key \
                     out of `contents`",
                    crate::spelling::slash(&path)
                ),
            )),
        }
    }
    match clashes.is_empty() {
        true => Ok(()),
        false => Err(clashes),
    }
}

/// The conformance rules of the source: the `conformance:` block of the file
/// that `contents.conformance` names.
///
/// `headwater conformance` reads that block and nothing else of the file, so
/// nothing else of it is carried.
fn rules(from: &Path, declared: &str, at: &Path) -> Result<Value, Vec<ResolveError>> {
    let loaded = crate::source::load(from)?;
    let block = loaded.value.as_map().and_then(|map| map.get(CONFORMANCE));
    match block {
        Some(block) => Ok(block.value.clone()),
        None => Err(refusal(
            at,
            &format!(
                "`contents.{CONFORMANCE}` of the source package names `{declared}`, and that file \
                 has no top-level `{CONFORMANCE}:` block to put into the manifest"
            ),
        )),
    }
}

fn manifest(
    source: &Mapping,
    recipe: &Assembly,
    sources: &[Source],
    members: &[Member],
) -> Result<Mapping, Vec<ResolveError>> {
    let one_file = one_file::declared(source);
    let mut entries: Vec<Entry> = source
        .entries()
        .iter()
        .filter(|entry| entry.key.value != "package" && entry.key.value != "version")
        .filter(|entry| entry.key.value != "contents" && entry.key.value != "distribution")
        // A record of unresolved references names the members of one artifact,
        // and a flattened package takes a new member layout: `doctrine` lands
        // at `doctrine/<recipe>/` and the bundle tree is absorbed, so not one
        // recorded member is carried here. Copying the key through gave the
        // starter recipe a record of 51 pairs against members it does not hold,
        // which `package::references` refuses as a standing admission. The
        // recipe's own artifact records what its own publish finds, which today
        // is nothing.
        .filter(|entry| entry.key.value != package::RECORDED_REFERENCES)
        // The blocks of a one-file source. The artifact holds the flattened
        // taxonomy and a record of its own, wherever its own form puts them.
        .filter(|entry| {
            !(one_file && [one_file::TAXONOMY, one_file::BLOCK].contains(&entry.key.value.as_str()))
        })
        .cloned()
        .collect();
    entries.insert(0, entry("package", scalar(&recipe.package)));
    entries.insert(1, entry("version", scalar(&recipe.version)));
    entries.push(entry("contents", Value::Map(contents(members))));
    entries.push(entry(
        "distribution",
        Value::Map(distribution(recipe, sources)?),
    ));
    Ok(Mapping::new(entries))
}

/// What became of a `contents` key the source declared and the flattened
/// manifest does not.
///
/// The distinction is whether the artifact still represents the thing, and it is
/// the difference between a transformation and a loss. Only [`Fate::Discarded`]
/// is worth a publisher's attention, which is why this is a fate and not a
/// second list of keys kept somewhere a reporter can drift from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fate {
    /// The key is gone and what it named is still in the artifact, by another
    /// route. Flattening *is* this transformation, so nothing is lost and
    /// nothing is said.
    Absorbed,
    /// The key is gone and nothing in the artifact represents what it named.
    /// The publisher asked for something they did not receive, so the verb says
    /// so.
    Discarded,
}

/// The `contents` keys a flattened manifest does not declare, whatever the
/// source declared, and what became of each.
///
/// All three state the **source package's composition or its version line**, and
/// a flattened package inherits neither: it takes a new identity and a new
/// version. `taxonomy`, `conformance`, `doctrine` and `templates` state the
/// taxonomy's *content*, which a flattened package does inherit, so none of them
/// is here.
///
/// - **`bundles` is absorbed.** Flattening resolves the selected bundles into
///   the generated `taxonomy.yml`, so every declaration they added is in the
///   artifact. [Distribution and federation](../../../../docs/spec/distribution-and-federation.md) states the consequence a consumer sees: the package
///   declares no bundle directory and its consumer selects no bundles.
/// - **`assemblies` is absorbed.** The recipe that produced this package is
///   recorded under `distribution.derived_from`, by digest. A flattened package
///   is not itself a source anybody publishes a recipe over.
/// - **`migrations` is discarded, and it is the only one.** `taxonomy diff`
///   selects a payload by the ranges that payload declares, so a payload written
///   for `headwater/standard` 3 to 4 has no reader against a starter version
///   line. Nothing in the artifact represents it, and a publisher who wrote one
///   receives an artifact without it.
///
/// **A flattened package therefore carries no migration payload at all today**,
/// including one for its own version line, because nothing writes a
/// `contents.migrations` into a generated manifest and a recipe has no field for
/// one. That is a gap in what a flattening publisher can express. It is not a
/// gap this table creates: before
/// [#581](https://github.com/headwater-ai/headwater/issues/581) the key was
/// copied into the flattened manifest and the payload was never carried, so the
/// artifact made the claim and broke it.
///
/// **This table is the rule and it has one reader.** [`members`] walks it and
/// records the discarded keys on [`Flattened::dropped`], which the CLI prints. A
/// second function deciding the same thing separately is the defect #581 exists
/// for, which is why the keys travel out of the run that dropped them rather
/// than being re-derived by whoever reports them.
pub const DROPPED: [(&str, Fate); 3] = [
    (BUNDLES, Fate::Absorbed),
    (ASSEMBLIES, Fate::Absorbed),
    (crate::migration::CONTENTS_KEY, Fate::Discarded),
];

/// One walk of a source `contents` block: what the flattened manifest declares,
/// and what it leaves behind.
struct Contents {
    members: Vec<Member>,
    /// The conformance rules, where the recipe puts them into the manifest.
    rules: Option<Value>,
    dropped: Vec<String>,
}

/// One `contents` key of a flattened package: what the generated manifest
/// declares for it, and where the bytes it names come from.
struct Member {
    /// The key, written the same way in both manifests.
    key: String,
    /// The path the generated manifest declares, relative to the artifact.
    declared: String,
    /// The source path whose bytes travel to `declared`, where any do. The
    /// stager writes `taxonomy.yml` out of the resolution and `package.yml` out
    /// of the generated manifest, so a member at either path has no source file.
    from: Option<PathBuf>,
}

/// The `contents` of a flattened package, enumerated once.
///
/// [`contents`] renders the mapping from this and [`assets`] copies the bytes
/// from it, so the manifest a consumer reads and the files it opens come from
/// one walk of one declaration. That they came from two was
/// [#581](https://github.com/headwater-ai/headwater/issues/581): `contents`
/// passed through every key it did not filter and `assets` wrote two, so a
/// flattened `headwater/standard` declared a conformance rule set it did not
/// carry and `headwater conformance` failed for whoever vendored it.
///
/// Six arms, and each one states what it rests on.
///
/// - **`taxonomy` is declared at the artifact root and has no source file.**
///   [`crate::package::stage_flattened`] writes the rendered resolution there.
///   Where the recipe states `one_file: true`, the declared path is
///   `package.yml` and [`one_manifest`] puts the resolution into it.
/// - **`conformance` is declared as `package.yml` where the recipe states
///   `one_file: true`, and has no source file.** [`rules`] reads the block that
///   the source names, in whichever file it is. Without that line this key is
///   under one of the last two arms.
/// - **Every key in [`DROPPED`] is dropped, and recorded as dropped.** That
///   constant carries the reason and the consequence. The key goes onto
///   [`Contents::dropped`] rather than being skipped in silence, because a
///   publisher who declared it asked for something the artifact will not carry.
/// - **`doctrine` and `templates` are namespaced under the recipe name.** The
///   module header states the reason: two flattened packages derived from one
///   source can then hold their prose side by side.
/// - **A key that names the package manifest is declared as `package.yml` and
///   has no source file.** [`manifest`] copies the block that the key points at,
///   such as `conformance:`, into the generated manifest. The source manifest
///   states another package and version, so its bytes at the same path would
///   replace the generated ones and leave an artifact that no consumer can
///   install ([#2732](https://github.com/headwater-ai/headwater/issues/2732)).
/// - **Every other key travels at the relative path the source declares,
///   unchanged.** `taxonomy` already sits at the artifact root, so a second
///   file beside it is a shape this artifact already has rather than a new one.
///   Namespacing has no purchase on a single file, which has no directory to
///   rename, and `contents.conformance` is resolved against the installed
///   package directory by its one reader. Leaving the scalar alone also makes
///   the manifest that was a lie true with no change to what it declares.
fn members(
    directory: &Path,
    source: &Mapping,
    recipe: &Assembly,
    at: &Path,
) -> Result<Contents, Vec<ResolveError>> {
    let source_contents = source
        .get("contents")
        .and_then(|node| node.value.as_map())
        .ok_or_else(|| {
            refusal(
                at,
                "the source package manifest has no mapping at `contents`",
            )
        })?;
    let mut out = Contents {
        members: vec![Member {
            key: "taxonomy".to_string(),
            declared: match recipe.one_file {
                true => package::MANIFEST.to_string(),
                false => "taxonomy.yml".to_string(),
            },
            from: None,
        }],
        rules: None,
        dropped: Vec::new(),
    };
    for found in source_contents {
        let key = found.key.value.as_str();
        if key == "taxonomy" {
            continue;
        }
        if let Some((_, fate)) = DROPPED.iter().find(|(dropped, _)| *dropped == key) {
            if *fate == Fate::Discarded {
                out.dropped.push(key.to_string());
            }
            continue;
        }
        // A value that is not a scalar and an empty value are both refused by
        // `crate::package::reachable`, which runs over this same source
        // manifest before `materialize` is called. Refusing them again here
        // would be a second definition of one rule.
        let Some(scalar) = found.value.value.as_scalar() else {
            continue;
        };
        let declared = scalar.text.as_str();
        if declared.is_empty() {
            continue;
        }
        let from = contained(directory, key, declared, at)?;
        let to_the_manifest = recipe.one_file && key == CONFORMANCE;
        if to_the_manifest {
            out.rules = Some(rules(&from, declared, at)?);
        }
        if to_the_manifest || one_file::names_the_manifest(declared) {
            out.members.push(Member {
                key: key.to_string(),
                declared: package::MANIFEST.to_string(),
                from: None,
            });
            continue;
        }
        let declared = match key {
            package::DOCTRINE | package::TEMPLATES => format!("{key}/{}", recipe.name),
            _ => declared.to_string(),
        };
        out.members.push(Member {
            key: key.to_string(),
            declared,
            from: Some(from),
        });
    }
    Ok(out)
}

fn contents(members: &[Member]) -> Mapping {
    Mapping::new(
        members
            .iter()
            .map(|member| entry(&member.key, scalar(&member.declared)))
            .collect(),
    )
}

fn distribution(recipe: &Assembly, sources: &[Source]) -> Result<Mapping, Vec<ResolveError>> {
    let base = sources.first().expect("an assembly has a base taxonomy");
    let bundles = sources
        .iter()
        .skip(1)
        .take(recipe.from.bundles.len())
        .zip(&recipe.from.bundles)
        .map(|(source, name)| {
            Spanned::new(
                Value::Map(Mapping::new(vec![
                    entry("name", scalar(name)),
                    entry("digest", scalar(&digest(source.text.as_bytes()))),
                ])),
                Span::default(),
            )
        })
        .collect();
    let mut from = vec![
        entry("package", scalar(&recipe.from.package)),
        entry("version", scalar(&recipe.from.version)),
    ];
    // A recipe outside its package pins upstream's release by digest, and the
    // pin is provenance like every other line here (HW-DR-0145).
    if let Some(pinned) = &recipe.from.digest {
        from.push(entry("package_digest", scalar(pinned)));
    }
    from.extend([
        entry("taxonomy_digest", scalar(&digest(base.text.as_bytes()))),
        entry(
            "selection_digest",
            scalar(&digest(recipe.from.bundles.join("\n").as_bytes())),
        ),
        entry("bundles", Value::Seq(bundles)),
        entry("recipe_digest", scalar(&digest(&read(&recipe.at)?))),
    ]);
    if let Some(overlay) = &recipe.overlay {
        from.push(entry("overlay_digest", scalar(&digest(&read(overlay)?))));
    }
    Ok(Mapping::new(vec![
        entry("form", scalar("flattened")),
        entry("derived_from", Value::Map(Mapping::new(from))),
    ]))
}

/// The bytes each member carries, at the path its `declared` names.
///
/// A directory-valued member is walked and a file-valued one is read. Which
/// one a key is comes from [`crate::package::required_kind`] where that table
/// names it, and from the disk where it does not — [`contained`] settles it
/// once, so this dispatch and the manifest above it cannot disagree.
fn assets(members: &[Member], at: &Path) -> Result<Vec<Asset>, Vec<ResolveError>> {
    let mut out = Vec::new();
    for member in members {
        let Some(from) = &member.from else {
            continue;
        };
        if from.is_dir() {
            collect(&member.key, from, from, &member.declared, &mut out, at)?;
            continue;
        }
        out.push(Asset {
            key: member.key.clone(),
            path: member.declared.clone(),
            bytes: std::fs::read(from).map_err(|error| {
                refusal(at, &format!("cannot read {}: {error}", from.display()))
            })?,
        });
    }
    Ok(out)
}

/// The source path a `contents` key names, held inside the source package and
/// held to the kind its reader opens.
///
/// The boundary check and the kind check are two questions and this answers
/// both, because a member that leaves the package and a member that is the
/// wrong kind are both paths a consumer cannot use. The kind comes from
/// [`crate::package::required_kind`] rather than from a hard-coded `is_dir`:
/// `contents.conformance` names a file, and requiring a directory here is what
/// kept a file-valued member out of a flattened artifact for as long as this
/// function had only two callers. A key that table does not name keeps the
/// containment check and takes whatever kind is on disk, which is the seam that
/// table's own doc comment states.
fn contained(
    directory: &Path,
    key: &str,
    declared: &str,
    at: &Path,
) -> Result<PathBuf, Vec<ResolveError>> {
    let path = Path::new(declared);
    if path.is_absolute()
        || path
            .components()
            .any(|part| matches!(part, Component::ParentDir))
    {
        return Err(refusal(
            at,
            &format!("`contents.{key}` path `{declared}` leaves the source package"),
        ));
    }
    let boundary = directory.canonicalize().map_err(|error| {
        refusal(
            at,
            &format!(
                "cannot read source package {}: {error}",
                directory.display()
            ),
        )
    })?;
    let candidate = directory.join(path).canonicalize().map_err(|error| {
        refusal(
            at,
            &format!("cannot read declared `contents.{key}` path `{declared}`: {error}"),
        )
    })?;
    if !candidate.starts_with(boundary) {
        return Err(refusal(
            at,
            &format!("`contents.{key}` path `{declared}` is not inside the source package"),
        ));
    }
    if let Some(needed) = package::required_kind(key) {
        let found = package::Kind::of(&candidate);
        if found != needed {
            return Err(refusal(
                at,
                &format!(
                    "`contents.{key}` path `{declared}` is a {}, and the verb that reads it reads \
                     a {}",
                    found.name(),
                    needed.name()
                ),
            ));
        }
    }
    Ok(candidate)
}

fn collect(
    key: &str,
    root: &Path,
    at: &Path,
    prefix: &str,
    out: &mut Vec<Asset>,
    recipe: &Path,
) -> Result<(), Vec<ResolveError>> {
    let mut entries: Vec<PathBuf> = std::fs::read_dir(at)
        .map_err(|error| refusal(recipe, &format!("cannot read {}: {error}", at.display())))?
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .collect();
    entries.sort();
    for entry_path in entries {
        let name = entry_path
            .file_name()
            .and_then(|name| name.to_str())
            .ok_or_else(|| {
                refusal(
                    recipe,
                    &format!("an asset under {} has a non-UTF-8 name", at.display()),
                )
            })?;
        let settled = entry_path.canonicalize().map_err(|error| {
            refusal(
                recipe,
                &format!("cannot read {}: {error}", entry_path.display()),
            )
        })?;
        if !settled.starts_with(root) {
            return Err(refusal(
                recipe,
                &format!(
                    "an asset under {} leaves its declared directory",
                    at.display()
                ),
            ));
        }
        let path = format!("{prefix}/{name}");
        if settled.is_dir() {
            collect(key, root, &settled, &path, out, recipe)?;
        } else {
            out.push(Asset {
                key: key.to_string(),
                path,
                bytes: std::fs::read(&settled).map_err(|error| {
                    refusal(
                        recipe,
                        &format!("cannot read {}: {error}", settled.display()),
                    )
                })?,
            });
        }
    }
    Ok(())
}

fn rewrite_identity(map: &Mapping, package: &str, version: &str) -> Mapping {
    Mapping::new(
        map.entries()
            .iter()
            .map(|found| match found.key.value.as_str() {
                "taxonomy" => entry_at(&found.key.value, scalar(package), found.key.span),
                "version" => entry_at(&found.key.value, scalar(version), found.key.span),
                _ => found.clone(),
            })
            .collect(),
    )
}

fn normalize(map: &Mapping, recipe: Option<&Assembly>) -> Mapping {
    match recipe {
        Some(recipe) => rewrite_identity(map, &recipe.from.package, &recipe.from.version),
        None => map.clone(),
    }
}

fn entry(key: &str, value: Value) -> Entry {
    entry_at(key, value, Span::default())
}

fn entry_at(key: &str, value: Value, span: Span) -> Entry {
    Entry {
        key: Spanned::new(key.to_string(), span),
        value: Spanned::new(value, span),
    }
}

fn scalar(text: &str) -> Value {
    Value::Scalar(Scalar {
        text: text.to_string(),
        style: Style::Plain,
    })
}

fn read(path: &Path) -> Result<Vec<u8>, Vec<ResolveError>> {
    std::fs::read(path).map_err(|error| {
        refusal(
            path,
            &format!("cannot read provenance input {}: {error}", path.display()),
        )
    })
}

fn refusal(path: &Path, message: &str) -> Vec<ResolveError> {
    vec![ResolveError::new(
        ResolveErrorKind::SourceRefused(message.to_string()),
        &crate::spelling::slash(path),
        "",
        Span::default(),
    )]
}
