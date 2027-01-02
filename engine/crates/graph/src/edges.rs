// SPDX-License-Identifier: Apache-2.0
//! Edges: a `relations:` block resolved against the index and the resolvers.
//!
//! # The identity of an edge
//!
//! [Q4](../../../../docs/spec/decisions.md#q4--relation-storage) fixes it:
//! the source identifier, the relation name, and the normalized target. Two
//! consequences follow from that sentence and both are enforced here. List
//! order carries no meaning, so nothing downstream may read it. A repeated
//! triple in one document is an error, because the second one adds no edge and
//! the author meant something by writing it.
//!
//! # The authored form, and the sugar
//!
//! An entry is a target reference, or a mapping with `to:` and instance
//! attributes. The scalar is sugar for the mapping, and both produce the same
//! edge ([the conceptual model](../../../../docs/spec/conceptual-model.md#the-authored-form)).
//! A single entry and a sequence of one are also the same thing: `supersedes:
//! DR-0031` and `supersedes: [DR-0031]` differ in YAML and not in the corpus.
//!
//! # Either half may be the one that is written
//!
//! A relation declares an inverse, and an author may write either name. This
//! corpus writes both: `cites_evidence` on the citing document and `cited_by`
//! on the cited one, 81 times each. So the *authored* direction and the
//! *declared* direction are two different things, and an edge carries both.
//! The two halves of one reciprocal pair normalize to one triple through
//! [`Edge::declared_triple`], which is what lets a reciprocity check find the
//! half that is missing without knowing which name an author reached for.
//!
//! # What decides whether a target is a document or an anchor
//!
//! The declaration does. [The conceptual model](../../../../docs/spec/conceptual-model.md#external-anchor)
//! says a relation endpoint is a declared kind or a declared anchor kind and
//! never a bare string, so the endpoint set at the authored target end says
//! which. Where that set holds both — `traces_to` declares `to: [governed_document,
//! code_path]` — the index is consulted first and the resolvers after it. That
//! order is an engine decision and no document states it, so
//! [Open obligations](../../../../docs/spec/open-obligations.md)
//! carries it. The index matches an identifier and never a path, so a path
//! reaches the resolvers. Where the `source-tree` resolver binds it as one
//! literal pattern, and that pattern is the path of a typed document with an
//! identifier, the target binds to nothing and names the identifier to write
//! instead ([`Unbound::DocumentByPath`], #1410). A target is an identifier
//! ([Q4](../../../../docs/decisions/0004-relation-storage.md)), and an anchor
//! onto that file would give the document a second name. Where no anchor kind
//! binds the path, the target names that document too, also where the document
//! has no identifier yet (#2862). A wildcard, a list,
//! a file with no `id` key or no kind, and a relation that admits only
//! anchors keep the anchor. Two anchor kinds that both claim one string are
//! reported as a tie and bound to neither, on the precedent that
//! [`headwater_census::resolve`] set for two shelves of equal specificity.

use crate::anchors::{Binding, Resolvers, Revision};
use crate::declarations::{Declarations, Direction};
use crate::index::Index;
use crate::Config;
use headwater_census::census::Census;
use headwater_meta::pattern::Pattern;
use headwater_yaml::core_schema::as_null;
use headwater_yaml::{Entry, Mapping, Span, Value};
use std::collections::HashSet;

/// A declared edge, resolved.
#[derive(Clone, Debug)]
pub struct Edge {
    /// The document that declared it.
    pub source: Source,
    /// The relation name as the author wrote it, which may be the inverse.
    pub name: String,
    /// The relation type that name resolves to.
    pub declared: String,
    pub direction: Direction,
    /// The target as written, before anything normalized it. A list entry is
    /// its members joined by `, `, which a reader can print and nothing can
    /// split again: a member may hold a comma itself.
    pub raw_target: String,
    /// The members of the target as written, one per list member, in the
    /// author's order. A scalar entry is a list of one. `raw_target` is these
    /// joined by `, `, and this is the form that survives a comma inside a
    /// member (#1092).
    pub raw_targets: Vec<String>,
    pub target: Target,
    /// Instance attributes: every key of the entry except `to`.
    pub attributes: Vec<Entry>,
    /// What the relation type declares about who pays for an edge of it, copied
    /// here from the declaration so that a reader of one edge does not have to
    /// hold the taxonomy as well.
    ///
    /// [Q4](../../../../docs/decisions/0004-relation-storage.md) puts the value
    /// on the relation type, so two edges of one relation carry one value here
    /// whatever wrote them. A scaffolded `supersedes` and a hand-typed one are
    /// one string on disk, and this field says so rather than implying a
    /// per-edge provenance that nothing records. What it does separate is a
    /// relation an importer may write from one it may not, and
    /// `headwater_import` refuses every relation whose value is not `import`.
    pub created_by: Option<String>,
    /// The entry that declared this edge, which is where a finding about it
    /// anchors. It is the list element rather than the relation name, so a
    /// document with eight targets under one relation reports at the one that
    /// is wrong.
    pub span: Span,
}

/// The instance attribute that carries the routing cue of an edge.
///
/// [Q20](../../../../docs/decisions/0020-where-scent-lives.md) puts a cue on
/// the relation instance rather than on the relation type, so it is a key of
/// [`Edge::attributes`] and never a facet. The name is here because two
/// components read it: a traversal serves the cue where one exists, and
/// `taxonomy audit` counts the halves that carry one.
pub const CUE: &str = "cue";

/// The instance attribute that carries the pinned revision an imported edge was
/// checked against.
///
/// [The taxonomy model](../../../../docs/spec/taxonomy-model.md#instance-attributes-and-which-end-owns-each-one)
/// declares it by this name, owned by the edge. It is here beside [`CUE`] for
/// the reason [`CUE`] is here: two crates read it and neither may depend on the
/// other. `headwater_import::write` writes it, `headwater_check::suspect`
/// compares it against the revision the resolver answered with, and
/// `headwater-import` already depends on `headwater-check`, so the name has to
/// sit under both of them.
pub const VERIFIED_REVISION: &str = "verified_revision";

/// The instance attribute that says how a [`VERIFIED_REVISION`] was recorded.
///
/// `headwater check --fix --baseline` writes the value [`BASELINE`] here when it
/// stamps a digest that nobody read against the target (#2016), so a baseline
/// stays distinguishable from a stamp that records a reading. A stamp that
/// records a reading writes no value here and drops one that stands. The name
/// is here beside [`VERIFIED_REVISION`] for the reason that one is here: the
/// check crate writes and reads it, and `headwater explain` reads it.
pub const VERIFIED_AS: &str = "verified_as";

/// The value of [`VERIFIED_AS`] on a baseline stamp.
pub const BASELINE: &str = "baseline";

/// The declaring end of an edge.
#[derive(Clone, Debug)]
pub struct Source {
    pub id: String,
    pub path: String,
    pub kind: String,
    /// The span of the facet that chose the kind, from the census's own
    /// derivation. An endpoint-violation finding anchors here rather than at
    /// the top of the file.
    pub kind_span: Option<Span>,
}

impl Source {
    /// The name that a report gives this document. See [`name_of`].
    pub fn name(&self) -> &str {
        name_of(&self.id, &self.path)
    }
}

/// The name of a document: its `id`, or its path where the `id` is blank.
///
/// A blank `id` names nothing, so a report that printed it named no document,
/// and two documents that have one were one end of one edge (#2910). The name
/// is to print and to compare. It is never an identifier to write: a patch
/// tests the `id` itself.
pub fn name_of<'a>(id: &'a str, path: &'a str) -> &'a str {
    match id.trim().is_empty() {
        true => path,
        false => id,
    }
}

/// What the target end resolved to.
#[derive(Clone, Debug)]
pub enum Target {
    /// A document of the corpus, and so a node of the graph.
    Document {
        id: String,
        path: String,
        kind: String,
    },
    /// An external anchor, normalized by the resolver that owns its kind.
    Anchor {
        anchor_kind: String,
        resolver: String,
        /// The identity of the anchor node: the normalized patterns, sorted,
        /// and joined by `, ` where there is more than one
        /// ([HW-DR-0074](../../../../docs/decisions/0074-a-code-path-anchor-is-a-pattern-over-the-tree-and-it-binds-when-the-pattern-matches-at-least-one-entry.md)).
        /// A value with no wildcard is one pattern, so this is that one
        /// normalized string, exactly as before a pattern language reached
        /// this anchor kind.
        normalized: String,
        /// The corpus exclusion that claims the target, when one does. Only
        /// ever set for a single, literal pattern: a list, or a pattern with a
        /// wildcard, drops an excluded hit from its matched set instead of
        /// naming one exclusion for the whole anchor. See
        /// [`crate::anchors::Binding::Resolved`].
        excluded_by: Option<String>,
        /// What the resolver's source says the target is at now, carried
        /// through from [`crate::anchors::Binding::Resolved`]: a snapshot's
        /// pinned revision, or `source-tree`'s digest of the bytes the anchor
        /// matched ([`crate::anchors::tree_revision`]). An anchor that holds
        /// more than one pattern carries one value over the union of every
        /// member's matched entries, from [`crate::anchors::Resolver::revision_of`].
        /// In the target of an [`Edge`], a `source-tree` value leaves out the
        /// document that declares the edge, though `patterns` still holds it:
        /// see [`Edge::left_out`] (#2982).
        /// `None` for every other resolver, for a literal that names a
        /// directory, and for a match that holds no regular file (#1269).
        revision: Revision,
        /// One entry per pattern the anchor holds, in the identity order
        /// above. A value with no wildcard is one anchor with one member here.
        /// `headwater explain` reads each member's own matched count, and the
        /// union of every member's matched set is what a cached verdict has to
        /// hold in its key ([HW-OBL-0117](../../../../docs/obligations/0117-a-cached-verdict-about-an-anchor-survives-the-change-that-falsifies-it.md)):
        /// [`Target::resolution`] is the derived `Debug` of this whole
        /// variant, so this field reaching the key needs no separate wiring.
        patterns: Vec<PatternMember>,
    },
    /// The source withheld the target under a declared export filter. Never a
    /// defect, and never counted as one.
    Withheld {
        anchor_kind: String,
        profile: String,
    },
    /// Nothing bound it, and the variant says whose defect that is.
    Unbound(Unbound),
}

