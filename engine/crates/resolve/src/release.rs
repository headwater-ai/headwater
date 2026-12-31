// SPDX-License-Identifier: Apache-2.0
//! A published package, and the check a consumer runs over one that arrived
//! from somewhere else.
//!
//! [Distribution and federation](../../../../docs/spec/distribution-and-federation.md#publishing):
//! "Publishing is a release: a semantic version, a changelog, an integrity
//! digest, and a migration payload for any major bump. Distribution is over the
//! registry or repository that the organization already uses. The engine
//! requires only that it can fetch a version and check its digest." This module
//! is the digest half of that sentence, and the paragraphs below say what the
//! digest proves and what it does not.
//!
//! # This crate never fetches, and that is a structural guarantee
//!
//! [The vision and scope](../../../../docs/spec/vision-and-scope.md#non-negotiables)
//! forbids a network dependency at check time, and no crate the checking loop
//! reaches depends on the network. This crate reads a directory. When
//! `headwater taxonomy vendor` is given a location, `headwater-fetch` turns it
//! into a directory first, and
//! [HW-DR-0075](../../../../docs/decisions/0075-the-vendor-verb-may-take-a-location-and-the-fetch-lives-only-in-a-crate-the-checking-loop-never-links.md)
//! confines that crate to the binary. So the guarantee is a property of this
//! crate rather than a rule anybody polices: there is no code path in this
//! crate that opens a socket, and `crates/cli/tests/network_boundary.rs` fails
//! if one arrives through a dependency.
//!
//! # What the digest proves, and what it does not
//!
//! **It proves that the artifact in front of the engine is the artifact the
//! consumer pinned.** The pin is a digest written into
//! `.headwater/taxonomy.yml`, which is authored, committed and read in a diff.
//! `vendor` recomputes the digest from the bytes on disk and refuses when the
//! two differ, naming each file that moved. An artifact that a proxy, a mirror
//! or a rebuilt release changed between the pin and the use is refused.
//!
//! **It does not prove that the record's own header is the publisher's.** The
//! digest is over the member list and [`members`] skips the record itself, so
//! the header lines above the digest — the format, the package, the version and
//! the engine range — are covered by nothing. [Distribution and federation](../../../../docs/spec/distribution-and-federation.md) states that non-coverage as
//! the design and it cannot be otherwise while the digest field sits inside the
//! file that would be hashed. What keeps that out of the vendor's way is that
//! `package.yml` is inside the walk, so the artifact carries an authenticated
//! declaration of what it is: [`crate::package::vendor`] reads the name, the
//! version and the engine range out of that and refuses a header disagreeing
//! with it, rather than believing the header. Until
//! [#297](https://github.com/headwater-ai/headwater/issues/297) it believed the
//! header, and the header named the directory it deleted.
//!
//! That is about a `release.yml`. A one-file package has no header that states
//! an identity, and [`crate::one_file`] says what holds the bytes of its record.
//!
//! **It is not harmless everywhere, and the scope of that sentence is one
//! verb.** `taxonomy diff` and `taxonomy migrate` reach a record through [`at`]
//! rather than through [`verify`], gate on its `package` field against the
//! lock, and take **no pin at all** on that path. `migrate` then applies a
//! payload to the adopter's corpus after gating on a field nothing
//! authenticated. So the honest statement is that the header is authenticated
//! for `vendor`, and that every other reader of one trusts it.
//!
//! **It does not prove who published the artifact.** A digest with no signature
//! over it authenticates the pin and never the publisher, so the first fetch —
//! the one that produced the pin — rests on whatever channel carried the digest.
//! That channel is the publisher's release notes or its registry, and it is
//! outside this engine. A consumer who copies the digest out of the artifact
//! they just downloaded has pinned nothing, which is why `vendor` refuses to
//! run with no pin instead of recording what it found.
//!
//! Nothing here is a signature, and closing that gap needs a key, a channel that
//! distributes the key, and a revocation story. None of the three is decided,
//! and the obligation record says so rather than a field named `signature` that
//! holds a digest.
//!
//! # Why the in-house SHA-256 and not a vetted crate
//!
//! `headwater_hash` states the limit of its own argument: every other digest
//! this engine writes is an integrity mark inside a repository that already
//! holds the bytes, and this one is a check on an artifact from elsewhere. The
//! decision to reuse it anyway is [Q22](../../../../docs/spec/decisions.md#q22--the-integrity-posture-of-a-published-package),
//! and it rests on what the two options actually buy.
//!
//! A vetted implementation buys a correct SHA-256. It does not buy
//! authentication, because the design above gets its strength from where the
//! expected digest comes from rather than from who wrote the compression
//! function. What the adversary has to produce is a second preimage of SHA-256,
//! and the defense against that is the algorithm.
//!
//! So the risk that a dependency would answer is an implementation defect, and
//! that risk is answerable by evidence. `headwater_hash` carries the published
//! FIPS 180-4 vectors and every length around a block boundary, and
//! `headwater_hash`'s `tests/oracle.rs` holds sixteen further subjects against
//! `sha256sum`, which is an implementation nobody here wrote. A cross-check
//! against a second implementation measures the property a vetted crate would
//! only assert.

use crate::error::{ResolveError, ResolveErrorKind};
use crate::one_file;
use crate::package::MANIFEST;
use headwater_yaml::json::Json;
use headwater_yaml::Mapping;
use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

/// The file a published package carries at its root.
pub const RECORD: &str = "release.yml";

/// The format of that file. A reader that meets any other token refuses rather
/// than guessing, on the same terms the lock takes. It compares and never
/// orders, so it says nothing about which of the two came first.
pub const FORMAT: u32 = 1;

/// The version of this engine, which is what a `requires_engine` range is read
/// against.
///
/// A range is unreadable without a version to compare it to, and until this
/// module there was none: the workspace carried the placeholder `0.0.0` and no
/// verb printed it. The number below is the tag this repository published.
pub const ENGINE: &str = env!("CARGO_PKG_VERSION");

/// The commit `git describe --always --dirty --tags` named at build time, or
/// `None` when the build ran outside a git checkout.
///
/// [HW-DR-0060](../../../../docs/decisions/0060-the-engine-s-version-stays-one-number-and-a-build-s-exact-commit-is-a-separate-unwired-fact.md)
/// is why this is not [`ENGINE`] and why nothing reads it today. `ENGINE` is
/// the number a `requires_engine` range compares against; this is a fact
/// about how the binary was built, and never a version. `cargo publish`'s
/// package tarball carries no `.git`, so a crate built from crates.io carries
/// `None` here, by design and not by failure.
pub const BUILD_COMMIT: Option<&str> = option_env!("HEADWATER_BUILD_DESCRIBE");

/// The label that the person who built this engine gave the build, from the
/// variable `HEADWATER_BUILD_LABEL` of the build, or `None` where it was unset.
///
/// [HW-DR-0195](../../../../docs/decisions/0195-a-build-label-is-a-name-of-its-own-and-a-corpus-asks-for-it-with-the-engine-label-key.md)
/// rules on it. It is a third fact beside [`ENGINE`] and [`BUILD_COMMIT`], and
/// no string joins two of them. It says which build a builder says this is,
/// and it proves nothing about the bytes.
///
/// `option_env!` is what makes a changed variable build this crate again.
/// Do not add `cargo:rerun-if-env-changed` to `build.rs` for it: one such line
/// turns off the rerun on a changed file, and [`BUILD_COMMIT`] then goes stale.
pub const BUILD_LABEL: Option<&str> = option_env!("HEADWATER_BUILD_LABEL");

/// A build with a label outside the grammar fails here. The empty string is
/// one, so a script whose variable expanded to nothing does not produce an
/// engine without a label in silence.
const _: () = assert!(
    match BUILD_LABEL {
        Some(label) => is_build_label(label),
        None => true,
    },
    "HEADWATER_BUILD_LABEL is not a build label. A build label is 1 to 64 characters, and each \
     one is an ASCII letter, a digit, `-` or `.`. Unset the variable to build an engine with no \
     label"
);

/// Whether `text` is a build label: 1 to 64 characters, each an ASCII letter,
/// a digit, `-` or `.`.
///
/// The build and the `engine_label` key of the consumer declaration both read
/// this, so a corpus can state every label that a build can carry.
pub const fn is_build_label(text: &str) -> bool {
    let bytes = text.as_bytes();
    let mut at = 0;
    while at < bytes.len() {
        if !(bytes[at].is_ascii_alphanumeric() || bytes[at] == b'-' || bytes[at] == b'.') {
            return false;
        }
        at += 1;
    }
    !bytes.is_empty() && bytes.len() <= 64
}

/// The shape of the JSON document `taxonomy publish --json` writes, which a
/// consumer of that document pins rather than [`ENGINE`].
///
/// A member added moves the minor and a member removed or renamed moves the
/// major, which is the rule every other document this binary writes states
/// for itself.
pub const DOCUMENT: &str = "1.1";

/// One published package: what it is, and the digest of every file in it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Release {
    pub package: String,
    pub version: String,
    /// The engine range the manifest declares, where it declares one.
    pub requires_engine: Option<String>,
    /// The digest over the member list, which is the number a consumer pins.
    pub digest: String,
    /// Every file in the artifact except the record itself, sorted by path.
    pub members: Vec<Member>,
}

