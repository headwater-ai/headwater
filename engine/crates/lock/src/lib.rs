// SPDX-License-Identifier: Apache-2.0
//! The content-hashed lock: one resolution, written down, with a digest over it.
//!
//! [The engine architecture](../../../../docs/spec/engine-architecture.md#pipeline): "Resolve
//! merges the base taxonomy and overlays, validates against the meta-schema, and
//! writes a content-hashed lock. Everything downstream reads the lock, never the
//! sources. Thus a check result depends on a hash that a reviewer can see in a
//! diff." [Distribution and federation](../../../../docs/spec/distribution-and-federation.md#consuming)
//! adds the posture: "The lock is committed. Thus the corpus is checked against a
//! resolved, reviewable, reproducible taxonomy, and CI needs no network to check
//! anything."
//!
//! # What makes two resolutions the same result
//!
//! [Open obligations](../../../../docs/spec/open-obligations.md) filed this
//! question against the lock, and it is the one decision this crate makes rather
//! than implements. [The taxonomy model](../../../../docs/spec/taxonomy-model.md) requires that any legal order of an overlay set gives
//! "the same resolved taxonomy", and it writes the result to a lock with a
//! content hash over it. A mapping records the order its entries arrived in, so
//! two orders that agree on every declaration can disagree on the text, and a
//! hash over the text would then report a difference that no check can see.
//!
//! **The identity is the canonical text, and the canonical writer is what makes
//! that identity the same one as the tree's.** Three reasons, and the third is
//! the one that decides it.
//!
//! - The lock is read by a person in a diff. An identity that a reader cannot
//!   compute from the artifact in front of them is an identity that fails at the
//!   moment it matters, which is a review.
//! - `headwater_resolve::render` already normalizes both differences that a tree
//!   identity would have to normalize away. Key order is canonical, by the rule
//!   the resolver states: a key the base declares keeps its position, and a key
//!   an overlay contributes follows, sorted. Scalar style is canonical, because
//!   a scalar is written plain where every character allows it and double-quoted
//!   otherwise, whatever style it was authored in.
//! - A tree identity needs a canonical serialization of the tree to hash
//!   anyway. There is no third thing to hash. So a tree identity is this
//!   identity with the artifact hidden from the reader.
//!
//! The claim that makes the two coincide is testable, and `fixtures/` tests it:
//! over every case the resolver holds, every permutation of the overlay set
//! produces one digest. That is [the taxonomy model](../../../../docs/spec/taxonomy-model.md)'s confluence requirement stated in the
//! coordinate the lock actually uses.
//!
//! # The lock is where "no partial load" is enforced
//!
//! [The taxonomy model](../../../../docs/spec/taxonomy-model.md) rules that the engine never applies a taxonomy that does not validate.
//! [`write`](fn@write) runs every rule of `taxonomy validate` and returns the findings
//! rather than a lock when any of them fires. So a lock is by construction a
//! validated taxonomy, and everything downstream reads a lock. The rule is
//! carried by the artifact rather than by a call that a caller may forget.
//!
//! # The adoption payload rides here, and it is the one authored part
//!
//! [Distribution and federation](../../../../docs/spec/distribution-and-federation.md#between-majors-the-corpus-is-legitimately-between-valid-states)
//! puts the migration state in the lock: from-version, to-version, an owner, an
//! expiry and the open task list. [Q12](../../../../docs/spec/decisions.md#q12--migration-path-for-an-existing-corpus)
//! makes first contact the same state with the from-version absent, and it says
//! where the payload lives in as many words: "the payload is large on a large
//! corpus, and it sits in the lock, which is committed and reviewed".
//!
//! So [`Lock::adoption`] carries it and [`FORMAT`] moved to 2. The bump is not
//! decoration. A payload moves a finding out of the report, so an engine that
//! reads the block and an engine that skips it disagree about one corpus. An
//! engine that cannot honor a payload has to refuse the lock rather than report
//! a louder verdict than the adopter agreed to.
//!
//! # A lock also binds to the rule set that validated it
//!
//! [`write`](fn@write) runs every rule of `taxonomy validate` and [`read`] runs none of
//! them: it checks the format and the digest, and it has always trusted that
//! whatever wrote the lock ran the rules current at the time. Between one write
//! and a later read the rules themselves can move — a taxonomy that validated
//! under an older rule set may not validate under this engine's — and a lock
//! current against its sources says nothing about which rule set validated it.
//! [`Lock::rules`] closes that gap: it is [`headwater_resolve::rules::RULE_SET`]
//! at write time, and [`read`] refuses a lock whose `rules` does not match the
//! `RULE_SET` this build carries. [`FORMAT`] moved to 3 to carry the field, so a
//! lock from before this field existed is refused as an old format rather than
//! as a stale rule set, and only a lock that carries the field but disagrees
//! with the current rule set takes the new refusal.
//!
//! **The block is authored and every other line of this file is generated.**
//! The rest of the lock is a function of the sources. An owner is not, an expiry
//! is not, and a task that closes is a person deleting lines. `taxonomy resolve`
//! therefore reads the committed lock and carries the block through unchanged.
//! It is written in the same canonical form as the taxonomy body, so a hand edit
//! in another style normalizes on the next resolve exactly as a hand edit to the
//! body does. The digest does not cover it, because the digest is the identity
//! of a resolution and a payload is not part of one.
//!
//! # What this still does not carry
//!
//! [The taxonomy model](../../../../docs/spec/taxonomy-model.md) says the lock "records the taxonomy version and the measured
//! compatibility result that each corpus was validated against". That is not
//! here. Compatibility is measured by `taxonomy diff`, which is
//! [#78](https://github.com/headwater-ai/headwater/issues/78), and a field
//! written now would be a claim that no run produces and no test can fail.
//! `adoption.from` is absent for the same reason. `headwater infer` writes a
//! payload against no prior version, and `taxonomy migrate` is the verb that
//! would fill that field in.

use headwater_resolve::{FoundingRecord, Resolution, ResolveError, ResolveErrorKind, Source};
use headwater_yaml::{Mapping, Span, Value};
use std::path::{Path, PathBuf};

/// Where a repository keeps its lock, beside the consumer declaration that says
/// what to resolve.
pub const LOCK: &str = ".headwater/taxonomy.lock";

/// The format of the lock file. A reader that meets a later one says so rather
/// than guessing.
///
/// 1 carried a resolution alone. 2 admitted [`Lock::adoption`], and the bump
/// was the refusal an older engine owes an adopter: a payload it cannot read is
/// a set of findings it would report that the adopter already accounted for. 3
/// admits [`Lock::rules`], the marker that binds a lock to the resolver rule
/// set that validated it. A lock at format 3 with no `rules` field, or one at
/// an earlier format, is refused here as an old shape; a lock at format 3
/// whose `rules` disagrees with [`headwater_resolve::rules::RULE_SET`] is
/// refused by [`LockError::RuleSet`] instead, because it has the field and the
/// field is stale.
///
/// # Why [`Lock::founded`] did not move it to 4
///
/// The bar this token answers to is whether the two engines disagree about a
/// verdict. A `format` bump is expensive in a way this file understates: [`read`]
/// compares the token for inequality and orders nothing, so a bump makes every
/// committed lock unreadable until its owner runs `taxonomy resolve` again.
///
/// Three properties make the founding record fit under 3, and each one is
/// mechanical rather than a judgment.
///
/// - **An older engine reads a newer lock.** [`read`] takes the keys it names
///   and ignores every other one, so a `founded` block it does not know about
///   is a block it does not see. The digest is over the canonical taxonomy text
///   and has never covered the header or any sibling block, so the block moves
///   no digest either.
/// - **A newer engine reads an older lock.** The block is absent and reads back
///   as the empty list, which is the reading `taxonomy diff` already had for
///   every lock ever written.
/// - **The file of a corpus that founds nothing does not move.** [`render`]
///   writes the block only where the list is non-empty, so this repository's own
///   lock is byte-identical, and so is every adopter's whose overlays reach into
///   declarations the base already carries.
///
/// What an older engine still does is report a founding that a newer one calls
/// preserved, which is the direction that over-reports rather than the one that
/// goes quiet. A `taxonomy resolve --check` run under an older engine over a
/// lock that carries the block reports the lock as stale, because that
/// comparison is over whole files. That is a red build with `taxonomy resolve`
/// as its remedy, and not a lock nobody can read.
///
/// # Why the digest does not cover the block either, measured
///
/// [#648](https://github.com/headwater-ai/headwater/issues/648) asked for the
/// opposite of the paragraph above: bring `founded:` inside the digest [`read`]
/// verifies, so that a lock whose block was deleted by hand is refused rather
/// than reported current. **That remedy deletes the report it was asked to
/// correct, and this was measured rather than argued.**
///
/// [`read`] refuses a digest that does not verify before any conformance rule
/// is evaluated. So `headwater conformance` over such a lock exits 1 with the
/// hand-edit sentence and prints **no `lock.current` line at all**: a quiet
/// wrong answer becomes a loud one with no report. It also accuses the adopter
/// of a hand edit for a file the paragraph above describes an older engine
/// writing on its own, since a resolve under an engine that does not know the
/// block writes a lock without one.
///
/// The reading that answers the question instead is
/// `headwater_conformance::lock_current`, which compares the committed bytes
/// against a freshly written lock — the comparison `taxonomy resolve --check`
/// decides with — and so covers this block, the header and the `sources` list
/// without moving a digest and without a second answer to one question.
///
/// `a_founding_record_round_trips_and_a_lock_without_one_reads_back_empty`
/// below is what holds this direction: a digest that covered the block fails
/// it, at the `laden.digest == bare.digest` assertion that names the reason.
pub const FORMAT: u32 = 3;

