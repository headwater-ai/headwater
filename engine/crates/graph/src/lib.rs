// SPDX-License-Identifier: Apache-2.0
//! Graph build: edges, the identifier index, external anchors, and a report of
//! what did not resolve.
//!
//! [The engine architecture](../../../../docs/spec/engine-architecture.md) puts this phase
//! after the census and before every check: it "resolves relations into edges,
//! indexes identifiers, binds external anchors (code paths, work items, URLs),
//! and reports what it could not resolve".
//!
//! # The input set is the census, and the census is the whole input
//!
//! Only a row that resolved a kind can be an edge endpoint, because both ends
//! of a declared relation are kinds. Which rows those are is
//! [`headwater_census::census::Outcome::node`]'s answer rather than a second
//! reading here, and it holds a typed document and a generated document that
//! declared an identity. A row carries
//! the document it read, so nothing here opens a file. Two passes over one
//! corpus can disagree — an edit between them, or one rule drifting from the
//! other — and the disagreement would be between the denominator and the
//! graph, which is the pair that coverage is computed from.
//!
//! # What this phase decides, and what it refuses to decide
//!
//! It decides identity: which document an identifier names, which node two
//! spellings of an anchor are, and which relation an authored name is. Each one
//! is a **correctness root** in the sense of
//! [the check layer](../../../../docs/spec/check-layer.md#the-correctness-roots):
//! wrong, it produces no error anywhere, and every check over it passes on the
//! wrong graph.
//!
//! It decides nothing about legality. Whether the kinds at the two ends are
//! permitted, whether a reciprocal half is missing, whether an instance
//! attribute is declared, whether a prose link should have been a relation —
//! each is a check, checks carry severities, and the check layer is
//! [M3](https://github.com/headwater-ai/headwater/milestone/3). This crate
//! reports outcomes and no severities, for the same reason
//! [`headwater_census`] does: whether an unresolved target blocks a run is a
//! control's business.
//!
//! # Example
//!
//! ```no_run
//! use headwater_census::{census, shelves::Taxonomy, walk::Corpus};
//! use headwater_graph::{anchors::Resolvers, declarations::Declarations, Config, Graph};
//!
//! let corpus = Corpus::new(".", "docs");
//! let root = headwater_yaml::load("shelves: {}\n").unwrap();
//! let root = root.value.as_map().unwrap();
//! let taxonomy = Taxonomy::read(root).unwrap();
//! let declarations = Declarations::read(root).unwrap();
//!
//! let taken = census::take(&corpus, &taxonomy);
//! let graph = Graph::build(&taken, &declarations, &Resolvers::over(&corpus), &corpus, &Config::default());
//! print!("{}", graph.render(headwater_graph::Detail::Exceptions));
//! ```

pub mod anchors;
pub mod comments;
pub mod declarations;
pub mod edges;
pub mod index;
pub mod links;
pub mod mentions;
pub mod scope;

pub use declarations::{Declarations, Direction, Reciprocal};
pub use edges::{Edge, Reach, Target, Unbound};
pub use index::{Index, Node};

use headwater_census::census::Census;
use headwater_census::walk::Corpus;
use headwater_paint::visible;

/// The two front-matter keys this phase reads by name.
///
/// Both are parameters, and both are settled. [HW-DR-0068](../../../../docs/decisions/0068-the-front-matter-key-that-carries-a-minted-identifier-is-id.md)
/// names `id` as the key that carries the value a kind's `identifier:
/// {scheme: …}` facet mints, and
/// [Q4](../../../../docs/spec/decisions.md#q4--relation-storage) names
/// `relations:`. Each stays a parameter rather than a literal, so a future
/// change to either declaration changes one default and not every call site.
#[derive(Clone, Debug)]
pub struct Config {
    pub identifier_facet: String,
    pub relations_facet: String,
    /// The facet that lists the identifiers a document carried before its
    /// current one, and `None` when the taxonomy declares no facet in the
    /// `former_identifier` role (#2025). It is found by role and never by name,
    /// so a taxonomy that names it differently still reaches the index.
    pub former_identifier_facet: Option<String>,
    /// Which `id` values are identifiers of this corpus, and `None` where no
    /// declaration was supplied, so that every `id` counts as it did before
    /// [HW-DR-0166](../../../../docs/decisions/0166-an-id-value-is-a-claimed-identifier-only-where-a-scheme-covers-it.md).
    /// A shipped caller supplies it from the lock, and `Config::default()` is
    /// for the tests that build a graph with no taxonomy.
    pub claims: Option<Claims>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            identifier_facet: "id".to_string(),
            relations_facet: "relations".to_string(),
            former_identifier_facet: None,
            claims: None,
        }
    }
}