/// One file of a published package, and the digest of its bytes.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Member {
    /// The path inside the artifact, with `/` separators on every platform.
    pub path: String,
    pub digest: String,
}

/// What a release record refuses to be read as, or an artifact refuses to be.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReleaseError {
    /// The directory carries no record, so it is not a published package.
    Absent(PathBuf),
    /// The release record itself cannot be read.
    Unreadable(String),
    /// A member of the artifact, a file other than the record, cannot be
    /// read or is not a regular file. The message names the member and says
    /// nothing about the record, which may be sound (#1567).
    Member(String),
    Malformed(String),
    /// The declared `format` token is not the one this engine writes. [`read`]
    /// compares the raw token to [`FORMAT`] for inequality and never orders the
    /// two, so this variant carries a mismatch and no direction: a record at an
    /// earlier format, a record at a later one, and a token that is not a
    /// number at all all arrive here. No engine need have written any of them.
    /// A hand-edited `format` field lands here and nowhere else, because this
    /// check runs before the digest check below it, and that digest covers the
    /// member list rather than the `release:` header. The message therefore
    /// says which token was found and which one this engine wants, and names no
    /// author.
    ///
    /// A block with no token at all is [`ReleaseError::Malformed`], by
    /// [`format_of`].
    ///
    /// The remedy it names is a consumer's. The consumers are [`verify`] under
    /// `headwater taxonomy vendor`, the record read under `taxonomy diff` and
    /// `migrate`, and the one the conformance crate reads out of an installed
    /// package. Each holds an artifact somebody else published and cannot
    /// publish it, so this arm points at an engine and at an artifact, and at
    /// no verb of this one. `headwater taxonomy publish` reaches this arm too,
    /// over a source with such a file, and it adds the remedy of a publisher
    /// to this message itself (#2912).
    Format {
        found: String,
    },
    /// The record's own digest does not cover the member list beside it, so the
    /// record was edited.
    RecordMoved {
        declared: String,
        actual: String,
    },
    /// The artifact is not the one the consumer pinned.
    NotPinned {
        pinned: String,
        actual: String,
    },
    /// The artifact does not match its own record. Each entry names one file.
    Diverged(Vec<Divergence>),
    /// The package declares an engine range this engine is outside of.
    Engine {
        package: String,
        range: String,
        engine: String,
    },
    /// A range that this engine cannot read at all.
    Range {
        range: String,
        why: String,
    },
}

/// One way an artifact fails to be what its record says it is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Divergence {
    /// The file is there and its bytes are not the published ones.
    Changed {
        path: String,
        published: String,
        actual: String,
    },
    /// The record names the file and the artifact does not carry it.
    Missing(String),
    /// The artifact carries the file and the record names no such member.
    Unnamed(String),
}

impl std::fmt::Display for Divergence {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Divergence::Changed {
                path,
                published,
                actual,
            } => write!(
                f,
                "{path} was published as {published} and these bytes are {actual}"
            ),
            Divergence::Missing(path) => {
                write!(
                    f,
                    "{path} is named by the record and is not in the artifact"
                )
            }
            Divergence::Unnamed(path) => {
                write!(
                    f,
                    "{path} is in the artifact and the record names no such member"
                )
            }
        }
    }
}

impl std::fmt::Display for ReleaseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ReleaseError::Absent(path) => write!(
                f,
                "{} carries no {RECORD}, and no `{}:` block ends a {MANIFEST} in it, so it is not \
                 a published package. `headwater taxonomy publish` writes the record",
                path.display(),
                one_file::BLOCK
            ),
            ReleaseError::Unreadable(why) => write!(f, "the release record cannot be read: {why}"),
            ReleaseError::Member(why) => {
                write!(f, "a member of the artifact cannot be read: {why}")
            }
            ReleaseError::Malformed(what) => write!(f, "the release record is malformed: {what}"),
            ReleaseError::Format { found } => write!(
                f,
                "the release record declares format `{found}` and this engine reads and writes \
                 {FORMAT}. Take an engine that reads format `{found}`, or an artifact at \
                 format {FORMAT}"
            ),
            ReleaseError::RecordMoved { declared, actual } => write!(
                f,
                "the release record declares the digest {declared} and its own member list \
                 hashes to {actual}. The record was edited after it was written"
            ),
            ReleaseError::NotPinned { pinned, actual } => write!(
                f,
                "this repository pins {pinned} and the artifact is {actual}. \
                 The pin is what a fetch is checked against, so the artifact is refused"
            ),
            ReleaseError::Diverged(entries) => {
                write!(
                    f,
                    "the artifact is not what its own record says it is, in {} place{}:",
                    entries.len(),
                    if entries.len() == 1 { "" } else { "s" }
                )?;
                for entry in entries {
                    write!(f, "\n  {entry}")?;
                }
                Ok(())
            }
            ReleaseError::Engine {
                package,
                range,
                engine,
            } => write!(
                f,
                "{package} requires an engine in `{range}` and this engine is {engine}"
            ),
            ReleaseError::Range { range, why } => {
                write!(f, "`requires_engine: \"{range}\"` cannot be read: {why}")
            }
        }
    }
}

/// A release failure as a resolution error, so a caller that renders one list
/// renders one list.
pub fn as_error(source: &str, error: &ReleaseError) -> Vec<ResolveError> {
    vec![ResolveError::new(
        ResolveErrorKind::SourceRefused(error.to_string()),
        source,
        "",
        headwater_yaml::Span::default(),
    )]
}

/// The canonical text the release digest is over.
///
/// One line per member, path and digest separated by a tab, sorted by path, and
/// the record's own bytes are not in it. The digest is therefore over what the
/// artifact holds rather than over a file that carries the digest, which is the
/// self-reference a digest inside its own artifact would otherwise have.
pub fn canonical(members: &[Member]) -> String {
    let mut sorted = members.to_vec();
    sorted.sort();
    let mut out = String::new();
    for member in &sorted {
        out.push_str(&member.path);
        out.push('\t');
        out.push_str(&member.digest);
        out.push('\n');
    }
    out
}

/// The digest of a member list.
pub fn digest_of(members: &[Member]) -> String {
    headwater_hash::digest(canonical(members).as_bytes())
}

/// Every file under a directory, as members, sorted by path.
///
/// Nothing is skipped except the record itself. A directory that arrived with
/// the machinery of its transport attached — a checkout's `.git`, an editor's
/// backup — is not the directory that was published, and an artifact check that
/// looked away from part of the tree would be an artifact check with a hole in
/// it that the publisher never agreed to.
///
/// **The record is that hole, and this says what holds it.** The one skip here
/// is forced: the digest field is inside the file that would be hashed, so
/// covering the record needs a canonical form of the record with its own digest
/// elided, and adopting one moves every digest anybody has published. What the
/// skip does not reach is identity, because `package.yml` is inside this walk —
/// its presence and its bytes are both pinned. So the artifact declares what it
/// is in a file the digest covers, and
/// [`crate::package::vendor`] takes the name and the version from there and
/// refuses a header that disagrees
/// ([#297](https://github.com/headwater-ai/headwater/issues/297)).
///
/// Each member's digest is [`headwater_hash::content_digest`] of its bytes, so
/// a text file is hashed in LF form and a clone that checks the package out
/// with CRLF line endings computes the digest the publisher printed (#2224).
///
/// The manifest of a one-file package holds the record, so its digest is over
/// the text above that block, and [`crate::one_file`] says what holds the rest.
pub fn members(dir: &Path) -> Result<Vec<Member>, ReleaseError> {
    let mut out = Vec::new();
    walk(dir, dir, &mut out, headwater_hash::content_digest)?;
    if let Ok(Some(manifest)) = one_file::Manifest::open(dir) {
        for member in out.iter_mut().filter(|member| member.path == MANIFEST) {
            member.digest = headwater_hash::content_digest(manifest.above().as_bytes());
        }
    }
    out.sort();
    Ok(out)
}

/// [`members`] with each digest over the bytes as they stand, the form an
/// engine before #2224 computed. Read only to hold a pin written in that form
/// to today's bytes.
fn legacy_members(dir: &Path) -> Result<Vec<Member>, ReleaseError> {
    let mut out = Vec::new();
    walk(dir, dir, &mut out, headwater_hash::digest)?;
    out.sort();
    Ok(out)
}

fn walk(
    root: &Path,
    dir: &Path,
    out: &mut Vec<Member>,
    digest: fn(&[u8]) -> String,
) -> Result<(), ReleaseError> {
    let mut entries: Vec<PathBuf> = std::fs::read_dir(dir)
        .map_err(|error| ReleaseError::Member(format!("{}: {error}", dir.display())))?
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .collect();
    entries.sort();
    for entry in entries {
        if entry.is_dir() {
            walk(root, &entry, out, digest)?;
            continue;
        }
        let relative = relative(root, &entry);
        if relative == RECORD {
            continue;
        }
        // A named pipe, a socket or a device is refused before it is opened,
        // because a pipe with no writer blocks its reader for ever (#1366).
        if is_special(&entry) {
            return Err(ReleaseError::Member(not_regular(&entry)));
        }
        let bytes = std::fs::read(&entry)
            .map_err(|error| ReleaseError::Member(format!("{}: {error}", entry.display())))?;
        out.push(Member {
            path: relative,
            digest: digest(&bytes),
        });
    }
    Ok(())
}

