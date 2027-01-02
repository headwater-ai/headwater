// SPDX-License-Identifier: Apache-2.0
//! The scaffolder: what `headwater new <kind>` proposes, and what it refuses.
//!
//! [The check layer](../../../../docs/spec/check-layer.md#the-correctness-roots)
//! names this a correctness root: "Edges marked `created_by: scaffold` are
//! corpus facts that nobody reviews individually. A scaffolder bug manufactures
//! wrong edges at exactly the scale that the assisted-fraction metric
//! celebrates." Three properties follow, and this crate is arranged around
//! them.
//!
//! # 1. The template comes from the taxonomy, and it is not a file
//!
//! [Authoring and lifecycle](../../../../docs/spec/authoring-and-lifecycle.md#templates-and-scaffolding):
//! "Each kind declares a template. The template is not a suggestion file for
//! humans to copy. It is generated from the kind declaration." So nothing here
//! reads a template file, and nothing here carries prose of its own beyond a
//! prompt for a value a human owes.
//!
//! A file would be the second authoring surface that
//! [#130](https://github.com/headwater-ai/headwater/issues/130) refused for a
//! projection, for a reason that reaches a scaffolder unchanged: a taxonomy
//! source sits outside the corpus root, so no census row covers it, no language
//! regime binds it, and no rule reads its links. A template file under a
//! package is prose that the corpus governs, in the one place the corpus cannot
//! see. Every field this crate writes therefore names the declaration it came
//! from, and [`Origin`] is that name.
//!
//! # 2. What it writes is authored, and it is checked
//!
//! A projection's output carries the generated-file marker and no check reads
//! it, because "Its content is a function of the emitter, and an author cannot
//! repair it in the file"
//! ([the `headwater generate` contract](../../../../docs/interfaces/headwater-generate.md#the-generated-file-marker)).
//! Neither clause holds here. A scaffolded document is written once and never
//! written again, so an author repairs it in the file and nothing overwrites
//! the repair. The test between the two is **regeneration**, and it is the
//! whole of the difference. So this crate writes no marker, and the next
//! `headwater check` reads the document as the authored document it is.
//!
//! # 3. Its output goes through the pipeline that already exists
//!
//! Four rules that ship already read what a scaffolder can get wrong, and this
//! crate refuses in front of each rather than writing a document that fails it.
//!
//! | what could go wrong | the rule that would report it | the refusal here |
//! |---|---|---|
//! | an identifier the scheme does not admit | `identifier.pattern.not_met` | [`Refusal::MintRefused`] |
//! | a document a relation may name and that carries no identifier | `identifier.unusable` | [`Refusal::Unnameable`] |
//! | two documents claiming one identifier | `identifier.claimed_twice` | [`Refusal::IdentifierTaken`] |
//! | an edge between kinds the relation forbids | `relation.endpoint.not_permitted` | [`Refusal::EndpointNotPermitted`] |
//! | a target that resolves to nothing | `relation.target.unresolved` | [`Refusal::TargetUnresolved`] |
//! | a facet value outside its set | `facet.value.not_permitted` | [`Refusal::FacetUndeterminable`] |
//! | a document under no corpus root | none: the census never reads it, so no rule can (#2253) | [`Refusal::ShelfOutsideRoots`] |
//! | a bound facet restated, or a prompt where the folder supplies its value | `shelf.placement_is_primary`, `shelf.bound_facet.disagrees` | none needed: the facet is not written (#2358) |
//! | a document in a folder named for no value, or for a pattern | none: no shelf reads a placeholder folder as a value | [`Refusal::FolderFacetNeeded`], [`Refusal::FolderValueNotASegment`] |
//! | a facet given twice, with one value dropped | none: the document holds the one that won (#2385) | [`Refusal::FacetRepeated`] |
//! | a document under a folder that is not its title | none: the folder supplies the name, and no rule reads the heading against it (#2385) | [`Refusal::TitleDisagreesWithFolder`] |
//! | a missing required section | `section.required.missing` | none needed: the headings are written |
//! | a section or a facet still holding the prompt | `scaffold.placeholder.unwritten` | none: the prompt is for a person, and the finding is a warning |
//!
//! The refusals are a closed set for the reason [the check layer](../../../../docs/spec/check-layer.md) gives every closed set
//! in this engine. A test is written against a name, so an invariant that lived
//! in an anonymous arm would be invisible to the suite.
//!
//! # What this crate does not do, and what nothing measures
//!
//! **It writes no facet of another document.** `supersedes` declares
//! `on_target: {set_state: superseded}`, and this crate writes no state onto
//! the target at any opening state
//! ([HW-DR-0101](../../../../docs/decisions/0101-new-writes-no-far-half-of-a-symmetric-relation-and-no-state-on-a-supersedes-target.md)).
//! `lifecycle.state.not_set_by_edge` reads that transition, and its patch,
//! which `headwater check --fix` writes, carries the state and its stamp. So
//! the rule stays the one writer of the state, and this crate does not
//! duplicate it.
//!
//! **It writes no required far half while the new document is a draft.** A
//! document opens at the initial state of its regime, and a reciprocal half is
//! owed by the far document only once its writer has left that state
//! ([HW-DR-0086](../../../../docs/decisions/0086-a-reciprocal-half-is-owed-once-its-writer-leaves-its-initial-state.md)).
//! So for a `reciprocal: required` relation this crate leaves the target's
//! bytes alone and records the half as [`Owed`], which the report names.
//! `relation.reciprocity.missing` reports the half once the new document is
//! promoted, and `headwater check --fix` writes it through the same splice.
//! Whether the opening state is initial is read through
//! [`headwater_check::lifecycle_state::StateFacet::standing`], the predicate the
//! check reads, so the two never disagree.
//!
//! **It writes no far half of a symmetric relation, at any opening state.** A
//! symmetric relation is its own inverse, so the half in the new document
//! states the edge, and the graph shows it from both ends. A far half written
//! into a live target is not free: `lifecycle.dependency.on_initial` reads it
//! as a live document that depends on a draft
//! ([HW-DR-0101](../../../../docs/decisions/0101-new-writes-no-far-half-of-a-symmetric-relation-and-no-state-on-a-supersedes-target.md)).
//!
//! **Allocation sees the corpus and never the history.** [Authoring and lifecycle](../../../../docs/spec/authoring-and-lifecycle.md) says a deleted
//! document does not free its number. This engine reads a tree, so the highest
//! spent value it can find is the highest one still on disk. [`Minting`]
//! carries that limit beside every identifier it issues.
//!
//! **The assisted fraction is a fact about this run.** [`Assisted`] counts what
//! this invocation supplied against what [authoring and lifecycle](../../../../docs/spec/authoring-and-lifecycle.md) names as the denominator. It is
//! not a property of the corpus, and it cannot become one:
//! [Q4](../../../../docs/decisions/0004-relation-storage.md) keeps `created_by`
//! on the relation type rather than on the edge, so no reader of a committed
//! corpus can tell a scaffolded edge from a hand-typed one. So the run writes
//! the reading down, and [`reading`] is where it lands and what it holds.

pub mod claim;
pub mod declared;
pub mod fix;
pub mod headers;
pub mod json;
pub mod migrate;
pub mod overlay;
pub mod reading;
pub mod split;
pub mod tree;
pub mod write;

use headwater_census::census::Census;
use headwater_census::resolve::{shelf_for, ShelfMatch};
use headwater_census::shelves::{Shelf, ShelfBody, Taxonomy};
use headwater_check::lifecycle_state::{Standing, StateFacet};
use headwater_check::shape::Shape;
use headwater_check::Date;
use headwater_graph::comments::Syntax;
use headwater_graph::declarations::{Declarations, Direction, Reciprocal};
use headwater_graph::index::Index;
use headwater_graph::Config;
use headwater_meta::identifier::{Needs, Template};
/// The layout reader moved to [`headwater_meta::layout`], so that the check
/// that holds a name to its layout reads the scanner this crate writes with.
/// The names stay here for the crates that read them through this one.
pub use headwater_meta::layout::{render_layout, segments, slugify, Segment};
use headwater_meta::pattern::{bound_name, Pattern};
use headwater_yaml::Mapping;

/// The shelf, the directory and the file name a caller names: `--shelf`,
/// `--directory` and `--file-name` on the command line (#2457, #2349).
///
/// The taxonomy decides each of them where it can, and the scaffolder asks
/// where it cannot. The shelf is chosen first, among the shelves the kind sits
/// on, and the other two are read against it. Each of those is accepted only where the shelf leaves it
/// open, and refused rather than dropped elsewhere, for the reason
/// [`Refusal::FacetNotAsked`] gives:
///
/// | shelf pattern | `directory` | `file_name` |
/// |---|---|---|
/// | `docs/standards/**`, a glob last and literals before it | optional, the folder or one under it | optional, with no `layout` |
/// | `docs/specifications/*/*.md`, a glob before a glob | required | optional, with no `layout` |
/// | `docs/modules/*/README.md`, a glob before a literal name | required | refused |
/// | `docs/INDEX.md`, every segment literal | refused | refused |
///
/// Every path the two make must match the shelf's pattern and classify back
/// to the shelf, and the put never writes over a file, so a caller can name
/// where a document goes and not what it replaces.
#[derive(Debug, Default, Clone, Copy)]
pub struct Place<'a> {
    /// The shelf the document joins, by name. A kind on several shelves needs
    /// it, and it must name a shelf the kind sits on.
    pub shelf: Option<&'a str>,
    /// A directory relative to the corpus root.
    pub directory: Option<&'a str>,
    /// One path segment that ends in `.md`, in place of the slug of the title.
    pub file_name: Option<&'a str>,
}

impl Place<'_> {
    /// The flags that make the path, as the caller typed them, for a refusal of
    /// that path to quote. The shelf is not one of them.
    fn flags(&self) -> String {
        let mut flags = Vec::new();
        if let Some(directory) = self.directory {
            flags.push(format!("--directory {directory}"));
        }
        if let Some(name) = self.file_name {
            flags.push(format!("--file-name {name}"));
        }
        flags.join(" ")
    }
}

/// What a caller asks for.
pub struct Request<'a> {
    pub kind: &'a str,
    pub title: &'a str,
    /// A caller-stated value for the facet in the `scent` role, exactly as
    /// `title` is a caller-stated value for the facet in the `name` role.
    /// `None` leaves the field carrying a prompt, for a person to answer by
    /// hand before the document is current.
    pub summary: Option<&'a str>,
    /// The injected clock. Every date this run writes is this value, so the
    /// same request over the same corpus writes the same bytes.
    pub now: Date,
    /// `(relation as written, target identifier)`, in the order the caller
    /// named them.
    pub relates: &'a [(String, String)],
    /// `(facet, value)` that the caller stated, in the order they named them.
    ///
    /// # Why a caller may state a value at all
    ///
    /// A required facet that declares a closed value set and carries no engine
    /// role refuses this verb, because a prompt is not a member of a set. Two
    /// declarations then meet and neither yields: the facet canons refuse a
    /// facet that no kind requires as unread, and the scaffolder refuses a kind
    /// that requires one. A kind whose category is the author's judgment — the
    /// `probe` kind of the measurement layer is the first — falls between them
    /// and could be written by no route this engine offers.
    ///
    /// So the caller supplies it. The value is validated against the set before
    /// anything is written, and it is recorded as
    /// [`Origin::HandEntry`]: a person typed it, the engine determined nothing,
    /// and the assisted fraction says so. A value here that names a facet the
    /// kind does not require, or one that a declaration already determines, is
    /// refused rather than dropped. The discriminator of a heterogeneous shelf
    /// is one a declaration determines: the kind argument states it, and this
    /// flag is not a second route to it.
    ///
    /// A facet the shelf path binds to a folder is the one other facet a value
    /// here may name, whether or not the kind requires it. Its value names the
    /// folder the document joins, and the document does not state it, because
    /// the folder supplies it (HW-DR-0139, #2358). Where that facet is the one
    /// in the `name` role, the value must agree with [`Request::title`], on the
    /// terms [`names_agree`] states (#2385).
    ///
    /// No facet takes two values, so a facet named twice here is refused,
    /// whether or not the two values are equal (#2385).
    pub given: &'a [(String, String)],
    /// The directory and the file name a caller names where the shelf leaves
    /// them open. [`Place`] says which shelves those are.
    pub place: Place<'a>,
    /// Who drafted the document, written as `drafted_by` under `provenance`.
    ///
    /// The caller resolves it: the CLI reads `--drafted-by` or the git
    /// identity of the root, and the protocol surface passes `None`. The
    /// library runs no process for it, so the same request still writes the
    /// same bytes. `None` writes no member.
    pub drafted_by: Option<&'a str>,
}

/// Everything the resolved taxonomy and the corpus hand a scaffolder.
pub struct Sources<'a> {
    /// The root of the resolved taxonomy, for the members of [`declared`].
    pub resolved: &'a Mapping,
    pub shape: &'a Shape,
    pub shelves: &'a Taxonomy,
    pub relations: &'a Declarations,
    pub census: &'a Census,
    pub index: &'a Index,
    pub config: &'a Config,
    /// The identifier claim store, read off the tree beside the corpus.
    ///
    /// A tree holds no history and no concurrency, so the highest value the
    /// corpus carries is a lower bound twice over: on every value ever
    /// allocated, and on every value another branch has already taken. The
    /// store is the second half of the bound, and [`crate::claim`] is what
    /// writes into it. See [`headwater_check::claim`].
    pub claims: &'a headwater_check::claim::Claims,
    /// The claim stores of the refs the local repository holds, which the
    /// caller read, or `None` where the caller read none.
    ///
    /// It is apart from [`Sources::claims`] because it is not this tree's
    /// store. It raises the allocator's bound and does nothing else: a value
    /// that only a ref claims is skipped by the maximum and is never taken on
    /// this tree, and the check layer, whose digest keys its cache on the
    /// tree's store, never reads it (#2433).
    pub refs: Option<&'a OnRefs>,
    /// The resolver set `headwater check` binds an anchor with. A relation
    /// whose far end admits an anchor kind binds its target here, through
    /// [`headwater_graph::edges::bind`], so the verb and the check agree on
    /// what a pattern reaches
    /// ([HW-DR-0074](../../../../docs/decisions/0074-a-code-path-anchor-is-a-pattern-over-the-tree-and-it-binds-when-the-pattern-matches-at-least-one-entry.md)).
    pub resolvers: &'a headwater_graph::anchors::Resolvers,
    /// The root of the tree the resolvers read, which is the repository root.
    /// The verb opens a `comment-scan` target under it to read its first
    /// line, because a file whose first line names an interpreter comments
    /// with `#` (#1629).
    pub root: &'a std::path::Path,
    /// The corpus roots the consumer declares, under `corpus.root` or
    /// `corpus.roots`, each relative to [`Sources::root`]. A document the verb
    /// placed under none of them is one the census never reads, so the verb
    /// refuses it with [`Refusal::ShelfOutsideRoots`] (#2253). An empty list
    /// declares no corpus, and refuses nothing.
    pub roots: &'a [String],
    /// The overlay the consumer declares, which a refusal names as the place
    /// to edit (#2759).
    pub overlay: Option<&'a headwater_resolve::declared_overlay::Overlay>,
}