/// The declarations that say which `id` values this corpus claims
/// ([HW-DR-0166](../../../../docs/decisions/0166-an-id-value-is-a-claimed-identifier-only-where-a-scheme-covers-it.md)).
///
/// An `id` value is a claimed identifier where the document's kind declares
/// an identifier scheme, or where the pattern of any declared scheme admits
/// the value. Any other `id` is a name that another tool owns, such as the
/// `id: index` a site generator writes on each page. The index keeps such a
/// value, and the readers that compare identifiers skip it.
#[derive(Clone, Debug, Default)]
pub struct Claims {
    /// The parsed pattern of each declared scheme whose pattern parses. A
    /// pattern that does not parse admits nothing.
    pub templates: Vec<headwater_meta::identifier::Template>,
    /// Every kind that declares an identifier scheme, itself or through an
    /// ancestor.
    pub kinds: std::collections::BTreeSet<String>,
}

impl Claims {
    /// Whether `value`, written as the `id` (or a former identifier) of a
    /// document of `kind`, is an identifier of this corpus. The test is
    /// [`headwater_meta::identifier::Template::admits`], the exact match, and
    /// not the prefix.
    pub fn counts(&self, value: &str, kind: Option<&str>) -> bool {
        kind.is_some_and(|kind| self.kinds.contains(kind))
            || self.templates.iter().any(|template| template.admits(value))
    }
}

/// How much of the graph to write out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Detail {
    /// Every node, every edge and every link. Right for a fixture tree, where
    /// each one is the point.
    EveryRow,
    /// The totals, the anchors, and everything that did not resolve.
    Exceptions,
}

/// The corpus graph.
#[derive(Clone, Debug)]
pub struct Graph {
    pub index: Index,
    pub edges: Vec<Edge>,
    pub links: Vec<links::Link>,
    pub skipped: links::Skipped,
    /// The first prose mention of each document by each other document, in
    /// the author's own text. None of them is an edge (#1977).
    pub mentions: Vec<mentions::Mention>,
    /// What a `relations:` block declared that produced no edge.
    pub problems: Vec<edges::Reported>,
    /// What each declared governed-scope pattern admits from the tree, walked
    /// by the same resolvers the edges were bound with (#951). Empty where the
    /// taxonomy declares no scope, and then the build walks nothing for it.
    ///
    /// This holds the governed scope only. A scope on an anchor kind whose
    /// resolver is `comment-scan` says where to look for a citation, so its
    /// reach is in [`Graph::citations`] and counts in no coverage reading:
    /// `taxonomy audit` and `relation.scope.ungoverned` both read this field
    /// alone ([HW-DR-0122](../../../../docs/decisions/0122-comment-scan-reads-a-citation-in-the-comment-syntax-of-its-file-and-a-test-site-scope-says-where-to-look.md)).
    pub scope: Vec<scope::Reach>,
    /// Each minted identifier that a file of a citation scope cites, read in
    /// this build. Empty where no anchor kind of resolver `comment-scan`
    /// declares a scope, or where none declares the `pattern` that registers
    /// the resolver. `relation.citation.undeclared` reads it.
    pub citations: Vec<scope::Citation>,
    /// The directory the corpus was read from, which [`links::bind`] asked
    /// whether a file outside the index stands at a path. `check --fix` asks
    /// it again when it binds a rewritten destination (#2383).
    pub base: std::path::PathBuf,
    /// The corpus roots the edges were bound under, as `corpus.roots` holds
    /// them. A rule that reads a target the resolvers never saw, such as a
    /// `governs` entry of a prior version, fills its `{root}` from these
    /// ([`anchors::fill_root`]), so it reads the target as the build read the
    /// current one (#2497).
    pub roots: Vec<String>,
    /// The identifier of each of `roots`, in that order, and empty where the
    /// declaration gives none. `{root:<id>}` in a target is read from these.
    pub root_ids: Vec<String>,
    /// The sites `corpus.sites` declares, which [`links::bind`] read the
    /// paths under. The anchors of `link.fragment.unresolved`, the patch of
    /// `link.path.unresolved` and the cache key read these same values, so no
    /// reader of a link reads it a second way (HW-DR-0179).
    pub sites: Vec<headwater_resolve::sites::Site>,
}