/// Whether `path` is there and is not a regular file: a named pipe, a socket
/// or a device. `metadata` follows a link, so a link to a regular file is not
/// special, and a dangling link keeps the error its read reports.
fn is_special(path: &Path) -> bool {
    std::fs::metadata(path).is_ok_and(|meta| !meta.is_file())
}

/// Why a path that is there and is not a regular file is refused. The caller
/// says whether the path is the record or a member.
fn not_regular(path: &Path) -> String {
    format!("{} is not a regular file", path.display())
}

fn relative(root: &Path, path: &Path) -> String {
    path.strip_prefix(root)
        .unwrap_or(path)
        .components()
        .map(|part| part.as_os_str().to_string_lossy().into_owned())
        .collect::<Vec<_>>()
        .join("/")
}

/// The record a published package carries, rendered.
pub fn render(release: &Release) -> String {
    let mut out = String::new();
    out.push_str(
        "\
# This file is generated by `headwater taxonomy publish`. Do not edit it.
#
# It is the identity of one release: every file in this artifact, with the
# digest of its bytes, and one digest over that list. A consumer pins the digest
# below in `.headwater/taxonomy.yml` and `headwater taxonomy vendor` refuses an
# artifact that does not match it, naming each file that moved.
#
# The digest covers the files listed below it and not the lines above it. It
# cannot cover them, because it is one of them. So `headwater taxonomy vendor`
# does not read this package's identity out of this header: it takes the name,
# the version and the engine range from `package.yml`, which the digest does
# cover, and it refuses an artifact whose header disagrees with them.
#
# Other verbs do read these lines. `headwater taxonomy diff` and `headwater
# taxonomy migrate` read the package name here and check no digest at all on
# that path. So read `format`, `package`, `version` and `requires_engine` as
# what the publisher wrote down, and not as something a pin has checked.
#
# The digest is an integrity check against the pin and it is not a signature. It
# says that these bytes are the bytes the pin was written for. It says nothing
# about who published them, so the channel that carried the digest to the
# consumer is what the first fetch rests on.

release:
",
    );
    out.push_str(&format!("  format: {FORMAT}\n"));
    out.push_str(&format!("  package: {}\n", release.package));
    out.push_str(&format!("  version: {}\n", release.version));
    if let Some(range) = &release.requires_engine {
        out.push_str(&format!("  requires_engine: \"{range}\"\n"));
    }
    out.push_str(&format!("  digest: {}\n", release.digest));
    out.push_str("  members:\n");
    for member in &release.members {
        out.push_str(&format!(
            "    - path: {}\n      digest: {}\n",
            member.path, member.digest
        ));
    }
    out
}

/// Read a release record.
/// The JSON document `taxonomy publish --json` writes, for the caller who
/// scripts the handoff rather than reading a paragraph.
///
/// It carries what the prose run prints: the package identity from the
/// manifest, the directory the artifact went into, the digest a consumer pins,
/// and every member with its own digest. `requires_engine` is absent where the
/// manifest declares none, rather than an empty string a consumer could not
/// tell from a range somebody wrote.
///
/// **`delivery` is the one member here the record does not hold, and it is here
/// deliberately.** This document said "nothing the record does not hold" until
/// [#664](https://github.com/headwater-ai/headwater/issues/664), and the reason
/// that had to give way is that how the artifact reached `--out` is a fact about
/// the publish rather than about the artifact. Putting it in
/// [`Release`] would write it into `release.yml` and move the digest a consumer
/// pins, so it travels beside the record from
/// [`crate::package::Delivery`] instead. Every other member here is still read
/// out of the record.
///
/// `delivery` is written on **every** publish, `renamed` or `direct`, and never
/// only on the weaker path: a member that appears only when something went
/// wrong cannot be told apart from an engine that does not know the member
/// exists.
///
/// `version` is [`DOCUMENT`] and never [`ENGINE`]: a consumer pins the shape
/// it reads, and the engine that wrote it is a fact about the publisher's
/// machine. Adding `delivery` moved it to `1.1` and not `2.0`, which is what
/// the seven other document shapes in this engine do for an added member — a
/// consumer pinning the major keeps reading.
pub fn document(release: &Release, out: &Path, delivery: &crate::package::Delivery) -> Json {
    let mut identity: Vec<(&'static str, Json)> = vec![
        ("name", Json::string(release.package.clone())),
        ("version", Json::string(release.version.clone())),
    ];
    if let Some(range) = &release.requires_engine {
        identity.push(("requires_engine", Json::string(range.clone())));
    }
    Json::object([
        ("version", Json::string(DOCUMENT)),
        ("package", Json::object(identity)),
        ("out", Json::string(out.display().to_string())),
        ("delivery", Json::string(delivery.wire().to_string())),
        ("digest", Json::string(release.digest.clone())),
        (
            "members",
            Json::Array(
                release
                    .members
                    .iter()
                    .map(|member| {
                        Json::object([
                            ("path", Json::string(member.path.clone())),
                            ("digest", Json::string(member.digest.clone())),
                        ])
                    })
                    .collect(),
            ),
        ),
    ])
}

pub fn read(text: &str) -> Result<Release, ReleaseError> {
    let root = headwater_yaml::load(text)
        .map_err(|errors| ReleaseError::Unreadable(headwater_yaml::error::render(&errors)))?;
    let map = root
        .value
        .as_map()
        .ok_or_else(|| ReleaseError::Malformed("the root is not a mapping".to_string()))?;
    let header = map
        .get("release")
        .and_then(|node| node.value.as_map())
        .ok_or_else(|| ReleaseError::Malformed("no `release` block".to_string()))?;

    let format = format_of(header).map_err(|why| ReleaseError::Malformed(why.to_string()))?;
    if format != FORMAT.to_string() {
        return Err(ReleaseError::Format {
            found: format.to_string(),
        });
    }

    let (digest, members) = stated(header)?;
    Ok(Release {
        package: text_of(header, "package").unwrap_or_default().to_string(),
        version: text_of(header, "version").unwrap_or_default().to_string(),
        requires_engine: text_of(header, "requires_engine").map(str::to_string),
        digest,
        members,
    })
}

/// The format token that a `release` block states, or why it states none.
///
/// A block with no token is not in another format, so no reader compares it
/// with its own and none names an engine that reads it (#2912). [`read`] and
/// [`crate::one_file`] are the two readers, and each has a format of its own.
pub(crate) fn format_of(header: &Mapping) -> Result<&str, &'static str> {
    let Some(node) = header.get("format") else {
        return Err("the `release` block declares no `format`");
    };
    let Some(scalar) = node.value.as_scalar() else {
        return Err("the `release` block declares a `format` that is not one value");
    };
    if headwater_yaml::core_schema::as_null(scalar) || scalar.text.trim().is_empty() {
        return Err("the `release` block declares `format` with no value");
    }
    Ok(&scalar.text)
}

/// The digest and the member list that a `release` block states, where the one
/// is the digest of the other. A `release.yml` and a manifest that holds its
/// record ([`crate::one_file`]) write the two in one shape.
pub(crate) fn stated(header: &Mapping) -> Result<(String, Vec<Member>), ReleaseError> {
    let declared = text_of(header, "digest")
        .ok_or_else(|| ReleaseError::Malformed("the `release` block declares no digest".into()))?
        .to_string();

    let members: Vec<Member> = header
        .get("members")
        .and_then(|node| node.value.as_seq())
        .map(|items| {
            items
                .iter()
                .filter_map(|item| item.value.as_map())
                .filter_map(|entry| {
                    Some(Member {
                        path: text_of(entry, "path")?.to_string(),
                        digest: text_of(entry, "digest")?.to_string(),
                    })
                })
                .collect()
        })
        .unwrap_or_default();

    // The record's own digest is checked here rather than by a caller, because a
    // record that does not cover its own member list is a record that a caller
    // would then compare against an artifact and find agreeing.
    let actual = digest_of(&members);
    if declared != actual {
        return Err(ReleaseError::RecordMoved { declared, actual });
    }
    Ok((declared, members))
}

/// Read the record of a published package on disk: its [`RECORD`], or the
/// block of a manifest that holds it ([`crate::one_file`]).
pub fn at(dir: &Path) -> Result<Release, ReleaseError> {
    let path = dir.join(RECORD);
    if is_special(&path) {
        return Err(ReleaseError::Unreadable(not_regular(&path)));
    }
    let text = match std::fs::read_to_string(&path) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return match one_file::Manifest::open(dir)? {
                Some(manifest) => manifest.record(dir),
                None => Err(ReleaseError::Absent(dir.to_path_buf())),
            }
        }
        Err(error) => {
            return Err(ReleaseError::Unreadable(format!(
                "{}: {error}",
                path.display()
            )))
        }
    };
    read(&text)
}