/// One pattern of an anchor, with what it reached.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PatternMember {
    /// The pattern as the resolver normalized it. For a target that names a
    /// region, the path part alone, so that a query about a path reaches the
    /// edge through [`Target::reaches`] with no rule of its own
    /// ([HW-DR-0126](../../../../docs/decisions/0126-a-governs-edge-can-end-at-a-region-of-a-file-that-the-engine-s-own-headwater-region-markers-bound.md)).
    pub pattern: String,
    /// The region of the file at `pattern` that the edge ends at, where the
    /// target named one with `#<name>`, and `None` for a whole entry. See
    /// [`crate::anchors::split_region`].
    pub region: Option<String>,
    /// The tree entries this one pattern matched, sorted and with no
    /// duplicate, straight from [`crate::anchors::Binding::Resolved::matched`].
    pub matched: Vec<String>,
    /// Whether the target opens with [`crate::anchors::CONSUMER`], so that the
    /// pattern is for the consumers of this corpus and can match nothing here
    /// ([HW-DR-0210](../../../../docs/decisions/0210-a-governs-pattern-that-opens-with-consumer-is-for-the-consumers-of-the-corpus-and-can-match-nothing-here.md)).
    /// `pattern` holds no mark.
    pub consumer: bool,
    /// The revision the resolver gave this one pattern, from
    /// [`crate::anchors::Binding::Resolved::revision`]. The graph states what
    /// the resolver said, and a rule decides what a `None` means. Where
    /// `matched` holds the document that declares the edge, it is the value
    /// over the other entries ([`Edge::left_out`]).
    pub revision: Revision,
}

/// Why a target bound to nothing. The set is closed, and two of its members
/// send an author to two different files.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Unbound {
    /// No document and no anchor carries this string. Fix this link.
    ///
    /// `also_tried` carries what each anchor kind said, because a relation that
    /// admits both a document and an anchor consulted both, and a report that
    /// named only one of them would read as though the other was never asked.
    ///
    /// `path` says that the string is a path and so can be no identifier: see
    /// [`is_a_path`]. The advice then offers no identifier to mint (#2910).
    NoSuchTarget { also_tried: Vec<String>, path: bool },
    /// A document carries it, and the census gave that document no kind. Fix
    /// that document: only a typed document can be an edge endpoint, because
    /// both ends of a declared relation are kinds.
    NotTyped {
        path: String,
        class: &'static str,
        detail: String,
        /// The `id` that the document writes, where the target is its path
        /// and not its identifier. It can be blank. The link needs a repair
        /// too then (#2862).
        by_path: Option<String>,
    },
    /// The anchor kind is declared, and its resolver is not one this run has.
    /// [The taxonomy model](../../../../docs/spec/taxonomy-model.md#behavior-at-the-limits):
    /// an anchor that no resolver claims is a finding.
    NoResolver {
        anchor_kind: String,
        resolver: String,
    },
    /// A resolver ran and reported a defect in the anchor.
    AnchorUnresolved { anchor_kind: String, why: String },
    /// Two anchor kinds claim one string, so the target has two identities.
    AmbiguousAnchor { anchor_kinds: Vec<String> },
    /// The relation admits no document and more than one anchor kind, and
    /// every one of them refused the string. `refusals` is what each said, in
    /// declaration order.
    ///
    /// One relation can route into several sources by identifier
    /// ([HW-DR-0127](../../../../docs/decisions/0127-a-harvests-entry-reads-a-corpus-in-the-same-repository-live-and-every-corpus-in-a-repository-is-checked-for-an-identifier-clash.md)),
    /// and an identifier that no source admits is then a defect of the link
    /// that every source has to be named for. Before this variant the first
    /// refusal stood for all of them, so the report read as though one
    /// source had been asked (#2219).
    NoAnchorAdmits {
        anchor_kinds: Vec<String>,
        refusals: Vec<String>,
    },
    /// The string is the path of a typed document, under a relation that
    /// admits a document. `id` is blank where the document has no identifier
    /// that a relation can name, and that document is then the first repair
    /// (#2862). Otherwise fix this link: a target is an
    /// identifier ([Q4](../../../../docs/decisions/0004-relation-storage.md)),
    /// and binding the path as an anchor would give one document a second name
    /// at the target end (#1410). `path` is the document's own path. The
    /// string written can be a symlink onto it, or a path through a symlinked
    /// directory, and it still names the document (#1417).
    DocumentByPath { id: String, path: String },
    /// Two or more typed documents hold this string as their `id`, and no
    /// identifier scheme covers it, so it is a name another tool owns and not
    /// an identifier of this corpus
    /// ([HW-DR-0166](../../../../docs/decisions/0166-an-id-value-is-a-claimed-identifier-only-where-a-scheme-covers-it.md)).
    /// No duplicate report compares such a value, so the edge that names it is
    /// where the clash is reported. Binding to the first in path order would
    /// be a silent choice. `paths` is every holder, in path order.
    AmbiguousName { id: String, paths: Vec<String> },
}

impl std::fmt::Display for Unbound {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Unbound::NoSuchTarget { also_tried, .. } if also_tried.is_empty() => {
                write!(f, "resolves to nothing at all")
            }
            Unbound::NoSuchTarget { also_tried, .. } => write!(
                f,
                "resolves to nothing at all, and {}",
                also_tried.join("; ")
            ),
            Unbound::NotTyped {
                path,
                class,
                detail,
                ..
            } => write!(f, "names {path}, which is {class}: {detail}"),
            Unbound::NoResolver {
                anchor_kind,
                resolver,
            } => write!(
                f,
                "`{anchor_kind}` names the resolver `{resolver}`, which this run does not have"
            ),
            Unbound::AnchorUnresolved { anchor_kind, why } => write!(f, "`{anchor_kind}`: {why}"),
            Unbound::AmbiguousAnchor { anchor_kinds } => write!(
                f,
                "{} both claim this string, so it has two identities",
                anchor_kinds.join(" and ")
            ),
            Unbound::NoAnchorAdmits {
                anchor_kinds,
                refusals,
            } => write!(
                f,
                "is admitted by none of the {} anchor kinds this relation names: {}",
                anchor_kinds.len(),
                refusals.join("; ")
            ),
            Unbound::DocumentByPath { id, path } if id.trim().is_empty() => write!(
                f,
                "is the path of {path}, which has no identifier, and a relation names a document by its identifier"
            ),
            Unbound::DocumentByPath { id, path } => write!(
                f,
                "is the path of `{id}` ({path}), and a relation names a document by its identifier"
            ),
            Unbound::AmbiguousName { id, paths } => write!(
                f,
                "names {} documents, {}, and no identifier scheme covers `{id}`",
                paths.len(),
                paths.join(" and ")
            ),
        }
    }
}

/// What a `relations:` block declared that the graph could not use.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Problem {
    /// The block is not a mapping of relation names.
    BlockNotAMapping(&'static str),
    /// A key of the block is neither a relation nor any relation's inverse.
    UnknownRelation { name: String },
    /// An entry is neither a target reference nor a mapping with `to`.
    EntryNotUsable {
        relation: String,
        found: &'static str,
    },
    /// A mapping entry with no `to`, so it names no target.
    NoTarget { relation: String },
    /// The same triple twice in one document. The second adds no edge, and Q4
    /// makes it an error rather than a duplicate to drop quietly.
    RepeatedTriple {
        relation: String,
        target: String,
        /// The members of the second entry as written. They can differ from
        /// the first in the mark of a pattern for the consumers (HW-DR-0210).
        raws: Vec<String>,
    },
    /// The declaring document has no identifier, so no edge of it has a source.
    SourceHasNoIdentifier,
}

impl std::fmt::Display for Problem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Problem::BlockNotAMapping(found) => {
                write!(f, "`relations` is {found}, and it names relation types")
            }
            Problem::UnknownRelation { name } => {
                write!(f, "`{name}` is neither a declared relation nor a declared inverse")
            }
            Problem::EntryNotUsable { relation, found } => write!(
                f,
                "an entry of `{relation}` is {found}, and an entry is a target or a mapping with `to`"
            ),
            Problem::NoTarget { relation } => {
                write!(f, "an entry of `{relation}` declares no `to`, so it names no target")
            }
            Problem::RepeatedTriple { relation, target, .. } => write!(
                f,
                "`{relation}` names {target} twice, and the second declares no second edge"
            ),
            Problem::SourceHasNoIdentifier => write!(
                f,
                "this document declares edges and no identifier, so none of them has a source"
            ),
        }
    }
}

/// One problem, and the document it is about.
#[derive(Clone, Debug)]
pub struct Reported {
    pub path: String,
    pub span: Option<Span>,
    pub problem: Problem,
}