/// The claim stores of the local branches and the remote-tracking refs of the
/// repository a corpus sits in, as the caller read them with no network (#2433).
///
/// `read` is the count of refs whose stores were read, or the reason none
/// were: no git work tree, or refs git could not read. Each claim names the
/// first ref, in ref-name order, that carries it.
#[derive(Clone, Debug)]
pub struct OnRefs {
    pub read: Result<usize, String>,
    pub claims: Vec<RefClaim>,
}

/// One claim file on a ref: the scheme, the whole identifier, and the ref.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RefClaim {
    pub scheme: String,
    pub id: String,
    pub reference: String,
}

/// What the bound of a mint covered past the tree and its own claim store.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Coverage {
    /// The claim stores of `refs` refs were read too. `raised_by` names the
    /// ref whose claim carried a value above every value of the tree, which
    /// is the one case where the number skips.
    Refs {
        refs: usize,
        raised_by: Option<String>,
    },
    /// The tree alone, and why no ref was read.
    TreeOnly { why: String },
}

/// Where a value came from, which is the whole of the assisted fraction.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Origin {
    /// The taxonomy determines it, and this run wrote it. The string names the
    /// declaration, in the words a person reads in a report.
    Scaffolded(String),
    /// Nothing determines it. The field carries a prompt, and a human owes the
    /// value.
    HandEntry(String),
}

impl Origin {
    pub fn is_scaffolded(&self) -> bool {
        matches!(self, Origin::Scaffolded(_))
    }

    pub fn reason(&self) -> &str {
        match self {
            Origin::Scaffolded(why) | Origin::HandEntry(why) => why,
        }
    }
}

/// One front-matter field of the proposed document.
#[derive(Clone, Debug)]
pub struct Field {
    pub key: String,
    pub value: String,
    /// Whether the value is written as a double-quoted scalar. A prompt and a
    /// free string are; a date, an integer and a value from a closed set are
    /// not.
    pub quoted: bool,
    pub origin: Origin,
}

/// One required section, as a heading and a prompt under it.
#[derive(Clone, Debug)]
pub struct Section {
    pub heading: String,
}

/// One section the kind owes only while a condition holds, which this run did
/// not write because the values it writes do not meet the condition
/// (HW-DR-0182). The report names it, so the author knows the heading is owed
/// later and why it is not there now.
#[derive(Clone, Debug)]
pub struct Deferred {
    pub heading: String,
    /// The condition, as facet and value pairs, in declaration order.
    pub condition: Vec<(String, String)>,
}

/// One edge this run proposes, with the half at each end.
#[derive(Clone, Debug)]
pub struct Proposed {
    /// The relation name as it is written in the new document's block.
    pub relation: String,
    pub target: String,
    pub target_path: String,
    /// The half written into the target document by this run. `None` where the
    /// relation asks for none, where the relation is symmetric, and where the
    /// half is [`Proposed::owed`].
    pub reciprocal: Option<Half>,
    /// The required half this run does not write, because the new document
    /// opens at an initial state. The far document owes it once the new one is
    /// promoted.
    pub owed: Option<Owed>,
    /// Whether the relation is symmetric. This run writes no far half of one
    /// (HW-DR-0101), and the report says why.
    pub symmetric: bool,
    /// The state the relation's `on_target` declares for the target, where the
    /// edge is written as declared. This run does not write it (HW-DR-0101).
    /// `lifecycle.state.not_set_by_edge` reports it once this document leaves
    /// its initial state, and `headwater check --fix` writes it.
    pub sets_target_state: Option<String>,
    /// The creator the taxonomy assigns, which is `scaffold` or `agent` on
    /// every edge that reaches this far. An `agent` edge is accepted by the
    /// review of the pull request that carries it, and not by this run.
    pub created_by: String,
    /// The anchor the target bound to, where it is not a document. `None` for
    /// an edge onto a document.
    pub anchor: Option<Anchored>,
}

/// What an anchor target bound to, as `headwater check` binds it.
#[derive(Clone, Debug)]
pub struct Anchored {
    /// The anchor kind that claimed the target.
    pub anchor_kind: String,
    /// How many tree entries the target matched, where the resolver states a
    /// count.
    pub matched: Option<usize>,
    /// The comment the target still owes before the check binds the edge.
    /// Set for an anchor kind whose resolver is `comment-scan`: that resolver
    /// binds a file only where a comment in it cites the identifier of the
    /// document that asserts the edge, and this run minted that identifier a
    /// moment ago, so no file can cite it yet. The words name the comment in
    /// the syntax [`headwater_graph::comments::Syntax::of`] gives the file: a
    /// `#` comment for a file that comments with `#`, a Rust comment for a
    /// `.rs` file, and a `//` or `/* */` comment for any other (#2023).
    pub owes: Option<String>,
}

/// A far half that is owed at promotion and not written now.
#[derive(Clone, Debug)]
pub struct Owed {
    /// The half as `headwater check --fix` writes it once it is owed.
    pub half: Half,
    /// The initial state the new document opens at, which it must leave
    /// before the far document owes the half.
    pub until: String,
}

/// The half of an edge that goes into a document somebody else wrote.
#[derive(Clone, Debug)]
pub struct Half {
    pub relation: String,
    pub path: String,
    pub id: String,
    /// The members of a list target, as the author wrote them and in the
    /// author's order, and `None` for a scalar target.
    ///
    /// Where it is `Some`, `id` is only the members joined by `, ` for a
    /// reader. [`crate::write::splice`] matches the entry by this sequence and
    /// writes it as a flow list, because the joined text cannot be split again
    /// when a member holds a comma (#2016).
    pub members: Option<Vec<String>>,
    /// Instance attributes the half carries, in the order they are written.
    ///
    /// [The taxonomy model](../../../../docs/spec/taxonomy-model.md#instance-attributes-and-which-end-owns-each-one)
    /// lets a relation type declare attributes its instances may take, and an
    /// entry that carries one is a mapping with `to` rather than a bare
    /// identifier. An empty list writes the bare form, which is what every half
    /// this crate proposes for itself takes. `headwater_import` is the caller
    /// that fills it, with the upstream revision an edge was checked against.
    pub attributes: Vec<(String, String)>,
}

impl Half {
    /// The target this half names, member for member: the list's members, or
    /// the one scalar `id`. A list of one member and the scalar it holds are
    /// one target, as the graph reads them.
    pub fn identity(&self) -> Vec<&str> {
        match &self.members {
            Some(members) => members.iter().map(String::as_str).collect(),
            None => vec![self.id.as_str()],
        }
    }
}

/// An identifier, and what its scheme said about issuing one.
#[derive(Clone, Debug)]
pub struct Minting {
    pub id: String,
    pub scheme: String,
    /// `minted-once` or `reconcile-first`, as the scheme declares it, and
    /// nothing where it declares none.
    pub allocation: Option<String>,
    /// The highest value this run found already spent, for a scheme whose
    /// pattern carries a sequence, over the tree, its claim store and the
    /// claim stores of the refs that [`Minting::coverage`] names. It is a
    /// reading of what the local repository holds, and [authoring and lifecycle](../../../../docs/spec/authoring-and-lifecycle.md) asks
    /// for a reading of every value ever allocated. A document that was deleted
    /// is not on the tree, so this number can only be a lower bound and the
    /// report says so.
    pub reconciled_from: Option<u64>,
    /// What the bound covered past the tree and its store, for a scheme whose
    /// pattern carries a sequence, and nothing for one whose pattern carries
    /// none (#2433).
    pub coverage: Option<Coverage>,
    /// The value the identifier writes at its `{seq}` segment, and nothing for
    /// a scheme whose pattern carries none. A shelf layout may name it, which
    /// is how a file name carries the number its identifier already holds.
    pub sequence: Option<u64>,
    /// The claim file this mint owes, and nothing where it owes none.
    ///
    /// The predicate that decides it is
    /// [`headwater_check::claim::kind_takes_a_claim`], asked here at plan time and
    /// nowhere else in this crate. The answer rides on the plan so that
    /// [`crate::claim::write`] carries no copy of it: a writer and a rule with
    /// two readings of one declaration would cover two different sets of
    /// shelves and nothing would report the difference.
    pub claim: Option<String>,
}

/// A relation the new document may declare and this run did not write.
#[derive(Clone, Debug)]
pub struct Expected {
    pub relation: String,
    pub to: Vec<String>,
    pub created_by: String,
}

/// What this run supplied, against what [authoring and lifecycle](../../../../docs/spec/authoring-and-lifecycle.md) names as the denominator.
///
/// "Of the required front matter, sections, identifiers, and relations, how
/// much was scaffolded, derived, or agent-drafted, and how much was
/// hand-entered?" The four terms below are those four, and nothing else is
/// counted. Each unit is one field, one required section heading, the
/// identifier, or one half of one edge.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Assisted {
    pub fields: (usize, usize),
    pub sections: (usize, usize),
    pub identifier: (usize, usize),
    pub edge_halves: (usize, usize),
}

impl Assisted {
    pub fn supplied(&self) -> usize {
        self.fields.0 + self.sections.0 + self.identifier.0 + self.edge_halves.0
    }

    pub fn total(&self) -> usize {
        self.fields.1 + self.sections.1 + self.identifier.1 + self.edge_halves.1
    }
}

/// What `headwater new` will write, decided before anything is written.
#[derive(Clone, Debug)]
pub struct Plan {
    pub kind: String,
    pub shelf: String,
    /// Relative to the repository root, with `/` separators.
    pub path: String,
    pub minting: Option<Minting>,
    pub fields: Vec<Field>,
    /// The sections the document owes at the values this run writes, each
    /// written as a heading with a prompt under it.
    pub sections: Vec<Section>,
    /// The sections the kind owes only in another state, which this run left
    /// out ([`Shape::sections_owed_by`](headwater_check::Shape::sections_owed_by)).
    pub deferred: Vec<Deferred>,
    /// The value of each facet that the place of this document gives and the
    /// document does not state: from a folder the shelf path binds
    /// (HW-DR-0139), and from the corpus root (HW-DR-0207).
    pub supplied: Vec<(String, String)>,
    pub edges: Vec<Proposed>,
    pub expected: Vec<Expected>,
    pub title: String,
    /// What the kind's language regime holds this document's prose to, and
    /// nothing where the regime declares `none` or a profile this engine has
    /// no mechanical rule for. A session that reaches this verb has already
    /// read [`crate`]'s account of what is hand entry; this is the account of
    /// what happens after the file is written, which the report otherwise
    /// never states.
    pub language: Option<LanguageHint>,
    /// The `drafted_by` member of the provenance block, as
    /// [`Request::drafted_by`] stated it. It is not a [`Field`], so the
    /// assisted fraction does not count it.
    pub drafted_by: Option<String>,
}

/// What a document's prose answers to, read off the language and voice
/// regimes its kind binds, for the scaffold report to state without the
/// engine learning a harness's own layout or naming a skill by path.
#[derive(Clone, Debug)]
pub struct LanguageHint {
    pub regime: String,
    /// As the regime declares it, e.g. `ASD-STE100, profile house`.
    pub declared: String,
    /// Whether [`headwater_check::language::known`] has a mechanical rule for
    /// this pair. `false` means the regime is real and this rule reads none of
    /// it, which is the skip [`headwater_check::language`] itself reports.
    pub mechanically_checked: bool,
    /// The checks of the controlled language that run, in the order a report
    /// names them, as [`headwater_check::language::runs`] decides it (#2794).
    /// Empty where the regime exempts every one, and where
    /// `mechanically_checked` is `false`.
    pub checks: Vec<headwater_check::language::Check>,
    pub retired_terms: usize,
    pub voice_forbids: Vec<String>,
}

impl Plan {
    /// The count [authoring and lifecycle](../../../../docs/spec/authoring-and-lifecycle.md) asks for, derived from the plan rather than tracked
    /// beside it. A field that changed origin changes this number with it.
    pub fn assisted(&self) -> Assisted {
        let scaffolded = self
            .fields
            .iter()
            .filter(|field| field.origin.is_scaffolded())
            .count();
        Assisted {
            fields: (scaffolded, self.fields.len()),
            sections: (self.sections.len(), self.sections.len()),
            identifier: match self.minting.is_some() {
                true => (1, 1),
                false => (0, 0),
            },
            // The halves this run writes. The author named the target, so the
            // near half is hand entry; a far half follows from it, which is the
            // one edge fact a scaffolder derives rather than receives. A half
            // owed at promotion is not a half of this run, so it is counted in
            // neither term.
            edge_halves: {
                let far = self.edges.iter().filter(|e| e.reciprocal.is_some()).count();
                (far, self.edges.len() + far)
            },
        }
    }
}

/// An identifier scheme a kind could mint under, proposed as the two overlay
/// lines that declare it.
///
/// The pattern is `{namespace}-<KIND>-{slug}` with `minted-once` allocation: a
/// kind that nothing names yet has no shelf layout that asks for a `{seq}`, and
/// the slug is what the scaffolder already derives from the title.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SchemeProposal {
    pub kind: String,
    pub scheme: String,
    pub pattern: String,
    pub namespace: String,
    /// Whether `namespace` is a stand-in, because no scheme the lock resolves
    /// carries one this proposal could reuse.
    pub placeholder: bool,
}

impl SchemeProposal {
    /// The namespace printed when no resolved scheme carries one.
    pub const PLACEHOLDER: &'static str = "ACME";

    /// The two lines, each indented to sit under the overlay's `add:`.
    pub fn lines(&self) -> [String; 2] {
        [
            format!(
                "  identifier_schemes.{}: {{pattern: \"{}\", namespace: {}, allocation: minted-once}}",
                self.scheme, self.pattern, self.namespace
            ),
            format!(
                "  kinds.{}.identifier: {{scheme: {}}}",
                self.kind, self.scheme
            ),
        ]
    }
}