/// One lock, read or about to be written.
#[derive(Clone, Debug)]
pub struct Lock {
    /// The package the consumer took, and the version it pinned.
    pub package: String,
    pub version: String,
    /// Every source of the resolution, in application order, with the digest of
    /// the bytes each one had.
    pub sources: Vec<SourceDigest>,
    /// The digest of the canonical taxonomy text. This is the number that
    /// [checks and cache](../../../../docs/subsystems/checks-and-cache.md#what-a-run-states-beside-its-findings)
    /// means by "the taxonomy lock hash".
    pub digest: String,
    /// The resolver's [`headwater_resolve::rules::RULE_SET`] this lock was
    /// validated under. [`read`] refuses a lock whose `rules` does not equal
    /// the `RULE_SET` this build carries, because the rules a lock was written
    /// against are the only guarantee a reader of it has, and a rule can move
    /// between the write and the read.
    pub rules: u32,
    /// Every operation of this resolution that makes the key it addresses.
    ///
    /// The record `taxonomy diff` compares its candidate against. It is written
    /// only where the resolution has one, so a lock of a corpus that founds
    /// nothing is the file it always was, and an older lock that predates the
    /// record reads back as an empty list.
    ///
    /// **An empty list is the conservative reading and not a claim.** Absent and
    /// empty are one value here, so a lock written before this field existed
    /// says "no founding was carried forward" and every founding the candidate
    /// records is reported. That is what `taxonomy diff` did for every lock, so
    /// the first diff after an upgrade reads as it used to and the resolve that
    /// follows it writes the record.
    pub founded: Vec<FoundingRecord>,
    /// The corpus roots a shelf path that opens with `{root}` was filled with
    /// (HW-DR-0146), or a projection output that names a root (HW-DR-0207), and
    /// empty where none of them held one.
    ///
    /// It is written only where it is not empty, and kept outside the digest,
    /// for the three reasons [`Lock::founded`] is, so a lock of a corpus with
    /// no filled root is the file it always was and `FORMAT` stays 3.
    /// `taxonomy.lock.stale` reads it: a lock whose roots are not the roots
    /// the consumer declares now types documents under the old root.
    pub corpus_roots: Vec<String>,
    /// The identifier of each of [`Lock::corpus_roots`], in that order, and
    /// empty where the declaration gave its roots none (HW-DR-0207).
    ///
    /// The file holds one block for the two: a list of paths where there is no
    /// identifier, which is the block it always was, and a mapping from each
    /// identifier to its path where there is.
    pub corpus_root_ids: Vec<String>,
    /// The corpus namespace that `corpus.namespace` of the consumer declaration
    /// stated, and `None` where it stated none (#2579).
    ///
    /// It is written only where the declaration states one, and kept outside
    /// the digest, on the terms of [`Lock::corpus_roots`]. So the lock of a
    /// corpus whose overlay states its namespace is the file it always was.
    /// The declaration is no source of the lock, so without this record an edit
    /// of the value would reach no check until somebody resolved.
    /// `taxonomy.lock.stale` compares the two in both directions.
    pub corpus_namespace: Option<String>,
    /// The agent tool that the resolve kept projections for, `unselected`
    /// where the consumer declaration names none, and `None` where no
    /// projection names a tool (#2791).
    ///
    /// It is written only where a projection names one, and kept outside the
    /// digest, on the terms of [`Lock::corpus_roots`]. So every other lock is
    /// the file it always was, whatever the declaration selects.
    /// `taxonomy.lock.stale` compares it with the declaration.
    pub harness: Option<String>,
    /// The resolved taxonomy itself.
    pub taxonomy: Mapping,
    /// The adoption payload, as it was written, or `None` where the file
    /// declares no `adoption` block.
    ///
    /// This crate reads the block as a mapping and validates nothing in it.
    /// A pair names a rule, and the set of rules is the check layer's to state,
    /// so `headwater_check::adoption` is where a payload is read into tasks and
    /// where a refusal is reported. A second opinion about a rule name here
    /// would be a second place to change when a rule is added.
    pub adoption: Option<Mapping>,
}

/// One source and the digest of its bytes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SourceDigest {
    pub path: String,
    pub digest: String,
}

/// What a lock refuses to be read as.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LockError {
    /// The file is not there. Every downstream verb needs one, and the message
    /// names the verb that writes it.
    Absent(PathBuf),
    /// The root carries no `.headwater/` directory at all, so nobody has
    /// started a corpus here. The message names `headwater init` before
    /// `headwater taxonomy resolve`, because a resolve on such a tree has no
    /// consumer declaration and no overlay to read (#1984). The path is the
    /// directory that is not there.
    Uninitialized(PathBuf),
    Unreadable(String),
    Malformed(String),
    /// The declared `format` token is not the one this engine writes. `read`
    /// compares the raw token to [`FORMAT`] for inequality and never orders the
    /// two, so this variant carries a mismatch and no direction: a lock at an
    /// earlier format, a lock at a later one, and a token that is not a number
    /// at all all arrive here. No engine need have written any of them: this
    /// check runs before [`LockError::Tampered`]'s, and that digest covers the
    /// taxonomy text and not the `lock:` header, so a hand-edited `format`
    /// field lands here and nowhere else. The message therefore says which
    /// token was found and which one this engine wants, and names no author.
    Format {
        found: String,
    },
    /// The digest does not match the taxonomy beside it, so somebody edited one
    /// of the two by hand.
    Tampered {
        declared: String,
        actual: String,
    },
    /// The lock carries a `rules` field, and it names a rule set other than
    /// the one this engine runs. `found` is `None` only in a state `read`
    /// cannot actually reach at format 3, because the `Format` check above
    /// already refuses a lock with no `rules` field as an old shape; the
    /// variant still carries the option so the message reads the same in
    /// either case rather than mishandling one of them silently.
    RuleSet {
        found: Option<String>,
        current: u32,
    },
    /// A path the `resolved` block declares leaves the repository: a shelf
    /// path or a projection output that is absolute or climbs above the root.
    /// The digest matched, so the lock was edited by hand and re-digested, or
    /// written by an engine that did not run this rule. `taxonomy resolve`
    /// refuses the same path, so no lock this engine writes reaches here
    /// (#1967). [`at`] also refuses a path whose literal part passes through
    /// a symbolic link out of the repository, which a link made after the
    /// lock was written reaches (HW-DR-0141).
    Escapes {
        /// The key that declares the path, as `shelves.probes.path`.
        key: String,
        /// What the rule said of the value.
        why: String,
    },
}

impl std::fmt::Display for LockError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LockError::Absent(path) => {
                // The steps left are read off the tree beside the lock, where
                // a declaration is there. Where the resolve is all that is
                // left, or the declaration does not read, the sentence names
                // the resolve alone (#2391).
                let steps = path
                    .parent()
                    .and_then(Path::parent)
                    .filter(|root| root.join(headwater_resolve::package::CONSUMER).is_file())
                    .and_then(headwater_resolve::first_run::left)
                    .filter(|steps| steps.len() > 1);
                match steps {
                    Some(steps) => write!(
                        f,
                        "{} is not there. Everything downstream reads the lock and never the \
                         sources. {} write one:\n{}",
                        headwater_resolve::spelling::slash(path),
                        headwater_resolve::first_run::count(&steps),
                        headwater_resolve::first_run::numbered(&steps).trim_end()
                    ),
                    None => write!(
                        f,
                        "{} is not there. Everything downstream reads the lock and never the \
                         sources, so run `headwater taxonomy resolve` to write one",
                        headwater_resolve::spelling::slash(path)
                    ),
                }
            }
            LockError::Uninitialized(path) => {
                // Every step from nothing to a lock, in the one order, with the
                // package named (#2391).
                let steps = path
                    .parent()
                    .and_then(headwater_resolve::first_run::left)
                    .unwrap_or_default();
                write!(
                    f,
                    "{} is not there, so nobody has started a corpus in this tree. {} start \
                     one:\n{}\nTo see broken links first, with no setup, run `headwater survey`",
                    headwater_resolve::spelling::slash(path),
                    headwater_resolve::first_run::count(&steps),
                    headwater_resolve::first_run::numbered(&steps).trim_end()
                )
            }
            LockError::Unreadable(why) => write!(f, "the lock cannot be read: {why}"),
            LockError::Malformed(what) => write!(f, "the lock is malformed: {what}"),
            LockError::Format { found } => write!(
                f,
                "the lock declares format `{found}` and this engine reads and writes {FORMAT}. \
                 Run `headwater taxonomy resolve` to write one this engine reads"
            ),
            LockError::Tampered { declared, actual } => write!(
                f,
                "the lock declares the digest {declared} and its taxonomy hashes to {actual}. \
                 One of the two was edited by hand. Run `headwater taxonomy resolve`"
            ),
            LockError::RuleSet { found, current } => write!(
                f,
                "the lock declares rule set {} and this engine validates against {current}. The \
                 rules that ran when this lock was written are not the rules this engine would \
                 run now, so nothing here says the lock still holds. Run `headwater taxonomy \
                 resolve`",
                found.as_deref().unwrap_or("none")
            ),
            LockError::Escapes { key, why } => write!(
                f,
                "the lock declares a path that leaves the repository: `{key}` {why}. Nothing \
                 that reads this lock writes or walks a path outside the repository, so fix the \
                 declaration and run `headwater taxonomy resolve`"
            ),
        }
    }
}

/// The digest of a canonical taxonomy text.
///
/// The argument is the text that [`Resolution::render`] produces, and never a
/// lock file, an indented copy, or a source. One function, so that the number in
/// a lock and the number a verifier computes cannot come from two readings.
pub fn digest(canonical: &str) -> String {
    headwater_hash::digest(canonical.as_bytes())
}

