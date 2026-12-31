// SPDX-License-Identifier: Apache-2.0
//! Where the sources come from: the consumer declaration, the package manifest,
//! and the bundle selection.
//!
//! [Distribution and federation](../../../../docs/spec/distribution-and-federation.md#consuming)
//! gives the consumer declaration its shape — what this repository takes, which
//! bundles it selects, and what its overlay is — and
//! [Publishing](../../../../docs/spec/distribution-and-federation.md#publishing)
//! gives the manifest its shape. This module reads both and hands the resolver
//! an ordered list of sources.
//!
//! # The manifest and the taxonomy source are two files, and this is why
//!
//! [The taxonomy model](../../../../docs/spec/taxonomy-model.md) makes `package` a reserved reference root that no taxonomy may
//! declare, and [distribution and federation](../../../../docs/spec/distribution-and-federation.md) gives the manifest a `package:` key. The two rules never
//! meet while the two files are two files. The only committed copy of this
//! repository's base package was one file playing both parts, and the
//! meta-schema refused it on the first line
//! ([#49](https://github.com/headwater-ai/headwater/issues/49)). The split is
//! made here: `package.yml` names the package, `taxonomy.yml` is the taxonomy
//! source, and [Open obligations](../../../../docs/spec/open-obligations.md)
//! carries the ruling.
//!
//! # Finding a package by name, and where it came from
//!
//! A package is a directory under `.headwater/packages/` whose manifest declares the name
//! the consumer asked for, and the lookup refuses a version the consumer did not
//! pin. How the directory got there is [`publish`] and [`vendor`]: a publisher
//! writes an artifact with a digest over every file in it, a caller moves that
//! artifact by whatever the organization already uses, and `vendor` checks it
//! against the digest this repository pinned before anything is installed. This
//! crate opens no socket at any point, which is why this function takes a
//! path. The verb also takes a location, and `headwater-fetch` resolves it to a
//! directory before this reads it, in a crate this one never links
//! ([HW-DR-0075](../../../../docs/decisions/0075-the-vendor-verb-may-take-a-location-and-the-fetch-lives-only-in-a-crate-the-checking-loop-never-links.md)).
//!
//! [`crate::release`] holds the record and argues what its digest proves.

use crate::declared_overlay::Overlay;
use crate::error::{ResolveError, ResolveErrorKind};
use crate::one_file;
use crate::operation::{self, Operation};
use crate::release::{self, Release, ReleaseError};
use crate::source::{Role, Source};
use headwater_yaml::{Mapping, Scalar, Spanned, Value};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// The directory a package is looked up in, relative to the repository root.
///
/// It sits under `.headwater/` with every other piece of consumer state this
/// engine writes ([HW-DR-0067](../../../../docs/decisions/0067-the-vendored-package-root-moves-under-headwater-and-the-old-root-is-named-in-a-refusal.md)).
/// Engines before 0.2.0 read [`LEGACY_PACKAGES`] instead.
pub const PACKAGES: &str = ".headwater/packages";

/// The root engines before 0.2.0 looked a package up in.
///
/// Nothing reads it. It is named here because a tree vendored before the move
/// still carries a directory there, and a lookup that found nothing while that
/// directory stood would tell the adopter their taxonomy does not exist. The
/// two refusals [`find`] can reach when it finds no package say so instead.
pub const LEGACY_PACKAGES: &str = "packages";

/// The sentences a refusal carries about the Headwater packages that stand at
/// [`LEGACY_PACKAGES`], one for each, sorted by path, and none when none does.
///
/// It is computed from the tree under refusal rather than printed always, so
/// that each sentence is a report about *this* tree. An advisory printed on
/// every tree would say nothing about the one in front of the reader.
///
/// A directory at `packages/` is not evidence by itself (#2389): a JavaScript
/// monorepo keeps its own source there, and advice to move that directory
/// would move the project. So the evidence is a manifest one level down that
/// reads as a Headwater package, by [`legacy_package`]. Anything else says
/// nothing, and silence is the safe failure, because the first line of the
/// refusal still names the real cause. The sentence never says to delete a
/// path, and it says to move one only if it is an installed copy, because a
/// taxonomy author can keep the source of a package there.
fn stale_root_note(root: &Path) -> Vec<String> {
    let Ok(entries) = std::fs::read_dir(root.join(LEGACY_PACKAGES)) else {
        return Vec::new();
    };
    let mut directories: Vec<PathBuf> = entries
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .collect();
    directories.sort();
    directories
        .into_iter()
        .filter_map(|directory| {
            let (package, version) = legacy_package(&directory)?;
            let segment = directory.file_name()?.to_str()?;
            Some(format!(
                "`{LEGACY_PACKAGES}/{segment}/` holds the Headwater package {package} {version}. \
                 Engines before 0.2.0 installed packages there, and this engine reads only \
                 `{PACKAGES}/`. If it is an installed copy, move that one directory to \
                 `{PACKAGES}/{segment}/`, or vendor the package again"
            ))
        })
        .collect()
}

/// The name and version of the Headwater package in `directory`, where its
/// manifest reads as one, and nothing otherwise.
///
/// It reads as one when `package.yml` is a regular file that loads as a
/// mapping, `package` is a package name with a `/` in it, `version` is a
/// non-empty string, and `contents.taxonomy` names a file in the directory.
/// The published manifests carry all of these. A `release.yml` is not
/// required, because a copy made by hand before 0.2.0 has none. A load error
/// is dropped: a file of another tool that does not parse is not this
/// engine's to report.
fn legacy_package(directory: &Path) -> Option<(String, String)> {
    let manifest = directory.join(MANIFEST);
    if !std::fs::symlink_metadata(&manifest).is_ok_and(|metadata| metadata.is_file()) {
        return None;
    }
    let loaded = crate::source::load(&manifest).ok()?;
    let map = loaded.value.as_map()?;
    let package =
        text(map, "package").filter(|name| names_a_package(name) && name.contains('/'))?;
    let version = text(map, "version").filter(|version| !version.is_empty())?;
    // An empty path joins to the directory itself, which `is_file` refuses.
    let taxonomy = text(&contents_of(map), "taxonomy").filter(|path| !leaves(path))?;
    directory
        .join(taxonomy)
        .is_file()
        .then_some((package, version))
}

/// The file that carries a package manifest, inside the package directory.
pub const MANIFEST: &str = "package.yml";

/// The manifest key that states which engines the package is for.
///
/// [Distribution and federation](../../../../docs/spec/distribution-and-federation.md#publishing)
/// puts it in the manifest and until this module nothing read it, so the base
/// package left it out rather than commit a claim no test could fail.
/// [`sources`] reads it now, and a package outside the range is refused before
/// any source is loaded.
pub const REQUIRES_ENGINE: &str = "requires_engine";

/// The manifest key that records the references a carried document writes which
/// resolve nowhere inside the artifact.
///
/// It is a mapping from an artifact-relative member to the artifact-relative
/// targets that member names and the artifact does not carry. [`references`]
/// refuses a dangling reference the key does not hold and reports one it does,
/// and [#619](https://github.com/headwater-ai/headwater/issues/619) is where the
/// staging was ruled: `headwater/standard` carries 122 such references over 51
/// distinct pairs, none of them resolvable in any artifact this project has
/// published, so a rule that refused every one of them would refuse the base
/// package on the day it landed.
///
/// **The key is written in artifact coordinates and it ships in the artifact.**
/// Every other path a manifest writes is read against the publisher's tree, and
/// this one is not, because what it describes is the artifact. A consumer who
/// opens a vendored package reads the same key against the tree they received.
pub const RECORDED_REFERENCES: &str = "unresolved_references";

/// The consumer declaration: what this repository takes, and what it walks.
#[derive(Clone, Debug)]
pub struct Consumer {
    pub package: String,
    pub version: String,
    pub bundles: Vec<String>,
    /// The digest of the published artifact this repository takes, where it
    /// declares one.
    ///
    /// The engine never takes the pin from the artifact. A digest that the
    /// engine recorded from whatever it had just fetched would be a pin against
    /// itself, so `vendor` refuses to run without one rather than trusting the
    /// first artifact it meets. One verb writes it: `vendor --expect <digest>`
    /// records the value the caller supplied, after the artifact matched it and
    /// only where no pin is declared (#1063). See [`crate::release`].
    pub digest: Option<String>,
    /// Where the published artifact is, from [`LOCATION`], where the
    /// declaration states it (#2577).
    ///
    /// It is text here and in every crate of the checking loop: `taxonomy
    /// vendor` fetches it, through the binary, and nothing else opens it
    /// (HW-DR-0075). It is not a source of the lock, because the bytes that
    /// the lock is resolved from are named by the digest and not by the place
    /// they came from.
    pub location: Option<String>,
    /// The adopter's overlay, as the path of a file or as the operations
    /// themselves (#2731), and `None` where the declaration states neither.
    pub overlay: Option<Overlay>,
    /// The corpus roots, each in its normal form ([`crate::roots::normal`]),
    /// relative to the repository root, in the order the declaration lists
    /// them. The repository root is the empty string, and
    /// [`crate::roots::shown`] is how a reader sees it (#2528). One root is a
    /// list of one, whichever key declared it, and no two of them overlap
    /// (#2105).
    pub corpus_roots: Vec<String>,
    /// The identifier of each root in the order of `corpus_roots`, where the
    /// declaration writes `corpus.roots` as a mapping, and empty where it does
    /// not (#2842, HW-DR-0207). [`Consumer::roots`] is the two together.
    pub corpus_root_ids: Vec<String>,
    /// The namespace this corpus gives to every identifier scheme that states
    /// none, from [`NAMESPACE`], where the declaration states it (#2579).
    ///
    /// It keeps the style it was written in, so the resolved taxonomy has one
    /// digest whichever file states the value. The declaration is not a source
    /// of the lock, so the lock records this value on its own
    /// ([`crate::Resolution::declared_namespace`]).
    pub namespace: Option<Spanned<Scalar>>,
    /// The agent tool that the top-level `harness:` line selects, and the
    /// refusal of the line where it names none ([`crate::tool`]). It is not a
    /// source of the lock, so the lock records the value where a projection
    /// names the tools it is for ([`crate::Resolution::harness`]).
    pub harness: crate::tool::Stated,
    /// Each declared exclusion, with the reason it states. A reason is not
    /// optional: an exclusion with none is a silent pass with a configuration
    /// file in front of it. Neither the path nor the reason is blank, because
    /// [`consumer`] refuses an entry where one of them is absent or empty.
    pub exclusions: Vec<(String, String)>,
    /// How a site builder reads the links and the anchors of each declared
    /// directory, from `corpus.sites`, and empty where none is declared, which
    /// is the reading of an engine that had no such key (HW-DR-0179). It is
    /// not a source of the lock: which builder publishes a tree is a fact
    /// about the repository, as a shelf path is (HW-DR-0146).
    pub sites: Vec<crate::sites::Site>,
    /// The engine range this corpus asks for, from the top-level `engine:` key,
    /// in the syntax of a package's `requires_engine`.
    ///
    /// It is one line at the top level so that a shell can read it before any
    /// engine is installed. Absent is no requirement. A value the engine cannot
    /// read is refused by [`consumer`], for the reason
    /// [`release::engine_range`] gives: an unreadable range read as no range is
    /// a dropped claim.
    pub engine: Option<String>,
    /// The build label this corpus asks for, from the top-level
    /// `engine_label:` key, in the grammar of [`release::is_build_label`].
    ///
    /// It is a second key and not a part of the range, because a label is no
    /// version and no comparison of a range can read one (HW-DR-0195).
    pub engine_label: Option<String>,
    /// Whether this repository commits `.headwater/corpus.json`, from the
    /// top-level `descriptor:` block, and `true` where there is none. It is not
    /// a source of the lock. See [`crate::descriptor`].
    pub descriptor_committed: bool,
    /// Each generated file of another repository that this repository states
    /// it holds, from the top-level `delivered:` block, and empty where there
    /// is none (#2557). It is not a source of the lock. See
    /// [`crate::delivered`].
    pub delivered: Vec<crate::delivered::Delivered>,
}

/// The top-level key of the consumer declaration that states the engine range.
pub const ENGINE: &str = "engine";

/// The top-level key of the consumer declaration that states the build label.
pub const ENGINE_LABEL: &str = "engine_label";

/// The key of the consumer declaration that states where the pinned package is.
pub const LOCATION: &str = "taxonomy.location";

/// The key of the declaration that states the corpus namespace (HW-DR-0025).
pub const NAMESPACE: &str = "corpus.namespace";

/// The file that carries it.
pub const CONSUMER: &str = ".headwater/taxonomy.yml";

/// The range of a top-level `engine:` line written without quotes and opening
/// with `>`, the one way an adopter writes the line that YAML refuses.
///
/// `<` and `=` open a plain scalar and load, so only `>` needs this. A
/// declaration that does not load for that reason keeps the loader's refusal,
/// and this answers `None` for it. It opens a regular file alone: the loader
/// refuses a named pipe there without opening it, and a read here would wait
/// on the pipe for a writer that never comes.
fn unquoted_engine_range(path: &Path) -> Option<String> {
    if !std::fs::metadata(path).ok()?.is_file() {
        return None;
    }
    let text = std::fs::read_to_string(path).ok()?;
    // The loader reads past one byte order mark at byte 0, so this reads the
    // same first line (#1755).
    let text = text.strip_prefix('\u{feff}').unwrap_or(&text);
    let value = text
        .lines()
        .find_map(|line| line.strip_prefix(ENGINE)?.strip_prefix(':'))?
        .trim();
    // A comment opens at a `#` that follows a blank.
    let comment = value
        .char_indices()
        .find(|&(at, character)| character == '#' && value[..at].ends_with([' ', '\t']))
        .map(|(at, _)| at);
    let value = match comment {
        Some(at) => value[..at].trim_end(),
        None => value,
    };
    let rest = value.strip_prefix('>')?;
    // A header alone, such as `>`, `>-` or `>2+`, opens a folded block that
    // loads, so a file that fails with one fails for another reason.
    (!is_block_header(rest)).then(|| value.to_string())
}

/// Whether the text after a `>` is the rest of a YAML block scalar header: an
/// optional indentation digit and an optional chomping sign, in either order.
fn is_block_header(rest: &str) -> bool {
    let mut digit = false;
    let mut sign = false;
    for character in rest.chars() {
        match character {
            '1'..='9' if !digit => digit = true,
            '+' | '-' if !sign => sign = true,
            _ => return false,
        }
    }
    true
}

/// The `location` key of the `taxonomy:` block, or why its value is not one
/// this engine takes.
///
/// No refusal repeats the value, because a location can carry a password and
/// a refusal goes to a CI log. Whether a plain `http://` URL reaches this
/// machine alone is not judged here: `headwater-fetch` holds that rule for
/// each hop, and this crate cannot reach it (HW-DR-0075).
fn location(taxonomy: &Mapping) -> Result<Option<String>, String> {
    let Some(node) = taxonomy.get("location") else {
        return Ok(None);
    };
    let refused = |why: &str| {
        Err(format!(
            "`{LOCATION}` is one `https://` URL of the published artifact zip, and this value {why}"
        ))
    };
    let Some(scalar) = node.value.as_scalar() else {
        return refused("is not one value");
    };
    let written = scalar.text.as_str();
    if written
        .chars()
        .any(|character| character.is_whitespace() || character.is_control())
    {
        return refused("holds a space or a control character");
    }
    let rest = match written.split_once("://") {
        Some((scheme, rest))
            if scheme.eq_ignore_ascii_case("https") || scheme.eq_ignore_ascii_case("http") =>
        {
            rest
        }
        _ => return refused("does not begin with `https://`"),
    };
    let authority = rest.split(['/', '?', '#']).next().unwrap_or(rest);
    if authority.contains('@') {
        return refused(
            "holds user information before the host. Remove it, because the declaration is \
             committed and each reader of the repository can read it",
        );
    }
    if authority.is_empty() || authority.starts_with(':') {
        return refused("names no host");
    }
    Ok(Some(written.to_string()))
}

/// The `namespace` key of the `corpus:` block, or why its value is not one
/// this engine takes.
///
/// The declaration passes no meta-schema, so this holds the value to the type
/// the meta-schema gives the same key in an overlay, and to the refusal of the
/// empty string that [`crate::namespace::corpus`] holds there.
fn namespace(corpus: &Mapping) -> Result<Option<Spanned<Scalar>>, String> {
    let Some(node) = corpus.get("namespace") else {
        return Ok(None);
    };
    let why = match node.value.as_scalar() {
        Some(scalar) if !headwater_meta::ScalarType::String.admits(scalar) => "is missing",
        Some(scalar) if scalar.text.is_empty() => "is the empty string, which names nobody",
        Some(scalar) => return Ok(Some(Spanned::new(scalar.clone(), node.span))),
        None => "is a list or a mapping",
    };
    Err(format!(
        "`{NAMESPACE}` is one value, the prefix of this corpus's own document numbers, as in \
         `namespace: ACME`, and this value {why}. Write the prefix, or remove the line"
    ))
}

/// Why a value that is not one scalar does not fit, in the refusals below.
const NOT_ONE_VALUE: &str = "is a list or a mapping";

/// One value of the `taxonomy:` block, or the refusal of a list or a mapping.
///
/// `takes` says what `key` takes, for the message. [`text`] reads a list or a
/// mapping as an absent key, and an absent pin is a declaration
/// that resolves, so a pin written as a list held its package to nothing and
/// no command said so (#2730). The message never repeats the value.
fn one_value(taxonomy: &Mapping, key: &str, takes: &str) -> Result<Option<String>, String> {
    match taxonomy.get(key) {
        Some(node) if node.value.as_scalar().is_none() => Err(format!(
            "`taxonomy.{key}` takes {takes}, and this value {NOT_ONE_VALUE}"
        )),
        _ => Ok(text(taxonomy, key)),
    }
}

/// The `overlay` key of the `taxonomy:` block: the path of a file, or a
/// mapping, which is the operations themselves. The meta-schema holds the
/// mapping as it holds a file, so no key of it is read here.
fn overlay(taxonomy: &Mapping) -> Result<Option<Overlay>, String> {
    match taxonomy.get("overlay") {
        Some(node) if node.value.as_map().is_some() => Ok(Some(Overlay::Block(node.clone()))),
        Some(node) if node.value.as_seq().is_some() => Err(
            "`taxonomy.overlay` takes the path of one overlay file, as in `overlay: \
             .headwater/overlay.yml`, or a mapping of overlay operations, and this value is a \
             list. Write the path, or write each operation under its key, as in `add:`"
                .to_string(),
        ),
        _ => Ok(text(taxonomy, "overlay").map(Overlay::File)),
    }
}

/// The build label that the top-level `engine_label` key states.
///
/// Each value that no build can carry is refused, a key with no value
/// included, because a label read as no label is a dropped claim and a strict
/// run would then pass on any build. The message does not repeat the value.
fn engine_label(map: &Mapping) -> Result<Option<String>, String> {
    let Some(node) = map.get(ENGINE_LABEL) else {
        return Ok(None);
    };
    match node.value.as_scalar() {
        Some(scalar)
            if !headwater_yaml::core_schema::as_null(scalar)
                && release::is_build_label(&scalar.text) =>
        {
            Ok(Some(scalar.text.clone()))
        }
        _ => Err(format!(
            "`{ENGINE_LABEL}` is one label on one line, such as `{ENGINE_LABEL}: acme-r3`, and \
             this value is not one. A label is 1 to 64 characters, and each one is an ASCII \
             letter, a digit, `-` or `.`"
        )),
    }
}

/// The items of the list at `key`, none where the key is absent, or the
/// refusal of a value that is not a list.
///
/// `named` is the full name of the key and `takes` says what it takes, for the
/// message. An empty list is a list. A bare key is not one: the loader reads
/// it as a null, and the message does not print the `~` that nobody wrote.
fn list<'a>(
    block: &'a Mapping,
    key: &str,
    named: &str,
    takes: &str,
) -> Result<&'a [Spanned<Value>], String> {
    let Some(node) = block.get(key) else {
        return Ok(&[]);
    };
    if let Some(items) = node.value.as_seq() {
        return Ok(items);
    }
    let missing = node
        .value
        .as_scalar()
        .is_some_and(|scalar| !headwater_meta::ScalarType::String.admits(scalar));
    let why = if missing {
        "is missing"
    } else {
        "is not a list"
    };
    Err(format!(
        "`{named}` takes {takes}, and this value {why}. Write the list, or remove the line"
    ))
}

/// The `bundles` key of the `taxonomy:` block, or why its value is not a list
/// of names. An item that is not one value is refused and never dropped.
fn bundles(taxonomy: &Mapping) -> Result<Vec<String>, String> {
    const TAKES: &str = "a list of bundle names, as in `bundles: [design-spec]`";
    list(taxonomy, "bundles", "taxonomy.bundles", TAKES)?
        .iter()
        .map(|item| match item.value.as_scalar() {
            Some(scalar) => Ok(scalar.text.clone()),
            None => Err(format!(
                "`taxonomy.bundles` takes {TAKES}, and this list holds an item that \
                 {NOT_ONE_VALUE}"
            )),
        })
        .collect()
}

/// Read the consumer declaration of a repository.
pub fn consumer(root: &Path) -> Result<Consumer, Vec<ResolveError>> {
    // A refusal repeats a value of the declaration, so each one prints a
    // control character as visible text (HW-DR-0132).
    let refusal = |source: &str, message: &str| refusal(source, &headwater_paint::visible(message));
    let path = root.join(CONSUMER);
    let loaded = match crate::source::load(&path) {
        Ok(loaded) => loaded,
        Err(errors) => {
            return Err(match unquoted_engine_range(&path) {
                Some(range) => refusal(
                    CONSUMER,
                    &format!(
                        "`{ENGINE}` states its range unquoted, and YAML reads an unquoted `>` as \
                         the start of a folded block, so the file does not load; write the range \
                         in quotes, `{ENGINE}: \"{range}\"`"
                    ),
                ),
                None => errors,
            });
        }
    };
    let name = CONSUMER;
    let map = loaded
        .value
        .as_map()
        .ok_or_else(|| refusal(name, "the consumer declaration is not a mapping"))?;

    let taxonomy = map
        .get("taxonomy")
        .and_then(|node| node.value.as_map())
        .ok_or_else(|| refusal(name, "no `taxonomy` block, so nothing says what this takes"))?;

    let package = text(taxonomy, "package")
        .ok_or_else(|| refusal(name, "`taxonomy.package` names the package this takes"))?;
    let version = text(taxonomy, "version")
        .ok_or_else(|| refusal(name, "`taxonomy.version` pins the version this takes"))?;

    let bundles = bundles(taxonomy).map_err(|why| refusal(name, &why))?;
    let digest = one_value(
        taxonomy,
        "digest",
        "one `sha256:` digest, the pin of the package",
    )
    .map_err(|why| refusal(name, &why))?;
    let overlay = overlay(taxonomy).map_err(|why| refusal(name, &why))?;

    let location = location(taxonomy).map_err(|why| refusal(name, &why))?;

    let corpus = map
        .get("corpus")
        .and_then(|node| node.value.as_map())
        .ok_or_else(|| refusal(name, "no `corpus` block, so nothing says what to walk"))?;
    // `taxonomy resolve` and `check` both read the roots here, and the census
    // joins each one to the repository root and walks it. One that is absolute
    // or climbs out would walk a directory outside the repository (#1967), and
    // two that overlap would walk one file twice (#2105). [`crate::roots`]
    // holds every refusal, and returns each root in its normal form (#2528).
    //
    // The census walks a corpus root wherever it leads, so a root that is
    // clean as written and passes through a symbolic link out of the
    // repository would walk, and `new` would write, outside it (HW-DR-0141).
    // That refusal needs the repository on disk, so it is asked from here,
    // with the root as written.
    let crate::roots::Read {
        paths: corpus_roots,
        ids: corpus_root_ids,
    } = crate::roots::read(corpus, |corpus_root| {
        crate::containment::leads_out(root, corpus_root).map(|found| found.reason())
    })
    .map_err(|why| refusal(name, &why))?;

    let namespace = namespace(corpus).map_err(|why| refusal(name, &why))?;
    // Held and not refused: a repository whose taxonomy names no tool passes
    // with any value here, as it did before a resolve read the line.
    let harness = crate::tool::stated(map);

    // The sites are read after the roots, because a site is refused where it
    // lies outside every root, and each one is judged through its symbolic
    // links as a root is (HW-DR-0141, HW-DR-0179).
    let sites = crate::sites::read(corpus, &corpus_roots).map_err(|why| refusal(name, &why))?;
    for site in &sites {
        if let Some(found) = crate::containment::leads_out(root, &site.written) {
            return Err(refusal(
                name,
                &format!(
                    "`{}` names the root `{}`, {}",
                    crate::sites::SITES,
                    site.written,
                    found.reason()
                ),
            ));
        }
    }

    let mut exclusions = Vec::new();
    for (index, item) in list(
        corpus,
        "exclude",
        "corpus.exclude",
        "a list of exclusions, each with a `path` and a `reason`",
    )
    .map_err(|why| refusal(name, &why))?
    .iter()
    .enumerate()
    {
        let at = format!("`corpus.exclude[{index}]`");
        let Some(entry) = item.value.as_map() else {
            return Err(refusal(
                name,
                &format!("{at}: an exclusion is a mapping, with a `path` and a `reason`"),
            ));
        };
        let half = |key, is| {
            nonblank(entry, key).ok_or_else(|| {
                refusal(
                    name,
                    &format!(
                        "{at}: {is}, and its `{key}` is missing, has no text, or is a list or a \
                         mapping. Write the text, or remove the entry"
                    ),
                )
            })
        };
        let path = half("path", "an exclusion names a path")?;
        let reason = half("reason", "an exclusion states a reason")?;
        exclusions.push((path, reason));
    }

    // A present key whose value is not one scalar is refused, for the reason an
    // unreadable range is: a list or a mapping read as no range is a dropped
    // claim, and a gate would then pass on any engine.
    let engine = match map.get(ENGINE) {
        None => None,
        Some(node) => match node.value.as_scalar() {
            Some(scalar) => Some(scalar.text.clone()),
            None => {
                return Err(refusal(
                    name,
                    "`engine` is one range on one line, such as `engine: \">=0.5 <0.6\"`, \
                     and this value is not one",
                ));
            }
        },
    };
    if let Some(range) = &engine {
        if let Err(why) = release::readable(range) {
            return Err(refusal(
                name,
                &format!("`engine: \"{range}\"` is not a range this engine reads: {why}"),
            ));
        }
        // The range held for every build of the version, and the corpus
        // believed that it named one (#2734).
        if let Some(why) = build_in("engine", range) {
            return Err(refusal(
                name,
                &format!(
                    "{why}, and state the label of the build on a line of its own, as in \
                     `{ENGINE_LABEL}: acme-r3`"
                ),
            ));
        }
    }
    let engine_label = engine_label(map).map_err(|why| refusal(name, &why))?;

    let descriptor_committed =
        crate::descriptor::committed(map).map_err(|why| refusal(name, &why))?;
    // Whether the package is installed is read here and refused by `generate`,
    // because `taxonomy vendor` reads this declaration before it installs one.
    let delivered = crate::delivered::stated(map)
        .map_err(|why| refusal(name, &why))?
        .into_iter()
        .map(|entry| crate::delivered::Delivered {
            installed: installed(root, &entry.by),
            ..entry
        })
        .collect();

    Ok(Consumer {
        package,
        version,
        bundles,
        digest,
        location,
        overlay,
        corpus_roots,
        corpus_root_ids,
        namespace,
        harness,
        exclusions,
        sites,
        engine,
        engine_label,
        descriptor_committed,
        delivered,
    })
}

impl Consumer {
    /// The corpus roots with the identifier of each one, where the declaration
    /// gives identifiers.
    #[must_use]
    pub fn roots(&self) -> crate::roots::Named<'_> {
        crate::roots::Named {
            paths: &self.corpus_roots,
            ids: &self.corpus_root_ids,
        }
    }
}

/// The base package and every overlay the consumer selected, in application
/// order: the package, then each selected bundle, then the adopter overlay.
///
/// The order is a formality and the confluence check is what makes it one. It
/// is fixed anyway, so that two runs of one resolution produce one lock.
pub fn sources(root: &Path, consumer: &Consumer) -> Result<Vec<Source>, Vec<ResolveError>> {
    let (directory, manifest) = find(root, &consumer.package)?;

    // The package is held to itself before it is held to the pin, and the order
    // is the whole point. A package that states two versions of itself is
    // malformed whichever number a consumer wrote down, so a comparison against
    // the consumer's pin cannot be what decides it: pinning the manifest number
    // hid the disagreement completely and pinning the other one reported it as
    // a wrong pin. See [`agrees`].
    let (base, contents) = base(root, &directory, &manifest, &consumer.package)?;

    // The corpus states the engine it asks for and the package states the
    // engine it needs. When no version is inside both, no engine can resolve
    // the pair, and the refusal names both ranges.
    if let (Some(asked), Some(needed)) = (&consumer.engine, text(&manifest, REQUIRES_ENGINE)) {
        match release::overlap(asked, &needed) {
            Ok(true) => {}
            Ok(false) => {
                return Err(refusal(
                    CONSUMER,
                    &format!(
                        "this corpus asks for engine {asked:?}, and {} needs engine {needed:?}; no engine is in both",
                        consumer.package
                    ),
                ));
            }
            Err(why) => return Err(refusal(CONSUMER, &why)),
        }
    }

    let declared = text(&manifest, "version").unwrap_or_default();
    if declared != consumer.version {
        let mut said = format!(
            "this takes {} {}, and the package here is {declared}",
            consumer.package, consumer.version
        );
        // The placeholder is the one value no publisher writes, so the
        // refusal says who wrote it and names the value to write (#2391).
        if consumer.version == crate::first_run::PLACEHOLDER_VERSION {
            said.push_str(&format!(
                ". `headwater init` wrote {} as a placeholder until a package was installed. \
                 Write `version: {declared}` under `taxonomy:` in {CONSUMER}",
                crate::first_run::PLACEHOLDER_VERSION
            ));
        }
        return Err(refusal(CONSUMER, &said));
    }

    selected(root, &directory, &contents, consumer, base)
}

/// The same sources, out of a package directory the caller already holds.
///
/// [`sources`] finds the package by the name the consumer pinned and holds it
/// to the version the consumer pinned. A comparison of two versions needs the
/// second half of that dropped and nothing else: the artifact under comparison
/// is by definition not the version this repository takes, and the overlays it
/// is resolved under are this repository's own. So the pin comparison lives in
/// the caller above and every other step is in [`base`] and [`selected`], in one
/// copy. A second reader of a `contents` block would be a second answer to
/// "what does this package ship", and the two could then disagree about a
/// bundle path.
///
/// The version a package declares of *itself*, twice, is a different question,
/// and it is not dropped here. An artifact whose two files disagree is refused
/// on this path as well, which is what puts `taxonomy diff` and
/// `taxonomy migrate` behind the same refusal as a resolve. See [`agrees`].
pub fn sources_at(
    root: &Path,
    directory: &Path,
    manifest: &Mapping,
    consumer: &Consumer,
) -> Result<Vec<Source>, Vec<ResolveError>> {
    let (base, contents) = base(root, directory, manifest, &consumer.package)?;
    selected(root, directory, &contents, consumer, base)
}

/// The package's own taxonomy source, and the `contents` block it was found
/// through.
///
/// Everything here is a question about the package alone, so nothing in it
/// reads the consumer beyond the name a message calls the package by. The
/// caller then asks the questions about the pairing: which version this
/// repository pinned, and which bundles it selected.
fn base(
    root: &Path,
    directory: &Path,
    manifest: &Mapping,
    package: &str,
) -> Result<(Source, Mapping), Vec<ResolveError>> {
    // The engine range the package declares, checked before a single source is
    // read. A package that needs a later engine resolves into a taxonomy this
    // engine reads with whatever it does not understand dropped, and that is a
    // lock nobody can reproduce. The refusal names both numbers.
    if let Err(refused) = release::engine_range(package, text(manifest, REQUIRES_ENGINE).as_deref())
    {
        return Err(release::as_error(&manifest_name(root, directory), &refused));
    }

    let contents = contents_of(manifest);
    let source = taxonomy_source(root, directory, &contents)?;
    agrees(&manifest_name(root, directory), manifest, &source)?;
    Ok((source, contents))
}

