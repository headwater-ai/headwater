// SPDX-License-Identifier: Apache-2.0
//! External-anchor resolution: normalize a target string, then bind it.
//!
//! [The check layer](../../../../docs/spec/check-layer.md#the-correctness-roots)
//! names this a correctness root and says exactly how it fails: "a resolver
//! that mis-normalizes makes `governs` edges silently miss". Nothing raises an
//! error when it happens. Write-time impact detection fires on anchor identity
//! ([AI integration](../../../../docs/spec/ai-integration.md)), so an anchor that
//! normalizes to a second spelling of one target is a second node, and every
//! document that governs the first one stops reaching the code that changed.
//!
//! # Three outcomes, and the third is never reported as the second
//!
//! [The conceptual model](../../../../docs/spec/conceptual-model.md#external-anchor) fixes
//! the set: an anchor resolves, or it fails to resolve, or its target sits
//! behind a declared withholding. The third is [`Binding::Withheld`]. Its one
//! producer is the resolver over a pinned export, `headwater_import::harvest`,
//! which binds it when an anchor's digest is one that a `counted` tombstone
//! lists ([HW-DR-0100](../../../../docs/decisions/0100-a-counted-tombstone-lists-a-digest-of-each-withheld-identifier-and-a-sealed-one-lists-nothing.md)).
//! The variant is a member of a closed set, so the compiler lists every site
//! that has to tell the two apart, which is
//! [Q1](../../../../docs/spec/decisions.md#q1--implementation-language)'s
//! argument for a closed set.
//!
//! # A resolver never reaches the network
//!
//! [The taxonomy model](../../../../docs/spec/taxonomy-model.md) states the rule and gives both reasons: check time stays offline, and
//! a resolution result stays reproducible. [`SourceTree`] reads the working
//! tree under the corpus base. The second resolver this specification names, a
//! committed snapshot of an external system of record, reads committed files by
//! the same rule and lives in `headwater_import::anchors`. The third, a pinned
//! corpus export at the federation tier, reads the committed export that a
//! `harvests.<name>` pin names, and lives in `headwater_import::harvest`.
//!
//! # Why the snapshot resolver is not in this file
//!
//! A snapshot resolver reads a snapshot, and the crate that reads one is
//! `headwater-import`, which already depends on this crate for
//! [`crate::declarations::Declarations`] and [`crate::index::Index`]. So this
//! crate cannot name it, and [`Resolvers::with`] is how a caller that has both
//! puts them together. That is a property of the dependency order rather than a
//! preference: the alternative moves the snapshot format into the graph crate,
//! and Q19 rules that the shape of a snapshot is a property of its resolver.

use crate::comments::Syntax;
use headwater_census::walk::{Corpus, Entry, EntryKind, Exclusion};
use headwater_meta::pattern::Pattern;
use headwater_resolve::roots::{self, Fault, Named};
use std::borrow::Cow;
use std::cell::{OnceCell, RefCell};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::rc::Rc;

/// What a resolver made of one anchor string.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Binding {
    Resolved {
        /// The normalized string. Two spellings of one target normalize to one
        /// value, and that value is the node's identity.
        normalized: String,
        /// The tree entries this one anchor string matched, sorted and with no
        /// duplicate, and never empty for a binding this variant carries.
        ///
        /// [HW-DR-0074](../../../../docs/decisions/0074-a-code-path-anchor-is-a-pattern-over-the-tree-and-it-binds-when-the-pattern-matches-at-least-one-entry.md):
        /// a value with no wildcard names one entry, itself, so this is
        /// `vec![normalized.clone()]` there. A pattern with a wildcard names
        /// however many entries the tree holds under it, excluding an entry a
        /// corpus exclusion claims. `headwater explain` reads this for the
        /// count a reader is owed, and [`crate::edges::Target::resolution`]
        /// renders it into a cache key, so a file added or removed under a
        /// governed subtree is a different key
        /// ([HW-OBL-0117](../../../../docs/obligations/0117-a-cached-verdict-about-an-anchor-survives-the-change-that-falsifies-it.md)).
        matched: Vec<String>,
        /// Set when the target lies under a path the corpus declared is not
        /// corpus content. The anchor still resolves: the file is there, and a
        /// `governs` edge over it is the thing write-time impact detection
        /// reads. What the note carries is the exclusion that claims it, so
        /// that a reader is not told a document governs something the corpus
        /// has said it does not hold.
        excluded_by: Option<String>,
        /// What the resolver's source says the target is at now, and `None`
        /// where the resolver has no such notion.
        ///
        /// Three resolvers have one. A committed snapshot pins an identity and
        /// a revision for every item in it, so its answer carries both. A
        /// pinned corpus export answers with the digest of the export's bytes,
        /// so every edge into it moves when the harvest moves.
        /// [`SourceTree`] answers with [`tree_revision`]: a digest of the
        /// bytes of every regular file the anchor matched, keyed by path. That is
        /// not a commit, and it is not meant to be one. A working tree is at
        /// no commit this engine can name without a version-control call,
        /// which the check layer rules out, but its bytes are what a
        /// governing document was written against, and a digest of them is a
        /// value the tree itself states (#952). A literal that names a
        /// directory answers `None`, and so does a match that holds no
        /// regular file, such as one named pipe (#1269): see
        /// [`tree_revision`]. Every other resolver answers `None`.
        ///
        /// Two components read it. `headwater_check::suspect` compares it
        /// against the `verified_revision` recorded on the edge, which is the
        /// drift report [distribution and federation](../../../../docs/spec/distribution-and-federation.md#upstream-awareness)
        /// asks for per edge, and which a `governs` edge now receives as
        /// well. And `Target::resolution` renders it into the
        /// cache key of every edge instance, so a verdict about an edge cannot
        /// outlive the advance that falsifies it
        /// ([#160](https://github.com/headwater-ai/headwater/issues/160)).
        revision: Revision,
    },
    /// A defect, and the message says which one.
    Unresolved(String),
    /// The source that owns the target withheld it under a declared export
    /// filter. Somebody's declared decision, and never a defect.
    Withheld { profile: String },
}

/// What a resolver says a target is at now, read on first use and never
/// before.
///
/// [`SourceTree`] answers with [`tree_revision`], which reads and digests the
/// bytes of every regular file an anchor matched. Two readers want that value: the
/// suspect rule and the cache key of `headwater check`, which read it for
/// every edge, and `headwater route`, which reads it only for the governing
/// edges of the anchors its task names. When every binding digested its bytes
/// at load, route paid for every governed file on every call, 0.16 s of CPU
/// against 0.06 s before on this repository (#1160). So a binding carries the
/// paths and the base, and the first reader computes the digest once for
/// every clone of the value.
///
/// Its `Debug` and its equality are those of the `Option<String>` it stands
/// for, so [`crate::edges::Target::resolution`] writes the same cache key it
/// wrote when the digest was computed at load. The exceptions are the tree
/// revisions with no value whose entries hold no directory. The suspect rule
/// reports a directory literal, reports an edge whose entries are all named
/// pipes, sockets or devices (#1333), and passes an edge with an unreadable
/// file or an entry that went away. So the key states which of the three it
/// is. A directory keeps the key `None`. A set of pipes, sockets or devices
/// has the `Debug` `NoRegularFile`, and every other such revision has
/// `NoDigest`. A verdict cached over one of them therefore does not answer for
/// another that took its name (#1269, #1333).
#[derive(Clone)]
pub struct Revision(std::sync::Arc<RevisionCell>);

struct RevisionCell {
    value: std::sync::OnceLock<Option<String>>,
    /// The value an engine before #2277 wrote for the same bytes, with each
    /// file hashed as it stands rather than in LF form, and `None` where it is
    /// the same string as `value`. See [`Revision::legacy`].
    legacy: std::sync::OnceLock<Option<String>>,
    /// The tree and the entries to digest, where the value is not known yet.
    tree: Option<(PathBuf, Vec<String>)>,
    /// The region of the one entry in `tree` that the value covers, where the
    /// anchor named one ([HW-DR-0126](../../../../docs/decisions/0126-a-governs-edge-can-end-at-a-region-of-a-file-that-the-engine-s-own-headwater-region-markers-bound.md)).
    /// The value is then [`region_revision`] and not [`tree_revision`].
    region: Option<String>,
    /// The file digests of the resolver that made this value, shared with
    /// every other value it made. See [`FileDigests`].
    digested: FileDigests,
}

/// The digest of each file one resolver has read, keyed by its path under the
/// resolver's base, and `None` for a file that could not be read.
///
/// A file that many anchors govern is read and digested once per resolver
/// rather than once per anchor. Until #1450 each [`Revision`] read its own
/// entries, and over this repository a warm `headwater check` read 37 MB to
/// digest 8.5 MB of distinct files, which was 86 ms of a 150 ms run past
/// Phase A. The map lives as long as the resolver and the values it made, the
/// lifetime of [`SourceTree`]'s own walk cache, so a fresh process still reads
/// fresh bytes. Within one resolver, a file has one digest, which is the
/// statement a graph built once already makes about every document it read.
#[derive(Clone, Debug, Default)]
///
/// Each entry holds [`headwater_hash::content_digest`] of the file, and the
/// raw digest of its bytes where that differs, which is a text file that holds
/// a `\r\n` (#2277). Both come from one read.
pub(crate) struct FileDigests(
    std::sync::Arc<std::sync::Mutex<HashMap<String, Option<FileDigest>>>>,
);

/// The content digest of one file, and its raw digest where that differs.
#[derive(Clone, Debug)]
struct FileDigest {
    content: String,
    raw: Option<String>,
}

impl FileDigests {
    /// The content digest of `path` under `base`, read now unless this map
    /// already holds it, or `None` where the file cannot be read.
    fn of(&self, base: &Path, path: &str) -> Option<String> {
        self.read(base, path).map(|digest| digest.content)
    }

    /// The raw digest of the bytes of `path` under `base`, the form an engine
    /// before #2277 recorded.
    fn raw_of(&self, base: &Path, path: &str) -> Option<String> {
        self.read(base, path)
            .map(|digest| digest.raw.unwrap_or(digest.content))
    }

    /// Whether `path` reads and its raw digest differs from its content digest.
    fn folded(&self, base: &Path, path: &str) -> bool {
        self.read(base, path)
            .is_some_and(|digest| digest.raw.is_some())
    }

    fn read(&self, base: &Path, path: &str) -> Option<FileDigest> {
        // A poisoned lock is a panic elsewhere in this process, and a read
        // from disk is always a correct answer, so it reads rather than fails.
        if let Ok(known) = self.0.lock() {
            if let Some(digest) = known.get(path) {
                return digest.clone();
            }
        }
        let digest = std::fs::read(base.join(path)).ok().map(|bytes| {
            let content = headwater_hash::content(&bytes);
            let raw = matches!(content, std::borrow::Cow::Owned(_))
                .then(|| headwater_hash::digest(&bytes));
            FileDigest {
                content: headwater_hash::digest(&content),
                raw,
            }
        });
        if let Ok(mut known) = self.0.lock() {
            known.insert(path.to_owned(), digest.clone());
        }
        digest
    }
}

impl Revision {
    /// A value the resolver already holds, such as a snapshot's pinned
    /// revision, or `None` where it has no such notion.
    pub fn known(value: Option<String>) -> Self {
        let cell = std::sync::OnceLock::new();
        let _ = cell.set(value);
        Self(std::sync::Arc::new(RevisionCell {
            value: cell,
            legacy: std::sync::OnceLock::new(),
            tree: None,
            region: None,
            digested: FileDigests::default(),
        }))
    }

    /// The [`tree_revision`] of `matched` under `base`, computed when it is
    /// first read.
    pub fn of_tree(base: &Path, matched: &[String]) -> Self {
        Self::of_tree_in(base, matched, &FileDigests::default())
    }

    /// [`Self::of_tree`], reading each file through `digested`, which the
    /// resolver shares between every value it makes.
    pub(crate) fn of_tree_in(base: &Path, matched: &[String], digested: &FileDigests) -> Self {
        Self(std::sync::Arc::new(RevisionCell {
            value: std::sync::OnceLock::new(),
            legacy: std::sync::OnceLock::new(),
            tree: Some((base.to_path_buf(), matched.to_vec())),
            region: None,
            digested: digested.clone(),
        }))
    }

    /// The [`region_revision`] of region `name` of the file `path` under
    /// `base`, computed when it is first read, as [`Self::of_tree`] is. The
    /// entry is `path`, so every reader of the entries reads the file.
    pub fn of_region(base: &Path, path: &str, name: &str) -> Self {
        Self(std::sync::Arc::new(RevisionCell {
            value: std::sync::OnceLock::new(),
            legacy: std::sync::OnceLock::new(),
            tree: Some((base.to_path_buf(), vec![path.to_string()])),
            region: Some(name.to_string()),
            digested: FileDigests::default(),
        }))
    }

    /// The directory, the entries under it and the region name of a tree
    /// revision: what its value digests. `None` for a revision the resolver
    /// already held, which has no bytes on this tree to read.
    ///
    /// `headwater sweep report` reads it to locate a reading's `code` excerpt
    /// in the bytes that the edge's own target covers, and in no other file
    /// (#2021).
    pub fn entries(&self) -> Option<(&Path, &[String], Option<&str>)> {
        let (base, matched) = self.0.tree.as_ref()?;
        Some((base.as_path(), matched.as_slice(), self.0.region.as_deref()))
    }

    /// The value, computed now if nothing has read it yet.
    pub fn get(&self) -> Option<&str> {
        self.value().as_deref()
    }

    /// The value an engine before #2277 wrote over the same bytes, where it
    /// differs from [`Self::get`]: each text file hashed with its `\r\n` kept
    /// rather than in LF form. `None` where no file the value covers holds a
    /// `\r\n`, so an LF tree computes nothing more.
    ///
    /// It is the one place the read-compatibly rule of the 2026-12-04 ruling
    /// reads for a `governs` stamp: a recorded digest that equals it is the
    /// legacy digest of today's bytes, and it passes at `Info`.
    pub fn legacy(&self) -> Option<&str> {
        self.0
            .legacy
            .get_or_init(|| {
                let (base, matched) = self.0.tree.as_ref()?;
                let legacy = match &self.0.region {
                    Some(name) => match matched.as_slice() {
                        [path] => region_revision_raw(base, path, name),
                        _ => None,
                    },
                    None => {
                        // Only a regular file is read: a named pipe with no
                        // writer blocks its reader for ever (#1269).
                        if !matched.iter().any(|path| {
                            std::fs::metadata(base.join(path)).is_ok_and(|kind| kind.is_file())
                                && self.0.digested.folded(base, path)
                        }) {
                            return None;
                        }
                        tree_revision_in(base, matched, |path| self.0.digested.raw_of(base, path))
                    }
                };
                legacy.filter(|legacy| self.value().as_deref() != Some(legacy.as_str()))
            })
            .as_deref()
    }

    /// Whether this is a tree revision over entries of which at least one is
    /// a directory, following a symlink. A directory is one shape
    /// [`tree_revision`] gives no value. Others are a set of entries none of
    /// which is a regular file, such as one named pipe, and an entry that is
    /// gone or cannot be read (#1269). A rule that tells an author to write
    /// `/**` after a path asks this first, because that remedy is wrong for
    /// all of those. `false` for a revision the resolver already held.
    pub fn names_a_directory(&self) -> bool {
        match &self.0.tree {
            Some((base, matched)) => matched.iter().any(|path| base.join(path).is_dir()),
            None => false,
        }
    }

    /// Whether this is a tree revision over at least one entry, every one of
    /// which is there and is neither a regular file nor a directory, following
    /// a symlink: a named pipe, a socket or a device. [`tree_revision`] opens
    /// none of them, so it gives such a set no value, and an edge over it can
    /// never go suspect. The suspect rule reports that edge rather than
    /// passing it (#1333). An entry that is gone or cannot be read is not
    /// such an entry, so a set that holds one answers `false`. `false` for a
    /// revision the resolver already held.
    pub fn names_no_regular_file(&self) -> bool {
        match &self.0.tree {
            Some((base, matched)) => {
                !matched.is_empty()
                    && matched.iter().all(|path| {
                        std::fs::metadata(base.join(path))
                            .is_ok_and(|kind| !kind.is_dir() && !kind.is_file())
                    })
            }
            None => false,
        }
    }

    /// How many distinct entries of a tree revision are regular files,
    /// following a symlink: the entries [`tree_revision`] digests. A pattern
    /// that matched a named pipe beside a file counts the file alone, so a
    /// report of what the digest covers states the set it covers (#1333).
    /// `None` for a revision the resolver already held.
    pub fn covered(&self) -> Option<usize> {
        let (base, matched) = self.0.tree.as_ref()?;
        let mut sorted: Vec<&String> = matched.iter().collect();
        sorted.sort();
        sorted.dedup();
        Some(
            sorted
                .into_iter()
                .filter(|path| std::fs::metadata(base.join(path)).is_ok_and(|kind| kind.is_file()))
                .count(),
        )
    }

