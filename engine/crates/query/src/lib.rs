// SPDX-License-Identifier: Apache-2.0
//! The deterministic query surface: reads of the graph a run already built.
//!
//! [The engine architecture](../../../../docs/spec/engine-architecture.md#library) makes the
//! CLI "a thin shell over a library API — load, graph, check, query, generate",
//! and says that "The MCP server consumes the library in the same process."
//! This crate is `query`. It adds no phase to a
//! run: the census carries every row and the document it parsed, the graph
//! carries the edges and the identifier index, and every answer here is a
//! projection of those two.
//!
//! # What ships, and why the list is [AI integration](../../../../docs/spec/ai-integration.md)'s rather than [the engine architecture](../../../../docs/spec/engine-architecture.md)'s
//!
//! [AI integration](../../../../docs/spec/ai-integration.md#agent-surfaces) names
//! the tools of the query class: `route`, `governing_docs_for_path`,
//! `resolve_identifier`, `related`, `explain`, `check`, `kinds`. The first five
//! are the reads of the graph here, and [`kinds`] is the one read of the
//! taxonomy alone (#1580). `check` is the runner, and this crate calls it rather than
//! reimplementing it: [`mcp`] registers the tool and hands the runner the
//! clock, the declarations and the two structures the walk produced, all of
//! them decided by whoever started the server.
//!
//! [The engine architecture](../../../../docs/spec/engine-architecture.md)'s CLI list also holds `headwater query <expression>`, and no document
//! of the specification states what an expression is. This crate therefore has
//! no `query` function, and
//! [Open obligations](../../../../docs/spec/open-obligations.md)
//! carries the gap. The posture is the resolver's over a `$package` reference:
//! name the gap rather than invent a form and have every later adopter live
//! with it.
//!
//! # Determinism, concretely
//!
//! [The check layer](../../../../docs/spec/check-layer.md#determinism-concretely)
//! binds the check layer to "same corpus, same lock, same injected clock,
//! byte-identical output", and a read that an agent depends on is held to the
//! same bar. Three rules carry it here.
//!
//! - **Every score is an integer.** A ranking over floating-point weights is
//!   reproducible on one machine and not obviously across two, and the ordering
//!   is the whole product of a route.
//! - **Every order is total.** Score, then score, then path. No comparison ends
//!   in a tie that a sort may break either way.
//! - **No read consults a clock, an environment variable, or a network.** A
//!   read of a document reads what the census already parsed.
//!
//! # A read never returns content
//!
//! [AI integration](../../../../docs/spec/ai-integration.md): "A task description resolves to a ranked set of **pointers**: a
//! path, the name the document declares, a one-line summary, and never
//! content." So [`Pointer`]
//! carries a path, a summary and the facts a reader needs to decide whether to
//! open the document, and no body ever crosses this boundary.

pub mod explain;
pub mod json;
pub mod kinds;
pub mod lifecycle;
pub mod mcp;
pub mod route;

pub use explain::{Explanation, Sibling, SiblingEdge, SiblingEdges};
pub use lifecycle::{Lifecycle, Successor};
pub use route::{Budget, Coverage, Entry, Evidence, Route, Silence, Suspect};

use headwater_census::census::{Census, Row};
use headwater_census::resolve::Resolution;
use headwater_census::shelves::Taxonomy;
use headwater_check::paint::visible;
use headwater_check::Shape;
use headwater_graph::anchors::{fill_root, normalize};
use headwater_graph::declarations::{Declarations, Direction, Governs};
use headwater_graph::scope::CITATION_RESOLVER;
use headwater_graph::{Config, Edge, Graph, Target, Unbound};
use headwater_yaml::Mapping;

/// The facet role that carries the routing cue, from [the taxonomy model](../../../../docs/spec/taxonomy-model.md)'s closed registry.
const SCENT: &str = "scent";

/// The facet role that carries what a document is called, from the same
/// registry. A projection that writes a heading reads this and never a facet
/// name: `title` means something in one taxonomy and nothing in the next.
const NAME: &str = "name";

/// The warrant value that [AI integration](../../../../docs/spec/ai-integration.md) makes a pointer state out loud.
const ASSERTED: &str = headwater_doc::ASSERTED;

/// The resolvers that read a target as a path of the source tree. Every other
/// one reads an identifier of its own store, whose text can look like a path.
const PATH_RESOLVERS: [&str; 2] = ["source-tree", CITATION_RESOLVER];