impl Edge {
    /// The path the edge's `source-tree` digest leaves out where a pattern
    /// matches it: the document that declares the edge. A stamp is written
    /// into that document, so a digest over it would be falsified by its own
    /// record (#2982). `None` for another resolver, and for a region target,
    /// whose digest covers the region's bytes alone.
    ///
    /// Every reader of what the digest covers asks this, so the value, the
    /// files a change is said to name and the touched files agree.
    pub fn left_out(&self) -> Option<&str> {
        self.target
            .leaves_out_its_declarer()
            .then_some(self.source.path.as_str())
    }

    /// The identity Q4 gives an edge: source, relation name, normalized target.
    ///
    /// Each document end is its [`name_of`], so two documents with a blank
    /// `id` declare two edges.
    pub fn triple(&self) -> (&str, &str, String) {
        (self.source.name(), &self.name, self.normalized_target())
    }

    /// The same edge in the direction its relation declares.
    ///
    /// Two reciprocal halves written from their two ends produce one value
    /// here, which is how a later check finds the half nobody wrote.
    pub fn declared_triple(&self) -> Option<(String, String, String)> {
        let Target::Document { id, path, .. } = &self.target else {
            return None;
        };
        let source = self.source.name().to_string();
        let target = name_of(id, path).to_string();
        Some(match self.direction {
            Direction::AsDeclared => (source, self.declared.clone(), target),
            Direction::Inverse => (target, self.declared.clone(), source),
        })
    }

    /// The target after the thing that owns its identity normalized it.
    ///
    /// A document whose `id` is blank is its path ([`name_of`]). An identifier
    /// is its own normal form: [authoring and lifecycle](../../../../docs/spec/authoring-and-lifecycle.md) mints it once and never
    /// reuses it. An anchor string is whatever its resolver made of it. The
    /// path of a document, which binds to nothing (#1410), keeps the normalized
    /// path the resolver made of it, so that two spellings of one path are
    /// still one target written twice, as they were when both bound as one
    /// anchor.
    pub fn normalized_target(&self) -> String {
        match &self.target {
            Target::Document { id, path, .. } => name_of(id, path).to_string(),
            Target::Anchor { normalized, .. } => normalized.clone(),
            Target::Unbound(Unbound::DocumentByPath { path, .. }) => path.clone(),
            Target::Withheld { .. } | Target::Unbound(_) => self.raw_target.clone(),
        }
    }

    pub fn is_bound(&self) -> bool {
        !matches!(self.target, Target::Unbound(_))
    }

    /// The scalar value of the instance attribute `name`, where the entry
    /// carries one. A key that holds no scalar reads as absent.
    pub fn attribute(&self, name: &str) -> Option<&str> {
        self.attributes
            .iter()
            .find(|entry| entry.key.value == name)
            .and_then(|entry| entry.value.value.as_scalar())
            .map(|scalar| scalar.text.as_str())
    }

    /// The revision this edge records as the one a person verified it
    /// against: the scalar value of its [`VERIFIED_REVISION`] attribute.
    pub fn verified_revision(&self) -> Option<&str> {
        self.attributes
            .iter()
            .find(|entry| entry.key.value == VERIFIED_REVISION)
            .and_then(|entry| entry.value.value.as_scalar())
            .map(|scalar| scalar.text.as_str())
    }

    /// Whether the recorded [`VERIFIED_REVISION`] is a baseline, which
    /// records no reading: the edge carries [`VERIFIED_AS`] with the value
    /// [`BASELINE`].
    pub fn verified_as_baseline(&self) -> bool {
        self.attributes
            .iter()
            .find(|entry| entry.key.value == VERIFIED_AS)
            .and_then(|entry| entry.value.value.as_scalar())
            .is_some_and(|scalar| scalar.text == BASELINE)
    }

    /// The recorded and the current revision, when the edge is suspect.
    ///
    /// Suspect means both values are present and they differ. An edge that
    /// recorded no revision is not suspect, and neither is an anchor whose
    /// resolver states none, such as a literal that names a directory. This is
    /// the one comparison: `headwater_check::suspect` reports what it answers,
    /// and `headwater route` names it on the pointer of a governing document
    /// (#953), so the two can never disagree about which edge went stale.
    pub fn suspect_revisions(&self) -> Option<(&str, &str)> {
        let Target::Anchor { revision, .. } = &self.target else {
            return None;
        };
        let verified = self.verified_revision()?;
        let current = revision.get()?;
        // The read-compatibly rule (#2277): a stamp in the form an engine
        // before the LF fold wrote, over today's bytes, is not suspect.
        // [`Self::legacy_stamp`] names it.
        (verified != current && Some(verified) != revision.legacy()).then_some((verified, current))
    }

    /// The recorded and the current revision, where the recorded one is the
    /// legacy value of today's bytes ([`Revision::legacy`]): the digest an
    /// engine before #2277 wrote, which hashed each text file with its `\r\n`
    /// kept. Such an edge is not suspect, and `relation.target.suspect`
    /// reports it at `Info` with a patch that rewrites the stamp.
    pub fn legacy_stamp(&self) -> Option<(&str, &str)> {
        let Target::Anchor { revision, .. } = &self.target else {
            return None;
        };
        let verified = self.verified_revision()?;
        let current = revision.get()?;
        (verified != current && Some(verified) == revision.legacy()).then_some((verified, current))
    }
}

impl Target {
    /// What binding this target string reached, in full, as one line.
    ///
    /// [`Edge::normalized_target`] is the identity of an edge and this is not
    /// that. The identity of an anchor edge is the string the resolver made of
    /// the target, and it is the **same string** whether the resolver bound it
    /// or refused it: an unbound target falls back to the raw text, and a path
    /// anchor normalizes to that text. So two runs over two trees, one holding
    /// the file and one not, produce one identity and two verdicts.
    ///
    /// A cache key needs the second value rather than the first.
    /// [The check layer](../../../../docs/spec/check-layer.md#the-read-set-and-what-a-merge-does-to-a-verdict)
    /// puts "the content hash of every document **and edge** that an instance
    /// read" in a read set, and a read set is a list of corpus paths. An anchor
    /// names something outside the corpus, so no path in that list moves when
    /// the anchor's target moves, and this value is the only thing in a key
    /// that names it.
    ///
    /// **It is the derived `Debug`, and that is the point.** The value has to
    /// be total over the type: a variant or a field that this rendering omits
    /// is an input that a key omits, which is the correctness bug [the check layer](../../../../docs/spec/check-layer.md) names
    /// and the one this method exists for. A hand-written arm per variant is a
    /// second statement of the shape of [`Target`], and the next variant added
    /// beside it would key nothing new while compiling clean. The compiler
    /// writes this one, so it cannot fall behind the type.
    ///
    /// The format is not a stable one, and it does not need to be. Nothing
    /// reads this back: it is hashed into a key, and a rustc that renders it
    /// differently costs one uncached run, which is the direction
    /// [`headwater_check`'s cache](../../../../docs/spec/check-layer.md#determinism-concretely)
    /// resolves every doubtful case in.
    pub fn resolution(&self) -> String {
        format!("{self:?}")
    }

    /// Whether this anchor's pattern set reaches `path`: some pattern it holds
    /// matches it.
    ///
    /// [HW-DR-0074](../../../../docs/decisions/0074-a-code-path-anchor-is-a-pattern-over-the-tree-and-it-binds-when-the-pattern-matches-at-least-one-entry.md):
    /// "A query about a path matches the path against every pattern of every
    /// anchor and never against the string." This recompiles each pattern
    /// rather than reading [`PatternMember::matched`], so it answers for a
    /// path this run never resolved an edge onto, and not only for the ones a
    /// resolver already walked.
    pub fn reaches(&self, path: &str) -> bool {
        match self {
            Target::Anchor { patterns, .. } => patterns
                .iter()
                .any(|member| Pattern::new(&member.pattern).matches(path)),
            _ => false,
        }
    }

    /// The condition of [`Edge::left_out`], which the target alone decides.
    fn leaves_out_its_declarer(&self) -> bool {
        matches!(self, Target::Anchor { resolver, patterns, .. }
            if resolver == SOURCE_TREE && patterns.iter().all(|member| member.region.is_none()))
    }

    /// This target with the document at `declarer` left out of each digest
    /// that covers it. `matched` keeps it, because the document is still
    /// governed.
    ///
    /// A pattern with a wildcard that matches nothing else has the digest of
    /// no file, so its edge takes a stamp and goes suspect when a file is
    /// added. Where every pattern is the literal path of the declarer, no file
    /// can be added, so there is no digest, and `relation.target.is_source` reports
    /// the edge. A pattern for the consumers has no digest there either,
    /// because it owes this tree no file (HW-DR-0210).
    fn without(mut self, declarer: &str, resolvers: &Resolvers) -> Target {
        if !self.leaves_out_its_declarer() {
            return self;
        }
        let Target::Anchor {
            revision, patterns, ..
        } = &mut self
        else {
            return self;
        };
        let holds = |member: &PatternMember| member.matched.iter().any(|path| path == declarer);
        let Some(tree) = resolvers.get(SOURCE_TREE) else {
            return self;
        };
        if !patterns.iter().any(holds) {
            return self;
        }
        let over = |members: &[PatternMember]| {
            let mut rest: Vec<String> = members
                .iter()
                .flat_map(|member| member.matched.iter())
                .filter(|path| *path != declarer)
                .cloned()
                .collect();
            rest.sort();
            rest.dedup();
            let fixed = members
                .iter()
                .all(|member| member.consumer || Pattern::new(&member.pattern).is_literal());
            match rest.is_empty() && fixed {
                true => Revision::known(None),
                false => tree.revision_of(&rest),
            }
        };
        *revision = over(patterns);
        for member in patterns.iter_mut().filter(|member| holds(member)) {
            member.revision = over(std::slice::from_ref(member));
        }
        self
    }