/// The taxonomy source a manifest's `contents.taxonomy` points at.
fn taxonomy_source(
    root: &Path,
    directory: &Path,
    contents: &Mapping,
) -> Result<Source, Vec<ResolveError>> {
    let declared = text(contents, one_file::TAXONOMY);
    if declared.is_some_and(|declared| one_file::names_the_manifest(&declared)) {
        return taxonomy_block(root, directory);
    }
    let taxonomy = directory.join(text(contents, "taxonomy").unwrap_or_default());
    Source::read(&taxonomy, &display(root, &taxonomy), Role::Taxonomy)
}

/// The taxonomy source of a one-file package: the `taxonomy:` block of its
/// manifest (HW-DR-0194).
///
/// The text stays the whole file, so the lock records the manifest under its
/// own path with a digest of that file, and a span is a position in it.
fn taxonomy_block(root: &Path, directory: &Path) -> Result<Source, Vec<ResolveError>> {
    let name = manifest_name(root, directory);
    let block = one_file::TAXONOMY;
    if one_file::has_a_record_file(directory) {
        return Err(refusal(
            &name,
            &format!(
                "`contents.{block}` names this manifest, and the package also holds a {}. A \
                 package whose manifest holds the taxonomy holds its release record in the \
                 manifest too. Remove that file, or name a taxonomy file",
                release::RECORD
            ),
        ));
    }
    let mut source = Source::read(&directory.join(MANIFEST), &name, Role::Taxonomy)?;
    let Some(node) = source.root.value.as_map().and_then(|map| map.get(block)) else {
        return Err(refusal(
            &name,
            &format!(
                "`contents.{block}` names this manifest, and the manifest holds no top-level \
                 `{block}:` block. Write the taxonomy under that key, or name a taxonomy file"
            ),
        ));
    };
    source.root = node.clone();
    Ok(source)
}

/// The `contents` block of a manifest, empty where it declares none.
pub(crate) fn contents_of(manifest: &Mapping) -> Mapping {
    manifest
        .get("contents")
        .and_then(|node| node.value.as_map())
        .cloned()
        .unwrap_or_default()
}

/// The top-level entries of a package directory that its manifest names under
/// `contents`, sorted and each once.
///
/// This is the first segment of every `contents` scalar that lands inside the
/// package, so `assemblies/` gives `assemblies` and `bundles/one` gives
/// `bundles`. A value that climbs out of the package, such as the authored
/// `bundles: ../../docs/taxonomies`, and an absolute path give nothing. A
/// top-level file such as `taxonomy.yml` gives its own name, because a scalar
/// alone does not say whether it names a file or a directory: a published
/// artifact writes `bundles: bundles` for a directory. `taxonomy validate`
/// reads this to tell the taxonomy's own directories from a tree (#1103). It
/// goes through [`contents_of`] and [`member_path`], so it is no second reader
/// of a `contents` block.
pub fn content_roots(manifest: &Mapping) -> Vec<String> {
    let mut roots: Vec<String> = contents_of(manifest)
        .iter()
        .filter_map(|entry| entry.value.value.as_scalar())
        .map(|scalar| scalar.text.as_str())
        .filter(|declared| !declared.starts_with('/') && !Path::new(declared).is_absolute())
        .filter_map(member_path)
        .filter_map(|member| member.split('/').next().map(str::to_owned))
        .collect();
    roots.sort();
    roots.dedup();
    roots
}

/// A package declares what it is twice — its name and its version — and this is
/// the only thing that holds either pair together.
///
/// [Distribution and federation](../../../../docs/spec/distribution-and-federation.md#publishing)
/// gives the manifest a `package` key and a `version` key, and the meta-schema
/// requires a `taxonomy` and a `version` at the root of a taxonomy source. The
/// split above says why the two files are two files, and it left both of those
/// values declared in both of them. Nothing compared the versions until
/// [#212](https://github.com/headwater-ai/headwater/issues/212) and nothing
/// compared the names until
/// [#267](https://github.com/headwater-ai/headwater/issues/267), so a package
/// could ship with either pair apart and pass every gate this repository runs.
///
/// **The manifest decides, and this is what makes that statement true.** Every
/// consumer-facing reader takes the manifest value. For the version that is the
/// pin comparison in [`sources`], [`find_version`], and the release record that
/// `taxonomy diff` reads a version out of. For the name it is [`find`], the
/// release record's `package` field, the vendor target directory derived from
/// it, and the corpus descriptor a served host publishes. The meta-schema had
/// already ruled this half in a comment: `package` is a reserved reference root,
/// no taxonomy may declare a block with that name, and it is the manifest that
/// names the package. The taxonomy source's copies reach the lock, where the
/// `taxonomy` block sits beside the `package` block — so before this the
/// committed lock could state two names of one taxonomy, or two versions of it,
/// in two of its own blocks. Rather than pick a winner and leave the loser
/// writable, each pair is required to agree.
///
/// **The refusals cannot be one refusal.** Both version keys are called
/// `version`, so that message says the word once. The name keys are two
/// different keys, `package:` in the manifest and `taxonomy:` in the source, so
/// its message names each key beside its value. A message that named the value
/// alone would send a reader looking for a `package:` key in the taxonomy source
/// that the meta-schema forbids.
///
/// **The name is compared before the version**, because a package that is not
/// the package you asked for makes the question of its version moot. Where both
/// disagree both are reported, so a second run does not have to discover the
/// second one.
///
/// Whether a taxonomy source should carry a version at all is a meta-schema
/// question, and #212 does not answer it. This holds the declarations that
/// exist to each other and rules on neither.
fn agrees(manifest: &str, declaration: &Mapping, source: &Source) -> Result<(), Vec<ResolveError>> {
    let Some(root) = source.root.value.as_map() else {
        // Not a mapping, so it declares nothing at all. `validate` refuses it
        // against the meta-schema with a message about its shape, which is the
        // finding a reader needs rather than one about a missing key.
        return Ok(());
    };
    let mut refused = Vec::new();
    // A one-file package has both declarations in one file, so the file name
    // alone does not say which of the two a message means.
    let called = match source.name == manifest {
        true => format!("the `{}:` block of {manifest}", one_file::TAXONOMY),
        false => source.name.clone(),
    };

    let named = text(declaration, "package");
    let carries = text(root, "taxonomy");
    match (named.as_deref(), carries.as_deref()) {
        (Some(a), Some(b)) if a == b => {}
        (Some(a), Some(b)) => refused.extend(refusal(
            manifest,
            &format!(
                "this declares `package: {a}` and the taxonomy source it names, {called}, declares \
                 `taxonomy: {b}`. One package states two names of itself, and each of them \
                 is what some reader downstream takes the package to be"
            ),
        )),
        (declaration_value, source_value) => refused.extend(absent(
            manifest,
            &called,
            "name",
            "package",
            declaration_value,
            "taxonomy",
            source_value,
        )),
    }

    let declared = text(declaration, "version");
    let carried = text(root, "version");
    match (declared.as_deref(), carried.as_deref()) {
        (Some(a), Some(b)) if a == b => {}
        (Some(a), Some(b)) => refused.extend(refusal(
            manifest,
            &format!(
                "this declares version `{a}` and the taxonomy source it names, {called}, \
                 declares `{b}`. One package states two versions of itself, and each of \
                 them is what some reader downstream takes the package to be"
            ),
        )),
        (declaration_value, source_value) => refused.extend(absent(
            manifest,
            &called,
            "version",
            "version",
            declaration_value,
            "version",
            source_value,
        )),
    }

    if refused.is_empty() {
        return Ok(());
    }
    Err(refused)
}

/// The absent-adjacent half of [`agrees`]'s comparison: one side of the pair
/// is missing its key entirely, or both sides are. [`agrees`] itself peels off
/// the case where both sides are present — equal or different — before falling
/// through to this, so a call here only ever sees at least one `None`.
///
/// A key can be missing from a mapping entirely, or present with an empty or
/// blank value; `text` already collapses "present but blank" (a YAML null,
/// stored as the literal text `~`) and "present, explicit empty string" into
/// ordinary `Some` values, so `None` here means only one thing: the key is
/// absent. That distinction is what separates a message about a missing line
/// from a message about a blank one.
///
/// `subject` names what is being compared ("name" or "version") for the
/// both-absent message. `declaration_key`/`source_key` name the two keys —
/// distinct for the name pair (`package` vs `taxonomy`), identical for the
/// version pair (`version` vs `version`) — so the same wording serves both
/// callers.
fn absent(
    manifest: &str,
    source_name: &str,
    subject: &str,
    declaration_key: &str,
    declaration_value: Option<&str>,
    source_key: &str,
    source_value: Option<&str>,
) -> Vec<ResolveError> {
    match (declaration_value, source_value) {
        (None, None) => refusal(
            manifest,
            &format!(
                "this declares no `{declaration_key}` key, and the taxonomy source it names, \
                 {source_name}, declares no `{source_key}` key either. A package must state its \
                 own {subject} in at least one of the two, and this one states it in neither"
            ),
        ),
        (None, Some(b)) => refusal(
            manifest,
            &format!(
                "this declares no `{declaration_key}` key, and the taxonomy source it names, \
                 {source_name}, declares `{source_key}: {b}`. The {subject} is present in \
                 {source_name} and absent from this manifest — one of the two lines is \
                 missing, not blank"
            ),
        ),
        (Some(a), None) => refusal(
            manifest,
            &format!(
                "this declares `{declaration_key}: {a}` and the taxonomy source it names, \
                 {source_name}, declares no `{source_key}` key. The {subject} is present in \
                 this manifest and absent from {source_name} — one of the two lines is \
                 missing, not blank"
            ),
        ),
        (Some(_), Some(_)) => {
            unreachable!("agrees peels off the both-present case before calling absent")
        }
    }
}

/// The bundles the consumer selected and the overlay it declares, on top of the
/// package's own source.
///
/// The bundles go in name order, whatever order the declaration lists them in.
/// The order of `bundles:` is not part of a lock's identity (owner ruling of
/// 2026-09-30 on [#1432](https://github.com/headwater-ai/headwater/issues/1432)):
/// two orders of one selection write one lock, byte for byte. The dependency
/// order then moves a bundle after every bundle its `requires` names, and it
/// keeps this order among bundles that are ready together. `consumer.bundles`
/// stays as written, so every refusal still quotes the declaration.
fn selected(
    root: &Path,
    directory: &Path,
    contents: &Mapping,
    consumer: &Consumer,
    base: Source,
) -> Result<Vec<Source>, Vec<ResolveError>> {
    let mut out = vec![base];

    if !consumer.bundles.is_empty() {
        let bundles = text(contents, "bundles").ok_or_else(|| {
            refusal(
                CONSUMER,
                &format!(
                    "this selects {} bundles and {} ships none",
                    consumer.bundles.len(),
                    consumer.package
                ),
            )
        })?;
        let mut names: Vec<&String> = consumer.bundles.iter().collect();
        names.sort();
        for name in names {
            let path = directory.join(&bundles).join(name).join("bundle.yml");
            out.push(Source::read(&path, &display(root, &path), Role::Overlay)?.selected_as(name));
        }
    }

    if let Some(overlay) = &consumer.overlay {
        // A declared file that is gone stays refused, because every override
        // it held would otherwise drop out of the lock with no message.
        if let Overlay::File(file) = overlay {
            if matches!(root.join(file).try_exists(), Ok(false)) {
                return Err(refusal(
                    CONSUMER,
                    &format!(
                        "`taxonomy.overlay` names `{}`, and that file is not there. Restore \
                         the file, or remove the `overlay:` line if this corpus has no overlay",
                        headwater_paint::visible(file)
                    ),
                ));
            }
        }
        out.push(overlay.source(root)?.adopter());
    }

    Ok(out)
}

/// The base and every bundle the package ships, in name order: the maximal
/// selection a consumer could make.
///
/// This is not any consumer's taxonomy and it is not meant to be. It is the most
/// the artifact can hold, and it is what a payload target is held against: a
/// value some selection can hold is a value this artifact can hold.
/// [The taxonomy model](../../../../docs/spec/taxonomy-model.md#customization-by-composition)
/// is what makes it a taxonomy at all — a bundle is add-only, so any subset of
/// them that is closed under `requires` resolves, and the maximal subset is
/// closed under every declared dependency. That last clause is the reason this
/// is one set rather than a loop over the bundles one at a time: a bundle may
/// write into a bundle it names in `requires` ([Q67](../../../../docs/decisions/0095-q67-one-library-entry-may-address-the-keys-of-an-entry-it-names-in-requires-and-confluence-holds-over-the-dependency-order.md)),
/// and `decision-record` requires `evidence-and-obligation`, so base plus that
/// one bundle is not a configuration any consumer can hold.
///
/// Each bundle is named by its directory, which is the name a consumer would
/// select it by. The order is the sorted directory name, with each bundle after
/// every bundle it names in `requires`, and it is a formality: the confluence
/// check certifies that every order that respects `requires` yields one
/// taxonomy, and the `founded` record that does depend on order is discarded
/// by the one caller.
///
/// A directory under the bundle root that holds no `bundle.yml` is skipped
/// rather than refused. It is a bundle no consumer can select, which is a
/// publish-time question this path does not own, and a refusal here would fire
/// only where a migration payload happens to exist. `bundles/README.md`, a
/// regular file this repository's own bundle root carries, is skipped by the
/// same rule.
fn shipped(
    root: &Path,
    directory: &Path,
    contents: &Mapping,
    base: Source,
) -> Result<Vec<Source>, Vec<ResolveError>> {
    let mut out = vec![base];

    let Some((at, names)) = bundle_names(root, directory, contents)? else {
        return Ok(out);
    };
    for name in names {
        let path = at.join(&name).join("bundle.yml");
        let source = Source::read(&path, &display(root, &path), Role::Overlay)?;
        out.push(match name.to_str() {
            Some(bundle) => source.selected_as(bundle),
            None => source,
        });
    }
    Ok(out)
}

/// The bundle root a `contents` block names, and every bundle under it, in name
/// order.
///
/// `None` where the block names no bundle root, which is a package that ships
/// no bundles and is not an error anywhere.
///
/// [`shipped`] is one caller and [`crate::selection`] is the other, and they
/// share this rather than each reading `contents.bundles` for themselves. Two
/// functions enumerating one declaration differently is
/// [#581](https://github.com/headwater-ai/headwater/issues/581), which is live
/// in this crate as this is written.
pub(crate) fn bundle_names(
    root: &Path,
    directory: &Path,
    contents: &Mapping,
) -> Result<Option<(PathBuf, Vec<std::ffi::OsString>)>, Vec<ResolveError>> {
    let Some(bundles) = text(contents, "bundles") else {
        return Ok(None);
    };
    let at = directory.join(&bundles);
    let mut names: Vec<std::ffi::OsString> = std::fs::read_dir(&at)
        .map_err(|error| {
            refusal(
                &manifest_name(root, directory),
                &format!(
                    "`contents.bundles` names `{bundles}`, and there is no directory to read \
                     there: {error}"
                ),
            )
        })?
        .filter_map(|entry| entry.ok())
        .filter(|entry| at.join(entry.file_name()).join("bundle.yml").is_file())
        .map(|entry| entry.file_name())
        .collect();
    names.sort();
    Ok(Some((at, names)))
}

/// The base with every bundle the package ships, resolved.
///
/// [`shipped`] builds the source list and this resolves it. One resolution per
/// publish, held by [`publish_at`] and read by both [`crate::template::holds`]
/// and [`migrations`]. It is what
/// [#387](https://github.com/headwater-ai/headwater/issues/387) asked for:
/// [distribution and federation](../../../../docs/spec/distribution-and-federation.md) states the confluence guarantee for every release, so a package whose
/// bundles collide is refused whether or not it carries a migration payload.
///
/// The prefix on a refusal says which question reached it, because the only
/// failures a maximal selection can take are `NotConfluent`, `AddCollides` and
/// `RequiresCycle`, and none of them names the reason it was asked.
fn maximal_from(
    root: &Path,
    directory: &Path,
    name: &str,
    contents: &Mapping,
    base: Source,
) -> Result<crate::Resolution, Vec<ResolveError>> {
    crate::resolve(&shipped(root, directory, contents, base)?).map_err(|errors| {
        let mut out = refusal(
            name,
            "this package is published with every bundle it ships, and that set does not resolve:",
        );
        out.extend(errors);
        out
    })
}

/// Refuse a publish whose taxonomy reads a name nothing in it declares.
///
/// [`crate::rules::referential`] is the rule and this is the sentence a
/// publisher gets in front of it. The findings themselves are the consumer's
/// own, rendered by the consumer's own code, so the two verbs report one defect
/// in one wording — which is what
/// [#582](https://github.com/headwater-ai/headwater/issues/582) means by "the
/// same check". `said` is what the publish was published *as*, because the two
/// paths ship two different selections and the remedy differs: a plain publish
/// ships every bundle, and a recipe ships the list it names.
///
/// The count is stated because the findings are addresses and the names are
/// fewer: seven addresses can read four names, and a publisher who is not told
/// the denominator reads seven problems where there are four.
fn dangles(at: &str, taxonomy: &Mapping, said: &str) -> Result<(), Vec<ResolveError>> {
    let found = crate::rules::referential(taxonomy);
    if found.is_empty() {
        return Ok(());
    }
    let names: std::collections::BTreeSet<String> = crate::rules::dangling(taxonomy)
        .into_iter()
        .map(|one| one.name)
        .collect();
    let counted = if names.len() == 1 {
        "one name".to_string()
    } else {
        format!("{} names", names.len())
    };
    let mut out = refusal(
        at,
        &format!(
            "{said} {counted} nothing declares. A consumer of this artifact is refused at \
             `headwater taxonomy resolve`, so it is refused here:"
        ),
    );
    out.extend(found);
    Err(out)
}

/// Every other rule `taxonomy resolve` holds a taxonomy to, over what a publish
/// would ship.
///
/// Until [#2258](https://github.com/headwater-ai/headwater/issues/2258) a
/// publish asked [`dangles`] alone, so a package that resolved, declared every
/// name it read and broke another rule published with exit 0, and the adopter
/// met the refusal at `resolve`. [`crate::rules::publishable`] is the
/// resolver's eighteen rules with the one clause a package cannot answer
/// deferred to its consumer, and its doc comment carries the measurement over
/// the three sets this repository ships.
///
/// It runs after [`dangles`], so a taxonomy that dangles is told the count of
/// names first and is never told the same finding twice: by the time this runs,
/// referential integrity has nothing left to say. The findings are the
/// resolver's own, so the sentence after the lead is the sentence a consumer
/// reads at `resolve`. The count is of rules, because one rule can refuse
/// several addresses.
fn refused_at_resolve(at: &str, taxonomy: &Mapping, said: &str) -> Result<(), Vec<ResolveError>> {
    let found = crate::rules::publishable(taxonomy);
    if found.is_empty() {
        return Ok(());
    }
    let rules: std::collections::BTreeSet<&str> = found
        .iter()
        .filter_map(|one| match &one.kind {
            ResolveErrorKind::Invalid { rule, .. } => Some(*rule),
            _ => None,
        })
        .collect();
    let counted = if rules.len() == 1 {
        "one rule".to_string()
    } else {
        format!("{} rules", rules.len())
    };
    let mut out = refusal(
        at,
        &format!(
            "{said} {counted} that every resolved taxonomy is held to. A consumer of this \
             artifact is refused at `headwater taxonomy resolve`, so it is refused here:"
        ),
    );
    out.extend(found);
    Err(out)
}

/// The same rule over what a flattening publish is about to write.
///
/// It reads the rendered `taxonomy.yml` back rather than asking the upstream
/// resolution, because the rendered bytes are the artifact that reaches the
/// adopter and a verification of a rendered artifact against its source is a
/// verification of the wrong thing. [`crate::flatten::equivalent`] already reads
/// it back the same way, one step earlier, for the same reason.
///
/// The refusal names the recipe file and the selection in it. A flattened
/// artifact declares no bundles, so its consumer has no selection left to get
/// wrong: this is the whole of what referential integrity can say about that
/// artifact, and the publisher is the only party who can act on it.
fn publish_assembly_referential(
    root: &Path,
    recipe: &crate::assembly::Assembly,
    flattened: &crate::flatten::Flattened,
) -> Result<Mapping, Vec<ResolveError>> {
    let at = display(root, &recipe.at);
    let rendered = Source::from_text(&at, Role::Taxonomy, &flattened.taxonomy)?;
    let Some(taxonomy) = rendered.root.value.as_map() else {
        return Err(refusal(
            &at,
            "the flattened taxonomy this recipe produced is not a mapping",
        ));
    };
    dangles(
        &at,
        taxonomy,
        &format!(
            "this recipe selects [{}], and that selection reads",
            recipe.from.bundles.join(", ")
        ),
    )?;
    refused_at_resolve(
        &at,
        taxonomy,
        &format!(
            "this recipe selects [{}], and that selection breaks",
            recipe.from.bundles.join(", ")
        ),
    )?;
    Ok(taxonomy.clone())
}

/// Run a [`Gate`] over the taxonomy a publish would ship, and refuse with each
/// message it returns, attributed to `at`.
///
/// The gate reads the copy that [`crate::rules::publishable`] reads, with each
/// placeholder a consumer fills under its deferred value. Unfilled, `{root}`
/// reads as a pattern with no literal prefix, so every `{root}` shelf would
/// expand `{shelf}` to one empty directory, and a package with two of them
/// under one `{shelf}/README.md` could not be published (#2842).
fn gated(at: &str, taxonomy: &Mapping, gate: Gate<'_>) -> Result<(), Vec<ResolveError>> {
    let (deferred, _) = crate::shelf_path::fill(
        taxonomy.clone(),
        &crate::shelf_path::Placeholders::deferred(),
    )?;
    gate(&deferred).map_err(|messages| {
        messages
            .iter()
            .map(|message| {
                refusal_at(
                    at,
                    &format!("`headwater generate` would refuse this taxonomy: {message}"),
                )
            })
            .collect()
    })
}

/// The same resolution, for a caller that holds a package directory and nothing
/// else.
///
/// [`publish_at`] does not use it: that path has already read the taxonomy
/// source to hold the two version declarations to each other, and reading it a
/// second time is the shape of the defect [`agrees`] exists for. So the rule has
/// one implementation, [`maximal_from`], and this wrapper supplies only the
/// reads a publish had already made.
pub fn maximal(root: &Path, directory: &Path) -> Result<crate::Resolution, Vec<ResolveError>> {
    let manifest = manifest_at(directory)?;
    let contents = contents_of(&manifest);
    let source = taxonomy_source(root, directory, &contents)?;
    maximal_from(
        root,
        directory,
        &manifest_name(root, directory),
        &contents,
        source,
    )
}

/// The adopter's own overlay, read on its own and merged into nothing.
///
/// # Why the bundles are not here
///
/// A migration rewrites the addresses of the file this repository owns, which
/// is the declaration where that holds the operations (#2731). A
/// bundle is package content, and
/// [distribution and federation](../../../../docs/spec/distribution-and-federation.md#waivers)
/// gives the reason a local edit to package content does not survive:
/// `headwater taxonomy vendor` replaces a vendored package directory whole. An
/// address rewritten inside a bundle is lost at the next upgrade, and the
/// publisher of the bundle is who moves it. So the writable set is this one
/// file, and a bundle whose address no longer reaches a declaration is reported
/// by the `addressability` dimension against the publisher instead.
///
/// The source index of every operation is 0, because there is one source.
pub fn adopted(root: &Path, consumer: &Consumer) -> Result<Adopted, Vec<ResolveError>> {
    let Some(declared) = &consumer.overlay else {
        return Ok(Adopted::None);
    };
    let source = declared.source(root)?;
    let operations = operation::read(0, &source.name, &source.root)?;
    Ok(Adopted::Declared {
        at: source.name,
        operations,
    })
}

/// What a repository declares as its own overlay.
///
/// Two arms rather than an [`Option`], because "this repository declares no
/// overlay" and "the overlay it declares holds no operation" are two states a
/// report says different things about, and one of them is a file somebody has
/// to open.
#[derive(Clone, Debug)]
pub enum Adopted {
    Declared {
        /// The file the operations are written in: the path, as the consumer
        /// declaration writes it, or the declaration where it holds them.
        at: String,
        operations: Vec<Operation>,
    },
    /// The consumer declaration names no overlay, so no address of this
    /// repository is a migration subject.
    None,
}

impl Adopted {
    pub fn operations(&self) -> &[Operation] {
        match self {
            Adopted::Declared { operations, .. } => operations,
            Adopted::None => &[],
        }
    }

    /// The file a rewrite would write, where there is one.
    pub fn at(&self) -> Option<&str> {
        match self {
            Adopted::Declared { at, .. } => Some(at),
            Adopted::None => None,
        }
    }
}

/// The version a package on disk declares, or `None` where no package under
/// `.headwater/packages/` carries that name.
///
/// `headwater init` writes a consumer declaration that pins a version, and a
/// version it invented would be refused by `sources` two commands later with a
/// message about a mismatch rather than about the missing package. This is the
/// same lookup, asked early, and it answers `None` rather than an error because
/// a repository with no package vendored is the ordinary state of a repository
/// that has not been bound yet.
pub fn find_version(root: &Path, name: &str) -> Option<String> {
    let (_, manifest) = find(root, name).ok()?;
    text(&manifest, "version")
}

/// The directory a package sits in, and the manifest it declares.
///
/// [`sources`] reads the manifest for the taxonomy and the bundles, and it is
/// not the only reader any more. A conformance rule set is package content that
/// no taxonomy source names, so a caller that reads one needs the directory and
/// the `contents` block without resolving anything. It answers `None` on the
/// same terms [`find_version`] does: a repository with no package installed is
/// the ordinary state of a repository that nothing has bound yet.
pub fn located(root: &Path, name: &str) -> Option<(PathBuf, Mapping)> {
    find(root, name).ok()
}

/// Whether a directory under `.headwater/packages/` holds a manifest that
/// declares the package `name`.
///
/// It is not [`located`], because the refusal of [`find`] reads the consumer
/// declaration for its advice, and [`consumer`] asks this question while it
/// reads that declaration. It writes no refusal, so a manifest that does not
/// read answers for no name, and two directories that declare one name both
/// answer for it.
pub fn installed(root: &Path, name: &str) -> bool {
    let Ok(entries) = std::fs::read_dir(root.join(PACKAGES)) else {
        return false;
    };
    entries
        .filter_map(|entry| entry.ok().map(|entry| entry.path().join(MANIFEST)))
        .filter(|manifest| manifest.is_file())
        .filter_map(|manifest| crate::source::load(&manifest).ok())
        .any(|loaded| {
            loaded
                .value
                .as_map()
                .is_some_and(|map| text(map, "package").as_deref() == Some(name))
        })
}

/// The manifest of a package directory the caller already holds.
///
/// [`find`] locates a package by the name it declares, under `.headwater/packages/`. An
/// artifact somebody fetched is neither: it sits wherever the caller put it and
/// its name is what the comparison is about rather than what finds it. So this
/// is the same read from the other end, and it is the only one this crate
/// exposes that takes a directory.
pub fn manifest_at(directory: &Path) -> Result<Mapping, Vec<ResolveError>> {
    let manifest = directory.join(MANIFEST);
    let loaded = crate::source::load(&manifest)?;
    loaded.value.as_map().cloned().ok_or_else(|| {
        refusal(
            &crate::spelling::slash(&manifest),
            "the manifest is not a mapping",
        )
    })
}