/// The reads, over one census and the graph built from it.
///
/// It borrows rather than owns for the reason the check layer's views do: a run
/// has already built both, and a surface that copied them would answer about a
/// corpus that no run evaluated.
pub struct Surface<'a> {
    census: &'a Census,
    graph: &'a Graph,
    shape: &'a Shape,
    taxonomy: &'a Taxonomy,
    relations: &'a Declarations,
    /// The two front-matter keys the graph phase reads by name, held so that a
    /// consumer which *writes* front matter writes it under the same two.
    config: &'a Config,
    /// The facet in the `scent` role, which is where a summary lives. A
    /// taxonomy that declares none has no cue to serve, and every pointer then
    /// carries a path and no summary.
    scent: Option<String>,
    /// The facet in the `name` role, which is where a heading lives. A taxonomy
    /// that declares none names no document, and a projection that needs a
    /// heading declines rather than inventing one.
    name: Option<String>,
    /// The facet in the `state` role and the role of each value, so that a
    /// neighbour can say a governing end at its initial state governs nothing
    /// yet (#1973).
    state: headwater_check::lifecycle_state::StateFacet,
    /// What replaced each replaced document, read off the edges once (#2775).
    replaced: lifecycle::Replaced,
}

/// One classified document, as a read sees it.
#[derive(Clone, Copy)]
pub struct Document<'a> {
    pub path: &'a str,
    pub kind: &'a str,
    /// The identifier, and `None` for a typed document that declares none.
    /// Such a document is not a node of the graph, and it is still a document a
    /// route may offer.
    pub id: Option<&'a str>,
    pub facets: &'a Mapping,
    /// The derivation the census recorded, which is what `explain` prints, and
    /// `None` where the census recorded none.
    ///
    /// A typed row always carries one, because kind resolution is how the row
    /// became typed. A generated row carries the same derivation when its
    /// front matter resolved a kind, and no derivation at all when the file
    /// carries a first-line marker and no block. The second shape reaches no
    /// index and no read here, and the type says so rather than a comment.
    pub derivation: Option<&'a Resolution>,
}

/// A pointer: what a read offers instead of content.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pointer {
    pub path: String,
    pub id: Option<String>,
    pub kind: String,
    /// What the document is called: the facet in the `name` role, and `None`
    /// where the taxonomy declares no such facet or the document leaves it
    /// empty. See [`Surface::name`].
    ///
    /// A path and an identifier are conventions an author chose, and this is a
    /// declaration. For most kinds the two agree and this adds little. For an
    /// `interface_contract` the name is the command a caller types, so a reader
    /// who is told the name knows what the document describes without opening
    /// it, and a reader who is told only `HW-IFACE-headwater-check` does not.
    pub name: Option<String>,
    /// The reader intent the kind serves, and `None` where the taxonomy
    /// declares none for it.
    pub purpose: Option<String>,
    /// The `scent` facet: the cue a reader decides on.
    pub summary: Option<String>,
    /// Whether no acceptance is read from the document's warrant, which a
    /// reader must be told. [AI integration](../../../../docs/spec/ai-integration.md): a pointer to an `asserted` document "states
    /// that warrant beside the summary", because nobody accepted the document
    /// and an agent that follows the pointer has to know before it reads.
    ///
    /// A declared warrant outside [authoring and lifecycle](../../../../docs/spec/authoring-and-lifecycle.md)'s closed set sets it too. Nothing in
    /// `acepted` or `proposed` says a person read the document, and a pointer
    /// that served one as vouched is the defect #1438 found.
    pub unwarranted: bool,
    /// The declared warrant, as written, when it is outside the closed set, so
    /// that a rendering says what it is rather than calling it `asserted`.
    ///
    /// Rust-only. The MCP contract carries `unwarranted` alone, and
    /// [`crate::json`] writes no member for this field, so the contract row in
    /// `docs/interfaces/headwater-mcp.md` does not move.
    pub outside: Option<String>,
    /// The state of the document and what replaced it, so that no reader takes
    /// a replaced document for one in force (#2775).
    pub lifecycle: Lifecycle,
}