    /// How many tree entries this anchor reaches, in total and per pattern —
    /// the denominator [HW-OBL-0104](../../../../docs/obligations/0104-a-governs-edge-reaches-the-path-it-names-and-nothing.md)
    /// records as absent, and `headwater explain` is what reports it.
    pub fn reach(&self) -> Option<Reach> {
        let Target::Anchor { patterns, .. } = self else {
            return None;
        };
        let mut total: Vec<&str> = patterns
            .iter()
            .flat_map(|member| member.matched.iter().map(String::as_str))
            .collect();
        total.sort_unstable();
        total.dedup();
        Some(Reach {
            total: total.len(),
            members: patterns
                .iter()
                .map(|member| (member.pattern.clone(), member.matched.clone()))
                .collect(),
            consumers: patterns
                .iter()
                .filter(|member| member.consumer)
                .map(|member| member.pattern.clone())
                .collect(),
        })
    }

    /// The patterns of an anchor, sorted and joined by `, `, for a reader
    /// rather than for identity. `None` for every other variant.
    ///
    /// `Target::Anchor.normalized` is not this: for two or more patterns it
    /// is an encoding chosen so that two different lists can never share one
    /// value (see `crate::edges::encode_list_identity`), and that guarantee
    /// is worth nothing to a person reading a rendered edge. A caller that
    /// prints an anchor for a human — `headwater explain`, `headwater route`,
    /// the MCP tools built on both — reaches for this instead. A caller that
    /// needs the identity a cache key or a duplicate-edge check can trust
    /// reaches for `normalized`, unchanged.
    pub fn anchor_display(&self) -> Option<String> {
        let Target::Anchor { patterns, .. } = self else {
            return None;
        };
        Some(
            patterns
                .iter()
                .map(|member| match &member.region {
                    Some(name) => crate::anchors::region_identity(&member.pattern, name),
                    None => member.pattern.clone(),
                })
                .collect::<Vec<String>>()
                .join(", "),
        )
    }
}

/// How many entries an anchor reaches, in total and per pattern it holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reach {
    /// The size of the union across every pattern the anchor holds.
    pub total: usize,
    /// One pair per pattern, in the anchor's own order: the pattern, and the
    /// entries it alone matched, sorted and with no duplicate. The count is
    /// their length. The edit-time advisory names these entries, so it never
    /// matches a pattern itself (#1093).
    pub members: Vec<(String, Vec<String>)>,
    /// The patterns among `members` that are for the consumers of this corpus
    /// ([`PatternMember::consumer`]).
    pub consumers: Vec<String>,
}

/// Resolve every `relations:` block of the census into edges.
///
/// The input set is the rows that resolved a kind, which is
/// [`headwater_census::census::Outcome::node`]'s answer rather than a second
/// reading here. A document the census gave no kind is not an endpoint, so its
/// `relations:` block declares no edge, and walking the tree again to find one
/// would be a second denominator.
///
/// A generated document that declared an identity is on that list, so it can be
/// either end of an edge. The `headwater generate` contract excuses it from
/// checks and not from identity,
/// and an edge it declares is a fact its emitter wrote from the corpus rather
/// than a claim its author made.
pub fn build(
    census: &Census,
    index: &Index,
    declarations: &Declarations,
    resolvers: &Resolvers,
    config: &Config,
) -> (Vec<Edge>, Vec<Reported>) {
    let mut edges = Vec::new();
    let mut problems = Vec::new();

    for row in &census.rows {
        let Some((kind, derivation)) = row.outcome.node() else {
            continue;
        };
        let Some(document) = &row.document else {
            continue;
        };
        let Some(block) = document.facets.get(&config.relations_facet) else {
            continue;
        };

        let Some(relations) = block.value.as_map() else {
            problems.push(Reported {
                path: row.path.clone(),
                span: Some(block.span),
                problem: Problem::BlockNotAMapping(block.value.kind_name()),
            });
            continue;
        };

        // An edge is identified by its source, so a document with no
        // identifier declares nothing that can be one. Reported once, against
        // the document, rather than once per target.
        let Some(node) = index.by_path(&row.path).and_then(|entry| entry.id.as_ref()) else {
            problems.push(Reported {
                path: row.path.clone(),
                span: Some(document.block),
                problem: Problem::SourceHasNoIdentifier,
            });
            continue;
        };

        let source = Source {
            id: node.clone(),
            path: row.path.clone(),
            kind: kind.to_string(),
            kind_span: derivation.and_then(|derivation| derivation.span),
        };

        let mut declared_here: HashSet<(String, String)> = HashSet::new();
        for entry in relations {
            read_relation_entry(
                &source,
                entry,
                index,
                declarations,
                resolvers,
                &mut declared_here,
                &mut edges,
                &mut problems,
            );
        }
    }

    (edges, problems)
}

#[allow(clippy::too_many_arguments)]
fn read_relation_entry(
    source: &Source,
    entry: &Entry,
    index: &Index,
    declarations: &Declarations,
    resolvers: &Resolvers,
    declared_here: &mut HashSet<(String, String)>,
    edges: &mut Vec<Edge>,
    problems: &mut Vec<Reported>,
) {
    let name = entry.key.value.clone();
    let Some(named) = declarations.named(&name) else {
        problems.push(Reported {
            path: source.path.clone(),
            span: Some(entry.key.span),
            problem: Problem::UnknownRelation { name },
        });
        return;
    };

    let (permitted, items, anchor_only) = shape(entry, &named, declarations);

    for item in items {
        let (raws, attributes, span) = match item_targets(item, anchor_only) {
            Item::Null => continue,
            Item::Targets { raws, map, span } => {
                (raws, map.map(instance_attributes).unwrap_or_default(), span)
            }
            Item::NoTarget => {
                problems.push(Reported {
                    path: source.path.clone(),
                    span: Some(item.span),
                    problem: Problem::NoTarget {
                        relation: name.clone(),
                    },
                });
                continue;
            }
            Item::NotUsable => {
                problems.push(Reported {
                    path: source.path.clone(),
                    span: Some(item.span),
                    problem: Problem::EntryNotUsable {
                        relation: name.clone(),
                        found: item.value.kind_name(),
                    },
                });
                continue;
            }
        };

        let raw_target = raws.join(", ");
        let target = bind(
            &raws,
            source.name(),
            named.relation.family.as_deref(),
            permitted,
            index,
            declarations,
            resolvers,
        )
        .without(&source.path, resolvers);
        let edge = Edge {
            source: source.clone(),
            name: name.clone(),
            declared: named.relation.name.clone(),
            direction: named.direction,
            raw_target,
            raw_targets: raws,
            target,
            attributes,
            created_by: named.relation.created_by.clone(),
            span,
        };

        // Q4's identity, checked inside the one document that can repeat it,
        // through a set, because a search of every edge before it made a
        // document of many distinct targets quadratic (#1968).
        let key = (edge.name.clone(), edge.normalized_target());
        if declared_here.contains(&key) {
            problems.push(Reported {
                path: source.path.clone(),
                span: Some(span),
                problem: Problem::RepeatedTriple {
                    relation: key.0,
                    target: key.1,
                    raws: edge.raw_targets,
                },
            });
            continue;
        }
        declared_here.insert(key);
        edges.push(edge);
    }
}

/// The items of one relations-block entry, and whether every kind the entry
/// may reach is an anchor kind. [`read_relation_entry`] and
/// [`declared_targets`] both call it, so the two read one shape.
/// The permitted set of the end the targets sit at comes first, which `build`
/// binds against.
fn shape<'v, 'd>(
    entry: &'v Entry,
    named: &crate::declarations::Named<'d>,
    declarations: &Declarations,
) -> (&'d [String], Vec<&'v headwater_yaml::Spanned<Value>>, bool) {
    // Which end of the relation the *target* sits at. A document that writes
    // the inverse name is the target of the relation it names, so its own
    // targets are sources of that relation, and the permitted set is `from`.
    let permitted = match named.direction {
        Direction::AsDeclared => &named.relation.to,
        Direction::Inverse => &named.relation.from,
    };

    // One entry, or a sequence of them. Both mean the same thing, and list
    // order carries no meaning either way.
    let items: Vec<&headwater_yaml::Spanned<Value>> = match &entry.value.value {
        Value::Seq(items) => items.iter().collect(),
        _ => vec![&entry.value],
    };

    // Whether every kind this entry may reach is an anchor kind. A list is the
    // pattern language's own "or a list of them"
    // ([HW-DR-0074](../../../../docs/decisions/0074-a-code-path-anchor-is-a-pattern-over-the-tree-and-it-binds-when-the-pattern-matches-at-least-one-entry.md)),
    // and a document target is one identifier, never a set, so a list is
    // admitted only where nothing here could resolve to a document.
    let anchor_only = permitted
        .iter()
        .all(|kind| declarations.anchor(kind).is_some());
    (permitted, items, anchor_only)
}