    /// Whether this is a tree revision with no value, no directory among its
    /// entries, and not every entry a named pipe, a socket or a device: the
    /// shape whose `Debug` is `NoDigest`. With [`Self::names_no_regular_file`]
    /// the key states exactly the facts [`Self::names_a_directory`] and that
    /// method give a rule.
    fn no_digest(&self) -> bool {
        self.0.tree.is_some()
            && self.value().is_none()
            && !self.names_a_directory()
            && !self.names_no_regular_file()
    }

    fn value(&self) -> &Option<String> {
        self.0
            .value
            .get_or_init(|| match (&self.0.tree, &self.0.region) {
                (Some((base, matched)), Some(name)) => match matched.as_slice() {
                    [path] => region_revision(base, path, name),
                    _ => None,
                },
                (Some((base, matched)), None) => {
                    tree_revision_in(base, matched, |path| self.0.digested.of(base, path))
                }
                (None, _) => None,
            })
    }
}

impl From<Option<String>> for Revision {
    fn from(value: Option<String>) -> Self {
        Self::known(value)
    }
}

impl std::fmt::Debug for Revision {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.no_digest() {
            return f.write_str("NoDigest");
        }
        if self.names_no_regular_file() {
            return f.write_str("NoRegularFile");
        }
        std::fmt::Debug::fmt(self.value(), f)?;
        // The legacy value is written only where it differs, so no cache key
        // over an LF tree moves, and a file that turns from CRLF to LF with no
        // change of content does not keep a verdict cached over the old form.
        match self.legacy() {
            Some(legacy) => write!(f, " legacy {legacy:?}"),
            None => Ok(()),
        }
    }
}

impl PartialEq for Revision {
    fn eq(&self, other: &Self) -> bool {
        self.value() == other.value()
            && self.legacy() == other.legacy()
            && self.no_digest() == other.no_digest()
            && self.names_no_regular_file() == other.names_no_regular_file()
    }
}

impl Eq for Revision {}

/// The single component that owns identity for one anchor type.
pub trait Resolver {
    /// The name an anchor kind names it by.
    fn name(&self) -> &str;

    /// Normalize the string, then bind it.
    fn resolve(&self, raw: &str) -> Binding;

    /// Bind the string for an edge that `asserter`, a document identifier,
    /// declares. Every production binding goes through this method. A
    /// resolver whose verdict does not depend on who asserts the edge keeps
    /// the default, which is [`Resolver::resolve`]. [`CommentScan`] does not:
    /// its verdict is whether the target cites the asserter (#967).
    fn resolve_for(&self, raw: &str, asserter: &str) -> Binding {
        let _ = asserter;
        self.resolve(raw)
    }

    /// Bind the string for an edge of a relation of the `governance` family,
    /// the one family that can state a pattern for the consumers of the corpus
    /// ([HW-DR-0210](../../../../docs/decisions/0210-a-governs-pattern-that-opens-with-consumer-is-for-the-consumers-of-the-corpus-and-can-match-nothing-here.md)).
    /// [`SourceTree`] reads a [`CONSUMER`] target here and refuses it
    /// everywhere else. Every other resolver keeps the default, which is
    /// [`Resolver::resolve_for`].
    fn resolve_governed(&self, raw: &str, asserter: &str) -> Binding {
        self.resolve_for(raw, asserter)
    }

    /// Bind the string as [`Resolver::resolve_for`] would once the target
    /// carries whatever mark of the asserter the resolver reads, and refuse
    /// for every other reason in the resolver's own words. A resolver that
    /// reads no such mark keeps the default, which is `resolve_for` itself.
    ///
    /// `headwater new` asks this of a document it is about to mint, which no
    /// file can cite yet, so that the verb writes an edge the check will bind
    /// once the citation is there, and refuses one it never will (#1560).
    fn resolve_once_cited(&self, raw: &str, asserter: &str) -> Binding {
        self.resolve_for(raw, asserter)
    }

    /// Whether a string is one this resolver's source can mint, whether or
    /// not the source holds it. A pinned export that states its identifier
    /// schemes answers from them (#2221), and every other resolver keeps the
    /// default. `crate::edges::bind` asks it of a string this resolver did not
    /// resolve: where the answer is yes the string is this source's, so the
    /// miss is reported against it and no other anchor kind of the relation
    /// binds the string.
    fn spells(&self, raw: &str) -> bool {
        let _ = raw;
        false
    }

    /// The revision of a set of entries this resolver matched, and `None`
    /// where it has no such notion.
    ///
    /// A list anchor holds several patterns and one edge, so its revision is
    /// one value over the union of what every member matched rather than any
    /// one member's. `crate::edges` asks this for the union. The default is
    /// `None`, because a snapshot names one item at one revision and a list is
    /// admitted only where the resolver is `source-tree`.
    fn revision_of(&self, matched: &[String]) -> Revision {
        let _ = matched;
        Revision::known(None)
    }

    /// Whether a normalized literal names a directory rather than a file. A
    /// scope counts files, so [`crate::scope::Scope`] refuses a literal that
    /// names a directory, and an empty directory has nothing under it for a
    /// walk to find. A resolver whose store holds no directories keeps the
    /// default.
    fn names_directory(&self, normalized: &str) -> bool {
        let _ = normalized;
        false
    }

    /// The path a normalized literal reaches once every symlink on it is
    /// followed, relative to the store and joined with `/`, and `None` where
    /// the entry does not exist, where its real path leaves the store, or
    /// where the resolver has no such notion.
    ///
    /// [`normalize`] stays lexical, so two strings never become one node for
    /// a reason the corpus does not state. This is a separate lookup, and one
    /// comparison alone reads it: whether a path under a relation that admits
    /// a document reaches a typed document by a second name (#1417).
    fn real_path(&self, normalized: &str) -> Option<String> {
        let _ = normalized;
        None
    }

    /// Whether a regular file stands at the normalized path, with every
    /// symbolic link followed. The default is no, for a resolver that reads no
    /// tree.
    fn is_file(&self, normalized: &str) -> bool {
        let _ = normalized;
        false
    }

    /// Each minted identifier that each of `files` cites, as one
    /// `(identifier, file)` pair, for a resolver that reads a citation from
    /// inside a file. The default is empty, because no other resolver reads
    /// one.
    ///
    /// [`crate::Graph::build`] asks this of the files a citation scope walks
    /// ([HW-DR-0122](../../../../docs/decisions/0122-comment-scan-reads-a-citation-in-the-comment-syntax-of-its-file-and-a-test-site-scope-says-where-to-look.md)),
    /// and `relation.citation.undeclared` reports each pair that no edge
    /// asserts.
    fn citations(&self, files: &[String]) -> Vec<(String, String)> {
        let _ = files;
        Vec::new()
    }
}

/// Every resolver a run has, by name.
#[derive(Default)]
pub struct Resolvers {
    entries: Vec<Box<dyn Resolver>>,
}

impl Resolvers {
    pub fn new(entries: Vec<Box<dyn Resolver>>) -> Self {
        Self { entries }
    }

    /// The resolvers a run over a repository has today: the source tree, and
    /// nothing else. Every other anchor kind the taxonomy declares reports that
    /// no resolver claims it, which is the finding [the taxonomy model](../../../../docs/spec/taxonomy-model.md) asks for.
    pub fn over(corpus: &Corpus) -> Self {
        Self::new(vec![Box::new(SourceTree::over(corpus))])
    }

    /// Add one resolver that this crate cannot build, and refuse a second of
    /// one name.
    ///
    /// [The taxonomy model](../../../../docs/spec/taxonomy-model.md) rules that "every anchor kind names exactly one resolver, and no
    /// two anchor kinds claim the same resolver namespace". Two entries of one
    /// name would leave [`Resolvers::get`] answering with whichever was pushed
    /// first, so one of the two would own an identity in silence. That is the
    /// same failure the module comment opens with, one level up, so it is a
    /// refusal the caller has to handle rather than a value this returns.
    pub fn with(mut self, resolver: Box<dyn Resolver>) -> Result<Self, String> {
        if let Some(held) = self.get(resolver.name()) {
            return Err(format!(
                "two resolvers are both named `{}`, and exactly one component owns each anchor \
                 identity",
                held.name()
            ));
        }
        self.entries.push(resolver);
        Ok(self)
    }

    pub fn get(&self, name: &str) -> Option<&dyn Resolver> {
        self.entries
            .iter()
            .find(|resolver| resolver.name() == name)
            .map(|resolver| resolver.as_ref())
    }
}

impl std::fmt::Debug for Resolvers {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let names: Vec<&str> = self.entries.iter().map(|entry| entry.name()).collect();
        f.debug_struct("Resolvers")
            .field("entries", &names)
            .finish()
    }
}

/// The `source-tree` resolver: a path in the repository that holds the corpus.
#[derive(Clone, Debug)]
pub struct SourceTree {
    base: PathBuf,
    /// The corpus exclusions, so that a hit inside one says so.
    exclusions: Vec<Exclusion>,
    /// Every subtree this resolver has already walked in this run, keyed by
    /// the literal prefix a wildcard pattern rooted the walk at.
    ///
    /// [HW-DR-0074](../../../../docs/decisions/0074-a-code-path-anchor-is-a-pattern-over-the-tree-and-it-binds-when-the-pattern-matches-at-least-one-entry.md):
    /// "the resolver reads the tree once, not once per edge." Two edges whose
    /// patterns share a prefix, or one prefix a list anchor names twice, walk
    /// the filesystem once between them. The cache is scoped to this
    /// resolver's own lifetime — one `headwater check` process builds one
    /// [`Resolvers`] and so one `SourceTree` — and it never crosses a run.
    /// That is the cache `.headwater/cache/checks` answers for
    /// ([HW-OBL-0117](../../../../docs/obligations/0117-a-cached-verdict-about-an-anchor-survives-the-change-that-falsifies-it.md)),
    /// and this one does not touch it: a fresh process still reads a fresh
    /// tree, because it builds a fresh `SourceTree`.
    walked: RefCell<HashMap<String, Rc<[Entry]>>>,
    /// The files git tracks under `base`, read the first time a pattern that
    /// opens with `**/` resolves, and never where no such pattern is written.
    /// `Some(None)` records that git gave no list, so a second such pattern
    /// does not run git again. Scoped to this resolver, as `walked` is.
    tracked: OnceCell<Option<Rc<[String]>>>,
    /// The digest of every file a revision of this resolver has read, on the
    /// same terms as `walked`: one read of a file per resolver, never across
    /// a run. See [`FileDigests`].
    digested: FileDigests,
    /// The corpus roots, relative to `base`, which a target that opens with
    /// `{root}` is read from ([`fill_root`]). Empty for a resolver that was
    /// built over no corpus declaration, where `{root}` is left as written.
    roots: Vec<String>,
    /// The identifier of each of `roots`, in that order, which a target that
    /// opens with `{root:<id>}` names, and empty where they have none.
    root_ids: Vec<String>,
}

impl SourceTree {
    pub fn over(corpus: &Corpus) -> Self {
        let mut tree = Self::at(corpus.base.clone(), corpus.exclusions.clone());
        tree.roots = corpus.roots.clone();
        tree.root_ids = corpus.root_ids.clone();
        tree
    }

    /// A resolver over `base` with `exclusions`, that has read nothing yet.
    fn at(base: PathBuf, exclusions: Vec<Exclusion>) -> Self {
        Self {
            base,
            exclusions,
            roots: Vec::new(),
            root_ids: Vec::new(),
            walked: RefCell::new(HashMap::new()),
            tracked: OnceCell::new(),
            digested: FileDigests::default(),
        }
    }

    /// Bind region `name` of the literal path `path`, which
    /// [`normalize`] already wrote
    /// ([HW-DR-0126](../../../../docs/decisions/0126-a-governs-edge-can-end-at-a-region-of-a-file-that-the-engine-s-own-headwater-region-markers-bound.md)).
    ///
    /// The identity is `<path>#<name>`, so a region is a node apart from the
    /// file and from every other region of it. The one matched entry is the
    /// file, so a query about the path reaches the edge. The file is read
    /// here, because whether the region is there and well formed is the
    /// question of whether the anchor resolves. The digest is still read on
    /// first use, as every revision of this resolver is.
    fn resolve_region(&self, path: &str, name: &str) -> Binding {
        if !Pattern::new(path).is_literal() {
            return Binding::Unresolved(format!(
                "`{path}#{name}` names region `{name}` on a pattern, and a region goes on a \
                 literal path only"
            ));
        }
        let at = self.base.join(path);
        let Ok(kind) = std::fs::metadata(&at) else {
            return Binding::Unresolved(format!("no `{path}` in the source tree"));
        };
        if !kind.is_file() {
            return Binding::Unresolved(format!(
                "`{path}` is not a regular file, and only a regular file holds region `{name}`"
            ));
        }
        let bytes = match std::fs::read(&at) {
            Ok(bytes) => bytes,
            Err(error) => {
                return Binding::Unresolved(format!("`{path}` did not read: {error}"));
            }
        };
        if let Err(why) = region_of(&bytes, path, name) {
            return Binding::Unresolved(why);
        }
        let excluded_by = self
            .exclusions
            .iter()
            .find(|exclusion| exclusion.pattern.matches(path))
            .map(|exclusion| exclusion.pattern.source().to_string());
        Binding::Resolved {
            normalized: region_identity(path, name),
            matched: vec![path.to_string()],
            excluded_by,
            revision: Revision::of_region(&self.base, path, name),
        }
    }

    /// Bind a pattern that opens with `**/` over the files git tracks under
    /// `base` (HW-DR-0074, #2461).
    ///
    /// git runs once for this resolver, the first time such a pattern
    /// resolves. A tracked path counts when the work tree holds it as a file
    /// or a symlink, which drops a path the work tree deleted, a
    /// sparse-checkout entry and a submodule, and when no corpus exclusion
    /// matches it, the test the walk applies to each entry. An untracked file
    /// is not a match until it is staged. Where git gives no list, the
    /// pattern does not bind, and nothing falls back to a walk, because a
    /// walk is the cost HW-DR-0074 refuses and its answer would differ from
    /// the answer in CI.
    ///
    /// Where `consumer` is set, no match and no git list each bind nothing
    /// rather than fail: see [`unmatched`].
    fn resolve_tracked(&self, pattern: &Pattern, normalized: String, consumer: bool) -> Binding {
        let tracked = self
            .tracked
            .get_or_init(|| headwater_vcs::tracked(&self.base).map(Rc::from));
        let Some(tracked) = tracked else {
            let why = format!(
                "`{normalized}` opens with `**/`, which is read over the files git tracks, \
                 and `{}` is in no git work tree, or git did not run",
                self.base.display()
            );
            return unmatched(normalized, consumer, why);
        };
        let mut matched: Vec<String> = tracked
            .iter()
            .filter(|path| pattern.matches(path))
            .filter(|path| {
                !self
                    .exclusions
                    .iter()
                    .any(|exclusion| exclusion.pattern.matches(path))
            })
            .filter(|path| {
                std::fs::symlink_metadata(self.base.join(path.as_str()))
                    .is_ok_and(|metadata| metadata.is_file() || metadata.is_symlink())
            })
            .cloned()
            .collect();
        matched.sort();
        matched.dedup();

        if matched.is_empty() {
            let why = format!("no file git tracks matches `{normalized}`");
            return unmatched(normalized, consumer, why);
        }

        Binding::Resolved {
            normalized,
            excluded_by: None,
            revision: Revision::of_tree_in(&self.base, &matched, &self.digested),
            matched,
        }
    }
}

impl Resolver for SourceTree {
    fn name(&self) -> &str {
        "source-tree"
    }

    fn names_directory(&self, normalized: &str) -> bool {
        self.base.join(normalized).is_dir()
    }

    fn real_path(&self, normalized: &str) -> Option<String> {
        let base = std::fs::canonicalize(&self.base).ok()?;
        let real = std::fs::canonicalize(self.base.join(normalized)).ok()?;
        let inside = real.strip_prefix(&base).ok()?;
        let parts: Option<Vec<&str>> = inside
            .components()
            .map(|component| component.as_os_str().to_str())
            .collect();
        Some(parts?.join("/"))
    }

    fn is_file(&self, normalized: &str) -> bool {
        self.base.join(normalized).is_file()
    }

    fn resolve(&self, raw: &str) -> Binding {
        self.read(raw, false)
    }

    fn resolve_governed(&self, raw: &str, _asserter: &str) -> Binding {
        self.read(raw, true)
    }

    fn revision_of(&self, matched: &[String]) -> Revision {
        Revision::of_tree_in(&self.base, matched, &self.digested)
    }
}