/// Every way this crate declines to write, as a closed set.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Refusal {
    KindUnknown {
        kind: String,
        known: Vec<String>,
    },
    KindAbstract {
        kind: String,
    },
    /// No shelf claims the kind, so the document has nowhere to land where the
    /// census would read it back as this kind.
    KindUnshelved {
        kind: String,
    },
    /// Several shelves claim it, and the caller named none of them.
    KindOnManyShelves {
        kind: String,
        shelves: Vec<String>,
    },
    /// The caller named a shelf that does not claim the kind, whether or not
    /// the taxonomy declares it. `shelves` are the ones that do.
    KindNotOnShelf {
        kind: String,
        given: String,
        shelves: Vec<String>,
    },
    /// The shelf's path is a lone glob, or binds a facet the caller gave no
    /// value for, so no directory follows from it.
    ShelfPathNotLiteral {
        shelf: String,
        pattern: String,
    },
    /// The shelf's path binds each of `facets` to a folder, and the caller
    /// named no value for it, so no folder follows from the request.
    FolderFacetNeeded {
        shelf: String,
        pattern: String,
        facets: Vec<String>,
    },
    /// The value the caller named for a facet the shelf path binds is not one
    /// literal folder name, so writing it would leave the shelf's folder or
    /// name a folder for a pattern.
    FolderValueNotASegment {
        shelf: String,
        pattern: String,
        facet: String,
        value: String,
        why: String,
    },
    /// The shelf's path binds the facet in the `name` role to a folder, and the
    /// folder the caller named is not the title the caller named. The folder
    /// supplies that facet (HW-DR-0139), so the generated indexes would call
    /// the document `folder` and its heading would call it `title`.
    TitleDisagreesWithFolder {
        shelf: String,
        pattern: String,
        facet: String,
        title: String,
        folder: String,
    },
    /// The shelf's path leaves the directory open and the caller named none, so
    /// the verb asks rather than inventing one. The path globs a directory
    /// before its last segment, or it stands under each of several corpus
    /// roots. The order of the roots says nothing about where a document
    /// belongs, so the first of them is no default (HW-DR-0207).
    DirectoryNeeded {
        shelf: String,
        pattern: String,
        /// Where the shelf stands under each corpus root: the folder, or the
        /// path where that holds a glob. Empty for a shelf with one path.
        folders: Vec<String>,
    },
    /// The caller named a directory or a file name, and the path it makes is
    /// not a path the shelf claims. This is the caller's input, so it is
    /// reported as that and not as [`Refusal::PlacementDoesNotResolve`], which
    /// blames this crate. `given` is the flags as the caller typed them.
    DirectoryOffShelf {
        shelf: String,
        pattern: String,
        given: String,
        why: String,
    },
    /// The caller named a directory for a shelf whose path already decides
    /// it, so nothing would have read the value and the caller would not have
    /// been told.
    DirectoryNotAsked {
        shelf: String,
        pattern: String,
        directory: String,
    },
    /// The caller named a file name for a shelf whose pattern or layout
    /// already decides it, so nothing would have read the value. `why` names
    /// which of the two decides.
    FileNameNotAsked {
        shelf: String,
        pattern: String,
        file_name: String,
        why: String,
    },
    /// The file name the caller named is not one path segment that ends in
    /// `.md`, so writing it would leave the directory, name a pattern, or
    /// write a file the census does not read as a document.
    FileNameNotASegment {
        file_name: String,
        why: String,
    },
    /// The shelf's layout names a placeholder that this document holds nothing
    /// for, so the rendered file name would carry a hole where a value belongs.
    LayoutUnresolved {
        shelf: String,
        layout: String,
        placeholder: String,
    },
    /// The title is empty, so no slug and no name follow from it.
    TitleEmpty,
    /// A required facet that no declaration determines and no prompt may stand
    /// in: a closed value set, an integer, or a date.
    FacetUndeterminable {
        facet: String,
        kind: String,
        why: String,
        /// Whether `--facet` is a route out of this one.
        ///
        /// It is not for a facet in an engine role. `--facet` refuses one,
        /// because a role is a declaration that decides the value, and a
        /// message that offered the flag there would send a caller at a second
        /// refusal.
        statable: bool,
    },
    /// The caller stated two values for one facet. A facet holds one value, so
    /// one of them would have been dropped and the caller would not have been
    /// told. Two equal values are refused too: the rule is one flag for each
    /// facet, and it does not depend on what the flags say.
    FacetRepeated {
        facet: String,
        first: String,
        second: String,
    },
    /// The caller stated a value for a facet this kind does not require, so
    /// nothing would have written it and the caller would not have been told.
    FacetNotAsked {
        facet: String,
        kind: String,
        required: Vec<String>,
    },
    /// The caller stated a value for a facet that takes the identifier of the
    /// corpus root of the document (HW-DR-0207), so the directory decides it.
    FacetFromRoot {
        facet: String,
        value: String,
    },
    /// The caller stated a value for a facet that a declaration decides.
    FacetDetermined {
        facet: String,
        kind: String,
        why: String,
    },
    /// The caller stated a value for the discriminator of a heterogeneous
    /// shelf, which the kind argument already decides.
    ///
    /// The discriminator's value is the kind name, so a second value is a
    /// second answer to what the document is. It is refused whether it agrees
    /// with the kind or not, for the reason a role's facet is: a declaration
    /// decides it, and a value the engine derived would be recorded as
    /// [`Origin::HandEntry`] because the caller guessed it right.
    ///
    /// No rule downstream reports the alternative. The placement guard checks
    /// the shelf rather than the kind, so a discriminator the shelf does not
    /// admit leaves an untyped row in the census, over which no rule
    /// instantiates at all and a strict run exits 0.
    FacetIsDiscriminator {
        facet: String,
        shelf: String,
        kind: String,
        found: String,
    },
    /// The caller stated a value outside the facet's closed set. The checks
    /// would refuse it, so this run refuses it before it is written.
    FacetNotPermitted {
        facet: String,
        found: String,
        values: Vec<String>,
    },
    /// The kind's scheme declares a pattern this engine cannot read, so it can
    /// check no identifier under it and it issues none.
    SchemeUnreadable {
        scheme: String,
        why: String,
    },
    /// The template refused what this run filled into it. It is a defect in
    /// this crate rather than in a declaration, and it is reported rather than
    /// written.
    MintRefused {
        scheme: String,
        why: String,
    },
    /// A relation may name this kind and no scheme mints for it, so the
    /// document would be neither end of any edge.
    ///
    /// `proposal` is the overlay block that declares one, printed so that an
    /// adopter can paste it rather than work out the key, the file and the
    /// namespace (#1264). It is `None` only when every scheme this crate would
    /// propose overlaps one the lock already resolves, and then the message says
    /// so rather than printing a block that `taxonomy resolve` refuses.
    Unnameable {
        kind: String,
        relations: Vec<String>,
        proposal: Option<Box<SchemeProposal>>,
        /// Where this repository writes its overlay (#2759).
        overlay: headwater_resolve::declared_overlay::Place,
    },
    IdentifierTaken {
        id: String,
        path: String,
    },
    /// The claim this run owes did not land. The create is the test for an
    /// occupied path, so `AlreadyExists` arrives here rather than as an
    /// overwrite. See [`crate::claim`].
    ///
    /// `removed` is what became of a claim file this run created and then
    /// could not write whole: `None` where the create itself failed and no
    /// file of this run is there, and otherwise the outcome of
    /// [`crate::claim::withdraw`], so the message never says that nothing was
    /// written while a claim is on disk (#2041).
    ClaimUnwritable {
        path: String,
        why: String,
        removed: Option<Result<(), String>>,
    },
    /// The shelf placed the document under none of the corpus roots the
    /// consumer declares, so the census would never read it: no check would
    /// govern it and no finding would name it (#2253).
    ShelfOutsideRoots {
        shelf: String,
        pattern: String,
        path: String,
        roots: Vec<String>,
    },
    PathTaken {
        path: String,
    },
    /// The proposed path does not classify back to the kind it was derived
    /// for. The classifier is the authority, and a disagreement is this crate's
    /// defect.
    PlacementDoesNotResolve {
        path: String,
        kind: String,
        found: String,
    },
    RelationUnknown {
        relation: String,
        known: Vec<String>,
    },
    /// The taxonomy assigns this edge to somebody else, and a scaffolder that
    /// wrote it anyway would be the wrong answer to "who pays for this edge".
    RelationNotScaffolded {
        relation: String,
        created_by: String,
    },
    EndpointNotPermitted {
        relation: String,
        end: &'static str,
        kind: String,
        permitted: Vec<String>,
    },
    TargetUnresolved {
        relation: String,
        target: String,
    },
    /// The relation admits an anchor at its far end, and the resolver that
    /// owns it bound nothing to the target: a `code_path` pattern that matches
    /// no entry, or a path that reaches no file. `why` is the resolver's own
    /// reason, in the words `headwater check` reports.
    AnchorUnresolved {
        relation: String,
        target: String,
        why: String,
    },
    /// The reciprocal half would go into a document, and the splice did not
    /// read back. Nothing is written.
    ///
    /// **Raised in the compose phase and nowhere else**, which is what lets its
    /// message end *Nothing was written* and be true. It once carried the write
    /// phase too, and printed that sentence to an author whose tree had just
    /// gained a document — the four variants below are the write phase, and
    /// each one says what the write actually did.
    ReciprocalUnwritable {
        path: String,
        why: String,
    },
    /// A document this run would have edited could not be opened for writing.
    ///
    /// The reservation refuses before a byte moves and before the new document
    /// is created, so this is the one write-phase refusal whose tree is the tree
    /// the run started with. It is also the only write failure anybody has
    /// produced: a reciprocal end that is read-only reaches it.
    TargetUnopened {
        path: String,
        why: String,
    },
    /// The new document could not be created at its path.
    ///
    /// Every file this run will edit is already open and unchanged when this
    /// fires, so nothing else was written.
    DocumentUncreated {
        path: String,
        why: String,
    },
    /// The write started and stopped, and the run put back what it could.
    ///
    /// `report` is [`tree::Halted`]'s own account, which names the file that
    /// stopped it, what that file holds now, which of the others went back, and
    /// what became of the document this run created. Nothing here restates it.
    ///
    /// `left` is [`tree::Halted::left`]: the document this run created that is
    /// still on the tree, which a claim made for it must stand behind (#2041).
    WriteHalted {
        path: String,
        report: String,
        left: Option<String>,
    },
    /// The composition names some number of new documents other than one.
    ///
    /// [`write::compose`] pushes exactly one entry with `created: true` and
    /// every reciprocal it appends is a document it read off the tree. A writer
    /// that met two would have to choose which one an undo may unlink, and this
    /// refuses rather than choosing.
    NotOneDocument {
        created: usize,
    },
}

