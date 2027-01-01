// SPDX-License-Identifier: Apache-2.0
//! The census: every file under the corpus root, and what became of it.
//!
//! [The check layer](../../../../docs/spec/check-layer.md#two-phases-and-why-the-order-matters)
//! states what it is for: "The denominator is fixed before any checks start.
//! Thus a document that fails to parse is counted, reported, and visibly
//! unchecked." [The assurance model](../../../../docs/spec/assurance-model.md#no-silent-passes-every-document-is-accounted-for)
//! states the obligation it discharges: OB-COV-1, every file under the corpus
//! root is classified, or reported as unclassifiable.
//!
//! # The outcomes are a closed set, and two of them are easy to conflate
//!
//! A file with no front-matter block is an **untyped document**. It is an
//! ordinary state of a corpus: somebody has written a file that nobody has typed
//! yet, and the whole first-contact story of
//! [distribution and federation](../../../../docs/spec/distribution-and-federation.md#first-contact-adoption-is-a-migration-from-no-taxonomy)
//! is about a corpus in that state.
//!
//! A file whose block will not load is a file the engine **could not read**.
//! That is a defect in the file, and it needs a different sentence to its
//! author. Collapsing the two lets a malformed file hide inside the untyped
//! count, and OB-COV-1..3 read that count.
//!
//! The parser draws the line already and this module keeps it:
//! `Reason::NoFrontMatter` is the first case, and every other reason is the
//! second.
//!
//! # A file this engine wrote is a third thing, and it is none of the six
//!
//! A projection lands inside the corpus root — a shelf index has to land on its
//! shelf — so the walk reaches it like any other file. It carries no front
//! matter, because its first line is the generated-file marker, so the six
//! outcomes above would report it as an untyped document of the shelf it landed
//! on, against every contract that shelf's kind requires. The artifact this
//! engine wrote would become a finding against the corpus, on every run.
//!
//! None of the three outcomes an author could act on is true of it.
//! [Authoring and lifecycle](../../../../docs/spec/authoring-and-lifecycle.md#lifecycle)
//! exempts a generated projection from acceptance and holds it to regeneration
//! instead, so `untyped` is wrong: nobody is going to type it. `excluded` is
//! wrong: no declaration excludes it, and the corpus root is where it belongs.
//! `typed` is wrong twice over, because it would then be routed to checks whose
//! findings name the wrong author — the content of a generated file is a
//! function of the emitter, and an author cannot fix it in the file.
//!
//! So a marked file gets a row of its own, with the reason on it, in the way an
//! excluded path does. **The census accounts for it and judges nothing about
//! it**, which is the division this module keeps everywhere: `headwater generate
//! --check` holds a generated file to the bytes its emitter produces now, and
//! that verb is the only one that reports drift in one. Two reports of one fact
//! send its author to two places.
//!
//! # A generated file can still be a node, and the reason above says nothing
//! # against it
//!
//! [The `headwater generate` contract](../../../../docs/interfaces/headwater-generate.md#the-generated-file-marker)
//! gives one reason no check reads a generated document: its content is a function of
//! the emitter, and an author cannot repair it in the file. **That reason is
//! about checks. It says nothing about identity.** The identifier and the kind
//! of a generated file are a function of the declaration that writes it, and a
//! wrong one is repaired in the declaration, which is what `generate --check`
//! already holds.
//!
//! The consequence of reading it as a statement about identity was that a
//! projection could only write a file that no document points at. The one
//! property that makes an artifact worth generating, that many documents depend
//! on it, was the property that made it ungeneratable.
//!
//! So a marked file that carries front matter keeps its own outcome **and**
//! carries what it parsed. [`Outcome::Generated`] holds the projection kind the
//! marker claims and, separately, the document kind the block resolved.
//! [`Outcome::node`] is what the identifier index and the edge builder read, and
//! it is the one definition of "this row is a node of the graph".
//!
//! Nothing about the check side moves. A generated row is not
//! [`Outcome::Typed`], no check instantiates over it, and the coverage account
//! counts it under `generated` as before.
//!
//! The marker is a **claim**, and this module cannot test it: testing it needs
//! the projection declarations, which the census does not read. The generator
//! tests it, by reading this census beside its own plan and reporting a marked
//! file that no declaration writes. That test is what stops the marker from
//! being a line an author can add to exempt a document from every check.
//!
//! # Precedence, stated because a row has one outcome
//!
//! A file can be several things at once — excluded *and* unparseable, on no
//! shelf *and* not Markdown. One row carries one outcome, so the order is fixed
//! and it is this:
//!
//! 1. a declared exclusion claims the path, and the corpus's own statement about
//!    a file outranks anything the engine would work out about it, including
//!    what the walk found there: an excluded symlink, named pipe, socket,
//!    device or unreadable directory is `excluded` (#1737);
//! 2. the walk itself failed (a symlink, an unreadable directory, a named pipe,
//!    a socket or a device, a name that is not UTF-8, a corpus root that is not
//!    a directory). A name that is not UTF-8 matches no pattern, and a missing
//!    corpus root is never excluded, so step 1 never reaches either;
//! 3. the file is not Markdown, so it is not a document, unless it is in a
//!    format a projection writes and it carries the marker, which makes it
//!    generated, or the one shelf that claims it declares a comment form, which
//!    makes it a document whose front matter is a comment header in that form
//!    (HW-DR-0149) and sends it on to step 4;
//! 4. the bytes will not read as text;
//! 5. the first line marks the file as this engine's own output;
//! 6. the front matter will not load — a defect in the file, and it outranks
//!    every remaining outcome because it is the only one that is nobody's
//!    ordinary corpus state;
//! 7. the front-matter block carries the marker as a member, which is where a
//!    generated Markdown document that declares an identity puts it;
//! 8. no shelf claims the path, or two claim it equally;
//! 9. there is no front-matter block, on a path that a shelf does claim;
//! 10. kind resolution ran on the front matter, and it reports its own outcome.
//!
//! Step 7 sits where step 5 does, and for the same reason: a statement about
//! who wrote a file outranks what the engine would work out from its content.
//! It sits below step 6 because a block that will not load is a block whose
//! members nobody can read, so the question it asks has no answer there. Kind
//! resolution still runs for a row that reaches step 7, because a node needs a
//! kind, and its outcome rides on the row rather than replacing it.
//!
//! Step 7 sits above step 8 on purpose. A file with no front matter and no shelf
//! has two things wrong with it, and the shelf is the one that decides whether
//! the other matters: a path that no shelf claims is a file the taxonomy has no
//! opinion about, and telling its author to add front matter would be advice
//! about a document this corpus has not said it wants.
//!
//! Step 5 sits above step 6 for the reason step 1 sits where it does: a
//! statement about who wrote a file outranks what the engine would work out from
//! its content. The two cases are in fact disjoint, because a marker on the
//! first line is a first line that is not `---`, so such a file has no block to
//! fail to load. The order is fixed anyway, because a row has one outcome and a
//! reader should not have to derive which.
//!
//! **Step 3 asks step 5's question of a few formats, and of no others.** A
//! projection writes JSON, YAML and TOML as well as Markdown, and a
//! `graph_export` can sit inside the corpus root. When its declaration moves or
//! goes away, the file it wrote is an orphan, and the orphan rule reads only a
//! `generated` row. So a file in a format the emitters write is read and tested
//! for the marker (`headwater_mark::marks_format` names the formats), and a
//! marked one is `generated` (#1344). Every other file under the corpus root,
//! including every image and every archive, stays `not a document` and unread.
//! That is sound because the generator refuses a projection declared at any
//! other extension, and because it writes no output whose marker this step
//! would not read back: a `graph_export` at a `.yml` path is JSON, and it is
//! refused rather than written (`Verdict::MarkerUnread` in the generator).
//!
//! **Step 3 lets a shelf claim files that are not Markdown.** A shelf may
//! declare `comment: hash` or `comment: double_dash` (HW-DR-0149). A file that
//! is not Markdown, and that exactly one shelf claims with such a form, is
//! read, and its front matter is the comment header at its top
//! ([`headwater_doc::parse_commented`]). It then meets steps 4 to 10 as any
//! document does: bytes that are not text are unreadable, a broken header is
//! unreadable, no header is untyped on that shelf, and a header that loads goes
//! to kind resolution. The marker is tested before the header is read, so a
//! projection output on such a shelf is still `generated`. A file that two
//! shelves claim equally, or that only a shelf with no comment form claims,
//! stays `not a document`. A `.md` file on a comment shelf keeps its `---`
//! block.

use crate::resolve::{self, Resolution};
use crate::shelves::Taxonomy;
use crate::walk::{self, Corpus, EntryKind};
use headwater_doc::{ParseError, Reason};
use headwater_paint::visible;

/// The extensions of a page that `headwater survey` reads as Markdown and the
/// census does not: survey's own list (`MARKDOWN` in
/// `engine/crates/cli/src/survey.rs:55` and `survey/links.rs:140`) less `.md`.
/// The census cannot depend on the `cli` crate, so the list is stated again
/// here, in lower case, as both of those are and as step 3 of the census tests
/// `.md` (#2446).
const PAGE_EXTENSIONS: [&str; 2] = [".mdx", ".markdown"];

/// Every file under the corpus root, in path order.
#[derive(Clone, Debug)]
pub struct Census {
    pub rows: Vec<Row>,
    /// The paths outside the corpus root that a language regime lists, which
    /// are not rows. See [`crate::outside`] for why they stay out of the
    /// denominator. Empty from [`take`], and filled by
    /// [`crate::outside::take`] where a caller has the regimes in hand.
    pub outside: crate::outside::Outside,
    /// The marked files in an agent harness's rule directories outside the
    /// corpus root, which are not rows either. The orphan rule of the generator
    /// reads them beside the rows. See [`crate::harness`].
    ///
    /// [`take`] does not look for the leftover `AGENTS.md` files that belong
    /// here too, because that walk lists the whole work tree and only the
    /// orphan rule reads it. A caller that reports orphans adds them from
    /// [`crate::harness::directory_files`] (#2524).
    pub marked_outside: Vec<crate::harness::MarkedOutside>,
}