/// Validate a resolution and render the lock file it produces.
///
/// The findings come back instead of a lock when a rule of `taxonomy validate`
/// fires, because a lock that carried an invalid taxonomy would be a taxonomy
/// that everything downstream applies and nothing validated.
///
/// `adoption` is the payload to carry through. A caller that is rewriting a
/// lock passes the block the committed one held, because a resolve that dropped
/// it would delete an adopter's accounting as a side effect of a taxonomy edit.
pub fn write(
    package: &str,
    version: &str,
    sources: &[Source],
    resolution: &Resolution,
    adoption: Option<&Mapping>,
) -> Result<String, Vec<ResolveError>> {
    let findings = resolution.validate();
    if !findings.is_empty() {
        return Err(findings);
    }
    let canonical = resolution.render();
    // The sources in the order the resolver applied them, which is not always
    // the order the caller holds them in: bundles apply in name order, except
    // that a bundle waits until every bundle its `requires` names has applied,
    // and the adopter overlay applies last. Listing them in application order,
    // with the consumer path's name sort (#1432), is what makes every order of
    // one selection write one lock.
    let mut ordered: Vec<&Source> = sources.iter().collect();
    ordered.sort_by_key(|source| {
        resolution
            .sources
            .iter()
            .position(|name| *name == source.name)
            .unwrap_or(usize::MAX)
    });
    let lock = Lock {
        package: package.to_string(),
        version: version.to_string(),
        sources: ordered
            .iter()
            .map(|source| SourceDigest {
                path: source.name.clone(),
                // In LF form, so a clone that checks out CRLF writes the
                // same lock (#2224).
                digest: headwater_hash::content_digest(source.text.as_bytes()),
            })
            .collect(),
        digest: digest(&canonical),
        rules: headwater_resolve::rules::RULE_SET,
        founded: resolution.founding_records(),
        corpus_roots: resolution.filled_roots.clone(),
        corpus_root_ids: resolution.filled_root_ids.clone(),
        corpus_namespace: resolution.declared_namespace.clone(),
        harness: resolution.harness.clone(),
        taxonomy: resolution.taxonomy.clone(),
        adoption: adoption.cloned(),
    };
    Ok(render(&lock, &canonical))
}

/// Rewrite a committed lock's `adoption` block, and nothing else about it.
///
/// [`write`](fn@write) is for a caller that just resolved a taxonomy and wants a lock a
/// digest can vouch for. This is for a caller — `taxonomy migrate` — that
/// changes nothing about the resolution and only has a new `adoption` block to
/// carry. It does not re-validate and it does not re-resolve, because the
/// package a name under `.headwater/packages/` resolves to can already disagree with
/// `lock.version` by the time a migration runs — that disagreement is the
/// ordinary state a migration exists to be run inside of, and re-resolving here
/// would fetch whichever one currently sits there instead of standing on the
/// resolution this lock already committed to.
pub fn rewrite_adoption(lock: &Lock, adoption: Option<&Mapping>) -> String {
    let mut next = lock.clone();
    next.adoption = adoption.cloned();
    render(&next, &lock.canonical())
}

/// Read a lock, and verify its digest against the taxonomy it carries.
pub fn read(text: &str) -> Result<Lock, LockError> {
    let root = headwater_yaml::load(text)
        .map_err(|errors| LockError::Unreadable(headwater_yaml::error::render(&errors)))?;
    let map = root
        .value
        .as_map()
        .ok_or_else(|| LockError::Malformed("the root is not a mapping".to_string()))?;

    let header = map
        .get("lock")
        .and_then(|node| node.value.as_map())
        .ok_or_else(|| LockError::Malformed("no `lock` block".to_string()))?;

    let format = text_of(header, "format").unwrap_or_default();
    if format != FORMAT.to_string() {
        return Err(LockError::Format {
            found: format.to_string(),
        });
    }

    // A lock at `FORMAT` 3 or later always carries `rules`, because the check
    // above already refuses a lock with no `rules` field as an old format. So
    // `text_of` returning `None` here is unreachable rather than a state this
    // has to guess at, and the parse failure alongside it is the one real case:
    // a `rules` field this engine cannot read as a number.
    let rules = text_of(header, "rules")
        .and_then(|found| found.parse::<u32>().ok())
        .ok_or_else(|| LockError::RuleSet {
            found: text_of(header, "rules").map(str::to_string),
            current: headwater_resolve::rules::RULE_SET,
        })?;
    if rules != headwater_resolve::rules::RULE_SET {
        return Err(LockError::RuleSet {
            found: Some(rules.to_string()),
            current: headwater_resolve::rules::RULE_SET,
        });
    }

    let taxonomy = map
        .get("resolved")
        .and_then(|node| node.value.as_map())
        .ok_or_else(|| LockError::Malformed("no `resolved` block".to_string()))?
        .clone();

    let declared = text_of(header, "digest")
        .ok_or_else(|| LockError::Malformed("the `lock` block declares no digest".to_string()))?;
    let actual = digest(&headwater_resolve::render::render(&taxonomy));
    if declared != actual {
        return Err(LockError::Tampered {
            declared: declared.to_string(),
            actual,
        });
    }
    // The digest says the body is what somebody hashed, not that a rule ran
    // over it. Every verb that writes or walks a declared path reads it from
    // here, so the containment half of `projection targets` runs again before
    // any of them sees the body (#1967).
    if let Some(escape) = headwater_resolve::rules::contained(&taxonomy)
        .into_iter()
        .next()
    {
        let why = match &escape.kind {
            headwater_resolve::error::ResolveErrorKind::Invalid { message, .. } => message.clone(),
            _ => escape.to_string(),
        };
        return Err(LockError::Escapes {
            key: escape.at,
            why,
        });
    }

    let sources = header
        .get("sources")
        .and_then(|node| node.value.as_seq())
        .map(|items| {
            items
                .iter()
                .filter_map(|item| item.value.as_map())
                .filter_map(|entry| {
                    Some(SourceDigest {
                        path: text_of(entry, "path")?.to_string(),
                        digest: text_of(entry, "digest")?.to_string(),
                    })
                })
                .collect()
        })
        .unwrap_or_default();

    // Absent and empty are one value here, and that is the reading `Lock::founded`
    // argues for: a lock written before this record existed carries no founding
    // forward, and `taxonomy diff` then reports every founding the candidate
    // records, which is what it did for every lock before this field.
    let founded = map
        .get("founded")
        .and_then(|node| node.value.as_seq())
        .map(|items| {
            items
                .iter()
                .filter_map(|item| item.value.as_map())
                .filter_map(|entry| {
                    Some(FoundingRecord {
                        source: text_of(entry, "source")?.to_string(),
                        at: text_of(entry, "at")?.to_string(),
                        founds: text_of(entry, "founds")?.to_string(),
                    })
                })
                .collect()
        })
        .unwrap_or_default();

    // Absent and empty are one value, as for `founded`: a lock that filled no
    // `{root}` records no roots, and nothing about the corpus root moves it.
    let (corpus_root_ids, corpus_roots) = match map.get("corpus_roots").map(|node| &node.value) {
        Some(Value::Seq(items)) => {
            let paths = items.iter().filter_map(|item| item.value.as_scalar());
            (Vec::new(), paths.map(|path| path.text.clone()).collect())
        }
        Some(Value::Map(named)) => named
            .iter()
            .filter_map(|entry| {
                let path = entry.value.value.as_scalar()?;
                Some((entry.key.value.clone(), path.text.clone()))
            })
            .unzip(),
        _ => (Vec::new(), Vec::new()),
    };

    let corpus_namespace = text_of(map, "corpus_namespace").map(str::to_string);
    let harness = text_of(map, "harness").map(str::to_string);

    // A block that is present and is not a mapping is malformed rather than
    // absent. The two read the same downstream and mean opposite things: one
    // adopter declared no debt, the other wrote a payload this cannot see.
    let adoption = match map.get("adoption") {
        None => None,
        Some(node) => match node.value.as_map() {
            Some(inner) => Some(inner.clone()),
            None => {
                return Err(LockError::Malformed(format!(
                    "the `adoption` block is {} rather than a mapping",
                    node.value.kind_name()
                )))
            }
        },
    };

    Ok(Lock {
        package: text_of(header, "package").unwrap_or_default().to_string(),
        version: text_of(header, "version").unwrap_or_default().to_string(),
        sources,
        digest: declared.to_string(),
        rules,
        founded,
        corpus_roots,
        corpus_root_ids,
        corpus_namespace,
        harness,
        taxonomy,
        adoption,
    })
}

/// What the committed lock holds of its one authored block, and how well that
/// is known.
///
/// A rewrite of the lock is a rewrite of a resolution, and the payload is not
/// part of one. Every caller that writes a lock over an existing one reads
/// this, so the rule lives in one place instead of in each caller.
///
/// # Why this is not an `Option`
///
/// It was one, and [#213](https://github.com/headwater-ai/headwater/issues/213)
/// is what that cost. The reading was that a lock which will not read carries
/// nothing, over three ways that happens: no lock at all, a lock this engine is
/// too old to read, and a lock somebody broke. The argument was that in all
/// three "the caller is about to write a correct one".
///
/// The reasoning error is that those three are not the ways a lock does not
/// read. A digest mismatch is a fourth, it is the common one, and in that one
/// the caller is about to write a lock that has lost authored data. It is also
/// the state that `headwater check` tells a person to run `taxonomy resolve`
/// out of, so the printed remedy was the instruction that discarded the block.
///
/// So the states stay apart here, at the parse, and the caller decides.
///
/// - [`Authored::NoLock`] — no file. A first resolve, and nothing is at risk.
/// - [`Authored::Nothing`] — the lock read and declares no block. Observed.
/// - [`Authored::Payload`] — the lock read and carries one.
/// - [`Authored::Salvaged`] — the lock did not read and the block was legible
///   behind the refusal. **The digest covers the resolution and has never
///   covered this block**, so a mismatch is no evidence about it, and a rewrite
///   carries it through.
/// - [`Authored::NothingBehind`] — the lock did not read, and it parsed far
///   enough to show no block.
/// - [`Authored::Opaque`] — the lock did not read and nothing can be seen of
///   what it declares. **This is the one a rewrite refuses**, because replacing
///   the file there discards authored data that this engine cannot name. The
///   caller that writes is the caller that refuses, in `cli/src/main.rs`; a
///   caller that only builds a text to compare reads what it can.
#[derive(Clone, Debug)]
pub enum Authored {
    NoLock,
    Nothing,
    Payload(Mapping),
    Salvaged { why: LockError, payload: Mapping },
    NothingBehind { why: LockError },
    Opaque { why: LockError },
}