/// Every way the artifact on disk differs from what its record says it is.
///
/// Three kinds, and the third is the one a per-file comparison alone would miss.
/// A changed file, a file the record names that is not there, and a file that is
/// there which the record names no member for. Without the third, an artifact
/// with a bundle added to it would pass every comparison the record can drive.
pub fn diverged(dir: &Path, release: &Release) -> Result<Vec<Divergence>, ReleaseError> {
    let actual = members(dir)?;
    // Each side indexed on the path, because a search of the other side for
    // each member was quadratic in a record of many members (#1968). The first
    // member of a path is the one found, as the search found it.
    let mut by_path = HashMap::new();
    for member in &actual {
        by_path.entry(member.path.as_str()).or_insert(member);
    }
    let named: HashSet<&str> = release
        .members
        .iter()
        .map(|member| member.path.as_str())
        .collect();
    let mut out = Vec::new();
    for published in &release.members {
        match by_path.get(published.path.as_str()) {
            None => out.push(Divergence::Missing(published.path.clone())),
            Some(found) if found.digest != published.digest => out.push(Divergence::Changed {
                path: published.path.clone(),
                published: published.digest.clone(),
                actual: found.digest.clone(),
            }),
            Some(_) => {}
        }
    }
    for found in &actual {
        if !named.contains(found.path.as_str()) {
            out.push(Divergence::Unnamed(found.path.clone()));
        }
    }
    Ok(out)
}

/// Check a fetched artifact against the digest a consumer pinned.
///
/// The order is what makes each refusal say the right thing. The record is read
/// first, and reading it verifies that the record covers its own member list.
/// The pin is compared next, so an artifact that is the wrong release is refused
/// before anybody hears about a file. Then the bytes on disk are compared with
/// the record, which is the message that names what moved.
pub fn verify(dir: &Path, pinned: &str) -> Result<Release, ReleaseError> {
    let release = at(dir)?;
    if release.digest != pinned {
        return Err(ReleaseError::NotPinned {
            pinned: pinned.to_string(),
            actual: release.digest.clone(),
        });
    }
    let divergences = diverged(dir, &release)?;
    if !divergences.is_empty() {
        return Err(ReleaseError::Diverged(divergences));
    }
    engine_range(&release.package, release.requires_engine.as_deref())?;
    Ok(release)
}

/// What the vendored bytes of a pinned package are, and how they differ from
/// the pin where they do.
///
/// [`pinned`] returns it. `members` is what the walk read, so a caller that
/// has to list the bytes it read (a check's read set) does not hash the
/// directory a second time.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pinned {
    /// Every file under the package directory except the record, sorted by
    /// path, and empty where no directory was found or the walk failed.
    pub members: Vec<Member>,
    /// `None` where the digest over [`Pinned::members`] is the pin.
    pub drift: Option<PinDrift>,
    /// Whether the pin is met only by the digest an engine before #2224
    /// computed over the same bytes, with each text member hashed as it
    /// stands. The read-compatibly rule passes such a pin and reports it at
    /// `Info`. `drift` is then `None`.
    pub legacy: bool,
    /// The digest of the whole manifest file, where the package is one file
    /// and the member digest is over a part of it. A read set takes this one,
    /// because a gate compares digests of files.
    pub manifest: Option<String>,
}

/// A pinned digest that the bytes on disk no longer hash to.
///
/// The one comparison `headwater check` and `headwater taxonomy validate` make
/// on every run, and the one `vendor` makes once at install time. It is over
/// the members on disk and never over the digest a record declares, so a pin
/// edited by hand and a vendored file edited by hand both arrive here.
///
/// It authenticates the pin and never the publisher
/// ([HW-OBL-0115](../../../../docs/obligations/0115-a-pinned-digest-authenticates-the-pin-and-never-the-publisher.md)):
/// it says the bytes are not the ones the pin names, and nothing about who
/// wrote either.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PinDrift {
    /// The digest the consumer pinned, as written.
    pub pinned: String,
    /// The digest over the members on disk, and `None` where none could be
    /// computed.
    pub computed: Option<String>,
    /// Why no digest was computed, where none was. Beside a digest, it is why
    /// the record in a one-file manifest does not hold, and the digest is then
    /// the pin.
    pub why: Option<String>,
    /// Each member that differs from the release record beside it, where a
    /// record is there to compare with. Empty when the record is absent or
    /// agrees, which is the shape of a pin that moved while the bytes did not.
    pub moved: Vec<Divergence>,
}

impl std::fmt::Display for PinDrift {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match &self.computed {
            Some(_) if self.why.is_some() => write!(
                f,
                "the pin is {} and the package holds its release record in {MANIFEST}: {}",
                self.pinned,
                self.why.as_deref().unwrap_or_default()
            )?,
            Some(computed) => write!(
                f,
                "the pin is {} and the vendored bytes hash to {computed}",
                self.pinned
            )?,
            None => write!(
                f,
                "the pin is {} and no digest of the vendored bytes was computed: {}",
                self.pinned,
                self.why.as_deref().unwrap_or("no reason was given")
            )?,
        }
        if !self.moved.is_empty() {
            write!(
                f,
                ". Against the release record beside them, {} member{} moved:",
                self.moved.len(),
                if self.moved.len() == 1 { "" } else { "s" }
            )?;
            for entry in &self.moved {
                write!(f, "\n  {entry}")?;
            }
        }
        Ok(())
    }
}

/// Hold a package directory's bytes to the digest a consumer pinned.
///
/// `dir` is `None` where no package directory was found, and that is drift
/// with no computed digest: a pin that names bytes nobody vendored is not met.
/// The digest is [`digest_of`] over [`members`], which is the number
/// `taxonomy publish` printed for the same bytes. The record, where there is
/// one, only names the members that moved.
pub fn pinned(dir: Option<&Path>, pinned: &str) -> Pinned {
    let absent = |why: String| Pinned {
        members: Vec::new(),
        legacy: false,
        manifest: None,
        drift: Some(PinDrift {
            pinned: pinned.to_string(),
            computed: None,
            why: Some(why),
            moved: Vec::new(),
        }),
    };
    let Some(dir) = dir else {
        return absent("no package directory declares the pinned package".to_string());
    };
    let members = match members(dir) {
        Ok(members) => members,
        Err(error) => return absent(error.to_string()),
    };
    let computed = digest_of(&members);
    let one_file = one_file::Manifest::open(dir).ok().flatten();
    let manifest = one_file
        .as_ref()
        .map(|manifest| headwater_hash::digest(manifest.text().as_bytes()));
    if computed == pinned {
        // The digest of a one-file package is over the text above its record,
        // so the pin holds the record only through this second reading.
        let refused = one_file.and_then(|manifest| match manifest.record(dir) {
            Ok(record) if record.digest == pinned => None,
            Ok(record) => Some(ReleaseError::NotPinned {
                pinned: pinned.to_string(),
                actual: record.digest,
            }),
            Err(error) => Some(error),
        });
        return Pinned {
            members,
            drift: refused.map(|error| PinDrift {
                pinned: pinned.to_string(),
                computed: Some(computed),
                why: Some(error.to_string()),
                moved: Vec::new(),
            }),
            legacy: false,
            manifest,
        };
    }
    // A pin written over the raw bytes: the walk is taken again only on this
    // path, which a pin in the current form never reaches. No engine printed
    // such a digest for a one-file package.
    if manifest.is_none()
        && legacy_members(dir).is_ok_and(|raw| raw != members && digest_of(&raw) == pinned)
    {
        return Pinned {
            members,
            drift: None,
            legacy: true,
            manifest,
        };
    }
    let moved = at(dir)
        .ok()
        .and_then(|record| diverged(dir, &record).ok())
        .unwrap_or_default();
    Pinned {
        members,
        legacy: false,
        manifest,
        drift: Some(PinDrift {
            pinned: pinned.to_string(),
            computed: Some(computed),
            why: None,
            moved,
        }),
    }
}

/// Whether this engine is inside the range a package declares.
///
/// A package that declares no range is taken, and the absence is what
/// [distribution and federation](../../../../docs/spec/distribution-and-federation.md#publishing)
/// means by a publisher that states no floor. A range that this engine cannot
/// read is refused rather than ignored: an unreadable range read as no range is
/// a claim the publisher made and the consumer dropped.
pub fn engine_range(package: &str, range: Option<&str>) -> Result<(), ReleaseError> {
    let Some(range) = range else { return Ok(()) };
    // Read whole first: `satisfies` stops at the first comparator that does not
    // hold, so `>=99 ~banana` would be reported as an unmet engine (#2396).
    readable(range).map_err(|why| ReleaseError::Range {
        range: range.to_string(),
        why,
    })?;
    match satisfies(range, ENGINE) {
        Err(why) => Err(ReleaseError::Range {
            range: range.to_string(),
            why,
        }),
        Ok(true) => Ok(()),
        Ok(false) => Err(ReleaseError::Engine {
            package: package.to_string(),
            range: range.to_string(),
            engine: ENGINE.to_string(),
        }),
    }
}

/// Whether a version satisfies a range.
///
/// A range is a space-separated list of comparators, in the form [distribution and federation](../../../../docs/spec/distribution-and-federation.md) writes:
/// `">=1.4 <2"`. Every comparator must hold, by the precedence of SemVer 2.0.0.
/// A version is read by [`Version::read`], so an absent part is zero: `1.4` in
/// a comparator means `1.4.0` and `<2` excludes every `2.x`.
///
/// **A pre-release asks for one thing more.** It satisfies a range only when
/// some comparator of the range carries a pre-release of the same three
/// numbers (HW-DR-0157). Cargo and npm read a range the same way. Precedence
/// alone would let `<6` admit `6.0.0-acme.1`, which has the content of 6.0.0.
/// The condition is over the whole range and it is read last, so the first
/// comparator that does not hold still ends the reading. A comparator after it
/// is not read, so a caller that takes a range as input calls [`readable`]
/// first, and a range with an unreadable comparator anywhere is refused.
pub fn satisfies(range: &str, version: &str) -> Result<bool, String> {
    let target = Version::read(version)?;
    let mut read = Vec::new();
    for term in range.split_whitespace() {
        let comparator = Comparator::read(term)?;
        if !comparator.holds(&target) {
            return Ok(false);
        }
        read.push(comparator);
    }
    if read.is_empty() {
        return Err(NO_COMPARATOR.to_string());
    }
    Ok(names(&read, &target))
}