/// What a traversal offers: the far end of one edge, with the cue that stands
/// at it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Neighbour {
    /// The relation as this document stands to the far end, so that every
    /// entry reads "this document `<relation>` the far end" (#1901). An edge
    /// read from the end that wrote it carries the key that end wrote, the
    /// canonical name or its declared inverse. An edge read from the far end
    /// carries the other name of the pair: the inverse where one is declared,
    /// and `<name> of` where none is. So both ends of one supersession read
    /// `supersedes` on the successor and `superseded_by` on the superseded
    /// document, whichever end wrote the edge.
    pub relation: String,
    /// Whether this document declared the edge or the far end did.
    pub inbound: bool,
    /// The far end. An edge that reaches an anchor or nothing carries no
    /// pointer, and [`Neighbour::target`] is what it reached instead.
    pub pointer: Option<Pointer>,
    /// The far end as a string, whatever it resolved to. For a list anchor it
    /// is [`Neighbour::targets`] joined by `, `, for a reader.
    pub target: String,
    /// The far end as its members, one per pattern of a list anchor, so that a
    /// pattern holding a comma stays one member (#1092). A bound anchor gives
    /// its normalized patterns, sorted, which is the anchor's identity order
    /// (HW-DR-0074). An anchor that binds nothing gives the members as written,
    /// in the written order. A document target gives its identifier, and an
    /// inbound edge gives the path of the document that declared it. Never
    /// empty, and `target` is always these joined by `, `.
    pub targets: Vec<String>,
    /// [AI integration](../../../../docs/spec/ai-integration.md): "`related` and `explain` serve the cue where one exists, and the
    /// target's summary otherwise."
    pub cue: Option<String>,
    /// Whether the cue came from the edge rather than from the target.
    pub cue_is_declared: bool,
    /// The initial state the governing end stands at, where the relation
    /// writes a state onto its target, and `None` otherwise. Such an edge has
    /// not landed: HW-DR-0086 rules that a source at its initial state retires
    /// nothing yet, so the end that will govern does not govern now, and
    /// [`Neighbour::render`] says so (#1973). JSON does not carry it.
    pub pending: Option<String>,
    /// Which end governs the reading of the pair, derived and never declared.
    pub governs: Governs,
    /// How many tree entries the far end reaches, in total and per pattern,
    /// where the far end is an anchor. `None` for a document target: a
    /// document's identity is not a pattern, and `headwater explain` states
    /// this as the denominator [HW-OBL-0104](../../../../docs/obligations/0104-a-governs-edge-reaches-the-path-it-names-and-nothing.md)
    /// records as absent ([HW-DR-0074](../../../../docs/decisions/0074-a-code-path-anchor-is-a-pattern-over-the-tree-and-it-binds-when-the-pattern-matches-at-least-one-entry.md)).
    pub reach: Option<headwater_graph::Reach>,
    /// The digest a `source-tree` anchor reaches now, beside the one the edge
    /// recorded, on an outbound edge whose resolver states a digest (#2016).
    /// `None` for an inbound edge, a document target, another resolver and an
    /// anchor with no digest, such as a literal that names a directory.
    pub digest: Option<Digest>,
}

/// What [`Neighbour::digest`] carries: the value `headwater check --fix` and
/// `--fix --baseline` write as `verified_revision` on the edge now, and what
/// the edge records (#2016).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Digest {
    /// The digest the anchor reaches now. It is the value a stamp writes, read
    /// from the one resolver that `relation.target.suspect` reads.
    pub current: String,
    /// The edge's `verified_revision`, where it records one.
    pub recorded: Option<String>,
    /// Whether the recorded digest is a baseline, which records no reading:
    /// the edge carries `verified_as: baseline`.
    pub baseline: bool,
}

impl<'a> Surface<'a> {
    pub fn over(
        census: &'a Census,
        graph: &'a Graph,
        shape: &'a Shape,
        taxonomy: &'a Taxonomy,
        relations: &'a Declarations,
        config: &'a Config,
    ) -> Self {
        let mut surface = Surface {
            census,
            graph,
            shape,
            taxonomy,
            relations,
            config,
            scent: shape.facet_in_role(SCENT).map(|facet| facet.name.clone()),
            name: shape.facet_in_role(NAME).map(|facet| facet.name.clone()),
            state: headwater_check::lifecycle_state::StateFacet::of(shape),
            replaced: lifecycle::Replaced::new(),
        };
        surface.replaced = lifecycle::replaced(&surface);
        surface
    }