#[derive(Clone, Debug)]
pub struct Row {
    /// Relative to the repository root, with `/` separators.
    pub path: String,
    pub outcome: Outcome,
    /// The document this row read, when it read one.
    ///
    /// The census is the denominator, and the graph build is the next phase
    /// over it ([the engine architecture](../../../../docs/spec/engine-architecture.md)). A
    /// phase that re-opened each file would read a corpus that the census had
    /// already read, and the two accounts could then differ — by an edit
    /// between the two passes, or by one rule drifting from the other. So the
    /// row carries what it parsed rather than the path to parse again.
    ///
    /// It is `None` where nothing parsed: an excluded file, a file that is not
    /// Markdown, an unwalkable entry, and a file the engine could not read.
    pub document: Option<Box<headwater_doc::Document>>,
    /// The digest of the bytes this row read, and `None` where it read none.
    ///
    /// This is the content hash that
    /// [the check layer](../../../../docs/spec/check-layer.md#the-read-set-and-what-a-merge-does-to-a-verdict)
    /// puts in a cache key and in the read set of a run: "the content hash of
    /// every document and edge that an instance read". It is taken here, of
    /// the bytes this walk read, for the reason the row carries the document
    /// it parsed. A phase that opened the file again to hash it could hash a
    /// different file from the one that was checked, and the cache key would
    /// then name a state that no run evaluated.
    ///
    /// It is over the bytes rather than over the parsed document, because the
    /// bytes are the input. A digest over a parse would need a canonical form
    /// of the parse, and two documents that differ only where the parser
    /// discards would then share a key.
    ///
    /// A census at [`Depth::FrontMatter`] reads a prefix of each Markdown
    /// file, so every row it takes holds `None` here (#2225). A digest of the
    /// prefix would be a cache key for a file that no run read.
    pub digest: Option<String>,
    /// The front matter with the values its folder supplies filled in, where
    /// the folder supplies one the front matter does not state (HW-DR-0139).
    /// `None` where it supplies nothing, which is every row of a taxonomy
    /// whose shelves bind no facet. Read it through [`Row::facets`].
    pub resolved: Option<headwater_yaml::Mapping>,
}

impl Row {
    /// The facets every reader reads: the front matter, with each value a
    /// bound shelf's folder supplies where the front matter states none
    /// (HW-DR-0139). `None` where the row read no document.
    ///
    /// [`headwater_doc::Document::facets`] stays the front matter as
    /// declared, because a check about what the file says, and every writer
    /// of the file, reads that.
    pub fn facets(&self) -> Option<&headwater_yaml::Mapping> {
        self.resolved
            .as_ref()
            .or_else(|| self.document.as_ref().map(|document| &document.facets))
    }
}

/// What became of one file. Closed, and matched exhaustively everywhere.
#[derive(Clone, Debug)]
pub enum Outcome {
    /// A kind, and the derivation that produced it.
    Typed {
        kind: String,
        derivation: Box<Resolution>,
    },
    /// This engine wrote the file, and the file says so.
    Generated {
        /// The projection kind the marker names, and it is **what the file
        /// claims rather than what is true**: anything can write the marker,
        /// and nothing here reads the projection declarations to test the
        /// claim. It is `None` where the marker names nothing, which is what a
        /// marker somebody wrote by hand usually looks like.
        projection: Option<String>,
        /// The document kind the front matter resolved, for a generated file
        /// that declares an identity. `None` for one that declares no front
        /// matter, which every projection that writes a list produces.
        ///
        /// This is the half that makes a generated file a node. It is a second
        /// field rather than a second outcome, because the two facts are
        /// independent: the marker says who wrote the file and the block says
        /// what the file is.
        kind: Option<String>,
        /// The derivation that produced `kind`, which a finding about an edge
        /// of this document anchors to.
        derivation: Option<Box<Resolution>>,
    },
    /// Read, and carrying no kind.
    Untyped(Untyped),
    /// The engine could not read the file.
    Unreadable(Unreadable),
    /// A declared exclusion claims the path, and states why.
    Excluded { pattern: String, reason: String },
    /// Not a Markdown file, and not a marked file in a format a projection
    /// writes. A document is a Markdown file that opens with a block of
    /// facets, so this file is not one.
    NotADocument,
    /// The walk reached the name and could not turn it into a file to read.
    Unwalkable(Unwalkable),
}

#[derive(Clone, Debug)]
pub enum Untyped {
    /// No `---` block, on a path a shelf claims. An ordinary corpus state, and
    /// never a defect on its own — but a shelf claimed it, so the census
    /// already knows what front matter would type the file where it stands.
    /// `shelf` is that shelf's name, and `placement` is what the shelf says
    /// about the kind (#1984). `comment` is the shelf's comment form where
    /// the file is not Markdown, so the remedy names a comment header rather
    /// than a `---` block (HW-DR-0149).
    NoFrontMatter {
        shelf: String,
        placement: Placement,
        comment: Option<headwater_doc::CommentStyle>,
    },
    /// Resolution ran and stopped, and it says where.
    Unresolved {
        reason: resolve::Untyped,
        derivation: Box<Resolution>,
    },
}

/// What a shelf says about the kind of a file it claims that has no front
/// matter, which is what the file must declare to be typed in place.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Placement {
    /// A homogeneous shelf types every file `kind`, and so does a
    /// heterogeneous shelf that declares `kind` as its `default_kind`. `owed` is every facet that
    /// the author of the file must write: each one the kind requires, less each
    /// one the folder or the corpus root of the file gives. The census does not
    /// read which facets a kind requires, so [`take`] leaves `owed` empty and [`Census::owe`] fills
    /// it from the one reader of that contract,
    /// `headwater_check::Shape::required_facets`. A second reader here would
    /// be the drift
    /// [principle 2](../../../../docs/spec/vision-and-scope.md#design-principles)
    /// rules against.
    Kind { kind: String, owed: Vec<String> },
    /// A heterogeneous shelf with no default kind admits each of `kinds`, and
    /// the facet `discriminator` says which one a file is. No fact this census
    /// reads picks one for a file with no facets.
    Admits {
        discriminator: String,
        kinds: Vec<String>,
    },
}

#[derive(Clone, Debug)]
pub enum Unreadable {
    /// The bytes are not UTF-8.
    NotText,
    /// The front-matter block would not load.
    FrontMatter(Vec<ParseError>),
    /// The file would not open.
    Io(String),
}

#[derive(Clone, Debug)]
pub enum Unwalkable {
    /// A symlink, which the walk never follows. See [`crate::walk`].
    /// `inside` is the walk's answer to whether a regular file or a directory
    /// of this repository is at its end, which is the one link
    /// `census.entry.unread` spares (#1737).
    Symlink { target: String, inside: bool },
    /// A directory whose contents are missing from this census. `root` marks
    /// a corpus root that is not a directory.
    UnreadableDirectory { error: String, root: bool },
    /// A name that is not UTF-8, so no pattern can match it.
    UnreadableName,
    /// A named pipe, a socket or a device, which the census never opens
    /// (#1333).
    Special,
}

/// How much of the census to write out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Detail {
    /// Every row. Right for a fixture tree, whose whole point is every row.
    EveryRow,
    /// The totals, and every row that is not a typed document.
    ///
    /// A real corpus adds a typed document most weeks, and a recorded file that
    /// changes on every commit is a file that nobody reads. The totals still
    /// account for every file, so a shrinking denominator is still visible —
    /// which is the property that matters.
    Exceptions,
    /// [`Detail::Exceptions`] less the excluded rows and the rows that are
    /// not a document: every row that is not a typed document, not a file an
    /// exclusion rule covers, and not a file that is not a document.
    ///
    /// The `exclusions` block above the rows already states each pattern with
    /// the count it covers, so one row per excluded file repeats it. Over a
    /// trial corpus that was about 240 lines of a default report (#1989). A
    /// file that is not a document asks nothing of its reader, and the totals
    /// line `not a document` already counts it: over log4brains that was 259
    /// rows of 307 files (#2393). An `unwalkable` row stays, because a file
    /// the walk could not reach is not a file the census read. The text report
    /// writes this form without `--verbose`.
    Unexplained,
}

/// How much of each Markdown file one census reads.
///
/// One walk, one set of exclusions and one classification at either depth, so
/// that a reader at the shallower depth answers about the corpus `check` walks
/// and not about a second tree (#2225). Only the number of bytes read differs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Depth {
    /// Every byte of every Markdown file, its digest, and the scan of its body.
    /// Every verb reads at this depth except `headwater route`.
    Full,
    /// Each Markdown file up to the end of its closing front-matter fence and
    /// no further. A row records no digest, and a document's body is empty,
    /// because neither was read. A file with no closing fence is read to its
    /// end, because that is the only way to know it has none.
    ///
    /// A digest is the cache key and the read set of a check run, so a census
    /// at this depth must never reach the checks. `headwater_api` holds that
    /// by type: the session it opens at this depth offers no check context.
    ///
    /// One outcome differs between the depths. A file whose front matter is
    /// UTF-8 and whose body is not is `Unreadable::NotText` at full depth, and
    /// at this depth it resolves as its front matter says, because the bytes
    /// that are not text are never read. Deciding it would need the body.
    FrontMatter,
}

/// Take the census, reading every byte of every Markdown file.
pub fn take(corpus: &Corpus, taxonomy: &Taxonomy) -> Census {
    take_at(corpus, taxonomy, Depth::Full)
}

/// Take the census at a depth. See [`Depth`].
pub fn take_at(corpus: &Corpus, taxonomy: &Taxonomy, depth: Depth) -> Census {
    let rows = walk::walk(corpus)
        .into_iter()
        .map(|entry| {
            let read = outcome_of(&entry, taxonomy, depth);
            let resolved = filled(&read.outcome, read.document.as_deref());
            Row {
                outcome: read.outcome,
                document: read.document,
                digest: read.digest,
                path: entry.path,
                resolved,
            }
        })
        .collect();
    Census {
        rows,
        outside: crate::outside::Outside::default(),
        marked_outside: crate::harness::take(corpus),
    }
}

/// The front matter with the values the folder supplies, where it supplies
/// one. See [`Row::resolved`].
fn filled(
    outcome: &Outcome,
    document: Option<&headwater_doc::Document>,
) -> Option<headwater_yaml::Mapping> {
    let derivation = match outcome {
        Outcome::Typed { derivation, .. } => derivation,
        Outcome::Generated {
            derivation: Some(derivation),
            ..
        } => derivation,
        _ => return None,
    };
    let document = document?;
    derivation.fill(&document.facets, document.block)
}

/// What one file gave this walk: an outcome, the document if it parsed, and
/// the digest of the bytes if any were read.
struct Read {
    outcome: Outcome,
    document: Option<Box<headwater_doc::Document>>,
    digest: Option<String>,
}