/// Why a pre-release is outside a range that reads as if it should take it, or
/// `None` where the version is inside the range or is outside it for another
/// reason.
///
/// [`satisfies`] answers `false` for `5.10.1-acme.1` against `>=5.10 <6`, and a
/// reader who compares the numbers sees a range that holds. So each refusal of
/// a version range prints this sentence beside its own. It answers where the
/// range takes the release that the pre-release leads to, or where every
/// comparator holds, and no comparator names a pre-release of those numbers.
pub fn unnamed_pre_release(range: &str, version: &str) -> Option<String> {
    let target = Version::read(version).ok()?;
    let read = comparators(range).ok()?;
    if names(&read, &target) {
        return None;
    }
    let release = target.release();
    let admits = |version: &Version| read.iter().all(|comparator| comparator.holds(version));
    let below = match (admits(&target), admits(&release)) {
        (true, _) => String::new(),
        (false, true) => format!(", and it sorts below {release}"),
        (false, false) => return None,
    };
    Some(format!(
        "{target} is a pre-release of {release}{below}. A pre-release satisfies only a range that \
         names a pre-release of the same three numbers, so `{}` does not take it. Write \
         `={target}`, or `>={target}` with an upper bound",
        range.trim()
    ))
}

/// Whether an artifact is the one a caller expected, where `--to` named the
/// expectation as a range. The refusal is the sentence that follows the flag.
///
/// A range that passes over a pre-release is the one to change, because the
/// directory is then the one the caller meant. Any other mismatch is a wrong
/// directory, because the verbs that take the flag fetch nothing.
///
/// `1.0.0+a` and `1.0.0+b` are two versions with two digests (HW-DR-0130), and
/// a range reads them as one. So a range that is one version with build
/// metadata takes only the same text, or the flag would pass on another
/// artifact than the one it names.
pub fn expected(range: &str, version: &str) -> Result<(), String> {
    let declares = format!("and the artifact declares {version}.");
    readable(range)
        .map_err(|why| format!("states no version comparison this engine reads: {why}"))?;
    let held = satisfies(range, version)
        .map_err(|why| format!("states no version comparison this engine reads: {why}"))?;
    if !held {
        return Err(match unnamed_pre_release(range, version) {
            Some(note) => format!("{declares} {note}"),
            None => format!(
                "{declares} The flag names the version the caller expected, and this verb fetches \
                 nothing, so a mismatch is a wrong directory rather than a wrong number"
            ),
        });
    }
    let named = range.trim();
    let named = named.strip_prefix('=').unwrap_or(named);
    let names_a_build = Version::read(named).is_ok_and(|read| read.build().is_some());
    if names_a_build && named != version.trim() {
        return Err(format!(
            "{declares} A range does not read build metadata, and a flag that is one version with \
             build metadata names the whole text, so {named} is another artifact"
        ));
    }
    Ok(())
}

/// The caret range of a version: the releases a corpus started on it can take
/// without a change it did not ask for (#1600).
///
/// Below 1.0 a minor release may break, so `0.5.0` gives `>=0.5 <0.6`. From
/// 1.0 only a major release may, so `1.4.2` gives `>=1.4 <2`. A pre-release is
/// the floor of its own range, because `>=0.11 <0.12` does not take
/// `0.11.0-rc.1`: that gives `>=0.11.0-rc.1 <0.12`. A version this engine
/// cannot read is its own version, which [`ENGINE`] always is, so the fallback
/// is the pin of the version as written.
pub fn caret(version: &str) -> String {
    let Ok(read) = Version::read(version) else {
        return version.to_string();
    };
    let (major, minor, _) = read.core();
    let floor = match read.is_pre_release() {
        true => read.without_build().to_string(),
        false => format!("{major}.{minor}"),
    };
    match major {
        0 => format!(">={floor} <0.{}", minor + 1),
        _ => format!(">={floor} <{}", major + 1),
    }
}

/// Whether some version satisfies every comparator of two ranges at once.
///
/// A corpus states the engine it asks for, and a package states the engine it
/// needs. When no version is inside both, no engine can resolve the pair, and
/// a resolve refuses it with both ranges named rather than waiting for the
/// engine that cannot exist. Both ranges are read with the parser
/// [`satisfies`] uses, so a range one refuses the other refuses as well.
///
/// It searches for a witness: a version that both ranges admit, by the same
/// reading [`satisfies`] makes. The least release inside both is `0.0.0`, the
/// release of a bound or the next patch release after one. Where no release is
/// inside both, the least pre-release is `0.0.0-0`, a bound, or the version
/// that follows a pre-release bound at once, which is its text with `.0`
/// added. So a finite list of candidates is enough.
pub fn overlap(a: &str, b: &str) -> Result<bool, String> {
    let (a, b) = (comparators(a)?, comparators(b)?);
    let least = Version {
        pre: vec!["0".to_string()],
        ..Version::default()
    };
    let mut candidates = vec![Version::default(), least];
    for Comparator { bound, .. } in a.iter().chain(&b) {
        candidates.push(bound.clone());
        candidates.push(bound.release());
        candidates.extend(bound.next_patch());
        if bound.is_pre_release() {
            let mut next = bound.clone();
            next.pre.push("0".to_string());
            candidates.push(next);
        }
    }
    let admits = |range: &[Comparator], version: &Version| {
        range.iter().all(|comparator| comparator.holds(version)) && names(range, version)
    };
    Ok(candidates
        .iter()
        .any(|version| admits(&a, version) && admits(&b, version)))
}

const NO_COMPARATOR: &str = "it states no comparison at all";

/// One comparator of a range: an operator and the version it compares with.
struct Comparator {
    operator: &'static str,
    bound: Version,
}

impl Comparator {
    fn read(term: &str) -> Result<Comparator, String> {
        let (operator, rest) = split_operator(term);
        Ok(Comparator {
            operator,
            bound: Version::read(rest)?,
        })
    }

    fn holds(&self, version: &Version) -> bool {
        let order = version.precedence(&self.bound);
        match self.operator {
            ">=" => order.is_ge(),
            ">" => order.is_gt(),
            "<=" => order.is_le(),
            "<" => order.is_lt(),
            _ => order.is_eq(),
        }
    }
}

/// Whether every comparator of a range can be read, wherever it stands.
///
/// [`satisfies`] stops at the first comparator that does not hold, so it is not
/// a test that a range can be read: `>=99 ~banana` is `false` for this engine
/// and its second comparator is never read. Every place that takes a range as
/// input calls this first (#2396). The shared case table holds `satisfies` to
/// stopping early, as the readers outside the engine do, so this is a second
/// function and not a change to that one.
pub fn readable(range: &str) -> Result<(), String> {
    comparators(range).map(|_| ())
}

/// The first comparator of a range that carries a build part, which is the text
/// after a `+`, as the range writes it.
///
/// No comparison reads that text, so a range that states it names no build.
/// The `engine` key of the consumer declaration is refused for it, and so is
/// `requires_engine` at a publish. `resolve` and `vendor` do not refuse a package for it.
///
/// A `+` stands nowhere else in a comparator that [`readable`] accepts. So this
/// reads the text, and it also finds the build of a comparator that no engine
/// reads, such as `>=0.21+acme`.
pub fn names_a_build(range: &str) -> Option<&str> {
    range.split_whitespace().find(|term| term.contains('+'))
}

/// Every comparator of a range, so a range with one that cannot be read is
/// refused wherever it stands.
fn comparators(range: &str) -> Result<Vec<Comparator>, String> {
    let read = range
        .split_whitespace()
        .map(Comparator::read)
        .collect::<Result<Vec<_>, _>>()?;
    match read.is_empty() {
        true => Err(NO_COMPARATOR.to_string()),
        false => Ok(read),
    }
}

/// Whether a range may take a version as far as pre-releases go: always for a
/// release, and for a pre-release only when some comparator carries a
/// pre-release of the same three numbers.
fn names(range: &[Comparator], version: &Version) -> bool {
    !version.is_pre_release()
        || range.iter().any(|comparator| {
            comparator.bound.is_pre_release() && comparator.bound.core == version.core
        })
}

fn split_operator(term: &str) -> (&'static str, &str) {
    for operator in [">=", "<=", ">", "<", "="] {
        if let Some(rest) = term.strip_prefix(operator) {
            return (operator, rest);
        }
    }
    ("=", term)
}