impl Authored {
    /// The block to write back, over every state in which one is known.
    ///
    /// [`Authored::Opaque`] answers `None` because nothing is known there, and
    /// not because nothing is there. A caller that replaces the file decides on
    /// the variant; a caller that only builds a text to compare reads this.
    pub fn payload(&self) -> Option<&Mapping> {
        match self {
            Authored::Payload(payload) | Authored::Salvaged { payload, .. } => Some(payload),
            Authored::NoLock
            | Authored::Nothing
            | Authored::NothingBehind { .. }
            | Authored::Opaque { .. } => None,
        }
    }
}

/// Read the authored block of a repository's lock, whether or not the lock
/// reads as a whole.
pub fn authored_at(root: &Path) -> Authored {
    let path = root.join(LOCK);
    let text = match lock_text(&path) {
        Ok(Some(text)) => text,
        Ok(None) => return Authored::NoLock,
        Err(why) => return Authored::Opaque { why },
    };
    match read(&text) {
        Ok(lock) => match lock.adoption {
            Some(payload) => Authored::Payload(payload),
            None => Authored::Nothing,
        },
        Err(why) => behind(why, &text),
    }
}

/// What is still legible of the authored block, behind a lock that did not read.
fn behind(why: LockError, text: &str) -> Authored {
    // A lock at a format this engine does not write may declare its authored
    // block in a shape this engine does not know, so this engine cannot say it
    // has seen one. That holds whichever side of `FORMAT` the declared token
    // falls on, because an unreadable shape is opaque in either direction. It
    // is the refusal `FORMAT` already argues for, stated where it bites.
    if matches!(why, LockError::Format { .. }) {
        return Authored::Opaque { why };
    }
    let Ok(root) = headwater_yaml::load(text) else {
        return Authored::Opaque { why };
    };
    let Some(map) = root.value.as_map() else {
        return Authored::Opaque { why };
    };
    match map.get("adoption") {
        None => Authored::NothingBehind { why },
        Some(node) => match node.value.as_map() {
            Some(payload) => Authored::Salvaged {
                why,
                payload: payload.clone(),
            },
            // Present and not a mapping. `read` calls that malformed, and here
            // it is a block this engine can see and cannot carry.
            None => Authored::Opaque { why },
        },
    }
}

/// Read the lock of a repository.
pub fn at(root: &Path) -> Result<Lock, LockError> {
    let path = root.join(LOCK);
    match lock_text(&path)? {
        Some(text) => {
            let lock = read(&text)?;
            // `read` holds each declared path by its text, and has no tree to
            // read. Here the tree is under the lock, so a shelf path or a
            // projection output that passes through a symbolic link out of
            // the repository is refused before any verb reads or writes
            // through it (HW-DR-0141).
            if let Some((key, path, found)) =
                headwater_resolve::containment::linked_out(root, &lock.taxonomy)
                    .into_iter()
                    .next()
            {
                return Err(LockError::Escapes {
                    key,
                    why: format!("is `{path}`, {}", found.reason()),
                });
            }
            Ok(lock)
        }
        // Read only once no lock is there, so a lock that reads never pays
        // for the second look. `LOCK` names a file inside `.headwater/`, so
        // its parent is that directory.
        None => match path.parent() {
            Some(directory) if !directory.is_dir() => {
                Err(LockError::Uninitialized(directory.to_path_buf()))
            }
            _ => Err(LockError::Absent(path)),
        },
    }
}

/// The text of the lock at `path`, and nothing where no file is there.
///
/// Only a regular file is opened. `metadata` follows a link, so a lock reached
/// through one still reads. A named pipe, a socket or a device is refused
/// before it is opened, because a pipe with no writer blocks its reader for
/// ever and every verb that loads the taxonomy reads this file (#1366).
fn lock_text(path: &Path) -> Result<Option<String>, LockError> {
    let unreadable = |error: std::io::Error| {
        if error.kind() == std::io::ErrorKind::NotFound {
            Ok(None)
        } else {
            Err(LockError::Unreadable(format!(
                "{}: {error}",
                path.display()
            )))
        }
    };
    match std::fs::metadata(path) {
        Ok(meta) if !meta.is_file() => {
            return Err(LockError::Unreadable(format!(
                "{} is not a regular file",
                path.display()
            )))
        }
        Ok(_) => {}
        Err(error) => return unreadable(error),
    }
    std::fs::read_to_string(path).map(Some).or_else(unreadable)
}

/// The first line of the comment block that [`render`] writes between the
/// authored payload and the generated taxonomy.
///
/// It is here rather than inline because [`parts`] bounds the authored span on
/// it. Bounding that span on `resolved:` instead put three generated comment
/// lines inside the authored half, and a difference in one of them was then
/// reported against a block nobody had touched.
const GENERATED_TRAILER: &str =
    "\n# The resolved taxonomy. The digest above is over this text with the two\n";

/// A text as the scalar of one line of the lock, which reads back as that text.
///
/// The test is the reading itself and not a list of characters. A path with no
/// quotation marks that reads back is written so, because `taxonomy resolve
/// --check` compares the whole file, and a lock that reads back each path today
/// holds it bare.
fn scalar(text: &str) -> String {
    let reads_back = headwater_yaml::load(&format!("path: {text}\ndigest: x\n"))
        .ok()
        .and_then(|loaded| {
            let found = loaded.value.as_map()?.get("path")?.value.as_scalar()?;
            Some(found.text == text)
        });
    if reads_back == Some(true) {
        return text.to_string();
    }
    // `quoted` leaves these two raw, and the loader refuses them in a stream.
    headwater_resolve::render::quoted(text)
        .replace('\u{fffe}', "\\ufffe")
        .replace('\u{ffff}', "\\uffff")
}

/// The lock as a file.
///
/// The header is a mapping and the body is the canonical taxonomy indented under
/// one key. Two properties are worth the shape. The file loads on the dialect
/// every other source is on, so nothing needs a second reader. And the taxonomy
/// reads in a diff exactly as its sources do, line for line, which is what
/// "reviewable in a diff" asks for.
fn render(lock: &Lock, canonical: &str) -> String {
    let mut out = String::new();
    out.push_str(&format!(
        "\
# This file is generated by `headwater taxonomy resolve`. Do not edit it, with
# one exception named below.
#
# It is the resolved taxonomy of {} {}, with a digest over the canonical text
# below. Everything downstream reads this file and never the sources, so a check
# result depends on a hash that a reviewer sees in this diff.
#
# `rules` names the resolver rule set that validated this lock at write time. A
# lock whose `rules` disagrees with the rule set this engine runs now is
# refused, because the rules that ran when this file was written are the only
# guarantee a reader of it has, and the rules can move between a write and a
# later read.
#
# The exception is the `adoption` block, where one appears. That block is
# authored, and `headwater taxonomy resolve` carries it through rather than
# producing it. It is the only part of this file that is not a function of the
# sources listed under `sources` below.
#
# `headwater taxonomy resolve --check` fails when the sources no longer produce
# this file, which is what makes a stale lock a red build rather than a quiet
# disagreement.

lock:
  format: {FORMAT}
  digest: {}
  rules: {}
  package: {}
  version: {}
  sources:
",
        lock.package, lock.version, lock.digest, lock.rules, lock.package, lock.version
    ));
    for source in &lock.sources {
        out.push_str(&format!(
            "    - path: {}\n      digest: {}\n",
            scalar(&source.path),
            source.digest
        ));
    }
    if !lock.founded.is_empty() {
        out.push_str(
            "
# Every operation of an overlay that makes the key it addresses, rather than
# reaching into a key the taxonomy under it declared. Nothing refuses one: an
# `add` states a precondition about the addressed key alone, so two overlays
# that write leaves nowhere near each other commute and the declared order
# decides which of them creates the parent. `taxonomy diff` reads this record
# against the record the candidate produces, so a founding this release
# introduces is a break and one this release already carried is not.

founded:
",
        );
        for founding in &lock.founded {
            out.push_str(&format!(
                "    - source: {}\n      at: {}\n      founds: {}\n",
                scalar(&founding.source),
                scalar(&founding.at),
                scalar(&founding.founds)
            ));
        }
    }

    if !lock.corpus_roots.is_empty() {
        // The words over a list never move, because `taxonomy resolve --check`
        // compares the whole text and every lock in use holds them.
        out.push_str(match lock.corpus_root_ids.is_empty() {
            true => {
                "
# The corpus roots that every shelf path opening with `{root}` was filled with.
# `headwater check` reports this lock as stale when the corpus roots that
# `.headwater/taxonomy.yml` declares are not these, because those shelves would
# still read from the old root.

corpus_roots:
"
            }
            false => {
                "
# The corpus roots, each under its identifier, that this lock was filled with:
# the shelf paths and the projection outputs that name a root, and the facets
# that take their value from one. `headwater check` reports this lock as stale
# when `.headwater/taxonomy.yml` declares other roots or other identifiers,
# because this lock would still hold the old ones.

corpus_roots:
"
            }
        });
        for (at, root) in lock.corpus_roots.iter().enumerate() {
            // Double-quoted, so a root no plain scalar can carry reads back
            // as written. The repository root is `.`, because an empty
            // scalar reads as a root that is missing (#2528).
            let escaped = headwater_resolve::roots::shown(root)
                .replace('\\', "\\\\")
                .replace('"', "\\\"");
            // An identifier is quoted too, so `null` and `on` read back as text.
            let member = match lock.corpus_root_ids.get(at) {
                Some(id) => format!("\"{id}\":"),
                None => "-".to_string(),
            };
            out.push_str(&format!("    {member} \"{escaped}\"\n"));
        }
    }

    if let Some(namespace) = &lock.corpus_namespace {
        out.push_str(
            "
# The namespace that `corpus.namespace` in `.headwater/taxonomy.yml` stated.
# Every identifier scheme that states none of its own takes it. `headwater check`
# reports this lock as stale when the declaration states another one, or none.

",
        );
        out.push_str(&format!(
            "corpus_namespace: {}\n",
            headwater_resolve::render::quoted(namespace)
        ));
    }

    if let Some(harness) = &lock.harness {
        out.push_str(
            "
# The agent tool that `harness` in `.headwater/taxonomy.yml` selected, or
# `unselected` where it selected none. A projection that names other tools is not
# in this lock. `headwater check` reports this lock as stale when the declaration
# selects another tool.

",
        );
        out.push_str(&format!(
            "harness: {}\n",
            headwater_resolve::render::quoted(harness)
        ));
    }

    if let Some(adoption) = &lock.adoption {
        out.push_str(
            "
# The adoption payload: the debt this corpus declared when the taxonomy first
# reached it. Every other line of this file is generated and this block is not.
# `headwater infer` writes it, a person edits it, and `headwater taxonomy
# resolve` carries it through untouched. Each task names an owner and an expiry,
# and holds the `(document, rule)` pairs it accounts for. A pair that stops
# failing is a task shrinking, and `headwater check` reports the count that
# remains on every run.

adoption:
",
        );
        for line in headwater_resolve::render::render(adoption).lines() {
            if line.is_empty() {
                out.push('\n');
            } else {
                out.push_str(&format!("  {line}\n"));
            }
        }
    }

    out.push_str(GENERATED_TRAILER);
    out.push_str("# leading spaces of each line removed, which is the form the resolver writes\n");
    out.push_str("# and the form a round trip loads back.\n\nresolved:\n");
    for line in canonical.lines() {
        if line.is_empty() {
            out.push('\n');
        } else {
            out.push_str(&format!("  {line}\n"));
        }
    }
    out
}