/// The directory a package sits in, and the manifest it declares.
///
/// # A manifest that is not a mapping is reported, and does not stop the search
///
/// `.headwater/packages/` holds nothing anybody hand-edits — [distribution and federation](../../../../docs/spec/distribution-and-federation.md): only `taxonomy
/// vendor` and `taxonomy publish --from` write under it — so a manifest that
/// parses into something that is not a mapping is always an anomaly, never a
/// scratch file this walk should quietly step around. But the anomaly belongs
/// to the directory it sits in, not to the name being searched for, and the
/// name asked for may still sit in a different, well-formed directory: a
/// residue `vendor` already tolerates (`.headwater/packages/<name>~aside`,
/// `.headwater/packages/~staging`), or simply a different package that happens to be
/// broken while the one being resolved is not. [`sources`], [`publish`],
/// [`find_version`], [`located`] and `vendor`'s own collision guard all want
/// the package that resolves over a report about the first thing that went
/// wrong, when the two are not the same directory. So this walk remembers
/// every non-mapping manifest it meets and keeps looking; a single match found
/// afterward returns `Ok` as though the broken sibling had never been read.
/// A manifest that does not even parse — a genuine YAML syntax error, not
/// merely a value that is not a mapping — joins the same `broken` list rather
/// than aborting the walk with [`crate::source::load`]'s own error: a syntax
/// mistake in one directory is exactly as much somebody else's problem as a
/// non-mapping value is, and the walk has to keep going past it for the same
/// reason. Only where the walk exhausts without exactly one match do the
/// remembered manifests join the refusal, ahead of the summary line they
/// would otherwise be mistaken for.
///
/// # Two directories that declare the same name are both named, not resolved silently
///
/// The walk never stops at the first match. `.headwater/packages/` holds nothing anybody
/// hand-edits, but a person can still put a second directory there by hand —
/// following `headwater init`'s own suggestion to copy a package directory in,
/// beside one `vendor` already installed — and two directories that each
/// declare the same `package:` name is a real collision, not a shape this
/// engine should pick a winner for by alphabetical accident. So every
/// directory is read to the end, and every manifest whose declared name
/// matches is kept, sorted into two groups by whether it is genuine [`ASIDE`]
/// residue [`vendor`]'s own atomic swap left standing.
///
/// **A directory's name alone does not prove what made it.** The grammar
/// refuses `~` in a *package* name, but nothing refuses it in a *directory*
/// name a person chooses by hand, and copying a package directory into
/// `.headwater/packages/` under any name at all — including one that happens to end in
/// `~aside` — is exactly the `headwater init`-suggested workflow this
/// function exists to stop from resolving silently. So a directory counts as
/// residue only when its name carries the suffix **and** it carries a release
/// record [`release::at`] can read. The second test is not incidental:
/// [`vendor`] itself, a few dozen lines below, refuses to install over a
/// directory with no release record, because nothing there says that `vendor`
/// installed it, and every directory `vendor` ever renames to
/// `<flattened>~aside` is, at the moment of that
/// rename, the package it had just replaced, which [`publish`]'s own artifact
/// always carries the record for. A hand-copied source directory is never a
/// copy of a published artifact — #369's own report calls it the authored
/// source, not a vendored one — so it never carries this record, whatever it
/// is named. A real collision is decided on the ordinary matches alone: one
/// resolves, and two or more are refused by name. Only where no ordinary
/// match exists does a lone, record-carrying residue match answer instead,
/// the same fallback `vendor`'s own collision guard already relies on — read
/// exactly this way, so a kill mid-swap and a genuine duplicate that happens
/// to reuse the reserved suffix are never mistaken for each other.
pub(crate) fn find(root: &Path, name: &str) -> Result<(PathBuf, Mapping), Vec<ResolveError>> {
    let packages = root.join(PACKAGES);
    let mut entries: Vec<PathBuf> = std::fs::read_dir(&packages)
        .map_err(|error| {
            // Nothing installed is the state of every tree before its first
            // `vendor`, and the refusal names that command rather than an
            // operating system error (#2391).
            let said = if error.kind() == std::io::ErrorKind::NotFound {
                format!(
                    "no package is installed: `{PACKAGES}/` is not there. {}",
                    crate::first_run::install_advice(root, name)
                )
            } else {
                format!("cannot read {}: {error}", packages.display())
            };
            let mut errors = refusal(PACKAGES, &said);
            // The commonest reason this directory cannot be read is that the
            // tree was vendored before the root moved, so the answer to "where
            // is it then" belongs beside the failure rather than nowhere.
            errors.extend(
                stale_root_note(root)
                    .iter()
                    .map(|note| refusal_at(PACKAGES, note)),
            );
            errors
        })?
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .collect();
    entries.sort();

    let mut broken: Vec<ResolveError> = Vec::new();
    let mut matches: Vec<(PathBuf, Mapping)> = Vec::new();
    let mut residues: Vec<(PathBuf, Mapping)> = Vec::new();
    for directory in entries {
        let manifest = directory.join(MANIFEST);
        if !manifest.is_file() {
            continue;
        }
        let loaded = match crate::source::load(&manifest) {
            Ok(loaded) => loaded,
            Err(errors) => {
                // A syntax error here is the same kind of anomaly a
                // non-mapping manifest is, below: it belongs to the directory
                // it sits in, and the walk must keep going so a match sitting
                // in a later directory (unreachable before the early return
                // this function used to take) still resolves.
                broken.extend(errors);
                continue;
            }
        };
        let Some(map) = loaded.value.as_map() else {
            broken.extend(refusal(
                &manifest_name(root, &directory),
                "the manifest is not a mapping",
            ));
            continue;
        };
        if text(map, "package").as_deref() == Some(name) {
            // A directory only counts as vendor-made residue when its name
            // carries the reserved suffix *and* it carries a release record --
            // the same proof `vendor` itself demands, in the opposite
            // direction, before it will treat a directory as one of its own.
            // The suffix alone is not proof of provenance: nothing stops a
            // person from naming a hand-copied directory `<name>~aside`.
            let carries_suffix = directory
                .file_name()
                .and_then(|component| component.to_str())
                .is_some_and(|component| component.ends_with(ASIDE));
            let is_residue = carries_suffix && release::at(&directory).is_ok();
            match is_residue {
                true => residues.push((directory, map.clone())),
                false => matches.push((directory, map.clone())),
            }
        }
    }

    match matches.len() {
        1 => {
            let (directory, map) = matches.into_iter().next().expect("len checked above");
            Ok((directory, map))
        }
        0 => match residues.len() {
            1 => {
                let (directory, map) = residues.into_iter().next().expect("len checked above");
                Ok((directory, map))
            }
            _ => {
                broken.extend(refusal(
                    PACKAGES,
                    &format!(
                        "no package under `{PACKAGES}/` declares `{name}`. {}",
                        crate::first_run::install_advice(root, name)
                    ),
                ));
                broken.extend(
                    stale_root_note(root)
                        .iter()
                        .map(|note| refusal_at(PACKAGES, note)),
                );
                Err(broken)
            }
        },
        _ => Err(refusal(
            PACKAGES,
            &format!(
                "more than one package under `{PACKAGES}/` declares `{name}`: {}",
                matches
                    .iter()
                    .map(|(directory, _)| display(root, directory))
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
        )),
    }
}

/// Write the published artifact of a package into `out`.
///
/// The artifact is a directory, because this engine carries no archive format
/// and needs none: whatever the organization already uses to move a directory
/// moves this one, and an archive would be a second thing to check the digest of.
///
/// Two things happen that a copy alone would not do.
///
/// **The bundles come inside.** A manifest may point `contents.bundles` outside
/// the package, and this repository's does: the package and the library entry
/// that ships its bundles live in one tree, so the path climbs out with `../..`.
/// That works only while a package is found rather than fetched. Publishing
/// copies the bundles into `bundles/` beside the manifest and rewrites the one
/// scalar, so the published manifest names a path inside the artifact. The
/// escape is therefore a property of the source layout, and no artifact carries
/// it.
///
/// **A record is written.** [`release::compute`] takes the digest of every file
/// in the artifact, and the digest over that list is the number the publisher
/// states in its release notes and the consumer pins.
///
/// **The migration payload is read before a byte is written.** A `contents`
/// key that nothing reads is a claim a publisher makes and a consumer never
/// sees, which is the defect `requires_engine` exists to refuse from the other
/// side. So [`crate::migration::at`] reads every payload the manifest declares
/// and [`crate::migration::holds`] checks each one against the taxonomies being
/// published and the version it is published as. Two taxonomies and not one,
/// because a package with bundles ships one for each selection a consumer makes:
/// [`migrations`] says which half of a step reads which end of that set. A
/// payload the publisher cannot ship correctly stops the publish, rather than
/// reaching a digest that makes it permanent.
///
/// **The two version declarations are held to each other before a byte is
/// copied.** A publish does not resolve for a consumer, so it does not pass
/// through the comparison [`sources`] makes. It copies both files into the
/// artifact and [`release::compute`] takes a digest over both, so a package that
/// states two versions of itself would reach an adopter with the disagreement
/// sealed under one number. See [`agrees`].
///
/// # Everything is read before anything is written
///
/// The three paragraphs above each say *before a byte is written* about one
/// input, and until [#271] the whole of the rest of the artifact was read by the
/// write loop itself. A manifest whose `contents.bundles` climbed out of a
/// package directory that somebody had copied — which is what `headwater init`
/// invites and what a reader of the tutorial does — reached
/// [`copy_tree`]'s `ENOENT` with `package.yml`, `taxonomy.yml`,
/// `conformance.yml` and an empty `bundles/` already under `out`. The verb then
/// printed `nothing was published`, and the next run was refused by the
/// `--out` precondition catching the leftovers of the first.
///
/// So this is now three phases and the order is the guarantee.
///
/// 1. Read. [`reachable`] holds every path the manifest's `contents` declares
///    to the tree, and [`stage`] reads every byte of the artifact into memory.
///    Nothing under `out` exists yet, and a refusal here names the manifest, the
///    key and the declared value rather than a file system error carrying a
///    `..`.
/// 2. Write. [`put`] creates `out` and writes the staged set.
/// 3. Undo. A failure in phase 2 — a full disk, a permission, a race — returns
///    `out` to the state phase 1 found it in. [`found::observe`] is what reads
///    that state and the only thing that can make one, and the `--out`
///    precondition is what makes the undo total. A directory that holds
///    anything, a directory this process cannot read, and a symlink that leads
///    nowhere are all refused before a byte is staged, so every state the undo
///    can return to is one the run observed and nothing it removes belonged to
///    anybody else. The undo takes `out` and every directory above it that this
///    run made on the way to it, and it stops climbing at the first directory
///    that is not empty.
///
/// **The undo answers a returned error and not a signal.** [`found::Found::unwind`]
/// runs from the `Err` arm of phase 2's own `match`, so a kill or a lost
/// machine never reaches it: `out` is left holding whatever `put` had written
/// at the instant it died, in the common case every artifact file and no
/// [`release::RECORD`], because that record is the last thing this phase
/// writes. That is [`vendor`]'s asymmetry with this verb: `vendor` stages
/// beside its target and renames, so a kill there leaves the target whole or
/// untouched, never partial. Here a kill leaves `out` partial, and the next
/// run's [`found::observe`] is what meets it. It reads [`release::at`] and, if
/// the record is missing or does not parse, says the leftovers are consistent
/// with a killed publish and safe to delete on that understanding — it cannot
/// tell that state apart from a directory a person filled with something else,
/// since neither carries a record, so it reports what it knows rather than
/// guessing which one this is. See [#355].
///
/// **This is `headwater_scaffold::tree::Reserved`'s shape and not its code.**
/// `headwater-scaffold` depends on `headwater-check`, which depends on this
/// crate, so a dependency the other way is a cycle the compiler refuses. The
/// technique does not transfer either: `Reserved` opens every target for writing
/// and holds the handle, which is a fact rather than a probe, and it can do that
/// only because its targets already exist. Every target of a publish is a file
/// that must not exist yet. Reading every *input* fully into memory is the
/// nearest thing to holding a handle that a writer of new files has.
///
/// [#271]: https://github.com/headwater-ai/headwater/issues/271
/// [#355]: https://github.com/headwater-ai/headwater/issues/355
///
/// **This path runs no [`Gate`].** The generator's reader of `projections`
/// lives in `headwater-generate`, which depends on this crate, so a library
/// caller of this function has no generator to hand in. The CLI calls
/// [`publish_delivered`] with one, and that is the path a release takes.
pub fn publish(root: &Path, name: &str, out: &Path) -> Result<Release, Vec<ResolveError>> {
    publish_delivered(root, name, out, &|_| Ok(())).map(|done| done.release)
}

/// A reader of the taxonomy a publish would ship, handed in by a caller that
/// can see more of the engine than this crate can.
///
/// `taxonomy publish` passes the generator's reader of `projections`
/// ([#1743](https://github.com/headwater-ai/headwater/issues/1743)). The
/// meta-schema reads `output` as a string, so before this a package could ship
/// an output path that `headwater generate` refuses, and every consumer met the
/// refusal after it had taken the version. `headwater-generate` depends on this
/// crate, so a call the other way is a cycle the compiler refuses, and the
/// reader comes in as a value, as `crate::selection::derive` takes its
/// `dangling` reader.
///
/// `Err` carries one message for each declaration the reader refused, and the
/// publish refuses with each one before it observes `--out`, so nothing is
/// written.
pub type Gate<'a> = &'a dyn Fn(&Mapping) -> Result<(), Vec<String>>;

/// [`publish`], and it hands back how the artifact reached `--out` as well as
/// the record.
///
/// A caller that reports a publish to a person or to a script uses this one.
/// [`publish`] answers the narrower question — what was published — and drops
/// [`Published::delivery`] on the floor, which is safe only because nothing it
/// returns is a claim about atomicity.
pub fn publish_delivered(
    root: &Path,
    name: &str,
    out: &Path,
    gate: Gate<'_>,
) -> Result<Published, Vec<ResolveError>> {
    let (directory, manifest) = find(root, name)?;
    publish_at(root, &directory, &manifest, out, gate)
}

/// Write the published artifact of a package whose directory the caller
/// already holds, bypassing [`find`].
///
/// [`find`] locates a package by the name its own manifest declares, under
/// `.headwater/packages/`, and that lookup is what [`publish`] and `taxonomy resolve`
/// share. A repository that both publishes a package and consumes it cannot
/// use that lookup for both roles over one directory: `taxonomy vendor`
/// refuses to install over a directory that carries no release record, so it
/// refuses the very directory a maintained source sits in, and two
/// directories that both declare the package's name are refused as a
/// collision rather than resolved to whichever sorts first, naming both —
/// [#369](https://github.com/headwater-ai/headwater/issues/369). So a
/// repository in that position keeps its authored source somewhere `find`
/// never walks for consumption, and needs a way to publish it that does not
/// go through `find` either.
///
/// This is that way. It reads the manifest at `directory` directly and runs
/// every step [`publish`] runs beyond the lookup: the same reachability
/// check, the same two-declarations-agree check, the same migration-payload
/// check, and the same stage-then-write-then-unwind sequence. Nothing here is
/// a new publish, which is why it is one line different from [`publish`]
/// rather than a second copy of the function.
///
/// `directory` need not sit under `.headwater/packages/` at all, and ordinarily does
/// not: it is the caller's own maintained source, wherever that source lives
/// in the repository.
pub fn publish_from(
    root: &Path,
    directory: &Path,
    out: &Path,
) -> Result<Release, Vec<ResolveError>> {
    publish_from_delivered(root, directory, out, &|_| Ok(())).map(|done| done.release)
}

/// [`publish_from`], and it hands back how the artifact reached `--out` as well
/// as the record. [`publish_delivered`] carries the argument for the pair, and
/// [`Gate`] says what `gate` reads.
pub fn publish_from_delivered(
    root: &Path,
    directory: &Path,
    out: &Path,
    gate: Gate<'_>,
) -> Result<Published, Vec<ResolveError>> {
    let manifest = manifest_at(directory)?;
    publish_at(root, directory, &manifest, out, gate)
}

/// What [`check_vendored`] found: the vendored copy it compared, the record a
/// fresh publish of the source wrote, and every way the two differ.
#[derive(Clone, Debug)]
pub struct Checked {
    /// The directory under `.headwater/packages/` whose manifest declares the
    /// source's name.
    pub vendored: PathBuf,
    /// The record of the fresh publish, which is what the vendored copy is
    /// compared against.
    pub fresh: Release,
    /// The digest the vendored copy's own record states.
    pub vendored_digest: String,
    /// Each member that moved, read as the vendored copy against the fresh
    /// record: a member whose bytes differ, a member the fresh publish writes
    /// that the vendored copy lacks, and a file the vendored copy carries that
    /// the fresh publish does not write.
    pub moved: Vec<release::Divergence>,
    /// The vendored `release.yml` does not state what the fresh record states:
    /// the package, the version, the engine range, the digest and every member
    /// with its digest. No member divergence reports it, because the record is
    /// not its own member. It compares what the record says and not its bytes,
    /// so a comment header an engine release rewords does not read as stale.
    pub record_moved: bool,
}

impl Checked {
    /// The vendored copy is what a fresh publish of the source produces.
    pub fn fresh(&self) -> bool {
        // `record_moved` compares the digest too, so a digest that differs is
        // never fresh even where every member agrees.
        self.moved.is_empty() && !self.record_moved
    }
}

/// A private directory outside every tree, removed on every exit path.
struct Scratch(PathBuf);

impl Scratch {
    fn new() -> Result<Scratch, Vec<ResolveError>> {
        static COUNTER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|elapsed| elapsed.as_nanos())
            .unwrap_or(0);
        let at = std::env::temp_dir().join(format!(
            "headwater-publish-check-{}-{nanos}-{}",
            std::process::id(),
            COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        ));
        std::fs::create_dir_all(&at).map_err(|error| {
            refusal(
                &crate::spelling::slash(&at),
                &format!("cannot make the directory a check publishes into: {error}"),
            )
        })?;
        Ok(Scratch(at))
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// `taxonomy publish --from <dir> --check`: whether the vendored copy of a
/// package is what a fresh publish of its maintained source produces (#1139).
///
/// It publishes the source through [`publish_from_delivered`], the path a real
/// publish takes, so every refusal of a publish is a refusal here too. The
/// artifact goes to a private directory outside the tree, which is removed on
/// every exit path, so the check writes nothing a person can see. The vendored
/// copy is the directory under `.headwater/packages/` whose manifest declares
/// the source's `package:` name, found by the lookup `--package` makes, and it
/// must carry a release record. [`release::diverged`] then reads the vendored
/// bytes against the fresh record.
///
/// `gate` is the [`Gate`] a publish of the source runs, so the comparison
/// refuses a source that `taxonomy publish` would refuse.
pub fn check_vendored(
    root: &Path,
    directory: &Path,
    gate: Gate<'_>,
) -> Result<Checked, Vec<ResolveError>> {
    let manifest = manifest_at(directory)?;
    let source_manifest = crate::spelling::slash(&directory.join(MANIFEST));
    let Some(name) = text(&manifest, "package") else {
        return Err(refusal(
            &source_manifest,
            "the source manifest declares no `package:` name, so nothing says which vendored copy to compare",
        ));
    };
    let (vendored, _) = find(root, &name)?;
    if vendored.canonicalize().ok() == directory.canonicalize().ok() {
        return Err(refusal(
            &source_manifest,
            &format!(
                "`--from` names the vendored copy of `{name}` itself, so there is no source to \
                 compare it with. Name the maintained source"
            ),
        ));
    }
    let vendored_record = release::at(&vendored).map_err(|error| {
        refusal(
            &display(root, &vendored),
            &format!(
                "the directory that declares `{name}` carries no readable release record, so it \
                 is not a vendored copy: {error}"
            ),
        )
    })?;

    let scratch = Scratch::new()?;
    let out = scratch.0.join("artifact");
    let published = publish_from_delivered(root, directory, &out, gate)?;
    let moved = release::diverged(&vendored, &published.release).map_err(|error| {
        refusal(
            &display(root, &vendored),
            &format!("cannot read the vendored copy: {error}"),
        )
    })?;
    let record_moved = published.release != vendored_record;
    Ok(Checked {
        vendored,
        fresh: published.release,
        vendored_digest: vendored_record.digest,
        moved,
        record_moved,
    })
}

/// Write the flattened artifact a named assembly derives from a package found
/// under `.headwater/packages/`.
pub fn publish_assembly(
    root: &Path,
    name: &str,
    assembly: &str,
    out: &Path,
    gate: Gate<'_>,
) -> Result<Published, Vec<ResolveError>> {
    let (directory, manifest) = find(root, name)?;
    publish_assembly_at(
        root,
        &directory,
        &manifest,
        Recipe::Named(assembly),
        out,
        gate,
    )
}

/// Write the flattened artifact a recipe outside its package derives.
///
/// `recipe_directory` holds `assembly.yml`, in a folder the hub owns rather
/// than under the package's `contents.assemblies` (HW-DR-0145). Upstream is the
/// directory `from` names where the caller gives one, and otherwise the package
/// under `.headwater/packages/` that declares the recipe's `from.package` name.
/// It is never the package this repository consumes, which for a hub is its own
/// flattened package. [`crate::assembly::pinned`] verifies upstream against
/// `from.digest` before anything of it is read, and every rule after that is
/// the one [`publish_assembly_at`] runs for a recipe inside the package.
pub fn publish_recipe(
    root: &Path,
    recipe_directory: &Path,
    from: Option<&Path>,
    out: &Path,
    gate: Gate<'_>,
) -> Result<Published, Vec<ResolveError>> {
    let recipe = crate::assembly::recipe_at(recipe_directory)?;
    let directory = match from {
        Some(directory) => directory.to_path_buf(),
        // `find` reads each vendored manifest to match the name, and the
        // directory is all this keeps: the manifest is read again after the
        // digest holds.
        None => find(root, &recipe.from.package)?.0,
    };
    let (manifest, recipe) = crate::assembly::pinned(root, &directory, recipe)?;
    publish_assembly_at(
        root,
        &directory,
        &manifest,
        Recipe::Held(Box::new(recipe)),
        out,
        gate,
    )
}

/// The recipe a flattened publish reads: a name under the package's own
/// `contents.assemblies`, or a recipe from outside it that is already held to
/// the package by digest.
enum Recipe<'a> {
    Named(&'a str),
    Held(Box<crate::assembly::Assembly>),
}

/// Write the flattened artifact a named assembly derives from a source
/// directory the caller already holds.
pub fn publish_assembly_from(
    root: &Path,
    directory: &Path,
    assembly: &str,
    out: &Path,
    gate: Gate<'_>,
) -> Result<Published, Vec<ResolveError>> {
    let manifest = manifest_at(directory)?;
    publish_assembly_at(
        root,
        directory,
        &manifest,
        Recipe::Named(assembly),
        out,
        gate,
    )
}

/// What [`clear_killed`] removed.
///
/// The paths travel out of the function that decided them rather than being
/// re-derived by whoever reports the run: `<out>~staging` is a path this crate
/// derives from `--out`, and a reporter that derived it a second time would be
/// the two-functions-answering-one-question defect
/// [#581](https://github.com/headwater-ai/headwater/issues/581) exists for.
#[derive(Debug)]
pub enum Cleared {
    /// Nothing beside `--out` says a publish was killed writing into it, so
    /// nothing was removed. This is every state but one, including an `--out`
    /// that is not there.
    Nothing,
    /// The residue of a publish killed inside a direct write, and the two paths
    /// that are now gone.
    KilledDirectWrite { out: PathBuf, staging: PathBuf },
}

/// Remove the residue of a publish killed while it wrote straight into `out`,
/// and remove nothing else.
///
/// # What fires it, and what the issue asked for instead
///
/// [#485](https://github.com/headwater-ai/headwater/issues/485) asked for a
/// flag that clears `--out` when it holds files and no [`release::RECORD`].
/// That predicate cannot be built: it is byte-for-byte satisfied by a directory
/// holding somebody's unrelated work, so firing on it is the undecidable
/// recursive delete [#355](https://github.com/headwater-ai/headwater/issues/355)
/// was closed over, moved behind a flag. `--clear-killed` is named for the
/// state it clears rather than for its force, and a complete artifact at `out`
/// is not that state: republishing over one is
/// [#486](https://github.com/headwater-ai/headwater/issues/486)'s question and
/// this function refuses to swallow it.
///
/// Four things must all hold, and any one of them missing removes nothing:
///
/// 1. `out` has a sibling path to derive, which [`out_staging`] answers.
/// 2. That sibling holds both [`MARKER`] and [`DIRECT`]. [`DIRECT`]'s doc
///    comment carries why the marker on its own is a different question.
/// 3. [`DIRECT`] names *this* `out`, which [`direct_names`] answers.
/// 4. `out` carries no release record that reads back, so nothing complete is
///    being removed.
///
/// The first three are [`killed_direct_write`], and they are read there rather
/// than here so that `found::held` — which tells a person to pass this flag —
/// cannot offer it in a state where this function would remove nothing. That
/// function's own doc comment carries the account of when the two disagreed.
///
/// Only one history produces all four: a run that reached the mount branch of
/// [`deliver`], wrote both files, and was killed inside the one write this verb
/// cannot undo. [`claim_direct`] carries that argument in full.
///
/// # `out` is emptied and never removed
///
/// [`empty`] carries the argument, and it is not a preference: the only `--out`
/// that can hold this residue is a mount point or a path across a filesystem
/// boundary, because that is the one branch of [`deliver`] that writes
/// [`DIRECT`]. A `remove_dir_all` there takes the contents, leaves the mount,
/// and returns `EBUSY`.
///
/// # Why `out` goes first anyway
///
/// This function empties one path and removes another, and a kill can land
/// between them. Emptying `out` first leaves, at that instant, an empty `out`
/// beside a staging directory still carrying its marker and its note — so the
/// next run is offered this same flag again, and the [`clear_staging`] at the
/// top of [`deliver`] sweeps the directory when the publish reaches it. The
/// other order leaves files at `out` and nothing on disk saying whose they are,
/// which is the undecidable state this whole mechanism exists to keep off the
/// disk. So the order is not a preference either.
///
/// # Why this is its own verb rather than a flag threaded through the publish
///
/// The recovery is one act with one predicate, and a caller reads *clear the
/// killed run, then publish* rather than a boolean carried through six entry
/// points and two phases into the one line that reads it. It also keeps the
/// predicate testable on its own, which is what the case table beside
/// `an_output_directory_that_holds_a_file_is_refused_and_the_file_survives`
/// holds. Nothing about a publish changes when the caller does not ask for it.
///
/// `root` names the corpus only so that a refusal reports the path the way
/// every other refusal in this module reports one.
pub fn clear_killed(root: &Path, out: &Path) -> Result<Cleared, Vec<ResolveError>> {
    let named = display(root, out);
    let Some(staging) = out_staging(out) else {
        return Ok(Cleared::Nothing);
    };
    if !killed_direct_write(out) || release::at(out).is_ok() {
        return Ok(Cleared::Nothing);
    }
    empty(out).map_err(|why| {
        refusal(
            &named,
            &format!("a publish was killed writing into this path and {why}"),
        )
    })?;
    std::fs::remove_dir_all(&staging).map_err(|error| {
        refusal(
            &display(root, &staging),
            &format!("the killed publish's own directory cannot be removed: {error}"),
        )
    })?;
    Ok(Cleared::KilledDirectWrite {
        out: out.to_path_buf(),
        staging,
    })
}

/// The publish sequence for an assembly after its source directory and manifest
/// are known.
///
/// This keeps the same read, write, and undo boundary as [`publish_at`]. The
/// generated material replaces the source tree only after every recipe input is
/// in memory, and [`found::Found`] unwinds the same output states when either a
/// file write or release-record write fails.
fn publish_assembly_at(
    root: &Path,
    directory: &Path,
    manifest: &Mapping,
    recipe: Recipe<'_>,
    out: &Path,
    gate: Gate<'_>,
) -> Result<Published, Vec<ResolveError>> {
    let declared = manifest_name(root, directory);
    let contents = contents_of(manifest);
    reachable(root, &declared, directory, &contents)?;
    let source = taxonomy_source(root, directory, &contents)?;
    agrees(&declared, manifest, &source)?;

    // An outside recipe reaches here as `Recipe::Held`, after
    // [`crate::assembly::pinned`] has held upstream to `from.digest`. So the
    // digest pin runs before any read of upstream, this bundle check included.
    let held = matches!(recipe, Recipe::Held(_));
    let recipe = match recipe {
        Recipe::Named(name) => crate::assembly::read(root, directory, manifest, name)?,
        Recipe::Held(recipe) => *recipe,
    };
    // The recipe's version is the one the flattened artifact ships.
    orderable(&display(root, &recipe.at), &recipe.version)?;
    // The artifact copies the range of its source, so a build there ships too.
    // A hub cannot edit a package that it holds by digest.
    names_no_build(
        &declared,
        manifest,
        match held {
            true => {
                ". The recipe pins this package by digest, so its publisher makes that change in \
                 a new version"
            }
            false => "",
        },
    )?;
    // The bundles the recipe selects, on the plain publish's terms (#2342):
    // flattening a bundle's `override` into the artifact would ship what a
    // plain publish refuses. The assembly overlay is not a bundle, so what it
    // holds is not read here.
    unrewritten(
        &declared,
        &crate::assembly::resolve(root, directory, manifest, &recipe)?,
    )?;
    let flattened = crate::flatten::materialize(root, directory, manifest, &recipe)?;
    let taxonomy = publish_assembly_referential(root, &recipe, &flattened)?;
    // The flattened taxonomy is what ships, so it is what the gate reads.
    // Before `found::observe`, as on the plain path.
    gated(&display(root, &recipe.at), &taxonomy, gate)?;
    let staged = stage_flattened(directory, &declared, &flattened)?;
    let found = found::observe(out).map_err(|why| refusal(&display(root, out), &why))?;

    match deliver(root, out, &staged, &flattened.manifest) {
        Ok((release, delivery)) => Ok(Published {
            release,
            dropped: flattened.dropped,
            delivery,
        }),
        Err(errors) => {
            found.unwind(out);
            Err(errors)
        }
    }
}

/// What a publish produced.
///
/// The release record, how that record reached `--out`, and the `contents` keys the flattened manifest does not
/// declare although the source did. The second half travels out of the run that
/// decided it rather than being re-derived by whoever reports it: two functions
/// answering one question separately is the defect
/// [#581](https://github.com/headwater-ai/headwater/issues/581) exists for, and
/// a reporter that drifted from [`crate::flatten::DROPPED`] would tell a
/// publisher the artifact carries something it does not. `dropped` is empty for
/// every source that declares none of those keys.
pub struct Published {
    pub release: Release,
    pub dropped: Vec<String>,
    /// How the artifact reached `--out`. Empty of judgment: the reporter decides
    /// what to say about it, and [`deliver`] is the only thing that can know it.
    pub delivery: Delivery,
}

/// The publish sequence shared by [`publish`] and [`publish_from`], once each
/// has settled on a directory and the manifest inside it by whichever route
/// it uses.
fn publish_at(
    root: &Path,
    directory: &Path,
    manifest: &Mapping,
    out: &Path,
    gate: Gate<'_>,
) -> Result<Published, Vec<ResolveError>> {
    let declared = manifest_name(root, directory);

    // A directory that already carries a release record was written by
    // `vendor`, never by a person, on the same terms `vendor`'s own guard
    // takes in the opposite direction ([`holds_the_same_package`]'s doc
    // comment on the sibling function). Publishing it would republish
    // whatever bytes `vendor` last installed there, which is not necessarily
    // what the maintained source declares now: `find` matches a directory by
    // the name its manifest states, and a vendored copy's manifest still
    // states the same name `vendor` copied it under. So `--package <name>`
    // reaches this directory again once nothing else declares that name,
    // silently republishing a stale vendored copy under a normal-looking
    // `published …` line.
    //
    // A `release.yml` that does not read as a record is refused below, after
    // the form of the manifest is known.
    let record = release::at(directory);
    if record.is_ok() {
        return Err(refusal(
            &declared,
            "this directory carries a release record, so `taxonomy vendor` installed it rather \
             than a person maintaining it by hand. Publishing it would republish whatever bytes \
             `vendor` last put there, which may no longer be what the maintained source \
             declares. Name the maintained source directly with `--from <dir>` instead",
        ));
    }

    let contents = contents_of(manifest);

    // Every declared path is held to the tree here, before the first reader of
    // one runs. `taxonomy_source` reads `contents.taxonomy` for the resolver,
    // and while this ran inside `stage` that one key never reached the refusal
    // below: a missing taxonomy source came back as `cannot read
    // …/.headwater/packages/x/../../elsewhere/taxonomy.yml: No such file or directory`,
    // which names neither the manifest nor the key and carries the `..` that
    // publication exists to remove. One position for one rule, and `stage` no
    // longer holds a second copy of the call.
    reachable(root, &declared, directory, &contents)?;

    let source = taxonomy_source(root, directory, &contents)?;
    agrees(&declared, manifest, &source)?;
    // Before the floor of the one-file form, which the same range can miss. The
    // publisher takes the build out in both cases.
    names_no_build(&declared, manifest, "")?;
    // Before `--out` is observed, so a manifest that cannot take its record is
    // a refusal with nothing written.
    if one_file::declared(manifest) {
        one_file::publishable(directory, manifest).map_err(|why| refusal(&declared, &why))?;
    }
    // The publish writes its record at this path, so a file of the source there
    // was replaced with no message (#2863). After `taxonomy_source`, which has a
    // message of its own for the one-file form.
    if let (true, Err(why)) = (one_file::has_a_record_file(directory), &record) {
        // The same bytes meet the same format after a second `vendor`, so that
        // advice is for a damaged record alone (#2912).
        let installed = match why {
            ReleaseError::Format { .. } => "it is no source: name",
            _ => "its record is damaged and it is no source: vendor the package again, and name",
        };
        let why = match why {
            ReleaseError::Absent(_) => "it is a link to a file that is not there".to_string(),
            why => why.to_string(),
        };
        // A reason from the YAML reader ends with a line break.
        let why = why.trim_end();
        return Err(refusal(
            &declared,
            &format!(
                "`{}` is not a release record that this engine can read: {why}. A publish writes \
                 its own record at that path, so the artifact would not carry this file. Rename \
                 a file that you wrote, or take it out of the package. Where `taxonomy vendor` \
                 installed this directory, {installed} the maintained source with \
                 `--from <dir>`",
                display(root, &directory.join(release::RECORD))
            ),
        ));
    }
    // Before any reader compares the version with a range, so that a payload
    // range is never blamed for a version that no range can read (#2396).
    if let Some(version) = text(manifest, "version") {
        orderable(&declared, &version)?;
    }

    // The base with every bundle the package ships, resolved once for the whole
    // publish. [#387](https://github.com/headwater-ai/headwater/issues/387) is
    // why it is here rather than inside `migrations`: distribution and federation (docs/spec/distribution-and-federation.md) states the
    // confluence guarantee for every release, and resolving the shipped set only
    // where a migration payload happens to exist made the proof conditional on
    // something unrelated to it. Two readers take this one resolution — the
    // template reader below, which needs it on every publish, and the payload
    // check, which used to build its own.
    let widest = maximal_from(root, directory, &declared, &contents, source.clone())?;

    // A bundle holds no `override` and no `remove` (#2342). Here and not in
    // `maximal_from`, for the reason `dangles` below states: `taxonomy diff`
    // reaches that function, and a comparison is not a release.
    unrewritten(&declared, &widest)?;

    // Referential integrity over the widest set, which is the selection a plain
    // publish ships: every bundle the package carries. `maximal_from` above
    // asks whether that set merges and whether it commutes, and until
    // [#582](https://github.com/headwater-ai/headwater/issues/582) nothing
    // asked whether every name it reads is declared. A package that resolved
    // and dangled published with exit 0 and the adopter met the refusal.
    //
    // Here rather than inside `maximal_from`, because that function has a
    // second caller — `maximal`, which `taxonomy diff` reaches — and a
    // comparison of two versions is not a release. The rule belongs to the
    // publish.
    dangles(
        &declared,
        &widest.taxonomy,
        "this package is published with every bundle it ships, and that set reads",
    )?;
    // Every other resolver rule over the same set, after referential integrity
    // and for the same reason (#2258). Before the template reader below,
    // because a taxonomy that a consumer cannot resolve is the first thing a
    // publisher needs to hear.
    refused_at_resolve(
        &declared,
        &widest.taxonomy,
        "this package is published with every bundle it ships, and that set breaks",
    )?;

    // Before `--out` is observed, so a template refusal fires with no output
    // directory in existence and `found::Found`'s undo is never entangled with
    // it. Distribution and federation's (docs/spec/distribution-and-federation.md) "Nothing is written until everything is read" holds unchanged.
    crate::template::holds(root, directory, manifest, &widest.taxonomy)?;

    // The widest set again, because a bundle can add a projection, and every
    // bundle this package ships reaches some consumer. An index such as
    // `projections.3` counts entries after the bundles merged, so it can differ
    // from the index in the source file. The `output` value the message
    // quotes is what a publisher searches the source for.
    gated(&declared, &widest.taxonomy, gate)?;

    let found = found::observe(out).map_err(|why| refusal(&display(root, out), &why))?;

    migrations(root, directory, manifest, source, &widest)?;

    let staged = stage(root, directory, manifest)?;
    // After `found::observe` and before `deliver`, which is where `migrations`
    // one line above already returns from without unwinding: nothing has been
    // written yet, because [`deliver`] is what reaches the disk. The
    // `!out.exists()` assertion in the CLI's publish target holds that.
    integrity(&staged, &declared)?;

    match deliver(root, out, &staged, manifest) {
        Ok((release, delivery)) => Ok(Published {
            release,
            dropped: Vec::new(),
            delivery,
        }),
        Err(errors) => {
            found.unwind(out);
            Err(errors)
        }
    }
}

/// What a publish found at `--out`, and the only thing that can find it out.
///
/// The module is the whole point of the module. [`Found`] carries a state that
/// decides whether an undo removes `--out` itself, so a caller that could name
/// that state could assert absence rather than observe it. Nothing outside these
/// lines can make a `Found`: the variants are private to the module and
/// [`observe`] is the one function that returns one. That is the shape [#271]
/// went looking for, because the first reading of this took *did not observe*
/// for *observed nothing* and the undo then removed a path the run had never
/// seen.
///
/// **[`vendor`] does not use this module, and the reason is the two states.**
/// Both of them undo by deleting, which is affordable only because the `--out`
/// precondition refuses a directory that holds anything. A vendor's target is a
/// full package directory, so there is no state here to return it to, and that
/// verb stages beside the target and swaps instead. Its doc comment carries the
/// measurement.
///
/// [#271]: https://github.com/headwater-ai/headwater/issues/271
mod found {
    use super::OUT_STAGING as STAGING;
    use crate::release::{self, ReleaseError};
    use std::io::ErrorKind;
    use std::path::{Path, PathBuf};

    /// The state `--out` was in before anything was written.
    pub(super) struct Found(State);

    enum State {
        /// Nothing was there, so the undo removes the directory itself, and
        /// every directory above it that was not there either. [`put`] reaches
        /// `--out` with `create_dir_all`, so `--out nested/a/b/c` under an
        /// absent `nested` is four directories that the run made and that a
        /// failed run has no reason to leave standing.
        ///
        /// The list is deepest first, and it is what this run *saw* to be
        /// absent rather than what it later created. Everything above the first
        /// directory that already existed is somebody else's and is not in it.
        ///
        /// [`put`]: super::put
        Absent(Vec<PathBuf>),
        /// A directory was there and it was empty, so the undo empties it again.
        Empty,
    }

    /// `out` and every directory above it that is not there either, deepest
    /// first.
    ///
    /// The walk stops at the first path that exists, and `symlink_metadata` is
    /// what asks, so a link above `out` stops it rather than being read through.
    fn absent_above(out: &Path) -> Vec<PathBuf> {
        let mut chain = vec![out.to_path_buf()];
        let mut at = out.parent();
        while let Some(parent) = at {
            if parent.as_os_str().is_empty() {
                break;
            }
            match std::fs::symlink_metadata(parent) {
                Err(error) if error.kind() == ErrorKind::NotFound => {
                    chain.push(parent.to_path_buf());
                    at = parent.parent();
                }
                _ => break,
            }
        }
        chain
    }

    /// Read `--out`, or say why a publish cannot start.
    ///
    /// # Only `NotFound` can mean absent, and on its own it does not mean it
    ///
    /// `read_dir` reports *the path is not there* and *this process cannot read
    /// what is there* through one `Err`, and [`State::Absent`] is the state
    /// whose undo removes `--out`. So every error that is not
    /// [`ErrorKind::NotFound`] is refused here, before a byte is staged. A
    /// directory this run could not inspect is one whose contents a publisher
    /// never agreed to interleave an artifact with, and a state the run did not
    /// observe is one the undo has no way back to. Letting it reach the write
    /// is what put a whole artifact into a `0300` directory beside somebody's
    /// file, under a verb that then printed `nothing was published`.
    ///
    /// # A dangling symlink is a path, and `NotFound` does not see it
    ///
    /// `read_dir` follows a symlink, so a link whose target does not exist
    /// reports `NotFound` while a path very much exists under that name.
    /// `symlink_metadata` is the call that does not follow, and it is what
    /// separates the two. The link is then refused rather than published into:
    /// a publisher who asked for a link's target got a name whose target is not
    /// there, which is a mistake worth reading about, and the alternative is a
    /// failed publish whose undo removes a link that the run did not make and
    /// that nothing in the artifact records.
    ///
    /// # What a complete record does and does not tell the next run
    ///
    /// [`release::RECORD`] is the last file [`publish`]'s write phase writes —
    /// its own doc comment states the order — so [`held`] reads it with
    /// [`release::at`] to split one case out of the refusal. It parses, and
    /// `out` already holds a publish this run refuses to repeat, which is the
    /// message this function has always given. It reports [`ReleaseError::Absent`]
    /// or any other error, and `out` holds no complete record — which is what a
    /// kill used to leave and no longer does: [`super::deliver`] assembles the
    /// artifact beside `out` and moves it in one step, so a killed run leaves
    /// `out` as it found it. What remains is a directory a person filled with
    /// something unrelated, which is what the refusal now says, and a mount
    /// point at `out`, which cannot be moved onto and is named there too. It
    /// still only reports. Nothing here deletes anything, and a
    /// later run has to be told to by whoever reads the message. See [#355].
    ///
    /// # One name is not a state and is refused here anyway
    ///
    /// [`super::deliver`] assembles the artifact at `--out` with
    /// [`super::OUT_STAGING`] appended, and clears that path before it writes.
    /// So an `--out` that ends in the suffix is an `--out` a second publish
    /// would sweep, and this is the one function both publish paths reach before
    /// either has written anything. `--out` has no grammar to keep the two
    /// apart, so the reservation is stated rather than derived.
    ///
    /// [#355]: https://github.com/headwater-ai/headwater/issues/355
    pub(super) fn observe(out: &Path) -> Result<Found, String> {
        if out
            .file_name()
            .is_some_and(|name| name.as_encoded_bytes().ends_with(STAGING.as_bytes()))
        {
            return Err(format!(
                "the output path ends in `{STAGING}`, which a publish reserves for the directory \
                 it assembles an artifact in beside `--out` and clears before it writes. Publish \
                 into a path that does not end in it"
            ));
        }
        match std::fs::read_dir(out) {
            Ok(mut entries) => match entries.next() {
                Some(_) => Err(held(out)),
                None => Ok(Found(State::Empty)),
            },
            Err(error) if error.kind() == ErrorKind::NotFound => {
                match std::fs::symlink_metadata(out) {
                    Err(error) if error.kind() == ErrorKind::NotFound => {
                        Ok(Found(State::Absent(absent_above(out))))
                    }
                    Ok(_) => Err(
                        "there is a symlink at the output path and it leads nowhere. \
                                  Publish into a path that does not exist yet"
                            .to_string(),
                    ),
                    Err(error) => Err(format!("the output path cannot be read: {error}")),
                }
            }
            Err(error) => Err(format!("the output directory cannot be read: {error}")),
        }
    }

    /// The refusal for a non-empty `--out`, naming a complete publish already
    /// there separately from everything else a directory can hold.
    ///
    /// See `observe`'s own doc comment for why [`release::at`] is what draws
    /// that one line, and not a finer one.
    fn held(out: &Path) -> String {
        let complete = release::at(out);
        if complete.is_err() && super::killed_direct_write(out) {
            return format!(
                "the output directory holds files but no {record}, and the directory beside it \
                 ending in `{staging}` holds both the `{marker}` file a publish writes to claim \
                 it and the `{direct}` file a publish writes when it cannot move an artifact onto \
                 this path and writes into it one file at a time. Only a publish killed during \
                 that write leaves those two together, so the files here are that publish's and \
                 not somebody else's. Publish again with `--clear-killed`, which removes both \
                 paths and publishes in the same run, or remove them by hand",
                record = release::RECORD,
                staging = STAGING,
                marker = super::MARKER,
                direct = super::DIRECT,
            );
        }
        match complete {
            Ok(_) => "the output directory holds files already, and a published \
                      artifact is every file under its root. Publish into a directory \
                      that does not exist yet"
                .to_string(),
            Err(ReleaseError::Absent(_)) => format!(
                "the output directory holds files but no {record}. A publish assembles the \
                 artifact beside this path and moves it here in one step, so a killed run leaves \
                 this directory as it found it and what is here is something else. The one \
                 exception is an output path that is a mount point, which cannot be moved onto \
                 and is written into directly. Check what is there before you delete it. Publish \
                 into a directory that does not exist yet",
                record = release::RECORD,
            ),
            Err(error) => format!(
                "the output directory holds files and its {record} does not read back cleanly: \
                 {error}. A publish assembles the artifact beside this path and moves it here in \
                 one step, so a killed run leaves this directory as it found it. Check what is \
                 there before you delete it. Publish into a directory that does not exist yet",
                record = release::RECORD,
                error = error.to_string().trim_end(),
            ),
        }
    }

    impl Found {
        /// Put `out` back the way the run found it.
        ///
        /// Every error is dropped. This runs on the way out of a failure that is
        /// already being reported, and a second message about the cleanup would
        /// displace the one a reader needs. What a caller is owed is the
        /// property, and the property is what the fixture asserts.
        pub(super) fn unwind(self, out: &Path) {
            match self.0 {
                State::Absent(chain) => {
                    let _ = std::fs::remove_dir_all(out);
                    // Everything above `out` goes with `remove_dir`, which
                    // takes an empty directory and nothing else. A directory
                    // that somebody filled while this run was writing therefore
                    // stops the climb by refusing to go, which is the answer a
                    // race is owed.
                    for above in chain.into_iter().skip(1) {
                        if std::fs::remove_dir(&above).is_err() {
                            break;
                        }
                    }
                }
                State::Empty => {
                    let Ok(entries) = std::fs::read_dir(out) else {
                        return;
                    };
                    for entry in entries.filter_map(Result::ok) {
                        let at = entry.path();
                        let _ = match at.is_dir() {
                            true => std::fs::remove_dir_all(&at),
                            false => std::fs::remove_file(&at),
                        };
                    }
                }
            }
        }
    }
}

/// One file of an artifact, read off the publisher's tree.
struct Staged {
    /// Relative to the artifact root, with `/` separators.
    path: String,
    bytes: Vec<u8>,
    /// What the source file carried. `std::fs::copy` took these across before
    /// staging did, and a publish is not the place to start normalizing them.
    mode: std::fs::Permissions,
}

/// The generated flattened package, expressed in the same staged-file shape
/// ordinary publication passes to [`put`].
///
/// `name` is the source manifest a message names, because that is the file a
/// publisher edits: the generated manifest [`carried`] reads is derived from it
/// and exists only in memory.
fn stage_flattened(
    directory: &Path,
    name: &str,
    flattened: &crate::flatten::Flattened,
) -> Result<Vec<Staged>, Vec<ResolveError>> {
    let mode = std::fs::metadata(directory.join(MANIFEST))
        .map_err(|error| {
            refusal(
                &crate::spelling::slash(&directory.join(MANIFEST)),
                &format!("cannot read it for its file mode: {error}"),
            )
        })?
        .permissions();
    let mut staged = vec![Staged {
        path: MANIFEST.to_string(),
        bytes: crate::render::render(&flattened.manifest).into_bytes(),
        mode: mode.clone(),
    }];
    // A manifest that names itself holds the taxonomy.
    if !one_file::declared(&flattened.manifest) {
        staged.push(Staged {
            path: "taxonomy.yml".to_string(),
            bytes: flattened.taxonomy.as_bytes().to_vec(),
            mode: mode.clone(),
        });
    }
    staged.extend(flattened.assets.iter().map(|asset| Staged {
        path: asset.path.clone(),
        bytes: asset.bytes.clone(),
        mode: mode.clone(),
    }));
    staged.sort_by(|left, right| left.path.cmp(&right.path));
    integrity(&staged, name)?;
    Ok(staged)
}

/// Referential integrity over the staged artifact: every path the manifest
/// declares and every path a carried document writes, held to the staged set.
///
/// Two readings run here and they answer different questions. [`carried`] reads
/// the `contents` key scalars, which is what a manifest declares.
/// [`references`] reads the bodies of the files the artifact carries, which is
/// what a document points a reader at. The first was
/// [#582](https://github.com/headwater-ai/headwater/issues/582) and the second
/// [#619](https://github.com/headwater-ai/headwater/issues/619), and the gap
/// between them shipped an artifact whose prose named seven files no consumer
/// received. Both collect rather than stopping at the first offender, and both
/// are reported out of one refusal.
///
/// [`reachable`] holds a `contents` path to the publisher's tree, and this
/// holds the same key to the artifact. They are two readings and not one rule
/// twice: `reachable` answers whether a publisher can read what the manifest
/// declares, and a key can pass it and still reach a consumer as a hole. Two
/// mechanisms produce that hole and both were live at
/// [#581](https://github.com/headwater-ai/headwater/issues/581):
///
/// - **The stagers enumerate the manifest differently from each other.**
///   [`crate::flatten::contents`] copies through every source key it does not
///   filter and [`crate::flatten::assets`] writes two of them, so `conformance`
///   was declared by one function and written by neither. That is an engine
///   defect and the instance fix is in `flatten`.
/// - **A declared directory holds no file.** `reachable` admits it — the
///   directory is there and it is a directory — and the walk that carries bytes
///   then carries none, on either publish path. That is a publisher's tree and
///   no fix in this engine removes it, which is why the guard is general and
///   permanent rather than a second per-key check beside [`doctrine_at`].
///
/// **It runs over the staged set in memory, before `put`.** [`doctrine_at`]'s
/// doc comment argues the same placement from `vendor`'s side and the argument
/// here is stronger: nothing has been written when this fires, so `--out` does
/// not exist to be unwound. The alternative — a post-condition over the written
/// artifact — hands a publisher a directory the run has to take back.
///
/// **It reads the manifest out of the staged bytes rather than out of the
/// `Mapping` a caller holds.** [`stage`] rewrites `contents.bundles` into the
/// staged `package.yml` at its end while the in-memory manifest still names the
/// library outside the package, so the staged bytes are the only copy of the
/// manifest the artifact will actually carry. Reading them keeps no second copy
/// of the rewrite rule here.
///
/// **A non-scalar and an empty value are skipped, and that is not a gap.**
/// [`reachable`] refuses both, on both publish paths, above every call of this.
/// Refusing them again would be a second definition of one rule, and the
/// message a publisher reads would depend on which check happened to run first.
///
/// **The declared scalar is resolved into an artifact path before the compare,
/// and comparing the raw string refuses two things a publisher may write.**
/// `headwater/standard` declares `assemblies: assemblies/` and `doctrine:
/// doctrine/`, and a staged path never carries the trailing separator. And
/// [#303](https://github.com/headwater-ai/headwater/issues/303) ruled that
/// `sub/../taxonomy.yml` names `taxonomy.yml` and publishes, because
/// [`reachable`] judges a path by where it resolves rather than by the string a
/// manifest wrote. [`member_path`] is that resolution and the suite pins both.
///
/// **Every bad key is reported, not the first one.** [`reachable`] and
/// [`agrees`] collect for the same stated reason: a second run should not have
/// to discover the second defect.
fn integrity(staged: &[Staged], manifest: &str) -> Result<(), Vec<ResolveError>> {
    let Some(file) = staged.iter().find(|file| file.path == MANIFEST) else {
        return Err(refusal(
            manifest,
            "the staged artifact carries no manifest to read its own members from",
        ));
    };
    let text = String::from_utf8(file.bytes.clone())
        .map_err(|_| refusal(manifest, "the staged manifest is not text"))?;
    let loaded = headwater_yaml::load(&text).map_err(|errors| {
        vec![ResolveError::new(
            ResolveErrorKind::SourceRefused(headwater_yaml::error::render(&errors)),
            manifest,
            "",
            headwater_yaml::Span::default(),
        )]
    })?;
    let Some(map) = loaded.value.as_map() else {
        return Err(refusal(manifest, "the staged manifest is not a mapping"));
    };

    let mut refused = carried(staged, manifest, map).err().unwrap_or_default();
    refused.extend(references(staged, manifest, map).err().unwrap_or_default());
    match refused.is_empty() {
        true => Ok(()),
        false => Err(refused),
    }
}

/// Every path the staged `contents` keys declare, held to the staged set.
///
/// Split out of [`integrity`] so the two readings stay two readings: this one
/// asks what the manifest declares, and [`references`] asks what a carried
/// document writes.
fn carried(staged: &[Staged], manifest: &str, map: &Mapping) -> Result<(), Vec<ResolveError>> {
    let mut refused = Vec::new();
    for entry in &contents_of(map) {
        let key = entry.key.value.as_str();
        let Some(scalar) = entry.value.value.as_scalar() else {
            continue;
        };
        let declared = scalar.text.as_str();
        let Some(member) = member_path(declared) else {
            continue;
        };
        if !held(staged, &member) {
            refused.extend(refusal(
                manifest,
                &format!(
                    "`contents.{key}` names {declared}, and the artifact does not carry it. Every \
                     key a published manifest declares is a path a consumer opens, so publishing \
                     this would ship a manifest naming a member no consumer received. A declared \
                     directory that holds no file is the common way to reach this"
                ),
            ));
        }
    }
    match refused.is_empty() {
        true => Ok(()),
        false => Err(refused),
    }
}

/// The artifact path a declared `contents` scalar names, or `None` where the
/// scalar names nothing inside the artifact.
///
/// A staged path is built out of directory entries, so it carries no `.`
/// segment, no `..` segment and no trailing separator. A declared scalar may
/// carry all three and still be legal, so the compare needs the scalar in the
/// staged form rather than as written.
///
/// `None` covers the two values [`reachable`] has already refused above every
/// call of this — an empty scalar, and a path that climbs above the package —
/// and [`carried`] skips rather than reporting them, so one rule keeps one
/// message.
fn member_path(declared: &str) -> Option<String> {
    lands_inside("", declared)
}

/// Where a path written inside `directory` lands in the artifact, or `None`
/// where it names the artifact root or climbs out of it.
///
/// `directory` is artifact-relative with `/` separators, and empty for a member
/// at the artifact root. The resolution is lexical, because the artifact carries
/// no symlink a publish left undereferenced and the question a reference asks is
/// where the text points.
///
/// **`None` is two answers and the callers want the same thing from both.**
/// [`member_path`] resolves a `contents` scalar against the artifact root, and
/// the two values it can hand back a `None` for — an empty scalar and a path
/// above the package — are the two [`reachable`] has already refused with its
/// own message. [`references`] resolves a link against the directory of the file
/// that wrote it, and a `None` there is a link that deliberately leaves the
/// artifact. Neither is this rule's to report.
fn lands_inside(directory: &str, declared: &str) -> Option<String> {
    let mut parts: Vec<&str> = match directory.is_empty() {
        true => Vec::new(),
        false => directory
            .split('/')
            .filter(|part| !part.is_empty())
            .collect(),
    };
    for part in declared.split('/') {
        match part {
            "" | "." => continue,
            ".." => {
                parts.pop()?;
            }
            other => parts.push(other),
        }
    }
    match parts.is_empty() {
        true => None,
        false => Some(parts.join("/")),
    }
}

/// Whether the staged set holds an artifact path, as a file or as a directory
/// above one.
///
/// A `contents` key and a prose link both name a directory sometimes, and a
/// staged set is a list of files, so a directory is held when a file sits under
/// it. The two readings of [`integrity`] ask this the same way on purpose.
fn held(staged: &[Staged], at: &str) -> bool {
    let prefix = format!("{at}/");
    staged
        .iter()
        .any(|file| file.path == at || file.path.starts_with(&prefix))
}

/// Every reference a carried document writes, held to the staged set.
///
/// [`carried`] reads what the manifest declares and this reads what a document
/// says. They are the same rule over two populations, and until
/// [#619](https://github.com/headwater-ai/headwater/issues/619) only the first
/// ran: a change that dropped members from `headwater/standard` left fifteen
/// links across seven carried files pointing at files no consumer received, and
/// publish reported nothing. The declared half refused a planted `contents`
/// scalar with exit 1 on the same tree, so the gap was measured rather than
/// reasoned.
///
/// # What it reads
///
/// Every staged member whose bytes are text, and every inline Markdown link on a
/// line that no fence and no code span covers. A `.yml` member is read as well
/// as a `.md` one, because a bundle manifest carries prose in its comments and
/// two of them in `headwater/standard` write a link.
///
/// A destination is judged only when it names a path inside the artifact. A
/// scheme, an empty destination and a bare fragment are passed over, and so is a
/// link that climbs out of the artifact: `../../spec/07-…` written for a
/// publisher's own tree is a statement about a directory the artifact never had,
/// and where it climbs clear of the root it is nothing this publish can decide.
///
/// # The recorded population, and why the rule is staged
///
/// The absolute bar — refuse every reference that resolves nowhere — was
/// measured against this repository's own package before it was written, and it
/// refuses `headwater/standard`: 122 references over 51 distinct pairs and 9
/// carried files, naming 23 targets under `spec/`, `evaluations/`,
/// `obligations/` and `decisions/`, **none of which was resolvable in any
/// artifact this project has ever published**. They are links written for the
/// publisher's `docs/` layout, and repairing them needs a ruling on what a
/// doctrine link to a publisher's own specification becomes in a consumer's
/// tree. That ruling is not this rule's.
///
/// So [`RECORDED_REFERENCES`] names the population and this refuses what the
/// population does not hold — the class a publish *creates*, which is the class
/// that shipped the fifteen. **The identity is the pair `(member, resolved
/// target)`**, both artifact-relative, both derived from the source alone, and
/// neither carrying a version or a digest, so a republish of the same source
/// records the same pairs. A pair the record holds and the artifact no longer
/// dangles is not refused either: a repair is not a defect, and the record
/// shrinking is how the population is meant to end.
fn references(staged: &[Staged], manifest: &str, map: &Mapping) -> Result<(), Vec<ResolveError>> {
    let admitted = recorded(map);
    let mut refused = Vec::new();

    // The record is scoped to the artifact it ships in, and a pair naming a
    // member this artifact does not carry is refused rather than ignored. A
    // record that outlives its member is a standing admission: the pair admits
    // nothing today and admits the first document published at that path
    // tomorrow, with nobody having decided that. `publish --assembly` is how a
    // record reaches an artifact it was not written for, because a flattened
    // package takes a new member layout, and `flatten::manifest` drops the key
    // for that reason.
    for (member, target) in &admitted {
        if !held(staged, member) {
            refused.extend(refusal(
                manifest,
                &format!(
                    "`{RECORDED_REFERENCES}` records `{member}` against {target}, and the artifact \
                     does not carry {member}. A record names what one artifact carries, so a pair \
                     whose member never shipped admits nothing today and admits whatever is \
                     published at that path later. Delete the pair, or publish the member it names"
                ),
            ));
        }
    }

    for file in staged {
        let Ok(text) = std::str::from_utf8(&file.bytes) else {
            continue;
        };
        let directory = match file.path.rfind('/') {
            Some(at) => &file.path[..at],
            None => "",
        };
        for written in links(text) {
            let target = destination(&written);
            if target.is_empty() || target.contains("://") || target.starts_with("mailto:") {
                continue;
            }
            let Some(at) = lands_inside(directory, &target) else {
                continue;
            };
            if held(staged, &at) || admitted.contains(&(file.path.clone(), at.clone())) {
                continue;
            }
            let member = &file.path;
            refused.extend(refusal(
                manifest,
                &format!(
                    "`{member}` writes the reference {written}, which names {at}, and the artifact \
                     does not carry it. Every relative reference a published document writes is a \
                     path a consumer follows, so publishing this would ship a document pointing at \
                     a member no consumer received. Repoint the reference, carry the target, or \
                     record the pair under `{RECORDED_REFERENCES}` in the manifest where it \
                     predates this publish"
                ),
            ));
        }
    }
    match refused.is_empty() {
        true => Ok(()),
        false => Err(refused),
    }
}

/// The `(member, target)` pairs a manifest records as resolving nowhere inside
/// the artifact.
///
/// One reading, called by [`references`] on the staged manifest and by
/// [`recorded_references`] on a written artifact, so the gate and the report
/// never disagree about what the key says. A malformed value is skipped rather
/// than refused: the key admits a reference and admitting nothing is the safe
/// direction, so a value nothing can read leaves the reference refused.
fn recorded(map: &Mapping) -> std::collections::BTreeSet<(String, String)> {
    let mut pairs = std::collections::BTreeSet::new();
    let Some(entries) = map
        .get(RECORDED_REFERENCES)
        .and_then(|node| node.value.as_map())
    else {
        return pairs;
    };
    for entry in entries {
        let Some(member) = member_path(entry.key.value.as_str()) else {
            continue;
        };
        let Some(targets) = entry.value.value.as_seq() else {
            continue;
        };
        for target in targets {
            let Some(scalar) = target.value.as_scalar() else {
                continue;
            };
            let Some(at) = member_path(scalar.text.as_str()) else {
                continue;
            };
            pairs.insert((member.clone(), at));
        }
    }
    pairs
}

/// The path a link destination names, with the fragment and the query removed
/// and every percent escape decoded.
///
/// A destination is a URL and a path on disk is not, so `a%20b.md` names
/// `a b.md` and a reader who follows the link opens that file. Reading the
/// escape as written reports a file that is there as a file that is not, which
/// is a refused publish over a correct link. `?` opens a query, which no path
/// carries and no file name here holds.
///
/// A malformed escape stays as written, because a destination this cannot read
/// is one this rule has no business rewriting.
fn destination(written: &str) -> String {
    let path = written
        .split('#')
        .next()
        .unwrap_or_default()
        .split('?')
        .next()
        .unwrap_or_default();
    let bytes = path.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(bytes.len());
    let mut at = 0;
    while at < bytes.len() {
        match bytes[at] {
            b'%' if at + 2 < bytes.len() => {
                let pair = std::str::from_utf8(&bytes[at + 1..at + 3])
                    .ok()
                    .and_then(|text| u8::from_str_radix(text, 16).ok());
                match pair {
                    Some(byte) => {
                        out.push(byte);
                        at += 3;
                    }
                    None => {
                        out.push(bytes[at]);
                        at += 1;
                    }
                }
            }
            byte => {
                out.push(byte);
                at += 1;
            }
        }
    }
    String::from_utf8(out).unwrap_or_else(|_| path.to_string())
}

/// The destination of every inline Markdown link in `text` that no code block
/// and no code span covers.
///
/// A code span, a fenced block and an indented block are read past, because
/// prose about this engine prints a path inside all three, and a rule that
/// refuses a publish over an example is a rule the first publisher it meets
/// turns off. A reference-style link and an HTML anchor are not read, and that
/// is a narrowing this states rather than hides: the population it was measured
/// against writes neither.
///
/// # A fence closes on its own character, and a boolean cannot say that
///
/// The first cut toggled one flag on ` ``` ` or on `~~~`, so a `~~~` line inside
/// a backtick fence closed it, every following line read as prose, and the line
/// that closed the real fence opened a new one. **Everything after an imbalance
/// went unread**, which is a check reporting success while not looking — the
/// failure this whole rule exists to refuse, wearing the other face. A fence
/// therefore remembers the character that opened it and the length of the run,
/// and only a run of the same character at that length or longer closes it. A
/// closing fence carries no information string, so a line with anything else on
/// it stays content.
///
/// **The information string is read at both ends.** CommonMark refuses a
/// backtick run as an opener when the text after it carries a backtick, and the
/// first cut of this tested that at the closing end alone. A line like
/// ` ```a`b ` therefore opened a fence that nothing ever closed, and every line
/// to the end of the file went unread. A tilde run takes any information string,
/// so the rule belongs to the backtick.
///
/// # An indented block is code here, and the boundary is deliberate
///
/// Four spaces after a blank line open an indented code block, and this reads
/// past one for the same reason it reads past a fence: `CLAUDE.md` and this
/// repository's specification both print a command that way. The narrowing is
/// that CommonMark opens no indented block inside a list item, and this does, so
/// a link written in a list continuation indented four spaces is not read. A
/// missed reference is the cost, and a refused publish over a printed example is
/// what it buys.
fn links(text: &str) -> Vec<String> {
    let mut found = Vec::new();
    // The character that opened the fence and the length of its run, where one
    // is open.
    let mut fence: Option<(char, usize)> = None;
    let mut indented = false;
    let mut previous_blank = true;
    for line in text.lines() {
        let opener = line.trim_start();
        if let Some((character, length)) = fence {
            let run = opener.chars().take_while(|held| *held == character).count();
            if run >= length && opener.trim_start_matches(character).trim().is_empty() {
                fence = None;
            }
            continue;
        }
        let blank = opener.is_empty();
        let deep = line.starts_with("    ") || line.starts_with('\t');
        if !blank {
            if deep && (indented || previous_blank) {
                indented = true;
                previous_blank = false;
                continue;
            }
            indented = false;
        }
        previous_blank = blank;
        for character in ['`', '~'] {
            let run = opener.chars().take_while(|held| *held == character).count();
            if run < 3 {
                continue;
            }
            // The same information-string rule the closer already applies, on
            // the other end. CommonMark refuses a backtick run as an opener when
            // the text after it carries a backtick, because that text would be
            // ambiguous with a code span. Reading it as an opener here opens a
            // fence that nothing ever closes, and **every line to the end of the
            // file then goes unread** — the invisibility this rule exists to
            // refuse, reached through the one end that had no test. A tilde run
            // takes any information string, so the rule is the backtick's alone.
            if character == '`' && opener.trim_start_matches('`').contains('`') {
                continue;
            }
            fence = Some((character, run));
            break;
        }
        if fence.is_some() {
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

/// What a published artifact records under [`RECORDED_REFERENCES`], as
/// `<member> -> <target>` lines in a stable order.
///
/// The report half of [`references`]. A publish refuses a dangling reference the
/// record does not hold and says nothing about it; this is how a publisher is
/// told what the record admits, and it reads the manifest the artifact carries
/// rather than a second copy of the key. An artifact whose manifest does not
/// read yields nothing, because the publish that wrote it has already been
/// through [`integrity`] and a refusal is not this function's to raise.
pub fn recorded_references(artifact: &Path) -> Vec<String> {
    let Ok(text) = std::fs::read_to_string(artifact.join(MANIFEST)) else {
        return Vec::new();
    };
    let Ok(loaded) = headwater_yaml::load(&text) else {
        return Vec::new();
    };
    let Some(map) = loaded.value.as_map() else {
        return Vec::new();
    };
    recorded(map)
        .into_iter()
        .map(|(member, target)| format!("{member} -> {target}"))
        .collect()
}

/// Which kind of thing a `contents` key's reader opens.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Kind {
    File,
    Directory,
}

impl Kind {
    /// The kind a path on disk is, where it is one of these two.
    pub(crate) fn of(at: &Path) -> Kind {
        match at.is_dir() {
            true => Kind::Directory,
            false => Kind::File,
        }
    }

    pub(crate) fn name(self) -> &'static str {
        match self {
            Kind::File => "file",
            Kind::Directory => "directory",
        }
    }
}

/// What the reader of a `contents` key opens at the path that key names.
///
/// Each row was read off the verb that reads the key, and not off the manifest
/// or off [distribution and federation](../../../../docs/spec/distribution-and-federation.md):
///
/// - `taxonomy` is a file: [`taxonomy_source`] hands it to [`crate::source::load`],
///   which is `read_to_string`.
/// - `conformance` is a file: `headwater_conformance::set` reads it with
///   `read_to_string`. The key is a literal here rather than that crate's
///   constant, because `headwater-conformance` depends on this crate and the
///   dependency cannot run the other way.
/// - `bundles` is a directory: [`stage`] reads it with [`read_tree`], which is
///   `read_dir`, and the resolver then reads `<bundles>/<name>/bundle.yml`.
/// - `assemblies` is a directory: [`crate::assembly::read`] opens a named
///   recipe under it.
/// - `migrations` is a directory: [`crate::migration::at`] reads it with
///   `read_dir` and globs `*.yml` out of it.
/// - `doctrine` is a directory: [`doctrine_at`] resolves it against the fetched
///   artifact inside [`vendor`], and the CLI names the installed path. That
///   reader opens a listing and never a file.
/// - `templates` is a directory: [`crate::template::holds`] globs `*.md` out of
///   it, and `crate::flatten::assets` walks the same path for an assembly.
///
/// **A key that is not here keeps the existence check and nothing more.** That
/// is the seam of this table. [`reachable`] still walks the keys the manifest
/// declares rather than this list, so a key nobody reads yet is held to being
/// there, and gains a kind on the day something reads it. Adding a row here is
/// the whole change that takes. `doctrine` is the row that arrived that way, and
/// `templates` is the second, with
/// [#378](https://github.com/headwater-ai/headwater/issues/378) as the reader
/// that took it.
///
/// [`crate::flatten::members`] reads the same table for the same reason, so a
/// flattening publish carries a member as the kind its reader opens rather than
/// as whatever the walk that carries it happened to be written for.
pub(crate) fn required_kind(key: &str) -> Option<Kind> {
    match key {
        "taxonomy" | "conformance" => Some(Kind::File),
        BUNDLES | ASSEMBLIES | DOCTRINE | TEMPLATES | crate::migration::CONTENTS_KEY => {
            Some(Kind::Directory)
        }
        _ => None,
    }
}

/// Every path the manifest's `contents` declares, held to the tree.
///
/// [Distribution and federation](../../../../docs/spec/distribution-and-federation.md#publishing):
/// *"Every `contents` path a publisher writes is read. `taxonomy`, `bundles`,
/// `assemblies`, `conformance` and `migrations` each reach a verb. A key that
/// no verb reads is a claim that a publisher makes and a consumer never sees."* This is that
/// sentence, and it reads the keys the manifest declares rather than a list
/// written here, so a key added to a manifest is covered on the day it arrives.
///
/// **The escape is checked by where a path resolves, not by the string a
/// manifest writes.** [#303] found two mechanisms a lexical check over the
/// declared string could not see: `sub/../taxonomy.yml` never leaves the
/// package and used to be refused for it, and a symlink whose declared name
/// carries no `..` at all can still resolve anywhere `read_tree` will then
/// follow and copy. [`settled`] resolves what is on disk before the compare,
/// so a symlink is judged by its target and a `..` that returns is not an
/// escape. `contents.bundles` may still resolve outside the package, because
/// [`publish`] carries what it points at inside and rewrites the scalar — but
/// the bound is `root`, not the filesystem: a bundle library lives somewhere
/// in this repository or it is refused, and `bundles: /` is one of the cases a
/// fixture pins. No other key has a rewrite, so a path that reaches a consumer
/// in the published manifest at all is the one thing [distribution and federation](../../../../docs/spec/distribution-and-federation.md) says no artifact
/// carries.
///
/// [#303]: https://github.com/headwater-ai/headwater/issues/303
///
/// **The kind is checked as well as the existence**, against
/// [`required_kind`]. `exists` answers presence and not kind, so a `bundles`
/// naming a file passed it, [`stage`] then took the arm that is right for a
/// bundles directory inside the package, and the publish exited 0 with an
/// artifact that carried no bundle at all — 39 members down to 3 on this
/// repository's own package, with the published manifest still naming the file.
/// A `conformance` naming a directory published the same way and failed on the
/// machine of whoever installed it.
///
/// **The empty value is refused first, and the kind check cannot stand in for
/// it.** `join("")` is the package directory, which exists and which *is* a
/// directory, so `bundles: ""` and `migrations: ""` satisfy a kind check that
/// requires one. `migrations: ""` then reaches [`crate::migration::at`], which
/// reads the package directory and globs the manifest itself as a payload. Only
/// an arm of its own catches an empty value, and it runs before the escape, the
/// existence and the kind.
///
/// `contents.migrations` is read twice over, here for existence and kind and by
/// [`crate::migration::at`] for its payloads. This one runs first, so its
/// refusal is the one a publisher sees and that one is a second reading of a
/// path rather than a second definition of a rule.
///
/// **Every bad key is reported, not the first one.** [`agrees`] collects for the
/// same reason: a second run should not have to discover the second defect.
fn reachable(
    root: &Path,
    manifest: &str,
    directory: &Path,
    contents: &Mapping,
) -> Result<(), Vec<ResolveError>> {
    let mut refused = Vec::new();
    let real_directory = settled(directory);
    let real_root = settled(root);
    for entry in contents {
        let key = entry.key.value.as_str();
        // A value that is not a scalar used to be skipped here, and skipping it
        // meant neither rule below ran over it. A sequence holding `../../x`
        // reached a published manifest with the `..` in it, and one naming a
        // file that is not there published an artifact with a hole where the key
        // points, both at exit 0. Nothing downstream reads it either: `stage`
        // rewrites `bundles` alone, so there is no reader for whom a list of
        // paths under any key would mean anything.
        let Some(scalar) = entry.value.value.as_scalar() else {
            refused.extend(refusal(
                manifest,
                &format!(
                    "`contents.{key}` is not a path. Every value under `contents` names one file \
                     or one directory inside the package, and a publish reads each one before it \
                     writes anything"
                ),
            ));
            continue;
        };
        let declared = scalar.text.as_str();
        if declared.is_empty() {
            refused.extend(refusal(
                manifest,
                &format!(
                    "`contents.{key}` is empty. Every value under `contents` names one file or \
                     one directory inside the package, and an empty value names the package \
                     directory itself, which is neither. Write the path the key points at, or \
                     take the key out"
                ),
            ));
            continue;
        }
        let at = directory.join(declared);
        let real_at = settled(&at);
        let escapes = !at_or_inside(&real_directory, &real_at);
        if key != BUNDLES {
            if escapes {
                refused.extend(refusal(
                    manifest,
                    &format!(
                        "`contents.{key}` names {declared}, which resolves outside the package. \
                         Only `contents.{BUNDLES}` may name a path outside the package, because \
                         publishing carries what that one points at inside the artifact and \
                         rewrites the scalar. Every other key would reach a consumer with a path \
                         it cannot follow, whether the manifest wrote the `..` itself or a \
                         symlink resolves to one"
                    ),
                ));
                continue;
            }
        } else if !at_or_inside(&real_root, &real_at) {
            refused.extend(refusal(
                manifest,
                &format!(
                    "`contents.{BUNDLES}` names {declared}, which resolves outside this \
                     repository. A bundle library may sit anywhere inside it, because publishing \
                     carries it inside the artifact — it may not sit outside the tree the \
                     publish is reading"
                ),
            ));
            continue;
        }
        if !at.exists() {
            let outside = match escapes {
                true => {
                    " A package directory copied out of the tree that holds its bundle library is \
                     not that tree. Publish from the tree the manifest was written for, or take a \
                     published artifact with `headwater taxonomy vendor`."
                }
                false => "",
            };
            refused.extend(refusal(
                manifest,
                &format!(
                    "`contents.{key}` names {declared}, and it is not there. A publish reads \
                     every path a manifest declares before it writes anything, so a key that \
                     names nothing on disk stops it.{outside}"
                ),
            ));
            continue;
        }
        let Some(needed) = required_kind(key) else {
            continue;
        };
        let found = Kind::of(&at);
        if found != needed {
            let (found, needed) = (found.name(), needed.name());
            refused.extend(refusal(
                manifest,
                &format!(
                    "`contents.{key}` names {declared}, which is a {found}. The verb that reads \
                     `contents.{key}` reads a {needed}, so publishing this would ship a key that \
                     is there and cannot be read"
                ),
            ));
        }
    }
    match refused.is_empty() {
        true => Ok(()),
        false => Err(refused),
    }
}

/// The whole artifact, in memory, before `out` exists.
///
/// The package directory, then the bundles where the manifest points them
/// outside it, then the manifest with that one scalar rewritten. The rewrite
/// replaces the staged bytes rather than writing over a file that was just
/// copied, so the manifest reaches the tree once.
///
/// The bundles take the place `bundles/` in the artifact, and the package can
/// hold files there too. [`one_file_for_each_path`] refuses two different files
/// at one path, because the later one would replace the other. It also refuses a
/// folder of the package that would add an unchecked file there, because
/// [`shipped`] and each check of a bundle read the library alone.
///
/// [`reachable`] ran here and now runs in [`publish`], above the first reader of
/// a declared path. Nothing calls this without that call before it.
fn stage(
    root: &Path,
    directory: &Path,
    manifest: &Mapping,
) -> Result<Vec<Staged>, Vec<ResolveError>> {
    let name = manifest_name(root, directory);

    let mut staged = Vec::new();
    let package_boundary = settled(directory);
    read_tree(directory, "", &package_boundary, &mut staged)
        .map_err(|why| refusal(&display(root, directory), &why))?;

    let Some(bundles) = manifest
        .get("contents")
        .and_then(|node| node.value.as_map())
        .and_then(|contents| contents.get(BUNDLES))
    else {
        return Ok(staged);
    };
    let Some(scalar) = bundles.value.as_scalar() else {
        return Err(refusal(&name, "`contents.bundles` is not a path"));
    };
    if !leaves(&scalar.text) {
        // A path that stays inside was read with everything else, and it keeps
        // the name the manifest wrote, so that name is where the bundles are.
        staged.retain(|file| !a_bundles_own_corpus(&file.path, &scalar.text));
        return Ok(staged);
    }

    // The bundles walk is held to `root`, not to `directory`: `reachable`
    // already refused a `contents.bundles` that resolves outside the
    // repository, so a symlink this walk meets inside that bound is a path
    // the same rule already let through.
    let repo_boundary = settled(root);
    let at = directory.join(&scalar.text);
    let mut library = Vec::new();
    read_tree(&at, BUNDLES, &repo_boundary, &mut library).map_err(|why| refusal(&name, &why))?;
    // The bundles walk wrote everything under `BUNDLES`, which is where the
    // rewrite below points the manifest, so that is the prefix the exception is
    // read against. Before the two walks are compared, because a file that no
    // artifact carries is at no path of one.
    staged.retain(|file| !a_bundles_own_corpus(&file.path, BUNDLES));
    library.retain(|file| !a_bundles_own_corpus(&file.path, BUNDLES));
    one_file_for_each_path(
        root,
        directory,
        &contents_of(manifest),
        &at,
        &mut staged,
        &library,
    )?;
    staged.append(&mut library);

    let Some(at) = staged.iter().position(|file| file.path == MANIFEST) else {
        return Err(refusal(&name, "the package carries no manifest to rewrite"));
    };
    let source = String::from_utf8(staged[at].bytes.clone())
        .map_err(|_| refusal(&name, "the manifest is not text"))?;
    let rewritten = splice(&source, bundles.span, BUNDLES).ok_or_else(|| {
        refusal(
            &name,
            "`contents.bundles` does not lie inside the manifest it was read from",
        )
    })?;
    staged[at].bytes = rewritten.into_bytes();
    Ok(staged)
}

/// Leave one file for each path of the artifact, or refuse.
///
/// `library` was read from `at`, outside the package, and `staged` from
/// `directory`. A path in both is refused where the bytes differ (#2863), and
/// every such path is reported, because each one is a separate edit. Where the
/// bytes are the same nothing is lost, and the entry of the library is the one
/// that stays. A `contents.bundles` that leaves the package and returns reads
/// one file twice, so a path in both is not a mistake by itself. The flattening
/// publish holds the same rule in `one_member_for_each_path`.
///
/// A file of the package that is left at `bundles/<name>/` is at a path that
/// the library does not fill. Where [`covered`] finds no key for it, its
/// folder is refused (#2912), once for all its files, and with a `bundle.yml` or
/// without one: a template that nothing checked can be in a folder whose name
/// the library has too. A file directly below `bundles/` is in no bundle, and it
/// ships. The folders and the clashes are one refusal, so one run reports both.
///
/// A file at a path where the other walk has a directory is not compared here:
/// [`put`] cannot write that artifact, so it is never lost in silence.
fn one_file_for_each_path(
    root: &Path,
    directory: &Path,
    contents: &Mapping,
    at: &Path,
    staged: &mut Vec<Staged>,
    library: &[Staged],
) -> Result<(), Vec<ResolveError>> {
    let shipped: HashMap<&str, &[u8]> = library
        .iter()
        .map(|file| (file.path.as_str(), file.bytes.as_slice()))
        .collect();
    let mut refused = Vec::new();
    let keys: Vec<(&str, PathBuf)> = contents
        .into_iter()
        .filter_map(|entry| {
            let declared = entry.value.value.as_scalar()?;
            Some((entry.key.value.as_str(), directory.join(&declared.text)))
        })
        .collect();
    // Each refused folder, with its first file.
    let mut unread = std::collections::BTreeMap::new();
    staged.retain(|file| {
        let Some(bytes) = shipped.get(file.path.as_str()) else {
            let mut segments = file.path.splitn(3, '/');
            if let (Some(BUNDLES), Some(folder), Some(rest)) =
                (segments.next(), segments.next(), segments.next())
            {
                let a_bundle =
                    shipped.contains_key(format!("{BUNDLES}/{folder}/{BUNDLE}").as_str());
                if !covered(&keys, &directory.join(&file.path), rest, a_bundle) {
                    unread
                        .entry(folder.to_string())
                        .or_insert_with(|| rest.to_string());
                }
            }
            return true;
        };
        if *bytes != file.bytes.as_slice() {
            // The library was staged under `bundles/`, so the rest is its path.
            let below = file.path.split_once('/').map_or("", |(_, below)| below);
            refused.extend(refusal(
                &manifest_name(root, directory),
                &format!(
                    "two different files would be written to `{}`: `{}`, and `{}`, which \
                     `contents.{BUNDLES}` carries. One would replace the other. Rename one of \
                     them, or take one out",
                    file.path,
                    display(root, &directory.join(&file.path)),
                    display(root, &at.join(below))
                ),
            ));
        }
        false
    });
    for (folder, first) in unread {
        refused.extend(refusal(
            &manifest_name(root, directory),
            &format!(
                "`{}/` has files that the publish did not check as files of a bundle, and the \
                 artifact would carry them there. The first one is `{first}`. The publish reads \
                 the bundles in `{library}/`, which `contents.{BUNDLES}` names. Move those files \
                 to `{library}/{folder}/`, or take them out of the package",
                display(root, &directory.join(BUNDLES).join(&folder)),
                library = display(root, at)
            ),
        ));
    }
    match refused.is_empty() {
        true => Ok(()),
        false => Err(refused),
    }
}

/// Whether a key of `contents` accounts for a file of the package that the
/// artifact would carry at `bundles/<name>/<rest>`.
///
/// `at` is the file, `keys` is each key of `contents` with the path that it
/// names, and `a_bundle` is whether the library has a bundle `<name>`.
/// `contents.bundles` is one of the keys, because it can leave the package and
/// return to a folder below `bundles/`.
///
/// Two files are for a reader of bundles, and a key above them does not answer
/// for that reader. A `bundle.yml` makes the folder a bundle that a consumer can
/// select, and a file that the publish resolved as one is in the library at this
/// path. A template of a bundle is a `*.md` file directly in its `templates/`,
/// and [`crate::template`] reads it there only where `contents.templates` names
/// that folder itself.
fn covered(keys: &[(&str, PathBuf)], at: &Path, rest: &str, a_bundle: bool) -> bool {
    if rest == BUNDLE {
        return false;
    }
    let file = entry_at(at);
    let below = rest
        .strip_prefix(TEMPLATES)
        .and_then(|rest| rest.strip_prefix('/'));
    let template = a_bundle
        && below.is_some_and(|name| {
            !name.contains('/') && Path::new(name).extension().is_some_and(|kind| kind == "md")
        });
    keys.iter().any(|(key, named)| {
        let place = settled(named);
        match template {
            true => *key == TEMPLATES && file.parent() == Some(place.as_path()),
            false => at_or_inside(&place, &file) || entry_at(named) == file,
        }
    })
}

/// Where the entry of a directory is, with the entry itself not followed. A link
/// is a file of the folder that holds it, and a reader of that folder reads it.
fn entry_at(path: &Path) -> PathBuf {
    match (path.parent(), path.file_name()) {
        (Some(folder), Some(name)) => settled(folder).join(name),
        _ => settled(path),
    }
}

/// Whether a staged path is a bundle's own reference corpus, which is the one
/// exception to publication taking the package directory whole.
///
/// **`at` is where the bundles sit inside the artifact**, and it is not always
/// [`BUNDLES`]: a `contents.bundles` that leaves the package is rewritten to
/// `bundles` by [`stage`], and one that stays inside keeps the name the
/// manifest wrote. A bundle root is one segment under that, so what this
/// answers to is `<at>/<bundle>/fixtures/…` and nothing else. A `fixtures`
/// directory elsewhere in the package, or deeper inside a bundle, is carried
/// like any other file, because [distribution and federation](../../../../docs/spec/distribution-and-federation.md) states the exception over one path
/// rather than over a name. A *file* named `fixtures` at a bundle root is
/// carried too, because the exception is a directory.
///
/// [#518]: https://github.com/headwater-ai/headwater/issues/518
fn a_bundles_own_corpus(path: &str, at: &str) -> bool {
    let at = at.trim_start_matches("./").trim_end_matches('/');
    let inside = match at.is_empty() || at == "." {
        true => path,
        false => match path
            .strip_prefix(at)
            .and_then(|rest| rest.strip_prefix('/'))
        {
            Some(rest) => rest,
            None => return false,
        },
    };
    let mut segments = inside.split('/');
    let _bundle = segments.next();
    matches!(
        (segments.next(), segments.next()),
        (Some(FIXTURES), Some(_))
    )
}

/// Read a directory tree into the staged set, under a prefix inside the
/// artifact.
///
/// **Every entry is judged by where it resolves, not by what its own name
/// says**, the same rule [`reachable`] already holds a declared `contents`
/// path to. `contents` only names what a manifest chose to write down, and
/// this walk reads whatever is actually under the directory whether a key
/// names it or not — [#303] planted a symlink under a package directory that
/// no manifest key declared, and this walk carried it into the artifact as an
/// ordinary file, dereferenced. `boundary` is [`settled`] once by the caller:
/// the package directory for the main walk, `root` for the bundles walk,
/// matching the wider bound [`reachable`] holds `contents.bundles` to.
///
/// [#303]: https://github.com/headwater-ai/headwater/issues/303
fn read_tree(
    from: &Path,
    prefix: &str,
    boundary: &Path,
    into: &mut Vec<Staged>,
) -> Result<(), String> {
    let mut entries: Vec<PathBuf> = std::fs::read_dir(from)
        .map_err(|error| format!("cannot read {}: {error}", from.display()))?
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .collect();
    entries.sort();
    for entry in entries {
        // A name that is not UTF-8 used to be skipped, and the file then left no
        // trace anywhere: not in the artifact, not in the record, not in the
        // count the verb prints, and not in the exit code. A publisher whose
        // claim is that everything is read before anything is written cannot
        // drop a file it did not read, and the release record has nowhere to put
        // a path that is not text. `to_string_lossy` is good enough for a
        // message and is not good enough for a member path, which is the whole
        // asymmetry.
        let Some(name) = entry.file_name().and_then(|name| name.to_str()) else {
            return Err(format!(
                "cannot carry {}: the name is not UTF-8, and every path in a release record is \
                 text. Rename it, or take it out of the package",
                entry.display()
            ));
        };
        let path = match prefix.is_empty() {
            true => name.to_string(),
            false => format!("{prefix}/{name}"),
        };
        if !at_or_inside(boundary, &settled(&entry)) {
            return Err(format!(
                "cannot carry {}: it resolves outside the tree a publish may read from, whether \
                 the entry itself is a symlink or an ancestor of it is. A publish carries only \
                 what a package or its declared bundle library contains, dereferenced or not. \
                 Point it inside that tree, or take it out of the package",
                entry.display()
            ));
        }
        if entry.is_dir() {
            read_tree(&entry, &path, boundary, into)?;
            continue;
        }
        // A named pipe, a socket or a device is refused before it is opened,
        // because a pipe with no writer blocks its reader for ever and a device
        // can be read for ever (#1366). `metadata` follows a link, so a link to
        // a regular file inside the boundary still publishes.
        let meta = std::fs::metadata(&entry)
            .map_err(|error| format!("cannot read {}: {error}", entry.display()))?;
        if !meta.is_file() {
            return Err(format!(
                "{} is not a regular file, and a publish carries only regular files. Take it \
                 out of the package",
                entry.display()
            ));
        }
        let bytes = std::fs::read(&entry)
            .map_err(|error| format!("cannot read {}: {error}", entry.display()))?;
        let mode = meta.permissions();
        into.push(Staged { path, bytes, mode });
    }
    Ok(())
}

/// The suffix a publish appends to `--out` to name the directory it assembles an
/// artifact in before it moves that artifact into place.
///
/// It is the free-path analogue of [`STAGING`], and it needs a guard that
/// [`STAGING`] does not. A `vendor` target is a directory under `.headwater/packages/` whose
/// name a manifest declares, and `~` is 0x7E, above every byte
/// `names_a_package` admits, so no package can be named into that path. `--out`
/// has no grammar at all, so the reservation has to be stated: [`found::observe`]
/// refuses an `--out` whose final component ends in this suffix, and that
/// refusal is what makes the path below a path this verb owns rather than a path
/// a publisher might have chosen.
pub const OUT_STAGING: &str = "~staging";

/// The directory a publish assembles `--out`'s artifact in, or `None` for a
/// path that has no final component to append to.
///
/// A **sibling** of `--out`, and both halves of that matter. The rename at the
/// end is then a rename inside one directory, so it is on one filesystem by
/// construction and cannot report `EXDEV` for a reason the caller could have
/// avoided. And the parents `create_dir_all` makes to reach the staging
/// directory are exactly the parents `--out` needs, so the swap needs no second
/// directory pass and [`found::Found::unwind`] still finds the chain it observed
/// to be absent.
///
/// `None` is `--out /` and `--out foo/..`: paths with no final component, where
/// appending would produce a child rather than a sibling and the rename would be
/// a directory moved onto its own parent. [`deliver`] writes those the way this
/// verb always wrote every path, because a new refusal for a path that publishes
/// today would be a regression bought with nothing.
fn out_staging(out: &Path) -> Option<PathBuf> {
    let mut name = out.file_name()?.to_os_string();
    name.push(OUT_STAGING);
    Some(out.with_file_name(name))
}

/// Put the artifact at `--out`, having assembled every byte of it somewhere else
/// first.
///
/// # What this is for
///
/// [`put`] writes an artifact one file at a time and [`release::RECORD`] last,
/// so a publish killed inside it used to leave files at `--out` with no record —
/// the state [`found::held`]'s second arm reports, and the state
/// [#485](https://github.com/headwater-ai/headwater/issues/485) asked for a flag
/// to delete. The flag that issue asked for cannot be written: the predicate
/// that would fire it is *files at `--out` and no record*, which is
/// byte-for-byte what a directory holding somebody's unrelated work looks like,
/// so it would be a recursive delete on a directory about which the run has
/// established nothing. The window is closed here instead, and then on this path
/// there is nothing to clear. The one path where a kill still leaves files is
/// the mount fallback below, and there the residue says whose it is, which is
/// what [`clear_killed`] fires on.
///
/// [`vendor`] already argued this and its doc comment named this verb as the
/// weaker case. The two now stage the same way.
///
/// # The four ways a rename can refuse, all four measured
///
/// Onto an **empty** directory it succeeds, and [`found::observe`] has already
/// established that `--out` is empty or absent, so the ordinary path is the one
/// that works. Onto a **non-empty** directory it is `ENOTEMPTY`, which is only
/// reachable when something filled `--out` between the observation and here; the
/// run refuses, having written nothing into `--out`. Onto a **mount point** it is
/// `EBUSY`, because the kernel will not move a directory over a mount, and
/// `EXDEV` is the same shape from the other side. Publishing into a mounted
/// volume works today and is a thing continuous integration does, so those two
/// fall back to writing straight into `--out` rather than refusing. That
/// fallback is the one configuration where a killed publish can still leave
/// files at `--out`, and it is why [`found::held`] names a mount point rather
/// than claiming the guarantee without one.
///
/// On **Windows**, a handle that anything holds on a file or directory below
/// the assembly refuses the rename with `ERROR_ACCESS_DENIED` (os error 5).
/// Run `49905506667` of `engine-windows.yml` met it in `tests/json.rs`, where
/// a census walk of the same test binary was listing the staging directory,
/// and an indexer, a virus scan or an editor's file watcher holds the same
/// kind of handle on an adopter's machine. Such a holder lets go, so
/// [`rename_into_place`] tries again for a bounded number of tries (#2432)
/// and refuses as the non-empty case does when the holder stays. The case
/// `a_rename_waits_out_a_handle_held_below_the_directory` holds it on the
/// Windows job.
///
/// # What removes the staging directory
///
/// Every exit path here calls [`clear_staging`], including the successful one:
/// the rename takes `<out>~staging/`[`ASSEMBLY`] and leaves `<out>~staging`
/// itself, holding its marker, to be swept. A run killed anywhere leaves the
/// directory behind, so the next run sweeps it before it writes — a file an
/// earlier run left there would otherwise be carried into an artifact that
/// nothing staged.
///
/// **That sweep refuses rather than guesses**, and [`clear_staging`] carries the
/// argument. A publish removes a directory at that path only when the directory
/// holds the [`MARKER`] a publish writes into it before it writes anything else.
/// Anything else there is somebody's, and the run refuses with a message naming
/// the path.
///
/// # The one clear that does not come first
///
/// The mount branch used to clear the staging directory as its first act, so
/// that a failed direct write left one directory behind rather than two. That
/// put the only removal of the marker one line *before* the only write that is
/// not atomic, and a kill in between left files at `--out` with nothing on disk
/// saying whose they were — the undecidable state the flag
/// [#485](https://github.com/headwater-ai/headwater/issues/485) first asked for
/// was refused for, in the one configuration that still reaches it. Keeping the
/// pair alive across that write is what [`clear_killed`] reads, and it is why
/// that flag is decidable where the first one was not.
///
/// So that branch clears afterwards instead, on the success path and the
/// failure path alike, and it writes [`DIRECT`] beside the marker first.
/// Nothing is traded for it: a direct write that fails for any other reason
/// still leaves no staging directory, because the clear runs before the error
/// is returned rather than after it. What the pair of files buys over the
/// marker alone is in [`DIRECT`], and [`found::held`] is what reads them.
fn deliver(
    root: &Path,
    out: &Path,
    staged: &[Staged],
    manifest: &Mapping,
) -> Result<(Release, Delivery), Vec<ResolveError>> {
    let named = display(root, out);
    let Some(staging) = out_staging(out) else {
        let record = write_artifact(&named, out, staged, manifest)?;
        return Ok((record, Delivery::Direct(Direct::NoSibling)));
    };
    clear_staging(&staging).map_err(|why| refusal(&display(root, &staging), &why))?;
    let assembled = staging.join(ASSEMBLY);
    if let Err(why) = claim_staging(&staging) {
        return Err(refusal(&display(root, &staging), &why));
    }
    let record = match write_artifact(&named, &assembled, staged, manifest) {
        Ok(record) => record,
        Err(errors) => {
            let _ = clear_staging(&staging);
            return Err(errors);
        }
    };
    match rename_into_place(&assembled, out) {
        Ok(()) => {
            let _ = clear_staging(&staging);
            Ok((record, Delivery::Renamed))
        }
        Err(unmoved) if carries_a_mount(&unmoved.error) => {
            // The staging directory and its marker outlive the write below,
            // because that write is the one that is not atomic and a kill
            // inside it is the one state nothing else on disk explains. See
            // `claim_direct`.
            if let Err(why) = claim_direct(&staging, out) {
                let _ = clear_staging(&staging);
                return Err(refusal(&display(root, &staging), &why));
            }
            let written = write_artifact(&named, out, staged, manifest);
            let _ = clear_staging(&staging);
            let record = written?;
            Ok((
                record,
                Delivery::Direct(Direct::Mount {
                    error: unmoved.error.to_string(),
                }),
            ))
        }
        Err(unmoved) => {
            let _ = clear_staging(&staging);
            Err(refusal(&named, &unmoved_into_place(&unmoved)))
        }
    }
}

/// What [`deliver`] says when the assembled artifact cannot be renamed onto
/// `--out` for a reason other than a mount.
fn unmoved_into_place(unmoved: &Unmoved) -> String {
    format!(
        "the artifact was assembled beside it and cannot be moved into place: {unmoved}. \
         Nothing was written into the output directory. Publish into a directory that does \
         not exist yet"
    )
}

/// How the artifact reached `--out`, decided by [`deliver`] and reported by
/// whoever ran the publish.
///
/// # Why this travels beside the record rather than inside it
///
/// [`release::Release`] is what [`release::render`] writes into `release.yml`
/// and what [`release::at`] reads back, so a field added there would enter the
/// published artifact and move the digest a consumer pins. This is a fact about
/// the *act* of publishing on one machine, not about the artifact, so it leaves
/// [`deliver`] as the second half of a pair and never as a member of the record.
///
/// # Why both values are reported and not only the weaker one
///
/// A signal that appears only when the weaker path is taken cannot be told
/// apart from an engine too old to know the difference, which is the same
/// absence-read-as-satisfaction defect one level up.
/// [`release::document`] therefore writes `delivery` on every publish, with
/// `renamed` for the atomic path and `direct` for both fallbacks.
/// [#664](https://github.com/headwater-ai/headwater/issues/664) is the issue,
/// where a publish into a mount point wrote the whole artifact by the weaker
/// route and said so nowhere on any of its three surfaces.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Delivery {
    /// The artifact was assembled beside `--out` and moved into place by one
    /// `rename(2)`. A run killed at any moment leaves `--out` either untouched
    /// or complete.
    Renamed,
    /// The artifact was written file by file straight into `--out`. A run killed
    /// during the write leaves files there with no release record, and leaves
    /// [`MARKER`] and [`DIRECT`] together beside them, which is what lets
    /// `found::held` tell the next run that those files are a killed
    /// publish's rather than that it cannot tell.
    Direct(Direct),
}

/// Why a publish wrote straight into `--out`.
///
/// **There are two of these arms and not one.** The mount point is the one
/// [#664](https://github.com/headwater-ai/headwater/issues/664) names; the
/// missing sibling is the one it does not, and a fix that wired only the first
/// would leave a second silent fallback behind.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Direct {
    /// `--out` has no final path component, so no `<out>~staging` sibling can be
    /// formed to assemble in. `--out /` and `--out foo/..` are the shapes.
    ///
    /// Presently unreachable through the command line — `found::observe` refuses
    /// `foo/..` because the directory it resolves to is not empty, and `/`
    /// refuses on permissions — which is why it is wired rather than left: it is
    /// unreachable by accident and not by argument.
    NoSibling,
    /// The rename onto `--out` was refused, and the refusal was one
    /// [`carries_a_mount`] classifies: `--out` is a mount point, or it is on
    /// another filesystem. The error is carried so the report can quote the
    /// kernel rather than paraphrase it.
    Mount { error: String },
}

impl Delivery {
    /// The value `delivery` takes in the JSON document.
    ///
    /// Two values and never three: a consumer asks whether the publish it just
    /// ran carried the atomicity guarantee, and both reasons for not carrying it
    /// answer that question the same way. The reason is prose on standard error,
    /// where a person reads it.
    pub fn wire(&self) -> &'static str {
        match self {
            Delivery::Renamed => "renamed",
            Delivery::Direct(_) => "direct",
        }
    }

    /// What a publisher is told, where the artifact did not arrive by a rename.
    ///
    /// `None` for the atomic path, because a line printed by every publish is a
    /// line nobody reads on the publish that loses something.
    pub fn shortfall(&self) -> Option<String> {
        let reason = match self {
            Delivery::Renamed => return None,
            Delivery::Direct(Direct::NoSibling) => "the output path has no final component, so \
                 the artifact could not be assembled at a sibling path beside it"
                .to_string(),
            Delivery::Direct(Direct::Mount { error }) => format!(
                "the output path is a mount point or lies on another filesystem, so the \
                 assembled artifact could not be moved into it: {error}"
            ),
        };
        Some(reason)
    }
}