/// What phase A could not make of one document.
///
/// Both lists hold what this build already decided, in the order it recorded
/// them. The type exists so that a check over one document reads the build's
/// answer rather than deriving a second one from the same front matter. Two
/// readings of one `relations:` block are two definitions of a defect, and only
/// the build's reading carries the resolution it did: whether two spellings of
/// one anchor are one target is a fact the resolvers hold, and no reader of
/// front matter alone reaches it.
#[derive(Clone, Debug, Default)]
pub struct Trouble<'a> {
    /// What the identifier index could not make of the document.
    pub identity: Vec<&'a index::Reported>,
    /// What the edge build could not make of its `relations:` block.
    pub relations: Vec<&'a edges::Reported>,
}

impl Trouble<'_> {
    pub fn is_empty(&self) -> bool {
        self.identity.is_empty() && self.relations.is_empty()
    }
}

/// An external anchor, as a node: one identity, however many edges reach it.
#[derive(Clone, Debug)]
pub struct AnchorNode {
    pub anchor_kind: String,
    pub resolver: String,
    pub normalized: String,
    /// The patterns this node holds, sorted and joined by `, `, for a caller
    /// that renders this node to a reader rather than keying an identity or
    /// an exported node with it — see `Target::anchor_display`. Equal to
    /// `normalized` for a single pattern, where the two never differ.
    pub display: String,
    /// Every pattern this node holds, in the sorted order of its identity: one
    /// entry for a single pattern, and one per member for a list anchor
    /// ([HW-DR-0074](../../../../docs/decisions/0074-a-code-path-anchor-is-a-pattern-over-the-tree-and-it-binds-when-the-pattern-matches-at-least-one-entry.md)).
    /// A consumer that has only `normalized` has a length-prefixed encoding for
    /// a list, which is an identity and not a path (#1247).
    pub patterns: Vec<String>,
    /// The patterns of this node that are for the consumers of this corpus and
    /// that match nothing here. The report names each one, because no rule
    /// gives a finding for it
    /// ([HW-DR-0210](../../../../docs/decisions/0210-a-governs-pattern-that-opens-with-consumer-is-for-the-consumers-of-the-corpus-and-can-match-nothing-here.md)).
    pub unmatched: Vec<String>,
    pub excluded_by: Option<String>,
    pub edges: usize,
}

impl Graph {
    pub fn build(
        census: &Census,
        declarations: &Declarations,
        resolvers: &anchors::Resolvers,
        corpus: &Corpus,
        config: &Config,
    ) -> Self {
        let index = Index::build(census, config);
        let (edges, problems) = edges::build(census, &index, declarations, resolvers, config);
        let (links, skipped) = links::bind(census, &index, &corpus.base, &corpus.sites);
        let mentions = mentions::bind(census, &index);
        let (cited, governed) = scope::Scope::declared(declarations).split_citations();
        let scope = governed.reach(resolvers);
        let citations = cited.citations(resolvers);
        Graph {
            index,
            edges,
            links,
            skipped,
            mentions,
            problems,
            scope,
            citations,
            base: corpus.base.clone(),
            roots: corpus.roots.clone(),
            root_ids: corpus.root_ids.clone(),
            sites: corpus.sites.clone(),
        }
    }