    /// The front-matter keys the graph phase read by name.
    ///
    /// Carried rather than defaulted, for the reason the binary carries one
    /// copy of it: a caller that wrote an identifier under a second guess at
    /// the key would write a document that the identifier index does not read.
    pub fn config(&self) -> &'a Config {
        self.config
    }

    pub fn shape(&self) -> &'a Shape {
        self.shape
    }

    pub fn taxonomy(&self) -> &'a Taxonomy {
        self.taxonomy
    }

    /// The graph this surface reads.
    ///
    /// Every other read here is a projection of the graph and hands back a
    /// pointer or a neighbour, because [AI integration](../../../../docs/spec/ai-integration.md) rules that "a read never returns
    /// content". An export is the one caller that needs the graph itself: it
    /// carries the property graph rather than an answer computed from it, and a
    /// second traversal built out of [`Surface::related`] would be a second
    /// derivation of the edge set that could disagree with this one.
    pub fn graph(&self) -> &'a Graph {
        self.graph
    }

    pub fn relations(&self) -> &'a Declarations {
        self.relations
    }

    /// Every document of the corpus, in the census's own path order.
    ///
    /// "Every document" is `Outcome::node`'s answer and never a second one.
    /// The census admits a generated Markdown file that declares an identity as
    /// a document, and the identifier index and the edge builder both read it
    /// that way. A read here that answered `Typed` alone would hold a second
    /// definition of "is a document", and the two would disagree about exactly
    /// the files that a projection took over.
    ///
    /// That disagreement was live, and nothing reported it. `docs/spec/README.md`
    /// indexes the `spec_series` shelf; `docs/spec/open-questions.md` is a
    /// document of that shelf, carrying an identifier that three edges and 136
    /// citations reach; and the index dropped the row on the day a projection
    /// took the path. The export called its own node set "every node the census
    /// holds" while emitting one fewer than the graph carries.
    ///
    /// So a shelf index is the set of *documents*, and never the set of
    /// documents that a human typed. Which verb writes a file is a fact about
    /// its maintenance, and
    /// [the engine architecture](../../../../docs/spec/engine-architecture.md#projections)
    /// spends that fact on excusing the file from checks. It is not a fact
    /// about whether the corpus holds the document, and no reader of an index
    /// asks the first question.
    pub fn documents(&self) -> Vec<Document<'a>> {
        self.census
            .rows
            .iter()
            .filter_map(|row| self.of(row))
            .collect()
    }

    /// One census row as a document, and `None` for a row that the graph holds
    /// as no node.
    fn of(&self, row: &'a Row) -> Option<Document<'a>> {
        let (kind, derivation) = row.outcome.node()?;
        let document = row.document.as_ref()?;
        Some(Document {
            path: &row.path,
            kind,
            id: self
                .graph
                .index
                .by_path(&row.path)
                .and_then(|entry| entry.id.as_deref()),
            facets: row.facets().unwrap_or(&document.facets),
            derivation,
        })
    }

    /// The document at a path, or the one an identifier names.
    ///
    /// A path is tried first, because a path is what a reader has in hand when
    /// they ask. Both are accepted at one argument because [the engine architecture](../../../../docs/spec/engine-architecture.md) writes the
    /// verb as `headwater explain <path|identifier>`.
    pub fn find(&self, target: &str) -> Option<Document<'a>> {
        if let Some(document) = self.census.rows.iter().find(|row| row.path == target) {
            return self.of(document);
        }
        let node = self.graph.index.node(target)?;
        self.census
            .rows
            .iter()
            .find(|row| row.path == node.path)
            .and_then(|row| self.of(row))
    }

    /// The identifier index, as a read: [AI integration](../../../../docs/spec/ai-integration.md)'s `resolve_identifier`.
    ///
    /// A miss that an untyped document declares verbatim reports that
    /// document's path rather than a bare "not found", because "fix this
    /// link" is a different remedy from "type this document" and a caller
    /// that only hears "not found" cannot choose between them.
    /// [`headwater_graph::Index::near_miss`] is an exact match on `id` — it
    /// computes no fuzz over case or separator, so this is not the read for a
    /// typo that differs from every identifier this corpus carries, typed or
    /// not; that caller gets [`Resolved::Nothing`], the same as an invented
    /// identifier ([#845](https://github.com/headwater-ai/headwater/issues/845)).
    pub fn resolve_identifier(&self, id: &str) -> Resolved {
        match self.graph.index.node(id) {
            Some(node) => match self.find(&node.path) {
                Some(document) => Resolved::Document(Box::new(self.pointer(&document))),
                // A node of the index whose row carries no kind cannot happen:
                // the index types its nodes from the same census. Reported
                // rather than unwrapped, because a panic in a read an agent
                // calls is worse than a true statement about a strange corpus.
                None => Resolved::Nothing,
            },
            None => match self.graph.index.near_miss(id) {
                Some(node) => Resolved::NearMiss(node.path.clone()),
                None => Resolved::Nothing,
            },
        }
    }

    /// The documents that govern a path: [AI integration](../../../../docs/spec/ai-integration.md)'s `governing_docs_for_path`.
    ///
    /// [HW-DR-0074](../../../../docs/decisions/0074-a-code-path-anchor-is-a-pattern-over-the-tree-and-it-binds-when-the-pattern-matches-at-least-one-entry.md):
    /// "a query about a path matches the path against every pattern of every
    /// anchor and never against the string." A `code_path` anchor's target is
    /// one entry when it names one path with no wildcard, so this reaches the
    /// same edges it always did for one of those; it reaches every edge whose
    /// pattern (or list of patterns) admits `path`. A document target still
    /// answers by equality: a document's own identity is one identifier and
    /// never a pattern. An edge that is unbound because the one path it names
    /// is gone still answers for that path ([`Self::names_gone_path`], #2652), so a
    /// reader who deletes a file is told which document named it. The relation
    /// has to be one whose source governs, which
    /// is [the taxonomy model](../../../../docs/spec/taxonomy-model.md)'s derivation and not a name this function knows: an adopter
    /// who declares a governance relation of their own gets it for nothing.
    pub fn governing_docs_for_path(&self, path: &str) -> Vec<Pointer> {
        let mut pointers: Vec<Pointer> = Vec::new();
        for edge in self.governing_edges(path) {
            let Some(document) = self.find(&edge.source.path) else {
                continue;
            };
            let pointer = self.pointer(&document);
            if !pointers.contains(&pointer) {
                pointers.push(pointer);
            }
        }
        pointers.sort_by(|a, b| a.path.cmp(&b.path));
        pointers
    }

    /// The edges whose source governs `path`: the edges
    /// [`Self::governing_docs_for_path`] reads its documents from.
    ///
    /// `headwater route` reads the edges themselves where a pointer has to say
    /// which of them went suspect (#953), so the reach is stated here once.
    pub fn governing_edges<'s>(&'s self, path: &'s str) -> impl Iterator<Item = &'s Edge> + 's {
        self.graph.edges.iter().filter(move |edge| {
            self.governs_of(edge) == Governs::Source
                && match &edge.target {
                    anchor @ Target::Anchor { .. } => anchor.reaches(path),
                    Target::Document { path: target, .. } => target == path,
                    Target::Unbound(_) => self.names_gone_path(edge, path),
                    Target::Withheld { .. } => false,
                }
        })
    }

    /// Whether some edge reaches `path` as an anchor: a bound anchor whose
    /// pattern set admits it, or an edge that names it and found it gone.
    /// `headwater route` reads a path of a task as an anchor on this test.
    pub(crate) fn anchor_reaches(&self, path: &str) -> bool {
        self.graph
            .edges
            .iter()
            .any(|edge| edge.target.reaches(path) || self.names_gone_path(edge, path))
    }

    /// Whether `edge` is unbound because it names `path`, one path with no
    /// wildcard, and the source tree holds no such entry (#2652).
    ///
    /// [HW-DR-0074](../../../../docs/decisions/0074-a-code-path-anchor-is-a-pattern-over-the-tree-and-it-binds-when-the-pattern-matches-at-least-one-entry.md):
    /// "A value with no wildcard is a pattern that matches one entry." The
    /// entry is gone, so the edge binds nothing and stays unbound:
    /// `relation.target.unresolved` still reports it, and `explain` counts no
    /// reach for it. The one path that its pattern admits is still the path
    /// that the author named, and a query about that path is the query the
    /// decision answers from the pattern. The target is read as the resolver
    /// reads it, with `{root}` filled and the path normalized (#2716). Three
    /// bounds keep every other dead edge silent:
    ///
    /// - The reason is that nothing was found at the target, and the relation
    ///   admits a path of the tree there. [`Unbound::AnchorUnresolved`] is a
    ///   resolver that says so. [`Unbound::NoSuchTarget`] and
    ///   [`Unbound::NoAnchorAdmits`] say it for every kind the relation
    ///   admits, so they answer only where [`Self::admits_a_path`] holds: an
    ///   identifier that no document carries is no path. Every other reason
    ///   says that something is there, or that nobody looked.
    /// - A value with `*` or `?` is a pattern with a wildcard. A dead one
    ///   admits no entry, and it answers nothing, also for its own text.
    /// - A list answers nothing, for a dead member and for a member that
    ///   matches: "A list with one dead member binds nothing".
    pub(crate) fn names_gone_path(&self, edge: &Edge, path: &str) -> bool {
        let looked = match &edge.target {
            Target::Unbound(Unbound::AnchorUnresolved { .. }) => true,
            Target::Unbound(Unbound::NoSuchTarget { .. } | Unbound::NoAnchorAdmits { .. }) => {
                self.admits_a_path(edge)
            }
            _ => false,
        };
        let [raw] = edge.raw_targets.as_slice() else {
            return false;
        };
        looked
            && !path.contains(['*', '?'])
            && fill_root(raw, self.graph.named_roots())
                .and_then(|filled| normalize(&filled))
                .is_ok_and(|named| named == path)
    }

    /// Whether the relation of `edge` admits, at the end its target sits at,
    /// an anchor kind whose resolver reads the target as a path of the tree.
    fn admits_a_path(&self, edge: &Edge) -> bool {
        let Some(named) = self.relations.named(&edge.declared) else {
            return false;
        };
        let permitted = match edge.direction {
            Direction::AsDeclared => &named.relation.to,
            Direction::Inverse => &named.relation.from,
        };
        permitted
            .iter()
            .filter_map(|kind| self.relations.anchor(kind))
            .any(|anchor| PATH_RESOLVERS.contains(&anchor.resolver.as_str()))
    }

    /// Every edge that reaches this document or leaves it: [AI integration](../../../../docs/spec/ai-integration.md)'s `related`.
    ///
    /// Both directions, because a reader who holds a document is owed what
    /// points at it as much as what it points at. The order is the declaration
    /// order of the outbound edges and then of the inbound ones, which is the
    /// order the graph holds and so the order two runs agree on.
    pub fn related(&self, document: &Document<'a>) -> Vec<Neighbour> {
        let mut neighbours = Vec::new();
        for edge in &self.graph.edges {
            if edge.source.path == document.path {
                neighbours.push(self.neighbour(edge, false));
            }
        }
        for edge in &self.graph.edges {
            let Target::Document { path, .. } = &edge.target else {
                continue;
            };
            if path == document.path {
                neighbours.push(self.neighbour(edge, true));
            }
        }
        neighbours
    }

    fn neighbour(&self, edge: &Edge, inbound: bool) -> Neighbour {
        let declared = self.relations.named(&edge.declared);
        // The relation is named as the edge reads from this end (#1901).
        // `edge.declared` is the canonical name, so an edge an author wrote
        // under the inverse key reads the other way round already, and
        // reading it from the far end flips it back.
        let flipped = inbound != (edge.direction == Direction::Inverse);
        let relation = match flipped {
            false => edge.declared.clone(),
            true => declared
                .as_ref()
                .and_then(|named| named.relation.inverse.clone())
                .unwrap_or_else(|| format!("{} of", edge.declared)),
        };
        let far = match inbound {
            true => self.find(&edge.source.path),
            false => match &edge.target {
                Target::Document { path, .. } => self.find(path),
                _ => None,
            },
        };
        let pointer = far.as_ref().map(|document| self.pointer(document));
        // AI integration (docs/spec/ai-integration.md): the cue where one exists, and the target's summary otherwise.
        // The cue is an attribute the referring document wrote, so it stands on
        // the outbound reading of the edge and never on the inbound one: a
        // reader arriving from the far end did not read that text.
        let declared_cue = match inbound {
            true => None,
            false => edge
                .attributes
                .iter()
                .find(|entry| entry.key.value == headwater_graph::edges::CUE)
                .and_then(|entry| entry.value.value.as_scalar())
                .map(|scalar| scalar.text.clone()),
        };
        let pending = self.pending_of(edge);
        Neighbour {
            relation,
            inbound,
            pending,
            cue_is_declared: declared_cue.is_some(),
            cue: declared_cue
                .or_else(|| pointer.as_ref().and_then(|pointer| pointer.summary.clone())),
            target: match inbound {
                true => edge.source.path.clone(),
                // The human-facing join, not the identity: `Target::resolution`
                // and `Edge::normalized_target` key a cache and a duplicate-edge
                // check, and a list anchor's identity is not written for a
                // reader (see `Target::anchor_display`).
                false => edge
                    .target
                    .anchor_display()
                    .unwrap_or_else(|| edge.normalized_target()),
            },
            targets: match (inbound, &edge.target) {
                (true, _) => vec![edge.source.path.clone()],
                (false, Target::Anchor { patterns, .. }) => patterns
                    .iter()
                    .map(|member| member.pattern.clone())
                    .collect(),
                (false, Target::Document { id, .. }) => vec![id.clone()],
                (false, Target::Withheld { .. } | Target::Unbound(_)) => edge.raw_targets.clone(),
            },
            governs: match (self.governs_of(edge), inbound) {
                (Governs::Neither, _) => Governs::Neither,
                (end, false) => end,
                // An inbound edge is the same edge read from the other side, so
                // the end that governs is the other one.
                (Governs::Source, true) => Governs::Target,
                (Governs::Target, true) => Governs::Source,
            },
            reach: match inbound {
                true => None,
                false => edge.target.reach(),
            },
            digest: match (inbound, &edge.target) {
                (
                    false,
                    Target::Anchor {
                        resolver, revision, ..
                    },
                ) if resolver == "source-tree" => revision.get().map(|current| Digest {
                    current: current.to_string(),
                    recorded: edge.verified_revision().map(str::to_string),
                    baseline: edge.verified_as_baseline(),
                }),
                _ => None,
            },
            pointer,
        }
    }

    /// Which end of an edge governs the reading, as this edge is written.
    ///
    /// The relation derives it for its declared orientation, and an author who
    /// wrote the inverse wrote the same edge from the other end. So the answer
    /// is flipped for an inverse edge. Without that flip a succession pair
    /// where both halves are written reports two contradictory orders, and the
    /// half that wins is whichever the sort reached last. The fixture tree
    /// caught exactly that: it offered the superseded decision first.
    ///
    /// The direction comes off the edge and never from the name. `Edge::declared`
    /// is the canonical relation, resolved when the edge was built, so asking
    /// the declarations for it again always answers `AsDeclared` and the flip
    /// never fires. That is the defect this comment is here to keep fixed.
    /// The initial state the governing end of an edge stands at, where the
    /// relation declares `on_target.set_state`. Every other edge, and a
    /// governing end that stands anywhere else, gives `None`.
    ///
    /// The state is read through its role, as `lifecycle.state.not_set_by_edge`
    /// and `lifecycle.state.set_after_initial` read it, so `explain` and the
    /// check agree on which edges have landed.
    fn pending_of(&self, edge: &Edge) -> Option<String> {
        let named = self.relations.named(&edge.declared)?;
        named.relation.sets_target_state.as_ref()?;
        let governing = match self.governs_of(edge) {
            Governs::Source => self.find(&edge.source.path)?,
            Governs::Target => match &edge.target {
                Target::Document { path, .. } => self.find(path)?,
                _ => return None,
            },
            Governs::Neither => return None,
        };
        lifecycle::initial(&self.state, &governing).map(str::to_string)
    }

    fn governs_of(&self, edge: &Edge) -> Governs {
        let Some(named) = self.relations.named(&edge.declared) else {
            return Governs::Neither;
        };
        match (named.relation.governs(), edge.direction) {
            (governs, Direction::AsDeclared) => governs,
            (Governs::Source, Direction::Inverse) => Governs::Target,
            (Governs::Target, Direction::Inverse) => Governs::Source,
            (Governs::Neither, _) => Governs::Neither,
        }
    }

    /// The state of a document and what replaced it.
    pub fn lifecycle(&self, document: &Document<'a>) -> Lifecycle {
        let stands = lifecycle::stands(&self.state, document);
        Lifecycle {
            state: stands.map(|(state, _)| state.to_string()),
            standing: stands.map(|(_, standing)| standing),
            replaced_by: self
                .replaced
                .get(document.path)
                .cloned()
                .unwrap_or_default(),
        }
    }

    /// A pointer to one document.
    pub fn pointer(&self, document: &Document<'a>) -> Pointer {
        Pointer {
            path: document.path.to_string(),
            id: document.id.map(str::to_string),
            kind: document.kind.to_string(),
            name: self.name(document),
            purpose: self
                .shape
                .purpose_of(document.kind)
                .map(|purpose| purpose.name.clone()),
            summary: self.summary(document),
            unwarranted: self
                .warrant(document)
                .is_some_and(|warrant| warrant == ASSERTED || !headwater_doc::is_warrant(&warrant)),
            outside: self
                .warrant(document)
                .filter(|warrant| !headwater_doc::is_warrant(warrant)),
            lifecycle: self.lifecycle(document),
        }
    }

    /// The cue that stands on the document itself.
    pub fn summary(&self, document: &Document<'a>) -> Option<String> {
        let name = self.scent.as_deref()?;
        document
            .facets
            .get(name)
            .and_then(|node| node.value.as_scalar())
            .map(|scalar| scalar.text.clone())
    }

    /// What the document is called: the value of the facet in the `name` role.
    ///
    /// `None` covers two states that a caller has to tell apart, and
    /// [`Surface::name_facet`] is how. Either this taxonomy declares no facet
    /// in the role at all, or it declares one and this document leaves it
    /// empty. The repair is a declaration in the first case and an edit to the
    /// document in the second.
    pub fn name(&self, document: &Document<'a>) -> Option<String> {
        let facet = self.name.as_deref()?;
        document
            .facets
            .get(facet)
            .and_then(|node| node.value.as_scalar())
            .map(|scalar| scalar.text.clone())
            .filter(|text| !text.trim().is_empty())
    }

    /// The facet this taxonomy puts in the `name` role, when it declares one.
    pub fn name_facet(&self) -> Option<&str> {
        self.name.as_deref()
    }

    /// What stands behind the document, from the provenance block.
    ///
    /// The block belongs to the engine rather than to a taxonomy, so the read
    /// lives beside the parse. A second reader here would be a second answer
    /// to the question that decides whether a pointer states its warrant.
    pub fn warrant(&self, document: &Document<'a>) -> Option<String> {
        headwater_doc::warrant(document.facets).map(str::to_string)
    }
}