/// What a pattern that reached no entry binds to. A pattern for the consumers
/// of the corpus is bound with zero entries and no digest, because the digest
/// of an empty set is a value, and an edge that took it as a stamp would go
/// suspect when the first file appears. Every other pattern is unresolved.
fn unmatched(normalized: String, consumer: bool, why: String) -> Binding {
    match consumer {
        true => Binding::Resolved {
            normalized,
            matched: Vec::new(),
            excluded_by: None,
            revision: Revision::known(None),
        },
        false => Binding::Unresolved(why),
    }
}

impl SourceTree {
    /// Bind a target. `governed` is whether the relation that holds it can
    /// state a pattern for the consumers of the corpus.
    fn read(&self, raw: &str, governed: bool) -> Binding {
        let roots = Named {
            paths: &self.roots,
            ids: &self.root_ids,
        };
        let (raw, consumer) = match fill_target(raw, roots) {
            Ok((_, true)) if !governed => {
                return Binding::Unresolved(format!(
                    "`{}` is a pattern for the consumers of this corpus, and only a relation of \
                     the `governance` family holds one. Name an entry of this source tree",
                    raw.trim()
                ))
            }
            Ok(filled) => filled,
            Err(why) => return Binding::Unresolved(why),
        };
        let normalized = match normalize(&raw) {
            Ok(normalized) => normalized,
            Err(why) => return Binding::Unresolved(why),
        };
        if let (path, Some(name)) = split_region(&normalized) {
            return self.resolve_region(path, name);
        }

        let pattern = Pattern::new(&normalized);
        if pattern.is_literal() {
            // Unchanged from before a pattern language reached this resolver:
            // one `exists` call, and the one entry this value names is itself.
            //
            // This is also the one case where an excluded target still
            // resolves rather than counting as no match. The two branches
            // answer two different questions. This one already confirmed the
            // target *exists* — `exists()` just returned true — so it reports
            // what the corpus says about that real file, which is metadata
            // ("declared not to be content") and never a reason to call the
            // edge broken: `excluded_by` carries the note, and a document
            // that governs an excluded file keeps governing it, which is the
            // behavior every edge onto one already had before this ruling and
            // HW-DR-0074's Decision section keeps ("every edge this corpus
            // declares keeps the meaning it has"). The wildcard branch below
            // is answering a coverage question instead — does *some* real,
            // included entry back this claim at all — and there "an entry the
            // corpus excludes is not a match" is exactly the rule HW-DR-0074
            // states, because a set with only excluded entries in it is the
            // stale, over-broad claim `relation.target.unresolved` exists to
            // raise. Changing this branch to match that rule would break a
            // value with no wildcard resolving "exactly as it does on
            // `origin/main` today", which the issue's Done-when requires.
            if !self.base.join(&normalized).exists() {
                let why = format!("no `{normalized}` in the source tree");
                return unmatched(normalized, consumer, why);
            }

            let excluded_by = self
                .exclusions
                .iter()
                .find(|exclusion| exclusion.pattern.matches(&normalized))
                .map(|exclusion| exclusion.pattern.source().to_string());

            let matched = vec![normalized.clone()];
            return Binding::Resolved {
                revision: Revision::of_tree_in(&self.base, &matched, &self.digested),
                matched,
                normalized,
                excluded_by,
            };
        }

        // A pattern with a wildcard: search the one subtree no path it admits
        // can lie outside of, and keep every non-excluded entry it matches.
        let prefix = pattern.literal_prefix();
        if prefix.is_empty() {
            // HW-DR-0074: a pattern that opens with `**/` and names at least
            // one segment after it is read over the files git tracks, and
            // never by a walk of the whole tree (#2461).
            if normalized
                .strip_prefix("**/")
                .is_some_and(|rest| !rest.is_empty())
            {
                return self.resolve_tracked(&pattern, normalized, consumer);
            }
            // Every other pattern that opens with `**` or `*` fixes no leading
            // segment, so the one subtree "no path it admits can lie outside
            // of" is the whole tree this resolver was given, and a walk with
            // no root also has no way to write a relative path for what it
            // finds: `headwater_census::walk`'s `descend` starts one level of
            // recursion in with an empty `prefix` and unconditionally writes
            // `{prefix}/{name}`, which is `/name` rather than `name` for every
            // entry at the top of that walk. Refused rather than fixed with a
            // leading-separator strip, because the cost this shape pays even
            // fixed is a walk of everything under the repository root, `.git`
            // and every `target/` included. `**/` alone escapes it, because
            // git lists the tracked files without a walk.
            //
            // A bare `**` or `*` asks for every file, so the message names the
            // form that gives it (#2556). A longer pattern asks for less, and
            // `**/*` is not what its author means.
            let every_file = match normalized.as_str() {
                "**" | "*" => "`**/*` to match every file git tracks, or ",
                _ => "",
            };
            return Binding::Unresolved(format!(
                "`{normalized}` opens with a wildcard, and no literal segment bounds the search; \
                 write {every_file}a literal directory before the first `*` or `**`"
            ));
        }
        // HW-DR-0074: "the resolver reads the tree once, not once per edge."
        // Two patterns that share a prefix — two edges, or two members of one
        // list — walk the filesystem once between them rather than once each.
        let entries = {
            let mut walked = self.walked.borrow_mut();
            match walked.get(&prefix) {
                Some(entries) => Rc::clone(entries),
                None => {
                    let scoped =
                        Corpus::new(self.base.clone(), &prefix).excluding(self.exclusions.clone());
                    let entries: Rc<[Entry]> = headwater_census::walk::walk(&scoped).into();
                    walked.insert(prefix.clone(), Rc::clone(&entries));
                    entries
                }
            }
        };
        let mut matched: Vec<String> = entries
            .iter()
            .filter(|entry: &&Entry| entry.excluded_by.is_none())
            .filter(|entry| {
                matches!(
                    entry.kind,
                    EntryKind::File | EntryKind::Special | EntryKind::Symlink { .. }
                )
            })
            .map(|entry| entry.path.clone())
            .filter(|path| pattern.matches(path))
            .collect();
        matched.sort();
        matched.dedup();

        if matched.is_empty() {
            let why = format!("no entry in the source tree matches `{normalized}`");
            return unmatched(normalized, consumer, why);
        }

        Binding::Resolved {
            normalized,
            excluded_by: None,
            revision: Revision::of_tree_in(&self.base, &matched, &self.digested),
            matched,
        }
    }
}

/// The digest of what a set of tree entries holds, read from their bytes.
///
/// Each entry is one line of a manifest: its path relative to `base`, a NUL,
/// and [`headwater_hash::content_digest`] of its bytes, which hashes a text
/// file in LF form and a file that holds a NUL byte for byte (#2277). The lines are sorted by path
/// and the manifest is digested once. So the value is a function of paths and
/// bytes and of nothing else. A modification time, an owner and a permission
/// bit reach no line, and no version-control call is made, which is the rule
/// `headwater_check::change` states for the check layer. A file added under a
/// governed pattern, or removed from it, changes the manifest, and so does one
/// changed byte of any entry.
///
/// Only a regular file reaches the manifest. A named pipe, a socket and a
/// device are left out and never opened, because opening a named pipe that
/// has no writer blocks the process forever, and a `check` that met one under
/// a `governs` edge never ended (#1269). The walk reports such an entry as
/// [`EntryKind::Special`], and a literal is bound without the walk, so this
/// reader refuses it too. A symlink is followed, so a link to a pipe is left out too. When every entry was left
/// out this way, the value is `None` rather than the digest of an empty
/// manifest, which would be a revision that can never change.
///
/// `None` also when any entry is a directory, is gone, or is a regular file
/// that cannot be read. A directory named by a literal is the one shape this
/// corpus declares where it happens (`.headwater/packages`), and an entry that
/// is gone went away between the walk and the read. A directory gets no digest on purpose: which entries under it a
/// document governs is the pattern language's to state, and a literal with no
/// wildcard names the directory and nothing under it
/// ([HW-OBL-0104](../../../../docs/obligations/0104-a-governs-edge-reaches-the-path-it-names-and-nothing.md)).
/// A digest over a walk of it would state a reach the author did not write.
/// The cost is that such an edge never ages, so the suspect rule reports a
/// directory literal at `Info` and names `**` after the directory as the
/// remedy, rather than passing it in silence.
pub fn tree_revision(base: &Path, matched: &[String]) -> Option<String> {
    let digested = FileDigests::default();
    tree_revision_in(base, matched, |path| digested.of(base, path))
}

/// [`tree_revision`], with the digest of each path in `given` taken from it
/// rather than from the bytes on disk, and every other entry read as
/// [`tree_revision`] reads it (#2100).
///
/// It is how a run rebuilds the value an edge had before a change: `given`
/// holds the digest of each touched file's prior version. A path in `given`
/// is still held to the same tests of what stands at it now, so a directory
/// or a pipe is treated alike by both, and the two values cannot disagree
/// about which entries a digest covers.
pub fn tree_revision_given(
    base: &Path,
    matched: &[String],
    given: &dyn Fn(&str) -> Option<String>,
) -> Option<String> {
    let digested = FileDigests::default();
    tree_revision_in(base, matched, |path| {
        given(path).or_else(|| digested.of(base, path))
    })
}

/// The digest of a manifest of `(path, digest)` pairs, which are sorted by
/// path with no path twice: one line per pair, the path, a NUL, the digest
/// and a newline, digested once.
///
/// [`tree_revision`] and [`tree_revision_given`] both end here, so a value
/// rebuilt from prior digests and a value read from the tree are one function
/// of their pairs (#2100).
pub fn manifest_digest<'a>(pairs: impl IntoIterator<Item = (&'a str, &'a str)>) -> String {
    let mut manifest = String::new();
    for (path, digest) in pairs {
        manifest.push_str(path);
        manifest.push('\0');
        manifest.push_str(digest);
        manifest.push('\n');
    }
    headwater_hash::digest(manifest.as_bytes())
}

/// [`tree_revision`], taking the digest of each regular file from `digest`.
fn tree_revision_in(
    base: &Path,
    matched: &[String],
    digest: impl Fn(&str) -> Option<String>,
) -> Option<String> {
    let mut sorted: Vec<&String> = matched.iter().collect();
    sorted.sort();
    sorted.dedup();
    let mut pairs: Vec<(&str, String)> = Vec::new();
    let mut skipped = false;
    for path in sorted {
        let at = base.join(path);
        let kind = std::fs::metadata(&at).ok()?;
        if kind.is_dir() {
            return None;
        }
        if !kind.is_file() {
            skipped = true;
            continue;
        }
        pairs.push((path.as_str(), digest(path)?));
    }
    if skipped && pairs.is_empty() {
        return None;
    }
    Some(manifest_digest(
        pairs.iter().map(|(path, digest)| (*path, digest.as_str())),
    ))
}

/// A `source-tree` target split into its path and the region it names, if
/// it names one
/// ([HW-DR-0126](../../../../docs/decisions/0126-a-governs-edge-can-end-at-a-region-of-a-file-that-the-engine-s-own-headwater-region-markers-bound.md)).
///
/// The grammar is stated here and nowhere else. A target whose text ends in
/// `#` and a region name names that region of the path before the `#`. A name
/// opens with an ASCII letter or digit and holds only ASCII letters, digits,
/// `_`, `.` and `-`, so it holds no `/`, and a `#` inside a directory name is
/// never read as a region. Any other `#` is a literal character of the path,
/// as it was before regions existed.
///
/// The resolver splits the [`normalize`]d text, and the graph splits the same
/// normalized identity, so the two cannot read one target two ways. The name
/// passes through [`normalize`] unchanged, because it holds no `/` and no
/// `\`. [`normalize`] itself does not split, because
/// `anchors.<kind>.scope` patterns read it and a region has no meaning there.
pub fn split_region(target: &str) -> (&str, Option<&str>) {
    match target.rsplit_once('#') {
        Some((path, name)) if !path.is_empty() && is_region_name(name) => (path, Some(name)),
        _ => (target, None),
    }
}

/// The identity of region `name` of `path`: the path, `#` and the name. It is
/// also the path of the one line of the region's manifest.
pub fn region_identity(path: &str, name: &str) -> String {
    format!("{path}#{name}")
}

/// Whether `name` is a region name. See [`split_region`].
pub fn is_region_name(name: &str) -> bool {
    let mut bytes = name.bytes();
    bytes
        .next()
        .is_some_and(|first| first.is_ascii_alphanumeric())
        && bytes.all(is_name_byte)
}

fn is_name_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'.' | b'-')
}

/// The token that opens a region, and the token that closes one.
const OPEN: &[u8] = b"headwater:region";
const CLOSE: &[u8] = b"headwater:endregion";

/// One marker the reader found: the index of its line, whether it opens or
/// closes, and the region name.
struct Marker<'a> {
    line: usize,
    opens: bool,
    name: &'a [u8],
}

/// Every region marker of `bytes`, in line order.
///
/// The reader is language-neutral. It splits the bytes on `\n` and loads no
/// comment syntax, so a marker is found in any file of any language, and a
/// file that is not UTF-8 is read as well. A marker is the token
/// `headwater:region` or `headwater:endregion`, then at least one space or
/// tab, then a region name, read to its last name byte. The token starts the
/// line, or follows a byte that is not an ASCII letter, a digit or `_`, so a
/// longer identifier that ends in the token is not a marker.
fn markers(bytes: &[u8]) -> Vec<Marker<'_>> {
    let mut found = Vec::new();
    for (line, text) in bytes.split(|byte| *byte == b'\n').enumerate() {
        let mut from = 0;
        while let Some(at) = find(&text[from..], b"headwater:") {
            let start = from + at;
            from = start + 1;
            let rest = &text[start..];
            let (opens, token) = if rest.starts_with(OPEN) {
                (true, OPEN)
            } else if rest.starts_with(CLOSE) {
                (false, CLOSE)
            } else {
                continue;
            };
            if start > 0 && (text[start - 1].is_ascii_alphanumeric() || text[start - 1] == b'_') {
                continue;
            }
            let after = &rest[token.len()..];
            let gap = after
                .iter()
                .take_while(|byte| matches!(byte, b' ' | b'\t'))
                .count();
            if gap == 0 {
                continue;
            }
            let tail = &after[gap..];
            if !tail.first().is_some_and(u8::is_ascii_alphanumeric) {
                continue;
            }
            let length = tail.iter().take_while(|byte| is_name_byte(**byte)).count();
            found.push(Marker {
                line,
                opens,
                name: &tail[..length],
            });
        }
    }
    found
}

/// Where `needle` first occurs in `haystack`.
fn find(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack
        .windows(needle.len())
        .position(|window| window == needle)
}

/// The bytes of region `name` of a file whose bytes are `bytes` and whose
/// path is `path`, or why the file holds no such region. `path` is only for
/// the message.
///
/// The region is the bytes after the newline of the line that opens it, up
/// to the start of the line that closes it. So neither marker line is part of
/// it, and an edit to the comment syntax of a marker line moves no digest.
/// Regions of different names may nest or overlap. One name opens once and
/// closes once, after it opens, or the file holds no region of that name.
pub fn region_of<'a>(bytes: &'a [u8], path: &str, name: &str) -> Result<&'a [u8], String> {
    region_range(bytes, path, name).map(|range| &bytes[range])
}

/// Where region `name` of `bytes` lies, as a byte range, or why the file holds
/// no such region. The range is the one [`region_of`] returns the bytes of, so
/// a writer that fills a region (HW-DR-0181) replaces exactly the bytes that a
/// reader of the region reads.
pub fn region_range(
    bytes: &[u8],
    path: &str,
    name: &str,
) -> Result<std::ops::Range<usize>, String> {
    let found = markers(bytes);
    let lines = |opens: bool| -> Vec<usize> {
        found
            .iter()
            .filter(|marker| marker.opens == opens && marker.name == name.as_bytes())
            .map(|marker| marker.line)
            .collect()
    };
    let (opens, closes) = (lines(true), lines(false));
    let (open, close) = match (opens.as_slice(), closes.as_slice()) {
        ([], []) => {
            return Err(format!(
                "`{path}` holds no region `{name}`: no line opens it with `headwater:region {name}`"
            ))
        }
        ([_, _, ..], _) => return Err(format!("region `{name}` of `{path}` opens twice")),
        (_, [_, _, ..]) => return Err(format!("region `{name}` of `{path}` closes twice")),
        ([_], []) => {
            return Err(format!(
                "region `{name}` of `{path}` opens and never closes: no line holds \
                 `headwater:endregion {name}`"
            ))
        }
        ([], [_]) => {
            return Err(format!(
                "region `{name}` of `{path}` closes, and no line opens it with \
                 `headwater:region {name}`"
            ))
        }
        ([open], [close]) => (*open, *close),
    };
    if close <= open {
        return Err(format!(
            "region `{name}` of `{path}` closes before it opens"
        ));
    }
    let start_of = |line: usize| -> usize {
        bytes
            .split(|byte| *byte == b'\n')
            .take(line)
            .map(|text| text.len() + 1)
            .sum()
    };
    Ok(start_of(open + 1)..start_of(close))
}