fn text_of<'a>(map: &'a Mapping, key: &str) -> Option<&'a str> {
    map.get(key)
        .and_then(|node| node.value.as_scalar())
        .map(|scalar| scalar.text.as_str())
}

/// A lock failure as a resolution error, so a caller that already renders one
/// list renders one list.
pub fn as_error(error: &LockError) -> ResolveError {
    ResolveError::new(
        ResolveErrorKind::SourceRefused(error.to_string()),
        LOCK,
        "",
        Span::default(),
    )
}

/// Whether a lock still describes what its sources resolve to.
///
/// The comparison is over the digest of the canonical text and never over the
/// file, so a change to the header comment above is not a stale lock and a
/// change to one declaration is.
pub fn matches(lock: &Lock, resolution: &Resolution) -> bool {
    lock.digest == digest(&resolution.render())
}

/// How a committed lock differs from the text its sources resolve to.
///
/// `taxonomy resolve --check` compares whole files, because the lock is a file
/// a reviewer reads in a diff. A whole-file comparison cannot say which half of
/// it moved, and the two halves have opposite remedies. A source that moved is
/// a change to the taxonomy, and the file is a report of it. The `adoption`
/// block is the one part of the file whose own header invites a person to edit
/// it, so a difference there is a form this renderer does not write, over
/// sources that did not move at all.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Divergence {
    /// The committed bytes are the text the sources resolve to.
    Same,
    /// The committed file does not read, so nothing can be said about which
    /// half of it moved.
    Unreadable(LockError),
    /// The generated half moved: the resolved taxonomy, the digest of a source
    /// under it, the package or the version.
    Generated,
    /// Everything the committed file declares is what the sources resolve to,
    /// and the file is not written in the form this renderer writes.
    /// `adoption` is true where the bytes that differ are inside the authored
    /// block.
    Form { adoption: bool },
}

/// Compare a committed lock against the text its sources resolve to.
///
/// `resolved` is what [`write`](fn@write) produced from this repository's sources and
/// from the authored block the committed file carries, which is the one text
/// `--check` has to compare against. Because the authored block comes from the
/// committed file, the two texts can never disagree about its *content*, and a
/// difference inside it is a difference of form.
///
/// The committed file is re-rendered from what it declares. A file that says
/// what the sources resolve to re-renders to `resolved` exactly, whatever
/// quoting a person used, so the round trip is the test for "the content
/// agrees" and the byte comparison stays the test for "the file is current".
///
/// The committed file is read in LF form, so a clone that git checked out
/// with CRLF line endings holds the lock `resolve` writes (#2224).
pub fn diverged(committed: &str, resolved: &str) -> Divergence {
    let folded = headwater_hash::lf(committed.as_bytes());
    let committed = std::str::from_utf8(&folded).unwrap_or(committed);
    if committed == resolved {
        return Divergence::Same;
    }
    let lock = match read(committed) {
        Ok(lock) => lock,
        Err(why) => return Divergence::Unreadable(why),
    };
    if render(&lock, &lock.canonical()) != resolved {
        return Divergence::Generated;
    }
    // The authored block is named only where everything outside it is byte
    // identical. Anything less is a difference this cannot place, and naming
    // the block for one of those is the defect this whole split removes,
    // committed one file lower down.
    let (before, authored, after) = parts(committed);
    let (theirs_before, theirs_authored, theirs_after) = parts(resolved);
    Divergence::Form {
        adoption: authored != theirs_authored && before == theirs_before && after == theirs_after,
    }
}

/// A lock file cut into the authored block and the two generated pieces around
/// it, in file order: `(before, authored, after)`.
///
/// The authored span starts at the `adoption` key and ends at
/// [`GENERATED_TRAILER`]. A file that declares no block, or that is not laid
/// out the way [`render`] lays one out, yields an empty span and lands wholly
/// in one of the other two pieces. That is the answer that keeps a caller
/// honest: a difference it cannot place inside the block is a difference it
/// must not blame on the block.
fn parts(text: &str) -> (&str, &str, &str) {
    let Some(found) = text.find("\nadoption:\n") else {
        return (text, "", "");
    };
    let start = found + 1;
    let tail = &text[start..];
    match tail.find(GENERATED_TRAILER) {
        Some(end) => (&text[..start], &tail[..end], &tail[end..]),
        // The block is there and the trailer under it is not, so this file is
        // not laid out the way `render` lays one out. Nothing here can say
        // where the authored half ends, so nothing here claims a span.
        None => (text, "", ""),
    }
}