/// A version, read as SemVer 2.0.0.
///
/// Public because a caller that needs the major alone would otherwise write a
/// second reading of a version string, and this crate exists partly so that the
/// engine has one. [`satisfies`] is built on it, so a version this answers for
/// is a version a range can be asked about, and a version it refuses is refused
/// everywhere.
///
/// **It has no `Ord` and no `Eq`, on purpose.** SemVer orders `1.0.0+a` and
/// `1.0.0+b` as one version, and HW-DR-0130 reads them as two, because each
/// names its own digest. A caller asks [`Version::precedence`] for the order
/// and compares the text for the identity.
#[derive(Clone, Debug, Default)]
pub struct Version {
    core: (u64, u64, u64),
    /// The identifiers of the pre-release. Empty for a release.
    pre: Vec<String>,
    build: Option<String>,
}

impl Version {
    /// Read a version in one of two forms.
    ///
    /// The first form is one to three numbers, and an absent part is zero. It
    /// is the form this engine has always read, so it is tried first and its
    /// answer stands. The second is SemVer 2.0.0 in full: exactly three
    /// numbers with no leading zero, then a pre-release, then build metadata.
    /// No string is in both, because the second always carries a `-` or a `+`
    /// after its third number.
    pub fn read(version: &str) -> Result<Version, String> {
        let trimmed = version.trim();
        if trimmed.is_empty() {
            return Err("a version with no digits in it".to_string());
        }
        if let Some(core) = numbers(trimmed) {
            return Ok(Version {
                core,
                ..Version::default()
            });
        }
        if !trimmed.contains(['-', '+']) {
            return Err(format!(
                "`{trimmed}` is not one to three numbers, and it is no SemVer 2.0.0 version"
            ));
        }
        semver(trimmed).map_err(|why| format!("`{trimmed}` is no SemVer 2.0.0 version: {why}"))
    }

    /// The major, the minor and the patch. **Never an order**: two
    /// pre-releases of one release have the same three numbers.
    pub fn core(&self) -> (u64, u64, u64) {
        self.core
    }

    pub fn is_pre_release(&self) -> bool {
        !self.pre.is_empty()
    }

    /// The build metadata, which no comparison reads.
    pub fn build(&self) -> Option<&str> {
        self.build.as_deref()
    }

    /// The release of the same three numbers.
    pub fn release(&self) -> Version {
        Version {
            core: self.core,
            ..Version::default()
        }
    }

    /// This version with no build metadata.
    pub fn without_build(&self) -> Version {
        Version {
            build: None,
            ..self.clone()
        }
    }

    /// The order of two versions, by clause 11 of SemVer 2.0.0.
    ///
    /// A pre-release sorts below its release. Two pre-releases compare one
    /// identifier at a time, and the one that ends first sorts below. Build
    /// metadata takes no part.
    pub fn precedence(&self, other: &Version) -> Ordering {
        self.core.cmp(&other.core).then_with(|| {
            match (self.is_pre_release(), other.is_pre_release()) {
                (false, false) => Ordering::Equal,
                (false, true) => Ordering::Greater,
                (true, false) => Ordering::Less,
                (true, true) => self
                    .pre
                    .iter()
                    .zip(&other.pre)
                    .map(|(a, b)| identifiers(a, b))
                    .find(|order| order.is_ne())
                    .unwrap_or_else(|| self.pre.len().cmp(&other.pre.len())),
            }
        })
    }

    /// The least release above the release of these three numbers, or `None`
    /// where every number is at its limit.
    fn next_patch(&self) -> Option<Version> {
        let (major, minor, patch) = self.core;
        let core = match (major, minor, patch) {
            (u64::MAX, u64::MAX, u64::MAX) => return None,
            (major, u64::MAX, u64::MAX) => (major + 1, 0, 0),
            (major, minor, u64::MAX) => (major, minor + 1, 0),
            (major, minor, patch) => (major, minor, patch + 1),
        };
        Some(Version {
            core,
            ..Version::default()
        })
    }
}

impl std::fmt::Display for Version {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let (major, minor, patch) = self.core;
        write!(f, "{major}.{minor}.{patch}")?;
        if self.is_pre_release() {
            write!(f, "-{}", self.pre.join("."))?;
        }
        match &self.build {
            Some(build) => write!(f, "+{build}"),
            None => Ok(()),
        }
    }
}

/// The order of two pre-release identifiers. Digits alone compare as a number
/// and sort below every other identifier, and the rest compare in ASCII order.
///
/// A numeric identifier has no leading zero and SemVer sets no limit on its
/// size, so the length decides first and the text after it. A `u64` would
/// refuse a date and time stamp of twenty digits or more.
fn identifiers(a: &str, b: &str) -> Ordering {
    match (is_numeric(a), is_numeric(b)) {
        (true, true) => a.len().cmp(&b.len()).then_with(|| a.cmp(b)),
        (true, false) => Ordering::Less,
        (false, true) => Ordering::Greater,
        (false, false) => a.cmp(b),
    }
}

fn is_numeric(identifier: &str) -> bool {
    identifier.bytes().all(|byte| byte.is_ascii_digit())
}

/// One to three numbers, and an absent part is zero.
fn numbers(version: &str) -> Option<(u64, u64, u64)> {
    let mut parts = [0u64; 3];
    for (index, part) in version.split('.').enumerate() {
        *parts.get_mut(index)? = part.parse().ok()?;
    }
    Some((parts[0], parts[1], parts[2]))
}

/// The form SemVer 2.0.0 states, for a version that [`numbers`] does not read.
fn semver(version: &str) -> Result<Version, String> {
    let (rest, build) = match version.split_once('+') {
        Some((rest, build)) => (rest, Some(build)),
        None => (version, None),
    };
    let (core, pre) = match rest.split_once('-') {
        Some((core, pre)) => (core, Some(pre)),
        None => (rest, None),
    };
    let leading_zero = |part: &str| part.len() > 1 && part.starts_with('0');
    let parts: Vec<&str> = core.split('.').collect();
    if parts.len() != 3
        || parts
            .iter()
            .any(|part| part.is_empty() || !is_numeric(part))
    {
        return Err(format!("`{core}` is not three numbers"));
    }
    if parts.iter().any(|part| leading_zero(part)) {
        return Err(format!("a number of `{core}` has a leading zero"));
    }
    let core = numbers(core).ok_or_else(|| format!("`{core}` holds a number past 2^64"))?;
    for (what, tail) in [("pre-release", pre), ("build metadata", build)] {
        for identifier in tail.into_iter().flat_map(|tail| tail.split('.')) {
            if identifier.is_empty() {
                return Err(format!("its {what} has an empty identifier"));
            }
            if !identifier
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
            {
                return Err(format!(
                    "`{identifier}` of its {what} holds a character that is not an ASCII letter, \
                     a digit or a hyphen"
                ));
            }
            if what == "pre-release" && is_numeric(identifier) && leading_zero(identifier) {
                return Err(format!(
                    "the number `{identifier}` of its {what} has a leading zero"
                ));
            }
        }
    }
    Ok(Version {
        core,
        pre: pre
            .into_iter()
            .flat_map(|pre| pre.split('.'))
            .map(str::to_string)
            .collect(),
        build: build.map(str::to_string),
    })
}

/// The release record a directory of package content produces.
///
/// The manifest supplies the identity, so a record this writes cannot disagree
/// with the package it describes about a name or a version.
///
/// **That is a property of the write and never of a record on disk.** The header
/// it produces sits outside the digest below it ([`members`]), so a record can
/// be edited afterwards to say anything at all and still verify against the
/// honest pin. Every reader of a record therefore has to hold the header to the
/// manifest itself rather than inherit the agreement from here, which is what
/// [`crate::package::vendor`] does
/// ([#297](https://github.com/headwater-ai/headwater/issues/297)).
pub fn compute(dir: &Path, manifest: &Mapping) -> Result<Release, ReleaseError> {
    let members = members(dir)?;
    Ok(Release {
        package: text_of(manifest, "package").unwrap_or_default().to_string(),
        version: text_of(manifest, "version").unwrap_or_default().to_string(),
        requires_engine: text_of(manifest, "requires_engine").map(str::to_string),
        digest: digest_of(&members),
        members,
    })
}