/// The name of every region that `bytes` holds well formed, in name order
/// and once each: what [`region_of`] would read without an error.
pub fn region_names(bytes: &[u8]) -> Vec<String> {
    let mut names: Vec<String> = markers(bytes)
        .into_iter()
        .filter(|marker| marker.opens)
        .filter_map(|marker| std::str::from_utf8(marker.name).ok().map(str::to_string))
        .collect();
    names.sort();
    names.dedup();
    names.retain(|name| region_of(bytes, "", name).is_ok());
    names
}

/// The digest of a region whose bytes have the digest `digest`: the
/// [`manifest_digest`] of the one line whose path is [`region_identity`].
///
/// [`region_revision`] reads the region from the tree and ends here, and so
/// does a run that rebuilds the value an edge had before a change from the
/// prior bytes, so the two are one function of their inputs.
pub fn region_manifest(path: &str, name: &str, digest: &str) -> String {
    manifest_digest([(region_identity(path, name).as_str(), digest)])
}

/// What region `name` of the file `path` under `base` holds now:
/// [`region_manifest`] over the digest of the region's bytes. `None` where the
/// path is not a regular file, does not read, or no longer holds the region
/// well formed.
///
/// A text file is put in LF form before the region is cut, and a file that
/// holds a NUL is cut as it stands, the rule [`headwater_hash::content`]
/// states (#2277).
pub fn region_revision(base: &Path, path: &str, name: &str) -> Option<String> {
    let bytes = region_file(base, path)?;
    let content = headwater_hash::content(&bytes);
    let region = region_of(&content, path, name).ok()?;
    Some(region_manifest(path, name, &headwater_hash::digest(region)))
}

/// [`region_revision`] over the bytes as they stand, the form an engine
/// before #2277 recorded, or `None` where the fold leaves the file as it is.
fn region_revision_raw(base: &Path, path: &str, name: &str) -> Option<String> {
    let bytes = region_file(base, path)?;
    if matches!(
        headwater_hash::content(&bytes),
        std::borrow::Cow::Borrowed(_)
    ) {
        return None;
    }
    let region = region_of(&bytes, path, name).ok()?;
    Some(region_manifest(path, name, &headwater_hash::digest(region)))
}

/// The bytes of the regular file `path` under `base`.
fn region_file(base: &Path, path: &str) -> Option<Vec<u8>> {
    let at = base.join(path);
    if !std::fs::metadata(&at).ok()?.is_file() {
        return None;
    }
    std::fs::read(&at).ok()
}

/// The `comment-scan` resolver: a path binds only where a comment inside it
/// cites the identifier of the document that asserts the edge, and that
/// identifier is minted.
///
/// [HW-DR-0073](../../../../docs/decisions/0073-a-verification-is-a-kind-and-its-identity-is-minted-rather-than-found-in-the-code-that-cites-it.md)
/// ruling 4: "A `comment-scan` resolver ships in the binary. The default
/// reads a pattern declared in the overlay, so the convention stays in
/// configuration and out of the engine." [`AnchorKind::pattern`](crate::declarations::AnchorKind::pattern)
/// is that declaration, and `engine/crates/cli/src/main.rs` is where a
/// corpus that declares no pattern for this resolver ends up with none
/// registered, because there is nothing there to build one from.
///
/// # It reads bytes, and that is the whole argument the amendment rests on
///
/// [`SourceTree::resolve`] calls `Path::exists` and never opens the file.
/// This resolver opens it, decides its comment syntax with
/// [`Syntax::of`] from the path and the first line, and calls
/// [`crate::comments::comment_text`] in that syntax on what it reads. A
/// shell script, a Python module or a YAML file comments with `#` and is read
/// through the `#` reader, and every other file is read through the `//` and
/// `/* */` reader (#2023). The `//` reader is the one primitive this file and
/// `headwater_check::fragment::comment_links` both call rather than each
/// hand-rolling a Rust comment tokenizer, and the scaffolder decides the
/// syntax through the same [`Syntax::of`]. So a `governs` edge onto a
/// `test_site` anchor is the first anchor binding in this engine whose
/// verdict is a function of the bytes at the target, and never only of
/// whether the target exists.
///
/// # The pattern is a prefix, and the reason is the namespace rule
///
/// A resolved identifier scheme in this corpus is disjoint from every other
/// scheme's literal segment (`.headwater/overlay.yml`'s own words: "no two
/// schemes admit one string"). So a candidate token that starts with the
/// declared prefix cannot be mistaken for an identifier of a different
/// scheme, and a prefix is enough: this resolver does not have to parse the
/// rest of an identifier scheme's `{namespace}-VER-{seq:04d}` template to
/// tell a citation from ordinary prose.
///
/// # Whose identifier, and why order does not matter
///
/// A citation proves something about the document it names and about no
/// other. So the only citation that binds an edge is the identifier of the
/// document that asserts it, which [`Resolver::resolve_for`] passes in, and
/// a file that cites some other minted identifier binds nothing (#967:
/// before this, the first minted token in the file bound any edge onto it).
/// Every candidate in the file is read, so the asserter's citation binds
/// wherever it sits, and a file that serves two verifications can cite
/// both. [`Resolver::resolve`], which names no asserter, binds nothing.
///
/// # What "minted" means here, and why this reads no document
///
/// [HW-DR-0054](../../../../docs/decisions/0054-the-upper-bound-of-a-reconcile-first-allocator-is-the-corpus-and-a-claim-store.md)
/// gives a minted identifier a file of its own at
/// `.headwater/ids/<scheme>/<identifier>`, written once, before any document
/// graph exists. [`Resolvers::over`] and every call to [`Resolvers::with`] run
/// before this crate builds an [`crate::index::Index`] over the census, so a
/// resolver built at this point cannot ask the graph whether an identifier is
/// real. The claim store answers the same question from disk, at the same
/// time every other resolver is built, which is the property
/// [`CommentScan::claimed`] uses.
#[derive(Clone, Debug)]
pub struct CommentScan {
    base: PathBuf,
    /// The literal segment a citation must open with. Read from
    /// [`AnchorKind::pattern`](crate::declarations::AnchorKind::pattern), and
    /// never compiled in.
    prefix: String,
    /// Every identifier this corpus has a claim file for, of any scheme. The
    /// prefix above is what tells one scheme's citations from another's, so
    /// this set does not need to be scoped to one scheme itself.
    minted: std::collections::BTreeSet<String>,
}

impl CommentScan {
    pub fn new(
        base: impl Into<PathBuf>,
        prefix: impl Into<String>,
        minted: std::collections::BTreeSet<String>,
    ) -> Self {
        Self {
            base: base.into(),
            prefix: prefix.into(),
            minted,
        }
    }

    /// Every identifier this repository's claim store holds, read fresh off
    /// disk. [`crate::declarations::AnchorKind`]'s own doc comment states why
    /// this cannot instead be a lookup into the document graph.
    ///
    /// A repository with no store yet, or no `.headwater/ids` directory at
    /// all, answers the empty set rather than an error: an empty corpus has
    /// minted nothing, and that is a fact rather than a defect this resolver
    /// exists to report.
    pub fn claimed(base: &Path) -> std::collections::BTreeSet<String> {
        let mut out = std::collections::BTreeSet::new();
        let Ok(schemes) = std::fs::read_dir(base.join(".headwater/ids")) else {
            return out;
        };
        for scheme in schemes.flatten() {
            let Ok(entries) = std::fs::read_dir(scheme.path()) else {
                continue;
            };
            for entry in entries.flatten() {
                if let Some(name) = entry.file_name().to_str() {
                    out.insert(name.to_string());
                }
            }
        }
        out
    }

    /// The identifier-shaped tokens of `text` that open with `prefix`: a
    /// maximal run of ASCII letters, digits and hyphens, with a trailing
    /// hyphen trimmed off so that a sentence's punctuation is not read as
    /// part of the token that precedes it. The reading is
    /// [`crate::mentions::tokens`], which a prose mention shares, so a token
    /// is one thing in a comment and in a sentence.
    fn candidates<'a>(text: &'a str, prefix: &str) -> Vec<&'a str> {
        crate::mentions::tokens(text)
            .into_iter()
            .map(|(_, token)| token)
            .filter(|token| token.starts_with(prefix))
            .collect()
    }
}

impl Resolver for CommentScan {
    fn name(&self) -> &str {
        "comment-scan"
    }

    /// Refuses. A citation binds an edge only for the document that asserts
    /// it, and this call names none. See [`CommentScan`].
    fn resolve(&self, raw: &str) -> Binding {
        Binding::Unresolved(format!(
            "`comment-scan` binds `{raw}` only for the document that asserts the edge, \
             and none was named"
        ))
    }

    fn resolve_for(&self, raw: &str, asserter: &str) -> Binding {
        let (normalized, source) = match self.opened(raw, asserter) {
            Ok(opened) => opened,
            Err(why) => return Binding::Unresolved(why),
        };

        let syntax = Syntax::of(&normalized, source.lines().next().unwrap_or(""));
        let text = crate::comments::comment_text(syntax, &source);
        let candidates = Self::candidates(&text, &self.prefix);
        let Some(first) = candidates.first() else {
            return Binding::Unresolved(format!(
                "no comment in `{normalized}` cites an identifier starting `{}`",
                self.prefix
            ));
        };

        if !candidates.contains(&asserter) {
            return Binding::Unresolved(format!(
                "`{normalized}` cites `{first}`, not `{asserter}`, the document that asserts \
                 this edge"
            ));
        }

        if self.minted.contains(asserter) {
            Binding::Resolved {
                matched: vec![normalized.clone()],
                normalized,
                excluded_by: None,
                // A claim file names no revision, and neither does the
                // source tree it sits beside. See `SourceTree::resolve`.
                revision: Revision::known(None),
            }
        } else {
            Binding::Unresolved(format!(
                "`{asserter}`, cited in `{normalized}`, is shaped like an identifier this \
                 corpus mints, and no document mints it"
            ))
        }
    }

    /// Every refusal of [`Resolver::resolve_for`] that a citation cannot
    /// cure, through the same [`CommentScan::opened`], and a binding where
    /// only the citation is missing. A file that is not there, a directory, a
    /// pattern, a file that does not read as text and an asserter outside the
    /// prefix are each refused here exactly as the check refuses them.
    fn resolve_once_cited(&self, raw: &str, asserter: &str) -> Binding {
        match self.opened(raw, asserter) {
            Ok((normalized, _)) => Binding::Resolved {
                matched: vec![normalized.clone()],
                normalized,
                excluded_by: None,
                revision: Revision::known(None),
            },
            Err(why) => Binding::Unresolved(why),
        }
    }

    /// Every minted identifier with this resolver's prefix that a comment of
    /// each file cites, read as [`Resolver::resolve_for`] reads it: the same
    /// file-type refusal, the same comment syntax and the same tokens. A file
    /// that does not read as text cites nothing, and an identifier the claim
    /// store does not hold is left out.
    fn citations(&self, files: &[String]) -> Vec<(String, String)> {
        let mut out = std::collections::BTreeSet::new();
        for file in files {
            let Ok((normalized, source)) = self.read(file) else {
                continue;
            };
            let syntax = Syntax::of(&normalized, source.lines().next().unwrap_or(""));
            let text = crate::comments::comment_text(syntax, &source);
            for candidate in Self::candidates(&text, &self.prefix) {
                if self.minted.contains(candidate) {
                    out.insert((candidate.to_string(), normalized.clone()));
                }
            }
        }
        out.into_iter().collect()
    }
}

impl CommentScan {
    /// The file a citation would sit in, read as text, with its normalized
    /// path: every step of [`Resolver::resolve_for`] before it reads a
    /// citation. One function, so the verb's question and the check's answer
    /// cannot drift apart (#1560).
    fn opened(&self, raw: &str, asserter: &str) -> Result<(String, String), String> {
        let (normalized, source) = self.read(raw)?;

        // An asserter outside the declared prefix can never be cited, because
        // `candidates` returns only tokens that open with it. So the refusal
        // names the identifier and the prefix, and never a citation to add.
        if !asserter.starts_with(self.prefix.as_str()) {
            return Err(format!(
                "`{asserter}`, the document that asserts this edge, does not start `{}`, so no \
                 comment in `{normalized}` can cite it",
                self.prefix
            ));
        }
        Ok((normalized, source))
    }

    /// The file at `raw`, normalized and read as text, with the refusal of a
    /// file that is missing, unreadable, or not a regular file.
    /// [`CommentScan::opened`] and [`Resolver::citations`] both read through
    /// it, so a scan of a scope opens no file an edge would not.
    fn read(&self, raw: &str) -> Result<(String, String), String> {
        let normalized = normalize(raw)?;

        // Only a regular file is opened, and `metadata` follows a link, so a
        // link to a source file still resolves. A named pipe with no writer
        // blocks its reader for ever, so a pipe, a socket or a device is
        // refused by what it is and never read (#1366). The words are the
        // census's for the same entry, with the tree this resolver reads.
        let path = self.base.join(&normalized);
        if std::fs::metadata(&path).is_ok_and(|meta| !meta.is_file() && !meta.is_dir()) {
            return Err(format!(
                "`{normalized}` names a named pipe, a socket or a device, which the source tree \
                 never opens"
            ));
        }
        let Ok(source) = std::fs::read_to_string(path) else {
            return Err(format!("no `{normalized}` in the source tree"));
        };
        Ok((normalized, source))
    }
}

/// A target with its `{root}` filled from the corpus roots
/// ([HW-DR-0074](../../../../docs/decisions/0074-a-code-path-anchor-is-a-pattern-over-the-tree-and-it-binds-when-the-pattern-matches-at-least-one-entry.md),
/// on the terms
/// [HW-DR-0146](../../../../docs/decisions/0146-a-shelf-path-that-opens-with-root-is-read-from-the-corpus-root.md)
/// states for a shelf path).
///
/// - A value that holds no `{root}` and no `{root:` comes back as written, so every edge
///   written before this form keeps its identity.
/// - `{root}` as the whole first segment, with a segment after it, is replaced
///   by the one corpus root in its normal form. Root `.` is the empty string,
///   so `{root}/x/**` reads as `x/**` there.
/// - `{root:<id>}` in that place is replaced by the root that has that
///   identifier, and an identifier that no root has is refused with the
///   identifiers listed
///   ([HW-DR-0207](../../../../docs/decisions/0207-a-root-shelf-path-stands-for-each-corpus-root.md)).
/// - Either one anywhere else, or with nothing after it, is refused with the
///   rule named, and so is a `{root:` that holds no identifier.
/// - `{root}` under several roots is refused with each root named, because one
///   target would stand for several paths. No roots, which only a resolver built over no
///   corpus declaration has, leave the value as written.
pub fn fill_root<'a>(raw: &'a str, roots: Named<'_>) -> Result<Cow<'a, str>, String> {
    let text = raw.trim().replace('\\', "/");
    let opening = match roots::placeholder(&text) {
        Ok(None) => return Ok(Cow::Borrowed(raw)),
        Ok(Some(opening)) => opening,
        Err(fault) => {
            let written = fault.placeholder();
            return Err(match fault {
                Fault::Malformed(_) => format!(
                    "`{text}` writes `{written}`, which names no corpus root. `{{root:<id>}}` \
                     holds the identifier of one root, which opens with a lower-case letter and \
                     holds only lower-case letters, digits, `_` and `-`"
                ),
                Fault::Misplaced(_) => format!(
                    "`{text}` writes `{written}` where it is not the whole first segment. \
                     `{written}` stands for the corpus root, so it opens a target and nothing \
                     comes before it, as in `{written}/specifications/**`"
                ),
                Fault::Bare(_) => format!(
                    "`{text}` is the corpus root and nothing under it. Write the segments under \
                     the root after `{written}`, as in `{written}/specifications/**`"
                ),
            });
        }
    };
    let root = match (opening.id, roots.paths) {
        (_, []) => return Ok(Cow::Borrowed(raw)),
        (Some(id), _) => roots
            .root(id)
            .map_err(|why| format!("in `{text}`, {why}"))?,
        (None, [one]) => one,
        (None, several) => {
            let or = match roots.ids.is_empty() {
                true => "",
                false => ", or open it with `{root:<id>}` to name one root",
            };
            return Err(format!(
                "`{text}` is read from the corpus root, and the corpus declares {} roots ({}), \
                 so one target would stand for {} paths. Write the target as a \
                 repository-relative pattern, which reads from the repository root{or}",
                several.len(),
                roots.listed(),
                several.len()
            ));
        }
    };
    Ok(Cow::Owned(roots::under(root, opening.rest)))
}