impl std::fmt::Display for Refusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Refusal::KindUnknown { kind, known } => write!(
                f,
                "no kind is named `{kind}`. This taxonomy declares {}",
                list(known)
            ),
            Refusal::KindAbstract { kind } => write!(
                f,
                "`{kind}` is abstract, and an abstract kind is a kind that no document ever is"
            ),
            Refusal::KindUnshelved { kind } => write!(
                f,
                "no shelf claims `{kind}`, so a document of it would land where the census reads \
                 it back as something else. Declare a shelf for the kind first"
            ),
            Refusal::KindOnManyShelves { kind, shelves } => write!(
                f,
                "`{kind}` sits on {}, and nothing states which one a new document joins. Name one \
                 with `--shelf <name>`",
                list(shelves)
            ),
            Refusal::KindNotOnShelf {
                kind,
                given,
                shelves,
            } => write!(
                f,
                "`--shelf {given}` names no shelf that `{kind}` sits on. It sits on {}",
                list(shelves)
            ),
            Refusal::ShelfPathNotLiteral { shelf, pattern } => write!(
                f,
                "the shelf `{shelf}` declares `{pattern}`, which names no directory to write \
                 into: the path is a lone glob, or a bound facet in it has no value"
            ),
            Refusal::FolderFacetNeeded {
                shelf,
                pattern,
                facets,
            } => {
                let segments: Vec<String> = facets
                    .iter()
                    .map(|facet| format!("`{{{facet}}}`"))
                    .collect();
                let flags: Vec<String> = facets
                    .iter()
                    .map(|facet| format!("--facet {facet}=<value>"))
                    .collect();
                let (names, folder) = match facets.len() {
                    1 => ("names", "the folder"),
                    _ => ("name", "each folder"),
                };
                write!(
                    f,
                    "the shelf `{shelf}` declares `{pattern}`, and {} {names} one folder for \
                     each value. Name {folder} with `{}`",
                    segments.join(" and "),
                    flags.join(" ")
                )
            }
            Refusal::FolderValueNotASegment {
                shelf,
                pattern,
                facet,
                value,
                why,
            } => write!(
                f,
                "`--facet {facet}={value}` names no folder on the shelf `{shelf}`, which declares \
                 `{pattern}`: {why}"
            ),
            Refusal::TitleDisagreesWithFolder {
                shelf,
                pattern,
                facet,
                title,
                folder,
            } => write!(
                f,
                "`--title` is `{title}` and `--facet {facet}={folder}` names another title. The \
                 shelf `{shelf}` declares `{pattern}`, so the folder is the `{facet}` of the \
                 document, and the two must name one thing. `--facet {facet}={}` agrees \
                 with this title",
                // The slug always agrees with its title, and it is always one
                // literal folder name, so there is always a folder to name.
                slugify(title)
            ),
            Refusal::DirectoryNeeded { shelf, folders, .. } if !folders.is_empty() => write!(
                f,
                "the shelf `{shelf}` stands under each corpus root, at {}, and nothing says which \
                 one this document joins. Name its directory with `--directory <path>`",
                list(folders)
            ),
            Refusal::DirectoryNeeded { shelf, pattern, .. } => write!(
                f,
                "the shelf `{shelf}` declares `{pattern}`, which leaves the directory open. Name \
                 the directory the glob stands for with `--directory <path>`"
            ),
            Refusal::DirectoryOffShelf {
                shelf,
                pattern,
                given,
                why,
            } => write!(
                f,
                "`{given}` does not place a document on the shelf `{shelf}`, which declares \
                 `{pattern}`: {why}"
            ),
            Refusal::DirectoryNotAsked {
                shelf,
                pattern,
                directory,
            } => write!(
                f,
                "`--directory {directory}` names a directory, and the shelf `{shelf}` declares \
                 `{pattern}`, which decides the directory itself. Nothing would have read the \
                 value, so leave the flag out"
            ),
            Refusal::FileNameNotAsked {
                shelf,
                pattern,
                file_name,
                why,
            } => write!(
                f,
                "`--file-name {file_name}` names a file, and the shelf `{shelf}` declares \
                 `{pattern}`, where {why}. Nothing would have read the value, so leave the flag \
                 out"
            ),
            Refusal::FileNameNotASegment { file_name, why } => write!(
                f,
                "`--file-name {file_name}` is not a file name the command can write: {why}. Name \
                 one path segment that ends in `.md`, such as `README.md`"
            ),
            Refusal::LayoutUnresolved {
                shelf,
                layout,
                placeholder,
            } => write!(
                f,
                "the shelf `{shelf}` declares `{layout}`, and `{{{placeholder}}}` names neither a \
                 facet this document carries nor the sequence of the identifier it mints. A file \
                 name with a hole in it is not a name this verb writes"
            ),
            Refusal::TitleEmpty => write!(
                f,
                "the title is empty, and the file name and the document's name both come from it"
            ),
            Refusal::FacetUndeterminable {
                facet,
                kind,
                why,
                statable,
            } => match statable {
                true => write!(
                    f,
                    "`{kind}` requires the facet `{facet}`, and {why}. A prompt in that field is \
                     a value the checks refuse, so this run writes nothing. State it yourself \
                     with `--facet {facet}=<value>`"
                ),
                false => write!(
                    f,
                    "`{kind}` requires the facet `{facet}`, and {why}. A prompt in that field is \
                     a value the checks refuse, so this run writes nothing. `--facet` is no route \
                     out: the facet carries a role, and what is missing is the declaration the \
                     role reads"
                ),
            },
            Refusal::FacetRepeated {
                facet,
                first,
                second,
            } => write!(
                f,
                "the facet `{facet}` is given twice: `--facet {facet}={first}`, then `--facet \
                 {facet}={second}`. A facet holds one value, so give `--facet` once for each facet"
            ),
            Refusal::FacetNotAsked {
                facet,
                kind,
                required,
            } => write!(
                f,
                "`--facet {facet}=…` names a facet that `{kind}` does not require, so nothing \
                 would have written it. `{kind}` requires: {}",
                required.join(", ")
            ),
            Refusal::FacetFromRoot { facet, value } => write!(
                f,
                "`--facet {facet}={value}` names a facet that the corpus root of the document \
                 gives: its value is the identifier of that root, and the document does not state \
                 it. Leave the flag out, and pick the root with `--directory`"
            ),
            Refusal::FacetDetermined { facet, kind, why } => write!(
                f,
                "`--facet {facet}=…` names a facet of `{kind}` that a declaration decides, and \
                 {why}. A value stated here would be a state nobody chose, written through the \
                 verb that exists to stop that"
            ),
            Refusal::FacetIsDiscriminator {
                facet,
                shelf,
                kind,
                found,
            } => write!(
                f,
                "`--facet {facet}={found}` names the discriminator of the shelf `{shelf}`, and \
                 the kind argument decides it: a `{kind}` carries `{facet}: {kind}` and nothing \
                 else. A value stated here is a second answer to what this document is, against \
                 the identifier, the layout and the sections this run derived from `{kind}`"
            ),
            Refusal::FacetNotPermitted {
                facet,
                found,
                values,
            } => write!(
                f,
                "`--facet {facet}={found}` is outside the value set the taxonomy declares, which \
                 the checks would refuse. The values are: {}",
                values.join(", ")
            ),
            Refusal::SchemeUnreadable { scheme, why } => {
                write!(f, "the scheme `{scheme}` cannot be read: {why}")
            }
            Refusal::MintRefused { scheme, why } => write!(
                f,
                "the identifier this run built is one the scheme `{scheme}` does not admit: \
                 {why}. That is a defect in the scaffolder rather than in the declaration"
            ),
            Refusal::Unnameable {
                kind,
                relations,
                proposal,
                overlay,
            } => {
                write!(
                    f,
                    "`{kind}` names no identifier scheme, and {} may name a document of it. Such \
                     a document is neither end of any edge, which `identifier.unusable` reports \
                     on every run. Declare `kinds.{kind}.identifier` first",
                    list(relations)
                )?;
                let Some(proposal) = proposal else {
                    return write!(
                        f,
                        ". Every scheme this verb would propose overlaps one the lock already \
                         resolves, so declare one by hand under `add:` in {overlay}"
                    );
                };
                write!(
                    f,
                    ". Add these two lines under `add:` in {overlay}, in place of \
                     `{{}}` if the block is empty, then run `headwater taxonomy resolve` and this \
                     verb again:\n\n"
                )?;
                let [scheme, identifier] = proposal.lines();
                write!(
                    f,
                    "{}\n{}",
                    overlay.pasted(&scheme),
                    overlay.pasted(&identifier)
                )?;
                if proposal.placeholder {
                    write!(
                        f,
                        "\n\nNo scheme the lock resolves carries a namespace, so `{}` stands in \
                         for yours. Replace it before you resolve",
                        SchemeProposal::PLACEHOLDER
                    )?;
                }
                Ok(())
            }
            Refusal::IdentifierTaken { id, path } => write!(
                f,
                "`{id}` is already declared on {path}, and an identifier is never reused"
            ),
            Refusal::ShelfOutsideRoots {
                shelf,
                pattern,
                path,
                roots,
            } => write!(
                f,
                "the shelf `{shelf}` declares `{pattern}`, which places {path} under none of the \
                 corpus roots ({}), so no check would read it. Add the directory to \
                 `corpus.roots` in `.headwater/taxonomy.yml`, or correct the shelf's `path`",
                roots
                    .iter()
                    .map(|root| format!("`{root}`"))
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
            Refusal::PathTaken { path } => write!(
                f,
                "{path} is already there, and this verb never overwrites a document"
            ),
            Refusal::ClaimUnwritable {
                path,
                why,
                removed: None,
            } => write!(
                f,
                "the identifier claim `{path}` was not written: {why}. Nothing else was written \
                 either, because the claim is made before the document"
            ),
            Refusal::ClaimUnwritable {
                path,
                why,
                removed: Some(outcome),
            } => write!(
                f,
                "the identifier claim `{path}` was not written whole: {why}. {} No document was \
                 written, because the claim is made before the document",
                crate::claim::withdrawn(path, outcome)
            ),
            Refusal::PlacementDoesNotResolve { path, kind, found } => write!(
                f,
                "{path} classifies as {found} rather than as `{kind}`, so the placement this run \
                 derived is not the placement the census reads. That is a defect in the \
                 scaffolder"
            ),
            Refusal::RelationUnknown { relation, known } => write!(
                f,
                "no relation is named `{relation}`. This taxonomy declares {}",
                list(known)
            ),
            Refusal::RelationNotScaffolded {
                relation,
                created_by,
            } => write!(
                f,
                "`{relation}` declares `created_by: {created_by}`, and this verb proposes the \
                 edges the taxonomy assigns to a scaffold or an agent. Write it by hand, or \
                 change what the declaration says pays for it"
            ),
            Refusal::AnchorUnresolved {
                relation,
                target,
                why,
            } => write!(
                f,
                "`{relation}` names `{target}`, and it binds to nothing ({why}). `headwater \
                 check` would report this edge as unbound, so nothing was written"
            ),
            Refusal::EndpointNotPermitted {
                relation,
                end,
                kind,
                permitted,
            } => write!(
                f,
                "`{relation}` does not admit `{kind}` at its {end} end, which admits {}",
                list(permitted)
            ),
            Refusal::TargetUnresolved { relation, target } => write!(
                f,
                "`{relation}` names `{target}`, and no document of this corpus carries that \
                 identifier"
            ),
            Refusal::ReciprocalUnwritable { path, why } => write!(
                f,
                "the reciprocal half belongs in {path}, and the result did not read back: {why}. \
                 Nothing was written"
            ),
            Refusal::TargetUnopened { path, why } => write!(
                f,
                "{path} holds the other half of an edge this run would write, and it could not be \
                 opened for writing: {why}. Nothing was written and no document was created"
            ),
            Refusal::DocumentUncreated { path, why } => write!(
                f,
                "the document could not be created at {path}: {why}. No other file was written"
            ),
            Refusal::WriteHalted { report, .. } => write!(f, "the write stopped: {report}"),
            Refusal::NotOneDocument { created } => write!(
                f,
                "this run composed {created} new documents and a scaffold makes exactly one, so \
                 the writer cannot say which one an undo may remove. That is a defect in the \
                 scaffolder"
            ),
        }
    }
}

fn list(items: &[String]) -> String {
    match items.is_empty() {
        true => "none".to_string(),
        false => items
            .iter()
            .map(|item| format!("`{item}`"))
            .collect::<Vec<_>>()
            .join(", "),
    }
}

/// Decide everything, and write nothing.
///
/// Every refusal is raised here, so a caller that reaches [`write::apply`] has
/// a plan whose every part already passed. That ordering is the rule the issue
/// asks for: a malformed document is never written to disk and then reported.
pub fn propose(sources: &Sources<'_>, request: &Request<'_>) -> Result<Plan, Refusal> {
    let kind = request.kind;

    let declared_kind = sources.shelves.kind(kind).ok_or_else(|| {
        let mut known: Vec<String> = sources
            .shelves
            .kinds
            .iter()
            .filter(|k| !k.is_abstract)
            .map(|k| k.name.clone())
            .collect();
        known.sort();
        Refusal::KindUnknown {
            kind: kind.to_string(),
            known,
        }
    })?;
    if declared_kind.is_abstract {
        return Err(Refusal::KindAbstract {
            kind: kind.to_string(),
        });
    }

    let title = request.title.trim();
    if title.is_empty() {
        return Err(Refusal::TitleEmpty);
    }
    let slug = slugify(title);
    if slug.is_empty() {
        return Err(Refusal::TitleEmpty);
    }

    given_once(request.given)?;
    let from_root = |facet: &str| {
        let mut declared = sources.shelves.root_facets.iter();
        declared.any(|root| root.name == facet)
    };
    if let Some((facet, value)) = request.given.iter().find(|(facet, _)| from_root(facet)) {
        return Err(Refusal::FacetFromRoot {
            facet: facet.clone(),
            value: value.clone(),
        });
    }

    let shelf = one_shelf(sources.shelves, kind, request.place.shelf)?;
    let folders = folders(sources, kind, shelf, request.given)?;
    folder_agrees_with_title(sources, shelf, title, &slug, &folders)?;
    let placement = placement(shelf, request.place, &folders, sources.roots)?;

    let fields = front_matter(
        sources,
        kind,
        shelf,
        title,
        request.summary,
        request.now,
        request.given,
    )?;

    // The identifier is minted before the placement, because a shelf layout may
    // name the sequence the identifier carries. Nothing is written either way,
    // so the only thing this ordering decides is which refusal a request that
    // trips two of them reports first.
    let minting = mint(sources, kind, &slug)?;
    let path = place(
        &placement,
        shelf,
        &fields,
        &folders,
        &slug,
        minting.as_ref(),
    )?;
    let chosen = matches!(
        placement,
        Placement::Named { .. } | Placement::Chosen { .. }
    );
    // A path the caller's directory or file name made is the caller's input,
    // and a file name such as `README` or a directory below a `*` makes a
    // path the shelf's own pattern does not match. That is reported as the
    // caller's, before the classifier reads it as this crate's defect.
    if chosen && !shelf.path.matches(&path) {
        return Err(Refusal::DirectoryOffShelf {
            shelf: shelf.name.clone(),
            pattern: shelf.path.to_string(),
            given: request.place.flags(),
            why: format!("{path} is not a path the pattern matches"),
        });
    }

    // The census reads only what lies under a declared root, so a document
    // placed elsewhere is written and then governed by nothing (#2253).
    if !under_a_root(&path, sources.roots) {
        return Err(Refusal::ShelfOutsideRoots {
            shelf: shelf.name.clone(),
            pattern: shelf.path.to_string(),
            path,
            roots: sources.roots.to_vec(),
        });
    }

    if sources.index.by_path(&path).is_some() {
        return Err(Refusal::PathTaken { path });
    }

    // The classifier is the authority on what a path means. A placement this
    // crate derived and the census reads differently is this crate's defect,
    // and it is reported rather than written.
    match shelf_for(&path, sources.shelves) {
        ShelfMatch::Matched { shelf: found, .. } if found.name == shelf.name => {}
        // A path the caller's directory or file name made is the caller's
        // input. The pattern matched it, so what claims it instead is a
        // narrower shelf.
        ShelfMatch::Matched { shelf: found, .. } if chosen => {
            return Err(Refusal::DirectoryOffShelf {
                shelf: shelf.name.clone(),
                pattern: shelf.path.to_string(),
                given: request.place.flags(),
                why: format!("{path} belongs to the shelf `{}`", found.name),
            })
        }
        ShelfMatch::Matched { shelf: found, .. } => {
            return Err(Refusal::PlacementDoesNotResolve {
                path,
                kind: kind.to_string(),
                found: format!("a document of the shelf `{}`", found.name),
            })
        }
        ShelfMatch::Stopped(stop) => {
            return Err(Refusal::PlacementDoesNotResolve {
                path,
                kind: kind.to_string(),
                found: stop.into_resolution().explain(),
            })
        }
    }

    if let Some(minting) = &minting {
        if let Some(node) = sources.index.node(&minting.id) {
            return Err(Refusal::IdentifierTaken {
                id: minting.id.clone(),
                path: node.path.clone(),
            });
        }
        // The same refusal, from the other reader of the same question. In
        // normal operation this is unreachable, because the allocator above
        // takes the maximum of the corpus and the store. It becomes reachable
        // the moment an identifier is written by hand, which is why it is a
        // refusal rather than an assertion.
        if let Some(claimant) = sources.claims.claimant(&minting.scheme, &minting.id) {
            return Err(Refusal::IdentifierTaken {
                id: minting.id.clone(),
                path: claimant.to_string(),
            });
        }
    }

    // A section the kind owes only while a facet holds a value is written
    // only when the values this run writes meet the condition: the fields, and
    // those that the folders and the corpus root of the path give, which the
    // document does not restate. A
    // heading written early would carry the section prompt, and
    // `scaffold.placeholder.unwritten` would warn about a section nothing owes
    // yet (HW-DR-0182).
    let supplied = sources.shelves.supplied_at(shelf, &path);
    let value_of = |facet: &str| {
        fields
            .iter()
            .find(|field| field.key == facet)
            .map(|field| field.value.as_str())
            .or_else(|| {
                supplied
                    .iter()
                    .find(|(given, _)| given == facet)
                    .map(|(_, value)| value.as_str())
            })
    };
    let owed = sources.shape.sections_owed_by(kind, value_of);
    let mut sections = Vec::new();
    let mut deferred = Vec::new();
    for heading in sources.shape.required_sections(kind) {
        match owed.contains(&heading) {
            true => sections.push(Section { heading }),
            false => {
                let condition = sources
                    .shape
                    .section_condition(kind, &heading)
                    .map(<[_]>::to_vec)
                    .unwrap_or_default();
                deferred.push(Deferred { heading, condition });
            }
        }
    }

    // The state the new document opens at, read from the field this run built
    // for the facet in the `state` role. It decides whether a required far half
    // is written now or owed at promotion.
    let opening = sources
        .shape
        .facet_in_role("state")
        .and_then(|facet| fields.iter().find(|field| field.key == facet.name))
        .map(|field| field.value.as_str());
    let edges = propose_edges(sources, request, kind, minting.as_ref(), opening)?;
    let expected = expected_relations(sources, kind, &edges);
    let language = language_hint(sources, kind);

    Ok(Plan {
        kind: kind.to_string(),
        shelf: shelf.name.clone(),
        path,
        minting,
        fields,
        sections,
        deferred,
        supplied,
        edges,
        expected,
        title: title.to_string(),
        language,
        drafted_by: request.drafted_by.map(str::to_string),
    })
}