/// What one item of a relation entry names, read and not bound.
///
/// [`item_targets`] makes it. `build` binds each [`Item::Targets`] into an
/// edge and reports the other two shapes. `relation.scope.ungoverned` reads the
/// prior version of a document through [`declared_targets`], which calls the
/// same function, so a prior entry and a current one cannot be read two ways
/// (#1573).
#[derive(Debug)]
pub enum Item<'a> {
    /// A plain null (`key:`, `~`, `null`). It declares no edge.
    Null,
    /// The raw targets, the mapping the item was written as where it was one
    /// (its other keys are the instance attributes), and the span a finding
    /// anchors to.
    Targets {
        raws: Vec<String>,
        map: Option<&'a Mapping>,
        span: Span,
    },
    /// A mapping with no usable `to`.
    NoTarget,
    /// A nested list where the endpoint can be a document, or a list with a
    /// member that is no scalar.
    NotUsable,
}

/// Read one item of a relation entry into its raw targets.
///
/// `anchor_only` is whether every kind the entry may reach is an anchor kind,
/// which is where a list in the place of one target is admitted.
pub fn item_targets(item: &headwater_yaml::Spanned<Value>, anchor_only: bool) -> Item<'_> {
    match &item.value {
        // A plain null (`key:`, `~`, `null`) declares no edge, the same as
        // `[]`, whether it is the whole value or one item of a sequence
        // ([#1902](https://github.com/headwater-ai/headwater/issues/1902)).
        // A quoted `""` or `"~"` is text that the author wrote and stays a
        // target, which is the split `facet_blank` makes for a facet. A blank
        // one binds to no document, so it is reported as unresolved (#2834). The
        // relation name was already looked up, so an unknown name with a null
        // value is still reported.
        Value::Scalar(scalar) if as_null(scalar) => Item::Null,
        Value::Scalar(scalar) => Item::Targets {
            raws: vec![scalar.text.clone()],
            map: None,
            span: item.span,
        },
        Value::Map(map) => match target_of(map, anchor_only) {
            Some((raws, span)) => Item::Targets {
                raws,
                map: Some(map),
                span,
            },
            None => Item::NoTarget,
        },
        // A list in the place of the string: one anchor over several patterns,
        // admitted only where the endpoint is an anchor kind. A document target
        // stays one identifier, so a nested list there is refused exactly as
        // it always was.
        Value::Seq(members) if anchor_only => {
            let raws: Option<Vec<String>> = members
                .iter()
                .map(|member| member.value.as_scalar().map(|scalar| scalar.text.clone()))
                .collect();
            match raws {
                Some(raws) if !raws.is_empty() => Item::Targets {
                    raws,
                    map: None,
                    span: item.span,
                },
                _ => Item::NotUsable,
            }
        }
        Value::Seq(_) => Item::NotUsable,
    }
}

/// One entry of a relations block, read and not bound: the relation it names,
/// the direction the name was written in, and the raw targets of one item.
#[derive(Debug)]
pub struct Declared<'d> {
    pub relation: &'d crate::declarations::Relation,
    pub direction: Direction,
    pub raws: Vec<String>,
}

/// Every target the relations block of `facets` writes, item by item, read the
/// way [`build`] reads it and bound to nothing.
///
/// It is for a document that no census row holds in this state, which is the
/// prior version of a document a change carries. A relation name the taxonomy
/// does not declare, a block that is no mapping, and an item that
/// [`item_targets`] does not read into targets all yield nothing here: each of
/// them was a finding of the run that committed it, and this reading reports
/// nothing.
pub fn declared_targets<'d>(
    facets: &Mapping,
    relations_facet: &str,
    declarations: &'d Declarations,
) -> Vec<Declared<'d>> {
    let Some(relations) = facets
        .get(relations_facet)
        .and_then(|block| block.value.as_map())
    else {
        return Vec::new();
    };
    let mut declared = Vec::new();
    for entry in relations {
        let Some(named) = declarations.named(&entry.key.value) else {
            continue;
        };
        let (_, items, anchor_only) = shape(entry, &named, declarations);
        for item in items {
            if let Item::Targets { raws, .. } = item_targets(item, anchor_only) {
                declared.push(Declared {
                    relation: named.relation,
                    direction: named.direction,
                    raws,
                });
            }
        }
    }
    declared
}

/// One member of a claimed anchor's [`Binding::Resolved`], carried as a named
/// type rather than a tuple so that a reader — and clippy's
/// `type_complexity` lint — sees what each position means.
struct Resolved {
    normalized: String,
    excluded_by: Option<String>,
    revision: Revision,
    matched: Vec<String>,
    consumer: bool,
}

/// An identity for two or more sorted patterns, injective over their content.
///
/// A plain joined string is not: `["a", "b, c"]` and `["a, b", "c"]` both
/// sort and join on `, ` to `"a, b, c"`, so two different lists would share
/// one node, one `RepeatedTriple` count and one `anchor_nodes()` entry. Each
/// pattern here is prefixed with its own byte length instead, so the one
/// place a delimiter could appear is inside a length prefix's own digits,
/// which a colon closes before any pattern byte is read — the boundary
/// between two members never depends on what either member's bytes are.
///
/// This is `format!("{}:{pattern}", pattern.len())` per member, concatenated
/// with nothing between them: a caller that wants to reconstruct the list
/// reads the digits up to the next `:`, takes that many bytes as one pattern,
/// and repeats.
///
/// It is not proven injective against every literal, single-pattern
/// identity: a real path could in principle spell a valid encoding of some
/// other list (a file named `1:a1:b`, matching the encoding of `["a", "b"]`,
/// is legal on this engine's target filesystems). No pattern in this
/// repository does, encoding a list is the one case this function is for,
/// and a single pattern never reaches it — see the `[member]` arm beside
/// every call site.
fn encode_list_identity(patterns: &[&str]) -> String {
    patterns
        .iter()
        .map(|pattern| format!("{}:{pattern}", pattern.len()))
        .collect()
}

/// The one resolver whose patterns are paths in the tree that holds the
/// corpus, and so the one whose literal pattern can be a document's own path.
const SOURCE_TREE: &str = "source-tree";

/// The family of a relation whose target can be a pattern for the consumers of
/// the corpus ([`bind`]).
const GOVERNANCE: &str = "governance";

/// What [`Unbound::NotTyped`] says of a document that is no node.
const NO_KIND: &str = "the census gave it no kind, and an endpoint is a kind";

/// What `find` holds at this normalized path, or at the path that it reaches
/// with every link followed (#1417). See the anchor branch of [`bind`].
fn by_either_path<'a, T>(
    path: &str,
    resolvers: &Resolvers,
    find: impl Fn(&str) -> Option<&'a T>,
) -> Option<&'a T> {
    find(path).or_else(|| {
        resolvers
            .get(SOURCE_TREE)
            .and_then(|tree| tree.real_path(path))
            .and_then(|real| find(&real))
    })
}

/// The report on a target that is the path of a document, where nothing bound
/// it (#2862). `None` where no document with a kind or an `id` stands there.
///
/// The census row is read, and not the node set, because a typed document that
/// writes no `id` is no node.
fn document_at(raw: &str, index: &Index, resolvers: &Resolvers) -> Option<Unbound> {
    let normalized = crate::anchors::normalize(raw).ok()?;
    let (path, _) = crate::anchors::split_region(&normalized);
    let entry = by_either_path(path, resolvers, |path| {
        index
            .by_path(path)
            .filter(|entry| entry.kind.is_some() || entry.id.is_some())
    })?;
    let id = entry.id.clone().unwrap_or_default();
    let path = entry.path.clone();
    Some(match entry.kind {
        Some(_) => Unbound::DocumentByPath { id, path },
        None => Unbound::NotTyped {
            path,
            class: entry.class,
            detail: NO_KIND.to_string(),
            by_path: Some(id),
        },
    })
}

/// Whether a target that bound to nothing is a path, and so no identifier that
/// a document could take: it is absolute, it leaves the repository, or a file
/// stands at it.
///
/// A relative path at which nothing stands is not one, because its text alone
/// does not say that a path was meant. The absolute forms are tested before
/// [`crate::anchors::normalize`], which reads `C:/x.md` as a relative path. A
/// blank target names nothing and is no path.
fn is_a_path(raw: &str, resolvers: &Resolvers) -> bool {
    let text = raw.trim();
    if text.is_empty() {
        return false;
    }
    if let [drive, b':', b'/' | b'\\', ..] = text.as_bytes() {
        if drive.is_ascii_alphabetic() {
            return true;
        }
    }
    let Ok(normalized) = crate::anchors::normalize(text) else {
        return true;
    };
    let (path, _) = crate::anchors::split_region(&normalized);
    resolvers
        .get(SOURCE_TREE)
        .is_some_and(|tree| tree.is_file(path))
}