/// What an identifier resolved to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Resolved {
    Document(Box<Pointer>),
    /// No typed document carries the identifier, and an untyped one declares
    /// it verbatim: the path of that document. Never a fuzzy match — see
    /// [`Surface::resolve_identifier`].
    NearMiss(String),
    Nothing,
}

impl Neighbour {
    /// One traversal as one line: where it goes, under what relation, with the
    /// cue that stands there and the end that governs the reading.
    ///
    /// One rendering, used by `explain` and by the MCP `related` tool. A client
    /// and a terminal that read different text about one edge is the drift this
    /// crate is written to avoid.
    pub fn render(&self) -> String {
        use std::fmt::Write;
        // Every value here can come from a document, so each one goes through
        // `visible`: no control character reaches a terminal or a CI log, and
        // no value opens a line with `::` (#2069). A clean value is borrowed.
        let mut line = format!(
            "{} {} {}",
            match self.inbound {
                true => "from",
                false => "to",
            },
            visible(&self.target),
            visible(&self.relation)
        );
        if let Some(cue) = &self.cue {
            let _ = write!(
                line,
                " — {}{}",
                visible(cue),
                match self.cue_is_declared {
                    true => "",
                    false => " (the target's own summary)",
                }
            );
        }
        // An edge whose governing end is still at its initial state has not
        // landed, so neither end governs yet. Saying "governs" there is what
        // an author read as a supersession that took effect (#1973).
        match (&self.governs, &self.pending) {
            (Governs::Source, Some(state)) => {
                let _ = write!(
                    line,
                    " [this document will govern the reading once it leaves `{}`]",
                    visible(state)
                );
            }
            (Governs::Target, Some(state)) => {
                let _ = write!(
                    line,
                    " [that document will govern the reading once it leaves `{}`]",
                    visible(state)
                );
            }
            (Governs::Source, None) => line.push_str(" [this document governs the reading]"),
            (Governs::Target, None) => line.push_str(" [that document governs the reading]"),
            (Governs::Neither, _) => {}
        }
        // HW-DR-0074: the denominator HW-OBL-0104 recorded as absent — how
        // many entries an anchor reaches, in total and per pattern it holds.
        if let Some(reach) = &self.reach {
            match reach.members.as_slice() {
                [_] => {
                    let _ = write!(
                        line,
                        " ({}reaches {} {})",
                        match reach.consumers.is_empty() {
                            true => "",
                            false => "for the consumers of this corpus, ",
                        },
                        reach.total,
                        match reach.total {
                            1 => "entry",
                            _ => "entries",
                        }
                    );
                }
                members => {
                    let breakdown = members
                        .iter()
                        .map(|(pattern, paths)| {
                            let whose = match reach.consumers.contains(pattern) {
                                true => " for the consumers of this corpus",
                                false => "",
                            };
                            format!("{}{whose}: {}", visible(pattern), paths.len())
                        })
                        .collect::<Vec<String>>()
                        .join(", ");
                    let _ = write!(line, " (reaches {} entries — {breakdown})", reach.total);
                }
            }
        }
        // The digest a stamp writes now, beside the one the edge records, so
        // an author can compare the two without a shell recipe (#2016).
        if let Some(digest) = &self.digest {
            let _ = write!(line, " (content now {}, ", visible(&digest.current));
            match (&digest.recorded, digest.baseline) {
                (None, _) => line.push_str("none recorded)"),
                (Some(recorded), false) => {
                    let _ = write!(line, "recorded {})", visible(recorded));
                }
                (Some(recorded), true) => {
                    let _ = write!(
                        line,
                        "recorded {} as a baseline, which records no reading)",
                        visible(recorded)
                    );
                }
            }
        }
        line
    }
}