/// What the kind's language regime holds this document's prose to, for the
/// report. `None` where the regime declares `none`, since a regime that holds
/// prose to nothing gives a session nothing to answer to.
fn language_hint(sources: &Sources<'_>, kind: &str) -> Option<LanguageHint> {
    let regime = sources.shape.language_of(kind)?;
    let controlled = regime.controlled.as_deref().unwrap_or("none");
    if controlled.eq_ignore_ascii_case("none") {
        return None;
    }
    let voice_forbids = sources
        .shape
        .voice_of(kind)
        .map(|voice| voice.forbid.clone())
        .unwrap_or_default();
    Some(LanguageHint {
        regime: regime.name.clone(),
        declared: match &regime.profile {
            Some(profile) => format!("{controlled}, profile {profile}"),
            None => controlled.to_string(),
        },
        mechanically_checked: headwater_check::language::known(
            controlled,
            regime.profile.as_deref(),
        ),
        checks: headwater_check::language::runs(regime),
        retired_terms: regime.retired_terms.len(),
        voice_forbids,
    })
}

/// The one shelf a new document of a kind joins: the shelf the caller names,
/// where it claims the kind, or the only shelf that does.
fn one_shelf<'a>(
    shelves: &'a Taxonomy,
    kind: &str,
    named: Option<&str>,
) -> Result<&'a Shelf, Refusal> {
    let claiming: Vec<&Shelf> = shelves
        .shelves
        .iter()
        .filter(|shelf| match &shelf.body {
            ShelfBody::Homogeneous { kind: on } => on == kind,
            ShelfBody::Heterogeneous { kinds, .. } => kinds.iter().any(|on| on == kind),
        })
        .collect();
    let names = || claiming.iter().map(|shelf| shelf.name.clone()).collect();
    match (claiming.as_slice(), named) {
        ([], _) => Err(Refusal::KindUnshelved {
            kind: kind.to_string(),
        }),
        (_, Some(given)) => claiming
            .iter()
            .copied()
            .find(|shelf| shelf.name == given)
            .ok_or_else(|| Refusal::KindNotOnShelf {
                kind: kind.to_string(),
                given: given.to_string(),
                shelves: names(),
            }),
        ([shelf], None) => Ok(shelf),
        (_, None) => Err(Refusal::KindOnManyShelves {
            kind: kind.to_string(),
            shelves: names(),
        }),
    }
}

/// Where a shelf puts a new document, read from the shape of its pattern.
enum Placement {
    /// `docs/obligations/**` names `docs/obligations`, and the file name comes
    /// from the slug or the layout.
    Directory(String),
    /// `docs/modules/*/README.md` fixes the name `README.md`, and the caller
    /// named the directory the glob stands for.
    Named { directory: String, name: String },
    /// `docs/INDEX.md` is one file, and the pattern is its path.
    File(String),
    /// `docs/standards/**` or `docs/specifications/*/*.md`, where the caller
    /// named the directory, the file name, or both (#2457). With no `name`,
    /// the file name comes from the slug or the layout, as on `Directory`.
    Chosen {
        directory: String,
        name: Option<String>,
    },
}

/// The placement a shelf pattern allows, with the caller's `--directory` and
/// `--file-name`.
///
/// A pattern whose last segment is a glob names a directory, which is its run
/// of leading literals. The caller may name that directory or one under it,
/// compared by segments, and may name the file. A glob before that last
/// segment names no directory, so the caller names one (#2457). A lone glob
/// has no leading literal. Where the repository root is a corpus root, it
/// names that root, and the document is written there (#2528). Everywhere
/// else it names nothing at all, and this crate refuses rather than picking
/// one of the paths it could mean.
///
/// A pattern whose last segment is literal fixes the file name. Every segment
/// literal is one file. A glob before a literal file name is a directory the
/// taxonomy leaves open, so the caller names it, and the path is that directory
/// joined to the file name. Every path a caller's value made must match the
/// pattern, and the classifier in [`propose`] checks it again against every
/// other shelf.
///
/// A shelf `layout` is not read on either fixed-name shape, because the
/// pattern already fixes the file name and a layout would be a second writer
/// of it. For the same reason `--file-name` is refused on a fixed-name shape
/// and on a shelf that declares a layout.
///
/// A segment that binds a facet names one folder per value, and `folders`
/// holds the caller's value for each one ([`folders`] checked them). Each
/// bound segment reads as that value, a literal, before the shape is read. So
/// `docs/design/{domain}/acme-*.md` with `domain=billing` places exactly as
/// `docs/design/billing/acme-*.md` would.
///
/// A shelf that stands under several corpus roots has one path for each, and
/// the caller's directory picks the one that is read here ([`member_for`]).
fn placement(
    shelf: &Shelf,
    place: Place<'_>,
    folders: &[(String, String)],
    roots: &[String],
) -> Result<Placement, Refusal> {
    // Whether the repository root is a corpus root, in any spelling of it.
    let root_is_corpus = roots.iter().any(|root| {
        root.split(['/', '\\'])
            .all(|segment| matches!(segment, "" | "."))
    });
    let member = member_for(shelf, place, folders)?;
    let several = shelf.path.members().len() > 1;
    let source = member.source();
    let segments = placed_segments(shelf, member, folders)?;
    let not_literal = || Refusal::ShelfPathNotLiteral {
        shelf: shelf.name.clone(),
        pattern: source.to_string(),
    };
    let Some((last, leading)) = segments.split_last() else {
        return Err(not_literal());
    };
    let open = leading.iter().any(|segment| globbed(segment));
    let name = place.file_name.map(file_name).transpose()?;
    let name_not_asked = |why: &str| Refusal::FileNameNotAsked {
        shelf: shelf.name.clone(),
        pattern: source.to_string(),
        file_name: place.file_name.unwrap_or_default().to_string(),
        why: why.to_string(),
    };

    match (globbed(last), open) {
        (true, false) if leading.is_empty() && !root_is_corpus => Err(not_literal()),
        (true, _) if name.is_some() && shelf.layout.is_some() => Err(name_not_asked(&format!(
            "the layout `{}` decides the file name",
            shelf.layout.as_deref().unwrap_or_default()
        ))),
        // A glob before a glob: the caller names the directory (#2457).
        (true, true) => {
            let Some(given) = place.directory else {
                return Err(Refusal::DirectoryNeeded {
                    shelf: shelf.name.clone(),
                    pattern: source.to_string(),
                    folders: Vec::new(),
                });
            };
            Ok(Placement::Chosen {
                directory: literal_directory(shelf, place, given)?,
                name,
            })
        }
        (true, false) => {
            let folder = leading.join("/");
            let Some(given) = place.directory else {
                return Ok(match name {
                    Some(name) => Placement::Chosen {
                        directory: folder,
                        name: Some(name),
                    },
                    None => Placement::Directory(folder),
                });
            };
            let directory = literal_directory(shelf, place, given)?;
            if !directory
                .split('/')
                .collect::<Vec<_>>()
                .starts_with(leading)
            {
                return Err(Refusal::DirectoryOffShelf {
                    shelf: shelf.name.clone(),
                    pattern: source.to_string(),
                    given: place.flags(),
                    why: format!("{directory} is not `{folder}` or a directory under it"),
                });
            }
            Ok(Placement::Chosen { directory, name })
        }
        // The path is one file under each corpus root, and the directory the
        // caller named to pick the root has to be the one that holds it.
        (false, false) if several => {
            if name.is_some() {
                return Err(name_not_asked("the pattern is the path of one file"));
            }
            let folder = leading.join("/");
            let given = literal_directory(shelf, place, place.directory.unwrap_or_default())?;
            match given == folder {
                true => Ok(Placement::File(segments.join("/"))),
                false => Err(Refusal::DirectoryOffShelf {
                    shelf: shelf.name.clone(),
                    pattern: source.to_string(),
                    given: place.flags(),
                    why: format!("{given} is not `{folder}`, the directory of that file"),
                }),
            }
        }
        (false, false) => match place.directory {
            Some(given) => Err(Refusal::DirectoryNotAsked {
                shelf: shelf.name.clone(),
                pattern: source.to_string(),
                directory: given.to_string(),
            }),
            None if name.is_some() => Err(name_not_asked("the pattern is the path of one file")),
            None => Ok(Placement::File(segments.join("/"))),
        },
        (false, true) if name.is_some() => Err(name_not_asked(&format!(
            "the pattern fixes the file name `{last}`"
        ))),
        (false, true) => named(shelf, member, last, place),
    }
}

fn globbed(segment: &str) -> bool {
    segment == "**" || segment.contains(['*', '?'])
}

/// The segments of one path of a shelf, with the caller's folder in place of
/// each bound segment.
fn placed_segments<'a>(
    shelf: &Shelf,
    member: &'a Pattern,
    folders: &'a [(String, String)],
) -> Result<Vec<&'a str>, Refusal> {
    member
        .source()
        .split('/')
        .filter(|s| !s.is_empty())
        .map(|segment| match bound_name(segment) {
            Some(facet) => folders
                .iter()
                .find(|(name, _)| name == facet)
                .map(|(_, value)| value.as_str()),
            None => Some(segment),
        })
        .collect::<Option<_>>()
        // A bound segment with no value names no directory. `propose` reads
        // the values first, so only a caller with no `--facet`, such as
        // `split`, reaches this; it must not write the placeholder as a
        // literal folder, where no shelf reads the document.
        .ok_or_else(|| Refusal::ShelfPathNotLiteral {
            shelf: shelf.name.clone(),
            pattern: member.source().to_string(),
        })
}

/// The path of the shelf that the document joins: the only one, or, for a
/// shelf that stands under several corpus roots, the one whose folder holds
/// the caller's directory (HW-DR-0207). No directory refuses with every folder
/// named, and a directory in none of them refuses too.
fn member_for<'a>(
    shelf: &'a Shelf,
    place: Place<'_>,
    folders: &[(String, String)],
) -> Result<&'a Pattern, Refusal> {
    if let [one] = shelf.path.members() {
        return Ok(one);
    }
    let mut stands = Vec::new();
    for member in shelf.path.members() {
        let segments = placed_segments(shelf, member, folders)?;
        let leading = &segments[..segments.len().saturating_sub(1)];
        let literal: Vec<String> = leading
            .iter()
            .take_while(|segment| !globbed(segment))
            .map(|segment| (*segment).to_string())
            .collect();
        let shown = match literal.len() == leading.len() {
            true => literal.join("/"),
            false => segments.join("/"),
        };
        stands.push((member, literal, shown));
    }
    let shown: Vec<String> = stands.iter().map(|(_, _, shown)| shown.clone()).collect();
    let Some(given) = place.directory else {
        return Err(Refusal::DirectoryNeeded {
            shelf: shelf.name.clone(),
            pattern: shelf.path.to_string(),
            folders: shown,
        });
    };
    let directory = literal_directory(shelf, place, given)?;
    let segments: Vec<&str> = directory.split('/').collect();
    stands
        .iter()
        .find(|(_, literal, _)| {
            literal.len() <= segments.len()
                && literal
                    .iter()
                    .zip(&segments)
                    .all(|(one, other)| one == other)
        })
        .map(|(member, _, _)| *member)
        .ok_or_else(|| Refusal::DirectoryOffShelf {
            shelf: shelf.name.clone(),
            pattern: shelf.path.to_string(),
            given: place.flags(),
            why: format!("{directory} is in none of {}", list(&shown)),
        })
}

/// The caller's `--file-name`, checked as one literal path segment that the
/// census reads as a document.
fn file_name(given: &str) -> Result<String, Refusal> {
    let refuse = |why: &str| {
        Err(Refusal::FileNameNotASegment {
            file_name: given.to_string(),
            why: why.to_string(),
        })
    };
    if matches!(given, "" | "." | "..") {
        return refuse("an empty name, `.` and `..` name no file");
    }
    if given.contains(['/', '\\']) {
        return refuse("a `/` or `\\` would name a directory as well as a file");
    }
    if given.contains(['*', '?', '[', '{', '}']) {
        return refuse("a glob or brace character would name a pattern, not a file");
    }
    if given == ".md" {
        return refuse("`.md` alone is the suffix with no name before it");
    }
    if !given.ends_with(".md") {
        return refuse("the census reads a document from a file that ends in `.md`");
    }
    Ok(given.to_string())
}

/// Refuse a facet the caller named twice, before any reader takes the first
/// match of it (#2385).
///
/// This is not a rule of the flag's parser, which `--relates` shares: two
/// edges of one relation are two edges, and a facet holds one value.
fn given_once(given: &[(String, String)]) -> Result<(), Refusal> {
    for (at, (facet, second)) in given.iter().enumerate() {
        if let Some((_, first)) = given[..at].iter().find(|(name, _)| name == facet) {
            return Err(Refusal::FacetRepeated {
                facet: facet.clone(),
                first: first.clone(),
                second: second.clone(),
            });
        }
    }
    Ok(())
}

/// Refuse a folder that names another title than `--title` does, on a shelf
/// whose path binds the facet in the `name` role (#2385).
///
/// `--title` fills the facet in that role, so the role decides which bound
/// facet is compared, and not the name `title`: a taxonomy that calls the
/// facet `name` is held to the same rule.
fn folder_agrees_with_title(
    sources: &Sources<'_>,
    shelf: &Shelf,
    title: &str,
    slug: &str,
    folders: &[(String, String)],
) -> Result<(), Refusal> {
    let Some(role) = sources.shape.facet_in_role("name") else {
        return Ok(());
    };
    match folders.iter().find(|(facet, _)| *facet == role.name) {
        Some((facet, folder)) if !names_agree(title, slug, folder) => {
            Err(Refusal::TitleDisagreesWithFolder {
                shelf: shelf.name.clone(),
                pattern: shelf.path.to_string(),
                facet: facet.clone(),
                title: title.to_string(),
                folder: folder.clone(),
            })
        }
        _ => Ok(()),
    }
}