/// The subdirectory of the staging directory that the artifact is assembled in.
///
/// The marker is what makes the removal decidable, and the marker must not reach
/// the artifact, so the two live at different depths rather than side by side.
/// The rename then moves `<out>~staging/assembly` onto `--out` and leaves the
/// marker behind at `<out>~staging`, which is the path that is then removed —
/// still carrying its marker at the instant it is removed, which is the whole
/// point of writing one. A marker that had to be deleted before the rename would
/// leave a window in which a killed run's own staging directory is
/// indistinguishable from a stranger's, and the window is what this change
/// exists to close.
///
/// `<out>~staging/assembly` is a directory inside a directory beside `--out`, so
/// the rename is still on one filesystem.
const ASSEMBLY: &str = "assembly";

/// The file a publish writes into the staging directory to say the directory is
/// its own.
///
/// It is never empty, for the reason `.headwater/ids` files are never empty:
/// content is what a person reading the path gets, and it costs one string.
const MARKER: &str = ".headwater-publish-staging";

const MARKER_TEXT: &str = "\
This directory is where `headwater taxonomy publish` assembles an artifact before
it moves that artifact onto the output path beside it. A publish creates this
directory, and a publish removes it. A publish that was killed leaves it here,
and the next publish into the same output path removes it and starts again.
Nothing else reads it, and it is safe to delete.
";