/// The mark that opens a target whose pattern is for the consumers of the
/// corpus ([`consumer_pattern`]).
pub const CONSUMER: &str = "{consumer}";

/// The pattern of a target that [`CONSUMER`] opens, in the normal form and
/// without the mark, and `None` for a target that does not hold the mark
/// ([HW-DR-0210](../../../../docs/decisions/0210-a-governs-pattern-that-opens-with-consumer-is-for-the-consumers-of-the-corpus-and-can-match-nothing-here.md)).
///
/// The mark is the whole first segment, and the rest is a pattern from the top
/// of each consumer repository. So these are refused with the rule named: the
/// mark in another place, the mark with nothing after it, a `{root}` or a
/// `{root:<id>}` after it, because the root of this corpus is not the root of
/// a consumer, and a region.
pub fn consumer_pattern(raw: &str) -> Result<Option<String>, String> {
    let text = raw.trim().replace('\\', "/");
    if !text.contains(CONSUMER) {
        return Ok(None);
    }
    let rest = match text.strip_prefix(CONSUMER) {
        Some("") => "",
        Some(rest) => rest.strip_prefix('/').unwrap_or(CONSUMER),
        None => CONSUMER,
    };
    if rest.contains(CONSUMER) {
        return Err(format!(
            "`{text}` writes `{CONSUMER}` where it is not the whole first segment. \
             `{CONSUMER}` says that a pattern is for the consumers of this corpus, so it opens a \
             target once, as in `{CONSUMER}/**/*Test.java`"
        ));
    }
    if rest.split('/').all(str::is_empty) {
        return Err(format!(
            "`{text}` holds no pattern. Write the pattern after `{CONSUMER}`, as in \
             `{CONSUMER}/**/*Test.java`"
        ));
    }
    if !matches!(roots::placeholder(rest), Ok(None)) {
        return Err(format!(
            "`{text}` writes a corpus root after `{CONSUMER}`, and the root of this corpus is \
             not the root of a consumer. Write the pattern from the top of the consumer \
             repository"
        ));
    }
    let normalized = normalize(rest).map_err(|why| format!("in `{text}`, {why}"))?;
    if split_region(&normalized).1.is_some() {
        return Err(format!(
            "`{text}` names a region, and a pattern for the consumers names whole files. Remove \
             the `#` and the name after it"
        ));
    }
    Ok(Some(normalized))
}

/// A target with its [`CONSUMER`] mark taken off or its `{root}` filled, and
/// whether it had the mark. The one reading of both, for the resolver and for
/// each rule that reads the target of an earlier version.
pub fn fill_target<'a>(raw: &'a str, roots: Named<'_>) -> Result<(Cow<'a, str>, bool), String> {
    match consumer_pattern(raw)? {
        Some(pattern) => Ok((Cow::Owned(pattern), true)),
        None => Ok((fill_root(raw, roots)?, false)),
    }
}