/// The caller's value for each facet the shelf path binds to a folder, in
/// pattern order, checked before anything is derived from it (#2358).
///
/// The folder supplies the value of a bound facet (HW-DR-0139), so the value
/// the caller names here is the folder the document joins. A bound facet with
/// no value refuses, and the refusal names every such facet with the flag
/// that places it: this verb does not pick a folder for the caller, and it
/// writes no prompt as a folder name.
///
/// A value must be one literal folder name. A `.`, `..` or empty value names
/// no folder, and a value that holds `/` or `\` names more than one. A value
/// that holds `*`, `?`, `[`, `{` or `}` would name a folder that a shelf path
/// reads as a pattern. A value outside the facet's closed set is refused as
/// `facet.value.not_permitted` would report it once the folder exists.
fn folders(
    sources: &Sources<'_>,
    kind: &str,
    shelf: &Shelf,
    given: &[(String, String)],
) -> Result<Vec<(String, String)>, Refusal> {
    let pattern = shelf.path.to_string();
    let mut bound: Vec<&str> = Vec::new();
    for facet in shelf.path.binds() {
        if !bound.contains(&facet) {
            bound.push(facet);
        }
    }
    let missing: Vec<String> = bound
        .iter()
        .filter(|facet| !given.iter().any(|(name, _)| name == *facet))
        .map(|facet| facet.to_string())
        .collect();
    if !missing.is_empty() {
        return Err(Refusal::FolderFacetNeeded {
            shelf: shelf.name.clone(),
            pattern: pattern.clone(),
            facets: missing,
        });
    }
    let mut folders = Vec::new();
    for facet in bound {
        let Some((_, value)) = given.iter().find(|(name, _)| name == facet) else {
            continue;
        };
        let refuse = |why: String| Refusal::FolderValueNotASegment {
            shelf: shelf.name.clone(),
            pattern: pattern.clone(),
            facet: facet.to_string(),
            value: value.clone(),
            why,
        };
        if matches!(value.as_str(), "" | "." | "..") {
            return Err(refuse(
                "a `.`, `..` or empty value is not a folder name".to_string(),
            ));
        }
        if let Some(found) = value.chars().find(|c| matches!(c, '/' | '\\')) {
            return Err(refuse(format!(
                "the value holds `{found}`, which separates folders, and a bound segment is one \
                 folder"
            )));
        }
        if let Some(found) = value
            .chars()
            .find(|c| matches!(c, '*' | '?' | '[' | '{' | '}'))
        {
            return Err(refuse(format!(
                "the value holds `{found}`, which a shelf path reads as a pattern, and a folder \
                 is one literal name"
            )));
        }
        let admitted = sources
            .shape
            .admitted_values(kind, facet)
            .unwrap_or_default();
        if !admitted.is_empty() && !admitted.iter().any(|permitted| permitted == value) {
            return Err(Refusal::FacetNotPermitted {
                facet: facet.to_string(),
                found: value.clone(),
                values: admitted.iter().map(|value| value.to_string()).collect(),
            });
        }
        folders.push((facet.to_string(), value.clone()));
    }
    Ok(folders)
}

/// The caller's directory for a shelf that fixes the file name `name` under a
/// glob, checked before anything is derived from it.
fn named(
    shelf: &Shelf,
    member: &Pattern,
    name: &str,
    place: Place<'_>,
) -> Result<Placement, Refusal> {
    let pattern = member.source();
    let Some(given) = place.directory else {
        return Err(Refusal::DirectoryNeeded {
            shelf: shelf.name.clone(),
            pattern: pattern.to_string(),
            folders: Vec::new(),
        });
    };
    let directory = literal_directory(shelf, place, given)?;
    let path = format!("{directory}/{name}");
    if !member.matches(&path) {
        return Err(Refusal::DirectoryOffShelf {
            shelf: shelf.name.clone(),
            pattern: pattern.to_string(),
            given: place.flags(),
            why: format!("{path} is not a path the pattern matches"),
        });
    }
    Ok(Placement::Named {
        directory,
        name: name.to_string(),
    })
}

/// A directory the caller named, as a literal path relative to the corpus
/// root, with a trailing `/` dropped.
///
/// A `.`, `..` or empty segment is refused rather than normalized: a `**`
/// before the file name would match `..` itself, so the pattern check alone
/// would pass a path that leaves the directory the shelf names. A segment
/// that holds `*`, `?` or `[` is refused too, because the shelf's own glob
/// would match it and the verb would write a directory named for the glob.
fn literal_directory(shelf: &Shelf, place: Place<'_>, given: &str) -> Result<String, Refusal> {
    let off = |why: String| Refusal::DirectoryOffShelf {
        shelf: shelf.name.clone(),
        pattern: shelf.path.to_string(),
        given: place.flags(),
        why,
    };
    if given.starts_with('/') {
        return Err(off(
            "the path is absolute, and a document is placed relative to the corpus root"
                .to_string(),
        ));
    }
    let trimmed = given.trim_end_matches('/');
    if trimmed
        .split('/')
        .any(|segment| matches!(segment, "" | "." | ".."))
    {
        return Err(off(
            "a `.`, `..` or empty segment names no directory, and a glob would match `..` \
             where the corpus does not mean it"
                .to_string(),
        ));
    }
    if let Some(segment) = trimmed
        .split('/')
        .find(|segment| segment.contains(['*', '?', '[']))
    {
        return Err(off(format!(
            "the segment `{segment}` holds a glob character, and a directory the caller \
             names is a literal path"
        )));
    }
    Ok(trimmed.to_string())
}

/// The path, from the shelf's `layout` where it declares one.
///
/// Four sources fill a placeholder, and they are read in this order.
///
/// | placeholder | value |
/// |---|---|
/// | `{slug}` | the slug of the title |
/// | a facet the document carries | that field's value |
/// | a facet the shelf path binds | the folder the caller named for it |
/// | `{seq}` | the sequence of the identifier this run mints |
///
/// The last one is why `place` runs after [`mint`]. A shelf whose kind numbers
/// its identifiers holds that number once, in the identifier, and a file name
/// that carried a second copy of it in a facet would be two writers of one
/// fact. `docs/decisions/**` and `docs/obligations/**` are both that shape.
/// `{namespace}` is the one part of an identifier that no layout may name,
/// because a scheme's namespace is a constant and every file of the shelf would
/// carry the same characters.
///
/// A placeholder that none of the three fills is a refusal rather than an empty
/// string. A layout that renders `-a-title.md` names a document nobody asked
/// for, and the declaration that produced it is the thing to repair.
fn place(
    placement: &Placement,
    shelf: &Shelf,
    fields: &[Field],
    folders: &[(String, String)],
    slug: &str,
    minting: Option<&Minting>,
) -> Result<String, Refusal> {
    let directory = match placement {
        Placement::Directory(directory)
        | Placement::Chosen {
            directory,
            name: None,
        } => directory,
        Placement::Named { directory, name }
        | Placement::Chosen {
            directory,
            name: Some(name),
        } => return Ok(within(directory, name)),
        Placement::File(path) => return Ok(path.clone()),
    };
    let Some(layout) = shelf.layout.as_deref() else {
        return Ok(within(directory, &format!("{slug}.md")));
    };
    match render_layout(layout, |key| match key {
        "slug" => Some(slug.to_string()),
        _ => match fields.iter().find(|field| field.key == key) {
            Some(field) => Some(field.value.clone()),
            // A facet the shelf path binds is not in the front matter, because
            // its folder supplies it (HW-DR-0139). Its value is the folder.
            None if folders.iter().any(|(facet, _)| facet == key) => folders
                .iter()
                .find(|(facet, _)| facet == key)
                .map(|(_, value)| value.clone()),
            None => minting
                .filter(|_| key == "seq")
                .and_then(|minting| minting.sequence)
                .map(|value| value.to_string()),
        },
    }) {
        Ok(name) => Ok(within(directory, &name)),
        Err(placeholder) => Err(Refusal::LayoutUnresolved {
            shelf: shelf.name.clone(),
            layout: layout.to_string(),
            placeholder,
        }),
    }
}

/// `name` in `directory`. The repository root is the empty directory, and a
/// file there is its name alone, never `/name` (#2528).
fn within(directory: &str, name: &str) -> String {
    match directory {
        "" => name.to_string(),
        _ => format!("{directory}/{name}"),
    }
}

/// Whether `path` lies under one of `roots`, compared by segments. An empty
/// list declares no corpus, so it holds every path.
///
/// The segments are read as `headwater_resolve::roots` reads a root: an empty
/// segment and `.` are dropped, so `.`, `./` and an empty root hold every path,
/// and a trailing slash makes no difference. A string prefix would read
/// `corpus-b/x.md` as under `corpus`, and would read nothing as under `.`.
/// A root that climbs out with `..` is refused by the resolver before it
/// reaches here, and a placed path never carries one.
fn under_a_root(path: &str, roots: &[String]) -> bool {
    fn segments(path: &str) -> Vec<&str> {
        path.split(['/', '\\'])
            .filter(|segment| !matches!(*segment, "" | "."))
            .collect()
    }
    let path = segments(path);
    roots.is_empty() || roots.iter().any(|root| path.starts_with(&segments(root)))
}

/// The front matter, one field for each facet the kind requires.
fn front_matter(
    sources: &Sources<'_>,
    kind: &str,
    shelf: &Shelf,
    title: &str,
    summary: Option<&str>,
    now: Date,
    given: &[(String, String)],
) -> Result<Vec<Field>, Refusal> {
    let discriminator = match &shelf.body {
        ShelfBody::Heterogeneous { discriminator, .. } => Some(discriminator.as_str()),
        ShelfBody::Homogeneous { .. } => None,
    };

    let required = sources.shape.required_facets(kind);
    // A facet the shelf path binds takes its value from its folder
    // (HW-DR-0139), and [`folders`] consumed the caller's value for it as
    // the folder name. The document states neither that value nor a prompt
    // for it, whether or not the kind requires the facet: a stated value is
    // a restatement, and a prompt is a value that disagrees with the folder.
    // The corpus root gives a facet on the same terms (HW-DR-0207).
    let bound: Vec<String> = (sources.shelves.supplied_on(shelf).into_iter())
        .map(str::to_string)
        .collect();
    // Every value the caller stated is consumed below, or this run refuses.
    // A value that named a facet nobody reads would be a field silently
    // dropped, and a caller who thought they had set one.
    for (facet, _) in given {
        if !required.iter().any(|name| name == facet) && !bound.contains(facet) {
            return Err(Refusal::FacetNotAsked {
                facet: facet.clone(),
                kind: kind.to_string(),
                required: required.clone(),
            });
        }
    }

    let mut fields = Vec::new();
    for name in required.iter().cloned() {
        let facet = sources.shape.facet(&name);
        let role = facet.and_then(|facet| facet.role.as_deref());
        let values: Vec<String> = facet
            .map(|facet| facet.admitted().into_iter().map(str::to_string).collect())
            .unwrap_or_default();
        let declared_type = declared::facet_type(sources.resolved, &name);

        // The discriminator first. A heterogeneous shelf reads the kind out of
        // this facet, so its value is the kind and nothing else.
        if discriminator == Some(name.as_str()) {
            // A declaration decides this one, exactly as a role decides the
            // facet below it, so a stated value is refused rather than
            // dropped. Presence is what refuses, not disagreement: an
            // agreeing value would be a value the engine derived, recorded
            // as hand entry because the caller guessed it.
            if let Some((_, value)) = given.iter().find(|(facet, _)| facet == &name) {
                return Err(Refusal::FacetIsDiscriminator {
                    facet: name,
                    shelf: shelf.name.clone(),
                    kind: kind.to_string(),
                    found: value.clone(),
                });
            }
            fields.push(Field {
                key: name.clone(),
                value: kind.to_string(),
                quoted: false,
                origin: Origin::Scaffolded(format!(
                    "the shelf `{}` is heterogeneous, and `{name}` is its discriminator",
                    shelf.name
                )),
            });
            continue;
        }

        // The folder states it, so the front matter does not (see `bound`).
        if bound.contains(&name) {
            continue;
        }

        // What the caller stated, where the engine determines nothing. A facet
        // in a role, and the discriminator above, are decided by a declaration,
        // and a caller who overwrote one would be writing a state nobody chose
        // through the verb that exists to stop that.
        if let Some((_, value)) = given.iter().find(|(facet, _)| facet == &name) {
            if let Some(role) = role {
                return Err(Refusal::FacetDetermined {
                    facet: name,
                    kind: kind.to_string(),
                    why: format!("it carries the `{role}` role, which decides its value"),
                });
            }
            if !values.is_empty() && !values.iter().any(|permitted| permitted == value) {
                return Err(Refusal::FacetNotPermitted {
                    facet: name,
                    found: value.clone(),
                    values: values.clone(),
                });
            }
            fields.push(Field {
                key: name.clone(),
                value: value.clone(),
                // A member of a closed set is a bare token, exactly as the
                // state facet writes one. Anything else is prose.
                quoted: values.is_empty(),
                origin: Origin::HandEntry(
                    "no declaration determines it, and the caller stated it on the command line"
                        .to_string(),
                ),
            });
            continue;
        }

        let field = match role {
            Some("state") => {
                // Through the typed reader, which has carried both members
                // since a rule started reading the machine. An untyped
                // second path to one declaration is the drift that
                // [principle 2](../../../../docs/spec/vision-and-scope.md#design-principles)
                // rules against, and the empty string is what an absent
                // `initial` reads as there, so it is refused here rather
                // than written into a document.
                let regime = sources.shape.lifecycle_of(kind);
                let initial = regime
                    .map(|regime| regime.initial.as_str())
                    .filter(|initial| !initial.is_empty());
                match initial {
                    Some(state) => Field {
                        key: name.clone(),
                        value: state.to_string(),
                        quoted: false,
                        origin: Origin::Scaffolded(format!(
                            "`regimes.lifecycle.{}` opens at `{state}`",
                            regime
                                .map(|regime| regime.name.as_str())
                                .unwrap_or_default()
                        )),
                    },
                    None => {
                        return Err(Refusal::FacetUndeterminable {
                            facet: name,
                            kind: kind.to_string(),
                            why: "no lifecycle regime that this kind binds declares an `initial` \
                                  state"
                                .to_string(),
                            statable: false,
                        })
                    }
                }
            }
            Some("state_entered") | Some("freshness") => Field {
                key: name.clone(),
                value: now.to_string(),
                quoted: false,
                origin: Origin::Scaffolded(format!(
                    "the facet is in the `{}` role, and the run's clock is the date",
                    role.unwrap_or_default()
                )),
            },
            Some("name") => Field {
                key: name.clone(),
                value: title.to_string(),
                quoted: true,
                origin: Origin::Scaffolded(
                    "the facet is in the `name` role, and `--title` is the name".to_string(),
                ),
            },
            Some("scent") if summary.map(str::trim).is_some_and(|text| !text.is_empty()) => Field {
                key: name.clone(),
                value: summary.unwrap().trim().to_string(),
                quoted: true,
                origin: Origin::Scaffolded(
                    "the facet is in the `scent` role, and `--summary` is the sentence".to_string(),
                ),
            },
            _ if !values.is_empty() => {
                return Err(Refusal::FacetUndeterminable {
                    facet: name,
                    kind: kind.to_string(),
                    why: "it declares a closed value set and it carries no role this engine \
                          derives a value for"
                        .to_string(),
                    statable: true,
                })
            }
            // An integer the shelf writes into its file names is a position in
            // a series, and the series is on the shelf. Nothing else in a
            // taxonomy says that an integer counts, so this reads the one
            // declaration that does.
            _ if declared_type == Some("integer") && names(shelf, &name) => Field {
                key: name.clone(),
                value: next_in_series(sources, shelf, &name).to_string(),
                quoted: false,
                origin: Origin::Scaffolded(format!(
                    "the shelf `{}` writes `{name}` into its layout, and this is the next value \
                     on it",
                    shelf.name
                )),
            },
            _ if matches!(declared_type, Some("integer") | Some("date")) => {
                return Err(Refusal::FacetUndeterminable {
                    facet: name,
                    kind: kind.to_string(),
                    why: format!(
                        "it is declared `type: {}`, and a prompt is not one",
                        declared_type.unwrap_or_default()
                    ),
                    statable: true,
                })
            }
            _ => Field {
                key: name.clone(),
                value: prompt(&name, role),
                quoted: true,
                origin: Origin::HandEntry(
                    "no declaration determines it, and this run states the question instead"
                        .to_string(),
                ),
            },
        };
        fields.push(field);
    }
    Ok(fields)
}