/// Make the staging directory and write the marker that says it is this verb's.
///
/// The marker is the **first** thing written, before any artifact byte, so a
/// publish killed at any point after the directory exists leaves a directory
/// that says whose it is. That is what keeps
/// [#485](https://github.com/headwater-ai/headwater/issues/485)'s recovery
/// automatic under a delete that refuses to guess.
fn claim_staging(staging: &Path) -> Result<(), String> {
    std::fs::create_dir_all(staging)
        .map_err(|error| format!("a publish cannot make its staging directory: {error}"))?;
    std::fs::write(staging.join(MARKER), MARKER_TEXT)
        .map_err(|error| format!("a publish cannot claim its staging directory: {error}"))
}

/// The file a publish writes beside [`MARKER`] when it gives up on the rename
/// and writes the artifact straight into `--out`.
///
/// [`MARKER`] alone cannot say this. A staging directory carrying only the
/// marker is what **every** killed publish leaves, including one killed on the
/// rename path, where `--out` was never touched — and a person who then fills
/// `--out` themselves produces *files at `--out`, no record, marker beside it*,
/// which is byte-for-byte the state a killed direct write leaves. Keeping the
/// marker alive across the direct write is therefore necessary and not
/// sufficient, and this file is the rest.
const DIRECT: &str = ".headwater-publish-direct";