pub(crate) fn text_of<'a>(map: &'a Mapping, key: &str) -> Option<&'a str> {
    map.get(key)
        .and_then(|node| node.value.as_scalar())
        .map(|scalar| scalar.text.as_str())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn member(path: &str, bytes: &[u8]) -> Member {
        Member {
            path: path.to_string(),
            digest: headwater_hash::digest(bytes),
        }
    }

    /// A scratch path that is removed when this value is dropped, so a test that
    /// panics leaves no tree in the temporary directory (#2164).
    #[cfg(unix)]
    struct Scratch(std::path::PathBuf);

    #[cfg(unix)]
    impl std::ops::Deref for Scratch {
        type Target = std::path::Path;
        fn deref(&self) -> &std::path::Path {
            &self.0
        }
    }

    #[cfg(unix)]
    impl AsRef<std::path::Path> for Scratch {
        fn as_ref(&self) -> &std::path::Path {
            &self.0
        }
    }

    #[cfg(unix)]
    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    /// A fresh directory for one test, keyed on the test's own name so that
    /// two threads of one process never share it.
    #[cfg(unix)]
    fn scratch(name: &str) -> Scratch {
        let dir =
            Scratch(std::env::temp_dir().join(format!("hw-release-{}-{name}", std::process::id())));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("the scratch directory is made");
        dir
    }

    /// A member that is not a regular file, or that cannot be read, is
    /// refused as a member and never as the record (#1567). The record
    /// itself keeps the record's refusal.
    #[cfg(unix)]
    #[test]
    fn a_member_refusal_names_the_member_and_a_record_refusal_names_the_record() {
        use std::os::unix::fs::PermissionsExt;

        let dir = scratch("special-member");
        std::fs::write(dir.join("package.yml"), "name: x\n").expect("written");
        let socket = dir.join("notes.md");
        drop(std::os::unix::net::UnixListener::bind(&socket).expect("the socket is bound"));
        let refused = members(&dir).expect_err("a socket member is refused");
        assert_eq!(refused, ReleaseError::Member(not_regular(&socket)));
        assert!(!refused.to_string().contains("release record"), "{refused}");

        let record = dir.join(RECORD);
        drop(std::os::unix::net::UnixListener::bind(&record).expect("the socket is bound"));
        let refused = at(&dir).expect_err("a socket record is refused");
        assert_eq!(refused, ReleaseError::Unreadable(not_regular(&record)));
        assert!(
            refused.to_string().contains("the release record"),
            "{refused}"
        );
        std::fs::remove_file(&socket).expect("the socket is there to take out");

        // A member the process may not read, and a directory it may not
        // list. Root reads both, so the case holds only for another user.
        let locked = dir.join("locked.yml");
        std::fs::write(&locked, "x").expect("written");
        std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o000))
            .expect("the mode is set");
        if std::fs::read(&locked).is_err() {
            let refused = members(&dir).expect_err("an unreadable member is refused");
            assert!(matches!(refused, ReleaseError::Member(_)), "{refused:?}");
            assert!(!refused.to_string().contains("release record"), "{refused}");
        }
        std::fs::remove_file(&locked).expect("the member is there to take out");
        let shut = dir.join("shut");
        std::fs::create_dir(&shut).expect("made");
        std::fs::set_permissions(&shut, std::fs::Permissions::from_mode(0o000))
            .expect("the mode is set");
        if std::fs::read_dir(&shut).is_err() {
            let refused = members(&dir).expect_err("an unlistable directory is refused");
            assert!(matches!(refused, ReleaseError::Member(_)), "{refused:?}");
            assert!(!refused.to_string().contains("release record"), "{refused}");
        }
        std::fs::set_permissions(&shut, std::fs::Permissions::from_mode(0o755))
            .expect("the mode is set back");

        // A regular record the process may not read is still the record.
        std::fs::remove_file(&record).expect("the socket record is there to take out");
        std::fs::write(&record, "release: {}\n").expect("written");
        std::fs::set_permissions(&record, std::fs::Permissions::from_mode(0o000))
            .expect("the mode is set");
        if std::fs::read(&record).is_err() {
            let refused = at(&dir).expect_err("an unreadable record is refused");
            assert!(
                matches!(refused, ReleaseError::Unreadable(_)),
                "{refused:?}"
            );
            assert!(
                refused.to_string().contains("the release record"),
                "{refused}"
            );
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The digest is over the member list and never over the order a walk
    /// happened to return.
    #[test]
    fn the_digest_does_not_depend_on_the_order_the_members_arrived_in() {
        let a = member("a.yml", b"one");
        let b = member("b/c.yml", b"two");
        assert_eq!(
            digest_of(&[a.clone(), b.clone()]),
            digest_of(&[b.clone(), a.clone()])
        );
    }

    /// A path and a digest are separated, so no pair of members can be shuffled
    /// between the two columns and hash the same.
    #[test]
    fn a_member_that_moves_moves_the_digest() {
        let one = vec![member("a.yml", b"one")];
        let two = vec![member("a.yml", b"two")];
        assert_ne!(digest_of(&one), digest_of(&two));
        let renamed = vec![member("b.yml", b"one")];
        assert_ne!(digest_of(&one), digest_of(&renamed));
    }

    #[test]
    fn a_record_round_trips() {
        let release = Release {
            package: "acme/taxonomy".to_string(),
            version: "3.2.0".to_string(),
            requires_engine: Some(">=0.1 <2".to_string()),
            digest: digest_of(&[member("taxonomy.yml", b"one")]),
            members: vec![member("taxonomy.yml", b"one")],
        };
        assert_eq!(read(&render(&release)).expect("it reads"), release);
    }

    /// The record carries a digest over its own member list, so an edit to a
    /// member digest is caught before any artifact is compared with it.
    #[test]
    fn an_edited_record_is_refused_before_the_artifact_is_read() {
        let release = Release {
            package: "acme/taxonomy".to_string(),
            version: "3.2.0".to_string(),
            requires_engine: None,
            digest: digest_of(&[member("taxonomy.yml", b"one")]),
            members: vec![member("taxonomy.yml", b"one")],
        };
        let text = render(&release);
        let forged = text.replace(
            &headwater_hash::digest(b"one"),
            &headwater_hash::digest(b"two"),
        );
        assert_ne!(forged, text);
        assert!(matches!(
            read(&forged),
            Err(ReleaseError::RecordMoved { .. })
        ));
    }

    #[test]
    fn a_format_this_engine_does_not_write_is_refused_rather_than_guessed_at() {
        let release = Release {
            package: "acme/taxonomy".to_string(),
            version: "3.2.0".to_string(),
            requires_engine: None,
            digest: digest_of(&[]),
            members: vec![],
        };
        let later = render(&release).replace(&format!("format: {FORMAT}"), "format: 9");
        assert!(matches!(read(&later), Err(ReleaseError::Format { .. })));
    }

    /// A value that is no token is not another format. The message is true of
    /// what the block holds, and it names no engine (#2912).
    #[test]
    fn a_format_that_is_no_token_is_malformed() {
        for (line, says) in [
            ("", "declares no `format`"),
            ("  format:\n", "with no value"),
            ("  format: null\n", "with no value"),
            ("  format: ~\n", "with no value"),
            ("  format: \"\"\n", "with no value"),
            ("  format: \"  \"\n", "with no value"),
            ("  format: [1]\n", "is not one value"),
            ("  format: {is: 1}\n", "is not one value"),
        ] {
            let error = read(&format!("release:\n{line}  digest: x\n")).expect_err(line);
            assert!(matches!(error, ReleaseError::Malformed(_)), "{line}");
            let message = error.to_string();
            assert!(message.contains(says), "{line}: {message}");
            assert!(!message.contains("Take an engine"), "{line}: {message}");
        }
        // A quoted word is a token, because a quoted scalar is never null.
        let word = read("release:\n  format: \"null\"\n");
        assert!(matches!(word, Err(ReleaseError::Format { .. })));
    }

    #[test]
    fn the_ranges_spec_7_writes() {
        assert_eq!(satisfies(">=1.4 <2", "1.4.0"), Ok(true));
        assert_eq!(satisfies(">=1.4 <2", "1.9.9"), Ok(true));
        assert_eq!(satisfies(">=1.4 <2", "1.3.9"), Ok(false));
        assert_eq!(satisfies(">=1.4 <2", "2.0.0"), Ok(false));
        assert_eq!(satisfies(">=0.1 <2", "0.1.0"), Ok(true));
        assert_eq!(satisfies("=1.0.0", "1.0.0"), Ok(true));
        assert_eq!(satisfies("1.0.0", "1.0.1"), Ok(false));
    }

    /// Two ranges overlap when one version satisfies both. The cases are the
    /// edges: a strict floor that meets a strict ceiling, a pin outside the
    /// other range, and two inclusive bounds that meet at one version.
    #[test]
    fn two_ranges_overlap_when_one_version_is_in_both() {
        assert_eq!(overlap(">0.5.0", "<0.5.1"), Ok(false));
        assert_eq!(overlap(">0.5.0", "<=0.5.1"), Ok(true));
        assert_eq!(overlap(">=0.5 <0.6", ">=0.1 <2"), Ok(true));
        assert_eq!(overlap(">=2", ">=0.1 <2"), Ok(false));
        // The least ceiling decides, whichever side states it first.
        assert_eq!(overlap("<0.1", ">=0.1 <2"), Ok(false));
        assert_eq!(overlap(">=0.1 <2", "<0.1"), Ok(false));
        assert_eq!(overlap("=0.5.0", "<0.5"), Ok(false));
        assert_eq!(overlap("0.5.0", ">=0.5 <0.6"), Ok(true));
        assert_eq!(overlap("=0.5.0", "=0.5.1"), Ok(false));
        assert_eq!(overlap("<=1.0", ">=1.0"), Ok(true));
        assert_eq!(overlap("<1.0", ">=1.0"), Ok(false));
        assert_eq!(overlap("<1.0 <=1.0", ">=1.0"), Ok(false));
        assert_eq!(overlap("<=1.0 <1.0", ">=1.0"), Ok(false));
        // Neither bound is the witness here: it is the release below every
        // bound, and the one just above the strict floor.
        assert_eq!(overlap("<1", "<2"), Ok(true));
        assert_eq!(overlap(">0.5.0", "<0.5.2"), Ok(true));
        // The next release after a patch at its limit is the next minor.
        let last = format!(">0.0.{}", u64::MAX);
        assert_eq!(overlap(&last, "<=0.1"), Ok(true));
        assert_eq!(overlap(&last, "<0.1"), Ok(false));
        assert_eq!(overlap(&last, "<0.1.1"), Ok(true));
        assert!(overlap("~1.4", ">=1").is_err());
        assert!(overlap(">=1 <0.5 ~1.4", ">=1").is_err());
        assert!(overlap(">=1", "").is_err());
    }

    /// A pre-release is a witness only where both ranges name one of its three
    /// numbers, and the versions are no longer whole numbers: between a bound
    /// and the next patch there is room for a pre-release.
    #[test]
    fn two_ranges_overlap_on_a_pre_release_only_when_both_name_one() {
        let candidates = ">=1.0.0-rc.1 <1.0.0";
        assert_eq!(overlap(candidates, candidates), Ok(true));
        assert_eq!(overlap(candidates, ">=0.9"), Ok(false));
        assert_eq!(overlap(">=0.9", candidates), Ok(false));
        assert_eq!(overlap(">1.0.0-a", "<1.0.0-a.0"), Ok(false));
        assert_eq!(overlap(">1.0.0-a", "<=1.0.0-a.0"), Ok(true));
        assert_eq!(overlap(">1.0.0-a", "<1.0.0-b"), Ok(true));
        // The bound itself, the release above it, and the least version of all.
        assert_eq!(overlap("=1.0.0-a", "=1.0.0-a"), Ok(true));
        assert_eq!(overlap(">=1.0.0-a", ">=0.5 <1.0.1"), Ok(true));
        assert_eq!(overlap("<0.0.0-a", "<0.0.0-b"), Ok(true));
        assert_eq!(overlap("<0.0.0-a", ">=0.0.0"), Ok(false));
        assert_eq!(overlap("<1.0.0-0", ">=1.0.0-0"), Ok(false));
        assert_eq!(overlap(">=1.0.0-rc.1", ">=0.9 <2"), Ok(true));
        assert_eq!(overlap("=1.0.0+a", "=1.0.0+b"), Ok(true));
    }

    /// The chain clause 11 of SemVer 2.0.0 gives, each pair of it in both
    /// directions.
    #[test]
    fn precedence_is_the_chain_semver_states() {
        let chain = [
            "0.9.9",
            "1.0.0-0",
            "1.0.0-alpha",
            "1.0.0-alpha.1",
            "1.0.0-alpha.beta",
            "1.0.0-beta",
            "1.0.0-beta.2",
            "1.0.0-beta.11",
            "1.0.0-rc.1",
            "1.0.0",
            "1.0.1-acme.1",
            "1.0.1-acme.2",
            "1.0.1-acme.99999999999999999999",
            "1.0.1-acme.100000000000000000000",
            "1.0.1",
        ]
        .map(|text| Version::read(text).expect("it reads"));
        for (i, a) in chain.iter().enumerate() {
            for (j, b) in chain.iter().enumerate() {
                assert_eq!(a.precedence(b), i.cmp(&j), "{a} against {b}");
            }
        }
        let read = |text| Version::read(text).expect("it reads");
        assert!(read("1.0.0+a").precedence(&read("1.0.0+b")).is_eq());
        assert!(read("1.0.0-a+b").precedence(&read("1.0.0-a")).is_eq());
    }

    /// A version prints as it was written, with the absent parts filled in.
    #[test]
    fn a_version_prints_as_it_was_read() {
        for text in ["1.4.0", "5.10.1-acme.1", "5.10.1+01", "1.0.0-a-b.2+c.d-e"] {
            assert_eq!(Version::read(text).expect("it reads").to_string(), text);
        }
        assert_eq!(Version::read("1.4").expect("it reads").to_string(), "1.4.0");
    }

    /// The range `init` writes. Below 1.0 a minor release may break, and from
    /// 1.0 only a major release may, so the two arms bound different parts.
    #[test]
    fn the_caret_range_init_writes() {
        assert_eq!(caret("0.5.0"), ">=0.5 <0.6");
        assert_eq!(caret("0.5.7"), ">=0.5 <0.6");
        assert_eq!(caret("1.4.2"), ">=1.4 <2");
        assert_eq!(caret("2.0.0"), ">=2.0 <3");
        assert_eq!(caret("0.11.0-rc.1"), ">=0.11.0-rc.1 <0.12");
        assert_eq!(caret("1.4.2-rc.1+b"), ">=1.4.2-rc.1 <2");
        assert_eq!(caret("0.11.0+b"), ">=0.11 <0.12");
        for version in ["0.5.0", "1.4.2", "2.0.0", "0.11.0-rc.1", "1.4.2-rc.1+b"] {
            assert_eq!(satisfies(&caret(version), version), Ok(true), "{version}");
        }
    }

    /// The sentence a refusal adds, and the three cases that get none.
    #[test]
    fn a_pre_release_outside_a_range_says_which_range_takes_it() {
        let note = |range| unnamed_pre_release(range, "5.10.1-acme.1");
        for range in [">=5.10 <6", "<5.10.1"] {
            let why = note(range).expect("the order holds and the range names none");
            assert!(why.contains("same three numbers"), "{why}");
            assert!(why.contains("`=5.10.1-acme.1`"), "{why}");
            assert!(!why.contains("sorts below"), "{why}");
        }
        let why = note("=5.10.1").expect("the range takes the release");
        assert!(why.contains("it sorts below 5.10.1"), "{why}");
        for range in [">=4 <5", ">=5.10.1-acme.2 <6", "=5.10.1-acme.1", "~5"] {
            assert_eq!(note(range), None, "{range}");
        }
        assert_eq!(unnamed_pre_release(">=6", "5.10.1"), None);
    }

    /// A range this engine cannot read is a refusal and never a pass. A range
    /// read as no range is a claim the publisher made and the consumer dropped.
    #[test]
    fn a_range_that_cannot_be_read_is_refused() {
        assert!(satisfies(">=1.4.0-beta_1", "1.4.0").is_err());
        assert!(satisfies("~1.4", "1.4.0").is_err());
        assert!(satisfies("", "1.4.0").is_err());
        assert!(matches!(
            engine_range("acme/taxonomy", Some("^1")),
            Err(ReleaseError::Range { .. })
        ));
    }

    /// A range is read whole where it is input, so an unreadable comparator
    /// after one that does not hold is still refused (#2396). `satisfies` itself
    /// still stops early, because the shared case table holds it to that.
    #[test]
    fn a_range_is_read_whole_wherever_it_is_input() {
        assert!(readable(">=99 ~banana").is_err());
        assert!(readable(">=1 <2").is_ok());
        assert!(readable("").is_err());
        assert!(matches!(
            engine_range("acme/taxonomy", Some(">=99 ~banana")),
            Err(ReleaseError::Range { .. })
        ));
        assert_eq!(satisfies(">=99 ~banana", "1.0.0"), Ok(false));
        let refused = expected(">=99 ~banana", "1.0.0").expect_err("the range is unreadable");
        assert!(
            refused.contains("states no version comparison"),
            "{refused}"
        );
    }

    /// The engine range refuses this engine when the package is outside it, and
    /// the message names both numbers.
    #[test]
    fn a_package_that_needs_a_later_engine_is_refused() {
        let refused = engine_range("acme/taxonomy", Some(">=9 <10"))
            .expect_err("this engine is not version nine");
        assert!(matches!(refused, ReleaseError::Engine { .. }));
        assert!(refused.to_string().contains(ENGINE));
        assert!(refused.to_string().contains(">=9 <10"));
        assert_eq!(engine_range("acme/taxonomy", None), Ok(()));
    }

    /// The range in this repository's own manifest holds for this engine.
    /// A floor that the engine shipping it fails would be a package nobody can
    /// resolve, and the number is in two files.
    #[test]
    fn this_engine_satisfies_the_range_the_base_package_declares() {
        assert_eq!(satisfies(">=0.1 <2", ENGINE), Ok(true));
    }

    /// `BUILD_COMMIT` never carries whitespace or an empty string. `build.rs`
    /// checks both before it emits the variable this constant reads, and this
    /// is the test that would fail if a future edit to `build.rs` stopped
    /// checking.
    ///
    /// It does not assert that `BUILD_COMMIT` is [`Some`]: this crate's own
    /// tests run inside a git checkout today, but a crate built from the
    /// tarball `cargo publish` uploads carries no `.git`, and [`None`] is the
    /// correct reading there.
    #[test]
    fn build_commit_is_one_clean_token_when_it_is_present() {
        if let Some(describe) = BUILD_COMMIT {
            assert!(!describe.is_empty());
            assert_eq!(describe, describe.trim());
            assert!(!describe.chars().any(char::is_whitespace));
        }
    }

    /// The grammar of a build label, at each of its edges. The build and the
    /// `engine_label` key read this one function.
    #[test]
    fn a_build_label_is_letters_digits_hyphens_and_dots_and_at_most_64_of_them() {
        for label in [
            "a",
            "Z",
            "0",
            "-",
            ".",
            "acme-r3",
            "2026.12.26",
            &"a".repeat(64),
        ] {
            assert!(is_build_label(label), "{label:?}");
        }
        for text in [
            "",
            " ",
            "acme r3",
            "acme_r3",
            "acme+r3",
            "acme/r3",
            "acme:r3",
            "r3\n",
            "r\u{e9}",
            &"a".repeat(65),
        ] {
            assert!(!is_build_label(text), "{text:?}");
        }
    }
}