/// Bind one target: a single string, or the several patterns of a list anchor
/// admitted where the endpoint is anchor-only
/// ([HW-DR-0074](../../../../docs/decisions/0074-a-code-path-anchor-is-a-pattern-over-the-tree-and-it-binds-when-the-pattern-matches-at-least-one-entry.md)).
/// `raws` is never empty. A single entry is bound in the order the module
/// comment states, unchanged from before a list existed; a list is bound only
/// against an anchor kind, and only where every pattern it holds binds under
/// the same one. `asserter` is the identifier of the document that declares
/// the edge, which a resolver such as `comment-scan` binds against (#967), or
/// its path where that identifier is blank ([`name_of`]). A path is no
/// identifier that a comment can cite, so it binds nothing, and the refusal
/// then names the document (#2910).
///
/// `family` is the family of the relation that holds the target. A target for
/// the consumers of the corpus binds under `governance` alone, because a
/// relation that gives evidence names evidence that is there (HW-DR-0210).
///
/// Public so that `headwater new --relates` binds a target in this one
/// function rather than in a copy of it. The verb and the check then agree on
/// what a pattern reaches (#1560).
pub fn bind(
    raws: &[String],
    asserter: &str,
    family: Option<&str>,
    permitted: &[String],
    index: &Index,
    declarations: &Declarations,
    resolvers: &Resolvers,
) -> Target {
    let anchor_kinds: Vec<&crate::declarations::AnchorKind> = permitted
        .iter()
        .filter_map(|name| declarations.anchor(name))
        .collect();
    let admits_a_document = permitted.len() > anchor_kinds.len();

    if let [raw] = raws {
        if admits_a_document {
            if let Some(node) = index.node(raw) {
                // A live `id` that no scheme covers can be held by several
                // documents with no duplicate report, so binding to the first
                // would pick one in silence (HW-DR-0166).
                if node.id == *raw && !node.counts {
                    let holders: Vec<String> = index
                        .typed
                        .iter()
                        .filter(|other| other.id == *raw)
                        .map(|other| other.path.clone())
                        .collect();
                    if holders.len() > 1 {
                        return Target::Unbound(Unbound::AmbiguousName {
                            id: raw.clone(),
                            paths: holders,
                        });
                    }
                }
                return Target::Document {
                    id: node.id.clone(),
                    path: node.path.clone(),
                    kind: node.kind.clone().unwrap_or_default(),
                };
            }
        }
    }

    // Every anchor kind the declaration admits, asked in declaration order. A
    // string (or a list of them) that two anchor kinds both claim has two
    // identities, and identity is the one thing an anchor carries.
    let mut claimed: Vec<(&str, Vec<Binding>)> = Vec::new();
    let mut refusals: Vec<Unbound> = Vec::new();
    // A string that a source can mint and does not hold is that source's, and
    // no other anchor kind of the relation binds it (#2221).
    let mut owned: Option<Unbound> = None;
    for anchor in &anchor_kinds {
        let Some(resolver) = resolvers.get(&anchor.resolver) else {
            refusals.push(Unbound::NoResolver {
                anchor_kind: anchor.name.clone(),
                resolver: anchor.resolver.clone(),
            });
            continue;
        };
        let mut bindings = Vec::with_capacity(raws.len());
        let mut dead: Option<Unbound> = None;
        for raw in raws {
            let binding = match family {
                Some(GOVERNANCE) => resolver.resolve_governed(raw, asserter),
                _ => resolver.resolve_for(raw, asserter),
            };
            match binding {
                binding @ (Binding::Resolved { .. } | Binding::Withheld { .. }) => {
                    bindings.push(binding);
                }
                // A list with one dead member is reported for that member,
                // and the first dead member found stops the search: the rest
                // add no information a repair of this one does not also need.
                Binding::Unresolved(why) => {
                    if owned.is_none() && resolver.spells(raw) {
                        owned = Some(Unbound::AnchorUnresolved {
                            anchor_kind: anchor.name.clone(),
                            why: match raws.len() {
                                1 => why.clone(),
                                _ => format!("`{raw}` {why}"),
                            },
                        });
                    }
                    dead = Some(Unbound::AnchorUnresolved {
                        anchor_kind: anchor.name.clone(),
                        why: match raws.len() {
                            1 => why,
                            _ => format!("`{raw}` {why}"),
                        },
                    });
                    break;
                }
            }
        }
        match dead {
            Some(unbound) => refusals.push(unbound),
            None => claimed.push((&anchor.name, bindings)),
        }
    }

    if let Some(unbound) = owned {
        return Target::Unbound(unbound);
    }
    if claimed.len() > 1 {
        return Target::Unbound(Unbound::AmbiguousAnchor {
            anchor_kinds: claimed.iter().map(|(name, _)| name.to_string()).collect(),
        });
    }
    if let Some((anchor_kind, bindings)) = claimed.pop() {
        // A withheld member withholds the whole anchor: withholding is a
        // per-item decision no export filter states over a set yet (M6), so
        // one withheld pattern cannot be silently dropped from the union.
        if let Some(profile) = bindings.iter().find_map(|binding| match binding {
            Binding::Withheld { profile } => Some(profile.clone()),
            _ => None,
        }) {
            return Target::Withheld {
                anchor_kind: anchor_kind.to_string(),
                profile,
            };
        }

        // Every remaining binding is `Resolved`: `Withheld` was just handled,
        // and a `Binding::Unresolved` never reaches `claimed` in the first
        // place — the loop above turns the first one into a refusal instead.
        let tree_resolver = declarations
            .anchor(anchor_kind)
            .is_some_and(|anchor| anchor.resolver == SOURCE_TREE);
        let mut resolved: Vec<Resolved> = bindings
            .into_iter()
            .zip(raws)
            .map(|(binding, raw)| match binding {
                Binding::Resolved {
                    normalized,
                    excluded_by,
                    revision,
                    matched,
                } => Resolved {
                    normalized,
                    excluded_by,
                    revision,
                    matched,
                    consumer: tree_resolver
                        && matches!(crate::anchors::consumer_pattern(raw), Ok(Some(_))),
                },
                _ => unreachable!("withheld handled above, and unresolved never reaches `claimed`"),
            })
            .collect();
        // HW-DR-0074: "the identity of an anchor node is its normalized
        // patterns, sorted." One list written in two orders is one node.
        resolved.sort_by(|a, b| a.normalized.cmp(&b.normalized));

        // The region each member names, read from its normalized identity
        // by the one grammar the resolver bound it with (HW-DR-0126). Only
        // `source-tree` has regions: another resolver's identity may hold a
        // `#` that means something else.
        let region_of = |normalized: &str| -> (String, Option<String>) {
            match crate::anchors::split_region(normalized) {
                (path, Some(name)) if tree_resolver => (path.to_string(), Some(name.to_string())),
                _ => (normalized.to_string(), None),
            }
        };
        // A list carries one digest over the union of its members' files,
        // which is a whole-file manifest, so a region member would be dropped
        // from it with no message. HW-DR-0126 refuses it instead, until an
        // adopter asks for a list of regions.
        if resolved.len() > 1 {
            if let Some(member) = resolved
                .iter()
                .find(|member| region_of(&member.normalized).1.is_some())
            {
                return Target::Unbound(Unbound::AnchorUnresolved {
                    anchor_kind: anchor_kind.to_string(),
                    why: format!(
                        "`{}` names a region, and a region goes on a target of one path, not \
                         on a list",
                        member.normalized
                    ),
                });
            }
        }

        // A single pattern's identity is the pattern itself, unchanged: every
        // edge this corpus already declares keeps the identity it has. A list
        // needs an identity that tells two different lists apart, which a
        // plain joined string cannot promise — see `encode_list_identity`.
        // `Target::anchor_display` is the human-facing join, kept separate on
        // purpose, and it is what a renderer should reach for instead of this
        // field.
        let normalized = match resolved.as_slice() {
            [member] => member.normalized.clone(),
            members => encode_list_identity(
                &members
                    .iter()
                    .map(|member| member.normalized.as_str())
                    .collect::<Vec<&str>>(),
            ),
        };
        // A single, literal pattern keeps the one exclusion note it carried
        // before a list existed. A list, or a wildcard pattern, drops an
        // excluded hit from the matched count instead of naming one exclusion
        // for the whole set — see `PatternMember` and `Binding::Resolved`.
        //
        // A list carries one revision over the union of what its members
        // matched, sorted by path, and never `None` for want of a rule: one
        // entry of a list is one edge, and an edge with no revision can never
        // go suspect (#952). The resolver computes it, because the resolver is
        // what reads the entries. A list whose members all matched nothing,
        // each one for the consumers, has no digest, as one such pattern has
        // none.
        let (excluded_by, revision) = match resolved.as_slice() {
            [member] => (member.excluded_by.clone(), member.revision.clone()),
            members => {
                let mut union: Vec<String> = members
                    .iter()
                    .flat_map(|member| member.matched.iter().cloned())
                    .collect();
                union.sort();
                union.dedup();
                let revision = declarations
                    .anchor(anchor_kind)
                    .filter(|_| !union.is_empty())
                    .and_then(|anchor| resolvers.get(&anchor.resolver))
                    .map_or_else(
                        || Revision::known(None),
                        |resolver| resolver.revision_of(&union),
                    );
                (None, revision)
            }
        };
        let resolver = declarations
            .anchor(anchor_kind)
            .map(|anchor| anchor.resolver.clone())
            .unwrap_or_default();

        // The path of a typed document with an identifier, where a document is
        // admitted, names that document by a second name. A target is an
        // identifier (Q4), so it is a finding that names the identifier, and
        // never an anchor onto the document's file (#1410). The pattern the
        // resolver returns is normalized, so `./` and `..` spellings compare
        // equal. A wildcard never equals a document's path, because no
        // portable file name holds `*` or `?`. A wildcard, a list, and a file
        // with no `id` key or no kind stay anchors, and so does every path under a relation that admits
        // only anchors.
        //
        // A symlink onto the document, or a path through a symlinked
        // directory, is a second path to the same file. The normalized path
        // is lexical and misses it, so the path the resolver reaches with
        // every link followed is compared second (#1417). A real path that
        // leaves the tree, or a broken link, reaches nothing.
        if admits_a_document && resolver == SOURCE_TREE {
            if let [only] = resolved.as_slice() {
                // A region of a document is still the document's file, so the
                // path part is what is compared (HW-DR-0126).
                let (path, _) = region_of(&only.normalized);
                if let Some(node) = by_either_path(&path, resolvers, |path| index.typed_at(path)) {
                    return Target::Unbound(Unbound::DocumentByPath {
                        id: node.id.clone(),
                        path: node.path.clone(),
                    });
                }
            }
        }

        let patterns = resolved
            .into_iter()
            .map(|member| {
                let (pattern, region) = region_of(&member.normalized);
                PatternMember {
                    pattern,
                    region,
                    matched: member.matched,
                    consumer: member.consumer,
                    revision: member.revision,
                }
            })
            .collect();

        return Target::Anchor {
            anchor_kind: anchor_kind.to_string(),
            resolver,
            normalized,
            excluded_by,
            revision,
            patterns,
        };
    }

    // Nothing bound it. Whose defect that is depends on whether a document
    // carries the identifier and the census gave it no kind. A list never
    // reaches this branch as a document: the caller admits one only where
    // every permitted kind is an anchor, so `admits_a_document` is always
    // false there.
    if admits_a_document {
        let raw = raws.first().map(String::as_str).unwrap_or_default();
        if let Some(near) = index.near_miss(raw) {
            if let Some(entry) = index.by_path(&near.path) {
                return Target::Unbound(Unbound::NotTyped {
                    path: near.path.clone(),
                    class: entry.class,
                    detail: NO_KIND.to_string(),
                    by_path: None,
                });
            }
        }
        if let Some(unbound) = document_at(raw, index, resolvers) {
            return Target::Unbound(unbound);
        }
        // The index was consulted and it missed, which is the fact that names
        // the defect. What the resolvers said is carried beside it rather than
        // in place of it.
        return Target::Unbound(Unbound::NoSuchTarget {
            also_tried: refusals.iter().map(|refusal| refusal.to_string()).collect(),
            path: is_a_path(raw, resolvers),
        });
    }
    // Several anchor kinds, and each one refused: the report carries what
    // every one said, because the string was routed to none of them and a
    // reader who is told about one source would look only there (#2219).
    if refusals.len() > 1 {
        return Target::Unbound(Unbound::NoAnchorAdmits {
            anchor_kinds: anchor_kinds
                .iter()
                .map(|anchor| anchor.name.clone())
                .collect(),
            refusals: refusals.iter().map(|refusal| refusal.to_string()).collect(),
        });
    }
    refusals
        .into_iter()
        .next()
        .map(Target::Unbound)
        .unwrap_or(Target::Unbound(Unbound::NoSuchTarget {
            also_tried: Vec::new(),
            path: raws.iter().any(|raw| is_a_path(raw, resolvers)),
        }))
}