const DIRECT_TEXT: &str = "\
A publish could not move the artifact it assembled here onto the output path,
because that path is a mount point or is on another filesystem. It is writing
the artifact into the output path one file at a time instead, and that write
cannot be undone by one step. While this file is here, the files at the output
path are that publish's and nothing else's.
A publish removes this whole directory when the write returns, whether the write
worked or not, so this file outliving the run means the run was killed.
";

/// Say, in the staging directory, that the direct write into `out` has started.
///
/// # Why the note is written rather than the marker being enough
///
/// See [`DIRECT`]. What this buys is that the pair *marker plus note* is
/// produced by exactly one history: a run that reached the mount branch of
/// [`deliver`] and never left it. Every other way out of that branch removes
/// the directory — the success path and the failure path both call
/// [`clear_staging`] before they return — and every earlier staging directory
/// was swept by the [`clear_staging`] at the top of [`deliver`] before this one
/// was claimed. So [`found::held`] can name the residue at `--out` as this
/// tool's rather than reporting that it cannot tell.
fn claim_direct(staging: &Path, out: &Path) -> Result<(), String> {
    let text = format!("{DIRECT_TEXT}\n{DIRECT_NAMES}{}\n", out.display());
    std::fs::write(staging.join(DIRECT), text).map_err(|error| {
        format!("a publish cannot say that it is writing straight into the output path: {error}")
    })
}

/// The line of [`DIRECT`] that carries the output path, up to the path itself.
///
/// One literal, because [`claim_direct`] writes it and [`direct_names`] reads
/// it back, and two functions spelling one format string separately is how a
/// writer and a reader of the same file come to disagree.
const DIRECT_NAMES: &str = "The output path is: ";

/// Whether the [`DIRECT`] file in `staging` names `out` as the path the killed
/// publish was writing into.
///
/// [`killed_direct_write`] answers *a publish was killed writing straight into
/// some path*. This is what turns that into *into this one*. The pair of files
/// sits at a path this verb derived from `--out`, and reading the path back out
/// of the note is one comparison that makes the residue decidable rather than
/// nearly decidable.
///
/// Two paths that are spelled differently and lead to the same directory are
/// the same path here — `--out dist` and `--out ./dist` are one output
/// directory, and a recovery that refused the second after the first wrote the
/// note would be a flag that works only for whoever typed the same characters
/// twice. Canonicalizing is what asks, and it is asked only after the literal
/// comparison fails, so a note naming a path that no longer exists still
/// matches itself.
fn direct_names(staging: &Path, out: &Path) -> bool {
    let Ok(text) = std::fs::read_to_string(staging.join(DIRECT)) else {
        return false;
    };
    let Some(recorded) = text
        .lines()
        .find_map(|line| line.strip_prefix(DIRECT_NAMES))
    else {
        return false;
    };
    let recorded = Path::new(recorded);
    if recorded == out {
        return true;
    }
    match (std::fs::canonicalize(recorded), std::fs::canonicalize(out)) {
        (Ok(recorded), Ok(out)) => recorded == out,
        _ => false,
    }
}

/// Whether the staging directory beside `out` says a publish was killed while
/// it was writing straight into `out`.
///
/// Both files are asked for, and the note is read. See [`DIRECT`] for why the
/// marker on its own answers a different question, and [`direct_names`] for why
/// the pair on its own answers a different question again.
///
/// # One function, because two callers ask one question
///
/// [`found::held`] decides what to tell a person, and [`clear_killed`] decides
/// what to remove. Those are one question — *is the residue at `out` this
/// tool's own?* — and while the two evaluated it separately they disagreed on a
/// state that is reachable: a marker and a note naming **another** path. There
/// the refusal said the files were a killed publish's and told a person to pass
/// `--clear-killed`, and the flag then removed nothing, said nothing, and the
/// same run repeated. That is the two-functions-answering-one-question defect
/// [#581](https://github.com/headwater-ai/headwater/issues/581) exists for,
/// which the first cut of this change carried while citing it.
///
/// So the note is read here rather than by one caller. Neither caller can now
/// hold a predicate the other does not.
/// `the_refusal_offers_the_flag_only_where_the_flag_would_remove_something` in
/// `tests/publish.rs` is what holds the pair together.
fn killed_direct_write(out: &Path) -> bool {
    let Some(staging) = out_staging(out) else {
        return false;
    };
    staging.join(MARKER).is_file() && staging.join(DIRECT).is_file() && direct_names(&staging, out)
}

/// How many times [`rename_into_place`] tries a rename that a held handle
/// refuses, the first try included.
///
/// The waits between tries double from [`RENAME_FIRST_WAIT`], so nine tries
/// wait 10 + 20 + ... + 1,280 ms, about 2.6 s in all, before the last refusal
/// stands. The bound is a count of tries, so a holder that never lets go
/// costs that much and no more.
const RENAME_ATTEMPTS: u32 = 9;

/// The wait after the first refused try. Each later wait is twice the one
/// before it.
const RENAME_FIRST_WAIT: std::time::Duration = std::time::Duration::from_millis(10);

/// A rename that [`rename_into_place`] gave up on: the last error, and how
/// many tries it made.
///
/// It prints as the error alone when one try was made, which is every
/// refusal on Unix, so a message that names it reads as it did before the
/// retry. After more than one try it says so, which tells a log that a
/// holder stayed for the whole budget.
#[derive(Debug)]
struct Unmoved {
    error: std::io::Error,
    attempts: u32,
}

impl std::fmt::Display for Unmoved {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.attempts {
            1 => write!(f, "{}", self.error),
            n => write!(
                f,
                "{} (tried {n} times, and something held a handle below it the whole time)",
                self.error
            ),
        }
    }
}

/// Move a directory into place by a rename, and wait out a handle that
/// another process or thread holds below it, on Windows alone.
///
/// Windows refuses to rename a directory while any handle is open on a file
/// or directory below it, with `ERROR_ACCESS_DENIED` (os error 5) or
/// `ERROR_SHARING_VIOLATION` (os error 32). An indexer, a virus scan, an
/// editor's file watcher or a walk of the same tree holds such a handle for
/// a moment and then lets go, so those two errors are tried again, up to
/// [`RENAME_ATTEMPTS`] tries in all (#2432). Every other error returns at
/// once, as it did before: [`carries_a_mount`] reads `EBUSY` and `EXDEV`
/// from the first try. On Unix this is one `std::fs::rename`.
fn rename_into_place(from: &Path, to: &Path) -> Result<(), Unmoved> {
    rename_retrying(
        RENAME_ATTEMPTS,
        RENAME_FIRST_WAIT,
        || std::fs::rename(from, to),
        |error| held_below(error, cfg!(windows)),
    )
}

/// The loop of [`rename_into_place`], with the rename, the bound and the test
/// for a held handle passed in, so that a test on any platform holds the
/// bound and the count.
fn rename_retrying(
    attempts: u32,
    first_wait: std::time::Duration,
    mut rename: impl FnMut() -> std::io::Result<()>,
    held: impl Fn(&std::io::Error) -> bool,
) -> Result<(), Unmoved> {
    let mut wait = first_wait;
    let mut made = 0;
    loop {
        made += 1;
        match rename() {
            Ok(()) => return Ok(()),
            Err(error) if made < attempts && held(&error) => {
                std::thread::sleep(wait);
                wait *= 2;
            }
            Err(error) => {
                return Err(Unmoved {
                    error,
                    attempts: made,
                })
            }
        }
    }
}

/// Whether a refused rename is the refusal Windows gives while a handle is
/// held below the directory: os error 5 or 32, and only on Windows, where
/// those numbers mean that. On Unix, 5 is `EIO` and 32 is `EPIPE`, and
/// neither is tried again.
fn held_below(error: &std::io::Error, windows: bool) -> bool {
    windows && matches!(error.raw_os_error(), Some(5 | 32))
}

/// Whether a failed rename means the output path is a mount rather than a path
/// this verb may swap.
///
/// `EBUSY` is a rename onto a mount point and `EXDEV` is a rename across a
/// filesystem boundary. Both were measured on a directory renamed onto an empty
/// `tmpfs` mount; neither is a defect of the artifact, and both are answered by
/// writing the artifact where it was asked for.
fn carries_a_mount(error: &std::io::Error) -> bool {
    matches!(
        error.kind(),
        std::io::ErrorKind::ResourceBusy | std::io::ErrorKind::CrossesDevices
    )
}

/// Remove everything in a directory, and never the directory.
///
/// # `remove_dir_all` is the wrong primitive for `--out`, and provably so
///
/// [`DIRECT`] is written on exactly one branch of [`deliver`]: the one a failed
/// rename reaches, which is a mount point or a filesystem boundary. So every
/// `--out` that can ever carry the residue [`clear_killed`] removes is a path
/// the kernel answers `EBUSY` for. A `remove_dir_all` there takes the contents,
/// leaves the mount, and returns an error — a recovery that half-recovers and
/// then reports failure, in the one configuration it exists for. Every case
/// that plants the residue at an ordinary directory passes against that bug,
/// because an ordinary directory is exactly the shape the production path
/// cannot be.
///
/// `killed_publish.rs` already knew it and wrote it down before this function
/// existed: its `empty_out` helper carries the same reason in its own doc
/// comment, for the same `EBUSY`, one directory over. The first cut of
/// [`clear_killed`] called the primitive that file rules out.
/// `the_flag_empties_a_mount_point_it_cannot_remove_and_publishes_into_it` is
/// the case that holds this, and it runs inside a real `bwrap --tmpfs` mount.
///
/// # What it does with each entry, and with an absent path
///
/// A directory entry goes with `remove_dir_all` and everything else with
/// `remove_file`. `file_type` on a [`std::fs::DirEntry`] does not follow a
/// symlink, so a link to a directory is unlinked rather than followed into
/// somebody's tree — the same reading [`clear_staging`] takes with
/// `symlink_metadata`. Recursion is safe on an entry in a way it is not on the
/// path itself: an entry is a child of a directory this run has established is
/// its own residue, and no child of one is a mount this verb put there.
///
/// A path that is not there is empty, and says so with `Ok`. `--out` removed by
/// hand while its staging directory survives is a real state, and a recovery
/// that failed on it would leave the marker pair standing forever.
///
/// Unlike [`found::Found::unwind`], which drops every error because it runs on
/// the way out of a failure already being reported, this reports. It runs on
/// the way *in*, at a person's explicit request, and a delete they cannot see
/// fail is a delete they cannot check.
fn empty(at: &Path) -> Result<(), String> {
    let entries = match std::fs::read_dir(at) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(format!("it cannot be read: {error}")),
        Ok(entries) => entries,
    };
    for entry in entries {
        let entry = entry.map_err(|error| format!("an entry of it cannot be read: {error}"))?;
        let path = entry.path();
        let removed = match entry.file_type().map(|kind| kind.is_dir()) {
            Ok(true) => std::fs::remove_dir_all(&path),
            _ => std::fs::remove_file(&path),
        };
        removed.map_err(|error| format!("{} cannot be removed: {error}", path.display()))?;
    }
    Ok(())
}

/// Remove a staging directory, whatever state it is in and whether or not it is
/// there.
///
/// # The removal is decidable, and it refuses rather than guesses
///
/// An unconditional `remove_dir_all` here would be the same undecidable delete
/// that [#485](https://github.com/headwater-ai/headwater/issues/485) first asked
/// for and that [`clear_killed`] refuses to be, moved one directory over and
/// with even the flag that would have made it deliberate taken away. `--out` is
/// a path a publisher named, and `<out>~staging`
/// is a path this verb derived from it — but the verb derives it from **every**
/// path anybody ever passes to `--out`, on a machine where it owns none of them.
/// `vendor`'s clear of `.headwater/packages/~staging` is not the same act: that is one fixed
/// path inside a directory this tool owns.
///
/// So a publish writes [`MARKER`] into the directory before it writes a byte of
/// artifact, and this removes only a directory carrying it. That turns *a path I
/// derived* into *a directory this tool created*, which is the distinction the
/// undecidable delete did not have. A killed run always carries the marker,
/// because the marker is the first thing written, so recovery after a kill is
/// untouched.
///
/// # The one directory without a marker that is still removed
///
/// [`claim_staging`] makes the directory and writes the marker with two
/// syscalls, so a publish killed between them leaves an **empty** directory
/// carrying no marker — and every later publish into the same `--out` was then
/// refused by the arm below, permanently, over a directory this verb made
/// itself. The kill sweep in `tests/killed_publish.rs` reproduced it on about
/// one run in three.
///
/// An empty directory is therefore removed too, with `remove_dir` rather than
/// `remove_dir_all`. That is the whole of the argument: `remove_dir` refuses a
/// directory that holds anything, so this arm cannot destroy content whoever
/// made the directory, and the decidable-delete rule above is about a recursive
/// delete. What is lost where the directory was somebody's is a name beside a
/// path they asked a publish to write, and the alternative is a `--out` that no
/// publish can ever reach again.
///
/// # What each state does
///
/// Nothing there is `Ok`. A directory carrying the marker is removed. An empty
/// directory is removed, for the reason above. A directory holding something
/// else, and anything at that path that is not a directory, is refused with a
/// message naming the path — which is also what answers a
/// **file** at `<out>~staging`, where a bare `create_dir_all` reported `cannot
/// create it: File exists` against `--out`, a path that exists and is not the
/// one that stopped the run.
///
/// `symlink_metadata` is what asks, so a link at this path is refused rather
/// than followed into somebody's tree.
fn clear_staging(staging: &Path) -> Result<(), String> {
    let held = match std::fs::symlink_metadata(staging) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => {
            return Err(format!(
                "a publish assembles the artifact here before it moves it into place, and this \
                 path cannot be read: {error}. Move it aside, or publish into a different output path"
            ));
        }
        Ok(held) => held,
    };
    if held.is_dir() && staging.join(MARKER).is_file() {
        return remove_marked(staging)
            .map_err(|error| format!("a publish cannot clear its own staging directory: {error}"));
    }
    if held.is_dir() {
        // A publish killed between the two syscalls of `claim_staging`. See the
        // doc comment: `remove_dir` refuses a directory holding anything, so
        // this arm cannot destroy content, and a non-empty unmarked directory
        // falls through to the refusal below.
        if let Ok(mut entries) = std::fs::read_dir(staging) {
            if entries.next().is_none() {
                return std::fs::remove_dir(staging).map_err(|error| {
                    format!("a publish cannot clear an empty staging directory: {error}")
                });
            }
        }
    }
    Err(format!(
        "a publish assembles the artifact here before it moves it into place, and something is \
         already at this path that no publish wrote. A publish removes only a directory holding \
         its own `{MARKER}` file, so this one stays. Move it aside, or publish into a different \
         output path"
    ))
}

/// Remove a staging directory that carries [`MARKER`], and remove the marker
/// last.
///
/// `remove_dir_all` removes entries in the order the directory lists them, and
/// NTFS lists `.headwater-publish-staging` before `assembly`. So a publish
/// killed while it cleared an earlier staging directory left that directory
/// with the artifact in it and no marker. Every later publish into the same
/// `--out` refused it as somebody else's. The kill sweep in
/// `tests/killed_publish.rs` found this on Windows. Here every state a kill can
/// leave carries the marker until the directory is empty, and
/// [`clear_staging`] removes an empty directory.
fn remove_marked(staging: &Path) -> std::io::Result<()> {
    for entry in std::fs::read_dir(staging)? {
        let entry = entry?;
        if entry.file_name() == MARKER {
            continue;
        }
        if entry.file_type()?.is_dir() {
            std::fs::remove_dir_all(entry.path())?;
        } else {
            std::fs::remove_file(entry.path())?;
        }
    }
    std::fs::remove_file(staging.join(MARKER))?;
    std::fs::remove_dir(staging)
}

/// Write the staged set at `at`, then the release record that describes it.
///
/// `named` is what a refusal calls the artifact, and it is `--out` whichever
/// path this is writing: a publisher who typed `--out dist` is owed a message
/// about `dist`, not about a staging path they never named. The record is
/// computed at `at` because [`release::compute`] hashes the files it finds
/// there against paths relative to it, and the staging directory holds the same
/// bytes at the same relative paths as the artifact it becomes.
fn write_artifact(
    named: &str,
    at: &Path,
    staged: &[Staged],
    manifest: &Mapping,
) -> Result<Release, Vec<ResolveError>> {
    if one_file::declared(manifest) {
        return write_one_file(named, at, staged);
    }
    put(at, staged).map_err(|why| refusal(named, &why))?;
    let record =
        release::compute(at, manifest).map_err(|error| release::as_error(named, &error))?;
    std::fs::write(at.join(release::RECORD), release::render(&record))
        .map_err(|error| refusal(release::RECORD, &format!("cannot write it: {error}")))?;
    Ok(record)
}

/// Write the staged set of a one-file package at `at`, with the release record
/// in its manifest.
///
/// The manifest goes last and in one write, block included. So a complete
/// record at `at` still means a complete artifact, which is what
/// [`found::held`] and [`clear_killed`] read in a directory that a killed run
/// wrote into.
fn write_one_file(named: &str, at: &Path, staged: &[Staged]) -> Result<Release, Vec<ResolveError>> {
    let (manifest, rest): (Vec<&Staged>, Vec<&Staged>) =
        staged.iter().partition(|file| file.path == MANIFEST);
    let refused = |why: String| refusal(named, &why);
    let Some(manifest) = manifest.first() else {
        return Err(refused("the package carries no manifest".to_string()));
    };
    put(at, rest).map_err(refused)?;
    let members = release::members(at).map_err(|error| release::as_error(named, &error))?;
    let source = std::str::from_utf8(&manifest.bytes)
        .map_err(|_| refused("the manifest is not text".to_string()))?;
    let (text, record) = one_file::sealed(source, &members).map_err(refused)?;
    let sealed = Staged {
        path: manifest.path.clone(),
        bytes: text.into_bytes(),
        mode: manifest.mode.clone(),
    };
    put(at, [&sealed]).map_err(refused)?;
    Ok(record)
}

/// Write the staged set into `out`, creating what it needs.
fn put<'a>(out: &Path, staged: impl IntoIterator<Item = &'a Staged>) -> Result<(), String> {
    std::fs::create_dir_all(out).map_err(|error| format!("cannot create it: {error}"))?;
    for file in staged {
        let at = out.join(&file.path);
        if let Some(parent) = at.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|error| format!("cannot create {}: {error}", parent.display()))?;
        }
        std::fs::write(&at, &file.bytes)
            .map_err(|error| format!("cannot write {}: {error}", file.path))?;
        std::fs::set_permissions(&at, file.mode.clone())
            .map_err(|error| format!("cannot write {}: {error}", file.path))?;
    }
    Ok(())
}

/// Every migration payload the manifest declares, read and held to the
/// taxonomies this publish ships.
///
/// It resolves twice, because a package with bundles ships one taxonomy for each
/// selection a consumer can make and the two halves of a step read the two ends
/// of that set. The base alone is the least any consumer resolves, because a
/// consumer may select no bundle. [`shipped`] is the most: the base with every
/// bundle, which
/// [the taxonomy model](../../../../docs/spec/taxonomy-model.md#customization-by-composition)
/// makes a taxonomy that resolves because a bundle is add-only and any subset of
/// them commutes. `crate::migration::Scope` carries the two and
/// `crate::migration::holds` argues which half reads which. The adopter overlay
/// is in neither, because it is not the publisher's at all.
///
/// The maximal half is resolved once for the whole publish and handed in, which
/// is [#387](https://github.com/headwater-ai/headwater/issues/387). It used to
/// be built here and only where a payload exists, so a package that had
/// published no major version proved nothing about a guarantee [distribution and federation](../../../../docs/spec/distribution-and-federation.md) states for
/// every release. The base half stays here, because it is a second source list
/// rather than a second reading of the same one, and only a payload asks the
/// question it answers.
///
/// The maximal selection reaches no validate layer, so the only failures it can
/// take are `NotConfluent` and `AddCollides`. Both are defects of the artifact
/// under [the taxonomy model](../../../../docs/spec/taxonomy-model.md), and [`maximal_from`]'s prefix says which question reached them.
///
/// The source is handed in rather than read here. [`publish`] holds the two
/// version declarations to each other and needs the same file to do it, and two
/// reads of one path is the shape of the defect that check exists for.
fn migrations(
    root: &Path,
    directory: &Path,
    manifest: &Mapping,
    source: Source,
    widest: &crate::Resolution,
) -> Result<(), Vec<ResolveError>> {
    let name = manifest_name(root, directory);
    let payloads = crate::migration::at(directory, manifest)
        .map_err(|errors| crate::migration::as_errors(&name, &errors))?;
    if payloads.is_empty() {
        return Ok(());
    }

    let base = crate::resolve(std::slice::from_ref(&source))?;
    let scope = crate::migration::Scope {
        base: &base.taxonomy,
        shipped: &widest.taxonomy,
    };
    let version = text(manifest, "version").unwrap_or_default();

    let refusals: Vec<crate::migration::PayloadError> = payloads
        .iter()
        .flat_map(|payload| crate::migration::holds(payload, &scope, &version))
        .collect();
    match refusals.is_empty() {
        true => Ok(()),
        false => Err(crate::migration::as_errors(&name, &refusals)),
    }
}

/// Where a published package keeps the bundles it ships.
pub const BUNDLES: &str = "bundles";

/// Where a bundle keeps the corpora its publisher measures the bundle against.
///
/// It is the one directory a publish reads and does not carry. The corpora are
/// prose the publisher controls and no consumer verb opens one, so a consumer
/// that vendors this repository's own package took 71 of 102 members and 40 per
/// cent of the bytes in files nothing reads. [`a_bundles_own_corpus`] is the
/// reader, and [distribution and federation](../../../../docs/spec/distribution-and-federation.md)'s Publishing section is the ruling, stated in the same
/// paragraph that rules publication takes the package directory whole.
///
/// A publisher keeps its corpora where they are. This names what leaves the
/// artifact and never what leaves the disk.
pub const FIXTURES: &str = "fixtures";

/// Where a source package keeps named assembly recipes.
///
/// An assembly is source material for a flattened package, rather than content
/// a consumer resolves at runtime. [`crate::assembly::read`] is its reader.
/// Unlike [`BUNDLES`], this directory is always inside the source package: no
/// publish path rewrites it into the artifact.
pub const ASSEMBLIES: &str = "assemblies";

/// Where a published package keeps the prose that explains its method.
///
/// [`vendor`] resolves it against the artifact it is about to install, and
/// [`doctrine_at`] is that reader. The key names a directory inside the package
/// and never a path that leaves it, so unlike [`BUNDLES`] there is nothing for
/// [`publish`] to carry inside and rewrite.
pub const DOCTRINE: &str = "doctrine";

/// Where a package keeps the document skeletons an adopter copies.
///
/// A package-level `templates/` is the shape [distribution and federation](../../../../docs/spec/distribution-and-federation.md)'s example manifest block
/// writes. This repository's library keeps one per bundle instead, under
/// `<bundles>/<name>/templates/`, and [`crate::template::holds`] walks both.
pub const TEMPLATES: &str = "templates";

/// The file that makes a folder of a bundle root a bundle.
const BUNDLE: &str = "bundle.yml";

/// The `contents.doctrine` node a manifest declares, and nothing where it
/// declares none.
///
/// [`doctrine_at`] holds the value to an artifact and reports every shape it
/// refuses, and [`vendor`] carries the path it returns out in [`Vendored`].
/// Where the key sits in a manifest is stated here alone.
///
/// The CLI read the key back off the installed manifest until #1494, with
/// `.ok()` on the read, so a read that failed printed no doctrine line and
/// exited 0. The path now travels out of the run that held it, and no second
/// reader is left to drop it.
fn declared_doctrine(manifest: &Mapping) -> Option<&headwater_yaml::Spanned<Value>> {
    manifest
        .get("contents")
        .and_then(|node| node.value.as_map())
        .and_then(|contents| contents.get(DOCTRINE))
}

/// The prose a fetched artifact declares, held to that artifact before
/// [`vendor`] installs any of it.
///
/// **It reads, and it writes nothing.** It runs in `vendor`'s reading phase,
/// above the first [`clear`], so an artifact whose manifest names prose it does
/// not carry is refused before `.headwater/packages/~staging/<flattened>` exists and
/// before the installed package is renamed aside. The all-or-nothing install
/// that [#312](https://github.com/headwater-ai/headwater/issues/312) and
/// [#357](https://github.com/headwater-ai/headwater/issues/357) built is
/// therefore untouched by where this sits rather than by a second undo path.
/// The natural placement — a post-condition over the installed directory, after
/// the swap — is past the point of no return, and it would turn a publisher's
/// manifest mistake into a half-installed adopter tree.
///
/// **The common case is `Ok(None)`, and it costs one lookup.** Every package
/// this repository publishes and every other fixture in the suite declares no
/// `contents.doctrine`, and none of them may start being refused for it.
///
/// **[`reachable`] holds the same path at publish, and that is not this read.**
/// `publish` reads a package directory that a publisher wrote. `vendor` reads
/// an artifact that arrived by a route this crate cannot see, and
/// nothing says the two ran on one machine or on one version of this engine.
/// The digest proves the manifest and the prose are the bytes the pin was
/// written for, and it proves nothing about whether any verb ever read either.
/// So the side that is about to name a path to an adopter is the side that
/// opens it.
///
/// The result is relative to the artifact, because what a reader wants is
/// `.headwater/packages/<flattened>/<doctrine>` and the flattened name belongs to the
/// caller.
fn doctrine_at(
    fetched: &Path,
    manifest: &Mapping,
    name: &str,
) -> Result<Option<PathBuf>, Vec<ResolveError>> {
    let Some(declared) = declared_doctrine(manifest) else {
        return Ok(None);
    };
    let Some(scalar) = declared.value.as_scalar() else {
        return Err(refusal(
            name,
            &format!(
                "`contents.{DOCTRINE}` is not a path. The key names one directory inside the \
                 package, and a consumer is told where that directory lands"
            ),
        ));
    };
    let declared = scalar.text.as_str();
    if declared.is_empty() {
        return Err(refusal(
            name,
            &format!(
                "`contents.{DOCTRINE}` is empty, which names the package directory itself. Write \
                 the directory the prose sits in, or take the key out"
            ),
        ));
    }

    let at = fetched.join(declared);
    if !at_or_inside(&settled(fetched), &settled(&at)) {
        return Err(refusal(
            name,
            &format!(
                "`contents.{DOCTRINE}` names {declared}, which resolves outside this artifact. \
                 Only `contents.{BUNDLES}` may name a path outside the package it is declared in, \
                 because publishing carries what that one points at inside the artifact and \
                 rewrites the scalar. A doctrine path that leaves the artifact names prose no \
                 consumer received"
            ),
        ));
    }
    if !at.is_dir() {
        let found = match at.exists() {
            true => "it is a file",
            false => "it is not there",
        };
        return Err(refusal(
            name,
            &format!(
                "`contents.{DOCTRINE}` names {declared}, and {found}. The key names the directory \
                 of prose that this artifact ships, and vendoring it would tell the adopter to \
                 read a directory that never arrived. Nothing was vendored"
            ),
        ));
    }
    Ok(Some(PathBuf::from(declared)))
}