/// Whether a shelf's layout writes this facet into a file name.
fn names(shelf: &Shelf, facet: &str) -> bool {
    let Some(layout) = shelf.layout.as_deref() else {
        return false;
    };
    segments(layout)
        .iter()
        .any(|segment| matches!(segment, Segment::Placeholder { key, .. } if *key == facet))
}

/// One past the highest value of a facet over the documents already on a shelf.
///
/// A shelf with no document, and a shelf whose documents all decline the facet,
/// both start the series at 1. That is the same reading the identifier
/// allocator takes, and it inherits the same limit: a document that was deleted
/// is not on the tree, so this is a lower bound on what the series ever held.
fn next_in_series(sources: &Sources<'_>, shelf: &Shelf, facet: &str) -> u64 {
    sources
        .census
        .rows
        .iter()
        .filter(|row| shelf.path.matches(&row.path))
        .filter_map(|row| row.document.as_ref())
        .filter_map(|document| document.facets.get(facet))
        .filter_map(|value| value.value.as_scalar())
        .filter_map(|scalar| scalar.text.parse::<u64>().ok())
        .max()
        .map_or(1, |highest| highest + 1)
}

/// The question a field asks when nothing determines its value.
///
/// Both strings are the check crate's, so that `scaffold.placeholder.unwritten`
/// reads what this function writes.
fn prompt(facet: &str, role: Option<&str>) -> String {
    match role {
        Some("scent") => headwater_check::placeholder::SCENT_PROMPT.to_string(),
        _ => headwater_check::placeholder::facet_prompt(facet),
    }
}

/// The scheme a kind with none could mint under, one that `taxonomy resolve`
/// accepts beside every scheme the lock already resolves.
///
/// The namespace is the first one a resolved scheme carries, because resolve
/// refuses a scheme without one and a package never ships one. The name and
/// the pattern step through a numbered suffix until neither clashes: not the
/// name of a resolved scheme, and not a pattern that shares a string with one
/// ([`Template::disjoint`], the question identifier integrity asks). A scheme
/// whose own pattern does not read is left out of that test, because resolve
/// refuses it on its own terms.
pub fn propose_scheme(shape: &Shape, kind: &str) -> Option<SchemeProposal> {
    let resolved = shape
        .identifier_schemes
        .iter()
        .map(|scheme| scheme.namespace.as_str())
        .find(|namespace| !namespace.is_empty());
    let namespace = resolved.unwrap_or(SchemeProposal::PLACEHOLDER).to_string();
    let placeholder = resolved.is_none();
    let templates: Vec<Template> = shape
        .identifier_schemes
        .iter()
        .filter_map(|scheme| Template::parse(&scheme.pattern, &scheme.namespace).ok())
        .collect();
    let literal = kind.to_uppercase().replace('_', "-");
    (1..=9).find_map(|attempt| {
        let (scheme, pattern) = match attempt {
            1 => (
                format!("{kind}_id"),
                format!("{{namespace}}-{literal}-{{slug}}"),
            ),
            n => (
                format!("{kind}_id_{n}"),
                format!("{{namespace}}-{literal}{n}-{{slug}}"),
            ),
        };
        let named = shape
            .identifier_schemes
            .iter()
            .any(|declared| declared.name == scheme);
        let template = Template::parse(&pattern, &namespace).ok()?;
        let overlaps = templates.iter().any(|other| !template.disjoint(other));
        (!named && !overlaps).then(|| SchemeProposal {
            kind: kind.to_string(),
            scheme,
            pattern,
            namespace: namespace.clone(),
            placeholder,
        })
    })
}

/// The identifier, minted under the scheme the kind names.
fn mint(sources: &Sources<'_>, kind: &str, slug: &str) -> Result<Option<Minting>, Refusal> {
    let Some(scheme) = sources.shape.identifier_scheme_of(kind) else {
        // A kind that no relation may name needs no identifier, and that is a
        // true statement about a corpus with no edge to it. A kind a relation
        // *may* name and that mints under nothing is the case
        // `identifier.unusable` reports on every run, so this refuses in front
        // of it rather than writing the document that raises it.
        let naming: Vec<String> = sources
            .relations
            .relations
            .iter()
            .filter(|relation| {
                admits(sources, &relation.from, kind) || admits(sources, &relation.to, kind)
            })
            .map(|relation| relation.name.clone())
            .collect();
        return match naming.is_empty() {
            true => Ok(None),
            false => Err(Refusal::Unnameable {
                kind: kind.to_string(),
                relations: naming,
                proposal: propose_scheme(sources.shape, kind).map(Box::new),
                overlay: headwater_resolve::declared_overlay::Place::of(sources.overlay),
            }),
        };
    };

    let template = Template::parse(&scheme.pattern, &scheme.namespace).map_err(|why| {
        Refusal::SchemeUnreadable {
            scheme: scheme.name.clone(),
            why: why.0,
        }
    })?;

    // Reconcile first: the highest value the corpus already spent, over every
    // identifier this template admits. It reads the tree, so it is a lower
    // bound on every value ever allocated. A former identifier is spent too: a
    // document still answers to it, so a value minted over it would be refused
    // below as taken (#2025).
    let needs_sequence = template
        .needs()
        .iter()
        .any(|need| matches!(need, Needs::Sequence { .. }));
    // The claim store is the second half of the bound. A tree holds no history,
    // which authoring and lifecycle (docs/spec/authoring-and-lifecycle.md) states, and it holds no concurrency either: every branch cut
    // from one `main` reads the same corpus, so *n* branches minting at once all
    // mint the same value. The store carries what other branches have already
    // taken, and one grammar reads both — the same `sequence_of` call over the
    // same template, which is why a claim file is named for the whole identifier
    // rather than for the bare sequence.
    let on_tree = match needs_sequence {
        false => None,
        true => sources
            .index
            .typed
            .iter()
            .chain(sources.index.untyped.iter())
            .flat_map(|node| {
                std::iter::once(node.id.as_str())
                    .chain(node.former.iter().map(|(former, _)| former.as_str()))
            })
            .chain(sources.claims.ids_of(&scheme.name))
            .filter_map(|id| template.sequence_of(id))
            .max(),
    };
    // The claim stores of the local repository's refs are the third half of
    // the bound, read by the caller with no network (HW-DR-0054, amended by
    // #2433). A sibling branch commits its claim before it pushes, and its ref
    // is in the local repository from that commit on, so a scan of the refs
    // sees what the tree cannot. They raise the maximum and nothing else.
    let on_refs = match (needs_sequence, sources.refs) {
        (true, Some(refs)) => refs
            .claims
            .iter()
            .filter(|claim| claim.scheme == scheme.name)
            .filter_map(|claim| {
                template
                    .sequence_of(&claim.id)
                    .map(|value| (value, &claim.reference))
            })
            .max_by(|left, right| left.0.cmp(&right.0).then(right.1.cmp(left.1))),
        _ => None,
    };
    let reconciled_from = on_tree.max(on_refs.map(|(value, _)| value));
    let coverage = needs_sequence.then(|| match sources.refs.map(|refs| &refs.read) {
        Some(Ok(count)) => Coverage::Refs {
            refs: *count,
            raised_by: on_refs
                .filter(|(value, _)| Some(*value) > on_tree)
                .map(|(_, reference)| reference.clone()),
        },
        Some(Err(why)) => Coverage::TreeOnly { why: why.clone() },
        None => Coverage::TreeOnly {
            why: "the caller read no refs".to_string(),
        },
    });
    let next = reconciled_from
        .map(|highest| highest + 1)
        .or(match needs_sequence {
            true => Some(1),
            false => None,
        });

    let id = template
        .mint(Some(slug), next)
        .map_err(|why| Refusal::MintRefused {
            scheme: scheme.name.clone(),
            why: why.0,
        })?;

    // The minter and the rule read one grammar, and this is the assertion that
    // says so. A failure here is a defect in this crate, reported before a byte
    // is written rather than by `identifier.pattern.not_met` on the next run.
    if !template.admits(&id) {
        return Err(Refusal::MintRefused {
            scheme: scheme.name.clone(),
            why: format!("`{id}` does not match `{}`", template.render()),
        });
    }

    // The one call to the predicate, and the only place this crate decides
    // whether a mint owes a claim. See [`Minting::claim`].
    let claim = headwater_check::claim::kind_takes_a_claim(kind, scheme, sources.shelves)
        .then(|| headwater_check::claim::path_of(&scheme.name, &id));

    Ok(Some(Minting {
        id,
        scheme: scheme.name.clone(),
        allocation: declared::allocation(sources.resolved, &scheme.name).map(str::to_string),
        reconciled_from,
        coverage,
        sequence: next,
        claim,
    }))
}

/// Whether an endpoint list admits a kind, following `is_a`.
///
/// An endpoint that names an abstract parent admits every kind under it, which
/// is what makes the base relations reach a bundle's kinds with no edit
/// ([the taxonomy model](../../../../docs/spec/taxonomy-model.md#abstract-kinds)).
fn admits(sources: &Sources<'_>, endpoints: &[String], kind: &str) -> bool {
    endpoints
        .iter()
        .any(|endpoint| sources.shape.descends_from(kind, endpoint))
}

fn propose_edges(
    sources: &Sources<'_>,
    request: &Request<'_>,
    kind: &str,
    minting: Option<&Minting>,
    opening: Option<&str>,
) -> Result<Vec<Proposed>, Refusal> {
    // The initial state the new document opens at, and nothing when it opens
    // anywhere else or at no state this run can read. Read through the check's
    // own predicate, so `new` defers exactly where the check passes. An absence
    // defers nothing. See the module comment.
    let facet = StateFacet::of(sources.shape);
    let deferred_at = opening.filter(|state| facet.standing(state) == Standing::Initial);
    let mut proposed = Vec::new();
    for (written, target) in request.relates {
        let named = sources.relations.named(written).ok_or_else(|| {
            let mut known: Vec<String> = sources
                .relations
                .relations
                .iter()
                .filter(|relation| {
                    declared::created_by(sources.resolved, &relation.name).is_some_and(writes)
                })
                .map(|relation| relation.name.clone())
                .collect();
            known.sort();
            Refusal::RelationUnknown {
                relation: written.clone(),
                known,
            }
        })?;
        let relation = named.relation;

        let created_by = declared::created_by(sources.resolved, &relation.name).unwrap_or("");
        if !writes(created_by) {
            return Err(Refusal::RelationNotScaffolded {
                relation: relation.name.clone(),
                created_by: created_by.to_string(),
            });
        }

        // Which end this document sits at, from the name the caller wrote.
        let (near, far) = match named.direction {
            Direction::AsDeclared => (&relation.from, &relation.to),
            Direction::Inverse => (&relation.to, &relation.from),
        };
        if !admits(sources, near, kind) {
            return Err(Refusal::EndpointNotPermitted {
                relation: written.clone(),
                end: "source",
                kind: kind.to_string(),
                permitted: near.clone(),
            });
        }

        let asserter = minting.map(|minting| minting.id.as_str()).unwrap_or("");
        let (target_path, target_kind, anchor) =
            match bind_target(sources, relation, far, target, asserter) {
                Bound::Document { path, kind } => (path, kind, None),
                Bound::Anchor(anchored) => (target.clone(), None, Some(anchored)),
                Bound::NoDocument => {
                    return Err(Refusal::TargetUnresolved {
                        relation: written.clone(),
                        target: target.clone(),
                    })
                }
                Bound::Refused(why) => {
                    return Err(Refusal::AnchorUnresolved {
                        relation: written.clone(),
                        target: target.clone(),
                        why,
                    })
                }
            };
        if let Some(target_kind) = target_kind {
            if !admits(sources, far, &target_kind) {
                return Err(Refusal::EndpointNotPermitted {
                    relation: written.clone(),
                    end: "target",
                    kind: target_kind,
                    permitted: far.clone(),
                });
            }
        }

        // The far half, for a relation that requires one. It is written under
        // the name the far document reads, which is the inverse of what this
        // document wrote. A symmetric relation gets none (HW-DR-0101): the
        // near half states the edge, and a far half in a live target is read
        // by `lifecycle.dependency.on_initial`. An anchor is not a document, so
        // it holds no half of any edge.
        let reciprocal = match (&relation.reciprocal, minting, &anchor) {
            (Reciprocal::Required, Some(minting), None) => {
                let name = match named.direction {
                    Direction::AsDeclared => {
                        relation.inverse.clone().unwrap_or(relation.name.clone())
                    }
                    Direction::Inverse => relation.name.clone(),
                };
                Some(Half {
                    relation: name,
                    path: target_path.clone(),
                    id: minting.id.clone(),
                    members: None,
                    attributes: Vec::new(),
                })
            }
            _ => None,
        };

        // A required half is owed at promotion while the new document is at an
        // initial state, and the target's bytes are left alone.
        let (reciprocal, owed) = match (&relation.reciprocal, deferred_at, reciprocal) {
            (Reciprocal::Required, Some(state), Some(half)) => (
                None,
                Some(Owed {
                    half,
                    until: state.to_string(),
                }),
            ),
            (_, _, reciprocal) => (reciprocal, None),
        };

        proposed.push(Proposed {
            relation: written.clone(),
            target: target.clone(),
            target_path,
            reciprocal,
            owed,
            symmetric: matches!(relation.reciprocal, Reciprocal::Symmetric),
            sets_target_state: match (&named.direction, &anchor) {
                (Direction::AsDeclared, None) => relation.sets_target_state.clone(),
                _ => None,
            },
            created_by: created_by.to_string(),
            anchor,
        });
    }
    Ok(proposed)
}