fn outcome_of(entry: &walk::Entry, taxonomy: &Taxonomy, depth: Depth) -> Read {
    // Step 1, the declared exclusion, before anything the walk says about the
    // entry: an excluded link, pipe or unreadable directory is the corpus's
    // own statement that it is not corpus content (#1737). Nothing here opens
    // the entry, so an excluded pipe is never read.
    if let Some(exclusion) = &entry.excluded_by {
        return unread(Outcome::Excluded {
            pattern: exclusion.pattern.source().to_string(),
            reason: exclusion.reason.clone(),
        });
    }

    match &entry.kind {
        EntryKind::Symlink { target, inside } => {
            return unread(Outcome::Unwalkable(Unwalkable::Symlink {
                target: target.clone(),
                inside: *inside,
            }))
        }
        EntryKind::UnreadableDirectory { error, root } => {
            return unread(Outcome::Unwalkable(Unwalkable::UnreadableDirectory {
                error: error.clone(),
                root: *root,
            }))
        }
        EntryKind::UnreadableName => {
            return unread(Outcome::Unwalkable(Unwalkable::UnreadableName))
        }
        // Never read: the `fs::read` below would block forever on a named
        // pipe with no writer (#1333).
        EntryKind::Special => return unread(Outcome::Unwalkable(Unwalkable::Special)),
        EntryKind::File => {}
    }

    // The extension test is exact and lower case. A `.MD` file is a row that
    // says "not a document", which is a visible statement an author can act on;
    // a case-insensitive test would be a rule that behaves differently on two
    // filesystems, and the census would then disagree with itself across
    // machines.
    //
    // A file that is not Markdown is a document only where the one shelf that
    // claims it declares a comment form (HW-DR-0149). It is then read in that
    // form and goes through the steps below as any document does.
    let comment = match entry.path.ends_with(".md") {
        true => None,
        false => match comment_form(&entry.path, taxonomy) {
            Some(style) => Some(style),
            None => return not_a_document(entry),
        },
    };

    let read = match (depth, comment) {
        // A comment file is read whole at both depths: its header has its own
        // fences, and such files are small.
        (Depth::Full, _) | (Depth::FrontMatter, Some(_)) => std::fs::read(&entry.on_disk),
        (Depth::FrontMatter, None) => std::fs::File::open(&entry.on_disk)
            .and_then(|file| front_matter_of(std::io::BufReader::new(file))),
    };
    let bytes = match read {
        Ok(bytes) => bytes,
        Err(error) => return unread(Outcome::Unreadable(Unreadable::Io(error.to_string()))),
    };
    // One read of the file, and the digest of exactly those bytes. Everything
    // after this line works on what is already in hand. At front-matter depth
    // the bytes are a prefix of the file, and a digest of a prefix would be a
    // cache key for a file that no run read, so there is none.
    let digest = match depth {
        Depth::Full => Some(headwater_hash::digest(&bytes)),
        Depth::FrontMatter => None,
    };
    let Ok(source) = String::from_utf8(bytes) else {
        return hashed(Outcome::Unreadable(Unreadable::NotText), digest);
    };
    // Shared with the document rather than copied into it: the document holds
    // these bytes for a body digest that a rule may ask for later (#2226).
    let source = std::sync::Arc::new(source);

    // Step 5. Before the parse, because a marked file has no front matter to
    // parse and because who wrote a file outranks what its content would say.
    // The predicate is `headwater-mark`'s and not this module's: the generator
    // writes the marker, this reads it, and a second copy of the rule here is
    // how the two would come to disagree about which files this engine wrote.
    // A comment file carries the marker only in its format's own first-line
    // form, so the test for a marker inside a block does not apply to it, and
    // a marked one is generated before its header is read, as step 3 has it.
    if headwater_mark::carries_marker(&entry.path, &source)
        && (comment.is_some() || !marked_in_front_matter(&source))
    {
        return hashed(
            Outcome::Generated {
                projection: headwater_mark::kind_named(&entry.path, &source),
                kind: None,
                derivation: None,
            },
            digest,
        );
    }

    // The one distinction this module exists to keep: a file with no block is
    // an untyped document, and a file whose block will not load is a file the
    // engine could not read.
    let parsed = match comment {
        None => headwater_doc::parse_shared(&source),
        Some(style) => headwater_doc::parse_commented_shared(&source, style),
    };
    let parsed = match parsed {
        Ok(document) => Some(document),
        Err(errors) => match errors.iter().any(|e| e.reason == Reason::NoFrontMatter) {
            true => None,
            false => return hashed(Outcome::Unreadable(Unreadable::FrontMatter(errors)), digest),
        },
    };

    let Some(document) = parsed else {
        // Step 1 needs a path and nothing else, so it still runs.
        return hashed(
            match resolve::shelf_for(&entry.path, taxonomy) {
                resolve::ShelfMatch::Matched { shelf, .. } => {
                    Outcome::Untyped(Untyped::NoFrontMatter {
                        shelf: shelf.name.clone(),
                        comment,
                        placement: match &shelf.body {
                            crate::shelves::ShelfBody::Homogeneous { kind } => Placement::Kind {
                                kind: kind.clone(),
                                owed: Vec::new(),
                            },
                            // A default kind types a file that states no
                            // discriminator, so placement states its kind as
                            // a homogeneous shelf's does (#2104).
                            crate::shelves::ShelfBody::Heterogeneous {
                                default_kind: Some(kind),
                                ..
                            } => Placement::Kind {
                                kind: kind.clone(),
                                owed: Vec::new(),
                            },
                            crate::shelves::ShelfBody::Heterogeneous {
                                discriminator,
                                kinds,
                                default_kind: None,
                            } => Placement::Admits {
                                discriminator: discriminator.clone(),
                                kinds: kinds.clone(),
                            },
                        },
                    })
                }
                resolve::ShelfMatch::Stopped(stop) => Outcome::Untyped(Untyped::Unresolved {
                    reason: stop.reason.clone(),
                    derivation: Box::new(stop.into_resolution()),
                }),
            },
            digest,
        );
    };

    let resolution = resolve::resolve(&entry.path, &document.facets, taxonomy);
    // Step 7. The block loaded, so its members are readable, and the marker is
    // one of them. Kind resolution ran first because a node needs a kind, and
    // its outcome rides on the row rather than replacing it.
    let outcome = match headwater_mark::carries_marker(&entry.path, &source) {
        true => Outcome::Generated {
            projection: headwater_mark::kind_named(&entry.path, &source),
            kind: match &resolution.outcome {
                resolve::Outcome::Typed(kind) => Some(kind.clone()),
                resolve::Outcome::Untyped(_) => None,
            },
            derivation: Some(Box::new(resolution.clone())),
        },
        false => match &resolution.outcome {
            resolve::Outcome::Typed(kind) => Outcome::Typed {
                kind: kind.clone(),
                derivation: Box::new(resolution.clone()),
            },
            resolve::Outcome::Untyped(reason) => Outcome::Untyped(Untyped::Unresolved {
                reason: reason.clone(),
                derivation: Box::new(resolution.clone()),
            }),
        },
    };
    Read {
        outcome,
        document: Some(Box::new(document)),
        digest,
    }
}

/// The bytes of a Markdown file up to the end of its closing front-matter
/// fence line, read line by line from `reader`.
///
/// The rule for where the block ends is [`headwater_doc::split`]'s and is not
/// restated here. The first line, and after it each line that
/// [`headwater_doc::split::closes_block`] says is a closing fence, is put to
/// [`headwater_doc::split::split`] with the bytes read so far, and the read
/// stops when it finds a block or finds that the file has none. A first line
/// that is not an opening fence is the second case, so such a file costs one
/// line. A file whose block never closes is read to its end, and the parse
/// then reports it as the full read would.
///
/// `split` runs at most twice, once on the first line and once at the closing
/// fence, so the cost is linear in the bytes of the block. A block of many
/// lines that open with `---` and do not close it, such as `----`, costs no
/// more than any other block (#2225).
///
/// A prefix that is not UTF-8 at the closing fence ends the read. The file is
/// then not text at both depths, so reading on would change no outcome.
fn front_matter_of(reader: impl std::io::BufRead) -> std::io::Result<Vec<u8>> {
    front_matter_through(reader, headwater_doc::split::split)
}

/// [`front_matter_of`] with the split given, so that a test can count how
/// often the read asks it.
fn front_matter_through(
    mut reader: impl std::io::BufRead,
    mut split: impl FnMut(&str) -> Result<headwater_doc::split::Split<'_>, ParseError>,
) -> std::io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    loop {
        let start = bytes.len();
        if reader.read_until(b'\n', &mut bytes)? == 0 {
            return Ok(bytes);
        }
        if start != 0 && !headwater_doc::split::closes_block(&bytes[start..]) {
            continue;
        }
        let Ok(text) = std::str::from_utf8(&bytes) else {
            return Ok(bytes);
        };
        match split(text) {
            Ok(_) => return Ok(bytes),
            Err(error) if error.reason == Reason::NoFrontMatter => return Ok(bytes),
            Err(_) => continue,
        }
    }
}

/// Whether the marker sits inside a front-matter block rather than above one.
///
/// The two positions produce two different rows: a marker on the first line is
/// a file with no block to parse, and a marker inside the block is a file whose
/// block this census reads. `headwater_mark` owns both rules and answers one
/// question about them, so this asks it the question twice rather than stating
/// a third rule of its own: a file whose first line carries the marker is the
/// first case, and a marked file whose first line does not is the second.
fn marked_in_front_matter(source: &str) -> bool {
    // The path is a Markdown one by the time this runs, and only a Markdown
    // path admits both positions. The name is fixed here rather than taken,
    // because the answer is about the first line and not about the file.
    !headwater_mark::carries_marker("a.md", source.lines().next().unwrap_or_default())
}

/// The comment form of the one shelf that claims `path`, where that shelf
/// declares one (HW-DR-0149). A path no shelf claims, a path two shelves claim
/// equally and a path on a shelf with no comment form have none, so the file
/// stays `not a document`.
fn comment_form(path: &str, taxonomy: &Taxonomy) -> Option<headwater_doc::CommentStyle> {
    match resolve::shelf_for(path, taxonomy) {
        resolve::ShelfMatch::Matched { shelf, .. } => shelf.comment,
        resolve::ShelfMatch::Stopped(_) => None,
    }
}

/// Step 3: a file that is not a Markdown document, and the one question the
/// census still asks of it.
///
/// A projection can write JSON, YAML or TOML inside the corpus root, and a
/// `graph_export` whose declaration moved leaves such a file behind with the
/// marker on it. So a file in a format the emitters write is read and tested
/// for the marker, and a marked one is `Generated`, which is the row the
/// orphan rule reads (#1344). Every other file stays unread, and an unmarked
/// file in a marked format is `not a document` with no digest, as before. A
/// file that will not read or is not text is `not a document` too: it is not a
/// document either way, and this step only looks for a claim.
fn not_a_document(entry: &walk::Entry) -> Read {
    if !headwater_mark::marks_format(&entry.path) {
        return unread(Outcome::NotADocument);
    }
    let Ok(bytes) = std::fs::read(&entry.on_disk) else {
        return unread(Outcome::NotADocument);
    };
    let digest = headwater_hash::digest(&bytes);
    match String::from_utf8(bytes) {
        Ok(source) if headwater_mark::carries_marker(&entry.path, &source) => hashed(
            Outcome::Generated {
                projection: headwater_mark::kind_named(&entry.path, &source),
                kind: None,
                derivation: None,
            },
            Some(digest),
        ),
        _ => unread(Outcome::NotADocument),
    }
}

/// An outcome the walk reached without reading a byte of the file.
fn unread(outcome: Outcome) -> Read {
    Read {
        outcome,
        document: None,
        digest: None,
    }
}

/// An outcome over bytes that were read and did not become a document. The
/// digest is `None` where the census read only the front matter.
fn hashed(outcome: Outcome, digest: Option<String>) -> Read {
    Read {
        outcome,
        document: None,
        digest,
    }
}