/// The taxonomy a lock carries, as the value a caller passes downstream.
impl Lock {
    /// The corpus roots this lock was filled with, with their identifiers.
    pub fn roots(&self) -> headwater_resolve::roots::Named<'_> {
        headwater_resolve::roots::Named {
            paths: &self.corpus_roots,
            ids: &self.corpus_root_ids,
        }
    }

    pub fn taxonomy(&self) -> &Mapping {
        &self.taxonomy
    }

    /// The canonical text this lock's digest is over.
    pub fn canonical(&self) -> String {
        headwater_resolve::render::render(&self.taxonomy)
    }

    /// The sources whose bytes have changed since the lock was written.
    ///
    /// This reads the source files and never resolves them, so it is the cheap
    /// half of `--check`: it names which file moved. A run that needs to know
    /// whether the *result* moved resolves and compares digests.
    ///
    /// A source reads unmoved where its recorded digest is either form of its
    /// bytes: [`headwater_hash::content_digest`], or the raw digest a lock
    /// written before #2224 holds. That is the read-compatibly rule. An overlay
    /// that is a block of the declaration is read as that block alone (#2731).
    pub fn moved(&self, root: &Path) -> Vec<String> {
        self.sources
            .iter()
            .filter(|source| {
                match headwater_resolve::declared_overlay::source_bytes(root, &source.path) {
                    Some(bytes) => {
                        headwater_hash::content_digest(&bytes) != source.digest
                            && headwater_hash::digest(&bytes) != source.digest
                    }
                    None => true,
                }
            })
            .map(|source| source.path.clone())
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A scratch path that is removed when this value is dropped, so a test that
    /// panics leaves no tree in the temporary directory (#2164).
    struct Scratch(std::path::PathBuf);

    impl std::ops::Deref for Scratch {
        type Target = std::path::Path;
        fn deref(&self) -> &std::path::Path {
            &self.0
        }
    }

    impl AsRef<std::path::Path> for Scratch {
        fn as_ref(&self) -> &std::path::Path {
            &self.0
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    /// A named pipe at the lock is refused before it is opened, by both
    /// readers, and neither reads it as a lock that is absent. `/dev/null`
    /// through a link is a device and is refused the same way, and a link to a
    /// regular file is read (#1366).
    // A named pipe, a link to `/dev/null` and `mkfifo` have no Windows
    // counterpart, so the case means nothing there.
    #[cfg(unix)]
    #[test]
    fn a_lock_that_is_not_a_regular_file_is_refused_before_it_is_opened() {
        let root = Scratch(std::env::temp_dir().join(format!(
            "headwater-lock-special-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        )));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join(".headwater")).expect("the root is made");
        let lock = root.join(LOCK);
        let made = std::process::Command::new("mkfifo")
            .arg(&lock)
            .status()
            .expect("mkfifo runs");
        assert!(made.success(), "the named pipe is made");
        let refused = |why: &LockError| {
            let why = why.to_string();
            assert!(why.contains("is not a regular file"), "{why}");
            assert!(why.contains(LOCK), "{why}");
        };
        match at(&root) {
            Err(why @ LockError::Unreadable(_)) => refused(&why),
            other => panic!("the pipe is refused: {other:?}"),
        }
        match authored_at(&root) {
            Authored::Opaque { why } => refused(&why),
            other => panic!("the pipe is opaque: {other:?}"),
        }

        std::fs::remove_file(&lock).expect("the pipe goes");
        std::os::unix::fs::symlink("/dev/null", &lock).expect("the link is made");
        match at(&root) {
            Err(why @ LockError::Unreadable(_)) => refused(&why),
            other => panic!("the device is refused: {other:?}"),
        }

        std::fs::remove_file(&lock).expect("the link goes");
        std::fs::write(root.join("lock.target"), "not: a lock\n").expect("the target writes");
        std::os::unix::fs::symlink("../lock.target", &lock).expect("the link is made");
        assert!(
            !matches!(
                at(&root),
                Err(LockError::Unreadable(_) | LockError::Absent(_))
            ),
            "a link to a regular file is read"
        );
        std::fs::remove_file(&lock).expect("the link goes");
        assert!(matches!(at(&root), Err(LockError::Absent(_))));
        assert!(matches!(authored_at(&root), Authored::NoLock));

        // No `.headwater/` at all is a tree nobody initialized, and the
        // refusal says so before it names the resolve (#1984).
        std::fs::remove_dir_all(root.join(".headwater")).expect("the directory goes");
        match at(&root) {
            Err(why @ LockError::Uninitialized(_)) => {
                let message = why.to_string();
                let init = message.find("1. headwater init").expect("names init");
                let resolve = message
                    .find("4. headwater taxonomy resolve")
                    .expect("names the resolve");
                assert!(init < resolve, "init comes first: {message}");
            }
            other => panic!("a tree with no .headwater is uninitialized: {other:?}"),
        }
        let _ = std::fs::remove_dir_all(&root);
    }

    fn resolved(source: &str) -> (Vec<Source>, Resolution) {
        let sources =
            vec![
                Source::from_text("base.yml", headwater_resolve::Role::Taxonomy, source)
                    .expect("the source loads"),
            ];
        let resolution = headwater_resolve::resolve(&sources).expect("it resolves");
        (sources, resolution)
    }

    const VALID: &str = "\
taxonomy: acme/fixture
version: 1.0.0
purposes:
  rationale: {intent: explain why a choice was made and what it forecloses}
facets:
  status:
    role: state
    values: [draft, current]
    required: true
    volatility: mutable
    guidance: {draft: it is being argued over, current: it states what holds now}
kinds:
  decision:
    purpose: rationale
    facets: {require: [status]}
shelves:
  decisions: {path: \"docs/decisions/**\", homogeneous: true, kind: decision}
core:
  requires:
    - facet_role: state
";

    #[test]
    fn a_lock_reads_back_to_the_taxonomy_it_was_written_from() {
        let (sources, resolution) = resolved(VALID);
        let text =
            write("acme/fixture", "1.0.0", &sources, &resolution, None).expect("it validates");
        let lock = read(&text).expect("the lock reads");
        assert_eq!(lock.canonical(), resolution.render());
        assert_eq!(lock.digest, digest(&resolution.render()));
        assert!(matches(&lock, &resolution));
    }

    #[test]
    fn an_edit_to_the_taxonomy_inside_the_lock_is_caught() {
        let (sources, resolution) = resolved(VALID);
        let text =
            write("acme/fixture", "1.0.0", &sources, &resolution, None).expect("it validates");
        // The edit a reviewer would never see: one word in the body, and the
        // digest left alone.
        let tampered = text.replace("homogeneous: true", "homogeneous: false");
        assert_ne!(tampered, text);
        assert!(matches!(read(&tampered), Err(LockError::Tampered { .. })));
    }

    /// A shelf path edited to climb out, with the digest recomputed so the
    /// digest check passes, is refused by the rule and not by the hash (#1967).
    #[test]
    fn a_re_digested_lock_with_a_climbing_path_is_refused() {
        let (sources, resolution) = resolved(VALID);
        let text =
            write("acme/fixture", "1.0.0", &sources, &resolution, None).expect("it validates");
        let from = "path: \"docs/decisions/**\"";
        for (to, key) in [
            ("path: \"../sibling/**\"", "shelves.decisions.path"),
            ("path: \"/abs/**\"", "shelves.decisions.path"),
        ] {
            let edited = text.replace(from, to);
            assert_ne!(edited, text, "the lock holds `{from}`");
            let loaded = headwater_yaml::load(&edited).expect("the edited lock loads");
            let body = loaded
                .value
                .as_map()
                .and_then(|top| top.get("resolved"))
                .and_then(|node| node.value.as_map())
                .expect("a `resolved` block")
                .clone();
            let old = digest(&resolution.render());
            let new = digest(&headwater_resolve::render::render(&body));
            let redigested = edited.replace(&old, &new);
            match read(&redigested) {
                Err(LockError::Escapes { key: found, why }) => {
                    assert_eq!(found, key);
                    let value = to.trim_start_matches("path: ").trim_matches('"');
                    assert!(why.contains(value), "{why}");
                }
                other => panic!("{to}: {other:?}"),
            }
        }
    }

    #[test]
    fn an_edit_to_the_header_comment_is_not_a_stale_lock() {
        let (sources, resolution) = resolved(VALID);
        let text =
            write("acme/fixture", "1.0.0", &sources, &resolution, None).expect("it validates");
        let commented = format!("# somebody added a note\n{text}");
        let lock = read(&commented).expect("the lock still reads");
        assert!(matches(&lock, &resolution));
    }

    #[test]
    fn a_taxonomy_that_does_not_validate_produces_findings_and_no_lock() {
        // `audience` is declared and nothing reads it, which is the relevance
        // canon. The taxonomy resolves, so only validation can refuse it.
        let source = VALID.replace(
            "kinds:",
            "  audience: {values: [internal], volatility: stable, guidance: {internal: here}}\nkinds:",
        );
        let (sources, resolution) = resolved(&source);
        let refused = write("acme/fixture", "1.0.0", &sources, &resolution, None);
        assert!(
            refused.is_err(),
            "a lock was written for an invalid taxonomy"
        );
    }

    #[test]
    fn the_body_of_a_lock_is_the_canonical_text_indented_and_nothing_else() {
        let (sources, resolution) = resolved(VALID);
        let text =
            write("acme/fixture", "1.0.0", &sources, &resolution, None).expect("it validates");
        let mut body = String::new();
        for line in text.lines().skip_while(|line| *line != "resolved:").skip(1) {
            body.push_str(line.strip_prefix("  ").unwrap_or(line));
            body.push('\n');
        }
        assert_eq!(body, resolution.render());
    }

    #[test]
    fn a_format_this_engine_does_not_write_is_refused_rather_than_guessed_at() {
        let (sources, resolution) = resolved(VALID);
        let text =
            write("acme/fixture", "1.0.0", &sources, &resolution, None).expect("it validates");
        let later = text.replace(&format!("format: {FORMAT}"), "format: 9");
        assert!(matches!(read(&later), Err(LockError::Format { .. })));
    }

    #[test]
    fn a_moved_source_is_named_and_an_untouched_one_is_not() {
        let (sources, resolution) = resolved(VALID);
        let text =
            write("acme/fixture", "1.0.0", &sources, &resolution, None).expect("it validates");
        let lock = read(&text).expect("the lock reads");
        // The source is `base.yml` relative to a root that holds no such file,
        // so it reads as moved. That is the honest answer for a file that is
        // not there: the lock cannot claim it still agrees.
        assert_eq!(lock.moved(Path::new("/nonexistent")), vec!["base.yml"]);
    }

    /// A payload written into a lock reads back as the mapping it was.
    ///
    /// The property that matters downstream is not that the text survives but
    /// that the tree does. `headwater_check::adoption` reads the mapping, so a
    /// render that lost a task or reordered a pair would move a verdict.
    #[test]
    fn an_adoption_payload_round_trips_through_a_lock() {
        let (sources, resolution) = resolved(VALID);
        let payload = headwater_yaml::load(
            "\
to: acme/fixture 1.0.0
tasks:
  - id: AD-1
    statement: every document states no summary
    owner: the docs guild
    until: 2027-01-01
    pairs:
      - {path: docs/a.md, rule: facet.required.missing}
      - {path: docs/b.md, rule: facet.required.missing}
",
        )
        .expect("the payload loads");
        let payload = payload.value.as_map().expect("it is a mapping").clone();

        let text = write(
            "acme/fixture",
            "1.0.0",
            &sources,
            &resolution,
            Some(&payload),
        )
        .expect("it validates");
        let lock = read(&text).expect("the lock reads");
        let back = lock.adoption.expect("the payload survived");
        assert_eq!(
            headwater_resolve::render::render(&back),
            headwater_resolve::render::render(&payload)
        );
    }

    /// The digest is the identity of a resolution, and a payload is not part of
    /// one.
    ///
    /// Two locks over the same sources, one carrying debt and one not, describe
    /// the same taxonomy. A digest that moved would make `resolve --check` red
    /// for a reviewer who changed no source, and would make the number in the
    /// lock mean two things.
    #[test]
    fn a_payload_does_not_move_the_digest() {
        let (sources, resolution) = resolved(VALID);
        let payload = headwater_yaml::load("tasks: []\n").expect("it loads");
        let payload = payload.value.as_map().expect("a mapping").clone();

        let bare = read(&write("acme/fixture", "1.0.0", &sources, &resolution, None).expect("ok"))
            .expect("reads");
        let laden = read(
            &write(
                "acme/fixture",
                "1.0.0",
                &sources,
                &resolution,
                Some(&payload),
            )
            .expect("ok"),
        )
        .expect("reads");
        assert_eq!(bare.digest, laden.digest);
        assert!(bare.adoption.is_none());
        assert!(laden.adoption.is_some());
    }

    /// The founding record round trips, and a lock that predates it reads back
    /// as the empty list rather than as a refusal.
    ///
    /// The three claims that let this field arrive without moving [`FORMAT`].
    /// A resolution that founds nothing writes no block, so the file of every
    /// corpus whose overlays reach declarations that are there does not move.
    /// A lock with no block reads back empty, which is the reading
    /// `taxonomy diff` had for every lock before the field existed. And the
    /// block moves no digest, because the digest is over the taxonomy text and
    /// an older reader takes the keys it names and ignores every other one.
    ///
    /// **The last of the three is also the ruling on
    /// [#648](https://github.com/headwater-ai/headwater/issues/648), and this
    /// is where a change that reopened it would first go red.** Bringing
    /// `founded:` inside the digest makes [`read`] refuse a lock whose block a
    /// hand or an older engine removed, which ends a `headwater conformance`
    /// run before `lock.current` prints anything. [`FORMAT`] carries the
    /// measurement.
    #[test]
    fn a_founding_record_round_trips_and_a_lock_without_one_reads_back_empty() {
        let (sources, resolution) = resolved(VALID);
        let text = write("acme/fixture", "1.0.0", &sources, &resolution, None).expect("ok");
        assert!(
            !text.contains("\nfounded:\n"),
            "a resolution that founds nothing writes no block: {text}"
        );

        let bare = read(&text).expect("the lock reads");
        assert!(bare.founded.is_empty(), "{:?}", bare.founded);

        let mut carrying = bare.clone();
        carrying.founded = vec![FoundingRecord {
            source: "docs/taxonomies/zz-a/bundle.yml".to_string(),
            at: "add.kinds.ruling.voice".to_string(),
            founds: "kinds.ruling".to_string(),
        }];
        let laden = read(&render(&carrying, &carrying.canonical())).expect("the lock reads");
        assert_eq!(laden.founded, carrying.founded);
        assert_eq!(
            laden.digest, bare.digest,
            "the record is not part of a resolution"
        );
    }

    /// Each source path and each part of a founding reads back as it was, and a
    /// text that reads back with no quotation marks gets none, so a lock
    /// that reads back each path today keeps its bytes (#2699).
    #[test]
    fn each_text_of_a_source_reads_back_as_it_was() {
        let (sources, resolution) = resolved(VALID);
        let text = write("acme/fixture", "1.0.0", &sources, &resolution, None).expect("ok");
        let bare = read(&text).expect("the lock reads");
        for name in [
            ".headwater/overlay.yml",
            "o\u{1b}v.yml",
            "o\u{7f}v.yml",
            "o\u{9b}v.yml",
            "o\u{85}v.yml",
            "o\u{2028}v.yml",
            "o\u{fffe}v.yml",
            "o\u{ffff}v.yml",
            "o: v.yml",
            "o #v.yml",
            " o.yml",
            "o.yml ",
            "o\nv.yml",
            "o\n  v.yml",
            "o\tv.yml",
            "\"o\".yml",
            "\"o.yml\"",
            "o\\v.yml",
            "\"o\\u{fffe}: v.yml",
            "|",
            "",
        ] {
            let mut carrying = bare.clone();
            carrying.sources[0].path = name.to_string();
            carrying.founded = vec![FoundingRecord {
                source: name.to_string(),
                at: name.to_string(),
                founds: name.to_string(),
            }];
            let written = render(&carrying, &carrying.canonical());
            let back = read(&written).unwrap_or_else(|why| panic!("{name:?}: {why:?}"));
            assert_eq!(back.sources, carrying.sources, "{name:?}");
            assert_eq!(back.founded, carrying.founded, "{name:?}");
        }
        assert_eq!(scalar(".headwater/overlay.yml"), ".headwater/overlay.yml");
        assert_eq!(scalar("add.kinds.a b.voice"), "add.kinds.a b.voice");
    }

    /// The selected agent tool is written where the resolve recorded one, reads
    /// back, and is no part of the digest. A lock with none has no such line.
    #[test]
    fn a_selected_tool_round_trips_outside_the_digest_and_no_selection_writes_nothing() {
        let (sources, mut resolution) = resolved(VALID);
        let text = write("acme/fixture", "1.0.0", &sources, &resolution, None).expect("ok");
        assert!(!text.contains("\nharness:"), "{text}");
        let bare = read(&text).expect("the lock reads");
        assert_eq!(bare.harness, None);

        resolution.harness = Some("copilot-cli".to_string());
        let text = write("acme/fixture", "1.0.0", &sources, &resolution, None).expect("ok");
        assert!(text.contains("\nharness: \"copilot-cli\"\n"), "{text}");
        let laden = read(&text).expect("the lock reads");
        assert_eq!(laden.harness.as_deref(), Some("copilot-cli"));
        assert_eq!(laden.digest, bare.digest);
    }

    /// The record sits outside the authored span, where a `parts` split can see
    /// it as generated.
    ///
    /// [`parts`] bounds the authored half between the `adoption` key and
    /// [`GENERATED_TRAILER`]. A block written under `adoption` would land inside
    /// that span, and a generated line would then be reported to a reviewer as
    /// something a person edited.
    #[test]
    fn the_founding_record_is_generated_and_not_part_of_the_authored_block() {
        let (sources, resolution) = resolved(VALID);
        let payload = headwater_yaml::load("tasks: []\n").expect("it loads");
        let payload = payload.value.as_map().expect("a mapping").clone();
        let mut lock = read(
            &write(
                "acme/fixture",
                "1.0.0",
                &sources,
                &resolution,
                Some(&payload),
            )
            .expect("ok"),
        )
        .expect("reads");
        lock.founded = vec![FoundingRecord {
            source: "docs/taxonomies/zz-a/bundle.yml".to_string(),
            at: "add.kinds.ruling.voice".to_string(),
            founds: "kinds.ruling".to_string(),
        }];

        let text = render(&lock, &lock.canonical());
        let (before, authored, _) = parts(&text);
        assert!(
            before.contains("\nfounded:\n"),
            "the record is in the generated half above the payload: {text}"
        );
        assert!(
            !authored.contains("founded:"),
            "the authored span took a generated block: {authored}"
        );
    }

    /// An `adoption` key that is not a mapping is refused rather than skipped.
    ///
    /// Absent and unreadable mean opposite things. One adopter declared no
    /// debt, the other wrote a payload this engine cannot see, and reading the
    /// second as the first reports findings they already accounted for.
    #[test]
    fn an_adoption_block_that_is_not_a_mapping_is_refused() {
        let (sources, resolution) = resolved(VALID);
        let text = write("acme/fixture", "1.0.0", &sources, &resolution, None).expect("ok");
        let broken = text.replace("\nresolved:\n", "\nadoption: []\n\nresolved:\n");
        assert!(matches!(read(&broken), Err(LockError::Malformed(_))));
    }

    /// The payload a divergence case starts from.
    fn laden() -> (Vec<Source>, Resolution, Mapping) {
        let (sources, resolution) = resolved(VALID);
        let payload = headwater_yaml::load(
            "\
tasks:
  - id: AD-1
    statement: every document states no summary
    owner: guild
    until: 2027-01-01
    pairs:
      - {path: docs/a.md, rule: facet.required.missing}
",
        )
        .expect("the payload loads");
        let payload = payload.value.as_map().expect("a mapping").clone();
        (sources, resolution, payload)
    }

    /// The quoting of one scalar inside the authored block is a form, not a
    /// source that moved.
    ///
    /// This is the whole of the defect a whole-file comparison could not name.
    /// The file's own header invites a person into that block, and the run they
    /// got back told them their sources had moved, under an empty list of the
    /// sources that had.
    #[test]
    fn a_quoted_scalar_in_the_authored_block_is_a_form_and_names_that_block() {
        let (sources, resolution, payload) = laden();
        let text = write("acme/f", "1.0.0", &sources, &resolution, Some(&payload)).expect("ok");
        assert!(text.contains("      owner: guild\n"), "{text}");
        let handwritten = text.replacen("      owner: guild\n", "      owner: \"guild\"\n", 1);
        assert_ne!(handwritten, text);
        assert_eq!(
            diverged(&handwritten, &text),
            Divergence::Form { adoption: true }
        );
    }

    /// The guard. A source whose bytes moved is still a stale lock, and it is
    /// still reported as one.
    ///
    /// The resolved taxonomy here is byte identical, because only the recorded
    /// digest of the source moved. A split that read "the resolution agrees"
    /// off the taxonomy alone would call this a hand edit, which is worse than
    /// the message it replaced.
    #[test]
    fn a_source_whose_bytes_moved_is_still_the_generated_half() {
        let (sources, resolution, payload) = laden();
        let text = write("acme/f", "1.0.0", &sources, &resolution, Some(&payload)).expect("ok");
        let moved = vec![Source::from_text(
            "base.yml",
            headwater_resolve::Role::Taxonomy,
            &format!("{VALID}# a comment, which moves the bytes and not the result\n"),
        )
        .expect("the source loads")];
        let after = write("acme/f", "1.0.0", &moved, &resolution, Some(&payload)).expect("ok");
        assert_eq!(diverged(&text, &after), Divergence::Generated);
    }

    /// A difference outside the authored block says so rather than blaming it.
    #[test]
    fn an_edited_header_comment_is_a_form_outside_the_authored_block() {
        let (sources, resolution, payload) = laden();
        let text = write("acme/f", "1.0.0", &sources, &resolution, Some(&payload)).expect("ok");
        let commented = format!("# somebody added a note\n{text}");
        assert_eq!(
            diverged(&commented, &text),
            Divergence::Form { adoption: false }
        );
    }

    /// The three generated comment lines under the payload are not the payload.
    ///
    /// The first cut of this split bounded the authored span on `resolved:`,
    /// which put those three lines inside it. A comment added immediately above
    /// `resolved:` was then reported as "the `adoption` block is where the two
    /// differ", over a block nobody had touched — the defect this branch exists
    /// to remove, committed one file lower down.
    #[test]
    fn a_comment_above_the_generated_taxonomy_is_not_the_authored_block() {
        let (sources, resolution, payload) = laden();
        let text = write("acme/f", "1.0.0", &sources, &resolution, Some(&payload)).expect("ok");
        let edited = text.replacen("\nresolved:\n", "\n# somebody added a note\nresolved:\n", 1);
        assert_ne!(edited, text);
        assert_eq!(
            diverged(&edited, &text),
            Divergence::Form { adoption: false }
        );
    }

    /// The same defect at full size: YAML admits any key order, so the whole
    /// generated taxonomy can move and leave the payload untouched.
    #[test]
    fn a_lock_whose_blocks_are_reordered_is_not_the_authored_block_either() {
        let (sources, resolution, payload) = laden();
        let text = write("acme/f", "1.0.0", &sources, &resolution, Some(&payload)).expect("ok");
        let cut = text.find("\nadoption:\n").expect("the block is there") + 1;
        let end = text[cut..]
            .find("\nresolved:\n")
            .expect("the generated half follows it")
            + cut
            + 1;
        // header, then the generated taxonomy, then the authored block last.
        let reordered = format!("{}{}{}", &text[..cut], &text[end..], &text[cut..end]);
        assert_ne!(reordered, text);
        let carried = read(&reordered)
            .expect("it still reads")
            .adoption
            .expect("the payload survived");
        assert_eq!(
            headwater_resolve::render::render(&carried),
            headwater_resolve::render::render(&payload),
            "the reorder changes no content"
        );
        assert_eq!(
            diverged(&reordered, &text),
            Divergence::Form { adoption: false }
        );
    }

    /// `render` writes the marker that bounds the authored span, exactly once.
    ///
    /// One copy, because a second one would let the writer and the reader of
    /// that bound drift apart with nothing to report it.
    #[test]
    fn the_renderer_writes_the_marker_that_bounds_the_authored_span() {
        let (sources, resolution, payload) = laden();
        let text = write("acme/f", "1.0.0", &sources, &resolution, Some(&payload)).expect("ok");
        assert_eq!(text.matches(GENERATED_TRAILER).count(), 1);
        let (before, authored, after) = parts(&text);
        assert!(authored.starts_with("adoption:\n"), "{authored}");
        assert!(
            !authored.contains('#'),
            "the span holds no generated comment:\n{authored}"
        );
        assert_eq!(
            after.strip_prefix(GENERATED_TRAILER).map(|rest| rest
                .lines()
                .next()
                .unwrap_or_default()
                .starts_with('#')),
            Some(true),
            "the generated comment block opens what follows the span:\n{after}"
        );
        assert!(
            authored.ends_with("rule: facet.required.missing\n"),
            "{authored}"
        );
        assert_eq!(format!("{before}{authored}{after}"), text);
    }

    /// A key order a person chose is carried through, and is not a difference.
    ///
    /// `resolve` re-renders the payload out of the parsed mapping, and a
    /// mapping here keeps the order it was written in. So the renderer
    /// normalizes the *style* of a scalar and preserves the *order* of a key,
    /// and a reordered task is what the sources resolve to. This is recorded
    /// rather than fixed: the header promises the block is carried through
    /// untouched, and an order this engine imposed would not be untouched.
    #[test]
    fn a_key_order_inside_a_task_is_carried_through_rather_than_normalized() {
        let (sources, resolution, payload) = laden();
        let text = write("acme/f", "1.0.0", &sources, &resolution, Some(&payload)).expect("ok");
        let statement = "      statement: \"every document states no summary\"\n";
        let owner = "      owner: guild\n";
        assert!(text.contains(&format!("{statement}{owner}")), "{text}");
        let reordered = text.replacen(
            &format!("{statement}{owner}"),
            &format!("{owner}{statement}"),
            1,
        );
        assert_ne!(reordered, text, "the fixture moved two keys");
        let again = write(
            "acme/f",
            "1.0.0",
            &sources,
            &resolution,
            read(&reordered).expect("it reads").adoption.as_ref(),
        )
        .expect("ok");
        assert_eq!(diverged(&reordered, &again), Divergence::Same);
    }

    /// The two ends: the same bytes, and a file that will not read at all.
    #[test]
    fn the_same_bytes_diverge_in_no_way_and_an_unreadable_file_says_only_that() {
        let (sources, resolution, payload) = laden();
        let text = write("acme/f", "1.0.0", &sources, &resolution, Some(&payload)).expect("ok");
        assert_eq!(diverged(&text, &text), Divergence::Same);

        let tampered = text.replace("homogeneous: true", "homogeneous: false");
        assert!(matches!(
            diverged(&tampered, &text),
            Divergence::Unreadable(LockError::Tampered { .. })
        ));
    }

    /// The decisive case this field exists for: a lock current against its
    /// sources, at the current [`FORMAT`], whose `rules` is one behind
    /// [`headwater_resolve::rules::RULE_SET`] and whose taxonomy holds a shape
    /// that `headwater_resolve::rules::check` refuses under the current set.
    ///
    /// `read` has never re-run the resolver's rules. Only `write` does, at
    /// write time, through `Resolution::validate`. So before the `rules` field
    /// existed, a lock like this one — validated once under an older rule set
    /// that happened to accept this shape, current against sources that have
    /// not moved since — would read back with no complaint. Reverting just the
    /// read-side change below (keep the field, drop the comparison) turns this
    /// test red: `read` returns `Ok` for a taxonomy `rules::check` refuses.
    /// With the comparison, `read` never calls `rules::check`, or anything
    /// under `headwater_resolve::rules`, at all — it is refused on the `rules`
    /// number alone, which is the whole of what makes this a marker comparison
    /// and not a second validation pass.
    ///
    /// The shape is `a_shape_built_by_hand_still_holds_two_readings_that_differ`
    /// in `headwater_check::lifecycle_state`, carried into a full taxonomy
    /// rather than invented fresh: `leaves` carries the `terminal-retained`
    /// role and the machine gives it an exit to `sealed`, and `sealed` gets no
    /// exit and no role names it terminal either. `lifecycle_soundness` refuses
    /// both readings, for the same reason [the taxonomy model](../../../../docs/spec/taxonomy-model.md) states it: a state is
    /// terminal to the role and to the machine, or to neither.
    #[test]
    fn a_lock_current_against_its_sources_but_validated_under_a_stale_rule_set_is_refused() {
        const MISMATCHED: &str = "\
taxonomy: acme/fixture
version: 1.0.0
purposes:
  rationale: {intent: explain why a choice was made and what it forecloses}
facets:
  status:
    role: state
    values:
      - {value: draft, role: initial}
      - {value: current, role: live}
      - {value: leaves, role: terminal-retained}
      - {value: sealed}
    required: true
    volatility: mutable
    guidance: {draft: it is being argued over, current: it states what holds now}
regimes:
  lifecycle:
    standard:
      initial: draft
      transitions: {draft: [current], current: [leaves, sealed], leaves: [sealed]}
kinds:
  decision:
    purpose: rationale
    lifecycle: standard
    facets: {require: [status]}
shelves:
  decisions: {path: \"docs/decisions/**\", homogeneous: true, kind: decision}
core:
  requires:
    - facet_role: state
";
        let (sources, resolution) = resolved(MISMATCHED);

        // `resolve` merges and runs the meta-schema; it is `Resolution::validate`
        // that runs `lifecycle_soundness`, so this shape resolves cleanly and
        // only `validate` sees the mismatch. That gap between the two is
        // exactly what let a stale-rule-set lock through before this field.
        let refusals = resolution.validate();
        assert!(
            !refusals.is_empty(),
            "the fixture no longer exhibits the mismatch `lifecycle_soundness` refuses"
        );

        // Built by hand rather than through `write`, which calls `validate`
        // and would refuse this taxonomy outright. What is under test is
        // what `read` does with a lock a *stale* validator already let
        // through, and `write` can never produce that lock today.
        let canonical = resolution.render();
        let stale = headwater_resolve::rules::RULE_SET - 1;
        let lock = Lock {
            package: "acme/fixture".to_string(),
            version: "1.0.0".to_string(),
            sources: sources
                .iter()
                .map(|source| SourceDigest {
                    path: source.name.clone(),
                    digest: headwater_hash::digest(source.text.as_bytes()),
                })
                .collect(),
            digest: digest(&canonical),
            rules: stale,
            founded: resolution.founding_records(),
            corpus_roots: Vec::new(),
            corpus_root_ids: Vec::new(),
            corpus_namespace: None,
            harness: None,
            taxonomy: resolution.taxonomy.clone(),
            adoption: None,
        };
        let text = render(&lock, &canonical);

        let error = read(&text).expect_err("a lock validated under a stale rule set is refused");
        assert!(
            matches!(
                &error,
                LockError::RuleSet { found, current }
                    if found.as_deref() == Some(&stale.to_string())
                        && *current == headwater_resolve::rules::RULE_SET
            ),
            "{error:?}"
        );
        assert!(
            error.to_string().contains("headwater taxonomy resolve"),
            "{error}"
        );
    }
}