    /// The corpus roots with their identifiers, as the resolvers read them.
    pub fn named_roots(&self) -> headwater_resolve::roots::Named<'_> {
        headwater_resolve::roots::Named {
            paths: &self.roots,
            ids: &self.root_ids,
        }
    }

    /// Everything phase A could not make of one document, by path.
    ///
    /// One lookup rather than two, because a defect of the identifier index and
    /// a defect of a `relations:` block are one document's news to one author.
    /// A caller that filtered the two lists itself would be a second reading of
    /// which report belongs to which file.
    pub fn about(&self, path: &str) -> Trouble<'_> {
        Trouble {
            identity: self
                .index
                .defects
                .iter()
                .filter(|defect| defect.path == path)
                .collect(),
            relations: self
                .problems
                .iter()
                .filter(|problem| problem.path == path)
                .collect(),
        }
    }

    /// The distinct anchors the edges reach, in normalized order.
    ///
    /// One entry per identity rather than one per edge. That is what makes the
    /// count readable as an answer to "what does this corpus govern", and it is
    /// the count a resolver that mis-normalizes gets wrong.
    pub fn anchor_nodes(&self) -> Vec<AnchorNode> {
        let mut nodes: Vec<AnchorNode> = Vec::new();
        for edge in &self.edges {
            let Target::Anchor {
                anchor_kind,
                resolver,
                normalized,
                excluded_by,
                // An anchor node is one entry per identity, and a revision is a
                // property of one state of that identity rather than of the
                // node. `Target::resolution` is where it has to appear. Every
                // pattern the anchor holds is folded into `normalized`
                // already, and `Target::reach` is where a caller reads what
                // each one matched. The node keeps the patterns themselves.
                revision: _,
                patterns,
            } = &edge.target
            else {
                continue;
            };
            match nodes
                .iter_mut()
                .find(|node| &node.normalized == normalized && &node.anchor_kind == anchor_kind)
            {
                Some(node) => node.edges += 1,
                None => nodes.push(AnchorNode {
                    anchor_kind: anchor_kind.clone(),
                    resolver: resolver.clone(),
                    normalized: normalized.clone(),
                    display: edge
                        .target
                        .anchor_display()
                        .unwrap_or_else(|| normalized.clone()),
                    patterns: patterns
                        .iter()
                        .map(|member| member.pattern.clone())
                        .collect(),
                    unmatched: patterns
                        .iter()
                        .filter(|member| member.consumer && member.matched.is_empty())
                        .map(|member| member.pattern.clone())
                        .collect(),
                    excluded_by: excluded_by.clone(),
                    edges: 1,
                }),
            }
        }
        nodes.sort_by(|a, b| a.normalized.cmp(&b.normalized));
        nodes
    }

    /// Edge counts per outcome class, in the order the classes are declared.
    pub fn counts(&self) -> Vec<(&'static str, usize)> {
        let mut document = 0;
        let mut anchor = 0;
        let mut withheld = 0;
        let mut unbound = 0;
        for edge in &self.edges {
            match edge.target {
                Target::Document { .. } => document += 1,
                Target::Anchor { .. } => anchor += 1,
                Target::Withheld { .. } => withheld += 1,
                Target::Unbound(_) => unbound += 1,
            }
        }
        vec![
            ("to a document", document),
            ("to an anchor", anchor),
            ("withheld", withheld),
            ("unbound", unbound),
        ]
    }

    /// Prose-link counts per binding class.
    pub fn link_counts(&self) -> Vec<(&'static str, usize)> {
        let mut corpus = 0;
        let mut repository = 0;
        let mut external = 0;
        let mut same = 0;
        let mut broken = 0;
        for link in &self.links {
            match &link.binding {
                links::Binding::Corpus { .. } => corpus += 1,
                links::Binding::Repository { .. } => repository += 1,
                links::Binding::External => external += 1,
                links::Binding::SameDocument => same += 1,
                links::Binding::Missing { .. } | links::Binding::Unnormalizable { .. } => {
                    broken += 1;
                }
            }
        }
        vec![
            ("to a corpus file", corpus),
            ("to a repository file", repository),
            ("to this document", same),
            ("outside the repository", external),
            ("broken", broken),
        ]
    }

    /// The fragment-bearing links, by which document a fragment names a heading
    /// of.
    ///
    /// These are the links `link.fragment.unresolved` can read, before it
    /// drops a link into a file that carries no parsed document. The rule's
    /// own count, after that, is `headwater_check::fragment::compared`, which
    /// needs the heading lists this crate does not build. The two arms are
    /// counted apart because the rule read only the first one until its third
    /// edition, and a reader comparing an old report with a new one should see
    /// which half moved.
    pub fn fragment_counts(&self) -> Vec<(&'static str, usize)> {
        let mut same = 0;
        let mut across = 0;
        for link in &self.links {
            if link.fragment.as_deref().unwrap_or_default().is_empty() {
                continue;
            }
            match &link.binding {
                links::Binding::SameDocument => same += 1,
                links::Binding::Corpus { .. } => across += 1,
                _ => {}
            }
        }
        vec![
            ("carrying a fragment into this document", same),
            ("carrying a fragment into another corpus document", across),
        ]
    }

    /// How many prose links carry text that is exactly the identifier of a
    /// document and reach a document that carries an identifier, a link into
    /// the document that wrote it included. That is every link
    /// `link.identifier.mismatch` compares, whether it agrees or not, because
    /// both read [`links::Link::named`].
    pub fn identifier_link_count(&self) -> usize {
        self.links
            .iter()
            .filter(|link| link.named().is_some())
            .count()
    }

    /// The graph as text.
    ///
    /// The totals come first and they account for every declared edge half,
    /// whatever `detail` then prints. Same order and same argument as the
    /// census: a reader who checks nothing else still sees the denominator.
    ///
    /// The prose-link accounting is the one thing [`Detail::Exceptions`] leaves
    /// out, and the reason is what a recorded file is for. A node count and an
    /// edge count move when somebody adds a document or declares a relation,
    /// which is the event the record exists to show. A link count moves when
    /// somebody writes a sentence with a link in it, so a fixture that held one
    /// would change on nearly every commit, and a file that changes on every
    /// commit is a file nobody reads. What survives at that grain is the number
    /// that a regression moves: how many links did not resolve.
    pub fn render(&self, detail: Detail) -> String {
        use std::fmt::Write;
        let mut out = String::new();

        let _ = writeln!(
            out,
            "{} nodes, {} declared edge halves",
            self.index.typed.len(),
            self.edges.len()
        );
        for (class, count) in self.counts() {
            if count > 0 {
                let _ = writeln!(out, "  {count:5} {class}");
            }
        }

        if detail == Detail::EveryRow {
            let _ = writeln!(out, "{} prose links", self.links.len());
            for (class, count) in self.link_counts() {
                if count > 0 {
                    let _ = writeln!(out, "  {count:5} {class}");
                }
            }
            if self.skipped.quoted > 0 {
                let _ = writeln!(
                    out,
                    "  {:5} skipped, quoted from another author",
                    self.skipped.quoted
                );
            }
            if self.skipped.images > 0 {
                let _ = writeln!(out, "  {:5} skipped, an image", self.skipped.images);
            }
            // The population `link.fragment.unresolved` reads, printed rather
            // than inferred. That rule passes silently over a corpus whose
            // fragments all resolve, so a reader who wants to know how much of
            // this corpus it examined would otherwise have to break one.
            for (class, count) in self.fragment_counts() {
                if count > 0 {
                    let _ = writeln!(out, "  {count:5} {class}");
                }
            }
            // The population `link.identifier.mismatch` reads, for the same
            // reason: it passes silently over a corpus whose identifier links
            // all agree, and this is the denominator of that silence.
            let named = self.identifier_link_count();
            if named > 0 {
                let _ = writeln!(
                    out,
                    "  {named:5} whose text is the identifier of a document, on a path that reaches a document with an identifier, its own included"
                );
            }
        } else {
            let broken = self
                .links
                .iter()
                .filter(|link| link.binding.is_broken())
                .count();
            let _ = writeln!(out, "{broken} prose links that did not resolve");
        }

        // Every value this section and `exceptions` print came from a document
        // or the taxonomy, so each goes through `visible` here and never in the
        // fact itself: a finding made from the same fact keeps the exact value
        // (#1970).
        let anchors = self.anchor_nodes();
        if !anchors.is_empty() {
            out.push_str("\nanchors\n");
            for node in anchors {
                let _ = writeln!(
                    out,
                    "  {:5} {} `{}` via {}",
                    node.edges,
                    visible(&node.anchor_kind),
                    visible(&node.display),
                    visible(&node.resolver)
                );
                if let Some(pattern) = node.excluded_by {
                    let _ = writeln!(
                        out,
                        "        inside `{}`, which this corpus declares is not corpus content",
                        visible(&pattern)
                    );
                }
                for pattern in node.unmatched {
                    let _ = writeln!(
                        out,
                        "        `{}` is for the consumers of this corpus, and it matches nothing \
                         here",
                        visible(&pattern)
                    );
                }
            }
        }

        if detail == Detail::EveryRow {
            out.push_str("\nnodes\n");
            for node in &self.index.typed {
                let _ = writeln!(
                    out,
                    "  {} {}\n    {}",
                    node.kind.clone().unwrap_or_default(),
                    node.id,
                    node.path
                );
            }
            out.push_str("\nedges\n");
            for edge in &self.edges {
                let _ = writeln!(
                    out,
                    "  {} --{}--> {}\n    {}",
                    edge.source.name(),
                    edge.name,
                    edge.normalized_target(),
                    describe(&edge.target)
                );
            }
            out.push_str("\nlinks\n");
            for link in &self.links {
                let _ = writeln!(
                    out,
                    "  {} -> {}\n    {}",
                    link.source_path, link.destination, link.binding
                );
            }
        }

        let report = self.exceptions();
        if !report.is_empty() {
            out.push('\n');
            for line in report {
                out.push_str(&line);
            }
        }
        out
    }

    /// The graph as records that survive a merge, with no count anywhere.
    ///
    /// # What this rendering drops, and why every one of them is a fold
    ///
    /// [`Graph::render`] opens with `N nodes, M declared edge halves` and gives
    /// each anchor the number of edges that reach it. Every one of those is a
    /// fold over the edges, and a fold does not survive a merge. Two branches
    /// that each cite one more code path both rewrite one anchor's count from
    /// `2` to `3`, the merge reads one change written twice, and the record
    /// then says 3 for a tree that holds 4. The same arithmetic applies to
    /// `0 prose links that did not resolve`, and that one is worse: it is the
    /// number a regression moves, so two branches that each
    /// break one link merge to a record claiming one break rather than two.
    ///
    /// So the anchors are written one line per edge rather than one line per
    /// anchor with a count. An edge depends on no other edge, two branches
    /// insert two lines, and the merge of them is the correct graph of the
    /// merged tree. Nothing is asserted less, because a count is a function of
    /// the lines it counts.
    ///
    /// `0 prose links that did not resolve` is dropped outright rather than
    /// decomposed, because [`Graph::exceptions`] already writes one line per
    /// broken link. The header restated as a number what the section below it
    /// states by name.
    ///
    /// The argument in full is under *The shapes a record takes* in
    /// [what a check can know](../../../../docs/evaluations/what-a-check-can-know.md).
    pub fn render_rows(&self) -> String {
        use std::fmt::Write;
        let mut out = String::new();

        // One line per edge that reaches an anchor, in the order of the anchor
        // and then of the document that cites it. Both keys are needed: the
        // anchor alone leaves the lines of one anchor in edge-discovery order,
        // which is not stable under an edit elsewhere in the corpus.
        // The rows sort on the line a reader sees, so the recorded file reads
        // in order. A list anchor's identity is length-prefixed and sorts
        // apart from its display (`Target::anchor_display`'s doc comment says
        // why the two differ), so the identity only breaks a tie between two
        // lists whose displays are equal.
        let mut citations: Vec<(String, String, String, Option<String>)> = Vec::new();
        for edge in &self.edges {
            let Target::Anchor {
                anchor_kind,
                resolver,
                normalized,
                excluded_by,
                revision: _,
                patterns: _,
            } = &edge.target
            else {
                continue;
            };
            let display = edge
                .target
                .anchor_display()
                .unwrap_or_else(|| normalized.clone());
            citations.push((
                format!("  {anchor_kind} `{display}` via {resolver}"),
                normalized.clone(),
                edge.source.name().to_string(),
                excluded_by.clone(),
            ));
        }
        citations.sort();
        if !citations.is_empty() {
            out.push_str("anchors\n");
            for (line, _, source, excluded_by) in citations {
                let _ = writeln!(out, "{line}\n    cited by {source}");
                if let Some(pattern) = excluded_by {
                    let _ = writeln!(
                        out,
                        "    inside `{pattern}`, which this corpus declares is not corpus content"
                    );
                }
            }
        }

        let report = self.exceptions();
        if !report.is_empty() {
            out.push('\n');
            for line in report {
                out.push_str(&line);
            }
        }
        out
    }

    /// Every fact that says something did not resolve, in path order.
    fn exceptions(&self) -> Vec<String> {
        let mut lines: Vec<(String, usize, String)> = Vec::new();

        for defect in &self.index.defects {
            lines.push((
                defect.path.clone(),
                defect.span.map(|span| span.start.line).unwrap_or(0),
                format!(
                    "{}\n  identifier: {}\n",
                    location(&defect.path, defect.span),
                    visible(&defect.defect.to_string())
                ),
            ));
        }
        for problem in &self.problems {
            lines.push((
                problem.path.clone(),
                problem.span.map(|span| span.start.line).unwrap_or(0),
                format!(
                    "{}\n  relations: {}\n",
                    location(&problem.path, problem.span),
                    visible(&problem.problem.to_string())
                ),
            ));
        }
        for edge in &self.edges {
            let Target::Unbound(unbound) = &edge.target else {
                continue;
            };
            lines.push((
                edge.source.path.clone(),
                edge.span.start.line,
                format!(
                    "{}\n  edge: `{}` -> {} {}\n",
                    location(&edge.source.path, Some(edge.span)),
                    visible(&edge.name),
                    visible(&edge.raw_target),
                    visible(&unbound.to_string())
                ),
            ));
        }
        for link in &self.links {
            if !link.binding.is_broken() {
                continue;
            }
            lines.push((
                link.source_path.clone(),
                link.span.start.line,
                format!(
                    "{}\n  link: `{}` {}\n",
                    location(&link.source_path, Some(link.span)),
                    visible(&link.destination),
                    visible(&link.binding.to_string())
                ),
            ));
        }

        lines.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.cmp(&b.1)));
        lines.into_iter().map(|(_, _, line)| line).collect()
    }
}

/// Where a fact is, as `path:line:col`, with the path written by `visible`,
/// because a document's file name can hold a control character (#1970). The
/// sort key of `exceptions` stays the raw path.
fn location(path: &str, span: Option<headwater_yaml::Span>) -> String {
    let path = visible(path);
    match span {
        Some(span) => format!("{path}:{}:{}", span.start.line, span.start.col),
        None => path.to_string(),
    }
}

fn describe(target: &Target) -> String {
    match target {
        Target::Document { path, kind, .. } => format!("{kind} at {path}"),
        Target::Anchor {
            anchor_kind,
            resolver,
            ..
        } => format!("{anchor_kind} via {resolver}"),
        Target::Withheld {
            anchor_kind,
            profile,
        } => {
            format!("{anchor_kind} withheld by the profile `{profile}`")
        }
        Target::Unbound(unbound) => format!("unbound: {unbound}"),
    }
}