impl Outcome {
    /// The kind this row resolved and the derivation that produced it, for a
    /// row that the graph may hold as a node.
    ///
    /// One definition, read by the identifier index and by the edge builder. A
    /// second reading of "which rows are nodes" is how the two would come to
    /// disagree, and a graph whose node set and edge set disagree reports a
    /// correct verdict about a corpus that nobody has.
    ///
    /// Two outcomes answer. A typed document is the ordinary one. A generated
    /// document that declared an identity is the other, and the reason it
    /// answers is that the `headwater generate` contract excuses it from
    /// *checks* rather than from identity. See the module comment.
    pub fn node(&self) -> Option<(&str, Option<&Resolution>)> {
        match self {
            Outcome::Typed { kind, derivation } => Some((kind, Some(derivation))),
            Outcome::Generated {
                kind: Some(kind),
                derivation,
                ..
            } => Some((kind, derivation.as_deref())),
            _ => None,
        }
    }

    /// The class this outcome counts under. One word per class, and the set is
    /// the census's own vocabulary: a report that invents a class per message
    /// cannot be counted.
    pub fn class(&self) -> &'static str {
        match self {
            Outcome::Typed { .. } => "typed",
            Outcome::Generated { .. } => "generated",
            Outcome::Untyped(_) => "untyped",
            Outcome::Unreadable(_) => "unreadable",
            Outcome::Excluded { .. } => "excluded",
            Outcome::NotADocument => "not a document",
            Outcome::Unwalkable(_) => "unwalkable",
        }
    }

    /// The rest of the row: what this outcome says about this file.
    pub fn detail(&self) -> String {
        match self {
            Outcome::Typed { kind, .. } => kind.clone(),
            // What holds the file, rather than what this row will not do to it.
            // A reader who finds a generated file in a report is asking which
            // verb owns it, and the answer is the same for every one of them.
            Outcome::Generated {
                projection, kind, ..
            } => {
                let held = "`headwater generate --check` holds it rather than this census";
                match (projection, kind) {
                    // The common case, unchanged: a marker with no resolved
                    // kind, which is what every projection that writes a list
                    // produces.
                    (Some(projection), None) => format!("`{projection}`, and {held}"),
                    (None, None) => held.to_string(),
                    // The row #409 named: a marked file that also declared an
                    // identity. Before this, the resolved kind was invisible
                    // here, so a reader could not join this row back to the
                    // kind count it is missing from.
                    (Some(projection), Some(kind)) => {
                        format!("`{projection}`, resolved as `{kind}`, and {held}")
                    }
                    (None, Some(kind)) => format!("resolved as `{kind}`, and {held}"),
                }
            }
            Outcome::Untyped(Untyped::NoFrontMatter {
                shelf,
                placement,
                comment,
            }) => no_front_matter_message(shelf, placement, *comment),
            Outcome::Untyped(Untyped::Unresolved { reason, .. }) => reason.to_string(),
            Outcome::Unreadable(Unreadable::NotText) => "the bytes are not UTF-8".to_string(),
            Outcome::Unreadable(Unreadable::FrontMatter(errors)) => errors
                .iter()
                .map(|error| error.to_string())
                .collect::<Vec<_>>()
                .join("; "),
            Outcome::Unreadable(Unreadable::Io(error)) => error.clone(),
            // The pattern only. The reason is prose, it is the same prose on
            // every file the rule covers, and a report that repeats it once per
            // row is a report nobody finishes reading. [`Census::render`] prints
            // each reason once, above the rows.
            Outcome::Excluded { pattern, .. } => pattern.clone(),
            Outcome::NotADocument => "not a Markdown file".to_string(),
            Outcome::Unwalkable(Unwalkable::Symlink { target, .. }) => {
                format!("a symlink to `{target}`, which the walk does not follow")
            }
            Outcome::Unwalkable(Unwalkable::UnreadableDirectory { error, .. }) => {
                format!("a directory this walk could not read: {error}")
            }
            Outcome::Unwalkable(Unwalkable::UnreadableName) => {
                "a name that is not UTF-8, so no pattern can match it".to_string()
            }
            Outcome::Unwalkable(Unwalkable::Special) => {
                "a named pipe, a socket or a device, which the census never opens".to_string()
            }
        }
    }
}

/// The sentence for a file a shelf claims, but that carries no front matter.
///
/// Shared between [`Outcome::detail`] and `headwater_conformance`'s
/// `corpus_classified`, so that the shelf a file sits on and the front matter
/// that would type it are named once rather than in two places that could
/// drift.
///
/// It names the front matter to add, because the file already exists and an
/// author types it where it stands (#1984). It does not send the author to
/// `headwater new`, which writes a new file and never overwrites one, so the
/// file it names would stay untyped. The last clause says that much, because
/// a reader who knows the verb would otherwise reach for it.
pub fn no_front_matter_message(
    shelf: &str,
    placement: &Placement,
    comment: Option<headwater_doc::CommentStyle>,
) -> String {
    let opening = "no front matter, so nobody has typed this file";
    // A file that is not Markdown takes a comment header in its shelf's form,
    // and a `---` block would be advice to break its code (HW-DR-0149).
    let (fence, holder) = match comment {
        None => ("---".to_string(), "block"),
        Some(style) => (format!("{} ---", style.prefix()), "comment header"),
    };
    match placement {
        Placement::Kind { kind, owed } => {
            let block = match (owed.is_empty(), comment) {
                (true, None) => "a `---` front matter block".to_string(),
                (true, Some(_)) => format!("a `{fence}` {holder}"),
                (false, _) => format!("a `{fence}` {holder} that gives {}", listed(owed)),
            };
            format!(
                "{opening}. It sits on the `{shelf}` shelf, which types every file `{kind}`. \
                 Type it in place: open it with {block}. `headwater new {kind}` writes a new \
                 file and never overwrites this one"
            )
        }
        Placement::Admits {
            discriminator,
            kinds,
        } => format!(
            "{opening}. It sits on the `{shelf}` shelf, which admits {}. Type it in place: \
             open it with a `{fence}` {holder} whose `{discriminator}` facet names one of those \
             kinds, and give the facets that kind requires. `headwater new <kind>` writes a \
             new file and never overwrites this one",
            listed(kinds)
        ),
    }
}

/// `` `a` ``, `` `a` and `b` `` or `` `a`, `b` and `c` ``.
fn listed(names: &[String]) -> String {
    let quoted: Vec<String> = names.iter().map(|name| format!("`{name}`")).collect();
    match quoted.split_last() {
        None => String::new(),
        Some((last, [])) => last.clone(),
        Some((last, rest)) => format!("{} and {last}", rest.join(", ")),
    }
}

impl Census {
    /// Fill the facets that the author of each untyped row with a known kind
    /// must write. `required` is the caller's reader of the facet contract, and
    /// `taxonomy` is the one the census was taken with.
    ///
    /// A facet that the folder or the corpus root gives is left out, also on a
    /// shelf that lists it as `overridable`: a line that restates the place is a
    /// `shelf.placement_is_primary` finding (HW-DR-0139, HW-DR-0207). A facet
    /// with `value_from: root` stays where no root in the lock holds the file,
    /// because nothing gives it a value there (#2983).
    ///
    /// The census sits below `headwater-check`, which owns
    /// `Shape::required_facets`, so the census cannot call it. The caller that
    /// holds both calls this once, after [`take`] (#1984).
    pub fn owe(&mut self, taxonomy: &Taxonomy, required: impl Fn(&str) -> Vec<String>) {
        for row in &mut self.rows {
            if let Outcome::Untyped(Untyped::NoFrontMatter {
                shelf,
                placement: Placement::Kind { kind, owed },
                ..
            }) = &mut row.outcome
            {
                let on = taxonomy.shelves.iter().find(|one| one.name == *shelf);
                let given = on.map(|on| taxonomy.supplied_at(on, &row.path));
                let given = given.unwrap_or_default();
                *owed = required(kind);
                owed.retain(|facet| !given.iter().any(|(name, _)| name == facet));
            }
        }
    }

    /// The corpus tree: one digest over every row of this census, in census
    /// order, which is path order.
    ///
    /// Each row contributes three fields, its path, its class
    /// ([`Outcome::class`]) and its digest, which is `-` for a row that read no
    /// bytes. Each field is written as its length in bytes, a `:` and the field,
    /// so no path can spell a separator: a path that holds a tab and a newline is
    /// still one field, and two corpora that differ never state one tree.
    /// So the tree moves when a file arrives or leaves, when a file changes
    /// class, and when the bytes of a file the census read change. The
    /// [assurance model](../../../../docs/spec/assurance-model.md) asks a run to
    /// report the state that it evaluated, and this is the value that names it:
    /// every format of `headwater check` writes it, from this one function
    /// (HW-OBL-0028).
    ///
    /// What it does not cover, said here because a reader will assume it does:
    ///
    /// - A row with no digest (a file that is not Markdown, an excluded file,
    ///   an unwalkable entry) contributes its path and class only. An edit to
    ///   the bytes of such a file does not move the tree, because the census
    ///   did not read those bytes.
    /// - [`Census::outside`] is not rows, and it stays out, for the reason
    ///   [`crate::outside`] gives for keeping it out of the denominator.
    /// - A file that the checks read and that is not a row, such as the
    ///   taxonomy imports under `.headwater/`, moves the read set and not the
    ///   tree. The tree names what the census walked, and the read set names
    ///   what the checks read.
    ///
    /// It is not the probe plan's tree. `headwater_probe::plan::tree_digest`
    /// covers the typed rows only, and recorded probe results carry its values,
    /// so it stays as it is. The check report's tree covers every row, because
    /// a merge can add an untyped, unreadable or excluded file that a typed-only
    /// digest would not see.
    pub fn tree_digest(&self) -> String {
        let mut tree = String::new();
        for row in &self.rows {
            for field in [
                row.path.as_str(),
                row.outcome.class(),
                row.digest.as_deref().unwrap_or("-"),
            ] {
                tree.push_str(&field.len().to_string());
                tree.push(':');
                tree.push_str(field);
            }
        }
        headwater_hash::digest(tree.as_bytes())
    }

    /// Counts per outcome class, in the order the classes are declared, so that
    /// two reports line up column by column.
    pub fn counts(&self) -> Vec<(&'static str, usize)> {
        const CLASSES: [&str; 7] = [
            "typed",
            "generated",
            "untyped",
            "unreadable",
            "excluded",
            "not a document",
            "unwalkable",
        ];
        CLASSES
            .iter()
            .map(|class| {
                (
                    *class,
                    self.rows
                        .iter()
                        .filter(|r| r.outcome.class() == *class)
                        .count(),
                )
            })
            .collect()
    }

    /// The rows that are not a document and whose path ends in one of
    /// [`PAGE_EXTENSIONS`]: pages whose links `check` does not read.
    pub fn pages_not_read(&self) -> usize {
        self.rows
            .iter()
            .filter(|r| matches!(r.outcome, Outcome::NotADocument))
            .filter(|r| PAGE_EXTENSIONS.iter().any(|ext| r.path.ends_with(ext)))
            .count()
    }