impl Pointer {
    /// The pointer as one line: the path, what the document is called, the
    /// summary, and the warrant where a reader has to be told.
    ///
    /// The name is parenthesized rather than run into the summary with a second
    /// dash, so that a reader and a script can both tell the declaration from
    /// the prose beside it. A document that declares no name renders exactly as
    /// it did before this field existed.
    ///
    /// Every value goes through `visible`, because each one comes from a
    /// document and `route`, `explain` and the MCP tools all print this line
    /// (#2069). `Route::render_at` paints `visible(&self.path)`, so the two
    /// agree on the text they look for.
    pub fn render(&self) -> String {
        let mut line = visible(&self.path).into_owned();
        if let Some(name) = &self.name {
            line.push_str(" (");
            line.push_str(&visible(name));
            line.push(')');
        }
        if let Some(summary) = &self.summary {
            line.push_str(" — ");
            line.push_str(&visible(summary));
        }
        match (&self.outside, self.unwarranted) {
            (Some(warrant), _) => line.push_str(&format!(
                " [warrant `{}` is not one of the four values: no acceptance is read from it]",
                visible(warrant)
            )),
            (None, true) => line.push_str(" [asserted: nobody accepted this document]"),
            (None, false) => {}
        }
        // No mark means that the document is live (#2775).
        if let Some(said) = self.lifecycle.said() {
            line.push_str(&format!(" [{said}]"));
        }
        line
    }
}