/// Normalize a repository path.
///
/// The rules are written out rather than delegated to a path library, and the
/// reason is the failure mode: a library that resolves `..` against the real
/// filesystem follows a symlink out of the repository, and two different
/// strings would then be one node for a reason nothing in the corpus states.
/// Everything below is lexical.
///
/// - `\` becomes `/`, because a path written on Windows names the same file.
/// - A leading `./` goes, and so does every interior `.` segment.
/// - A `..` segment cancels the segment before it.
/// - A trailing `/` goes, so that a directory has one spelling.
/// - An absolute path, an empty path, and a path that climbs above the base are
///   refused rather than clamped. Each one is a defect in the anchor, and
///   clamping would turn it into a hit on a file the author did not name.
pub fn normalize(raw: &str) -> Result<String, String> {
    let text = raw.trim().replace('\\', "/");
    if text.is_empty() {
        return Err("an empty anchor names nothing".to_string());
    }
    if text.starts_with('/') {
        return Err(format!(
            "`{text}` is absolute, and an anchor is relative to the repository"
        ));
    }

    let mut segments: Vec<&str> = Vec::new();
    for segment in text.split('/') {
        match segment {
            "" | "." => {}
            ".." => {
                if segments.pop().is_none() {
                    return Err(format!("`{text}` climbs above the repository"));
                }
            }
            other => segments.push(other),
        }
    }
    if segments.is_empty() {
        return Err(format!("`{text}` normalizes to nothing"));
    }
    Ok(segments.join("/"))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The `{root}` reading of a target, on the case table HW-DR-0146 holds
    /// for a shelf path (`headwater_resolve::shelf_path`): the same misplaced
    /// spellings are refused, and several roots are refused with each named.
    #[test]
    fn a_target_that_opens_with_root_is_read_from_the_one_corpus_root() {
        let one = |raw: &str, roots: &[&str]| {
            let roots: Vec<String> = roots.iter().map(|root| root.to_string()).collect();
            let named = Named {
                paths: &roots,
                ids: &[],
            };
            fill_root(raw, named).map(Cow::into_owned)
        };
        assert_eq!(
            one("{root}/specifications/**", &["docs/planner"]).unwrap(),
            "docs/planner/specifications/**"
        );
        assert_eq!(
            one("{root}/specifications/**", &["./docs/planner/"]).unwrap(),
            "docs/planner/specifications/**"
        );
        assert_eq!(one("{root}/x/**", &["."]).unwrap(), "x/**");
        assert_eq!(one("{root}/**/x.md", &["."]).unwrap(), "**/x.md");
        assert_eq!(
            one("{root}/a.rs#name", &["docs"]).unwrap(),
            "docs/a.rs#name"
        );
        // A value with no `{root}` is the value as written, whatever the roots.
        for raw in ["docs/planner/x/**", " ./a.rs ", "a\\b.rs"] {
            assert_eq!(one(raw, &["docs", "svc/docs"]).unwrap(), raw);
        }
        // No roots: the value as written, so it is unresolved as before.
        assert_eq!(one("{root}/x/**", &[]).unwrap(), "{root}/x/**");
        for raw in ["docs/{root}/x/**", "x{root}/y/**", "{root}", "{root}/"] {
            let error = one(raw, &["docs"]).unwrap_err();
            assert!(error.contains("`{root}`"), "{raw}: {error}");
            assert!(one(raw, &[]).is_err(), "{raw}");
        }
        assert!(one("docs/{root}/x/**", &["docs"])
            .unwrap_err()
            .contains("whole first segment"));
        let error = one("{root}/x/**", &["docs", "svc/docs"]).unwrap_err();
        assert!(
            error.contains("`docs`, `svc/docs`")
                && error.contains("repository-relative")
                && !error.contains("{root:"),
            "{error}"
        );
    }

    /// `{root:<id>}` in a target is the path of the root that has that
    /// identifier (HW-DR-0207). Every refusal of `{root}` holds for it, and a
    /// target with no roots to read it from stays as written.
    #[test]
    fn a_target_that_names_a_root_is_read_from_that_root() {
        let paths = ["docs/a".to_string(), "svc/docs".to_string()];
        let ids = ["a".to_string(), "b".to_string()];
        let named = Named {
            paths: &paths,
            ids: &ids,
        };
        let one = |raw: &str| fill_root(raw, named).map(Cow::into_owned);
        assert_eq!(one("{root:a}/x/**").unwrap(), "docs/a/x/**");
        assert_eq!(one(" {root:b}\\x.rs#name ").unwrap(), "svc/docs/x.rs#name");
        for (raw, why) in [
            (
                "{root:c}/x/**",
                "The identifiers are `a: docs/a`, `b: svc/docs`",
            ),
            ("{root:A}/x/**", "names no corpus root"),
            ("{root:}/x/**", "names no corpus root"),
            ("x/{root:a}/**", "whole first segment"),
            ("{root:a}", "nothing under it"),
            ("{root}/x/**", "or open it with `{root:<id>}`"),
        ] {
            let refused = one(raw).unwrap_err();
            assert!(refused.contains(why), "{raw}: {refused}");
        }
        let unnamed = Named { ids: &[], ..named };
        let refused = fill_root("{root:a}/x/**", unnamed).unwrap_err();
        assert!(refused.contains("has an identifier"), "{refused}");
        let none = fill_root("{root:a}/x/**", Named::default()).unwrap();
        assert_eq!(none, "{root:a}/x/**");
    }

    /// `{consumer}` as the whole first segment comes off, and every other use
    /// of it is refused with the rule named (HW-DR-0210).
    #[test]
    fn a_target_that_opens_with_consumer_is_read_without_the_mark() {
        for (raw, pattern) in [
            ("{consumer}/**/*Test.java", "**/*Test.java"),
            (" {consumer}\\src\\**\\a.rs ", "src/**/a.rs"),
            ("{consumer}/./src/", "src"),
            ("{consumer}/build.gradle", "build.gradle"),
            ("{consumer}/{dir}/a.rs", "{dir}/a.rs"),
        ] {
            assert_eq!(
                consumer_pattern(raw).unwrap().as_deref(),
                Some(pattern),
                "{raw}"
            );
            let (filled, marked) = fill_target(raw, Named::default()).unwrap();
            assert_eq!((filled.as_ref(), marked), (pattern, true), "{raw}");
        }
        for raw in ["src/**", "{root}/a.rs", "consumer/a.rs", "{consumers}/a.rs"] {
            assert_eq!(consumer_pattern(raw).unwrap(), None, "{raw}");
        }
        for (raw, why) in [
            ("{consumer}", "holds no pattern"),
            ("{consumer}//", "holds no pattern"),
            ("./{consumer}/a.rs", "whole first segment"),
            ("{consumer}a/b.rs", "whole first segment"),
            ("{consumer}/a/{consumer}", "whole first segment"),
            ("{consumer}/{root}/a.rs", "the root of a consumer"),
            ("{consumer}/a/{root:b}/a.rs", "the root of a consumer"),
            ("{consumer}//a.rs", "is absolute"),
            ("{consumer}/../a.rs", "climbs above"),
            ("{consumer}/a.rs#part", "names a region"),
            ("{consumer}/a.rs#part/", "names a region"),
        ] {
            let refused = consumer_pattern(raw).unwrap_err();
            assert!(refused.contains(why), "{raw}: {refused}");
        }
    }

    /// The resolver fills `{root}` before it normalizes, so the filled path is
    /// the identity of the edge, and a resolver over no corpus leaves it.
    #[test]
    fn a_source_tree_over_one_root_binds_a_root_target_to_the_filled_path() {
        let dir =
            std::env::temp_dir().join(format!("headwater-graph-fill-root-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("docs/planner/specifications")).unwrap();
        std::fs::write(dir.join("docs/planner/specifications/a.json"), "{}").unwrap();
        let mut tree = SourceTree::at(dir.clone(), Vec::new());
        assert!(matches!(
            tree.resolve("{root}/specifications/**"),
            Binding::Unresolved(_)
        ));
        tree.roots = vec!["docs/planner".to_string()];
        match tree.resolve("{root}/specifications/**") {
            Binding::Resolved {
                normalized,
                matched,
                ..
            } => {
                assert_eq!(normalized, "docs/planner/specifications/**");
                assert_eq!(matched, vec!["docs/planner/specifications/a.json"]);
            }
            other => panic!("{other:?}"),
        }
        // Under the root `.`, the placeholder is the repository root.
        std::fs::create_dir_all(dir.join("specifications")).unwrap();
        std::fs::write(dir.join("specifications/b.json"), "{}").unwrap();
        tree.roots = vec![".".to_string()];
        match tree.resolve("{root}/specifications/**") {
            Binding::Resolved { normalized, .. } => assert_eq!(normalized, "specifications/**"),
            other => panic!("{other:?}"),
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn two_spellings_of_one_target_normalize_to_one_node() {
        // The whole correctness-root argument in one assertion. Each of these
        // is the same file, and a resolver that made two nodes of them would
        // make every `governs` edge over the second one miss in silence.
        for spelling in [
            "engine/crates/graph/src/anchors.rs",
            "./engine/crates/graph/src/anchors.rs",
            "engine/crates/doc/../graph/src/anchors.rs",
            "engine//crates/./graph/src/anchors.rs",
            "engine\\crates\\graph\\src\\anchors.rs",
            "  engine/crates/graph/src/anchors.rs  ",
        ] {
            assert_eq!(
                normalize(spelling).expect("normalizes"),
                "engine/crates/graph/src/anchors.rs",
                "{spelling}"
            );
        }
    }

    #[test]
    fn a_directory_has_one_spelling() {
        assert_eq!(normalize("docs/spec/").unwrap(), "docs/spec");
    }

    #[test]
    fn a_path_that_leaves_the_repository_is_refused_and_never_clamped() {
        assert!(normalize("/etc/passwd").is_err());
        assert!(normalize("../outside").is_err());
        assert!(normalize("docs/../../outside").is_err());
        assert!(normalize("   ").is_err());
        assert!(normalize("./").is_err());
    }

    #[test]
    fn a_path_that_is_not_in_the_tree_is_unresolved_and_says_which_path() {
        let resolver = SourceTree::at(PathBuf::from(env!("CARGO_MANIFEST_DIR")), Vec::new());
        assert!(matches!(
            resolver.resolve("Cargo.toml"),
            Binding::Resolved { .. }
        ));
        let Binding::Unresolved(why) = resolver.resolve("src/invented.rs") else {
            panic!("a path that is not there resolved");
        };
        assert!(why.contains("src/invented.rs"), "{why}");
    }

    /// A directory under the temporary directory that is removed when this value
    /// is dropped, so a case that fails an assertion leaves nothing behind (#1158).
    struct Scratch(std::path::PathBuf);

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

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

    impl AsRef<std::ffi::OsStr> for Scratch {
        fn as_ref(&self) -> &std::ffi::OsStr {
            self.0.as_os_str()
        }
    }

    /// A directory this test builds and tears down, so the pattern fixtures
    /// below do not depend on the shape of this crate's own `src/` staying
    /// still. Mirrors `scratch` below, which the `CommentScan` tests already
    /// use for the same reason.
    fn pattern_fixture(name: &str) -> Scratch {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("a clock later than the epoch")
            .as_nanos();
        let dir = Scratch(std::env::temp_dir().join(format!(
            "headwater-source-tree-pattern-{name}-{}-{nanos}",
            std::process::id()
        )));
        std::fs::create_dir_all(dir.join(".claude/hooks")).expect("a fixture tree");
        std::fs::create_dir_all(dir.join(".claude/hooks-disabled")).expect("a fixture tree");
        std::fs::write(dir.join(".claude/hooks/write.sh"), "#!/bin/sh\n").expect("a fixture file");
        std::fs::write(dir.join(".claude/hooks-disabled/write.sh"), "#!/bin/sh\n")
            .expect("a fixture file");
        dir
    }

    /// The decisive fixture HW-DR-0074 names: a naive prefix test, or a bare
    /// `starts_with`, passes `.claude/hooks-disabled/write.sh` for an anchor
    /// written `.claude/hooks/**`, and this is the one case that catches it in
    /// either direction.
    #[test]
    fn a_wildcard_anchor_reaches_its_own_subtree_and_never_a_sibling_that_shares_a_prefix() {
        let dir = pattern_fixture("boundary");
        let resolver = SourceTree::at(dir.to_path_buf(), Vec::new());

        let Binding::Resolved { matched, .. } = resolver.resolve(".claude/hooks/**") else {
            panic!("the pattern matches a real file under it");
        };
        std::fs::remove_dir_all(&dir).ok();

        assert_eq!(matched, vec![".claude/hooks/write.sh".to_string()]);
        assert!(
            !matched.contains(&".claude/hooks-disabled/write.sh".to_string()),
            "{matched:?}"
        );
    }

    /// A directory named with no wildcard matches the directory entry alone,
    /// which is the existing, unchanged behavior a value with no wildcard
    /// keeps under HW-DR-0074.
    #[test]
    fn a_bare_directory_matches_the_directory_and_nothing_under_it() {
        let dir = pattern_fixture("bare-directory");
        let resolver = SourceTree::at(dir.to_path_buf(), Vec::new());

        let Binding::Resolved { matched, .. } = resolver.resolve(".claude/hooks") else {
            panic!("the directory is there, so the anchor resolves");
        };
        std::fs::remove_dir_all(&dir).ok();

        assert_eq!(matched, vec![".claude/hooks".to_string()]);
    }

    /// A pattern that matches no entry is unresolved and names itself, exactly
    /// as a path that is not in the tree does today.
    #[test]
    fn a_pattern_that_matches_no_entry_is_unresolved_and_names_the_pattern() {
        let dir = pattern_fixture("no-match");
        let resolver = SourceTree::at(dir.to_path_buf(), Vec::new());

        let Binding::Unresolved(why) = resolver.resolve(".claude/nothing-here/*.sh") else {
            panic!("a pattern with no match resolved");
        };
        std::fs::remove_dir_all(&dir).ok();

        assert!(why.contains(".claude/nothing-here/*.sh"), "{why}");
    }

    /// A pattern that opens with `*` has no literal segment before its first
    /// wildcard, and it is refused rather than walked. `literal_prefix()`
    /// answers `""` there, and a walk rooted at that empty prefix is the one
    /// case `headwater_census::walk::descend` writes a leading `/` for every
    /// entry at its top level: it starts one recursion in with `prefix = ""`
    /// and unconditionally writes `{prefix}/{name}`.
    #[test]
    fn a_pattern_with_no_literal_prefix_is_refused_rather_than_walked_from_the_root() {
        let dir = pattern_fixture("no-prefix");
        let resolver = SourceTree::at(dir.to_path_buf(), Vec::new());

        for (pattern, names_the_form) in [("*/hooks/write.sh", false), ("**", true), ("*", true)] {
            let Binding::Unresolved(why) = resolver.resolve(pattern) else {
                panic!("`{pattern}` has no literal prefix and resolved");
            };
            assert!(why.contains(&format!("`{pattern}`")), "{why}");
            assert!(why.contains("opens with a wildcard"), "{why}");
            // `**/*` matches every tracked file, which is what a bare wildcard
            // asks for and what a longer pattern does not (#2556).
            assert_eq!(why.contains("write `**/*`"), names_the_form, "{why}");
        }
        assert!(
            resolver.tracked.get().is_none(),
            "a refused pattern asked git for the tracked files"
        );
    }

    /// A pattern that opens with `**/` is read over the files git tracks
    /// (#2461). Where git gave no list, it does not bind, the reason names
    /// git, and nothing falls back to a walk, although the fixture holds a
    /// file the pattern would match. The cell is filled by hand, so the case
    /// needs no git and no tree outside every work tree.
    #[test]
    fn a_leading_globstar_with_no_git_list_is_unresolved_and_names_git() {
        let dir = pattern_fixture("no-git-list");
        let resolver = SourceTree::at(dir.to_path_buf(), Vec::new());
        resolver
            .tracked
            .set(None)
            .expect("the cell is empty before the first resolve");

        let Binding::Unresolved(why) = resolver.resolve("**/write.sh") else {
            panic!("a `**/` pattern with no git list resolved");
        };

        assert!(why.contains("`**/write.sh`"), "{why}");
        assert!(why.contains("files git tracks"), "{why}");
        assert!(why.contains("no git work tree"), "{why}");
    }

    /// A pattern that opens with `**/` keeps a tracked file the work tree
    /// holds, and drops a tracked path the work tree deleted, a tracked path
    /// that is a directory (a submodule's gitlink), and a path a corpus
    /// exclusion matches. Only the list git would give is filled by hand.
    #[test]
    fn a_leading_globstar_keeps_each_tracked_file_on_disk_that_no_exclusion_matches() {
        let dir = pattern_fixture("tracked-list");
        std::fs::create_dir_all(dir.join("sub/write.sh")).expect("a directory named like a file");
        std::fs::create_dir_all(dir.join("vendor")).expect("a vendored folder");
        std::fs::write(dir.join("vendor/write.sh"), "#!/bin/sh\n").expect("a vendored file");
        let resolver = SourceTree::at(
            dir.to_path_buf(),
            vec![Exclusion::new("vendor/**", "a fixture exclusion")],
        );
        let listed: Rc<[String]> = [
            ".claude/hooks-disabled/write.sh",
            ".claude/hooks/write.sh",
            "deleted/write.sh",
            "sub/write.sh",
            "vendor/write.sh",
            "untouched.txt",
        ]
        .map(str::to_string)
        .into();
        resolver
            .tracked
            .set(Some(listed))
            .expect("the cell is empty before the first resolve");

        let Binding::Resolved { matched, .. } = resolver.resolve("**/write.sh") else {
            panic!("two tracked files on disk match the pattern");
        };

        assert_eq!(
            matched,
            vec![
                ".claude/hooks-disabled/write.sh".to_string(),
                ".claude/hooks/write.sh".to_string(),
            ]
        );
    }

    /// A tracked symlink counts under a `**/` pattern, as the walk of a
    /// literal prefix keeps a symlink entry. The link names a file that is
    /// not there, so only the link itself can make the pattern bind.
    #[cfg(unix)]
    #[test]
    fn a_leading_globstar_keeps_a_tracked_symlink() {
        let dir = pattern_fixture("tracked-symlink");
        std::fs::create_dir_all(dir.join("l")).expect("a folder for the link");
        std::os::unix::fs::symlink("../absent.scala", dir.join("l/l.scala")).expect("a symlink");
        let resolver = SourceTree::at(dir.to_path_buf(), Vec::new());
        let listed: Rc<[String]> = ["l/l.scala"].map(str::to_string).into();
        resolver
            .tracked
            .set(Some(listed))
            .expect("the cell is empty before the first resolve");

        let Binding::Resolved { matched, .. } = resolver.resolve("**/*.scala") else {
            panic!("a tracked symlink matches the pattern");
        };

        assert_eq!(matched, vec!["l/l.scala".to_string()]);
    }

    /// An entry the corpus excludes does not count as a match, so a pattern
    /// whose every hit is excluded is unresolved rather than resolved on the
    /// strength of a file the corpus has said is not its content.
    #[test]
    fn an_excluded_entry_is_not_a_match() {
        let dir = pattern_fixture("excluded");
        let resolver = SourceTree::at(
            dir.to_path_buf(),
            vec![Exclusion::new(".claude/hooks/**", "a fixture exclusion")],
        );

        let Binding::Unresolved(why) = resolver.resolve(".claude/hooks/**") else {
            panic!("every match is excluded, so the pattern should not resolve");
        };
        std::fs::remove_dir_all(&dir).ok();

        assert!(why.contains(".claude/hooks/**"), "{why}");
    }

    /// [HW-OBL-0117](../../../../docs/obligations/0117-a-cached-verdict-about-an-anchor-survives-the-change-that-falsifies-it.md):
    /// a file added under a governed `**` anchor is a different matched set,
    /// and [`crate::edges::Target::resolution`] is the derived `Debug` of the
    /// whole binding, so a cache keyed on it goes cold rather than serving the
    /// verdict of the tree before the file arrived.
    #[test]
    fn a_file_added_under_a_wildcard_anchor_changes_the_matched_set_and_so_the_cache_key() {
        let dir = pattern_fixture("cache-key");
        let build = || SourceTree::at(dir.to_path_buf(), Vec::new());

        // Two resolvers, not one asked twice: `SourceTree::walked` caches a
        // walk for its own lifetime, and one `headwater check` process builds
        // one `SourceTree` (see the field's doc comment). What this proves —
        // a stale in-process cache never masking the file that arrived
        // between two runs — needs the tree read by a resolver each run
        // actually builds fresh, exactly as two runs would.
        let before = build().resolve(".claude/hooks/**");
        std::fs::write(dir.join(".claude/hooks/second.sh"), "#!/bin/sh\n")
            .expect("a second fixture file");
        let after = build().resolve(".claude/hooks/**");
        std::fs::remove_dir_all(&dir).ok();

        let (
            Binding::Resolved {
                matched: before, ..
            },
            Binding::Resolved { matched: after, .. },
        ) = (&before, &after)
        else {
            panic!("both resolve: {before:?} {after:?}");
        };
        assert_ne!(
            before, after,
            "a file added under the pattern left the matched set unchanged"
        );
        assert_eq!(after.len(), before.len() + 1, "{after:?}");

        // The property a cache key rests on: two `Target::Anchor` bindings
        // that hold two different matched sets render two different
        // resolutions, which is what makes a warm cache miss rather than
        // serve the answer the tree gave before the file arrived.
        let member = |matched: &[String]| crate::edges::PatternMember {
            pattern: ".claude/hooks/**".to_string(),
            region: None,
            consumer: false,
            matched: matched.to_vec(),
            revision: None.into(),
        };
        let anchor = |matched: &[String]| crate::edges::Target::Anchor {
            anchor_kind: "code_path".to_string(),
            resolver: "source-tree".to_string(),
            normalized: ".claude/hooks/**".to_string(),
            excluded_by: None,
            revision: None.into(),
            patterns: vec![member(matched)],
        };
        assert_ne!(
            anchor(before).resolution(),
            anchor(after).resolution(),
            "the cache key would serve a stale verdict across the new file"
        );
    }

    /// The positive half of the claim above: within one resolver's own
    /// lifetime, a second pattern over a prefix already walked reads the
    /// cached entries rather than the tree. Proven by mutating the tree
    /// *without* building a second `SourceTree` and showing the answer does
    /// not move — the one case that tells "cached" apart from "read fresh and
    /// happened to agree".
    #[test]
    fn two_patterns_that_share_a_prefix_walk_the_tree_once() {
        let dir = pattern_fixture("shared-prefix");
        let resolver = SourceTree::at(dir.to_path_buf(), Vec::new());

        // Same prefix (`.claude/hooks`) as the pattern below, asked first so
        // the walk lands in the cache under that key.
        let first = resolver.resolve(".claude/hooks/**");
        let Binding::Resolved { matched: first, .. } = first else {
            panic!("the pattern matches a real file under it");
        };
        assert_eq!(first, vec![".claude/hooks/write.sh".to_string()]);

        // A file arrives, but on the same resolver instance: a fresh walk
        // would see it, and the cached one must not.
        std::fs::write(dir.join(".claude/hooks/second.sh"), "#!/bin/sh\n")
            .expect("a second fixture file");
        let second = resolver.resolve(".claude/hooks/*.sh");
        std::fs::remove_dir_all(&dir).ok();
        let Binding::Resolved {
            matched: second, ..
        } = second
        else {
            panic!("the pattern matches a real file under it");
        };
        assert_eq!(
            second,
            vec![".claude/hooks/write.sh".to_string()],
            "a second pattern over the same prefix re-walked the tree instead of reading the \
             cache, and so saw the file the first call could not have"
        );
    }

    /// A resolver that answers whatever it was built to answer, so that the set
    /// can be tested without a corpus and without a snapshot.
    struct Fixed(&'static str);

    impl Resolver for Fixed {
        fn name(&self) -> &str {
            self.0
        }

        fn resolve(&self, _raw: &str) -> Binding {
            Binding::Unresolved("a fixture resolver binds nothing".to_string())
        }
    }

    /// A resolver that reads no tree says that no file stands at a path, also
    /// at one where a file does, and the source tree says that one does.
    #[test]
    fn a_resolver_that_reads_no_tree_finds_no_file() {
        let tree = SourceTree::at(PathBuf::from(env!("CARGO_MANIFEST_DIR")), Vec::new());
        assert!(tree.is_file("Cargo.toml"));
        assert!(!Fixed("ado-snapshot").is_file("Cargo.toml"));
    }

    #[test]
    fn a_resolver_the_caller_supplies_joins_the_set_and_is_found_by_name() {
        let resolvers = Resolvers::default()
            .with(Box::new(Fixed("ado-snapshot")))
            .expect("the set had no resolver of that name");
        assert!(resolvers.get("ado-snapshot").is_some());
        assert!(resolvers.get("source-tree").is_none());
    }

    /// [The taxonomy model](../../../../docs/spec/taxonomy-model.md): exactly one component owns each anchor identity. A second entry
    /// of one name is refused rather than shadowed, because `get` would answer
    /// with the first one and nothing would say the second was ignored.
    #[test]
    fn a_second_resolver_of_one_name_is_refused_rather_than_shadowed() {
        let why = Resolvers::default()
            .with(Box::new(Fixed("ado-snapshot")))
            .expect("the first one lands")
            .with(Box::new(Fixed("ado-snapshot")))
            .expect_err("the second one is refused");
        assert!(why.contains("ado-snapshot"), "{why}");
    }

    #[test]
    fn a_hit_inside_a_declared_exclusion_resolves_and_names_the_rule() {
        let resolver = SourceTree::at(
            PathBuf::from(env!("CARGO_MANIFEST_DIR")),
            vec![Exclusion::new("src/**", "a fixture exclusion")],
        );
        let Binding::Resolved { excluded_by, .. } = resolver.resolve("src/anchors.rs") else {
            panic!("the file is there, so the anchor resolves");
        };
        assert_eq!(excluded_by.as_deref(), Some("src/**"));
    }

    /// A directory nothing else in this process writes into, on the same
    /// terms `engine/crates/check/src/fragment.rs`'s `comment_links` tests
    /// take: cargo runs a target's cases as threads of one process, so the
    /// pid alone is not a key.
    fn scratch(name: &str) -> Scratch {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("a clock later than the epoch")
            .as_nanos();
        let dir = Scratch(std::env::temp_dir().join(format!(
            "headwater-comment-scan-{name}-{}-{nanos}",
            std::process::id()
        )));
        std::fs::create_dir_all(&dir).expect("a scratch directory");
        dir
    }

    /// A tree in LF form has no legacy value and its cache key does not move.
    /// A CRLF file has the LF value and a legacy value over its raw bytes,
    /// and the key states both, for a whole file and for a region (#2277).
    #[test]
    fn a_crlf_file_has_the_lf_value_and_a_legacy_value_in_its_key() {
        let dir = scratch("legacy");
        let lf = "a\n# headwater:region r\nb\n# headwater:endregion r\n";
        std::fs::write(dir.join("lf.sh"), lf).expect("the file writes");
        std::fs::write(dir.join("crlf.sh"), lf.replace('\n', "\r\n")).expect("the file writes");
        let plain = Revision::of_tree(&dir, &["lf.sh".to_owned()]);
        assert_eq!(plain.legacy(), None);
        assert_eq!(
            format!("{plain:?}"),
            format!("{:?}", plain.get().map(str::to_owned))
        );
        let crlf = Revision::of_tree(&dir, &["crlf.sh".to_owned()]);
        let raw = manifest_digest([(
            "crlf.sh",
            headwater_hash::digest(lf.replace('\n', "\r\n").as_bytes()).as_str(),
        )]);
        assert_eq!(
            crlf.get(),
            Some(
                manifest_digest([("crlf.sh", headwater_hash::digest(lf.as_bytes()).as_str())])
                    .as_str()
            )
        );
        assert_eq!(crlf.legacy(), Some(raw.as_str()));
        assert!(format!("{crlf:?}").contains(&format!(" legacy {raw:?}")));
        let region = Revision::of_region(&dir, "crlf.sh", "r");
        assert_eq!(
            region.get(),
            Some(region_manifest("crlf.sh", "r", &headwater_hash::digest(b"b\n")).as_str())
        );
        assert_eq!(
            region.legacy(),
            Some(region_manifest("crlf.sh", "r", &headwater_hash::digest(b"b\r\n")).as_str())
        );
    }

    /// The base of a scratch tree that binds a socket. A socket path holds at
    /// most 103 bytes on macOS and 107 on Linux, and a runner's `TMPDIR` can be
    /// longer than that by itself. So the base is `TMPDIR` when `room` more
    /// bytes still fit under it, and `/tmp` only when they do not (#2164).
    #[cfg(unix)]
    fn socket_base(room: usize) -> std::path::PathBuf {
        let tmp = std::env::temp_dir();
        if tmp.as_os_str().len() + room <= 103 {
            tmp
        } else {
            std::path::PathBuf::from("/tmp")
        }
    }

    /// `socket_base` takes `TMPDIR` where the socket still fits under it, and
    /// `/tmp` where it does not (#2164).
    #[cfg(unix)]
    #[test]
    fn socket_base_takes_tmpdir_where_the_socket_fits_and_tmp_where_it_does_not() {
        // `TMPDIR` as `std::env::temp_dir` reads it on Unix. Unset, both answers
        // are `/tmp`, so run this with `TMPDIR` set to tell them apart.
        let set = std::env::var_os("TMPDIR").filter(|tmp| !tmp.is_empty() && tmp.len() <= 103);
        if let Some(tmp) = set {
            assert_eq!(socket_base(0), std::path::Path::new(&tmp));
            // The boundary: a socket path of exactly 103 bytes stays under
            // `TMPDIR`, and one of 104 goes to `/tmp`.
            let fits = 103 - tmp.len();
            assert_eq!(socket_base(fits), std::path::Path::new(&tmp));
            assert_eq!(socket_base(fits + 1), std::path::Path::new("/tmp"));
        }
        assert_eq!(socket_base(104), std::path::Path::new("/tmp"));
    }

    /// A scratch directory for a case that binds a Unix socket. A socket path
    /// must be shorter than 108 bytes, and a runner's temporary directory can
    /// be longer than that by itself, so the directory is under `socket_base`.
    /// The name is keyed on the pid, the thread and the clock,
    /// because cargo runs a target's cases as threads of one process.
    #[cfg(unix)]
    fn short_scratch() -> Scratch {
        let thread: String = format!("{:?}", std::thread::current().id())
            .chars()
            .filter(char::is_ascii_digit)
            .collect();
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("a clock later than the epoch")
            .subsec_nanos();
        let name = format!("hw-sock-{}-{thread}-{nanos}", std::process::id());
        let dir = Scratch(socket_base(1 + name.len() + "/socket.rs".len()).join(name));
        std::fs::create_dir_all(&dir).expect("a short scratch directory");
        dir
    }

    /// The decisive fixture: one file, two comments, and the resolver's
    /// verdict flips on the identifier the second line cites rather than on
    /// anything about the file itself.
    #[test]
    fn a_citation_shaped_like_an_identifier_this_corpus_mints_and_unminted_is_refused_and_named() {
        let dir = scratch("unminted");
        std::fs::write(dir.join("sample.rs"), "//! proves HW-VER-9999\nfn f() {}\n")
            .expect("a fixture file");

        let resolver = CommentScan::new(
            &dir,
            "HW-VER-",
            std::collections::BTreeSet::from(["HW-VER-0001".to_string()]),
        );
        let Binding::Unresolved(why) = resolver.resolve_for("sample.rs", "HW-VER-9999") else {
            panic!("an unminted citation resolved");
        };
        std::fs::remove_dir_all(&dir).ok();

        assert!(why.contains("HW-VER-9999"), "{why}");
        assert!(why.contains("no document mints it"), "{why}");
    }

    /// A `cited_in` target that is a named pipe is never opened: a pipe with
    /// no writer blocks its reader for ever, and `check` would never end
    /// (#1366). The resolver runs on its own thread under a deadline, so a
    /// resolver that opened the pipe fails this case rather than hanging it.
    #[cfg(unix)]
    #[test]
    fn a_citation_target_that_is_a_named_pipe_is_refused_and_never_opened() {
        let dir = scratch("pipe");
        let made = std::process::Command::new("mkfifo")
            .arg(dir.join("pipe.rs"))
            .status()
            .expect("mkfifo runs");
        assert!(made.success(), "the named pipe is made");

        let base = dir.to_path_buf();
        let (send, receive) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let resolver = CommentScan::new(
                &base,
                "HW-VER-",
                std::collections::BTreeSet::from(["HW-VER-0001".to_string()]),
            );
            send.send(resolver.resolve_for("pipe.rs", "HW-VER-0001"))
                .expect("the answer is sent");
        });
        let binding = receive
            .recv_timeout(std::time::Duration::from_secs(30))
            .expect("resolve_for opened the named pipe, and waited on it");
        let Binding::Unresolved(why) = binding else {
            panic!("a named pipe resolved as a source file");
        };
        assert_eq!(
            why,
            "`pipe.rs` names a named pipe, a socket or a device, which the source tree never \
             opens"
        );
    }

    /// A socket and a device get the pipe's sentence, and a directory keeps
    /// its own, so the guard is neither narrower than "not a file and not a
    /// directory" nor wider (#1366, verify round 2). The device is a link to
    /// `/dev/null`, which a read would answer with nothing rather than block,
    /// so a resolver that opened it would say something else, and not hang.
    #[cfg(unix)]
    #[test]
    fn a_citation_target_that_is_a_socket_or_a_device_is_refused_and_a_directory_is_not_one() {
        let dir = short_scratch();
        let _socket = std::os::unix::net::UnixListener::bind(dir.join("socket.rs"))
            .expect("the socket is bound");
        std::os::unix::fs::symlink("/dev/null", dir.join("device.rs")).expect("the link is made");
        std::fs::create_dir_all(dir.join("tree.rs")).expect("the directory is made");

        let resolver = CommentScan::new(
            &dir,
            "HW-VER-",
            std::collections::BTreeSet::from(["HW-VER-0001".to_string()]),
        );
        for special in ["socket.rs", "device.rs"] {
            let Binding::Unresolved(why) = resolver.resolve_for(special, "HW-VER-0001") else {
                panic!("`{special}` resolved as a source file");
            };
            assert_eq!(
                why,
                format!(
                    "`{special}` names a named pipe, a socket or a device, which the source tree \
                     never opens"
                )
            );
        }
        let Binding::Unresolved(why) = resolver.resolve_for("tree.rs", "HW-VER-0001") else {
            panic!("a directory resolved as a source file");
        };
        assert_eq!(why, "no `tree.rs` in the source tree");
    }

    #[test]
    fn a_citation_of_a_minted_identifier_resolves() {
        let dir = scratch("minted");
        std::fs::write(dir.join("sample.rs"), "//! proves HW-VER-0001\nfn f() {}\n")
            .expect("a fixture file");

        let resolver = CommentScan::new(
            &dir,
            "HW-VER-",
            std::collections::BTreeSet::from(["HW-VER-0001".to_string()]),
        );
        let outcome = resolver.resolve_for("sample.rs", "HW-VER-0001");
        std::fs::remove_dir_all(&dir).ok();

        assert!(matches!(outcome, Binding::Resolved { .. }), "{outcome:?}");
    }

    /// The guard against a named pipe asks what a link names, not what the
    /// link is, so a `cited_in` link to a source file that cites the
    /// asserter still resolves (#1366, verify round 1).
    #[cfg(unix)]
    #[test]
    fn a_citation_reached_through_a_symlink_to_a_source_file_resolves() {
        let dir = scratch("link-to-source");
        std::fs::write(dir.join("sample.rs"), "//! proves HW-VER-0001\nfn f() {}\n")
            .expect("a fixture file");
        std::os::unix::fs::symlink("sample.rs", dir.join("link.rs")).expect("the link is made");

        let resolver = CommentScan::new(
            &dir,
            "HW-VER-",
            std::collections::BTreeSet::from(["HW-VER-0001".to_string()]),
        );
        let outcome = resolver.resolve_for("link.rs", "HW-VER-0001");

        assert!(matches!(outcome, Binding::Resolved { .. }), "{outcome:?}");
    }

    /// The real path of a literal follows a file link and a directory link,
    /// and reaches nothing where the link leaves the tree or is broken
    /// (#1417). A path with no link on it is its own real path.
    #[cfg(unix)]
    #[test]
    fn a_real_path_follows_links_inside_the_tree_and_nothing_outside_it() {
        let outside = scratch("real-path-outside");
        std::fs::write(outside.join("far.md"), "far\n").expect("a file outside the tree");
        let dir = scratch("real-path");
        std::fs::create_dir_all(dir.join("notes")).expect("a notes directory");
        std::fs::write(dir.join("notes/b.md"), "b\n").expect("a fixture file");
        std::os::unix::fs::symlink("notes/b.md", dir.join("alias.md")).expect("a file link");
        std::os::unix::fs::symlink("notes", dir.join("linked")).expect("a directory link");
        std::os::unix::fs::symlink(outside.join("far.md"), dir.join("far.md"))
            .expect("a link out of the tree");
        std::os::unix::fs::symlink("notes/gone.md", dir.join("broken.md")).expect("a broken link");

        let resolver = SourceTree::at(dir.to_path_buf(), Vec::new());

        assert_eq!(
            resolver.real_path("notes/b.md").as_deref(),
            Some("notes/b.md")
        );
        assert_eq!(
            resolver.real_path("alias.md").as_deref(),
            Some("notes/b.md")
        );
        assert_eq!(
            resolver.real_path("linked/b.md").as_deref(),
            Some("notes/b.md")
        );
        assert_eq!(resolver.real_path("far.md"), None);
        assert_eq!(resolver.real_path("broken.md"), None);
        assert_eq!(resolver.real_path("notes/none.md"), None);

        // A root reached through a link of its own, as `/tmp` is on some
        // hosts, still holds its entries: the base is followed too.
        let via = scratch("real-path-via");
        std::fs::remove_dir(&*via).expect("the name is free for a link");
        std::os::unix::fs::symlink(&*dir, &*via).expect("a link onto the root");
        let through = SourceTree::at(via.to_path_buf(), Vec::new());
        assert_eq!(through.real_path("alias.md").as_deref(), Some("notes/b.md"));
    }

    #[test]
    fn a_file_with_no_citation_is_refused_and_says_so() {
        let dir = scratch("no-citation");
        std::fs::write(dir.join("sample.rs"), "//! nothing here cites anything\n")
            .expect("a fixture file");

        let resolver = CommentScan::new(&dir, "HW-VER-", std::collections::BTreeSet::new());
        let Binding::Unresolved(why) = resolver.resolve_for("sample.rs", "HW-VER-0001") else {
            panic!("a file with no citation resolved");
        };
        std::fs::remove_dir_all(&dir).ok();

        assert!(why.contains("no comment"), "{why}");
    }

    /// A citation inside a string literal is not a comment, exactly as
    /// `headwater_check::fragment::comment_links` already holds for a link.
    /// This is the one behavior [`CommentScan`] shares with that module by
    /// calling the same primitive rather than by agreeing with it twice.
    #[test]
    fn a_citation_inside_a_string_literal_is_not_a_comment() {
        let dir = scratch("string-literal");
        std::fs::write(
            dir.join("sample.rs"),
            "let s = \"HW-VER-0001\"; // no citation here\n",
        )
        .expect("a fixture file");

        let resolver = CommentScan::new(
            &dir,
            "HW-VER-",
            std::collections::BTreeSet::from(["HW-VER-0001".to_string()]),
        );
        let Binding::Unresolved(why) = resolver.resolve_for("sample.rs", "HW-VER-0001") else {
            panic!("a citation inside a string literal resolved");
        };
        std::fs::remove_dir_all(&dir).ok();

        assert!(why.contains("no comment"), "{why}");
    }

    /// #967: a file that cites a minted identifier of a different document
    /// proves nothing about the one that asserts the edge.
    #[test]
    fn a_citation_of_a_different_minted_identifier_is_refused_and_names_both() {
        let dir = scratch("other-minted");
        std::fs::write(dir.join("sample.rs"), "//! proves HW-VER-0002\nfn f() {}\n")
            .expect("a fixture file");

        let resolver = CommentScan::new(
            &dir,
            "HW-VER-",
            ["HW-VER-0001", "HW-VER-0002"]
                .into_iter()
                .map(String::from)
                .collect(),
        );
        let Binding::Unresolved(why) = resolver.resolve_for("sample.rs", "HW-VER-0001") else {
            panic!("a citation of another document's identifier resolved");
        };
        std::fs::remove_dir_all(&dir).ok();

        assert!(why.contains("HW-VER-0002"), "{why}");
        assert!(why.contains("HW-VER-0001"), "{why}");
    }

    /// The asserter's citation binds wherever it sits among the candidates.
    #[test]
    fn the_asserter_cited_second_still_binds() {
        let dir = scratch("two-citations");
        std::fs::write(
            dir.join("sample.rs"),
            "//! proves HW-VER-0002\n//! proves HW-VER-0001\nfn f() {}\n",
        )
        .expect("a fixture file");

        let resolver = CommentScan::new(
            &dir,
            "HW-VER-",
            ["HW-VER-0001", "HW-VER-0002"]
                .into_iter()
                .map(String::from)
                .collect(),
        );
        let outcome = resolver.resolve_for("sample.rs", "HW-VER-0001");
        std::fs::remove_dir_all(&dir).ok();

        assert!(matches!(outcome, Binding::Resolved { .. }), "{outcome:?}");
    }

    /// The bare `resolve` names no asserter, so it binds nothing, even where
    /// the file cites a minted identifier.
    #[test]
    fn the_bare_resolve_binds_no_citation() {
        let dir = scratch("bare-resolve");
        std::fs::write(dir.join("sample.rs"), "//! proves HW-VER-0001\nfn f() {}\n")
            .expect("a fixture file");

        let resolver = CommentScan::new(
            &dir,
            "HW-VER-",
            std::collections::BTreeSet::from(["HW-VER-0001".to_string()]),
        );
        let Binding::Unresolved(why) = resolver.resolve("sample.rs") else {
            panic!("the bare resolve bound a citation");
        };
        std::fs::remove_dir_all(&dir).ok();

        assert!(why.contains("the document that asserts the edge"), "{why}");
    }

    /// The asserter's own citation binds only if the asserter is minted. A
    /// different minted identifier beside it does not stand in for it, which
    /// is #967 in a second shape.
    #[test]
    fn an_unminted_asserter_cited_beside_a_minted_identifier_is_refused() {
        let dir = scratch("unminted-beside-minted");
        std::fs::write(
            dir.join("sample.rs"),
            "//! proves HW-VER-0001\n//! proves HW-VER-9999\nfn f() {}\n",
        )
        .expect("a fixture file");

        let resolver = CommentScan::new(
            &dir,
            "HW-VER-",
            std::collections::BTreeSet::from(["HW-VER-0001".to_string()]),
        );
        let Binding::Unresolved(why) = resolver.resolve_for("sample.rs", "HW-VER-9999") else {
            panic!("an unminted asserter bound because another citation is minted");
        };
        std::fs::remove_dir_all(&dir).ok();

        assert!(why.contains("HW-VER-9999"), "{why}");
        assert!(why.contains("no document mints it"), "{why}");
    }

    /// An asserter whose identifier lacks the declared prefix can never be
    /// cited, so the refusal names the identifier and the prefix and asks
    /// for no citation.
    #[test]
    fn an_asserter_outside_the_prefix_is_refused_and_names_the_prefix() {
        let dir = scratch("asserter-outside-prefix");
        std::fs::write(dir.join("sample.rs"), "//! proves HW-VER-0001\nfn f() {}\n")
            .expect("a fixture file");

        let resolver = CommentScan::new(
            &dir,
            "HW-VER-",
            ["HW-VER-0001", "HW-SPEC-x"]
                .into_iter()
                .map(String::from)
                .collect(),
        );
        let Binding::Unresolved(why) = resolver.resolve_for("sample.rs", "HW-SPEC-x") else {
            panic!("an asserter outside the prefix resolved");
        };
        std::fs::remove_dir_all(&dir).ok();

        assert!(why.contains("HW-SPEC-x"), "{why}");
        assert!(why.contains("does not start `HW-VER-`"), "{why}");
    }

    /// The map of one resolver keys a file by its whole path, so two files
    /// that share a name in two directories are two entries (#1450). A map
    /// keyed on less than the path serves the bytes of one file as the
    /// revision of the other, and a governed edge then ages or stays fresh on
    /// bytes it does not name. The byte-identity differential cannot see
    /// that, because a cached run and a `--no-cache` run build the same
    /// resolver.
    #[test]
    fn two_files_with_one_name_are_two_entries_of_one_resolver() {
        let dir = scratch("digest-one-name");
        for (sub, body) in [("x", "fn x() {}\n"), ("y", "fn y() { other() }\n")] {
            std::fs::create_dir_all(dir.join("src").join(sub)).expect("a fixture directory");
            std::fs::write(dir.join("src").join(sub).join("mod.rs"), body).expect("a fixture file");
        }
        let resolver = SourceTree::over(&Corpus::new(dir.to_path_buf(), ""));
        let revision = |raw: &str| match resolver.resolve(raw) {
            Binding::Resolved { revision, .. } => revision.get().map(str::to_owned),
            other => panic!("{raw} resolves, and it bound {other:?}"),
        };
        let x = revision("src/x/mod.rs");
        let y = revision("src/y/mod.rs");
        let both = revision("src/**/mod.rs");

        assert_eq!(x, tree_revision(&dir, &["src/x/mod.rs".to_owned()]));
        assert_eq!(
            y,
            tree_revision(&dir, &["src/y/mod.rs".to_owned()]),
            "the second file of one name is read for itself, not served the first"
        );
        assert_ne!(x, y, "two files with different bytes have two revisions");
        assert_eq!(
            both,
            tree_revision(
                &dir,
                &["src/x/mod.rs".to_owned(), "src/y/mod.rs".to_owned()]
            )
        );
    }

    /// One resolver reads a file once, however many anchors it binds that
    /// file under, and a second resolver reads it again (#1450). The first
    /// half is what took a warm `headwater check` from 257 ms toward 200 ms
    /// over this repository: 524 reads of 299 files became 299. The second
    /// half is what keeps it correct: the map lives as long as one resolver,
    /// so a fresh process sees a changed byte.
    #[test]
    fn one_resolver_digests_a_file_once_and_a_fresh_one_reads_it_again() {
        let dir = scratch("digest-once");
        std::fs::create_dir_all(dir.join("src")).expect("a fixture directory");
        std::fs::write(dir.join("src/a.rs"), "fn a() {}\n").expect("a fixture file");
        std::fs::write(dir.join("src/b.rs"), "fn b() {}\n").expect("a fixture file");
        let both_files = ["src/a.rs".to_owned(), "src/b.rs".to_owned()];
        let unedited = tree_revision(&dir, &both_files);
        let corpus = Corpus::new(dir.to_path_buf(), "");
        let resolver = SourceTree::over(&corpus);
        let Binding::Resolved {
            revision: alone, ..
        } = resolver.resolve("src/a.rs")
        else {
            panic!("src/a.rs is there, so the anchor resolves");
        };
        let Binding::Resolved { revision: both, .. } = resolver.resolve("src/*.rs") else {
            panic!("two files match, so the pattern resolves");
        };
        assert!(alone.get().is_some(), "a regular file has a revision");

        // The bytes move after the first value read them. The second value of
        // the same resolver reads `src/a.rs` through the map, so it states the
        // bytes this resolver already read.
        std::fs::write(dir.join("src/a.rs"), "fn a() { moved() }\n").expect("the edit");
        let edited = tree_revision(&dir, &both_files);
        assert_ne!(
            unedited, edited,
            "the edit moves the revision of a fresh read"
        );
        assert_eq!(
            both.get().map(str::to_owned),
            unedited,
            "one resolver reads a file once, so its second value states the bytes it first read"
        );

        // A fresh resolver is a fresh process: it reads the moved bytes.
        let fresh = SourceTree::over(&corpus);
        let Binding::Resolved { revision: now, .. } = fresh.resolve("src/*.rs") else {
            panic!("both files are still there");
        };
        assert_eq!(
            now.get().map(str::to_owned),
            edited,
            "the map of one resolver never answers for another"
        );
    }

    /// A named pipe reaches no line of the manifest, so it is never opened
    /// (#1269). Opening one that has no writer blocks forever, so a reader
    /// that opens it hangs this test rather than failing it. A set of entries
    /// that holds only a pipe has no revision.
    #[cfg(unix)]
    #[test]
    fn a_named_pipe_is_left_out_of_the_tree_revision() {
        let dir = scratch("named-pipe");
        std::fs::write(dir.join("a.sh"), "echo a\n").expect("a fixture file");
        let fifo = std::process::Command::new("mkfifo")
            .arg(dir.join("pipe"))
            .status()
            .expect("mkfifo runs");
        assert!(fifo.success(), "the named pipe is made");

        let file_only = tree_revision(&dir, &["a.sh".to_owned()]);
        assert!(file_only.is_some(), "a regular file has a revision");
        assert_eq!(
            tree_revision(&dir, &["a.sh".to_owned(), "pipe".to_owned()]),
            file_only,
            "the pipe changes nothing"
        );
        assert_eq!(tree_revision(&dir, &["pipe".to_owned()]), None);
        assert!(
            tree_revision(&dir, &[]).is_some(),
            "an empty match keeps its revision, as before"
        );
        // An entry whose metadata cannot be read leaves the set with no
        // revision, as before: it is not skipped like a pipe.
        assert_eq!(
            tree_revision(&dir, &["a.sh".to_owned(), "gone".to_owned()]),
            None,
            "a gone entry is not skipped"
        );

        // A symlink is followed: a link to a regular file is digested, and a
        // link to the pipe is left out like the pipe.
        std::os::unix::fs::symlink(dir.join("a.sh"), dir.join("to-a.sh"))
            .expect("the link to the file is made");
        std::os::unix::fs::symlink(dir.join("pipe"), dir.join("to-pipe"))
            .expect("the link to the pipe is made");
        assert!(
            tree_revision(&dir, &["to-a.sh".to_owned()]).is_some(),
            "a link to a regular file has a revision"
        );
        assert_eq!(tree_revision(&dir, &["to-pipe".to_owned()]), None);

        // A pipe, a directory and a gone entry all have no value, and their
        // keys differ, so a verdict cached over one does not answer for
        // another: the suspect rule reports the first two and passes the
        // third (#1333).
        std::fs::create_dir(dir.join("sub")).expect("a directory");
        let pipe = format!("{:?}", Revision::of_tree(&dir, &["pipe".to_owned()]));
        let sub = format!("{:?}", Revision::of_tree(&dir, &["sub".to_owned()]));
        assert_eq!(sub, "None", "a directory's key is unchanged");
        assert_eq!(pipe, "NoRegularFile");
        assert_ne!(
            Revision::of_tree(&dir, &["pipe".to_owned()]),
            Revision::of_tree(&dir, &["sub".to_owned()])
        );
        assert_ne!(
            Revision::of_tree(&dir, &["pipe".to_owned()]),
            Revision::of_tree(&dir, &["gone".to_owned()])
        );
        assert_eq!(
            format!("{:?}", Revision::of_tree(&dir, &["gone".to_owned()])),
            "NoDigest",
            "an entry that went away is not a directory, and its key says so"
        );

        // Only a set that is all pipes, sockets or devices names no regular
        // file. A gone entry beside the pipe is not such an entry.
        assert!(Revision::of_tree(&dir, &["pipe".to_owned()]).names_no_regular_file());
        assert!(
            !Revision::of_tree(&dir, &["a.sh".to_owned(), "pipe".to_owned()])
                .names_no_regular_file()
        );
        assert!(
            !Revision::of_tree(&dir, &["gone".to_owned(), "pipe".to_owned()])
                .names_no_regular_file()
        );
        assert!(!Revision::of_tree(&dir, &["sub".to_owned()]).names_no_regular_file());
        assert!(!Revision::of_tree(&dir, &[]).names_no_regular_file());
        assert!(!Revision::known(None).names_no_regular_file());

        // The count of what the digest covers leaves the pipe out, and counts
        // a path named twice once.
        let covered = |paths: &[&str]| {
            let paths: Vec<String> = paths.iter().map(|path| (*path).to_owned()).collect();
            Revision::of_tree(&dir, &paths).covered()
        };
        assert_eq!(covered(&["a.sh", "pipe"]), Some(1));
        assert_eq!(covered(&["a.sh", "a.sh", "to-a.sh"]), Some(2));
        assert_eq!(covered(&["pipe", "gone", "sub"]), Some(0));
        assert_eq!(Revision::known(None).covered(), None);
        assert_eq!(
            format!("{:?}", Revision::of_tree(&dir, &["a.sh".to_owned()])),
            format!("{:?}", tree_revision(&dir, &["a.sh".to_owned()])),
            "a regular file's key is its digest, as before"
        );

        // A socket and a device are left out like the pipe, not only a pipe.
        // A reader that opened `/dev/zero` would read without end. A socket
        // path must fit in 108 bytes, and a temporary directory on a CI
        // runner can be longer, so the socket is bound under `socket_base`
        // and reached through a link, which the reader follows.
        let short = short_scratch();
        let _socket =
            std::os::unix::net::UnixListener::bind(short.join("s")).expect("the socket is bound");
        std::os::unix::fs::symlink(short.join("s"), dir.join("sock"))
            .expect("the link to the socket is made");
        assert_eq!(
            tree_revision(&dir, &["a.sh".to_owned(), "sock".to_owned()]),
            file_only,
            "the socket changes nothing"
        );
        assert_eq!(tree_revision(&dir, &["sock".to_owned()]), None);
        assert_eq!(
            format!("{:?}", Revision::of_tree(&dir, &["sock".to_owned()])),
            "NoRegularFile"
        );
        std::os::unix::fs::symlink("/dev/zero", dir.join("to-zero"))
            .expect("the link to the device is made");
        assert_eq!(
            tree_revision(&dir, &["a.sh".to_owned(), "to-zero".to_owned()]),
            file_only,
            "the device changes nothing"
        );
        assert_eq!(tree_revision(&dir, &["to-zero".to_owned()]), None);

        // A link to a directory is a directory: it keeps the key `None`, so
        // the rule still reports it with the `/**` remedy.
        std::os::unix::fs::symlink(dir.join("sub"), dir.join("to-sub"))
            .expect("the link to the directory is made");
        assert!(Revision::of_tree(&dir, &["to-sub".to_owned()]).names_a_directory());
        assert_eq!(
            format!("{:?}", Revision::of_tree(&dir, &["to-sub".to_owned()])),
            "None"
        );
    }

    /// The value rebuilt from given digests is the value read from the tree
    /// when the given digests are the ones on disk, and it moves when one
    /// given digest differs, because both end in one manifest digest (#2100).
    #[test]
    fn a_tree_revision_rebuilt_from_given_digests_is_the_one_read_from_the_tree() {
        let dir = scratch("given");
        std::fs::write(dir.join("a.sh"), b"echo a\n").expect("a file");
        std::fs::write(dir.join("b.sh"), b"echo b\n").expect("a file");
        let matched = ["b.sh".to_owned(), "a.sh".to_owned()];
        let read = tree_revision(&dir, &matched).expect("two regular files");
        assert_eq!(
            read,
            manifest_digest([
                ("a.sh", headwater_hash::digest(b"echo a\n").as_str()),
                ("b.sh", headwater_hash::digest(b"echo b\n").as_str()),
            ])
        );
        // The line format, written out by hand: every recorded stamp is a
        // digest of it, so the shared function must not move it.
        let by_hand = format!(
            "a.sh\0{}\nb.sh\0{}\n",
            headwater_hash::digest(b"echo a\n"),
            headwater_hash::digest(b"echo b\n")
        );
        assert_eq!(read, headwater_hash::digest(by_hand.as_bytes()));
        let same = headwater_hash::digest(b"echo a\n");
        assert_eq!(
            tree_revision_given(&dir, &matched, &|path| (path == "a.sh")
                .then(|| same.clone())),
            Some(read.clone())
        );
        let before = headwater_hash::digest(b"echo A\n");
        assert_ne!(
            tree_revision_given(&dir, &matched, &|path| (path == "a.sh")
                .then(|| before.clone())),
            Some(read)
        );
    }

    /// The grammar of a region target (HW-DR-0126): `#` and a name at the
    /// end of the text, and any other `#` a literal character of the path.
    #[test]
    fn a_target_names_a_region_only_with_a_name_after_its_last_hash() {
        assert_eq!(split_region("tools/f.sh#a"), ("tools/f.sh", Some("a")));
        assert_eq!(
            split_region("tools/f.sh#setup.v2-b_c"),
            ("tools/f.sh", Some("setup.v2-b_c"))
        );
        assert_eq!(split_region("tools/f.sh"), ("tools/f.sh", None));
        // A `#` in a directory name is never a region: a name holds no `/`.
        assert_eq!(split_region("a#b/f.sh"), ("a#b/f.sh", None));
        // An empty name, a name that opens with `_` or `-`, or a name with a
        // space, names no region.
        assert_eq!(split_region("tools/f.sh#"), ("tools/f.sh#", None));
        assert_eq!(split_region("tools/f.sh#_a"), ("tools/f.sh#_a", None));
        assert_eq!(split_region("tools/f.sh#-a"), ("tools/f.sh#-a", None));
        assert_eq!(split_region("tools/f.sh#a b"), ("tools/f.sh#a b", None));
        // A region with no path is not one.
        assert_eq!(split_region("#a"), ("#a", None));
    }

    /// The region is the lines between its two marker lines, and neither
    /// marker line is part of it. Two names may nest or overlap.
    #[test]
    fn a_region_is_the_lines_between_its_markers_and_names_nest() {
        let bytes = b"top\n// headwater:region outer\nx\n# headwater:region inner\ny\n\
                      -- headwater:endregion outer\nz\n/* headwater:endregion inner */\nend\n";
        assert_eq!(
            region_of(bytes, "f", "outer"),
            Ok(&b"x\n# headwater:region inner\ny\n"[..])
        );
        assert_eq!(
            region_of(bytes, "f", "inner"),
            Ok(&b"y\n-- headwater:endregion outer\nz\n"[..])
        );
        assert_eq!(region_names(bytes), vec!["inner", "outer"]);
        // Two adjacent marker lines hold an empty region.
        assert_eq!(
            region_of(b"headwater:region e\nheadwater:endregion e\n", "f", "e"),
            Ok(&b""[..])
        );
    }

    /// The token inside a longer identifier is not a marker, a name is read
    /// to its last name byte, and a token with no white space after it is
    /// not a marker either.
    #[test]
    fn a_marker_is_the_token_alone_then_white_space_then_the_whole_name() {
        let longer = b"myheadwater:region a\nx\nheadwater:endregion a\n";
        assert!(region_of(longer, "f", "a")
            .unwrap_err()
            .contains("closes, and no line opens it"));
        let prefix = b"headwater:region ab\nx\nheadwater:endregion ab\n";
        assert!(region_of(prefix, "f", "a")
            .unwrap_err()
            .contains("holds no region `a`"));
        assert_eq!(region_of(prefix, "f", "ab"), Ok(&b"x\n"[..]));
        // An underscore before the token makes it part of a longer
        // identifier too, so the real region still binds alone, and a file
        // with only the underscored marker holds no region.
        let underscored = b"x_headwater:region a\nheadwater:region a\ny\nheadwater:endregion a\n";
        assert_eq!(region_of(underscored, "f", "a"), Ok(&b"y\n"[..]));
        let underscored_only = b"x_headwater:region a\ny\n";
        assert!(region_of(underscored_only, "f", "a")
            .unwrap_err()
            .contains("holds no region `a`"));
        let glued = b"headwater:regiona\nx\nheadwater:endregion a\n";
        assert!(region_of(glued, "f", "a").is_err());
        // A tab is white space, and a marker may follow other text.
        let tabbed = b"x = 1 # headwater:region\ta\ny\n# headwater:endregion a -->\n";
        assert_eq!(region_of(tabbed, "f", "a"), Ok(&b"y\n"[..]));
    }

    /// CRLF line endings: the region holds its lines with their `\r\n`, and a
    /// marker line's `\r` is not part of the name.
    #[test]
    fn a_crlf_file_holds_its_region_with_its_line_endings() {
        let bytes = b"top\r\n# headwater:region a\r\nx\r\n# headwater:endregion a\r\n";
        assert_eq!(region_of(bytes, "f", "a"), Ok(&b"x\r\n"[..]));
    }

    /// The reader reads bytes, so a file that is not UTF-8 holds a region.
    #[test]
    fn a_file_that_is_not_utf8_holds_a_region() {
        let bytes = b"\xff\xfe\n# headwater:region a\n\x80\x81\n# headwater:endregion a\n";
        assert_eq!(region_of(bytes, "f", "a"), Ok(&b"\x80\x81\n"[..]));
    }

    /// Each refusal names the region and the path.
    #[test]
    fn a_region_that_is_not_well_formed_is_refused_by_name() {
        let refused = |bytes: &[u8]| region_of(bytes, "f.sh", "a").unwrap_err();
        assert!(refused(b"headwater:region a\nx\n").contains("opens and never closes"));
        assert!(
            refused(b"headwater:region a\nheadwater:region a\nheadwater:endregion a\n")
                .contains("region `a` of `f.sh` opens twice")
        );
        assert!(
            refused(b"headwater:region a\nheadwater:endregion a\nheadwater:endregion a\n")
                .contains("region `a` of `f.sh` closes twice")
        );
        assert!(refused(b"headwater:endregion a\nheadwater:region a\n")
            .contains("region `a` of `f.sh` closes before it opens"));
        assert!(refused(b"headwater:region a headwater:endregion a\n")
            .contains("closes before it opens"));
        assert!(refused(b"nothing\n").contains("`f.sh` holds no region `a`"));
        assert!(region_names(b"headwater:region a\nx\n").is_empty());
    }

    /// A region binding: the identity holds the region, the one matched entry
    /// is the file, and the revision is the region manifest, which an edit
    /// outside the region does not move and an edit inside it does.
    #[test]
    fn a_region_target_binds_the_file_and_digests_the_region() {
        let dir = scratch("region");
        std::fs::write(
            dir.join("f.sh"),
            "a\n# headwater:region r\nin\n# headwater:endregion r\nb\n",
        )
        .expect("a file");
        let digest = |dir: &Path| {
            let resolver = SourceTree::over(&Corpus::new(dir.to_path_buf(), ""));
            match resolver.resolve("./f.sh#r") {
                Binding::Resolved {
                    normalized,
                    matched,
                    revision,
                    ..
                } => {
                    assert_eq!(normalized, "f.sh#r");
                    assert_eq!(matched, vec!["f.sh".to_string()]);
                    revision.get().map(str::to_string)
                }
                other => panic!("{other:?}"),
            }
        };
        let before = digest(&dir);
        assert_eq!(
            before.as_deref(),
            Some(region_manifest("f.sh", "r", &headwater_hash::digest(b"in\n")).as_str())
        );
        std::fs::write(
            dir.join("f.sh"),
            "changed\n#  headwater:region r\nin\n# headwater:endregion r\nb\n",
        )
        .expect("a file");
        assert_eq!(digest(&dir), before);
        std::fs::write(
            dir.join("f.sh"),
            "a\n# headwater:region r\nout\n# headwater:endregion r\nb\n",
        )
        .expect("a file");
        assert_ne!(digest(&dir), before);
        let resolver = SourceTree::over(&Corpus::new(dir.to_path_buf(), ""));
        let Binding::Unresolved(why) = resolver.resolve("*.sh#r") else {
            panic!("a region on a pattern is refused");
        };
        assert!(
            why.contains("a region goes on a literal path only"),
            "{why}"
        );
    }
}