    /// Counts per resolved kind, in name order, over the **typed** rows only.
    ///
    /// A generated row that resolved a kind (see [`Outcome::node`]) is not
    /// one of these, on purpose: this count is what a check-scoped rule
    /// instantiates over, and a generated row reaches no check. Read
    /// [`Census::generated_kinds`] alongside this one for the population a
    /// kind's declaration actually names, which is the two counts summed.
    pub fn kinds(&self) -> Vec<(String, usize)> {
        Self::fold_kinds(self.rows.iter().filter_map(|row| match &row.outcome {
            Outcome::Typed { kind, .. } => Some(kind.as_str()),
            _ => None,
        }))
    }

    /// Counts per resolved kind, in name order, over the **generated** rows
    /// that declared an identity — the join [`Census::kinds`] cannot make,
    /// because a generated row is never [`Outcome::Typed`].
    ///
    /// This is the other half of a kind's population. `1 typed
    /// decision_register` plus `1 generated decision_register` is what a
    /// reader who greps the corpus for `doc_type: decision_register` finds:
    /// two documents. Before this, the second counted nowhere, and the
    /// census and a grep disagreed about the same kind's population (#409).
    pub fn generated_kinds(&self) -> Vec<(String, usize)> {
        Self::fold_kinds(self.rows.iter().filter_map(|row| match &row.outcome {
            Outcome::Generated {
                kind: Some(kind), ..
            } => Some(kind.as_str()),
            _ => None,
        }))
    }