/// Check a fetched artifact against the digest this repository pinned, and
/// install it under `.headwater/packages/`.
///
/// The caller fetched it. This function has no idea where from and cannot ask:
/// this crate depends on nothing that opens a socket.
/// [HW-DR-0075](../../../../docs/decisions/0075-the-vendor-verb-may-take-a-location-and-the-fetch-lives-only-in-a-crate-the-checking-loop-never-links.md)
/// rules that `headwater taxonomy vendor` may take a location too, and confines
/// that fetch to a crate this one never links; a location, once accepted,
/// resolves to a local path before this function ever runs.
///
/// The pin is the argument of the check and it is never derived from the
/// artifact. A `vendor` with no pin is a fetch nobody checked, so it refuses and
/// names the field to write, rather than recording what it happened to receive.
///
/// An existing directory is replaced only when it is itself a vendored artifact.
/// A package directory that a person maintains is a publisher's source, and
/// overwriting one on a consumer command would delete the thing being published.
///
/// **The identity comes from the manifest and never from the record's header.**
/// [`identity`] states why, and it runs before the target directory is named,
/// because that name is what steers the removal below. It now also refuses a
/// name that is not a name, by [`names_a_package`], so the target below is
/// always one segment under `.headwater/packages/` rather than a path that reaches out of
/// it.
///
/// **The substitution is still not injective, and the segment is the package's
/// own because this verb refuses a directory that a different package holds.**
/// `acme/my-taxonomy` and `acme-my/taxonomy` are two names inside the grammar
/// that flatten to one directory, `.headwater/packages/acme-my-taxonomy`. Vendoring the
/// second over the first took the replace arm, because the first left a release
/// record there, so it deleted a package the adopter held and exited 0 — two
/// honest publishers and no adversary. Measured, with `find_version` for the
/// first name returning `None` afterwards. That is
/// [#320](https://github.com/headwater-ai/headwater/issues/320), and
/// [`holds_the_same_package`] closes it: the replace arm reads the `package:` of
/// the directory that is there and removes nothing unless it is the name the
/// artifact declares.
///
/// **The cost is that two colliding packages cannot both sit under their derived
/// names, and the refusal names a rename that works once.** [`find`] matches the
/// `package:` of each manifest under `.headwater/packages/` and never the name of the
/// directory that carries it, so a package moved out of the way keeps resolving
/// from wherever it lands, and every downstream verb reads it there. Measured,
/// through `taxonomy resolve` and `headwater check`. It is the same move the
/// `pin.current` remediation of `.headwater/packages/headwater-standard/conformance.yml`
/// already asks an adopter to make, and the refusal says it because nothing else
/// the adopter reads does.
///
/// **The first package stays stuck once moved, and the second follow of the
/// remedy is now refused rather than silently duplicated.** The adopter moves
/// the first package aside and vendors the second into the cleared path. From
/// then on the first package cannot be vendored again: every later artifact of
/// it derives the directory the second one now holds, so this verb refuses
/// every upgrade of it, and nothing here lifts that: `vendor` only ever writes
/// to the name-derived directory, never to one an adopter chose by hand. What
/// changed is the second half. Following the message a second time used to exit
/// 0 and leave two directories declaring one name, where [`find`] answered from
/// whichever sorted first while `vendor` reported installing the other. This
/// verb now runs [`find`] for the declared name before it writes anything and
/// refuses that second move, naming the directory the package already resolves
/// from, so the adopter is told at the vendor that would have created the
/// duplicate rather than at their next `resolve`.
/// [#354](https://github.com/headwater-ai/headwater/issues/354) is that
/// hardening.
///
/// **A remapping was the other repair and the grammar closes it, not this
/// verb.** [`names_a_package`] admits any number of segments, so `a/b` and
/// `a/b/c` are both names and a nested `.headwater/packages/a/b/c` would sit inside
/// `.headwater/packages/a/b`: upgrading `a/b` removes the installed `a/b/c` with it, which
/// is #320's defect in a new shape. A flat percent-encoded name is injective and
/// unreadable. Both move every directory an adopter already vendored, and this
/// moves none. A later change that bounds a name to two segments would make
/// `.headwater/packages/<org>/<name>` injective by construction and would reopen the
/// question.
///
/// **The comparison is over two declared names and never over two derived
/// paths**, so a file system that folds case refuses `ACME/Fixture` over an
/// installed `acme/fixture` by the same route rather than colliding with it.
/// That is stated from the mechanism and it is not measured, because this engine
/// is tested on Linux.
///
/// **One refusal below became unreachable, and no issue is filed for it.** The
/// maintained-package arm composes its message from `display(root, &target)`,
/// and [`display`] flattens a `..` lexically, so on a package named `..` the
/// target `<root>/.headwater/packages/..` rendered as the empty string: an adopter was
/// told that "a directory is there and it carries no release record, so it is a
/// package somebody maintains" about their whole repository, with nothing
/// named. The predicate was right at its own level and the sentence was false
/// one level of scope out. `..` is the only name whose `display` flattens to
/// nothing, and [`identity`] refuses it before this arm can run, so the route
/// is closed rather than the message repaired. Every message [`identity`] adds
/// is composed from `beside` and a literal key, and never from a derived path,
/// which is why none of them can go false the same way.
///
/// **Both of the arms that survived now compose from `under` rather than from
/// [`display`].** `under` is `.headwater/packages/` and the flattened declared name, and
/// [`identity`] has already held that name to the grammar, so there is no state
/// in which it renders a path the sentence is not about. `display(root, &target)`
/// was safe there too, but safe by an invariant one function away rather than by
/// construction. The two render the same string for every name the grammar
/// admits, so no message moved and no fixture changed.
///
/// # `.headwater/packages/<name>` is complete or it is absent, and it is never partial
///
/// That holds under a copy that returns an error and under a process killed at
/// any point in the run. The old tree is destroyed only after the new one
/// stands in its place. What a failure or a kill can leave is a tree under a
/// sibling name that no package name can spell, and never a partial tree under
/// the package's own name. This is what
/// [#312](https://github.com/headwater-ai/headwater/issues/312) asked for.
///
/// The sequence is: clear this verb's own scratch, copy the artifact into
/// `.headwater/packages/~staging/<name>`, rename the installed package to
/// `.headwater/packages/<name>~aside`, rename the staged tree onto `.headwater/packages/<name>`, and
/// remove the aside tree last. Every refusal after the reading phase leaves one
/// state, which is why each of them can say what it says: the package that was
/// installed is untouched, or nothing is installed.
///
/// **The one thing it does not buy is a single-instant swap.** `rename(2)`
/// refuses a destination directory that is not empty — `ENOTEMPTY`, measured on
/// this file system — and `std` offers no atomic exchange, so there is a window
/// one `rename(2)` wide in which `.headwater/packages/<name>` does not exist. A kill inside
/// that window leaves the old tree complete under the aside name, where [`find`]
/// still reaches it.
///
/// **[`publish`] takes the same shape, and [`deliver`] is where.** It used to
/// hold the weaker guarantee: it read everything before it wrote anything and
/// unwound `--out` on a failure, which answers a call that returns an error and
/// answered a kill not at all, so a kill inside [`put`] left a partial artifact
/// at `--out` for the publisher to remove by hand. It now assembles the artifact
/// at `<out>~staging` and renames that onto `--out`, which [`found::observe`]
/// has already established is empty or absent. A publish killed part-way leaves
/// `--out` as it found it, and the retry needs nothing removed.
/// [#485](https://github.com/headwater-ai/headwater/issues/485) is where that
/// was measured, and [`deliver`] carries the one configuration it does not
/// cover.
///
/// **Copying the [`found`] module was the other repair, and it is mechanically
/// unavailable rather than merely weaker.** `found` carries two states, absent
/// and empty, and both of them undo by deleting. It can afford that only
/// because `publish`'s `--out` precondition refuses a directory that holds
/// anything, so the state it returns to is always no bytes at all. This verb's
/// target is, in the one case that matters, a full package directory. Measured:
/// a `remove_dir_all` that failed part-way had already taken `package.yml` and
/// `release.yml` and left 7 of 10 entries, identically across three rounds. At
/// the moment of the failure the bytes an unwind would restore from are gone,
/// including the release record.
///
/// **A copy that fails part-way stopped being a case of its own.** The staging
/// copy never touches `.headwater/packages/<name>`, so every failure of the copy — at the
/// first file or at the last — leaves the target exactly as it was. A fresh
/// install whose copy fails now leaves nothing under `.headwater/packages/`, where it used
/// to leave the part it had written.
///
/// **Why the suffix is `~` and not a dot.** [`find`] sorts the entries of
/// `.headwater/packages/` and returns the first whose manifest declares the name, with no
/// filter on the name of the entry itself, and it is the only listing of
/// `.headwater/packages/` in this engine that reads what it finds as a package.
/// `markdown_under`, in the CLI, walks every directory under the root while
/// `init` counts markdown, and `.headwater/packages/` is one of them; it interprets
/// nothing it finds there. A dot-prefixed staging directory
/// therefore sorts *before* the real package and wins the lookup — measured,
/// with `taxonomy resolve` reporting the staged version. `~` is 0x7E, and the
/// highest byte [`names_a_package`] admits is `z` at 0x7A, so no package the
/// grammar accepts can derive `.headwater/packages/<name>~aside` or the shared
/// `.headwater/packages/~staging`, and both sort after every flattened name.
/// `<name>~aside` sorts before `~staging` too, because the flattened name's own
/// first byte is always less than `~`, so a run killed in the one-rename window
/// leaves [`find`] returning the old complete tree rather than the new one.
/// **This leaned on that sort order alone**, until
/// [#369](https://github.com/headwater-ai/headwater/issues/369)'s own fix made
/// the choice explicit: `find` no longer decides by where a name happens to
/// sort. It separates a directory's `~aside`/`~staging` residue from an
/// ordinary match by whether the directory carries a release record —
/// [`release::at`] — the same test `vendor` itself already applies, a few
/// lines below, to tell a vendored directory from one a person maintains by
/// hand.
///
/// **The staged tree is not read back and held to the digest before the swap.**
/// [`copy_tree`] returning `Ok` means every file was read and written and no
/// call errored, which is the readable a complete replacement is asked for. A
/// second digest pass was weighed and refused: `std::fs::copy` does not
/// `fsync`, so the re-read comes back out of the page cache, and a file system
/// that lied about the write lies about the read. It would cost a second hash
/// of every artifact and answer a question the copy already answers with an
/// error.
///
/// **An artifact directory that holds the target inside it is refused before a
/// byte is staged.** [`copy_tree`] calls `create_dir_all(to)` before
/// `read_dir(from)`, so a destination inside the source makes it recurse into
/// its own output. `vendor <root>` and `vendor <root>/packages` are the two
/// shapes. Vendoring a package over itself, where the artifact path and the
/// target are one directory, is **not** this case and is not refused: the
/// staged copy is taken while the artifact still stands and the swap puts it
/// back, so it exits 0 with the package installed. Before this it exited 0 with
/// an empty directory.
///
/// **Every wrong version of this sequence compiles.** Swapping the two renames,
/// dropping the clear of one sibling path, and giving the two siblings suffixes
/// the grammar admits were each built and run: the type system refused none of
/// them, so nothing here is unrepresentable and the fixtures are the whole of
/// what holds the order. The clear of the staging path is the one step no other
/// case in the suite pins, and
/// `a_file_an_earlier_run_left_in_the_staging_directory_is_not_installed` is
/// there because 48 of the other 49 pass with it deleted.
///
/// **Two `vendor` runs of one package contend for one staging path.** They
/// contend for the target today, so nothing here is made worse, and there is no
/// lock anywhere in this engine to hang a repair on.
///
/// **A kill inside the one-rename window leaves the package that was installed
/// under `.headwater/packages/<name>~aside`, and nothing tells the adopter.** The next
/// `vendor` of that package clears it, and [`find`] answers from it in the
/// meantime, so the adopter still resolves.
///
/// **A kill inside the staging copy leaves a partial tree under
/// `.headwater/packages/~staging/<name>`, and [`find`] never answers from it.** Before
/// [#357](https://github.com/headwater-ai/headwater/issues/357), the staging
/// copy sat flat at `.headwater/packages/<name>~staged`: where a package was installed,
/// `find` answered from the installed one, which sorted first, and never
/// reached the staging directory, but where none was — a first install —
/// `find` had nothing else to answer from and read the partial tree. Measured,
/// over an artifact of 4003 files laid out so the manifest and the taxonomy
/// source copy before the rest: a run killed at 103 of 4003 files resolved
/// exactly as the complete package does. Staging one level down closes that:
/// `find` reads one level of `.headwater/packages/` and skips a directory with no
/// manifest beside it, so `.headwater/packages/~staging` is never a candidate, on a first
/// install or an upgrade. What this does not touch is the state #312 and #356
/// already hold: `find` still reads `.headwater/packages/<name>` itself whether or not
/// anything else is installed, and this staging path is never that
/// directory.
///
/// **Neither residue is inert to the rest of the engine, and whether it is
/// depends on the adopter's configuration rather than on the residue.**
/// `headwater_census::walk` walks the corpus root and every directory under
/// it. This repository declares `corpus.root: docs`, so `.headwater/packages/` is outside
/// the walk and a residue changes no census number here. An adopter whose root
/// includes `.headwater/packages/` counts every file of one: measured by an independent
/// verification pass on such an adopter, a `~staged` residue took the census
/// from 55 files and 38 untyped to 107 and 76. Say which of the two
/// configurations a claim about a residue is about.
pub fn vendor(root: &Path, fetched: &Path, pinned: &str) -> Result<Vendored, Vec<ResolveError>> {
    let name = display(root, fetched);
    let record =
        release::verify(fetched, pinned).map_err(|error| release::as_error(&name, &error))?;

    let declared = identity(root, fetched, &record)?;
    let flattened = declared.replace('/', "-");
    let packages = root.join(PACKAGES);
    let target = packages.join(&flattened);
    let staging_root = packages.join(STAGING);
    let staged = staging_path(&packages, &flattened);
    let aside = packages.join(format!("{flattened}{ASIDE}"));
    let under = format!("{PACKAGES}/{flattened}");
    let staged_under = display(root, &staged);
    let aside_under = format!("{under}{ASIDE}");

    // The reading phase. Nothing below this writes until the staging copy, and
    // the staging copy does not touch `target`.
    let holds = settled(fetched);
    for (path, shown) in [
        (&target, &under),
        (&staged, &staged_under),
        (&aside, &aside_under),
    ] {
        if inside(&holds, &settled(path)) {
            return Err(refusal(
                &name,
                &format!(
                    "this artifact directory holds `{shown}` inside it, so installing it would \
                     copy the artifact into a directory inside itself and never finish. Vendor \
                     from a copy of the artifact that sits outside `{PACKAGES}/`"
                ),
            ));
        }
    }
    for (path, shown) in [(&staged, &staged_under), (&aside, &aside_under)] {
        if at_or_inside(&settled(path), &holds) {
            return Err(refusal(
                &name,
                &format!(
                    "`{shown}` is a directory this verb writes and removes while it installs a \
                     package, so it cannot also be the artifact to install: this run would have \
                     deleted it before reading it. A run that was stopped part-way leaves the \
                     package under that name. Move it outside `{PACKAGES}/` and vendor it from \
                     there"
                ),
            ));
        }
    }

    let installed = target.exists();
    if installed {
        match release::at(&target) {
            // The guard reads and writes nothing, and it sits here rather than
            // in the write phase below. #320 put it in front of a removal that
            // has since moved; the question it answers — is the directory that
            // is there the package this artifact declares — is one for the
            // phase that reads.
            Ok(resident) => {
                holds_the_same_package(&target, &under, &declared)?;
                holds_no_other_bytes(&under, &resident, &record)?;
            }
            Err(ReleaseError::Absent(_)) => {
                return Err(refusal(
                    &under,
                    &format!(
                        "this directory carries no release record, so nothing was vendored over \
                         it. That state has two usual causes: the record was deleted from an \
                         installed package, or somebody maintains the package by hand. Move \
                         the directory out of `{PACKAGES}/`, and vendor the package again"
                    ),
                ))
            }
            Err(error) => return Err(release::as_error(&under, &error)),
        }
    }

    // The package this artifact declares may already resolve from a directory
    // that is neither `target` nor one of this run's own siblings -- the state
    // #320's own remedy produces on the second collision. `target`, `staged`
    // and `aside` are excluded on purpose: a kill mid-swap can leave the
    // installed package's own manifest resolving from `aside` (or, mid-stage,
    // a stale `staged`), and that residue is what the *next* `vendor` of the
    // same package clears, not a directory that belongs to someone else. Only
    // a standing directory outside those three is the adopter's own, moved
    // package, and this is a read, so it runs here rather than in the write
    // phase below.
    if let Ok((found_at, _)) = find(root, &declared) {
        if found_at != target && found_at != staged && found_at != aside {
            let found_under = display(root, &found_at);
            return Err(refusal(
                &under,
                &format!(
                    "the artifact declares `{declared}`, and that name already resolves from \
                     `{found_under}` rather than from `{under}`. Vendoring here would leave two \
                     directories under `{PACKAGES}/` both declaring `{declared}`, and the next \
                     lookup would have to choose between them. This package cannot be vendored \
                     into its derived directory while it resolves from `{found_under}`; move it \
                     back to `{under}` or vendor elsewhere by hand"
                ),
            ));
        }
    }

    // The prose the artifact declares, held to the artifact. [`doctrine_at`]
    // writes nothing and this is the last read, so a manifest that names
    // doctrine the artifact does not carry returns above every write below:
    // nothing is staged, nothing is renamed aside, and an installed package
    // stands as it stood. The value travels out in [`Vendored`] and not in
    // `Release`, because `Release` is a record of bytes and this is not one of
    // them.
    let doctrine = doctrine_at(fetched, &manifest_at(fetched)?, &name)?;

    // Every refusal below leaves one state, and this is that state said once.
    let stands = match installed {
        true => format!("`{under}` is still the package that was installed"),
        false => format!("nothing is installed at `{under}`"),
    };

    // The write phase. Whatever stands under the two sibling names goes, and
    // nothing an adopter created can stand there: the grammar refuses `~`, so
    // neither name is one a package can be vendored under.
    for (path, shown) in [(&staged, &staged_under), (&aside, &aside_under)] {
        clear(path).map_err(|error| {
            refusal(
                shown,
                &format!(
                    "this verb stages a package here and cannot clear what an earlier run left: \
                     {error}. Nothing was vendored, and {stands}"
                ),
            )
        })?;
    }

    copy_tree(fetched, &staged).map_err(|why| {
        let _ = std::fs::remove_dir_all(&staged);
        tidy(&staging_root);
        refusal(&name, &format!("{why}. Nothing was vendored, and {stands}"))
    })?;

    if installed {
        rename_into_place(&target, &aside).map_err(|error| {
            let _ = std::fs::remove_dir_all(&staged);
            tidy(&staging_root);
            refusal(
                &under,
                &format!(
                    "cannot move it aside to put `{name}` in its place: {error}. Nothing was \
                     vendored, and {stands}"
                ),
            )
        })?;
    }

    if let Err(error) = rename_into_place(&staged, &target) {
        let put_back = !installed || rename_into_place(&aside, &target).is_ok();
        let _ = std::fs::remove_dir_all(&staged);
        tidy(&staging_root);
        let state = match put_back {
            true => format!("Nothing was vendored, and {stands}"),
            false => format!(
                "Nothing was vendored, and the package that was installed is complete under \
                 `{aside_under}`. Move it back to `{under}`"
            ),
        };
        return Err(refusal(
            &under,
            &format!("cannot put `{name}` in place: {error}. {state}"),
        ));
    }

    // Last, and the error is dropped for the reason `found::unwind` drops its
    // own: this runs on the way out of a success, and a message about scratch
    // would displace the one a reader came for. The shared staging parent goes
    // the same way, whether or not this run installed anything: it is either
    // empty, because this run's own subdirectory was just renamed onto
    // `target`, or a sibling package's `vendor` is staging into it right now,
    // and `tidy` only ever removes an empty directory.
    if installed {
        let _ = std::fs::remove_dir_all(&aside);
    }
    tidy(&staging_root);
    Ok(Vendored {
        release: record,
        under,
        doctrine,
    })
}

/// What a [`vendor`] run installed.
///
/// **What the run decided travels out of the run that made it.** [`Published`]
/// sets the precedent in this module and states the reason: a reporter that
/// re-derives a fact the run already decided is two functions answering one
/// question, which is the defect
/// [#581](https://github.com/headwater-ai/headwater/issues/581) exists for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Vendored {
    /// The release record of the artifact that was installed.
    pub release: Release,
    /// Where the package now stands, relative to the root, as a reader types it:
    /// `.headwater/packages/<flattened>`, where a scoped name `acme/x` flattens
    /// to `acme-x`. This run named the directory it installed into, so a
    /// reporter that flattens the name again is a second answer to one question.
    pub under: String,
    /// The doctrine directory the artifact declares, relative to the package,
    /// as [`doctrine_at`] held it to the artifact before anything was written.
    /// `None` where the manifest declares no `contents.doctrine`. A reporter
    /// prints `<under>/<doctrine>` and reads no manifest of its own.
    pub doctrine: Option<PathBuf>,
}

/// Refuse an artifact that states the version already installed and carries
/// different bytes.
///
/// **One version names one set of bytes.** The owner ruled "Refuse different
/// bytes" on 2026-12-07 (HW-DR-0130,
/// [#2306](https://github.com/headwater-ai/headwater/issues/2306)), and
/// [distribution and federation](../../../../docs/spec/distribution-and-federation.md)
/// states the invariant. [`publish`] cannot hold it: it calls `found::observe`,
/// which refuses a non-empty `--out`, so every publish writes into a directory
/// that holds no prior record. [`vendor`] is the one run of this engine that
/// holds two published records of one package at once.
///
/// **It compares the two records, and never the files on disk.** An adopter who
/// edited an installed file by hand is told by `taxonomy.pin.diverged` to vendor
/// the pinned artifact again. The two records agree there, so that repair
/// installs. A comparison that hashed the installed directory would refuse it.
///
/// **The installed version comes from the header of the installed `release.yml`,
/// which the digest does not cover.** That is the same seam [`identity`]
/// documents for the artifact's own record, read from the other end: an
/// installed record edited by hand can state a version that is not its own, and
/// this refusal then does not run. The adopter who can rewrite that record can
/// also replace the bytes. A one-file package has the same seam: its version
/// is in the manifest, and this comparison hashes no installed file.
///
/// Versions compare as whole text, so `1.0.0+a` and `1.0.0+b` are two versions
/// (HW-DR-0157). The package name is settled above this by
/// [`holds_the_same_package`], which reads each *manifest*, because a manifest
/// is inside the digest and a record header is not.
fn holds_no_other_bytes(
    under: &str,
    resident: &Release,
    incoming: &Release,
) -> Result<(), Vec<ResolveError>> {
    if resident.version != incoming.version || resident.digest == incoming.digest {
        return Ok(());
    }
    Err(refusal(
        under,
        &format!(
            "`{}` {} is already installed here with different bytes. The installed artifact is \
             {} ({} files). The artifact to install is {} ({} files). One version names one set \
             of bytes, so the installed package stands. The publisher ships a change as a new \
             version",
            incoming.package,
            incoming.version,
            resident.digest,
            resident.members.len(),
            incoming.digest,
            incoming.members.len()
        ),
    ))
}

/// The name of the directory [`vendor`] copies a new package into, one level
/// below `.headwater/packages/`, before the swap onto the package's own name.
///
/// **It is public because it is an assertion rather than a detail.** The byte
/// `~` is one [`names_a_package`] refuses and it sorts after every byte that
/// grammar admits, so no package can derive this name, and [`find`] reads one
/// level of `.headwater/packages/` and skips a directory with no manifest beside it — so a
/// directory named `STAGING` never answers a lookup in place of a package being
/// staged inside it, on a first install or an upgrade. [`staging_path`] is the
/// one construction that joins this to `.headwater/packages/` and to a package's own
/// flattened name; [`vendor`] and every test that plants a staging residue by
/// hand share it, rather than hand-joining the same three pieces independently.
pub const STAGING: &str = "~staging";

/// The suffix of the directory [`vendor`] moves the installed package to while
/// the new one takes its place.
///
/// `<flattened>~aside` sorts before the shared [`STAGING`] directory, because
/// the flattened name's own first byte is one the grammar admits and every such
/// byte is less than `~`. So a run killed in the one-rename window leaves
/// [`find`] returning the complete tree that was installed rather than the one
/// being installed.
pub const ASIDE: &str = "~aside";

/// Where [`vendor`] copies a package while it is not yet complete.
///
/// One level below `.headwater/packages/`, under [`STAGING`], so [`find`] — which reads
/// one level of `.headwater/packages/` and skips a directory with no manifest beside it —
/// never descends into it. A copy killed mid-stage sits under a name `find`
/// cannot reach, whether or not anything else answers the package's name; that
/// is [#357](https://github.com/headwater-ai/headwater/issues/357).
pub fn staging_path(packages: &Path, flattened: &str) -> PathBuf {
    packages.join(STAGING).join(flattened)
}

/// Remove a directory an earlier run of this verb left, where absent is not a
/// failure.
fn clear(at: &Path) -> std::io::Result<()> {
    match std::fs::remove_dir_all(at) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        other => other,
    }
}

/// Remove the shared staging parent [`vendor`] copies into, on every exit path
/// that leaves it standing.
///
/// **Never [`std::fs::remove_dir_all`].** A sibling package's own `vendor` may
/// be staging into its own subdirectory of this same parent at this instant —
/// [`STAGING`]'s doc comment names the concurrency this implies — and the
/// non-recursive [`std::fs::remove_dir`] is what makes that safe: it succeeds
/// only when the directory holds nothing, so it can never take another
/// package's in-flight staging subdirectory with it. Not empty and not there
/// are both ignored on the same terms every other cleanup in this function
/// ignores its own: this runs on an exit path that already has its own outcome
/// to report, and one more scratch directory standing is not it.
fn tidy(staging_root: &Path) {
    let _ = std::fs::remove_dir(staging_root);
}

/// A path with the part of it that is on disk resolved, and the part that is
/// not there yet appended as it was written.
///
/// [`inside`] compares two paths and a lexical comparison answers the wrong
/// question: `.headwater/packages/` may be reached through a symlink, and the artifact
/// path a caller hands in may be relative where the root is absolute. This
/// climbs to the deepest ancestor that exists, canonicalizes that, and puts the
/// rest back. It is not [`display`], which flattens a `..` for a person to read
/// and never asks the file system anything.
fn settled(path: &Path) -> PathBuf {
    let mut tail: Vec<std::ffi::OsString> = Vec::new();
    let mut at = path.to_path_buf();
    loop {
        if let Ok(real) = at.canonicalize() {
            let mut settled = real;
            for part in tail.iter().rev() {
                settled.push(part);
            }
            return settled;
        }
        let (Some(name), Some(parent)) = (at.file_name(), at.parent()) else {
            return path.to_path_buf();
        };
        if parent.as_os_str().is_empty() {
            return path.to_path_buf();
        }
        tail.push(name.to_owned());
        at = parent.to_path_buf();
    }
}

/// Whether `path` sits strictly under `ancestor`.
///
/// Equality is deliberately not inside. Vendoring a package over itself hands
/// this the same directory twice, and that call installs the package rather
/// than being refused.
fn inside(ancestor: &Path, path: &Path) -> bool {
    path != ancestor && path.starts_with(ancestor)
}

/// Whether `path` is `ancestor` or sits under it.
///
/// **The two sibling names need the equality that [`inside`] excludes, and the
/// exclusion was wrong for them.** `.headwater/packages/<name>` may be handed to
/// [`vendor`] as the artifact, because a package vendors over itself. The two
/// directories `vendor` stages through may not, because the first thing the
/// write phase does is remove them: handed one of them, the verb deletes the
/// artifact it verified a moment earlier. The staging path is worse than the
/// aside path, because `copy_tree` recreates what it deleted as an empty
/// directory and copies zero files out of it without an error.
fn at_or_inside(ancestor: &Path, path: &Path) -> bool {
    path.starts_with(ancestor)
}

/// Whether the vendored directory standing at the target is the package the
/// artifact declares, read from the `package:` each of them states.
///
/// [`vendor`] derives the target from a name and the derivation is not
/// injective, so a directory that carries a release record is not evidence that
/// the record covers this package. This asks the directory what it is, and it
/// is the whole of what keeps the removal in [`vendor`] from taking a package it
/// is not replacing.
///
/// **It runs before the first write and it writes nothing**, so it is one more
/// read in the phase that already reads. That is where
/// [#312](https://github.com/headwater-ai/headwater/issues/312) needs it: that
/// change restructures the write half of `vendor` so no removal happens before a
/// complete replacement exists, and a guard folded into the removal's error path
/// would have to move with it.
///
/// **Every message here is composed from a declared value**, never from
/// [`display`] of the target. [`identity`] sets the precedent and [`vendor`]'s
/// doc comment records what it cost to learn it.
///
/// **A resident name that is not a name is refused rather than compared.** The
/// manifest may be absent, unreadable, not a mapping, carry no `package:`, or
/// carry a value the grammar refuses, and all five states say the same thing: no
/// name to hold this artifact's against. A comparison would read the first four
/// as "some other package" and say so in a sentence that names nothing, and it
/// would read `package: ""` as a package called nothing at all.
fn holds_the_same_package(
    target: &Path,
    under: &str,
    declared: &str,
) -> Result<(), Vec<ResolveError>> {
    let resident = manifest_at(target)
        .ok()
        .and_then(|manifest| text(&manifest, "package"))
        .filter(|resident| names_a_package(resident));

    match resident {
        Some(resident) if resident == declared => Ok(()),
        Some(resident) => Err(refusal(
            under,
            &format!(
                "this directory holds `{resident}` and the artifact declares `{declared}`. Two \
                 package names reach one directory, because a `/` in a name becomes a `-` in \
                 the directory the name is created under, so vendoring this artifact would \
                 delete a package it is not replacing. Move `{under}` aside and vendor again: \
                 the lookup under `{PACKAGES}/` reads the `package:` of each manifest and never \
                 the name of the directory that carries it, so `{resident}` keeps resolving \
                 from wherever you move it"
            ),
        )),
        None => Err(refusal(
            under,
            &format!(
                "this directory carries a release record, and `{under}/{MANIFEST}` states no \
                 package name that can be read, so there is nothing here to hold the \
                 `{declared}` this artifact declares against. Every directory this verb writes \
                 carries a manifest that names a package, because an artifact without one is \
                 refused before a byte is written, so a directory in this state was not written \
                 by this verb. Move `{under}` aside and vendor again"
            ),
        )),
    }
}