/// The `to` of a mapping entry, with the span a finding anchors to.
fn target_of(map: &Mapping, anchor_only: bool) -> Option<(Vec<String>, Span)> {
    let to = map.get("to")?;
    // A plain null `to:` (`to:`, `to: ~`, `to: null`) names no target, so the
    // caller reports the entry as having none rather than binding the text
    // `~` ([#1912](https://github.com/headwater-ai/headwater/issues/1912)). A
    // quoted `"~"` is text the author wrote and stays a target, the same split
    // the relation value makes for #1902.
    if let Some(scalar) = to.value.as_scalar() {
        if as_null(scalar) {
            return None;
        }
        return Some((vec![scalar.text.clone()], to.span));
    }
    // A list in the place of the string, admitted only where the endpoint is
    // an anchor kind — see the caller's `anchor_only` and HW-DR-0074.
    if anchor_only {
        if let Value::Seq(members) = &to.value {
            let raws: Option<Vec<String>> = members
                .iter()
                .map(|member| member.value.as_scalar().map(|scalar| scalar.text.clone()))
                .collect();
            if let Some(raws) = raws {
                if !raws.is_empty() {
                    return Some((raws, to.span));
                }
            }
        }
    }
    None
}

/// Every key of the entry except `to`.
///
/// Nothing here decides whether the relation type permits the attribute. That
/// is a Graph check, and an undeclared attribute is its finding
/// ([Q4](../../../../docs/spec/decisions.md#q4--relation-storage)).
fn instance_attributes(map: &Mapping) -> Vec<Entry> {
    map.iter()
        .filter(|entry| entry.key.value != "to")
        .cloned()
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn edge(target: Target) -> Edge {
        Edge {
            source: Source {
                id: "HW-SPEC-ai-integration".to_string(),
                path: "docs/spec/ai-integration.md".to_string(),
                kind: "design_spec".to_string(),
                kind_span: None,
            },
            name: "governs".to_string(),
            declared: "governs".to_string(),
            direction: Direction::AsDeclared,
            raw_target: ".claude/hooks/lib.sh".to_string(),
            raw_targets: vec![".claude/hooks/lib.sh".to_string()],
            target,
            attributes: Vec::new(),
            created_by: None,
            span: Span::default(),
        }
    }

    /// A name is the `id`, and the path where the `id` is blank.
    #[test]
    fn a_blank_id_gives_the_path_as_the_name() {
        for blank in ["", " ", "\t"] {
            assert_eq!(name_of(blank, "docs/a.md"), "docs/a.md", "{blank:?}");
        }
        for id in ["DR-1", "~", " DR-1 "] {
            assert_eq!(name_of(id, "docs/a.md"), id);
        }
    }

    /// The line ends after "at all" where no resolver was asked, and each
    /// refusal follows it where one was.
    #[test]
    fn a_target_that_nothing_refused_has_no_trailing_reason() {
        let says = |also_tried: &[&str]| {
            Unbound::NoSuchTarget {
                also_tried: also_tried.iter().map(|text| text.to_string()).collect(),
                path: false,
            }
            .to_string()
        };
        assert_eq!(says(&[]), "resolves to nothing at all");
        assert_eq!(
            says(&["one refused it", "two refused it"]),
            "resolves to nothing at all, and one refused it; two refused it"
        );
    }

    /// Which targets are a path, over the files of this crate.
    #[test]
    fn a_target_is_a_path_where_it_is_absolute_or_leaves_the_tree_or_a_file_stands_there() {
        let resolvers = Resolvers::over(&headwater_census::walk::Corpus::new(
            env!("CARGO_MANIFEST_DIR"),
            "src",
        ));
        for (target, path) in [
            ("/x.md", true),
            ("\\x.md", true),
            ("C:\\x.md", true),
            ("c:/x.md", true),
            (" C:/x.md", true),
            ("../x.md", true),
            ("Cargo.toml", true),
            ("./src/../Cargo.toml", true),
            ("Cargo.toml#part", true),
            ("src", false),
            ("src/none.md", false),
            ("DR-0099", false),
            ("1:/x.md", false),
            ("C:x.md", false),
            ("", false),
            ("  ", false),
        ] {
            assert_eq!(is_a_path(target, &resolvers), path, "{target:?}");
        }
        assert!(!is_a_path("Cargo.toml", &Resolvers::new(Vec::new())));

        // Both ends of `bind` that say so: a relation that admits a document,
        // and one that admits nothing at all.
        for permitted in [vec!["note".to_string()], Vec::new()] {
            for (target, says) in [("Cargo.toml", true), ("DR-0099", false)] {
                let bound = bind(
                    &[target.to_string()],
                    "DR-0001",
                    None,
                    &permitted,
                    &Index::default(),
                    &Declarations::default(),
                    &resolvers,
                );
                assert!(
                    matches!(bound, Target::Unbound(Unbound::NoSuchTarget { path, .. }) if path == says),
                    "{permitted:?} {target}: {bound:?}"
                );
            }
        }
    }

    fn bound() -> Target {
        Target::Anchor {
            anchor_kind: "code_path".to_string(),
            resolver: "source-tree".to_string(),
            normalized: ".claude/hooks/lib.sh".to_string(),
            excluded_by: None,
            revision: None.into(),
            patterns: vec![PatternMember {
                region: None,
                consumer: false,
                pattern: ".claude/hooks/lib.sh".to_string(),
                matched: vec![".claude/hooks/lib.sh".to_string()],
                revision: None.into(),
            }],
        }
    }

    /// The same anchor, at a revision. A snapshot resolver answers with one,
    /// and so does the source tree since #952, so this is the second shape of
    /// one binding.
    fn pinned(revision: &str) -> Target {
        Target::Anchor {
            anchor_kind: "ado_work_item".to_string(),
            resolver: "ado-snapshot".to_string(),
            normalized: "12345".to_string(),
            excluded_by: None,
            revision: Some(revision.to_string()).into(),
            patterns: vec![PatternMember {
                region: None,
                consumer: false,
                pattern: "12345".to_string(),
                matched: vec!["12345".to_string()],
                revision: Some(revision.to_string()).into(),
            }],
        }
    }

    fn gone() -> Target {
        Target::Unbound(Unbound::AnchorUnresolved {
            anchor_kind: "code_path".to_string(),
            why: "no `.claude/hooks/lib.sh` in the source tree".to_string(),
        })
    }

    /// The defect [#160](https://github.com/headwater-ai/headwater/issues/160)
    /// is about, stated as two values that a key can tell apart and an identity
    /// cannot.
    ///
    /// One `governs` edge, one anchor string, and the file behind it removed.
    /// The identity is the same on both sides, because a path anchor normalizes
    /// to the text an author wrote and an unbound target falls back to that
    /// same text. So a cache key over the identity serves the verdict of the
    /// tree that still held the file.
    #[test]
    fn a_removed_anchor_target_keeps_its_identity_and_changes_its_resolution() {
        assert_eq!(
            edge(bound()).triple(),
            edge(gone()).triple(),
            "the identity told the two trees apart, so this test proves nothing"
        );
        assert_ne!(
            bound().resolution(),
            gone().resolution(),
            "a key over this value serves a verdict the tree falsifies"
        );
    }

    /// Every field a resolver decides is in the value, so no two bindings that
    /// differ share one.
    ///
    /// The rendering is the derived `Debug`, so this is a test of that choice
    /// rather than of a hand-written table: an exclusion that claims the target
    /// and a profile that withholds it are both a resolver's answer, and a key
    /// that dropped either would serve a verdict across the change that makes
    /// it.
    #[test]
    fn two_bindings_that_differ_anywhere_render_two_resolutions() {
        let excluded = Target::Anchor {
            anchor_kind: "code_path".to_string(),
            resolver: "source-tree".to_string(),
            normalized: ".claude/hooks/lib.sh".to_string(),
            excluded_by: Some("engine/**".to_string()),
            revision: None.into(),
            patterns: vec![PatternMember {
                region: None,
                consumer: false,
                pattern: ".claude/hooks/lib.sh".to_string(),
                matched: vec![".claude/hooks/lib.sh".to_string()],
                revision: None.into(),
            }],
        };
        let others = [
            excluded,
            gone(),
            // One identity at two revisions. Nothing else about these two
            // differs: same anchor kind, same resolver, same normalized
            // string. A rendering that dropped the revision would give them one
            // key, and `relation.target.suspect` would then be served its own
            // stale verdict on every run after the first.
            pinned("7"),
            pinned("8"),
            Target::Withheld {
                anchor_kind: "code_path".to_string(),
                profile: "public".to_string(),
            },
            Target::Unbound(Unbound::NoResolver {
                anchor_kind: "code_path".to_string(),
                resolver: "source-tree".to_string(),
            }),
            Target::Unbound(Unbound::NoSuchTarget {
                also_tried: Vec::new(),
                path: false,
            }),
            // The advice differs, so a cached verdict of one is not the other.
            Target::Unbound(Unbound::NoSuchTarget {
                also_tried: Vec::new(),
                path: true,
            }),
            Target::Document {
                id: "HW-SPEC-check-layer".to_string(),
                path: "docs/spec/check-layer.md".to_string(),
                kind: "design_spec".to_string(),
            },
        ];
        let mut seen = vec![bound().resolution()];
        for other in others {
            let text = other.resolution();
            assert!(
                !seen.contains(&text),
                "two bindings share one value: {text}"
            );
            seen.push(text);
        }
    }

    /// The collision a plain `, `-joined identity admits: two different
    /// lists, sorted, that join to one identical string because one member
    /// holds the separator text. `encode_list_identity` has to tell them
    /// apart, which `, `-joining them never could.
    #[test]
    fn two_different_lists_never_share_one_identity_even_when_a_member_holds_the_join_text() {
        let left = encode_list_identity(&["a", "b, c"]);
        let right = encode_list_identity(&["a, b", "c"]);
        assert_ne!(
            left, right,
            "both lists sort and join to \"a, b, c\" under a plain join"
        );
    }

    /// The general property behind the case above: any two different sorted
    /// pattern lists encode to two different identities.
    #[test]
    fn encode_list_identity_is_injective_over_a_table_of_adversarial_lists() {
        let lists: [&[&str]; 6] = [
            &["a", "b"],
            &["a", "b, c"],
            &["a, b", "c"],
            &["a", "b", "c"],
            &[",", ":"],
            &["1:a", "b"],
        ];
        let mut seen = std::collections::BTreeSet::new();
        for list in lists {
            let encoded = encode_list_identity(list);
            assert!(
                seen.insert(encoded.clone()),
                "two different lists share one identity: {encoded}"
            );
        }
    }

    /// A `source-tree` anchor over `members`, each a pattern, a region and the
    /// entries it matched, with each digest as the resolver gives it.
    fn over_tree(tree: &Resolvers, members: &[(&str, Option<&str>, &[&str])]) -> Target {
        // A pattern for the consumers is written with its mark, and the member
        // holds the pattern without it.
        let resolver = tree.get(SOURCE_TREE).expect("the resolver is there");
        let owned = |paths: &[&str]| -> Vec<String> {
            paths.iter().map(|path| (*path).to_string()).collect()
        };
        let mut union: Vec<String> = members.iter().flat_map(|m| owned(m.2)).collect();
        union.sort();
        union.dedup();
        Target::Anchor {
            anchor_kind: "code_path".to_string(),
            resolver: SOURCE_TREE.to_string(),
            normalized: "unread".to_string(),
            excluded_by: None,
            revision: resolver.revision_of(&union),
            patterns: members
                .iter()
                .map(|(pattern, region, matched)| PatternMember {
                    pattern: pattern.trim_start_matches("{consumer}/").to_string(),
                    consumer: pattern.starts_with("{consumer}/"),
                    region: region.map(str::to_string),
                    matched: owned(matched),
                    revision: resolver.revision_of(&owned(matched)),
                })
                .collect(),
        }
    }

    /// The digest of `target` and of each of its members.
    fn digests(target: &Target) -> (Option<String>, Vec<Option<String>>) {
        let Target::Anchor {
            revision, patterns, ..
        } = target
        else {
            panic!("not an anchor: {target:?}");
        };
        let text = |revision: &Revision| revision.get().map(str::to_string);
        (
            text(revision),
            patterns.iter().map(|m| text(&m.revision)).collect(),
        )
    }

    /// Each digest leaves out the document that declares the edge, and the
    /// matched set keeps it (#2982).
    #[test]
    fn a_source_tree_digest_leaves_out_the_declaring_document() {
        const OWN: &str = "src/edges.rs";
        const OTHER: &str = "src/index.rs";
        let base = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let tree = Resolvers::over(&headwater_census::walk::Corpus::new(base, "src"));
        let of = |paths: &[&str]| {
            let paths: Vec<String> = paths.iter().map(|path| (*path).to_string()).collect();
            crate::anchors::tree_revision(base, &paths)
        };
        let (own, other, both) = (of(&[OWN]), of(&[OTHER]), of(&[OTHER, OWN]));
        let empty = Some(headwater_hash::digest(b""));
        assert_eq!(of(&[]), empty);

        type Case<'a> = (
            &'a str,
            Vec<(&'a str, Option<&'a str>, &'a [&'a str])>,
            Option<String>,
            Vec<Option<String>>,
        );
        let cases: Vec<Case<'_>> = vec![
            (
                "a wildcard over the document and another file",
                vec![("src/*.rs", None, &[OWN, OTHER])],
                other.clone(),
                vec![other.clone()],
            ),
            (
                "a wildcard over the document alone",
                vec![("src/edge*.rs", None, &[OWN])],
                empty.clone(),
                vec![empty.clone()],
            ),
            (
                "the literal path of the document",
                vec![(OWN, None, &[OWN])],
                None,
                vec![None],
            ),
            (
                "a list of that literal path twice",
                vec![(OWN, None, &[OWN]), (OWN, None, &[OWN])],
                None,
                vec![None, None],
            ),
            (
                "a list of the document and another file",
                vec![(OWN, None, &[OWN]), (OTHER, None, &[OTHER])],
                other.clone(),
                vec![None, other.clone()],
            ),
            (
                "a list of the document and a wildcard over it alone",
                vec![("src/edge*.rs", None, &[OWN]), (OWN, None, &[OWN])],
                empty.clone(),
                vec![empty.clone(), None],
            ),
            (
                "a pattern for the consumers over the document alone",
                vec![("{consumer}/src/edge*.rs", None, &[OWN])],
                None,
                vec![None],
            ),
            (
                "a list of two such patterns over the document alone",
                vec![
                    ("{consumer}/src/edge*.rs", None, &[OWN]),
                    ("{consumer}/src/*ges.rs", None, &[OWN]),
                ],
                None,
                vec![None, None],
            ),
            (
                "a pattern for the consumers over the document and another file",
                vec![("{consumer}/src/*.rs", None, &[OWN, OTHER])],
                other.clone(),
                vec![other.clone()],
            ),
            (
                "a list of a pattern for the consumers and a wildcard over the document alone",
                vec![
                    ("{consumer}/src/edge*.rs", None, &[OWN]),
                    ("src/edge*.rs", None, &[OWN]),
                ],
                empty.clone(),
                vec![None, empty.clone()],
            ),
            (
                "a region of the document",
                vec![(OWN, Some("part"), &[OWN])],
                own.clone(),
                vec![own.clone()],
            ),
            (
                "another file",
                vec![(OTHER, None, &[OTHER])],
                other.clone(),
                vec![other.clone()],
            ),
        ];
        for (label, members, whole, each) in cases {
            let before = over_tree(&tree, &members);
            let after = before.clone().without(OWN, &tree);
            assert_eq!(digests(&after), (whole, each), "{label}");
            assert_eq!(after.reach(), before.reach(), "{label}");
            assert_eq!(
                edge(after).left_out().is_some(),
                members[0].1.is_none(),
                "{label}"
            );
        }

        // Another resolver's digest is its own, whatever its entries spell.
        let mut foreign = over_tree(&tree, &[("src/*.rs", None, &[OWN, OTHER])]);
        if let Target::Anchor { resolver, .. } = &mut foreign {
            *resolver = "another".to_string();
        }
        let after = foreign.without(OWN, &tree);
        assert_eq!(digests(&after), (both.clone(), vec![both]));
        assert_eq!(edge(after).left_out(), None);
    }
}