/// The one sentence that refuses a path outside the repository, for every
/// reader that finds a document by a typed path
/// ([#1249](https://github.com/headwater-ai/headwater/issues/1249)).
///
/// `headwater explain` and `headwater show` print it on standard error after
/// their own `headwater: ` prefix, and the MCP `explain`, `related` and
/// `governing_docs_for_path` tools answer it with a newline. A path is outside
/// when it is absolute and not under the root, when a `..` climbs above the
/// root, when a segment is not UTF-8, or when it passes through a symlink that
/// leads out of the root ([`headwater_census::walk::within`]). One function, so
/// the five routes cannot drift into five wordings again. It is the row of
/// `docs/interfaces/headwater-explain.md`'s refusal table. It carries no
/// newline and no prefix, because both belong to the channel.
pub fn outside_text(target: &str) -> String {
    format!(
        "`{}` is outside this repository, or is not a path it can read",
        visible(target)
    )
}

/// The words of a string, lowercased, in the order they were written.
///
/// A term is two characters or more. One character discriminates nothing at the
/// scale a corpus works at, and it costs a comparison against every declared
/// purpose.
///
/// This is deliberately not a tokenizer with a language model behind it. [AI integration](../../../../docs/spec/ai-integration.md)
/// makes routing "a search over the corpus's intentional structure, not over
/// its prose", so the words here are matched against declarations that an
/// author wrote. The engine holds one vocabulary of its own, the function words
/// of English in [`route`], and no term is removed here for being one: a term
/// that the gate of a route passes over is still a term of the task.
pub fn terms(text: &str) -> Vec<String> {
    let mut terms: Vec<String> = Vec::new();
    for word in text.split(|c: char| !c.is_alphanumeric()) {
        if word.chars().count() < 2 {
            continue;
        }
        let word = word.to_lowercase();
        if !terms.contains(&word) {
            terms.push(word);
        }
    }
    terms
}