/// The two actors whose edges this verb writes.
///
/// `scaffold` is an edge the taxonomy decides. `agent` is an edge an agent
/// judges, and the review of the pull request that carries it is the
/// acceptance: the owner's ruling of 2026-10-01 on #1315, recorded in the
/// decision that supersedes HW-DR-0083. Every other actor, `author`,
/// `generator`, `hook` and `import`, is still refused, because the verb is
/// none of them. The gate reads the actor and never the relation's name, so
/// the declaration stays the one statement of who pays for an edge.
fn writes(created_by: &str) -> bool {
    matches!(created_by, "scaffold" | "agent")
}

/// What one target bound to.
enum Bound {
    Document {
        path: String,
        kind: Option<String>,
    },
    Anchor(Anchored),
    /// The far end admits documents alone, and no document carries the
    /// identifier.
    NoDocument,
    /// The far end admits an anchor, and nothing bound: the words are the
    /// check's own.
    Refused(String),
}

/// Bind one target the way `headwater check` binds it.
///
/// A far end that admits documents alone resolves through the index, as it
/// did before an anchor reached this verb. A far end that admits an anchor
/// kind goes through [`headwater_graph::edges::bind`] with the check's own
/// resolvers, so a `code_path` pattern that matches no entry is refused here
/// and not first reported by the check.
///
/// One exception, stated rather than hidden: `comment-scan` binds a file only
/// where a comment in it cites the asserting document's identifier, and the
/// identifier is the one this run mints. So every
/// admitted resolver is also asked
/// [`headwater_graph::anchors::Resolver::resolve_once_cited`]: would the
/// target bind once it cites the asserter? `comment-scan` answers through the
/// steps its own `resolve_for` runs. The answers are counted as `bind` counts
/// them, whether or not the target binds now: a target that two admitted
/// kinds would claim once the comment is there has two identities, and it is
/// refused. A kind that claims the target now and a kind that claims it only
/// once cited are two kinds, and the check reads the edge as ambiguous the
/// moment the comment lands (#1629).
///
/// Where the target binds now and one kind claims it, the edge is written.
/// Where it binds only once cited, a file is written and the comment it still
/// owes is named, in the syntax of the file: a `#` comment for a file that
/// comments with `#`, which `comment-scan` reads since #2023. A path that
/// reaches nothing, a directory, a pattern and a file that does not read as
/// text are refused in the check's words.
fn bind_target(
    sources: &Sources<'_>,
    relation: &headwater_graph::declarations::Relation,
    far: &[String],
    target: &str,
    asserter: &str,
) -> Bound {
    use headwater_graph::anchors::Binding;
    use headwater_graph::edges::{Target, Unbound};

    let anchor_kinds: Vec<_> = far
        .iter()
        .filter_map(|name| sources.relations.anchor(name))
        .collect();
    if anchor_kinds.is_empty() {
        return match sources.index.node(target) {
            Some(node) => Bound::Document {
                path: node.path.clone(),
                kind: Some(node.kind.clone().unwrap_or_default()),
            },
            None => Bound::NoDocument,
        };
    }

    let now = match headwater_graph::edges::bind(
        &[target.to_string()],
        asserter,
        relation.family.as_deref(),
        far,
        sources.index,
        sources.relations,
        sources.resolvers,
    ) {
        Target::Document { path, kind, .. } => {
            return Bound::Document {
                path,
                kind: Some(kind),
            }
        }
        Target::Anchor {
            anchor_kind,
            patterns,
            ..
        } => Ok(Anchored {
            anchor_kind,
            matched: Some(patterns.iter().map(|member| member.matched.len()).sum()),
            owes: None,
        }),
        Target::Withheld { anchor_kind, .. } => Ok(Anchored {
            anchor_kind,
            matched: None,
            owes: None,
        }),
        Target::Unbound(unbound) => Err(unbound),
    };

    // Each admitted anchor kind's own resolver says whether the target binds
    // once it cites the asserter. `comment-scan` answers through the very
    // steps the check runs, so a file that is not there, a directory, a
    // pattern and a file that does not read as text are refused in the
    // check's words. Every other resolver reads no citation, and its answer
    // is the one `bind` already had.
    //
    // The answers are counted by the rule `bind` itself applies, and they are
    // counted on every path, a target that binds now included: a target that
    // two anchor kinds claim has two identities and never binds. A `.rs` file
    // the source tree claims now is claimed by `comment-scan` too once the
    // comment is there, so the edge the verb wrote would be the edge the
    // check refuses (#1560, #1629).
    let claims: Vec<_> = anchor_kinds
        .iter()
        .filter_map(|anchor| {
            let resolver = sources.resolvers.get(&anchor.resolver)?;
            match resolver.resolve_once_cited(target, asserter) {
                Binding::Resolved {
                    normalized,
                    matched,
                    ..
                } => Some((*anchor, Some((normalized, matched.len())))),
                Binding::Withheld { .. } => Some((*anchor, None)),
                Binding::Unresolved(_) => None,
            }
        })
        .collect();
    if claims.len() > 1 {
        return Bound::Refused(match now {
            // Two kinds claim it already, and the check's words say so.
            Err(ambiguous @ Unbound::AmbiguousAnchor { .. }) => ambiguous.to_string(),
            _ => format!(
                "once a comment in it cites `{asserter}`, {}",
                Unbound::AmbiguousAnchor {
                    anchor_kinds: claims
                        .iter()
                        .map(|(anchor, _)| anchor.name.clone())
                        .collect(),
                }
            ),
        });
    }

    let unbound = match now {
        Ok(anchored) => return Bound::Anchor(anchored),
        Err(unbound) => unbound,
    };
    let [(anchor, Some((normalized, matched)))] = claims.as_slice() else {
        return Bound::Refused(unbound.to_string());
    };
    // Only `comment-scan` reads a comment, so only its target is held to the
    // comment forms. Another resolver that reads a mark of the asserter is
    // owed that mark, in words that name no comment.
    let mark = match anchor.resolver == "comment-scan" {
        false => "it".to_string(),
        true => match syntax(sources.root, normalized) {
            Syntax::Hash => "a `#` comment in it".to_string(),
            Syntax::Slash
                if std::path::Path::new(normalized)
                    .extension()
                    .is_some_and(|extension| extension == "rs") =>
            {
                "a Rust `//` or `/* */` comment in it".to_string()
            }
            Syntax::Slash => "a `//` or `/* */` comment in it".to_string(),
        },
    };
    Bound::Anchor(Anchored {
        anchor_kind: anchor.name.clone(),
        matched: Some(*matched),
        owes: Some(format!(
            "`{}` binds `{normalized}` once {mark} cites `{asserter}`, and \
             `headwater check` reports the edge as unbound until then",
            anchor.name
        )),
    })
}

/// The comment syntax of the file at `normalized` under `root`, decided by
/// [`Syntax::of`], the classifier `comment-scan` calls on the same file
/// (#2023). The first line is read only to pass it on, and a file that does
/// not read gives `""`, which [`Syntax::of`] reads as no `#!` line.
fn syntax(root: &std::path::Path, normalized: &str) -> Syntax {
    use std::io::{BufRead as _, Read as _};

    let mut first = String::new();
    let _ = std::fs::File::open(root.join(normalized)).and_then(|file| {
        std::io::BufReader::new(file)
            .take(4096)
            .read_line(&mut first)
    });
    Syntax::of(normalized, first.trim_end_matches(['\r', '\n']))
}

/// The relations a document of this kind may declare and this run did not.
///
/// [Authoring and lifecycle](../../../../docs/spec/authoring-and-lifecycle.md): `new` "also prints the relations that the new document is expected
/// to declare". Printed and never written: a target is a fact about the world,
/// and a scaffolder that guessed one would be manufacturing the edge that
/// [the check layer](../../../../docs/spec/check-layer.md) warns about.
fn expected_relations(sources: &Sources<'_>, kind: &str, written: &[Proposed]) -> Vec<Expected> {
    sources
        .relations
        .relations
        .iter()
        .filter(|relation| admits(sources, &relation.from, kind))
        .filter(|relation| !written.iter().any(|edge| edge.relation == relation.name))
        .map(|relation| Expected {
            relation: relation.name.clone(),
            to: relation.to.clone(),
            created_by: declared::created_by(sources.resolved, &relation.name)
                .unwrap_or("unstated")
                .to_string(),
        })
        .collect()
}

/// Whether a folder and a title name one thing, where `slug` is the
/// [`slugify`] of the title.
///
/// They agree when they hold the same words in the same order, or when the
/// folder is the slug. A word is a run of letters and digits in any script,
/// and case is not compared.
///
/// Neither half is enough alone. [`slugify`] drops every letter outside ASCII,
/// so `日本 guide` and `中国 guide` have one slug and two names, and a
/// comparison of slugs would accept the pair. The words alone would refuse the
/// folder `caf-menu` for `Café menu`, which is the slug its file name takes.
fn names_agree(title: &str, slug: &str, folder: &str) -> bool {
    let words = |text: &str| -> Vec<String> {
        text.split(|character: char| !character.is_alphanumeric())
            .filter(|word| !word.is_empty())
            .map(str::to_lowercase)
            .collect()
    };
    folder == slug || words(title) == words(folder)
}

#[cfg(test)]
mod proposal {
    //! The overlay block an `Unnameable` refusal prints (#1264). The CLI case
    //! in `tests/init.rs` holds the block against a real `taxonomy resolve`;
    //! these hold the branches an adopted package never reaches.

    use super::{propose_scheme, Refusal, SchemeProposal};
    use headwater_check::shape::{IdentifierScheme, Shape};
    use headwater_resolve::declared_overlay::Place;

    fn shape(schemes: &[(&str, &str, &str)]) -> Shape {
        let mut shape = Shape::default();
        for (name, pattern, namespace) in schemes {
            shape.identifier_schemes.push(IdentifierScheme {
                name: (*name).to_string(),
                pattern: (*pattern).to_string(),
                namespace: (*namespace).to_string(),
                allocation: None,
                span: Default::default(),
            });
        }
        shape
    }

    /// A lock with no scheme has no namespace to reuse, so the block says
    /// `ACME` and the message tells the reader to replace it.
    #[test]
    fn a_lock_with_no_namespace_gets_the_placeholder_and_is_told_to_replace_it() {
        let proposal = propose_scheme(&shape(&[]), "design_note").expect("a proposal");
        assert_eq!(proposal.namespace, SchemeProposal::PLACEHOLDER);
        assert!(proposal.placeholder);
        assert_eq!(proposal.pattern, "{namespace}-DESIGN-NOTE-{slug}");
        let message = Refusal::Unnameable {
            kind: "design_note".to_string(),
            relations: vec!["governs".to_string()],
            proposal: Some(Box::new(proposal)),
            overlay: Place::Block,
        }
        .to_string();
        assert!(
            message.contains("`ACME` stands in for yours"),
            "the placeholder is named as one:\n{message}"
        );
    }

    /// The namespace comes from a scheme the lock already resolves, and then
    /// nothing asks the reader to replace it.
    #[test]
    fn the_namespace_is_one_a_resolved_scheme_carries() {
        let proposal = propose_scheme(
            &shape(&[("decision_id", "{namespace}-DR-{seq:04d}", "ACME2")]),
            "specification",
        )
        .expect("a proposal");
        assert_eq!(proposal.namespace, "ACME2");
        assert!(!proposal.placeholder);
        assert_eq!(
            proposal.lines(),
            [
                "  identifier_schemes.specification_id: {pattern: \"{namespace}-SPECIFICATION-{slug}\", namespace: ACME2, allocation: minted-once}".to_string(),
                "  kinds.specification.identifier: {scheme: specification_id}".to_string(),
            ]
        );
        let message = Refusal::Unnameable {
            kind: "specification".to_string(),
            relations: vec!["governs".to_string()],
            proposal: Some(Box::new(proposal)),
            overlay: Place::Block,
        }
        .to_string();
        assert!(!message.contains("stands in for yours"), "{message}");
    }

    /// A scheme already named `<kind>_id` moves the proposal to the next name.
    #[test]
    fn a_taken_name_steps_to_the_next_suffix() {
        let proposal = propose_scheme(
            &shape(&[("note_id", "{namespace}-N-{seq:04d}", "HW")]),
            "note",
        )
        .expect("a proposal");
        assert_eq!(proposal.scheme, "note_id_2");
        assert_eq!(proposal.pattern, "{namespace}-NOTE2-{slug}");
    }

    /// A pattern that shares a string with a resolved scheme is not proposed,
    /// because identifier integrity refuses the pair at `resolve`.
    #[test]
    fn an_overlapping_pattern_steps_to_the_next_suffix() {
        let proposal = propose_scheme(
            &shape(&[("other_id", "{namespace}-NOTE-{slug}", "HW")]),
            "note",
        )
        .expect("a proposal");
        assert_eq!(proposal.scheme, "note_id_2");
        assert_eq!(proposal.pattern, "{namespace}-NOTE2-{slug}");
    }

    /// A resolved scheme that admits every string past the namespace overlaps
    /// every proposal, so none is printed and the message says why.
    #[test]
    fn a_scheme_that_overlaps_everything_leaves_no_proposal() {
        assert_eq!(
            propose_scheme(&shape(&[("all_id", "{namespace}-{slug}", "HW")]), "note"),
            None
        );
        let message = Refusal::Unnameable {
            kind: "note".to_string(),
            relations: vec!["governs".to_string()],
            proposal: None,
            overlay: Place::Block,
        }
        .to_string();
        assert!(
            message.ends_with(
                "declare one by hand under `add:` in the `overlay` block of \
                 `.headwater/taxonomy.yml`"
            ),
            "{message}"
        );
        assert!(!message.contains("identifier_schemes."), "{message}");
    }
}