/// The package a fetched artifact is, taken from the file the digest covers,
/// with the record's header held against it.
///
/// **The record's header is outside the digest and the manifest is inside it.**
/// [`release::members`] walks every file in the artifact except the record
/// itself, so `package.yml` — that it is there, and what it says — is covered by
/// the digest the consumer pinned, while the header lines of `release.yml` above
/// that digest are covered by nothing. An adversary who rewrites the header
/// moves no digest, and the honest pin still verifies. Until
/// [#297](https://github.com/headwater-ai/headwater/issues/297) that header
/// named the target directory of the vendor, so a record edited to name the
/// adopter's own package sent `remove_dir_all` at it and put the attacker's
/// bytes under its name, with the verb exiting 0.
///
/// **This is not a new rule, and no digest moves.**
/// [distribution and federation](../../../../docs/spec/distribution-and-federation.md#publishing)
/// already says "every consumer-facing reader takes the name from the manifest:
/// the lookup under `.headwater/packages/`, the release record, the vendor target directory
/// and the corpus descriptor", and the vendor target was the one reader in that
/// list that did not. Covering the header with the digest would be the other
/// repair and it is a different change: the digest field lives inside the file
/// it would hash, so it needs a canonical elided form and it moves every digest
/// anybody has published. Nothing here needs that, because the authenticated
/// declaration was already in the artifact — this reads it instead of the
/// unauthenticated one.
///
/// **What the digest buys the name, and what [`names_a_package`] buys it.** The
/// digest says a publisher wrote this name and that nobody has changed it since
/// the pin. It says nothing at all about the name being usable as a directory
/// name, and for a while nothing here checked that: `/` was turned into `-`, so
/// a name with a slash could not leave `.headwater/packages/`, and `..` has no slash and
/// survived, which made the target of a package named `..` the adopter's own
/// root. [#314](https://github.com/headwater-ai/headwater/issues/314) records
/// what that cost — an artifact scattered over an adopter's repository on the
/// first vendor and the repository deleted on the second — and the grammar
/// below closes it, along with `.`, a YAML null, an absolute path and every
/// other spelling of a value that is not a name.
///
/// **The two guarantees are separate and both are needed.** The digest says the
/// name is one a publisher wrote; the grammar says the name is one that can be
/// joined onto a path. Neither implies the other, and a forged header now fails
/// the first while a publisher's own honest `package: ..` fails the second.
///
/// An artifact that carries no manifest reaches [`manifest_at`] and is refused
/// by the error of the read rather than by anything written here. **The narrow
/// claim is the true one**: removing `package.yml` from a *published* artifact
/// moves the digest and [`release::verify`] refuses it by name. An artifact that
/// never carried one is a different case, it verifies cleanly against a record
/// resealed over what it does hold, and the refusal an adopter then reads is a
/// raw `No such file or directory` where every other refusal on this path is a
/// composed sentence.
///
/// **What the comparison covers, and why each field is in or out.**
///
/// The name is compared and it is what the target is derived from. **The
/// derivation is the fix and the comparison is the report**: with the comparison
/// removed the adopter's package still survives, because the target no longer
/// comes from the header either way. The comparison is what says so out loud
/// instead of silently vendoring an artifact under a name its own record
/// disputes. Between them they cover the only header field that steers a write.
///
/// The version is compared. It steers nothing here — resolution takes the
/// version from the manifest, and the record's copy is read only by the `--to`
/// guard of `taxonomy diff` and `taxonomy migrate`, which takes no pin at all —
/// so this adds no protection that path did not have. It is compared because
/// [`release::compute`] derives both from the manifest, so no publisher on any
/// engine that writes a record this way can produce a disagreeing pair, and
/// because [`agrees`] holds the name and the version of a package together one
/// level down. Reporting half of a forged header and passing the other half
/// would be the odd thing to do.
///
/// The engine range is compared, and this one is a refusal moved rather than a
/// refusal added. The manifest's copy is enforced at resolve by [`base`], so an
/// adversary who strips `requires_engine` from the record delays the refusal to
/// the adopter's next resolve rather than escaping it. A delayed refusal is one
/// the adopter meets after the bytes are on disk, which is exactly what the
/// range in the record exists to prevent.
///
/// **Absent is not a value that can agree with another absent, for the name,
/// and neither is any other value that is not a name.** A manifest whose
/// `package:` is absent, one whose value is `""`, and one whose value is a
/// YAML null are all refused outright rather than compared. Two blanks compared
/// equal is [#298](https://github.com/headwater-ai/headwater/issues/298)'s
/// defect in [`agrees`], and here it would name the target directory
/// `.headwater/packages/`. The guard is [`names_a_package`] and it reaches all three
/// spellings, because it asks what a name is rather than listing what a name is
/// not.
///
/// **The null case is a symptom of #298 closed here, and #298 itself stays
/// open.** This engine hands back a scalar's source text, and the source text
/// of a null is the literal `~`. So `is_empty()` is false, both sides compare
/// equal at `~`, and the artifact used to vendor into `.headwater/packages/~`. The grammar
/// refuses `~` as a name, so no adopter gets that directory — and it teaches
/// [`agrees`] nothing about absent versus null, which is where the ambiguity is
/// born and what #298 holds. Read this as *the route into an adopter's
/// `.headwater/packages/` is closed*, never as *the parse was fixed*.
///
/// The engine range is the opposite case and is compared as an [`Option`]: absent on
/// both sides is a publisher that states no floor, which [distribution and federation](../../../../docs/spec/distribution-and-federation.md) gives a meaning
/// to. The version sits between them — absent on both sides is a versionless
/// package, which the version pin refuses at resolve on its own terms, and a
/// second copy of that rule here would be a copy in a worse place.
///
/// **The name is compared before the version**, which is [`agrees`]'s ordering
/// and its reason: a package that is not the package you asked for makes the
/// question of its version moot. Every disagreement is reported, so a second run
/// does not have to discover the second one.
fn identity(root: &Path, fetched: &Path, record: &Release) -> Result<String, Vec<ResolveError>> {
    let manifest = manifest_at(fetched)?;
    let at = display(root, &fetched.join(release::RECORD));
    let beside = display(root, &fetched.join(MANIFEST));

    let declared = text(&manifest, "package").unwrap_or_default();
    if !names_a_package(&declared) {
        let states = match declared.is_empty() {
            true => "this states no `package:`".to_string(),
            false => format!("this states `package: {declared}`"),
        };
        return Err(refusal(
            &beside,
            &format!(
                "{states}, which is not a package name. A package name is one or more segments \
                 separated by `/`, and every segment opens and closes with a letter or a digit \
                 and otherwise holds letters, digits, `.`, `-` and `_`. It is the name a \
                 directory under `.headwater/packages/` is created under and replaced under, so a value \
                 outside that grammar names a directory that belongs to somebody else: `..` \
                 names the adopter's own root, `.` names `.headwater/packages/` itself, and an absent \
                 value would name `.headwater/packages/`. The name in the record is not a substitute, \
                 because the record is the one file the release digest does not cover"
            ),
        ));
    }

    let mut refused = Vec::new();
    if record.package != declared {
        refused.extend(refusal(
            &at,
            &format!(
                "this declares `package: {}` and {beside}, which the release digest covers, \
                 declares `package: {declared}`. One artifact states two names of itself, and \
                 the record's is the one a consumer reads without opening the artifact. The \
                 manifest decides, so `{}` is the directory under `.headwater/packages/` this would have \
                 replaced",
                record.package,
                declared.replace('/', "-"),
            ),
        ));
    }

    let carried = text(&manifest, "version").unwrap_or_default();
    if record.version != carried {
        refused.extend(refusal(
            &at,
            &format!(
                "this declares version `{}` and {beside}, which the release digest covers, \
                 declares `{carried}`. One artifact states two versions of itself, and each of \
                 them is what some reader downstream takes the release to be",
                record.version,
            ),
        ));
    }

    let range = text(&manifest, REQUIRES_ENGINE);
    if record.requires_engine != range {
        refused.extend(refusal(
            &at,
            &format!(
                "this declares {} and {beside}, which the release digest covers, declares {}. \
                 The record's copy is the one a consumer checks before the bytes land, so a \
                 record that states a different floor than the package does moves that refusal \
                 to the adopter's next resolve",
                stated(record.requires_engine.as_deref()),
                stated(range.as_deref()),
            ),
        ));
    }

    match refused.is_empty() {
        true => Ok(declared),
        false => Err(refused),
    }
}

/// An engine range as a message should say it, where absent is a state and not
/// an empty string.
fn stated(range: Option<&str>) -> String {
    match range {
        Some(range) => format!("`{REQUIRES_ENGINE}: {range}`"),
        None => format!("no `{REQUIRES_ENGINE}`"),
    }
}

/// Whether a string is a package name.
///
/// One or more segments separated by `/`, each matching
/// `[A-Za-z0-9]([A-Za-z0-9._-]*[A-Za-z0-9])?`. [Distribution and federation](../../../../docs/spec/distribution-and-federation.md)'s *Publishing* section
/// states the same grammar in prose, and this is the only reader of it.
///
/// **It is stated positively, and that is the whole of why it is complete.** A
/// blocklist would have to name `..`, then `.`, then `~`, then the empty
/// segment, then an absolute path, then a control character, and would still be
/// open to the next spelling of "not a name" that somebody writes. Everything
/// on that list is outside this grammar without being named by it.
///
/// **This is deliberately not [`leaves`], and the difference is the subject.**
/// `leaves` answers whether a *path* a publisher declared points out of the
/// package, and it is sound at its own level and false one level out:
/// [#303](https://github.com/headwater-ai/headwater/issues/303) records a
/// symlink walking past it, because a lexical reading of a declared path cannot
/// see the file system. A package name is a single scalar with no such
/// indirection in the question — measured on this path,
/// `std::fs::remove_dir_all` removes a symlink standing at `.headwater/packages/<name>`
/// rather than following it, so a link there escapes nothing — which is what
/// lets a lexical rule be the whole guard here. Reusing `leaves`'s
/// [`std::path::Component`] scan would inherit an argument that has already
/// failed once, in this file, on a neighbouring key.
///
/// **What it costs, said out loud rather than discovered later.** It refuses a
/// name holding a character outside ASCII, and it refuses `+`. There is no
/// registry and so no migration path, so a publisher already using such a name
/// is refused outright: every name declared anywhere in this tree passes, and
/// no fixture moved. It does **not** refuse the names Windows reserves —
/// `con`, `nul`, `aux` — because refusing `con` costs a legitimate name for a
/// package about containers and buys nothing on the platform this engine is
/// tested on.
fn names_a_package(declared: &str) -> bool {
    !declared.is_empty()
        && declared.split('/').all(|segment| {
            let bytes = segment.as_bytes();
            let alphanumeric = |byte: &u8| byte.is_ascii_alphanumeric();
            matches!(bytes.first(), Some(byte) if alphanumeric(byte))
                && matches!(bytes.last(), Some(byte) if alphanumeric(byte))
                && bytes
                    .iter()
                    .all(|byte| alphanumeric(byte) || matches!(byte, b'.' | b'-' | b'_'))
        })
}

/// Whether a path written in a manifest leaves the package that carries it.
fn leaves(path: &str) -> bool {
    Path::new(path)
        .components()
        .any(|part| part == std::path::Component::ParentDir)
        || Path::new(path).is_absolute()
}

/// Replace the text a span covers, where the span lies inside the source.
fn splice(source: &str, span: headwater_yaml::Span, with: &str) -> Option<String> {
    let before = source.get(..span.start.offset)?;
    let after = source.get(span.end.offset..)?;
    Some(format!("{before}{with}{after}"))
}

/// Copy a directory tree, creating what it needs.
///
/// **`to` must not lie inside `from`.** The `create_dir_all(to)` below runs
/// before the `read_dir(from)`, so a destination under the source is one of the
/// entries the listing returns and the recursion descends into what it is
/// writing. It ends at `ENAMETOOLONG` some hundred levels down, having written
/// a tree nobody asked for. This takes two paths and cannot check that itself
/// without deciding what a caller meant by them; [`vendor`] holds the check,
/// and its doc comment records the shape.
fn copy_tree(from: &Path, to: &Path) -> Result<(), String> {
    std::fs::create_dir_all(to)
        .map_err(|error| format!("cannot create {}: {error}", to.display()))?;
    let mut entries: Vec<PathBuf> = std::fs::read_dir(from)
        .map_err(|error| format!("cannot read {}: {error}", from.display()))?
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .collect();
    entries.sort();
    for entry in entries {
        let Some(name) = entry.file_name() else {
            continue;
        };
        let destination = to.join(name);
        if entry.is_dir() {
            copy_tree(&entry, &destination)?;
        } else {
            std::fs::copy(&entry, &destination)
                .map_err(|error| format!("cannot copy {}: {error}", entry.display()))?;
        }
    }
    Ok(())
}

/// The manifest of a package, as a reader of the repository would name it.
fn manifest_name(root: &Path, directory: &Path) -> String {
    display(root, &directory.join(MANIFEST))
}

/// A path as a reader of the repository would write it.
///
/// The `..` is resolved lexically rather than by the file system, because the
/// name in a message is for a person and `.headwater/packages/x/../../docs/y` names a file
/// that nobody can find in a tree view.
pub(crate) fn display(root: &Path, path: &Path) -> String {
    let mut parts: Vec<std::ffi::OsString> = Vec::new();
    for part in path.components() {
        match part {
            std::path::Component::ParentDir if !parts.is_empty() => {
                parts.pop();
            }
            std::path::Component::CurDir => {}
            other => parts.push(other.as_os_str().to_owned()),
        }
    }
    let flattened: PathBuf = parts.iter().collect();
    crate::spelling::slash(flattened.strip_prefix(root).unwrap_or(&flattened))
}

fn text(map: &Mapping, key: &str) -> Option<String> {
    map.get(key)
        .and_then(|node| node.value.as_scalar())
        .map(|scalar| scalar.text.clone())
}

/// The text of `key` as it is written, where it says something. A plain null
/// is no text, and the loader keeps it as the characters it was written with,
/// so [`text`] reads `~` where this reads nothing (#2756).
fn nonblank(map: &Mapping, key: &str) -> Option<String> {
    let scalar = map.get(key)?.value.as_scalar()?;
    let blank = headwater_yaml::core_schema::as_null(scalar) || scalar.text.trim().is_empty();
    (!blank).then(|| scalar.text.clone())
}

/// Refuse a publish whose bundles hold an `override` or a `remove`: one lead,
/// then one error for each operation, at its span in the bundle that holds it.
///
/// [Distribution and federation](../../../../docs/spec/distribution-and-federation.md#publishing)
/// states the rule. [`crate::Rewrite`] says which source is a bundle, and
/// `taxonomy resolve` refuses on the same reading (`Resolution::unrewritten`).
fn unrewritten(declared: &str, resolution: &crate::Resolution) -> Result<(), Vec<ResolveError>> {
    if resolution.rewrites.is_empty() {
        return Ok(());
    }
    let mut out = refusal(
        declared,
        &format!(
            "a bundle this package ships holds {} `override` or `remove` operation(s), so nothing \
             was written. {}.",
            resolution.rewrites.len(),
            crate::REWRITE_REMEDY
        ),
    );
    out.extend(resolution.rewrites.iter().map(|rewrite| {
        ResolveError::new(
            ResolveErrorKind::SourceRefused(
                "a bundle holds no `override` and no `remove`".to_string(),
            ),
            &resolution.sources[rewrite.source],
            &rewrite.at,
            rewrite.span,
        )
    }));
    Err(out)
}

/// A version that a release can carry: one this engine can order (#2396).
///
/// The owner ruled on 2026-12-14 that `taxonomy publish` refuses any other
/// version rather than warn about it. Every reader downstream selects a release
/// by a range, and a range reads only a version in one of the forms HW-DR-0157
/// states, so a release of `banana` could be published and never resolved,
/// migrated to or required. Publish alone calls this: `resolve` and `vendor`
/// read releases that already exist.
fn orderable(declares: &str, version: &str) -> Result<(), Vec<ResolveError>> {
    release::Version::read(version).map(|_| ()).map_err(|why| {
        refusal(
            declares,
            &format!(
                "this declares `version: {version}`, which is not a version this engine can \
                 order: {why}. A consumer selects a release by a range, and no range can select \
                 it. Write one to three numbers, such as `1.0` or `1.0.0`, or a SemVer 2.0.0 \
                 version in full, such as `2.0.0-acme.1` or `2.0.0+acme.2`"
            ),
        )
    })
}

/// A `requires_engine` range that names no build (#2761).
///
/// `advice` follows the remedy, for a caller whose reader cannot edit this
/// manifest. Publish alone calls this, on the terms [`orderable`] states:
/// `resolve` and `vendor` read releases that already exist.
fn names_no_build(
    declares: &str,
    manifest: &Mapping,
    advice: &str,
) -> Result<(), Vec<ResolveError>> {
    match text(manifest, REQUIRES_ENGINE).and_then(|range| build_in(REQUIRES_ENGINE, &range)) {
        Some(why) => Err(refusal(declares, &format!("{why}{advice}"))),
        None => Ok(()),
    }
}

/// Why the range at `key` is refused where it names a build, and the first
/// half of the remedy, with no full stop. The `engine` key of a corpus and
/// `requires_engine` of a package are refused in these words.
fn build_in(key: &str, range: &str) -> Option<String> {
    let term = release::names_a_build(range)?;
    Some(format!(
        "`{key}: {range:?}` names a build in `{term}`, and no comparison of a range reads the \
         text after the `+`. Take that text out of the range"
    ))
}

fn refusal(source: &str, message: &str) -> Vec<ResolveError> {
    vec![refusal_at(source, message)]
}

/// One refusal, for a caller that already holds a list of them.
///
/// [`crate::template`] reports every bad template of a package rather than the
/// first, so it builds its own list and needs one error at a time. Both
/// spellings make the same value.
pub(crate) fn refusal_at(source: &str, message: &str) -> ResolveError {
    ResolveError::new(
        ResolveErrorKind::SourceRefused(message.to_string()),
        source,
        "",
        headwater_yaml::Span::default(),
    )
}

#[cfg(test)]
mod tests {
    use super::names_a_package;
    use super::{carries_a_mount, Delivery, Direct};

    /// The manifest of a one-file package goes last, because it holds the
    /// release record, and a complete record means a complete artifact.
    ///
    /// The last of the other files cannot be written: it is a file where the
    /// one before it needs a directory.
    #[test]
    fn a_write_that_stops_leaves_no_manifest_of_a_one_file_package() {
        let at =
            std::env::temp_dir().join(format!("headwater-resolve-last-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&at);
        let _gone = Gone(at.clone());
        std::fs::create_dir_all(&at).expect("the directory is made");
        let mode = std::fs::metadata(&at).expect("it is there").permissions();
        let staged = |path: &str, text: &str| super::Staged {
            path: path.to_string(),
            bytes: text.as_bytes().to_vec(),
            mode: mode.clone(),
        };
        let manifest = "package: a/b\ncontents:\n  taxonomy: package.yml\n";
        let loaded = headwater_yaml::load(manifest).expect("it loads");
        let map = loaded.value.as_map().expect("a mapping");
        let mut files = vec![staged("package.yml", manifest), staged("z/a", "a\n")];
        super::write_artifact("dist", &at, &files, map).expect("the set is written");
        assert!(at.join("package.yml").is_file());

        std::fs::remove_file(at.join("package.yml")).expect("it is removed");
        files.push(staged("z", "a file\n"));
        super::write_artifact("dist", &at, &files, map).expect_err("the last file is refused");
        assert!(at.join("z/a").is_file() && !at.join("package.yml").exists());
    }

    /// A clear of a marked staging directory that stops part-way leaves the
    /// marker, so the next publish still knows the directory as its own.
    ///
    /// A kill cannot be asked for here, so an entry that cannot be removed
    /// stops the clear where a kill would. Unix alone: a directory without
    /// write permission stops a delete there and not on Windows. The kill
    /// sweep in `tests/killed_publish.rs` holds the same property on Windows,
    /// with a real kill.
    #[cfg(unix)]
    #[test]
    fn a_clear_that_stops_part_way_leaves_the_marker_and_the_next_clear_finishes() {
        use std::os::unix::fs::PermissionsExt;

        let staging = std::env::temp_dir().join(format!(
            "headwater-resolve-marked-{}~staging",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&staging);
        let _gone = Gone(staging.clone());
        std::fs::create_dir_all(&staging).expect("the staging directory is made");
        // A clear that removes entries in the order the directory lists them
        // takes the marker first where the marker lists first, and NTFS lists
        // it first. Each filesystem orders a listing its own way, so the case
        // plants the marker and the artifact in both orders and under several
        // names until the marker lists before the artifact.
        let listed = |name: &str| {
            std::fs::read_dir(&staging)
                .expect("the staging directory lists")
                .position(|entry| entry.expect("an entry reads").file_name() == name)
        };
        let held = (0..64)
            .find_map(|attempt| {
                let name = format!("{}-{attempt}", super::ASSEMBLY);
                let held = staging.join(&name);
                if attempt % 2 == 0 {
                    std::fs::write(staging.join(super::MARKER), super::MARKER_TEXT)
                        .expect("marked");
                    std::fs::create_dir(&held).expect("the artifact directory is made");
                } else {
                    std::fs::create_dir(&held).expect("the artifact directory is made");
                    std::fs::write(staging.join(super::MARKER), super::MARKER_TEXT)
                        .expect("marked");
                }
                if listed(super::MARKER) < listed(&name) {
                    return Some(held);
                }
                std::fs::remove_dir(&held).expect("the artifact directory goes");
                std::fs::remove_file(staging.join(super::MARKER)).expect("the marker goes");
                None
            })
            .expect("no name lists after the marker in 64 attempts");
        std::fs::write(held.join("member.yml"), "a: 1\n").expect("a member is written");
        std::fs::set_permissions(&held, std::fs::Permissions::from_mode(0o555))
            .expect("the directory is made read-only");

        let stopped = super::clear_staging(&staging);
        std::fs::set_permissions(&held, std::fs::Permissions::from_mode(0o755))
            .expect("the directory is made writable again");
        assert!(
            stopped.is_err(),
            "the clear stops at the entry it cannot remove"
        );
        assert!(
            staging.join(super::MARKER).is_file(),
            "a clear that stopped part-way took the marker, so the next publish refuses \
             the directory as somebody else's"
        );

        assert_eq!(
            super::clear_staging(&staging),
            Ok(()),
            "the next clear finishes"
        );
        assert!(!staging.exists(), "and the directory is gone");
    }

    /// A scratch directory that removes itself, so a failed case leaves
    /// nothing in the temporary directory.
    struct Gone(std::path::PathBuf);

    impl Drop for Gone {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    /// Which rename failures say the output path is a mount, and which say the
    /// publish is broken.
    ///
    /// This holds the classifier and **not** the wiring between it and what a
    /// publisher is told. Nothing here would notice
    /// [`super::deliver`] discarding the answer, which is the defect
    /// [#664](https://github.com/headwater-ai/headwater/issues/664) is about, so
    /// this case is not a substitute for the mount-point case in
    /// `tests/killed_publish.rs`. It runs everywhere and that one does not,
    /// which is the whole of what it is for.
    #[test]
    fn two_rename_failures_fall_back_and_every_other_kind_refuses() {
        use std::io::ErrorKind;

        for kind in [ErrorKind::ResourceBusy, ErrorKind::CrossesDevices] {
            assert!(
                carries_a_mount(&std::io::Error::from(kind)),
                "{kind:?} is a mount point or another filesystem, and the artifact is written \
                 where it was asked for"
            );
        }
        for kind in [
            ErrorKind::PermissionDenied,
            ErrorKind::NotFound,
            ErrorKind::AlreadyExists,
            ErrorKind::InvalidInput,
            ErrorKind::Other,
        ] {
            assert!(
                !carries_a_mount(&std::io::Error::from(kind)),
                "{kind:?} is a broken publish and it is refused rather than written around"
            );
        }
    }

    /// Every delivery reports itself, and only the weaker ones explain.
    ///
    /// Two `direct` arms and not one: the mount point is the arm
    /// [#664](https://github.com/headwater-ai/headwater/issues/664) names, and
    /// the missing sibling is the one it does not.
    #[test]
    fn every_delivery_has_a_wire_value_and_only_a_direct_one_explains() {
        assert_eq!(Delivery::Renamed.wire(), "renamed");
        assert_eq!(Delivery::Renamed.shortfall(), None);
        for direct in [
            Direct::NoSibling,
            Direct::Mount {
                error: "Device or resource busy (os error 16)".to_string(),
            },
        ] {
            let delivery = Delivery::Direct(direct.clone());
            assert_eq!(delivery.wire(), "direct", "{direct:?}");
            let shortfall = delivery
                .shortfall()
                .unwrap_or_else(|| panic!("{direct:?} explains nothing to a publisher"));
            assert!(
                !shortfall.is_empty() && shortfall.ends_with(|last: char| last != '.'),
                "the shortfall is a clause the caller finishes, not a sentence: {shortfall}"
            );
        }
    }

    /// Every package name declared anywhere in this tree.
    ///
    /// The grammar has no registry behind it and so no migration path, which
    /// makes "nothing in this tree moves" a claim worth holding rather than
    /// asserting. `.headwater/packages/headwater-standard/package.yml` declares the first
    /// one and the fixtures of `tests/publish.rs` and the conformance suite
    /// declare the rest.
    #[test]
    fn every_name_this_tree_declares_is_a_package_name() {
        for name in [
            "headwater/standard",
            "acme/headwater-taxonomy",
            "acme/fixture",
            "acme/taxonomy",
            "acme/work-items",
            "acme/victim",
            "acme/attacker",
            "audit/fixture",
            "headwater/fixture",
        ] {
            assert!(names_a_package(name), "{name} is declared in this tree");
        }
    }

    /// The values that reached a directory under an adopter's `.headwater/packages/`, and
    /// the one that was already closed.
    ///
    /// Each of these was measured landing somewhere before
    /// [#314](https://github.com/headwater-ai/headwater/issues/314). `..` and
    /// `.` are the two that reached outside the directory the name is for, and
    /// the rest are litter. None of them is named by the grammar, which is the
    /// point of stating it positively.
    #[test]
    fn no_value_that_is_not_a_name_is_one() {
        for name in [
            "", "..", ".", "...", "~", "-x", ".hidden", "..-x", "/etc/hw", "a/../..", "a/", "/a",
            "a//b", "a b", "a\0b",
        ] {
            assert!(!names_a_package(name), "{name:?} is not a package name");
        }
    }

    /// The costs the doc comment states, held rather than left in prose.
    ///
    /// A name outside ASCII is refused and so is `+`. The names Windows
    /// reserves are not refused, because refusing `con` costs a legitimate name
    /// and buys nothing on the platform this engine is tested on. A `.`, a `-`
    /// and a `_` inside a segment are all fine, and the same characters at
    /// either end of one are not.
    #[test]
    fn the_boundary_of_the_grammar_is_where_the_doc_comment_says() {
        assert!(!names_a_package("acmé/fixture"));
        assert!(!names_a_package("acme/c++"));
        assert!(names_a_package("con"));
        assert!(names_a_package("nul"));
        assert!(names_a_package("acme/head.water_taxonomy-2"));
        assert!(!names_a_package("acme/.fixture"));
        assert!(!names_a_package("acme/fixture-"));
        assert!(names_a_package("a"));
        assert!(names_a_package("a/b/c"));
    }

    /// The top-level entries a manifest names under `contents` (#1103): the
    /// first segment of each value inside the package, and nothing for a value
    /// that climbs out of it or is absolute.
    #[test]
    fn content_roots_are_the_first_segment_of_each_value_inside_the_package() {
        let source = "package: acme/x
contents:
  taxonomy: taxonomy.yml
  bundles: ../../docs/taxonomies
  assemblies: assemblies/
  doctrine: ./doctrine/pages
  examples: examples/one/../two
  elsewhere: /abs/path
  climbs: a/../../b
";
        let root = headwater_yaml::load(source).expect("the fixture loads");
        let manifest = root.value.as_map().expect("a mapping");
        assert_eq!(
            super::content_roots(manifest),
            ["assemblies", "doctrine", "examples", "taxonomy.yml"]
        );
        let bare = headwater_yaml::load("package: acme/x\n").expect("the fixture loads");
        assert!(super::content_roots(bare.value.as_map().expect("a mapping")).is_empty());
    }

    /// A scratch directory of its own for one case, under the system temp
    /// directory, keyed on the case and the process.
    #[cfg(windows)]
    fn held_scratch(case: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "headwater-resolve-held-{case}-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("from").join("sub")).expect("the fixture is built");
        std::fs::write(dir.join("from").join("sub").join("file.yml"), "a: 1\n")
            .expect("the fixture is built");
        dir
    }

    /// Hold a directory handle on `held` on a second thread for `hold`, and
    /// return once the handle is open. The handle is what `read_dir` opens,
    /// the same handle a census walk holds while it lists a directory.
    #[cfg(windows)]
    fn hold_below(
        held: std::path::PathBuf,
        hold: std::time::Duration,
    ) -> std::thread::JoinHandle<()> {
        let open = std::sync::Arc::new(std::sync::Barrier::new(2));
        let signal = std::sync::Arc::clone(&open);
        let holder = std::thread::spawn(move || {
            let listing = std::fs::read_dir(&held).expect("the held directory lists");
            signal.wait();
            std::thread::sleep(hold);
            drop(listing);
        });
        open.wait();
        holder
    }

    /// #2432: on Windows, a directory handle held below the directory a
    /// publish renames into place refuses the rename with `ERROR_ACCESS_DENIED`
    /// (os error 5). Run `49905506667` met it in `json.rs`, where a census walk
    /// of the same test binary listed the staging directory. A holder that
    /// lets go inside the retry budget does not refuse the rename.
    #[cfg(windows)]
    #[test]
    fn a_rename_waits_out_a_handle_held_below_the_directory() {
        let dir = held_scratch("brief");
        let (from, to) = (dir.join("from"), dir.join("to"));
        let holder = hold_below(from.join("sub"), std::time::Duration::from_millis(300));
        let moved = super::rename_into_place(&from, &to);
        holder.join().expect("the holder thread ends");
        if let Err(error) = moved {
            panic!("the rename refused while a handle was held below it: {error}");
        }
        assert!(to.join("sub").join("file.yml").is_file());
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The retry of `rename_into_place` tries a held refusal again, and stops
    /// at the first success. Any platform: the rename is a stand-in that
    /// refuses with os error 5 twice and then moves.
    #[test]
    fn a_held_refusal_is_tried_again_until_the_rename_moves() {
        let mut tries = 0;
        let moved = super::rename_retrying(
            9,
            std::time::Duration::ZERO,
            || {
                tries += 1;
                match tries {
                    1 | 2 => Err(std::io::Error::from_raw_os_error(5)),
                    _ => Ok(()),
                }
            },
            |error| super::held_below(error, true),
        );
        assert!(moved.is_ok(), "{moved:?}");
        assert_eq!(tries, 3);
    }

    /// The retry is bounded by a count of tries: a holder that never lets go
    /// is refused after the last try, the refusal names the count, and a
    /// refusal made on the first try reads as the bare error.
    #[test]
    fn a_held_refusal_that_outlasts_the_budget_stands_and_names_the_count() {
        let mut tries = 0;
        let refused = super::rename_retrying(
            4,
            std::time::Duration::ZERO,
            || {
                tries += 1;
                Err(std::io::Error::from_raw_os_error(32))
            },
            |error| super::held_below(error, true),
        )
        .expect_err("a holder that stays is refused");
        assert_eq!((tries, refused.attempts), (4, 4));
        let said = super::unmoved_into_place(&refused);
        assert!(said.contains("tried 4 times"), "{said}");
        assert!(
            said.contains("Nothing was written into the output directory"),
            "{said}"
        );

        let once = super::Unmoved {
            error: std::io::Error::from_raw_os_error(5),
            attempts: 1,
        };
        assert_eq!(once.to_string(), once.error.to_string());
    }

    /// Only a held refusal is tried again. Any other error, and a mount's
    /// `EBUSY` above all, returns on the first try, because `deliver` falls
    /// back on it at once. On Unix, the numbers 5 and 32 mean `EIO` and
    /// `EPIPE`, so nothing is held there.
    #[test]
    fn only_a_held_refusal_on_windows_is_tried_again() {
        for raw in [5, 32] {
            let error = std::io::Error::from_raw_os_error(raw);
            assert!(super::held_below(&error, true), "{raw} on Windows");
            assert!(!super::held_below(&error, false), "{raw} on Unix");
        }
        let busy = std::io::Error::from(std::io::ErrorKind::ResourceBusy);
        assert!(!super::held_below(&busy, true));
        assert!(!super::held_below(
            &std::io::Error::from_raw_os_error(2),
            true
        ));

        let mut tries = 0;
        let refused = super::rename_retrying(
            9,
            std::time::Duration::ZERO,
            || {
                tries += 1;
                Err(std::io::Error::from_raw_os_error(2))
            },
            |error| super::held_below(error, true),
        )
        .expect_err("an absent source is refused");
        assert_eq!((tries, refused.attempts), (1, 1));
    }

    /// #2432, the bound on Windows: a handle held below the directory for
    /// longer than the whole retry budget still refuses the rename, the
    /// refusal names the tries, and the target is not written. A budget of
    /// three tries from 10 ms keeps the case short.
    #[cfg(windows)]
    #[test]
    fn a_handle_held_past_the_budget_still_refuses_the_rename() {
        let dir = held_scratch("stays");
        let (from, to) = (dir.join("from"), dir.join("to"));
        let holder = hold_below(from.join("sub"), std::time::Duration::from_millis(1_500));
        let refused = super::rename_retrying(
            3,
            std::time::Duration::from_millis(10),
            || std::fs::rename(&from, &to),
            |error| super::held_below(error, true),
        );
        holder.join().expect("the holder thread ends");
        let refused = refused.expect_err("a holder past the budget refuses the rename");
        assert_eq!(refused.attempts, 3);
        assert_eq!(refused.error.raw_os_error(), Some(5));
        let said = super::unmoved_into_place(&refused);
        assert!(said.contains("tried 3 times"), "{said}");
        assert!(!to.exists(), "the target is untouched");
        assert!(from.join("sub").join("file.yml").is_file());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