    /// The fold both counts above share: sort the names, then run-length
    /// encode them. One definition, so the two counts cannot drift into two
    /// different notions of "how a name becomes a count".
    fn fold_kinds<'a>(names: impl Iterator<Item = &'a str>) -> Vec<(String, usize)> {
        let mut names: Vec<&str> = names.collect();
        names.sort_unstable();
        let mut counted: Vec<(String, usize)> = Vec::new();
        for name in names {
            match counted.last_mut() {
                Some((last, count)) if last == name => *count += 1,
                _ => counted.push((name.to_string(), 1)),
            }
        }
        counted
    }

    /// Each declared exclusion that claimed at least one file, in pattern order,
    /// with its reason and the number of files it covers.
    pub fn exclusions(&self) -> Vec<(String, String, usize)> {
        let mut found: Vec<(String, String, usize)> = Vec::new();
        for row in &self.rows {
            let Outcome::Excluded { pattern, reason } = &row.outcome else {
                continue;
            };
            match found.iter_mut().find(|(known, _, _)| known == pattern) {
                Some((_, _, count)) => *count += 1,
                None => found.push((pattern.clone(), reason.clone(), 1)),
            }
        }
        found.sort_by(|a, b| a.0.cmp(&b.0));
        found
    }

    /// The census as text.
    ///
    /// The totals come first and they account for every row, whatever `detail`
    /// then prints. That order is the point: a reader who checks nothing else
    /// can still see the denominator.
    pub fn render(&self, detail: Detail) -> String {
        let mut out = String::new();
        out.push_str(&format!(
            "{} files under the corpus root\n",
            self.rows.len()
        ));
        for (class, count) in self.counts() {
            if count > 0 {
                out.push_str(&format!("  {count:5} {class}\n"));
            }
            // The pages among the files that are not a document, under
            // their own count. `check` reads no link in them, and `survey`
            // does (HW-DR-0173), so the line names the verb (#2446).
            if class == "not a document" {
                let pages = self.pages_not_read();
                if pages > 0 {
                    out.push_str(&format!(
                        "        {pages} of them a .mdx or .markdown page, whose links check does not read: headwater survey reads them\n"
                    ));
                }
            }
        }
        for (kind, count) in self.kinds() {
            out.push_str(&format!("  {count:5} typed {kind}\n"));
        }
        // A generated row that resolved a kind, printed as its own line
        // beside the typed one rather than folded into it: the two rows
        // reach different verbs (a check instantiates over the first and
        // never the second), so a reader who wants the whole population
        // sums them, and a reader who wants what a check reached reads the
        // first line alone. See `Census::generated_kinds`.
        for (kind, count) in self.generated_kinds() {
            out.push_str(&format!("  {count:5} generated {kind}\n"));
        }

        // Each exclusion once, with the count it covers. A rule that covers
        // more of the corpus than its author expected is visible here and
        // nowhere else in the report.
        let exclusions = self.exclusions();
        if !exclusions.is_empty() {
            out.push_str("\nexclusions\n");
            for (pattern, reason, count) in exclusions {
                out.push_str(&format!(
                    "  {count:5} `{}`\n        {}\n",
                    visible(&pattern),
                    visible(&reason)
                ));
            }
        }

        // The paths a language regime lists outside the corpus root, on their
        // own line and in none of the totals above. See [`crate::outside`].
        let outside = self.outside.render();
        if !outside.is_empty() {
            out.push('\n');
            out.push_str(&outside);
        }

        let rows = self.render_rows(detail);
        if !rows.is_empty() {
            out.push('\n');
            out.push_str(&rows);
        }
        out
    }

    /// The rows alone, in path order, with no total above them.
    ///
    /// # Why a second rendering exists, and what it is for
    ///
    /// [`Census::render`] opens with totals, and every one of them is a fold
    /// over the rows below it. A fold does not survive a merge. Two branches
    /// that each add one document both rewrite `386` to `387`. The merge reads
    /// that as one change written twice rather than as two changes, takes it
    /// with no conflict, and produces a file that says 387 for a tree that
    /// holds 388. Neither branch is wrong, the merge is, and no reader of
    /// either branch could have seen it coming.
    ///
    /// A row depends on no other row. Two branches that add two documents
    /// insert two records at two positions, and the merge of them is the
    /// correct census of the merged tree. So a recorded fixture over a corpus
    /// that more than one person edits holds this rendering, and it derives a
    /// total when somebody reads a report rather than storing one beside the
    /// rows. Nothing is asserted less. A total is a function of these rows, so
    /// rows compared exactly are totals compared exactly.
    ///
    /// The same argument is why the two append-only stores are declared
    /// `merge=union`, and it is stated in full under *The shapes a record
    /// takes* in
    /// [what a check can know](../../../../docs/evaluations/what-a-check-can-know.md).
    pub fn render_rows(&self, detail: Detail) -> String {
        let rows: Vec<&Row> = match detail {
            Detail::EveryRow => self.rows.iter().collect(),
            Detail::Exceptions => self
                .rows
                .iter()
                .filter(|row| !matches!(row.outcome, Outcome::Typed { .. }))
                .collect(),
            Detail::Unexplained => self
                .rows
                .iter()
                .filter(|row| {
                    !matches!(
                        row.outcome,
                        Outcome::Typed { .. } | Outcome::Excluded { .. } | Outcome::NotADocument
                    )
                })
                .collect(),
        };
        let mut out = String::new();
        for row in rows {
            // The path and the detail come from the tree and from a document,
            // so a control character in either is written as visible text and
            // never reaches the terminal as an instruction (#1970).
            out.push_str(&format!(
                "{}\n  {}: {}\n",
                visible(&row.path),
                row.outcome.class(),
                visible(&row.outcome.detail())
            ));
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::walk::Exclusion;
    use std::path::Path;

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

    fn fixtures() -> std::path::PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures")
    }

    /// A reader that counts the bytes its caller took from it, in buffers of
    /// a fixed size, as a `BufReader` over a file hands them out.
    struct Counted<'a> {
        bytes: &'a [u8],
        at: usize,
        taken: usize,
    }

    impl Counted<'_> {
        const BUFFER: usize = 64;
    }

    impl std::io::Read for Counted<'_> {
        fn read(&mut self, out: &mut [u8]) -> std::io::Result<usize> {
            let buffer = std::io::BufRead::fill_buf(self)?;
            let n = buffer.len().min(out.len());
            out[..n].copy_from_slice(&buffer[..n]);
            std::io::BufRead::consume(self, n);
            Ok(n)
        }
    }

    impl std::io::BufRead for Counted<'_> {
        fn fill_buf(&mut self) -> std::io::Result<&[u8]> {
            let end = (self.at + Self::BUFFER).min(self.bytes.len());
            self.taken = self.taken.max(end);
            Ok(&self.bytes[self.at..end])
        }
        fn consume(&mut self, amount: usize) {
            self.at += amount;
        }
    }

    fn front_matter_read(source: &[u8]) -> (Vec<u8>, usize) {
        let mut reader = Counted {
            bytes: source,
            at: 0,
            taken: 0,
        };
        let read = front_matter_of(&mut reader).expect("an in-memory read succeeds");
        (read, reader.taken)
    }

    /// The front-matter read stops at the end of the closing fence line, and
    /// the bytes it takes from the file stop at that line plus one buffer, on
    /// a file whose body is a thousand times longer than its block (#2225).
    /// A body line that opens with `---`, a `----` line inside the block, and
    /// a first line that is not a fence each end the read where the split
    /// rule says, and an unclosed block is read to its end.
    #[test]
    fn the_front_matter_read_takes_the_block_and_one_buffer_and_no_more() {
        let block = "---\nid: X\nnote: |\n  ----\n  text\n---\n";
        let body = "\n# X\n\n---\n\nA sentence.\n".repeat(4_000);
        let source = format!("{block}{body}");
        let (read, taken) = front_matter_read(source.as_bytes());
        assert_eq!(read, block.as_bytes(), "the read ends at the closing fence");
        assert!(
            taken <= block.len() + Counted::BUFFER,
            "took {taken} bytes of {} for a block of {}",
            source.len(),
            block.len()
        );
        assert_eq!(
            headwater_doc::split::split(&source).expect("splits").block,
            headwater_doc::split::split(std::str::from_utf8(&read).expect("text"))
                .expect("splits")
                .block,
            "the prefix splits to the block the whole file splits to"
        );

        let crlf = "---\r\nid: X\r\n---\r\nbody\r\n";
        assert_eq!(
            front_matter_read(crlf.as_bytes()).0,
            b"---\r\nid: X\r\n---\r\n"
        );
        let bom = "\u{feff}---\nid: X\n---\nbody\n";
        assert_eq!(
            front_matter_read(bom.as_bytes()).0,
            "\u{feff}---\nid: X\n---\n".as_bytes()
        );
        let empty = "---\n---\nbody\n";
        assert_eq!(front_matter_read(empty.as_bytes()).0, b"---\n---\n");
        let last = "---\nid: X\n---";
        assert_eq!(
            front_matter_read(last.as_bytes()).0,
            last.as_bytes(),
            "a closing fence with no line end closes the block"
        );
        assert_eq!(front_matter_read(b"").0, b"", "an empty file reads empty");

        let bare = format!("# No block\n{body}");
        let (read, taken) = front_matter_read(bare.as_bytes());
        assert_eq!(read, b"# No block\n", "a file with no block costs one line");
        assert!(taken <= "# No block\n".len() + Counted::BUFFER);

        let unclosed = format!("---\nid: X\n{}", "A sentence.\n".repeat(4_000));
        assert_eq!(
            front_matter_read(unclosed.as_bytes()).0,
            unclosed.as_bytes(),
            "an unclosed block is read to its end"
        );
    }

    /// The front-matter read asks the split at most twice, once on the first
    /// line and once at the closing fence, however many lines of the block
    /// open with `---` (#2225). Asking it after each such line made the read
    /// quadratic in them: 100,000 `---- c` lines cost 50 s of CPU.
    #[test]
    fn the_front_matter_read_asks_the_split_once_at_the_fence_and_not_per_dashed_line() {
        let dashed = "  ---- c\n---- c\n----\n--- c\n".repeat(10_000);
        let block = format!("---\nid: X\nnote: |\n{dashed}---\n");
        let source = format!("{block}body\n");
        let mut asked = 0usize;
        let read = front_matter_through(source.as_bytes(), |text| {
            asked += 1;
            headwater_doc::split::split(text)
        })
        .expect("an in-memory read succeeds");
        assert_eq!(read, block.as_bytes(), "the read ends at the closing fence");
        assert!(asked <= 2, "the split was asked {asked} times");

        let not_text = [
            b"---\nid: X\n\xff\n".as_slice(),
            b"---\n",
            dashed.as_bytes(),
        ]
        .concat();
        let mut asked = 0usize;
        let read = front_matter_through(not_text.as_slice(), |text| {
            asked += 1;
            headwater_doc::split::split(text)
        })
        .expect("an in-memory read succeeds");
        assert_eq!(
            read, b"---\nid: X\n\xff\n---\n",
            "a block that is not text ends the read at its fence"
        );
        assert!(asked <= 1, "the split was asked {asked} times");
    }

    fn taxonomy() -> Taxonomy {
        let source = std::fs::read_to_string(fixtures().join("walk.taxonomy.yml"))
            .expect("the walk taxonomy");
        let root = headwater_yaml::load(&source).expect("it loads");
        Taxonomy::read(root.value.as_map().expect("a mapping")).expect("it reads")
    }

    fn corpus() -> Corpus {
        Corpus::new(fixtures(), "walk").excluding(vec![Exclusion::new(
            "walk/excluded/**",
            "a declared exclusion, so that the fixture tree has one",
        )])
    }

    /// No line of the per-row form opens with `::`, and none holds an escape
    /// byte, whatever the tree names (#2069). The walk writes every row path
    /// under the corpus root, so a file named `::warning file=x::y` at the
    /// root gets a row that opens with the root's name. So the root here is a
    /// directory of that name too, which puts `::` at the start of every row. Unix
    /// only, because no Windows file name can hold an escape byte or a colon.
    #[cfg(unix)]
    #[test]
    fn the_per_row_form_writes_a_hostile_path_as_visible_text() {
        let base = Scratch(
            std::env::temp_dir()
                .join("headwater-census-the_per_row_form_writes_a_hostile_path_as_visible_text"),
        );
        let _ = std::fs::remove_dir_all(&base);
        let root = "::warning file=x::y";
        let at = base.join(root);
        std::fs::create_dir_all(&at).expect("the hostile root is made");
        std::fs::write(at.join("a\u{1b}[31m.md"), "no front matter\n").expect("it writes");
        std::fs::write(
            at.join("b\n::error ::forged.md"),
            "---\nid: \u{1b}[2J\n---\n",
        )
        .expect("it writes");
        // The literal name the issue gives, at the corpus root.
        std::fs::write(at.join(root), "no front matter\n").expect("it writes");
        let census = take(&Corpus::new(&*base, root), &taxonomy());
        let rendered = census.render_rows(Detail::EveryRow);
        let _ = std::fs::remove_dir_all(&base);
        assert_eq!(census.rows.len(), 3, "each file gets a row: {rendered}");
        assert!(
            !rendered.contains('\u{1b}'),
            "a row writes an escape byte: {rendered:?}"
        );
        let forged: Vec<&str> = rendered
            .lines()
            .filter(|line| line.trim_start().starts_with("::"))
            .collect();
        assert!(forged.is_empty(), "a row forges a line: {forged:?}");
        assert!(
            rendered.contains("\\x3a:warning file=x::y/a\\x1b[31m.md\n"),
            "the row writes the escaped path: {rendered:?}"
        );
    }

    #[test]
    fn every_row_falls_in_exactly_one_class() {
        let census = take(&corpus(), &taxonomy());
        let counted: usize = census.counts().iter().map(|(_, n)| n).sum();
        assert_eq!(
            counted,
            census.rows.len(),
            "a row fell outside the closed set, so the denominator is wrong"
        );
    }

    #[test]
    fn a_file_with_no_front_matter_is_untyped_and_not_unreadable() {
        let census = take(&corpus(), &taxonomy());
        let row = census
            .rows
            .iter()
            .find(|row| row.path == "walk/spec/no-front-matter.md")
            .expect("the fixture");
        assert!(
            matches!(row.outcome, Outcome::Untyped(Untyped::NoFrontMatter { .. })),
            "{:?}",
            row.outcome
        );
    }

    #[test]
    fn a_shelf_claimed_file_with_no_front_matter_carries_the_shelf_it_sits_on() {
        // `walk/spec/no-front-matter.md` sits on `spec_series`, a heterogeneous
        // shelf, so a kind is not this census's to guess: nothing here reads a
        // discriminator off a file with no facets. `headwater new` still has a
        // shelf to write into, and this is the fact that lets it say so.
        let census = take(&corpus(), &taxonomy());
        let row = census
            .rows
            .iter()
            .find(|row| row.path == "walk/spec/no-front-matter.md")
            .expect("the fixture");
        match &row.outcome {
            Outcome::Untyped(Untyped::NoFrontMatter {
                shelf, placement, ..
            }) => {
                assert_eq!(shelf, "spec_series");
                assert!(
                    matches!(placement, Placement::Admits { .. }),
                    "{placement:?}"
                );
            }
            other => panic!("{other:?}"),
        }
    }

    /// The same file on the same shelf, once the shelf declares a default
    /// kind (#2104). The file takes the default kind when it states nothing,
    /// so placement names that kind, as a homogeneous shelf's does.
    #[test]
    fn a_file_with_no_front_matter_on_a_shelf_with_a_default_kind_is_placed_as_that_kind() {
        let source = std::fs::read_to_string(fixtures().join("walk.taxonomy.yml"))
            .expect("the walk taxonomy")
            .replace(
                "    kinds: [design_spec, decision_register]\n",
                "    kinds: [design_spec, decision_register]\n    default_kind: design_spec\n",
            );
        let root = headwater_yaml::load(&source).expect("it loads");
        let taxonomy = Taxonomy::read(root.value.as_map().expect("a mapping")).expect("it reads");
        let census = take(&corpus(), &taxonomy);
        let row = census
            .rows
            .iter()
            .find(|row| row.path == "walk/spec/no-front-matter.md")
            .expect("the fixture");
        match &row.outcome {
            Outcome::Untyped(Untyped::NoFrontMatter {
                shelf, placement, ..
            }) => {
                assert_eq!(shelf, "spec_series");
                assert_eq!(
                    placement,
                    &Placement::Kind {
                        kind: "design_spec".to_string(),
                        owed: Vec::new(),
                    }
                );
            }
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn a_shelf_claimed_file_on_a_homogeneous_shelf_names_the_kind_and_the_facets_it_owes() {
        // `walk/evaluations/no-front-matter.md` sits on `evaluations`, a
        // homogeneous shelf that declares exactly one kind, so the census can
        // name it, and the caller's facet reader fills what that kind owes.
        let mut census = take(&corpus(), &taxonomy());
        census.owe(&taxonomy(), |kind| match kind {
            "evaluation" => vec!["id".to_string(), "title".to_string()],
            _ => Vec::new(),
        });
        let row = census
            .rows
            .iter()
            .find(|row| row.path == "walk/evaluations/no-front-matter.md")
            .expect("the fixture");
        match &row.outcome {
            Outcome::Untyped(Untyped::NoFrontMatter {
                shelf, placement, ..
            }) => {
                assert_eq!(shelf, "evaluations");
                assert_eq!(
                    placement,
                    &Placement::Kind {
                        kind: "evaluation".to_string(),
                        owed: vec!["id".to_string(), "title".to_string()],
                    }
                );
            }
            other => panic!("{other:?}"),
        }
        let detail = row.outcome.detail();
        assert!(
            detail.contains("open it with a `---` block that gives `id` and `title`"),
            "{detail}"
        );
        assert!(!detail.contains("instead"), "{detail}");
    }

    /// A facet that the folder or the corpus root gives is not owed, whether or
    /// not the shelf lists it as overridable (#2983). Each row is the path of
    /// the shelf, its other declarations, the root in the lock, and the facets
    /// that the author of the untyped file then writes.
    #[test]
    fn an_untyped_file_does_not_owe_a_facet_that_its_place_gives() {
        let all = ["id", "area", "service", "title"];
        for (path, more, root, owed) in [
            ("walk/evaluations/**", "", "other", &all[..]),
            ("walk/{area}/**", "", "other", &["id", "service", "title"]),
            (
                "walk/{area}/**",
                "    overridable: [area]\n",
                "other",
                &["id", "service", "title"],
            ),
            ("walk/evaluations/**", "", "walk", &["id", "area", "title"]),
            ("walk/{area}/**", "", "walk", &["id", "title"]),
        ] {
            let source = format!(
                "kinds:\n  evaluation: {{abstract: false}}\nfacets:\n  service:\n    value_from: root\n    \
                 roots: {{main: {root}}}\nshelves:\n  evaluations:\n    path: \"{path}\"\n    \
                 homogeneous: true\n    kind: evaluation\n{more}"
            );
            let loaded = headwater_yaml::load(&source).expect("it loads");
            let taxonomy =
                Taxonomy::read(loaded.value.as_map().expect("a mapping")).expect("it reads");
            let owing = |required: &[&str]| {
                let mut census = take(&corpus(), &taxonomy);
                census.owe(&taxonomy, |_| strings(required));
                let at = "walk/evaluations/no-front-matter.md";
                let row = census.rows.into_iter().find(|row| row.path == at);
                row.expect("the fixture").outcome
            };
            let case = format!("{path} {more} {root}");
            let detail = owing(&all).detail();
            let list = format!("that gives {}. `headwater new", listed(&strings(owed)));
            assert!(detail.contains(&list), "{case}: {detail}");
            // Where the place gives every facet of the kind, an empty block
            // types the file, and the message asks for no facet.
            let given: Vec<&str> = all.into_iter().filter(|one| !owed.contains(one)).collect();
            let detail = owing(&given).detail();
            assert!(
                detail.contains("open it with a `---` front matter block. `headwater new"),
                "{case}: {detail}"
            );
        }
    }

    fn strings(names: &[&str]) -> Vec<String> {
        names.iter().map(|name| (*name).to_string()).collect()
    }

    #[test]
    fn a_file_on_a_heterogeneous_shelf_is_told_the_discriminator_and_the_kinds() {
        let message = no_front_matter_message(
            "spec_series",
            &Placement::Admits {
                discriminator: "type".to_string(),
                kinds: vec!["spec".to_string(), "rationale".to_string()],
            },
            None,
        );
        assert!(
            message.contains("which admits `spec` and `rationale`")
                && message.contains("whose `type` facet names one of those kinds"),
            "{message}"
        );
        assert!(!message.contains("instead"), "{message}");
    }

    /// A file that is not Markdown, on the one shelf that claims it with a
    /// comment form, is read in that form and meets the steps after step 3
    /// as any document does (HW-DR-0149). The same bytes on a shelf with no
    /// form, or on two tied shelves, stay `not a document`. Each case holds at
    /// both depths, because a comment file is read whole at both.
    #[test]
    fn a_file_on_a_comment_shelf_is_read_in_its_form_at_both_depths() {
        for depth in [Depth::Full, Depth::FrontMatter] {
            let census = take_at(&corpus(), &taxonomy(), depth);
            let outcome = |path: &str| {
                &census
                    .rows
                    .iter()
                    .find(|row| row.path == path)
                    .unwrap_or_else(|| panic!("the fixture {path}"))
                    .outcome
            };
            for path in [
                "walk/scenarios/typed.feature",
                "walk/scenarios/run.sh",
                "walk/scenarios/document.md",
                "walk/drafts/typed.sql",
            ] {
                assert!(
                    matches!(outcome(path), Outcome::Typed { kind, .. } if kind == "evaluation"),
                    "{path} at {depth:?}: {:?}",
                    outcome(path)
                );
            }
            assert!(
                matches!(
                    outcome("walk/scenarios/no-header.feature"),
                    Outcome::Untyped(Untyped::NoFrontMatter { shelf, .. }) if shelf == "scenarios"
                ),
                "{:?}",
                outcome("walk/scenarios/no-header.feature")
            );
            assert!(
                matches!(
                    outcome("walk/scenarios/broken-header.feature"),
                    Outcome::Unreadable(Unreadable::FrontMatter(errors))
                        if errors[0].reason == Reason::UncommentedHeaderLine("#")
                ),
                "{:?}",
                outcome("walk/scenarios/broken-header.feature")
            );
            assert!(
                matches!(
                    outcome("walk/scenarios/marked.yml"),
                    Outcome::Generated { kind: None, .. }
                ),
                "{:?}",
                outcome("walk/scenarios/marked.yml")
            );
            for path in [
                "walk/evaluations/typed.feature",
                "walk/tied/scenario.feature",
            ] {
                assert!(
                    matches!(outcome(path), Outcome::NotADocument),
                    "{path} at {depth:?}: {:?}",
                    outcome(path)
                );
            }
        }
        // The remedy for a file with no header names a header in the shelf's
        // form, never a `---` block, which would break the file's code.
        let census = take(&corpus(), &taxonomy());
        let untyped = census
            .rows
            .iter()
            .find(|row| row.path == "walk/scenarios/no-header.feature")
            .expect("the fixture");
        let detail = untyped.outcome.detail();
        assert!(
            detail.contains("open it with a `# ---` comment header") && !detail.contains("`---` "),
            "{detail}"
        );
        // The typed file carries the document it read, with the identifier
        // its header states.
        let row = census
            .rows
            .iter()
            .find(|row| row.path == "walk/drafts/typed.sql")
            .expect("the fixture");
        let document = row.document.as_ref().expect("a document");
        assert_eq!(
            document
                .facets
                .get("id")
                .and_then(|id| id.as_scalar())
                .map(|id| id.text.as_str()),
            Some("EVAL-FIX-sql")
        );
    }

    #[test]
    fn a_block_that_will_not_load_is_unreadable_and_not_untyped() {
        let census = take(&corpus(), &taxonomy());
        let row = census
            .rows
            .iter()
            .find(|row| row.path == "walk/spec/unterminated.md")
            .expect("the fixture");
        assert!(
            matches!(row.outcome, Outcome::Unreadable(Unreadable::FrontMatter(_))),
            "{:?}",
            row.outcome
        );
    }

    #[test]
    fn a_row_carries_the_document_it_read_and_no_other_row_carries_one() {
        // The graph build reads front matter and prose links off these rows.
        // A phase that opened the file again would be a second read of one
        // corpus, and two reads can disagree.
        let census = take(&corpus(), &taxonomy());
        for row in &census.rows {
            let parsed = row.document.is_some();
            match &row.outcome {
                Outcome::Typed { .. } => assert!(parsed, "{} is typed and empty", row.path),
                Outcome::Untyped(Untyped::NoFrontMatter { .. }) => {
                    assert!(!parsed, "{} has no block to carry", row.path);
                }
                Outcome::Excluded { .. }
                | Outcome::NotADocument
                | Outcome::Unwalkable(_)
                | Outcome::Unreadable(_) => {
                    assert!(!parsed, "{} carries a document nothing read", row.path);
                }
                // A generated row carries a document exactly when it declared
                // one. The kind rides on the document rather than on the
                // marker, so a marked file with no block resolves none, and a
                // resolved kind is what puts the row on the node shelf.
                Outcome::Generated { kind, .. } => {
                    assert!(
                        kind.is_none() || parsed,
                        "{} resolved a kind from a block nothing read",
                        row.path
                    );
                    assert_eq!(
                        kind.is_some(),
                        row.outcome.node().is_some(),
                        "{} disagrees with itself about being a node",
                        row.path
                    );
                }
                Outcome::Untyped(Untyped::Unresolved { .. }) => {}
            }
        }
    }

    /// A row carries a digest exactly when the walk read the file.
    ///
    /// The check layer keys a cache on this number, and a row that carried one
    /// without reading bytes would key a result on a hash of nothing. A row
    /// that read bytes and dropped the digest costs the other way: every
    /// instance over it is a permanent cache miss.
    #[test]
    fn a_row_carries_a_digest_exactly_when_it_read_the_file() {
        let census = take(&corpus(), &taxonomy());
        for row in &census.rows {
            let read = !matches!(
                &row.outcome,
                Outcome::Excluded { .. }
                    | Outcome::NotADocument
                    | Outcome::Unwalkable(_)
                    | Outcome::Unreadable(Unreadable::Io(_))
            );
            assert_eq!(
                row.digest.is_some(),
                read,
                "{} is {} and its digest is {:?}",
                row.path,
                row.outcome.class(),
                row.digest
            );
        }

        // And it is the digest of the file, rather than of anything the census
        // derived from it.
        let row = census
            .rows
            .iter()
            .find(|row| row.path == "walk/spec/typed-by-discriminator.md")
            .expect("the fixture");
        let bytes = std::fs::read(fixtures().join(&row.path)).expect("the fixture reads");
        assert_eq!(row.digest, Some(headwater_hash::digest(&bytes)));
    }

    /// The tree covers every row: a row that read no bytes moves it, a change
    /// of class moves it, and a change of bytes moves it (HW-OBL-0028).
    ///
    /// Each mutation below is one a narrower digest would miss. A typed-only
    /// digest misses the first two, and a digest of paths alone misses the
    /// third and the second.
    #[test]
    fn the_tree_moves_with_every_row_and_with_nothing_else() {
        let census = take(&corpus(), &taxonomy());
        let tree = census.tree_digest();
        assert!(tree.starts_with("sha256:"), "{tree}");
        assert_eq!(tree, census.clone().tree_digest(), "a function of the rows");

        let mut added = census.clone();
        added.rows.push(Row {
            path: "zz-not-a-document.rs".to_string(),
            outcome: Outcome::NotADocument,
            document: None,
            digest: None,
            resolved: None,
        });
        assert_ne!(added.tree_digest(), tree, "a row that read no bytes");

        let mut reclassed = census.clone();
        let typed = reclassed
            .rows
            .iter_mut()
            .find(|row| matches!(row.outcome, Outcome::Typed { .. }))
            .expect("a typed row");
        typed.outcome = Outcome::NotADocument;
        assert_ne!(reclassed.tree_digest(), tree, "a change of class alone");

        let mut edited = census.clone();
        let read = edited
            .rows
            .iter_mut()
            .find(|row| row.digest.is_some())
            .expect("a row that read bytes");
        read.digest = Some(headwater_hash::digest(b"other bytes"));
        assert_ne!(edited.tree_digest(), tree, "a change of bytes alone");

        let mut parsed_away = census.clone();
        for row in &mut parsed_away.rows {
            row.document = None;
        }
        assert_eq!(
            parsed_away.tree_digest(),
            tree,
            "the parse is not an input: the bytes are"
        );
    }

    /// A path cannot forge a row: two corpora that differ give two trees even
    /// when one path holds the separators the other's rows would be joined by.
    ///
    /// The verifier of #1491's HW-OBL-0028 slice built this pair on disk. A
    /// directory named `p.txt<TAB>not a document<TAB>-<NL>docs` holding
    /// `answers/q.txt` gave one row whose path spells the two rows of a corpus
    /// holding `p.txt` and `q.txt`, and an unescaped join stated one tree for
    /// both.
    #[test]
    fn a_path_that_spells_two_rows_is_not_two_rows() {
        let row = |path: &str| Row {
            path: path.to_string(),
            outcome: Outcome::NotADocument,
            document: None,
            digest: None,
            resolved: None,
        };
        let base = take(&corpus(), &taxonomy());
        let class = Outcome::NotADocument.class();
        let two = Census {
            rows: vec![row("docs/answers/p.txt"), row("docs/answers/q.txt")],
            outside: base.outside.clone(),
            marked_outside: Vec::new(),
        };
        let forged = Census {
            rows: vec![row(&format!(
                "docs/answers/p.txt\t{class}\t-\ndocs/answers/q.txt"
            ))],
            outside: base.outside.clone(),
            marked_outside: Vec::new(),
        };
        assert_ne!(
            two.tree_digest(),
            forged.tree_digest(),
            "one row whose path holds a tab and a newline is not two rows"
        );
        let shifted = Census {
            rows: vec![row("docs/answers/p.txt\t"), row("docs/answers/q.txt")],
            outside: base.outside.clone(),
            marked_outside: Vec::new(),
        };
        assert_ne!(
            two.tree_digest(),
            shifted.tree_digest(),
            "a tab at the end of a path"
        );
        // A path that spells the fields with any one separator is held too, so
        // the separator alone is not the defense: the length before each field is.
        let colons = Census {
            rows: vec![row(&format!(
                "docs/answers/p.txt:{class}:-:docs/answers/q.txt"
            ))],
            outside: base.outside.clone(),
            marked_outside: Vec::new(),
        };
        assert_ne!(
            two.tree_digest(),
            colons.tree_digest(),
            "a path that holds `:`"
        );
    }

    /// The outcome this module gained, on the file that motivated it.
    ///
    /// `walk/spec/generated-index.md` sits on a shelf whose kind is chosen by a
    /// discriminator, and it carries no front matter, no identifier and no
    /// section. Every one of those is a contract that shelf's kind requires. It
    /// is a generated row rather than an untyped one, so nothing is reported
    /// against it and nobody is told to type it.
    #[test]
    fn a_marked_file_on_a_shelf_is_generated_and_not_untyped() {
        let census = take(&corpus(), &taxonomy());
        let row = census
            .rows
            .iter()
            .find(|row| row.path == "walk/spec/generated-index.md")
            .expect("the fixture");
        assert!(
            matches!(row.outcome, Outcome::Generated { .. }),
            "{:?}",
            row.outcome
        );
        // The shelf does claim the path, which is what makes the row load
        // bearing: the alternative outcome was available and was not taken.
        assert!(matches!(
            resolve::shelf_for(&row.path, &taxonomy()),
            resolve::ShelfMatch::Matched { .. }
        ));
        let Outcome::Generated {
            projection,
            kind,
            derivation,
        } = &row.outcome
        else {
            unreachable!()
        };
        assert_eq!(projection.as_deref(), Some("shelf_index"));
        // No block, so no kind and no derivation, and so no node. This is the
        // shape every projection that writes a list produces.
        assert_eq!(kind.as_deref(), None);
        assert!(derivation.is_none());
        assert!(row.outcome.node().is_none());
        assert!(row.document.is_none());
    }

    /// A generated file that declares an identity is generated **and** a node.
    ///
    /// The two facts are independent. The marker says who wrote the file, and
    /// [the `headwater generate` contract](../../../../docs/interfaces/headwater-generate.md#the-generated-file-marker)
    /// gives one consequence of it: no check reads the file, because an author
    /// cannot repair its content there. The block says what the file is, and
    /// the graph reads that. A reading of the first as an answer to the second
    /// is what left a projection able to write only a file that nothing cites.
    #[test]
    fn a_marked_file_that_declares_an_identity_is_generated_and_a_node() {
        let census = take(&corpus(), &taxonomy());
        let row = census
            .rows
            .iter()
            .find(|row| row.path == "walk/spec/generated-register.md")
            .expect("the fixture");

        let Outcome::Generated {
            projection,
            kind,
            derivation,
        } = &row.outcome
        else {
            panic!("{:?}", row.outcome)
        };
        assert_eq!(projection.as_deref(), Some("shelf_sections"));
        assert_eq!(kind.as_deref(), Some("decision_register"));
        assert!(derivation.is_some());

        // The row carries what it parsed, which is what the index and the edge
        // builder read. Before this, a marked row carried no document at all.
        assert!(row.document.is_some());
        assert_eq!(
            row.outcome.node().map(|(kind, _)| kind),
            Some("decision_register")
        );

        // And it is still not typed, so no check instantiates over it and the
        // coverage account counts it where it counted it before.
        assert!(!matches!(row.outcome, Outcome::Typed { .. }));
        assert_eq!(row.outcome.class(), "generated");
    }

    /// The same row, and the two joins #409 found it missing from.
    ///
    /// [`Census::kinds`] folds only [`Outcome::Typed`] rows, so a generated
    /// row that resolved a kind — this one, `decision_register` — was
    /// invisible to the per-kind census even though [`Outcome::node`]
    /// already treats it as a graph node under that same kind. And
    /// [`Outcome::detail`] printed only the projection, `shelf_sections`,
    /// never the resolved kind, so a reader looking at the row-by-row detail
    /// could not join it back to the kind count it was missing from either.
    #[test]
    fn a_generated_member_reaches_the_kind_count_and_names_it_in_the_row() {
        let census = take(&corpus(), &taxonomy());

        // The join: a reader who sums `kinds()` and `generated_kinds()` for
        // `decision_register` gets the same count a grep for
        // `doc_type: decision_register` over this fixture tree would.
        assert_eq!(
            census
                .generated_kinds()
                .into_iter()
                .find(|(kind, _)| kind == "decision_register"),
            Some(("decision_register".to_string(), 1)),
            "{:?}",
            census.generated_kinds()
        );

        // The row: the detail line names the kind it resolved, not only the
        // projection that wrote it.
        let row = census
            .rows
            .iter()
            .find(|row| row.path == "walk/spec/generated-register.md")
            .expect("the fixture");
        let detail = row.outcome.detail();
        assert!(detail.contains("decision_register"), "{detail}");
        assert!(detail.contains("shelf_sections"), "{detail}");
    }

    /// The false positive that would cost the most.
    ///
    /// A document that names the marker in its prose is an authored document,
    /// and this repository's own specification is one. Classifying it as
    /// generated would drop it out of every check silently, which is the shape
    /// of defect [the assurance model](../../../../docs/spec/assurance-model.md) exists to
    /// prevent.
    #[test]
    fn a_document_that_quotes_the_marker_below_the_first_line_stays_typed() {
        let census = take(&corpus(), &taxonomy());
        let row = census
            .rows
            .iter()
            .find(|row| row.path == "walk/spec/quotes-the-marker.md")
            .expect("the fixture");
        assert!(
            matches!(&row.outcome, Outcome::Typed { kind, .. } if kind == "design_spec"),
            "{:?}",
            row.outcome
        );
    }

    #[test]
    fn a_declared_exclusion_outranks_what_the_engine_would_work_out() {
        // The same broken document, once on a shelf and once under an
        // exclusion. The corpus's own statement about a file wins, and the row
        // says which rule made the statement.
        let census = take(&corpus(), &taxonomy());
        let row = census
            .rows
            .iter()
            .find(|row| row.path == "walk/excluded/unterminated.md")
            .expect("the fixture");
        assert!(
            matches!(row.outcome, Outcome::Excluded { .. }),
            "{:?}",
            row.outcome
        );
    }

    /// The brief form leaves out each excluded row and each row that is not a
    /// document, and nothing else that [`Detail::Exceptions`] writes. The
    /// `exclusions` block still counts the first (#1989), and the totals line
    /// `not a document` still counts the second (#2393).
    #[test]
    fn the_unexplained_form_is_the_exceptions_less_each_excluded_row() {
        let census = take(&corpus(), &taxonomy());
        let dropped: Vec<&Row> = census
            .rows
            .iter()
            .filter(|row| {
                matches!(
                    row.outcome,
                    Outcome::Excluded { .. } | Outcome::NotADocument
                )
            })
            .collect();
        assert!(
            dropped
                .iter()
                .any(|row| matches!(row.outcome, Outcome::Excluded { .. })),
            "the fixture excludes a file"
        );
        assert!(
            dropped
                .iter()
                .any(|row| matches!(row.outcome, Outcome::NotADocument)),
            "the fixture holds a file that is not a document"
        );
        let exceptions = census.render_rows(Detail::Exceptions);
        let brief = census.render_rows(Detail::Unexplained);
        for row in &dropped {
            assert!(
                exceptions.contains(&format!("{}\n  {}:", row.path, row.outcome.class())),
                "the exceptions form writes the row {}",
                row.path
            );
            assert!(
                !brief.contains(&format!("{}\n", row.path)),
                "the brief form writes the row {}:\n{brief}",
                row.path
            );
        }
        let expected: String = exceptions
            .split_inclusive('\n')
            .collect::<Vec<_>>()
            .chunks(2)
            .filter(|row| {
                !row[1].starts_with("  excluded:") && !row[1].starts_with("  not a document:")
            })
            .map(|row| row.concat())
            .collect();
        assert_eq!(brief, expected, "the brief form moved another row");
        assert!(
            !brief.is_empty(),
            "the fixture has an exception that is neither excluded nor not a document"
        );
        let report = census.render(Detail::Unexplained);
        assert!(
            report.contains("\nexclusions\n"),
            "the brief form keeps the count for each pattern"
        );
        let not_a_document = census
            .counts()
            .into_iter()
            .find(|(class, _)| *class == "not a document")
            .map(|(_, count)| count)
            .unwrap();
        assert!(
            report.contains(&format!("{not_a_document:5} not a document\n")),
            "the brief form keeps the count of files that are not documents:\n{report}"
        );
    }

    /// A `.mdx` or `.markdown` page that the census counts as not a document
    /// gets one line under the class counts, which gives their count and names
    /// `headwater survey`, the verb that reads their links (#2446). A `.png` in
    /// the same class is not in the count, even where its name holds `.mdx`,
    /// nor is a page whose extension is upper case, nor is a page the author excluded,
    /// and with no such page the line is absent.
    #[test]
    fn a_page_that_check_does_not_read_is_counted_and_survey_is_named() {
        let base = Scratch(std::env::temp_dir().join(
            "headwater-census-a_page_that_check_does_not_read_is_counted_and_survey_is_named",
        ));
        let _ = std::fs::remove_dir_all(&base);
        let at = base.join("docs");
        std::fs::create_dir_all(&at).expect("the root is made");
        std::fs::write(at.join("a.md"), "no front matter\n").expect("it writes");
        std::fs::write(
            at.join("b.mdx"),
            "---\ntitle: B\n---\n\nSee [the missing page](missing.md).\n",
        )
        .expect("it writes");
        std::fs::write(at.join("c.markdown"), "# C\n\n[x](y.md)\n").expect("it writes");
        std::fs::write(at.join("d.mdx"), "# D\n").expect("it writes");
        // An upper-case extension is not a page: the census tests exact lower
        // case, as survey does.
        std::fs::write(at.join("UP.MDX"), "# Up\n").expect("it writes");
        // An image whose name holds `.mdx` but does not end in it.
        std::fs::write(at.join("diagram.mdx.png"), b"\x89PNG\r\n").expect("it writes");
        let corpus = || {
            Corpus::new(&*base, "docs").excluding(vec![Exclusion::new(
                "docs/d.mdx",
                "a page the author took out of the census",
            )])
        };
        let with_page = take(&corpus(), &taxonomy()).render(Detail::Unexplained);
        std::fs::rename(at.join("b.mdx"), at.join("b.txt")).expect("it renames");
        std::fs::rename(at.join("c.markdown"), at.join("c.txt")).expect("it renames");
        let without_page = take(&corpus(), &taxonomy()).render(Detail::Unexplained);
        let _ = std::fs::remove_dir_all(&base);
        assert!(
            with_page.contains(
                "      4 not a document\n        2 of them a .mdx or .markdown page, whose links check does not read: headwater survey reads them\n"
            ),
            "the line counts the two pages under the class count:\n{with_page}"
        );
        assert_eq!(
            with_page.matches("headwater survey").count(),
            1,
            "the line is written once:\n{with_page}"
        );
        assert!(
            without_page.contains("      4 not a document\n"),
            "the renamed files are still not a document:\n{without_page}"
        );
        assert!(
            !without_page.contains("headwater survey"),
            "no page, so no line:\n{without_page}"
        );
    }
}
