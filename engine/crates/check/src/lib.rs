// SPDX-License-Identifier: Apache-2.0
//! The runner: seventeen checks, coverage against the census, a published read
//! set, a suppression inventory, and text findings in one order.
//!
//! [The check layer](../../../../docs/spec/check-layer.md#two-phases-and-why-the-order-matters)
//! splits a run in two. Phase A classifies and builds, and it is
//! [`headwater_census`] and [`headwater_graph`]. Phase B runs the checks over
//! the graph that Phase A produced, and it is this crate. The order is the
//! answer to the silent pass: the denominator is fixed before any check starts.
//!
//! # Where the rules come from
//!
//! Fifteen of the seventeen are **generated**. None of them names a facet, a
//! kind, a relation, an identifier scheme or a number of days: each reads a
//! declaration out of the resolved taxonomy and instantiates itself over
//! whatever that declaration produced.
//! That is what [the check layer](../../../../docs/spec/check-layer.md#the-five-origins-of-a-check)
//! means by "a new facet or relation in the taxonomy produces its checks with
//! no code", and it is why the rule list is short while the instance count is
//! not. [`coverage`] is the runner's own accounting. [`fragment`] and
//! [`duplicate`] read no declaration, because the language has no member that
//! turns prose-link resolution or identifier uniqueness on or off: [authoring and lifecycle](../../../../docs/spec/authoring-and-lifecycle.md)
//! states the second of them of every corpus.
//!
//! Four of the five origins are represented. Shape, Graph and Document are
//! here, and Plugin is not. `Corpus` in that table is an *origin* — a rule
//! generated from a declaration that needs many documents — and no such
//! declaration exists yet. [`duplicate`] is corpus-*scoped* and Graph-origin,
//! which is the distinction the two lists have always drawn: the origin is what
//! a rule reads a declaration from, and the grain is what one instance covers.
//!
//! The Graph-origin rules span all four grains. [`target`],
//! [`reciprocity`], [`attribute_diverged`], [`endpoint`], [`dependency`], [`initial_dependency`],
//! [`invalid_pair`] and [`basis`] are among the edge-grained ones,
//! [`participation`] is neighbourhood-grained, [`duplicate`] is corpus-grained,
//! and [`declaration`] and [`identity`] are **document-grained**. The last two
//! are the ones worth stating: they route the phase-A defects that stop an edge
//! from existing, and an edge-scoped instance exists per edge, so no
//! edge-scoped rule reaches a block whose entries produced none. The origin is
//! what a rule reads and the grain is what one instance covers, and the two
//! were never one statement.
//!
//! The four Document-origin rules are generated from a declaration in the same
//! sense the others are, and two of them meet a limit the language puts there.
//! `voice_regime.forbid` names categories and states no set of them, and
//! `language_regime.controlled` names a language and states no set either. So
//! the engine holds a closed set of each, and a name outside it gives a skipped
//! instance with that name in the reason, beside the verdict on the names the
//! engine does hold.
//!
//! # What is deliberately absent, and where each piece goes
//!
//! Two parts of the designed check layer are not here, and neither is an
//! oversight. Suppression used to be the third. It is now [`suppression`]: the
//! runner filters findings, records what it filtered, and feeds the inventory
//! into the coverage report, which is where [the check layer](../../../../docs/spec/check-layer.md) puts it.
//!
//! **Change-scoped evaluation, under the name `--changed-only`.** Every
//! instance is created on every run, and the flag does not exist.
//! [#58](https://github.com/headwater-ai/headwater/issues/58) declined to build
//! it and measured why: an instance is keyed on the content hashes of what it
//! read, and [`cache`] serves the ones nothing touched, so a warm run over this
//! repository takes about 57 ms against about 476 ms with no cache
//! ([HW-OBL-0080](../../../../docs/obligations/0080-changed-only-is-the-content-addressed-cache-under-another-name.md)
//! holds the conditions). The cache derives what
//! moved from the bytes rather than from a list a caller supplies, and [the engine architecture](../../../../docs/spec/engine-architecture.md)
//! forbids a flag that puts an input into a verdict which no reviewer sees.
//! What is left unscoped is Phase A, which no flag reaches.
//!
//! **The generated obligation register.** Every rule below now names the
//! obligation it serves, because the base package declares `obligations` and
//! `controls` and [`register`] is the path from a rule to its obligation. What
//! is absent is the register as an artifact: coverage by obligation,
//! dispositions, and the control health that [the assurance model](../../../../docs/spec/assurance-model.md) asks a projection to carry.
//! That is [#59](https://github.com/headwater-ai/headwater/issues/59).
//!
//! # Scope is a type, and [`scope`] is where that holds
//!
//! [The check layer](../../../../docs/spec/check-layer.md#the-declaration-is-a-type-not-a-returned-value)
//! rules that a check receives a scoped view and cannot ask for a wider one,
//! and that the enforcement is the feature. Each rule below implements one
//! scope trait, and that trait is the only way to receive the matching view.
//! [`run`] names the seventeen checks it runs, which is the whole of
//! registration.
//! The scope a trait fixes is now read twice: once for the report, and once as
//! a component of the cache key that [the check layer](../../../../docs/spec/check-layer.md) derives from the same fact. The
//! injected clock rides the same declaration, so a rule that reads a date
//! cannot be left out of its own key ([`cache`]).
//!
//! `Neighbourhood` is here, at depth 1, because
//! [`participation`] needed a grain that `Edge` does not reach: an edge-scoped
//! instance exists per edge, and a participation expectation is about an edge
//! that nobody declared. `Corpus` is here for the same kind of reason and one
//! step further out: [`duplicate`] is about two documents that no edge
//! connects, so no relational grain reaches the pair. `Shelf` is still absent,
//! and [`duplicate`] states why it could not have carried this rule either.
//! [`coverage`] is corpus-grained and is still the runner's accounting rather
//! than a check, and it now says which of the two facts about that grain was
//! the reason.
//!
//! # Two phase-A outcomes stay in phase A, and two of them could not
//!
//! [The check layer](../../../../docs/spec/check-layer.md) calls an unparseable file, an unclassifiable path, a dangling edge
//! and an ambiguous shelf match *structural findings*. Three of the four are a
//! census row, and the census accounts for each one with the row that names
//! the author who can act. An unparseable file and an ambiguous shelf match
//! stay there: this runner does not re-report them, because a second report of
//! one fact sends its author to two places.
//!
//! **An unclassifiable path was a row and no finding.** [`coverage`] reads
//! typed rows alone, so a document on a heterogeneous shelf whose
//! discriminator names no kind left every check, and a strict run exited 0
//! over it (HW-OBL-0191). [`discriminator`] is the finding [the taxonomy model](../../../../docs/spec/taxonomy-model.md) states for
//! that stop. A path that no shelf claims is still a census row and nothing
//! more, because it is an ordinary state of a corpus.
//!
//! **A dangling edge is the member with no row, and that made it the member
//! with no rule.** A row is a file and an edge is not one, so nothing in the
//! coverage account reaches it. The graph printed it under its own heading and
//! it answered to no obligation, carried no severity, and left `--strict`
//! exiting 0 over a corpus whose edges pointed at nothing. [`target`] closes
//! that, and #59 supplied what it was waiting for: the base package declares
//! the obligation and the control, so the finding travels the same binding as
//! every other one.
//!
//! The rest of `headwater_graph::Problem` is routed too, and at the other
//! grain. A `relations:` block that is not a mapping, an unknown relation name,
//! an unusable entry, an entry with no `to` and a repeated triple are
//! [`declaration`]. A source document with no identifier is [`identity`], with
//! the two identifier-index defects that say the same thing from the other
//! side. Each of those stops an edge from *existing*, so the unit that survives
//! is the document that wrote the block, and the report the build already
//! produced reaches the check on the view rather than beside it.
//!
//! Every defect of phase A now reaches a rule, and the last one to arrive is
//! the one that needed a fifth grain. Two documents that claim one identifier
//! are `headwater_graph::index::Defect::Duplicate`, a document-scoped instance
//! reads one of the two, and [`duplicate`] reads the corpus. It is the first
//! corpus-scoped check this engine carries, and [the check layer](../../../../docs/spec/check-layer.md) calls those the
//! barriers.

pub mod acceptance_state;
pub mod adoption;
pub mod agent_budget;
pub mod anchors;
pub mod attribute_diverged;
pub mod basis;
pub mod body_changed;
pub mod bound_facet;
pub mod cache;
pub mod change;
pub mod citation;
pub mod claim;
pub mod command;
pub mod context;
pub mod corpora;
pub mod coverage;
pub mod declaration;
pub mod dependency;
pub mod discriminator;
pub mod document_untyped;
pub mod duplicate;
pub mod endpoint;
pub mod entry_unread;
pub mod enumerated;
pub mod evidence_absent;
pub mod existing;
pub mod facet_blank;
pub mod facet_required;
pub mod facet_type;
pub mod facet_value;
pub mod fill;
pub mod filter;
pub mod finding;
pub mod fragment;
pub mod freshness;
pub mod front_matter_missing;
pub mod frontmatter;
pub mod gate;
pub mod generated_unclaimed;
pub mod harvest;
pub mod harvest_live;
pub mod identifier;
pub mod identity;
pub mod import_pin;
pub mod initial_dependency;
pub mod instance;
pub mod invalid_pair;
pub mod language;
pub mod layout_held;
pub mod lifecycle_state;
pub mod link_identifier;
pub mod link_path;
pub mod lock_stale;
pub mod mention;
pub mod moved;
pub mod observation;
pub mod outside_block;
pub mod outside_root;
pub mod overlay_unread;
pub mod paint;
pub mod participation;
pub mod patch;
pub mod phase;
pub mod pin;
pub mod placeholder;
pub mod placement;
pub mod promotion;
pub mod provenance_member;
pub mod provenance_shape;
pub mod readset;
pub mod reciprocity;
pub mod register;
pub mod retention;
pub mod retired;
pub mod saturation;
pub mod scope;
pub mod scope_ratchet;
pub mod scope_unmatched;
pub mod scope_unreached;
pub mod sections;
pub mod self_target;
pub mod shape;
pub mod shelf_unread;
pub mod source_form;
pub mod spare;
pub mod state_not_set_by_edge;
pub mod state_set_after_initial;
pub mod state_set_twice;
pub mod successor_absent;
pub mod suppression;
pub mod surface;
pub mod suspect;
pub mod target;
pub mod transition;
pub mod verification;
pub mod voice;
pub mod warrant;

pub use adoption::Ledger;
#[doc(hidden)]
pub use cache::cached_form;
pub use cache::{rules_digest, Cache};
pub use context::{Context, Date};
pub use coverage::Coverage;
pub use fill::{filled, WIDTH};
pub use finding::{Finding, Severity};
pub use gate::{Recorded, Verdict};
pub use instance::{Input, Instance, Outcome};
pub use observation::{Observation, Observations};
pub use patch::Patch;
pub use readset::{Allowance, Expiry, ReadSet, Rule};
pub use register::{Bound, Register};
pub use scope::{
    CorpusCheck, CorpusView, DocumentCheck, DocumentView, EdgeCheck, EdgeUnit, EdgeView, Grain,
    NeighbourhoodCheck, NeighbourhoodView, Scope,
};
pub use shape::{Purpose, Shape};
pub use suppression::Inventory;

use headwater_census::census::Census;
use headwater_census::shelves::Taxonomy;
use headwater_graph::{Declarations, Graph};

/// The rules this runner carries, in the order a report lists them.
///
/// Most are generated from the taxonomy, a few read no declaration, one is the
/// coverage guarantee itself, and the rest are about the taxonomy or its pins
/// rather than about the corpus. The length of the array is the count, and no
/// prose here restates it. A rule that is generated has no entry of its
/// own anywhere: the list is the *templates*, and the instance count is what a
/// taxonomy decides.
///
/// The order is the five origins of
/// [the check layer](../../../../docs/spec/check-layer.md#the-five-origins-of-a-check),
/// which is Shape, then Graph, then the runner's own accounting.
pub const RULES: [&str; 83] = [
    facet_required::RULE,
    facet_value::RULE,
    facet_blank::RULE,
    facet_type::RULE,
    freshness::WINDOW,
    freshness::FUTURE,
    identifier::RULE,
    placement::RULE,
    bound_facet::RULE,
    layout_held::RULE,
    outside_block::RULE,
    target::RULE,
    self_target::RULE,
    suspect::RULE,
    body_changed::RULE,
    reciprocity::RULE,
    attribute_diverged::RULE,
    endpoint::RULE,
    dependency::RULE,
    initial_dependency::RULE,
    state_not_set_by_edge::RULE,
    state_set_after_initial::RULE,
    invalid_pair::RULE,
    basis::RULE,
    evidence_absent::RULE,
    successor_absent::RULE,
    participation::RULE,
    state_set_twice::RULE,
    declaration::RULE,
    identity::RULE,
    duplicate::RULE,
    discriminator::RULE,
    document_untyped::RULE,
    front_matter_missing::RULE,
    entry_unread::RULE,
    generated_unclaimed::RULE,
    claim::MISSING,
    claim::STALE,
    voice::RULE,
    language::RULE,
    retired::RULE,
    surface::RULE,
    command::RULE,
    source_form::RULE,
    sections::RULE,
    placeholder::RULE,
    fragment::RULE,
    link_path::RULE,
    link_identifier::RULE,
    mention::RULE,
    promotion::RULE,
    transition::RULE,
    lifecycle_state::RULE,
    warrant::VALUE,
    warrant::UNPAIRED,
    provenance_shape::RULE,
    provenance_member::RULE,
    acceptance_state::RULE,
    retention::RULE,
    scope_ratchet::RULE,
    coverage::RULE,
    register::DISPOSITION,
    register::MECHANISM,
    register::OBSERVATION,
    adoption::RULE,
    outside_root::RULE,
    pin::RULE,
    lock_stale::RULE,
    overlay_unread::RULE,
    shelf_unread::RULE,
    harvest::RULE,
    import_pin::RULE,
    verification::RULE,
    agent_budget::RULE,
    scope_unmatched::RULE,
    scope_unreached::RULE,
    citation::RULE,
    harvest_live::UNREAD,
    harvest_live::CYCLE,
    harvest_live::OUTSIDE,
    corpora::CLASH,
    corpora::UNREAD,
    harvest::UNSTATED,
];

/// The entries of [`RULES`] that run only where a control of the lock names
/// them, and make no instance anywhere else.
///
/// Every other rule runs on every corpus. One of these is off by default:
/// [`run`] makes no instance of it, and the register leaves it out of the
/// rules that reach no obligation, so a corpus that never names it sees
/// nothing of it. Wherever it runs, a control names it, so it reaches an
/// obligation like any other rule
/// ([HW-DR-0148](../../../../docs/decisions/0148-an-engine-rule-can-run-only-where-a-control-names-it.md)).
pub const OPT_IN: [&str; 6] = [
    document_untyped::RULE,
    front_matter_missing::RULE,
    layout_held::RULE,
    freshness::WINDOW,
    freshness::FUTURE,
    scope_unreached::RULE,
];

/// The declarations one run reads, from a taxonomy that is already resolved.
///
/// Four readers, each with the list of fields its own phase needs, and this is
/// where they arrive together. See [`shape`] for why widening one reader was
/// the alternative and what it would have cost.
pub struct Declared<'a> {
    /// The digest of the lock these four came out of.
    ///
    /// It is here rather than on [`Context`] because it is a fact about the
    /// taxonomy and not an injected value, and it is here rather than nowhere
    /// because [`ReadSet`] has to carry it: a lock that moved voids every
    /// result at once, and a gate reading a read set with no lock in it would
    /// decide that a verdict survived a taxonomy change.
    pub lock: &'a str,
    /// Shelves and abstract kinds, which is what kind resolution read.
    pub taxonomy: &'a Taxonomy,
    /// Facets, the kind hierarchy, and the participation expectations.
    pub shape: &'a Shape,
    /// Relation types and anchor kinds.
    pub relations: &'a Declarations,
    /// The two front-matter keys the graph phase reads by name, and the one
    /// thing here that is not a declaration.
    ///
    /// It is here because a rule that reads an identifier has to read it from
    /// somewhere, and no declaration states where. A kind declares
    /// `identifier: {scheme: …}` and nothing names the key that holds the
    /// minted value, so [`headwater_graph::Config`] carries the guess and
    /// `.headwater/README.md` records it. The alternative was to write `id`
    /// into [`identifier`], which would put the same guess in two places and
    /// let them disagree. Taking the parameter means that settling the question
    /// changes a declaration, and that a corpus whose identifiers live under
    /// another key gets one answer from the index and the same answer from the
    /// rule.
    pub config: &'a headwater_graph::Config,
    /// Obligations and controls: the path from a rule to what it serves.
    pub register: &'a Register,
    /// The committed snapshot of which control naming a mechanism outside
    /// this engine has been seen to run, and at what commit.
    ///
    /// A fact about the corpus rather than about the taxonomy, so it is read
    /// off the tree beside it rather than out of the resolved lock, on the
    /// terms [`crate::claim::Claims`] already reads `.headwater/ids/` by: see
    /// [`observation`].
    pub observations: &'a Observations,
    /// The digest pin `.headwater/taxonomy.yml` declares, held against the
    /// vendored package's bytes, and `None` where the caller took no reading.
    ///
    /// Read off the tree beside the corpus on the terms [`Self::observations`]
    /// is, and never out of the lock: the vendored bytes are hashed and no
    /// declaration is taken from them. See [`pin`].
    pub pin: Option<&'a pin::Pin>,
    /// The lock held against the sources it was resolved from, and `None`
    /// where the caller read no lock or took no reading.
    ///
    /// Read off the tree on the terms [`Self::pin`] is: the sources are
    /// hashed and no declaration is taken from them. See [`lock_stale`].
    pub lock_stale: Option<&'a lock_stale::Stale>,
    /// Every `agent_rules` projection that declares a budget, measured by
    /// the emitter, and empty where the caller took no reading.
    ///
    /// The caller reads it, because the crate that measures a rule file
    /// depends on this one. See [`agent_budget`].
    pub agent_budgets: &'a [agent_budget::Reading],
    /// The governed scope read against the tree beside the taxonomy: the
    /// count skipped, or each pattern that matches no entry. `None` where the
    /// caller read no lock or took no reading.
    ///
    /// Read off the tree on the terms [`Self::pin`] is, through the one
    /// decision `taxonomy validate` takes. See [`scope_unmatched`].
    pub scope_coverage: Option<&'a headwater_graph::scope::Coverage>,
    /// Every pinned corpus export `.headwater/taxonomy.yml` declares under
    /// `harvests`, as the caller read it, and empty where it took no reading.
    ///
    /// Read off the tree on the terms [`Self::pin`] is. The caller reads it,
    /// because the crate that reads a pin depends on this one. See
    /// [`harvest`].
    pub harvests: &'a [harvest::Harvest],
    /// Every committed snapshot `.headwater/taxonomy.yml` declares under
    /// `imports` with a resolver, as the caller read it, and empty where it
    /// took no reading.
    ///
    /// Read off the tree on the terms [`Self::harvests`] is, for the same
    /// reason. See [`import_pin`].
    pub imports: &'a [import_pin::Import],
    /// The `adoption` block of the lock, where the lock declares one.
    ///
    /// It arrives as a mapping rather than as tasks because the lock does not
    /// know what a rule is. [`crate::adoption::read`] turns it into tasks and
    /// reports what it could not read.
    pub adoption: Option<&'a headwater_yaml::Mapping>,
    /// Where the declarations above came from, as a path a reader can open.
    ///
    /// It is here because two rules of [`register`] are about the taxonomy
    /// rather than about the corpus, and a finding carries a path. For a run of
    /// the verb that is `.headwater/taxonomy.lock`, which [the engine architecture](../../../../docs/spec/engine-architecture.md) fixes as the
    /// one thing downstream reads.
    pub source: &'a str,
}

/// One run of the check layer over one corpus.
#[derive(Clone, Debug)]
pub struct Run {
    /// Every instance of every check, in the order the checks are listed.
    pub instances: Vec<Instance>,
    pub coverage: Coverage,
    /// Every finding a reader sees, in the one order
    /// [the check layer](../../../../docs/spec/check-layer.md#determinism-concretely)
    /// fixes. A finding an author suppressed is not here, and it is in
    /// [`Run::suppressions`] instead.
    pub findings: Vec<Finding>,
    /// What this run's authors suppressed, and what became of each directive.
    /// See [`suppression`]: the filter is the runner's, and a check never sees
    /// it.
    pub adoption: Ledger,
    pub suppressions: Inventory,
    /// What each rule sees and what it serves, in [`RULES`] order. A rule that
    /// reaches no obligation is in this list too, because a rule that cannot
    /// say which invariant it protects is what [the assurance model](../../../../docs/spec/assurance-model.md) asks a reader to notice.
    pub served: Vec<Serves>,
    /// The union of what this run read, with the lock, the clock and the check
    /// versions beside it. See [`readset`].
    pub read_set: ReadSet,
    /// The register: every obligation with its disposition, every control with
    /// its health, and what escaped under each obligation. [The assurance model](../../../../docs/spec/assurance-model.md) makes it a
    /// projection of the two declarations, generated and never authored.
    pub register: register::Projection,
    /// Every verification of the corpus with its state: `declared`,
    /// `observed at <commit>` or `suspect since <commit>`. A projection that
    /// no cache stores, beside the register. See [`verification::Block`].
    pub verifications: verification::Block,
    /// The change this run was scoped to, and nothing for a full-corpus run.
    ///
    /// It states an input rather than a verdict, which is why it is here beside
    /// the read set: a reader who cannot see what a run was scoped to cannot
    /// reproduce it from what it printed. See [`Scoped`].
    pub change: Option<Scoped>,
    /// The `check --path` filter this run's findings were narrowed by, and
    /// nothing for a run with no filter. Like the change, it states an input:
    /// a reader of a filtered report learns what it held back. See
    /// [`filter`].
    pub filter: Option<filter::Filtered>,
    /// The one-line notice that the governed scope was not counted, because
    /// no tree stands beside the taxonomy, and `None` where it was counted or
    /// no reading was taken. It states what the run did not read, as the
    /// change does, so the text report prints it, and the JSON and SARIF
    /// formats carry nothing for it: `taxonomy validate` prints the same line,
    /// and [`scope_unmatched`] reports no finding there (#2099).
    pub scope_notice: Option<String>,
    /// What the change did to the files each suspect `source-tree` edge
    /// reaches, one entry per such finding, in finding order, and empty for a
    /// run with no change. A projection read after the rules, as
    /// [`Run::blocked_by`] is, so no finding and no cache key carries it
    /// (#2100). See [`spare`].
    pub classes: Vec<spare::Classified>,
    /// Which live findings of a rule that a control spares `existing` for
    /// stood before the change. A projection read after the rules, as
    /// [`Run::classes`] is, so no finding and no cache key carries it (#2103).
    /// See [`existing`].
    pub existing: existing::Stood,
    /// How many entries of each lexical pattern set produced a finding, read
    /// from the findings before the adoption payload and the directives
    /// remove any. A projection, as [`Run::classes`] is, so no finding and no
    /// cache key carries it (#1492). See [`saturation`].
    pub saturation: saturation::Saturation,
    /// What this run did with its cache. Deliberately outside [`Run::render`]:
    /// see [`cache`] for why a hit count is not part of a verdict.
    pub cache: cache::Report,
}

/// One rule, the scope that binds it, and the obligation it serves.
#[derive(Clone, Debug)]
pub struct Serves {
    pub rule: &'static str,
    /// Derived from the trait the check implements, and never stated beside
    /// it. See [`scope`] for why that distinction is the whole feature.
    pub scope: Scope,
    /// Which edition of the rule ran. Read off the same trait as the scope,
    /// and for the same reason: it is a component of every key this run wrote,
    /// so a read set that stated a different one would describe another run.
    pub version: u32,
    pub obligation: Bound,
    /// The emitter targets this rule exports to, read off the same trait as
    /// the scope and the edition. See [`scope::ExportTargets`], and
    /// [`partition`] for the rule that keeps the claim honest.
    pub exportable_as: scope::ExportTargets,
    /// How many links the rule compared, for a rule whose silence says
    /// nothing without that count, and `None` for every other rule. Only
    /// [`link_identifier::RULE`] and [`fragment::RULE`] set it. Read off the
    /// graph on every run, cached or not, because the rule's outcome carries
    /// no count (#1347).
    pub compared: Option<usize>,
}

/// The grain a rule of this engine reads at, and `None` for a name that is no
/// rule of this engine. The register reads it to refuse `spares: [existing]`
/// on a rule that does not read one document at a time (#2103).
pub(crate) fn grain_of(rule: &str) -> Option<scope::Grain> {
    registry()
        .into_iter()
        .find(|(name, ..)| *name == rule)
        .map(|(_, scope, ..)| scope.grain())
}

/// The check registry: every rule, with the scope, the edition and the export
/// targets that its declaration carries.
///
/// One list, read in three places. A rule that appears here and not in
/// [`RULES`] is a compile error, because the array is sized from it.
fn registry() -> [(&'static str, Scope, u32, scope::ExportTargets); RULES.len()] {
    [
        (
            facet_required::RULE,
            scope::document_scope::<facet_required::Required>(),
            scope::document_version::<facet_required::Required>(),
            scope::document_exports::<facet_required::Required>(),
        ),
        (
            facet_value::RULE,
            scope::document_scope::<facet_value::Values>(),
            scope::document_version::<facet_value::Values>(),
            scope::document_exports::<facet_value::Values>(),
        ),
        (
            facet_blank::RULE,
            scope::document_scope::<facet_blank::Blank>(),
            scope::document_version::<facet_blank::Blank>(),
            scope::document_exports::<facet_blank::Blank>(),
        ),
        (
            facet_type::RULE,
            scope::document_scope::<facet_type::NotOfType>(),
            scope::document_version::<facet_type::NotOfType>(),
            scope::document_exports::<facet_type::NotOfType>(),
        ),
        (
            freshness::WINDOW,
            scope::document_scope::<freshness::WindowExceeded>(),
            scope::document_version::<freshness::WindowExceeded>(),
            scope::document_exports::<freshness::WindowExceeded>(),
        ),
        (
            freshness::FUTURE,
            scope::document_scope::<freshness::FutureDate>(),
            scope::document_version::<freshness::FutureDate>(),
            scope::document_exports::<freshness::FutureDate>(),
        ),
        (
            identifier::RULE,
            scope::document_scope::<identifier::Identifier>(),
            scope::document_version::<identifier::Identifier>(),
            scope::document_exports::<identifier::Identifier>(),
        ),
        (
            placement::RULE,
            scope::document_scope::<placement::Placement>(),
            scope::document_version::<placement::Placement>(),
            scope::document_exports::<placement::Placement>(),
        ),
        (
            bound_facet::RULE,
            scope::document_scope::<bound_facet::BoundFacet>(),
            scope::document_version::<bound_facet::BoundFacet>(),
            scope::document_exports::<bound_facet::BoundFacet>(),
        ),
        (
            layout_held::RULE,
            scope::document_scope::<layout_held::LayoutHeld>(),
            scope::document_version::<layout_held::LayoutHeld>(),
            scope::document_exports::<layout_held::LayoutHeld>(),
        ),
        (
            outside_block::RULE,
            scope::document_scope::<outside_block::OutsideBlock>(),
            scope::document_version::<outside_block::OutsideBlock>(),
            scope::document_exports::<outside_block::OutsideBlock>(),
        ),
        (
            target::RULE,
            scope::edge_scope::<target::Targets<'_>>(),
            scope::edge_version::<target::Targets<'_>>(),
            scope::edge_exports::<target::Targets<'_>>(),
        ),
        (
            self_target::RULE,
            scope::edge_scope::<self_target::SelfTarget<'_>>(),
            scope::edge_version::<self_target::SelfTarget<'_>>(),
            scope::edge_exports::<self_target::SelfTarget<'_>>(),
        ),
        (
            suspect::RULE,
            scope::edge_scope::<suspect::Suspect<'_>>(),
            scope::edge_version::<suspect::Suspect<'_>>(),
            scope::edge_exports::<suspect::Suspect<'_>>(),
        ),
        (
            body_changed::RULE,
            scope::edge_scope::<body_changed::BodyChanged<'_>>(),
            scope::edge_version::<body_changed::BodyChanged<'_>>(),
            scope::edge_exports::<body_changed::BodyChanged<'_>>(),
        ),
        (
            reciprocity::RULE,
            scope::edge_scope::<reciprocity::Reciprocity>(),
            scope::edge_version::<reciprocity::Reciprocity>(),
            scope::edge_exports::<reciprocity::Reciprocity>(),
        ),
        (
            attribute_diverged::RULE,
            scope::edge_scope::<attribute_diverged::AttributeDiverged<'_>>(),
            scope::edge_version::<attribute_diverged::AttributeDiverged<'_>>(),
            scope::edge_exports::<attribute_diverged::AttributeDiverged<'_>>(),
        ),
        (
            endpoint::RULE,
            scope::edge_scope::<endpoint::Endpoints<'_>>(),
            scope::edge_version::<endpoint::Endpoints<'_>>(),
            scope::edge_exports::<endpoint::Endpoints<'_>>(),
        ),
        (
            dependency::RULE,
            scope::edge_scope::<dependency::Dependency<'_>>(),
            scope::edge_version::<dependency::Dependency<'_>>(),
            scope::edge_exports::<dependency::Dependency<'_>>(),
        ),
        (
            initial_dependency::RULE,
            scope::edge_scope::<initial_dependency::InitialDependency<'_>>(),
            scope::edge_version::<initial_dependency::InitialDependency<'_>>(),
            scope::edge_exports::<initial_dependency::InitialDependency<'_>>(),
        ),
        (
            state_not_set_by_edge::RULE,
            scope::edge_scope::<state_not_set_by_edge::NotSetByEdge<'_>>(),
            scope::edge_version::<state_not_set_by_edge::NotSetByEdge<'_>>(),
            scope::edge_exports::<state_not_set_by_edge::NotSetByEdge<'_>>(),
        ),
        (
            state_set_after_initial::RULE,
            scope::edge_scope::<state_set_after_initial::SetAfterInitial<'_>>(),
            scope::edge_version::<state_set_after_initial::SetAfterInitial<'_>>(),
            scope::edge_exports::<state_set_after_initial::SetAfterInitial<'_>>(),
        ),
        (
            invalid_pair::RULE,
            scope::edge_scope::<invalid_pair::InvalidPair<'_>>(),
            scope::edge_version::<invalid_pair::InvalidPair<'_>>(),
            scope::edge_exports::<invalid_pair::InvalidPair<'_>>(),
        ),
        (
            basis::RULE,
            scope::edge_scope::<basis::Basis<'_>>(),
            scope::edge_version::<basis::Basis<'_>>(),
            scope::edge_exports::<basis::Basis<'_>>(),
        ),
        (
            evidence_absent::RULE,
            scope::neighbourhood_scope::<evidence_absent::EvidenceAbsent<'_>>(),
            scope::neighbourhood_version::<evidence_absent::EvidenceAbsent<'_>>(),
            scope::neighbourhood_exports::<evidence_absent::EvidenceAbsent<'_>>(),
        ),
        (
            successor_absent::RULE,
            scope::neighbourhood_scope::<successor_absent::SuccessorAbsent<'_>>(),
            scope::neighbourhood_version::<successor_absent::SuccessorAbsent<'_>>(),
            scope::neighbourhood_exports::<successor_absent::SuccessorAbsent<'_>>(),
        ),
        (
            participation::RULE,
            scope::neighbourhood_scope::<participation::Participation<'_>>(),
            scope::neighbourhood_version::<participation::Participation<'_>>(),
            scope::neighbourhood_exports::<participation::Participation<'_>>(),
        ),
        (
            state_set_twice::RULE,
            scope::corpus_scope::<state_set_twice::StateSetTwice<'_>>(),
            scope::corpus_version::<state_set_twice::StateSetTwice<'_>>(),
            scope::corpus_exports::<state_set_twice::StateSetTwice<'_>>(),
        ),
        (
            declaration::RULE,
            scope::document_scope::<declaration::Unusable<'_>>(),
            scope::document_version::<declaration::Unusable<'_>>(),
            scope::document_exports::<declaration::Unusable<'_>>(),
        ),
        (
            identity::RULE,
            scope::document_scope::<identity::Identity<'_>>(),
            scope::document_version::<identity::Identity<'_>>(),
            scope::document_exports::<identity::Identity<'_>>(),
        ),
        (
            duplicate::RULE,
            scope::corpus_scope::<duplicate::Duplicate>(),
            scope::corpus_version::<duplicate::Duplicate>(),
            scope::corpus_exports::<duplicate::Duplicate>(),
        ),
        (
            discriminator::RULE,
            scope::corpus_scope::<discriminator::Discriminator>(),
            scope::corpus_version::<discriminator::Discriminator>(),
            scope::corpus_exports::<discriminator::Discriminator>(),
        ),
        (
            document_untyped::RULE,
            scope::corpus_scope::<document_untyped::DocumentUntyped>(),
            scope::corpus_version::<document_untyped::DocumentUntyped>(),
            scope::corpus_exports::<document_untyped::DocumentUntyped>(),
        ),
        (
            front_matter_missing::RULE,
            scope::corpus_scope::<front_matter_missing::FrontMatterMissing>(),
            scope::corpus_version::<front_matter_missing::FrontMatterMissing>(),
            scope::corpus_exports::<front_matter_missing::FrontMatterMissing>(),
        ),
        (
            entry_unread::RULE,
            scope::corpus_scope::<entry_unread::EntryUnread>(),
            scope::corpus_version::<entry_unread::EntryUnread>(),
            scope::corpus_exports::<entry_unread::EntryUnread>(),
        ),
        (
            generated_unclaimed::RULE,
            scope::corpus_scope::<generated_unclaimed::GeneratedUnclaimed>(),
            scope::corpus_version::<generated_unclaimed::GeneratedUnclaimed>(),
            scope::corpus_exports::<generated_unclaimed::GeneratedUnclaimed>(),
        ),
        (
            claim::MISSING,
            scope::corpus_scope::<claim::Missing<'_>>(),
            scope::corpus_version::<claim::Missing<'_>>(),
            scope::corpus_exports::<claim::Missing<'_>>(),
        ),
        (
            claim::STALE,
            scope::corpus_scope::<claim::Stale<'_>>(),
            scope::corpus_version::<claim::Stale<'_>>(),
            scope::corpus_exports::<claim::Stale<'_>>(),
        ),
        (
            voice::RULE,
            scope::document_scope::<voice::Voice>(),
            scope::document_version::<voice::Voice>(),
            scope::document_exports::<voice::Voice>(),
        ),
        (
            language::RULE,
            scope::document_scope::<language::Language>(),
            scope::document_version::<language::Language>(),
            scope::document_exports::<language::Language>(),
        ),
        (
            retired::RULE,
            scope::document_scope::<retired::Retired>(),
            scope::document_version::<retired::Retired>(),
            scope::document_exports::<retired::Retired>(),
        ),
        (
            surface::RULE,
            scope::document_scope::<surface::LocalPath>(),
            scope::document_version::<surface::LocalPath>(),
            scope::document_exports::<surface::LocalPath>(),
        ),
        (
            command::RULE,
            scope::document_scope::<command::Undeclared>(),
            scope::document_version::<command::Undeclared>(),
            scope::document_exports::<command::Undeclared>(),
        ),
        (
            source_form::RULE,
            scope::document_scope::<source_form::SourceForm>(),
            scope::document_version::<source_form::SourceForm>(),
            scope::document_exports::<source_form::SourceForm>(),
        ),
        (
            sections::RULE,
            scope::document_scope::<sections::Sections>(),
            scope::document_version::<sections::Sections>(),
            scope::document_exports::<sections::Sections>(),
        ),
        (
            placeholder::RULE,
            scope::document_scope::<placeholder::Placeholder>(),
            scope::document_version::<placeholder::Placeholder>(),
            scope::document_exports::<placeholder::Placeholder>(),
        ),
        (
            fragment::RULE,
            scope::corpus_scope::<fragment::Fragments>(),
            scope::corpus_version::<fragment::Fragments>(),
            scope::corpus_exports::<fragment::Fragments>(),
        ),
        (
            link_path::RULE,
            scope::corpus_scope::<link_path::Paths<'_>>(),
            scope::corpus_version::<link_path::Paths<'_>>(),
            scope::corpus_exports::<link_path::Paths<'_>>(),
        ),
        (
            link_identifier::RULE,
            scope::corpus_scope::<link_identifier::Identifiers>(),
            scope::corpus_version::<link_identifier::Identifiers>(),
            scope::corpus_exports::<link_identifier::Identifiers>(),
        ),
        (
            mention::RULE,
            scope::corpus_scope::<mention::Mentioned<'_>>(),
            scope::corpus_version::<mention::Mentioned<'_>>(),
            scope::corpus_exports::<mention::Mentioned<'_>>(),
        ),
        (
            promotion::RULE,
            scope::document_scope::<promotion::Promoted>(),
            scope::document_version::<promotion::Promoted>(),
            scope::document_exports::<promotion::Promoted>(),
        ),
        (
            transition::RULE,
            scope::document_scope::<transition::Transition<'_>>(),
            scope::document_version::<transition::Transition<'_>>(),
            scope::document_exports::<transition::Transition<'_>>(),
        ),
        (
            lifecycle_state::RULE,
            scope::document_scope::<lifecycle_state::StateAdmitted<'_>>(),
            scope::document_version::<lifecycle_state::StateAdmitted<'_>>(),
            scope::document_exports::<lifecycle_state::StateAdmitted<'_>>(),
        ),
        (
            warrant::VALUE,
            scope::document_scope::<warrant::Closed>(),
            scope::document_version::<warrant::Closed>(),
            scope::document_exports::<warrant::Closed>(),
        ),
        (
            warrant::UNPAIRED,
            scope::document_scope::<warrant::Pairing>(),
            scope::document_version::<warrant::Pairing>(),
            scope::document_exports::<warrant::Pairing>(),
        ),
        (
            provenance_shape::RULE,
            scope::document_scope::<provenance_shape::ProvenanceShape>(),
            scope::document_version::<provenance_shape::ProvenanceShape>(),
            scope::document_exports::<provenance_shape::ProvenanceShape>(),
        ),
        (
            provenance_member::RULE,
            scope::document_scope::<provenance_member::ProvenanceMember<'_>>(),
            scope::document_version::<provenance_member::ProvenanceMember<'_>>(),
            scope::document_exports::<provenance_member::ProvenanceMember<'_>>(),
        ),
        (
            acceptance_state::RULE,
            scope::document_scope::<acceptance_state::AtInitial<'_>>(),
            scope::document_version::<acceptance_state::AtInitial<'_>>(),
            scope::document_exports::<acceptance_state::AtInitial<'_>>(),
        ),
        (
            retention::RULE,
            scope::corpus_scope::<retention::Retention<'_>>(),
            scope::corpus_version::<retention::Retention<'_>>(),
            scope::corpus_exports::<retention::Retention<'_>>(),
        ),
        (
            scope_ratchet::RULE,
            scope::corpus_scope::<scope_ratchet::Ungoverned<'_>>(),
            scope::corpus_version::<scope_ratchet::Ungoverned<'_>>(),
            scope::corpus_exports::<scope_ratchet::Ungoverned<'_>>(),
        ),
        (
            coverage::RULE,
            coverage::SCOPE,
            coverage::VERSION,
            coverage::EXPORTABLE_AS,
        ),
        (
            register::DISPOSITION,
            register::SCOPE,
            register::VERSION,
            register::EXPORTABLE_AS,
        ),
        (
            register::MECHANISM,
            register::SCOPE,
            register::VERSION,
            register::EXPORTABLE_AS,
        ),
        (
            register::OBSERVATION,
            register::SCOPE,
            register::VERSION,
            register::EXPORTABLE_AS,
        ),
        (
            adoption::RULE,
            adoption::SCOPE,
            adoption::VERSION,
            adoption::EXPORTABLE_AS,
        ),
        (
            outside_root::RULE,
            outside_root::SCOPE,
            outside_root::VERSION,
            outside_root::EXPORTABLE_AS,
        ),
        (pin::RULE, pin::SCOPE, pin::VERSION, pin::EXPORTABLE_AS),
        (
            lock_stale::RULE,
            lock_stale::SCOPE,
            lock_stale::VERSION,
            lock_stale::EXPORTABLE_AS,
        ),
        (
            overlay_unread::RULE,
            overlay_unread::SCOPE,
            overlay_unread::VERSION,
            overlay_unread::EXPORTABLE_AS,
        ),
        (
            shelf_unread::RULE,
            shelf_unread::SCOPE,
            shelf_unread::VERSION,
            shelf_unread::EXPORTABLE_AS,
        ),
        (
            harvest::RULE,
            harvest::SCOPE,
            harvest::VERSION,
            harvest::EXPORTABLE_AS,
        ),
        (
            import_pin::RULE,
            import_pin::SCOPE,
            import_pin::VERSION,
            import_pin::EXPORTABLE_AS,
        ),
        (
            verification::RULE,
            scope::edge_scope::<verification::Verified<'_>>(),
            scope::edge_version::<verification::Verified<'_>>(),
            scope::edge_exports::<verification::Verified<'_>>(),
        ),
        (
            agent_budget::RULE,
            agent_budget::SCOPE,
            agent_budget::VERSION,
            agent_budget::EXPORTABLE_AS,
        ),
        (
            scope_unmatched::RULE,
            scope_unmatched::SCOPE,
            scope_unmatched::VERSION,
            scope_unmatched::EXPORTABLE_AS,
        ),
        (
            scope_unreached::RULE,
            scope_unreached::SCOPE,
            scope_unreached::VERSION,
            scope_unreached::EXPORTABLE_AS,
        ),
        (
            citation::RULE,
            citation::SCOPE,
            citation::VERSION,
            citation::EXPORTABLE_AS,
        ),
        (
            harvest_live::UNREAD,
            harvest_live::SCOPE,
            harvest_live::VERSION,
            harvest_live::EXPORTABLE_AS,
        ),
        (
            harvest_live::CYCLE,
            harvest_live::SCOPE,
            harvest_live::VERSION,
            harvest_live::EXPORTABLE_AS,
        ),
        (
            harvest_live::OUTSIDE,
            harvest_live::SCOPE,
            harvest_live::VERSION,
            harvest_live::EXPORTABLE_AS,
        ),
        (
            corpora::CLASH,
            corpora::SCOPE,
            corpora::VERSION,
            corpora::EXPORTABLE_AS,
        ),
        (
            corpora::UNREAD,
            corpora::SCOPE,
            corpora::VERSION,
            corpora::EXPORTABLE_AS,
        ),
        (
            harvest::UNSTATED,
            harvest::SCOPE,
            harvest::UNSTATED_VERSION,
            harvest::EXPORTABLE_AS,
        ),
    ]
}

/// The check registry, split in two for one emitter target.
///
/// [The check layer](../../../../docs/spec/check-layer.md#exportable_as-is-a-set-with-a-partition-rule)
/// asks for both halves and for neither to be authored. Both come from
/// `declared`, so no rule can fall into both or into neither, and a rule
/// added to the registry lands in one of them without anybody remembering to
/// put it there.
#[derive(Clone, Debug)]
pub struct Partition {
    pub target: String,
    pub exported: Vec<&'static str>,
    pub unexported: Vec<&'static str>,
}

/// Whether `control` leaves a suspect finding whose change is `classified`
/// out of its gate: the change touched at least one file, the prior bytes
/// rebuild the recorded stamp, and one of the control's spares covers each
/// touched file by its class and path (#2100, #2278).
fn spares_change(control: &register::Health, classified: &spare::Classified) -> bool {
    !classified.touched.is_empty()
        && classified.rebuilds
        && classified.touched.iter().all(|(path, class)| {
            control
                .spares
                .iter()
                .any(|spare| spare.spares_file(*class, path))
        })
}

/// Split the registry for `target`, in [`RULES`] order.
pub fn partition(target: &str) -> Partition {
    let mut exported = Vec::new();
    let mut unexported = Vec::new();
    for (rule, _, _, targets) in registry() {
        match targets.contains(&target) {
            true => exported.push(rule),
            false => unexported.push(rule),
        }
    }
    Partition {
        target: target.to_string(),
        exported,
        unexported,
    }
}

/// Run every check over one census and the graph built from it.
///
/// The census and the graph are arguments rather than something this function
/// builds, for the reason the graph build takes a census: two passes over one
/// corpus can disagree, and the pair that would disagree here is the
/// denominator and the thing measured against it.
pub fn run(
    census: &Census,
    graph: &Graph,
    declared: &Declared<'_>,
    claims: &claim::Claims,
    ctx: &Context,
    cache: &mut Cache,
) -> Run {
    // The rules whose prior findings this run records, because a control
    // spares `existing` for them. Set before any instance runs, so the walk
    // over the documents records them as it goes (#2103).
    cache.begin_existing(existing::Pass::over(
        RULES
            .iter()
            .copied()
            .filter(|rule| {
                declared.register.controls.iter().any(|control| {
                    control.spares.contains(&register::Spare::Existing)
                        && control.mechanism.strip_prefix("check:") == Some(*rule)
                })
            })
            .collect(),
    ));
    // Registration, in full: every entry of [`RULES`], each named once. The scope trait each
    // one implements decides what it is handed, so this function cannot widen
    // a view by calling the wrong instantiation.
    let required = facet_required::Required::over(declared.shape);
    let values = facet_value::Values::over(declared.shape);
    // The state between the two rules above: the key is declared, and it
    // carries no content. See [`facet_blank`].
    let blank = facet_blank::Blank::over(declared.shape);
    // A value of every other declared type, against that type. See
    // [`facet_type`].
    let not_of_type = facet_type::NotOfType::over(declared.shape);
    // The freshness date against the window its facet declares, and each date
    // of the past against the date of the run. Both read the clock. See
    // [`freshness`].
    let past_window = freshness::WindowExceeded::over(declared.shape);
    let in_the_future = freshness::FutureDate::over(declared.shape);
    // The provenance block's warrant against authoring and lifecycle's (docs/spec/authoring-and-lifecycle.md) closed set, and its
    // acceptor against the warrant. The set is the engine's, so these two carry
    // no declaration. See [`warrant`].
    let closed = warrant::Closed;
    let pairing = warrant::Pairing;
    // The shape of the whole block against the seven members that authoring
    // and lifecycle (docs/spec/authoring-and-lifecycle.md) lists. The set is
    // the engine's too. See [`provenance_shape`].
    let provenance = provenance_shape::ProvenanceShape;
    // The members of that block a document owes: `reconstructed_from` beside
    // `reconstructed`, and `evidence_basis` where a kind requires it. See
    // [`provenance_member`].
    let owed_member = provenance_member::ProvenanceMember::over(declared.shape);
    // The state beside the warrant: a document at the initial state of its
    // regime that says a person accepted it. See [`acceptance_state`].
    let at_initial = acceptance_state::AtInitial::over(declared.shape);
    let identifiers =
        identifier::Identifier::over(declared.shape, &declared.config.identifier_facet);
    let placement = placement::Placement::over(declared.taxonomy);
    // A facet a shelf path binds, against the value the document declares.
    // See [`bound_facet`].
    let bound = bound_facet::BoundFacet::over(declared.taxonomy);
    // A file name against its shelf's layout, only where a control names the
    // rule. See [`layout_held`] and [`OPT_IN`].
    let held = layout_held::LayoutHeld::over(
        declared.taxonomy,
        declared.shape,
        &declared.config.identifier_facet,
    );
    let targets = target::Targets::over(declared.relations);
    // An entry that names the document that declares it. See [`self_target`].
    let self_targets = self_target::SelfTarget::over(declared.relations);
    // A relation written as a top-level key, outside the block the graph reads
    // edges from. Document-scoped, because the key is a fact about the one
    // file that wrote it. See [`outside_block`].
    let outside_block = outside_block::OutsideBlock::over(
        declared.relations,
        declared.shape,
        &declared.config.relations_facet,
    );
    // The drift rule, over the relations that can carry a revision: the ones
    // an importer may write, and the ones onto an anchor kind. See [`suspect`].
    let suspect = suspect::Suspect::over(declared.relations, declared.shape);
    // A reading stamp whose declaring document's body moved in the change,
    // over the same relations. See [`body_changed`].
    let body_changed = body_changed::BodyChanged::over(declared.relations, declared.shape);
    // A lone half written by a document at an initial state is owed nothing
    // yet. See [`reciprocity`].
    let reciprocity = reciprocity::Reciprocity::over(declared.relations, declared.shape);
    // A back-link whose source-owned attribute differs from its source. See
    // [`attribute_diverged`].
    let attribute_diverged = attribute_diverged::AttributeDiverged::over(declared.relations);
    let endpoints = endpoint::Endpoints::over(declared.relations, declared.shape);
    // A live document resting on a terminal one, over the relations whose
    // family a core requirement declares `lifecycle_sensitive`. Edge-scoped
    // because the unit is the pair: one endpoint decides nothing here. See
    // [`dependency`].
    let dependency = dependency::Dependency::over(declared.relations, declared.shape);
    // A live document resting on a draft one, over every relation except one
    // that writes a state onto its target. See [`initial_dependency`].
    let initial_dependency =
        initial_dependency::InitialDependency::over(declared.relations, declared.shape);
    // An authored target that an edge declares retired and that still stands
    // at another state, over the relations that declare `on_target.set_state`.
    // Edge-scoped for [`dependency`]'s reason. See [`state_not_set_by_edge`].
    let not_set_by_edge =
        state_not_set_by_edge::NotSetByEdge::over(declared.relations, declared.shape);
    // A source at its initial state over the same relations, whose edge has
    // not landed yet. It reports what HW-DR-0086 leaves pending, against the
    // source. See [`state_set_after_initial`].
    let set_after_initial =
        state_set_after_initial::SetAfterInitial::over(declared.relations, declared.shape);
    // Two documents joined by a relation whose declared `invalid_when`
    // condition holds at both ends, over the relations that declare one.
    // Edge-scoped for [`dependency`]'s reason. See [`invalid_pair`].
    let invalid_pair = invalid_pair::InvalidPair::over(declared.relations, declared.shape);
    // An evidenced claim resting on a document nobody read, over the relations
    // whose declared family is `evidence`. Edge-scoped because the unit is the
    // pair: the claim is at one end and the warrant is at the other. See
    // [`basis`].
    let basis = basis::Basis::over(declared.relations);
    // A verification's freshness against the criterion it proves, over the
    // relations that reach a `verification` kind, and against the committed
    // observation snapshot. Edge-scoped for [`basis`]'s own reason: the
    // criterion is at one end and the verification's snapshot entry names the
    // other. See [`verification`].
    let verified = verification::Verified::over(declared.relations, declared.observations);
    let participation = participation::Participation::over(declared.shape, declared.relations);
    // An evidenced claim that no resolving evidence edge reaches at the end
    // that makes the claim. Neighbourhood-scoped for [`participation`]'s
    // reason: the defect is an edge nobody declared. See [`evidence_absent`].
    let evidence_absent = evidence_absent::EvidenceAbsent::over(declared.shape, declared.relations);
    // A document at the state a succession relation sets, and no edge that
    // names what replaced it. Neighbourhood-scoped for [`evidence_absent`]'s
    // reason. See [`successor_absent`].
    let successor_absent = successor_absent::SuccessorAbsent::over(
        declared.shape,
        declared.relations,
        &declared.config.relations_facet,
        &declared.config.identifier_facet,
    );
    // Two relations telling one generated document two states, over the
    // relations that declare `on_target.set_state`. See [`state_set_twice`].
    let set_twice = state_set_twice::StateSetTwice::over(declared.relations, declared.shape);
    let declarations = declaration::Unusable::over(declared.relations, declared.shape);
    let schemeless = identity::schemeless(declared.relations, declared.shape, declared.taxonomy);
    let identities = identity::Identity::over(
        declared.relations,
        declared.shape,
        &schemeless,
        &declared.config.identifier_facet,
    );
    let duplicates = duplicate::Duplicate::over(&declared.config.identifier_facet)
        .listing_former(declared.config.former_identifier_facet.as_deref());
    // The two rules that hold the identifier claim store. They read the index
    // the build already made rather than the corpus a second time, and the
    // store reaches them through the view, which is what puts it in the key.
    // See [`claim`].
    let claim_missing = claim::Missing::over(declared.shape, declared.taxonomy, &graph.index);
    let claim_stale = claim::Stale::over(
        &declared.config.identifier_facet,
        declared.shape,
        declared.taxonomy,
        &graph.index,
    );
    let voice = voice::Voice::over(declared.shape);
    let language = language::Language::over(declared.shape);
    let retired = retired::Retired::over(declared.shape);
    // The declared pattern sets, read here because the two checks move into
    // their instances below. See [`saturation`].
    let pattern_sets = (voice.pattern_sets(), retired.pattern_sets());
    let surface = surface::LocalPath::over(declared.shape);
    let commands = command::Undeclared::over(declared.shape);
    let source_form = source_form::SourceForm::over(declared.shape);
    let sections = sections::Sections::over(declared.shape);
    let placeholders = placeholder::Placeholder::over(declared.shape);
    // Whether a fragment names a heading of the document it points at, whether
    // that is the citing document or another one. Corpus-scoped for
    // [`link_path`]'s reason below, and because handing a document-scoped rule
    // the target documents would count each of them as checked by this rule.
    // See [`fragment`].
    let fragments = fragment::Fragments;
    // The path half of the same question, and it reads nothing of its own
    // either: the set of links that resolved to nothing is what the build
    // already produced and the report already prints. Corpus-scoped, because a
    // link is dead when no file stands at its path and that is not a fact about
    // the file that wrote it. See [`link_path`].
    // The store joins it for the patch alone: a link that a folder move killed
    // is rewritten where the claim store proves the move.
    let link_paths = link_path::Paths::over(
        declared.shape,
        declared.taxonomy,
        &graph.index,
        &graph.base,
        &graph.sites,
    );
    // A link whose text is an identifier and whose path reaches a document
    // that carries another. It compares two facts the bind already recorded,
    // and it is corpus-scoped for `link_path`'s reason: a renumbering of the
    // target changes no byte of the citing file. See [`link_identifier`].
    let link_identifiers = link_identifier::Identifiers;
    // A document whose prose names another document's identifier and that
    // declares no relation to it, over the relations the taxonomy declares for
    // the pair. Corpus-scoped for `link_identifier`'s reason, and because an
    // edge the named document writes silences it. See [`mention`].
    let mentioned = mention::Mentioned::over(declared.relations, declared.shape);
    // The one rule that declares `NEEDS_PRIOR`, and it carries no declaration:
    // the transition it reads is authoring and lifecycle's (docs/spec/authoring-and-lifecycle.md) act rather than a member of any
    // taxonomy. See [`promotion`].
    let promoted = promotion::Promoted;
    // The second, and this one carries a declaration: the machine it reads is
    // `regimes.lifecycle` of the resolved taxonomy. See [`transition`].
    let transitions = transition::Transition::over(declared.shape);
    // The state a document stands in, against the states the regime of its kind
    // names. Document-scoped rather than change-scoped, because the defect
    // survives in the document and a document authored at a wrong state made no
    // movement to read. See [`lifecycle_state`].
    let standing = lifecycle_state::StateAdmitted::over(declared.shape);
    // The third, and the only one about a document this corpus no longer
    // holds. Corpus-scoped because a deleted document has no census row to
    // instantiate over, and it declares the corpus-grained half of the prior
    // input. See [`retention`].
    let retention = retention::Retention::over(declared.taxonomy, declared.shape);
    // A file inside the governed scope that a change adds, or that a change
    // leaves with no governance edge. Corpus-scoped for the reason retention
    // is: a source file has no census row to instantiate over. See
    // [`scope_ratchet`].
    let ungoverned = scope_ratchet::Ungoverned::over(
        declared.relations,
        &declared.config.relations_facet,
        declared.taxonomy,
        declared.shape,
    );

    let digests = scope::Digests::of(census);
    // The stages of this function for `tools/measure/check-phases.sh`, which
    // cost nothing without the `phase-times` feature. See [`phase`].
    phase::mark("run.setup");
    let mut instances = scope::over_documents(&required, census, graph, ctx, cache);
    instances.extend(scope::over_documents(&values, census, graph, ctx, cache));
    instances.extend(scope::over_documents(&blank, census, graph, ctx, cache));
    instances.extend(scope::over_documents(
        &not_of_type,
        census,
        graph,
        ctx,
        cache,
    ));
    // Each of the two only where a control names it. See [`OPT_IN`].
    if declared.register.names(freshness::WINDOW) {
        instances.extend(scope::over_documents(
            &past_window,
            census,
            graph,
            ctx,
            cache,
        ));
    }
    if declared.register.names(freshness::FUTURE) {
        instances.extend(scope::over_documents(
            &in_the_future,
            census,
            graph,
            ctx,
            cache,
        ));
    }
    instances.extend(scope::over_documents(&closed, census, graph, ctx, cache));
    instances.extend(scope::over_documents(&pairing, census, graph, ctx, cache));
    instances.extend(scope::over_documents(
        &provenance,
        census,
        graph,
        ctx,
        cache,
    ));
    instances.extend(scope::over_documents(
        &owed_member,
        census,
        graph,
        ctx,
        cache,
    ));
    instances.extend(scope::over_documents(
        &at_initial,
        census,
        graph,
        ctx,
        cache,
    ));
    instances.extend(scope::over_documents(
        &identifiers,
        census,
        graph,
        ctx,
        cache,
    ));
    instances.extend(scope::over_documents(&placement, census, graph, ctx, cache));
    instances.extend(scope::over_documents(&bound, census, graph, ctx, cache));
    if declared.register.names(layout_held::RULE) {
        instances.extend(scope::over_documents(&held, census, graph, ctx, cache));
    }
    instances.extend(scope::over_documents(
        &outside_block,
        census,
        graph,
        ctx,
        cache,
    ));
    phase::mark("run.documents");
    // The first edge-scoped rule reads the revision of every `governs` target
    // for its cache key, so the bytes of every governed file are read here.
    instances.extend(scope::over_edges(
        &targets,
        census,
        graph,
        &digests,
        declared.observations,
        ctx,
        cache,
    ));
    instances.extend(scope::over_edges(
        &self_targets,
        census,
        graph,
        &digests,
        declared.observations,
        ctx,
        cache,
    ));
    instances.extend(scope::over_edges(
        &suspect,
        census,
        graph,
        &digests,
        declared.observations,
        ctx,
        cache,
    ));
    instances.extend(scope::over_edges(
        &body_changed,
        census,
        graph,
        &digests,
        declared.observations,
        ctx,
        cache,
    ));
    instances.extend(scope::over_edges(
        &reciprocity,
        census,
        graph,
        &digests,
        declared.observations,
        ctx,
        cache,
    ));
    instances.extend(scope::over_edges(
        &attribute_diverged,
        census,
        graph,
        &digests,
        declared.observations,
        ctx,
        cache,
    ));
    instances.extend(scope::over_edges(
        &endpoints,
        census,
        graph,
        &digests,
        declared.observations,
        ctx,
        cache,
    ));
    instances.extend(scope::over_edges(
        &dependency,
        census,
        graph,
        &digests,
        declared.observations,
        ctx,
        cache,
    ));
    instances.extend(scope::over_edges(
        &initial_dependency,
        census,
        graph,
        &digests,
        declared.observations,
        ctx,
        cache,
    ));
    instances.extend(scope::over_edges(
        &not_set_by_edge,
        census,
        graph,
        &digests,
        declared.observations,
        ctx,
        cache,
    ));
    instances.extend(scope::over_edges(
        &set_after_initial,
        census,
        graph,
        &digests,
        declared.observations,
        ctx,
        cache,
    ));
    instances.extend(scope::over_edges(
        &invalid_pair,
        census,
        graph,
        &digests,
        declared.observations,
        ctx,
        cache,
    ));
    instances.extend(scope::over_edges(
        &basis,
        census,
        graph,
        &digests,
        declared.observations,
        ctx,
        cache,
    ));
    instances.extend(scope::over_edges(
        &verified,
        census,
        graph,
        &digests,
        declared.observations,
        ctx,
        cache,
    ));
    phase::mark("run.edges");
    instances.extend(scope::over_neighbourhoods(
        &participation,
        census,
        graph,
        &digests,
        ctx,
        cache,
    ));
    instances.extend(scope::over_neighbourhoods(
        &evidence_absent,
        census,
        graph,
        &digests,
        ctx,
        cache,
    ));
    instances.extend(scope::over_neighbourhoods(
        &successor_absent,
        census,
        graph,
        &digests,
        ctx,
        cache,
    ));
    // The one corpus-scoped rule with a generation step. A taxonomy whose
    // setter relations all name one state can tell no document two, so the
    // instance is not built. See [`state_set_twice`].
    if set_twice.can_clash() {
        instances.extend(scope::over_corpus(
            &set_twice, census, graph, claims, ctx, cache,
        ));
    }
    instances.extend(scope::over_documents(
        &declarations,
        census,
        graph,
        ctx,
        cache,
    ));
    instances.extend(scope::over_documents(
        &identities,
        census,
        graph,
        ctx,
        cache,
    ));
    instances.extend(scope::over_corpus(
        &duplicates,
        census,
        graph,
        claims,
        ctx,
        cache,
    ));
    // A document whose discriminator names no kind, which no template of a
    // kind reaches. See [`discriminator`].
    instances.extend(scope::over_corpus(
        &discriminator::Discriminator,
        census,
        graph,
        claims,
        ctx,
        cache,
    ));
    // A file under the corpus root that no shelf claims, and only where a
    // control names the rule. See [`document_untyped`] and [`OPT_IN`].
    if declared.register.names(document_untyped::RULE) {
        instances.extend(scope::over_corpus(
            &document_untyped::DocumentUntyped,
            census,
            graph,
            claims,
            ctx,
            cache,
        ));
    }
    // A file a shelf claims that has no front matter, and only where a
    // control names the rule. See [`front_matter_missing`] and [`OPT_IN`].
    if declared.register.names(front_matter_missing::RULE) {
        instances.extend(scope::over_corpus(
            &front_matter_missing::FrontMatterMissing,
            census,
            graph,
            claims,
            ctx,
            cache,
        ));
    }
    // An entry under the corpus root that the census could not read and no
    // exclusion names, on for every corpus. See [`entry_unread`].
    instances.extend(scope::over_corpus(
        &entry_unread::EntryUnread,
        census,
        graph,
        claims,
        ctx,
        cache,
    ));
    // A marked file at a path no projection declaration can write, which every
    // other rule leaves to `generate --check`. No instance where the caller
    // computed no set. See [`generated_unclaimed`].
    instances.extend(scope::over_corpus(
        &generated_unclaimed::GeneratedUnclaimed,
        census,
        graph,
        claims,
        ctx,
        cache,
    ));
    instances.extend(scope::over_corpus(
        &claim_missing,
        census,
        graph,
        claims,
        ctx,
        cache,
    ));
    instances.extend(scope::over_corpus(
        &claim_stale,
        census,
        graph,
        claims,
        ctx,
        cache,
    ));
    instances.extend(scope::over_documents(&voice, census, graph, ctx, cache));
    instances.extend(scope::over_documents(&language, census, graph, ctx, cache));
    instances.extend(scope::over_documents(&retired, census, graph, ctx, cache));
    instances.extend(scope::over_documents(&surface, census, graph, ctx, cache));
    instances.extend(scope::over_documents(&commands, census, graph, ctx, cache));
    instances.extend(scope::over_documents(
        &source_form,
        census,
        graph,
        ctx,
        cache,
    ));
    // The paths a language regime lists outside the corpus root, and the three
    // rules HW-DR-0084 clause 5 gives them. No other registration here reaches
    // one: `over_outside_root` takes only a check that implements
    // `OutsideCheck`, and these three are the only ones that do.
    instances.extend(scope::over_outside_root(&language, census, cache));
    instances.extend(scope::over_outside_root(&retired, census, cache));
    instances.extend(scope::over_outside_root(&source_form, census, cache));
    instances.extend(scope::over_documents(&sections, census, graph, ctx, cache));
    instances.extend(scope::over_documents(
        &placeholders,
        census,
        graph,
        ctx,
        cache,
    ));
    instances.extend(scope::over_corpus(
        &fragments, census, graph, claims, ctx, cache,
    ));
    instances.extend(scope::over_corpus(
        &link_paths,
        census,
        graph,
        claims,
        ctx,
        cache,
    ));
    instances.extend(scope::over_corpus(
        &link_identifiers,
        census,
        graph,
        claims,
        ctx,
        cache,
    ));
    instances.extend(scope::over_corpus(
        &mentioned, census, graph, claims, ctx, cache,
    ));
    instances.extend(scope::over_documents(&promoted, census, graph, ctx, cache));
    instances.extend(scope::over_documents(
        &transitions,
        census,
        graph,
        ctx,
        cache,
    ));
    instances.extend(scope::over_documents(&standing, census, graph, ctx, cache));
    instances.extend(scope::over_corpus(
        &retention, census, graph, claims, ctx, cache,
    ));
    instances.extend(scope::over_corpus(
        &ungoverned,
        census,
        graph,
        claims,
        ctx,
        cache,
    ));

    phase::mark("run.others");
    let coverage = Coverage::of(census, &instances);

    let mut register = register::Projection::of(declared.register, declared.observations);

    // Read here, ahead of the findings list it feeds, rather than beside
    // `adoption::apply` below. `adoption::expired` needs it to contribute
    // findings of its own into the same list the register's two do, and that
    // list is stamped with an obligation and sorted before `apply` ever sees
    // it, so a finding `expired` invents there would never be stamped.
    let declared_payload = match declared.adoption {
        Some(block) => adoption::read(block, &RULES),
        None => adoption::Declared::default(),
    };

    let mut findings: Vec<Finding> = instances
        .iter()
        .flat_map(|instance| instance.findings().iter().cloned())
        .collect();
    findings.extend(coverage.findings());
    // The register's two findings and adoption's one are about the taxonomy
    // rather than about the corpus, and they enter here for the reason
    // coverage's does: none of the three rules creates an instance, so none
    // accounts anything against the census.
    findings.extend(register.findings(declared.source));
    findings.extend(adoption::expired(
        &declared_payload,
        declared.source,
        ctx.now(),
    ));
    // A path a language regime lists outside the corpus root that reads
    // nothing, as an error, for the reason adoption's enters here: it is about
    // the taxonomy read against the tree, and it creates no instance. Where no
    // tree stands beside the taxonomy, the governed-scope reading that
    // `relation.scope.unmatched` takes silences the unmatched half (#2117).
    findings.extend(outside_root::findings(
        census,
        declared.scope_coverage,
        declared.source,
    ));
    // A kind with no identifier scheme whose documents write no `id`, as one
    // error for the kind, for the same reason: the defect is the declaration,
    // and the count is over every document of the kind (#2352, HW-DR-0183).
    // The rest of the rule is document-scoped and ran above.
    findings.extend(identity::findings(
        &schemeless,
        census,
        &graph.index,
        &declared.config.identifier_facet,
        declared.source,
    ));
    // A digest pin the vendored bytes no longer hash to, as an error, for the
    // same reason: it is about the taxonomy's pin read against the tree.
    findings.extend(pin::findings(declared.pin));
    // A lock its sources no longer resolve to, as an error, for the same
    // reason: it is about the lock read against the tree (#1975).
    findings.extend(lock_stale::findings(declared.lock_stale));
    // An overlay file that the declaration does not name, as a warning, for
    // the same reason: it is about the declaration read against the tree
    // (#2759).
    findings.extend(overlay_unread::findings(declared.lock_stale));
    // A shelf of the overlay outside every corpus root, as a warning, for the
    // same reason: it is about the overlay read against the roots (#2818).
    findings.extend(shelf_unread::findings(declared.lock_stale));
    // An agent rule file past its projection's budget, as a warning, for the
    // same reason: it is about a projection read against the corpus (#2090).
    findings.extend(agent_budget::findings(
        declared.agent_budgets,
        declared.source,
    ));
    // A governed scope pattern that matches no entry of the tree, as an
    // error, for the same reason: it is about the taxonomy read against the
    // tree, and `taxonomy validate` refuses the same pattern (#2099).
    findings.extend(scope_unmatched::findings(
        declared.scope_coverage,
        declared.source,
    ));
    // A file inside a citation scope that cites a minted identifier whose
    // document declares no edge onto it, as a warning, for the same reason:
    // the verdict depends on the bytes of files outside the corpus, which no
    // read set holds, so the rule creates no instance and is never cached
    // (#2023, HW-DR-0122).
    findings.extend(citation::findings(
        graph,
        declared.relations,
        declared.shape,
    ));
    // A part of a governed scope that no governance edge reaches, as it
    // stands, as a warning, and only where a control names the rule, for the
    // same reason: it reads files outside the corpus (#2460, HW-DR-0175). See
    // [`OPT_IN`].
    if declared.register.names(scope_unreached::RULE) {
        findings.extend(scope_unreached::findings(
            graph,
            declared.relations,
            declared.shape,
        ));
    }
    // A pinned corpus export that did not read, as an error that names the
    // pin, for the same reason: distribution and federation (docs/spec/distribution-and-federation.md) owes the finding whether or not an
    // anchor reaches the export.
    findings.extend(harvest::findings(declared.harvests));
    // A live entry of the same block, on the same terms (HW-DR-0127). This
    // call is the one place a sibling corpus is loaded and its named export
    // derived, so a verb that runs no check derives nothing.
    let live = harvest_live::read(declared.harvests, &graph.edges);
    findings.extend(live.findings);
    // Every corpus of the repository, read against this one, on the same
    // terms (HW-DR-0127). The caller did the search, and a context that holds
    // none is a corpus the search does not list, which compares nothing.
    let mut repository = corpora::read(ctx.corpora());
    findings.extend(std::mem::take(&mut repository.findings));
    // A pinned export, on the same terms (#2221): the schemes it states are
    // compared with this corpus's own, with every other pin's and with every
    // live sibling's. This half asks git nothing, so a tier in a repository
    // of its own compares its pins too. A pin that states no schemes is an
    // error of its own, because nothing compared it.
    findings.extend(harvest::unstated(declared.harvests));
    let own: Vec<corpora::Scheme> = declared
        .shape
        .identifier_schemes
        .iter()
        .map(|scheme| corpora::Scheme {
            name: scheme.name.clone(),
            pattern: scheme.pattern.clone(),
            namespace: scheme.namespace.clone(),
        })
        .collect();
    let (clashes, pairs) = corpora::pinned(ctx.corpora(), &own, declared.harvests);
    findings.extend(clashes);
    repository.pairs.extend(pairs);
    // A committed imports snapshot that binds nothing, on the same terms: Q19
    // makes the snapshot a pin, and a pin no anchor names is still owed one.
    findings.extend(import_pin::findings(declared.imports));

    // The obligation is stamped here rather than written into each rule,
    // because the binding is data. A rule states its id, a control names that
    // id and the obligations it discharges, and one place reads the two
    // together. See [`register`] for why that place is not the check.
    // The heading lists `link.fragment.unresolved` compares against, built once
    // more here because a cached run never reaches the rule's own copy.
    let anchors = fragment::Anchors::of(census, &graph.sites);
    let served: Vec<Serves> = registry()
        .into_iter()
        .map(|(rule, scope, version, exportable_as)| Serves {
            rule,
            scope,
            version,
            obligation: declared.register.bound(rule),
            exportable_as,
            compared: match rule {
                link_identifier::RULE => Some(graph.identifier_link_count()),
                fragment::RULE => Some(fragment::compared(&graph.links, &anchors)),
                _ => None,
            },
        })
        .collect();
    for finding in &mut findings {
        finding.obligation = match served.iter().find(|served| served.rule == finding.rule) {
            Some(Serves {
                obligation: Bound::To(obligation),
                ..
            }) => Some(obligation.clone()),
            _ => None,
        };
    }

    // The filter is here, after every instance has an outcome and after the
    // obligation is stamped. So a cache holds what a check decided, an
    // inventory holds what a reader did not see, and the two cannot drift
    // ([`suppression`]).
    // The adoption payload runs first, which is the precedence the assurance model (docs/spec/assurance-model.md) fixes:
    // waiver, then migration-pending, then suppression. A finding a task holds
    // never reaches a directive, so the two inventories partition by the order
    // of these two calls rather than by a rule checked afterwards.
    // `declared_payload` was read above, ahead of the findings list, so that
    // `adoption::expired` could contribute to it. It moves in by value here,
    // unchanged in shape.
    // A region a projection fills is a copy of documents this run checks on
    // their own, so a finding on its lines is the source's finding a second
    // time and is dropped here, before every count, as a generated file's
    // would be (HW-DR-0181). `--fix` applies the patches of what survives,
    // so it writes nothing inside the region either.
    let regions = suppression::region_lines(census, ctx.regions());
    findings.retain(|finding| {
        regions
            .get(&finding.path)
            .is_none_or(|lines| !lines.iter().any(|range| range.contains(&finding.line)))
    });
    // Before both filters, because a suppressed finding still shows that its
    // pattern is live, and a count taken after them would undercount (#1492).
    let saturation = saturation::Saturation::project(pattern_sets.0, pattern_sets.1, &findings);
    let (findings, adoption) =
        adoption::apply(finding::sorted(findings), declared_payload, ctx.now());

    let (mut declared_suppressions, mut refused) = suppression::declared(census, &RULES, &regions);
    // The exceptions of the repository file, after every directive, so the
    // inventory lists them beside the directives and a check never reads one.
    let (entries, unread) = suppression::repository(
        ctx.corpora()
            .map(corpora::Found::allowed)
            .unwrap_or_default(),
        &RULES,
    );
    declared_suppressions.extend(entries);
    refused.extend(unread);
    let (findings, suppressions) = suppression::apply_between(
        findings,
        declared_suppressions,
        refused,
        ctx.now(),
        &repository.pairs,
    );

    // After both filters, because what escaped is what a reader of the findings
    // list did not see there, and the two inventories are where that is
    // recorded. They are counted apart so that the partition is checkable.
    register.escaped_from(declared.register, &suppressions);
    register.pending_from(declared.register, &adoption);

    // Every rule as this run served it, which is where a read set takes the
    // edition and the clock declaration from. Both come off the trait, so
    // neither is a second fact beside the scope ([`scope`]).
    let rules: Vec<Rule> = served
        .iter()
        .map(|served| Rule {
            name: served.rule,
            version: served.version,
            needs_clock: served.scope.needs_clock(),
            needs_prior: served.scope.needs_prior(),
        })
        .collect();
    let mut read_set = ReadSet::of(declared.lock, ctx.now(), &rules, &instances);
    // Every allowance this run read that holds through a date. The runner
    // applied each date above, after the cache, so no instance and no key
    // carries one, and a gate can only hold a later day against what is
    // written here. A lapsed one and an unused one are listed with the rest.
    // A refused one has no date this engine could read, so it is in neither
    // inventory's list and is not here.
    read_set
        .expiries
        .extend(adoption.tasks.iter().map(|task| readset::Expiry {
            until: task.until,
            allowance: readset::Allowance::Adoption {
                task: task.id.clone(),
            },
        }));
    read_set.expiries.extend(
        suppressions
            .suppressions
            .iter()
            .map(|held| readset::Expiry {
                until: held.until,
                allowance: match &held.between {
                    Some(between) => readset::Allowance::Allow {
                        rule: held.rule.clone(),
                        between: between.clone(),
                    },
                    None => readset::Allowance::Suppression {
                        rule: held.rule.clone(),
                        path: held.path.clone(),
                        line: held.line,
                    },
                },
            }),
    );
    // The observation snapshot belongs to no instance, so the union above
    // never sees it: `register::Projection::of` reads it directly, at
    // `Grain::Taxonomy`, outside every per-document `reads` list. Added here
    // on the same terms `crate::claim::STORE` is, so `headwater gate` catches
    // an edit to it between the tree this run read and the tree a later gate
    // reads: see `observation::Observations::read_set_digest`.
    if let Some(digest) = declared.observations.read_set_digest() {
        if let Err(at) = read_set
            .inputs
            .binary_search_by(|known| known.path.as_str().cmp(observation::PATH))
        {
            read_set
                .inputs
                .insert(at, Input::new(observation::PATH, digest));
        }
    }
    // The pin and every vendored member `pin::findings` hashed, on the same
    // terms: they belong to no instance, and a gate over a later tree has to
    // see a hand edit to either.
    // Each pinned export, on the same terms, so a gate sees one move.
    let harvested = declared
        .harvests
        .iter()
        .filter(|harvest| harvest.live.is_none())
        .map(harvest::Harvest::input)
        // Each live entry, with no digest, so a gate never carries a verdict
        // across a sibling it cannot read again. See [`harvest_live`].
        .chain(live.inputs)
        // The lock of each other corpus of the repository, the repository
        // file and the set of found paths, each with a digest, so a gate sees
        // a sibling move and a corpus appear. See [`corpora`].
        .chain(repository.inputs);
    // Each file of each imports snapshot, on the same terms.
    let imported = declared.imports.iter().flat_map(import_pin::Import::inputs);
    for input in declared
        .pin
        .map(pin::Pin::inputs)
        .unwrap_or_default()
        .into_iter()
        .chain(
            declared
                .lock_stale
                .map(lock_stale::Stale::inputs)
                .unwrap_or_default(),
        )
        // The package manifest the register's provenance read, so a gate
        // sees a `requires_engine` edit that no pin covers (#2228).
        .chain(
            declared
                .register
                .provenance
                .as_ref()
                .map(register::Provenance::inputs)
                .unwrap_or_default(),
        )
        .chain(harvested)
        .chain(imported)
    {
        if let Err(at) = read_set
            .inputs
            .binary_search_by(|known| known.path.as_str().cmp(input.path.as_str()))
        {
            read_set.inputs.insert(at, input);
        }
    }

    // What the change carried, and what the one rule that reads it made of it.
    // The promotion count is derived from the findings rather than counted
    // beside them, so the line and the findings under it cannot disagree.
    let change = ctx.change().map(|change| Scoped {
        named: change.named(),
        unmatched: change.unmatched().into_iter().map(str::to_string).collect(),
        outside: change.outside().into_iter().map(str::to_string).collect(),
        unstated: change
            .verified_pairs()
            .filter(|(document, target)| {
                !graph
                    .edges
                    .iter()
                    .any(|edge| scope::names_edge(edge, document, target))
            })
            .map(|(document, target)| (document.to_string(), target.to_string()))
            .collect(),
        promotions: findings
            .iter()
            .filter(|finding| finding.rule == promotion::RULE)
            .count(),
    });

    let classes = spare::classify(&findings, graph, ctx.change(), ctx.base());
    let existing = existing::Stood::classify(&findings, &cache.take_existing(), ctx.change());
    let mut run = Run {
        instances,
        coverage,
        findings,
        adoption,
        suppressions,
        served,
        read_set,
        register,
        verifications: verification::Block::of(
            declared.relations,
            census,
            graph,
            declared.observations,
        ),
        change,
        filter: None,
        scope_notice: declared
            .scope_coverage
            .and_then(headwater_graph::scope::Coverage::notice),
        classes,
        existing,
        saturation,
        cache: cache.report(),
    };
    // A closed pair at a path the census does not hold, beside a finding of
    // its rule that fails a strict run and that no task holds, is named as a
    // likely move (#2458). After the run is whole, because only the run knows
    // which findings fail it.
    let standing: std::collections::BTreeSet<&str> =
        census.rows.iter().map(|row| row.path.as_str()).collect();
    run.adoption.moved = adoption::moves(
        &run.adoption,
        &run.findings,
        |finding| run.fails_strict_on(finding),
        |path| standing.contains(path),
    );
    phase::mark("run.findings");
    run
}

/// What one run's change carried, for the report that states its own inputs.
///
/// A full-corpus run has none of this, and the absence is the statement: [the check layer](../../../../docs/spec/check-layer.md)
/// makes the prior version available only in change-scoped evaluation, and
/// coverage already reports every instance that skipped for want of one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Scoped {
    /// The documents the change named, and what became of each.
    pub named: change::Named,
    /// The paths the change named that this corpus holds no row at, in path
    /// order. Nothing is checked over one, so the report is the only place one
    /// is ever seen. A path outside the corpus root is in [`Scoped::outside`].
    pub unmatched: Vec<String>,
    /// The paths the change named outside the corpus root, as the manifest
    /// wrote them from the git top level, in path order and once each. No
    /// rule read one. Apart from [`Scoped::unmatched`], because one can spell
    /// like a corpus path (#2112).
    pub outside: Vec<String>,
    /// The `(document, target)` pairs a `verified\t<document>\t<target>` line
    /// names where no edge that `<document>` declares reaches `<target>`, in
    /// the order the change holds them. Such a line states the re-reading of
    /// an edge that does not exist, so nothing is stamped over it, and this
    /// list is the only report of that (#1631). A pair whose document no row
    /// holds is here too, and its document is in [`Scoped::unmatched`] as
    /// well.
    pub unstated: Vec<(String, String)>,
    /// Warrants that moved from `asserted` to `accepted` in this change.
    ///
    /// The count [authoring and lifecycle](../../../../docs/spec/authoring-and-lifecycle.md#promotion-is-one-human-one-document-one-diff)
    /// asks for, and the one reading that a standing population cannot give: a
    /// bulk stamp lowers the `asserted` count exactly as the same number of
    /// real acceptances would, and it raises this one all at once.
    pub promotions: usize,
}

impl Scoped {
    /// The block a report opens with when a run read a change.
    ///
    /// The change does not narrow the run (`docs/interfaces/headwater-check.md`,
    /// the `--change` row), so the block says the findings are over the whole
    /// corpus, as the Markdown paragraph does.
    pub fn render(&self) -> String {
        use std::fmt::Write;
        let mut out = String::new();
        let _ = writeln!(
            out,
            "a change was read: {} documents named, {} added, {} with a prior version this run \
             read",
            self.named.documents, self.named.added, self.named.carried
        );
        let _ = writeln!(
            out,
            "  the findings are over the whole corpus, as in a run that names no change"
        );
        if self.named.unreadable > 0 {
            let _ = writeln!(
                out,
                "  {:5} prior versions did not read, and every instance over one is skipped with \
                 its reason rather than passed",
                self.named.unreadable
            );
        }
        // The second number is the class the three above do not hold, so a
        // reader can add the classes to the documents named (#1398). The line
        // counts the documents a `verified` line names, and a pair that names
        // no edge counts its document as well, so the line says that and the
        // list below names each such pair. Before #1674 it read "stated as
        // re-read", which such a pair does not state of anything.
        if self.named.verified > 0 {
            let _ = writeln!(
                out,
                "  {:5} named by a `verified` line, whether or not the line names an edge, {} of \
                 them by that line alone",
                self.named.verified, self.named.verified_alone
            );
        }
        // Above the count, because it is the line that says the count is over
        // fewer documents than the caller named. A path that reached no row is
        // checked by nothing, so no skipped instance carries it and this is the
        // only report of one.
        if !self.unmatched.is_empty() {
            let _ = writeln!(
                out,
                "  {:5} named no row of this corpus, so nothing was checked over them:",
                self.unmatched.len()
            );
            // A manifest is a file somebody wrote, so each path it names is
            // written as visible text (#1970).
            for path in &self.unmatched {
                let _ = writeln!(out, "        {}", paint::visible(path));
            }
        }
        // A path outside the root is written from the git top level, and it
        // can spell like a corpus path above, so it has a block of its own
        // that names its base (#2112).
        if !self.outside.is_empty() {
            let _ = writeln!(
                out,
                "  {:5} outside the corpus root, as the manifest wrote them from the git top \
                 level, so no rule read them:",
                self.outside.len()
            );
            for path in &self.outside {
                let _ = writeln!(out, "        {}", paint::visible(path));
            }
        }
        // A `verified` pair that names no edge stamps nothing, and nothing
        // else in the report says so, so each pair is listed whole (#1631).
        if !self.unstated.is_empty() {
            let _ = writeln!(
                out,
                "  {:5} `verified` lines named no edge of their document, so nothing was stamped \
                 over them:",
                self.unstated.len()
            );
            for (document, target) in &self.unstated {
                let _ = writeln!(
                    out,
                    "        {} -> {}",
                    paint::visible(document),
                    paint::visible(target)
                );
            }
        }
        let _ = writeln!(
            out,
            "  {:5} promoted from `{}` to `{}`. Nothing declares how many promotions in one \
             change is too many",
            self.promotions,
            promotion::FROM,
            promotion::TO
        );
        out
    }
}

/// How much of a run to write out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Detail {
    /// Every instance, whatever it found. Right for a fixture tree, where each
    /// one is the point.
    EveryInstance,
    /// The totals, and every finding.
    Findings,
    /// The totals and every finding, without the scope of each rule.
    ///
    /// The report a person reads by default (#1990). The scope block is one
    /// line pair per rule, 114 lines over a corpus of a few documents, and it
    /// says what a rule could read rather than what it found. A reader who
    /// wants it asks for it with `headwater check --verbose`, which renders
    /// [`Detail::Findings`].
    Brief,
    /// The totals alone: coverage, the instances each rule created, and what
    /// each rule serves. No finding, and no count of findings.
    ///
    /// Right for a recorded run over a corpus of *prose*, and wrong for a
    /// fixture tree. A finding of a Document-origin rule is a function of a
    /// sentence, and a sentence changes on most commits: a file that records
    /// them is a file that is re-blessed rather than read. What a regression
    /// moves is above this line — the denominator, the instance count per rule,
    /// and the obligation each rule reaches — and none of that moves when an
    /// author rewrites a paragraph.
    Totals,
}

impl Run {
    /// Whether any live finding is an error. One of the two reasons
    /// [`Run::fails_strict`] reads, and not the whole of it.
    pub fn has_errors(&self) -> bool {
        self.findings
            .iter()
            .any(|finding| finding.severity == Severity::Error)
    }

    /// The `posture: blocking` control that discharges `finding`'s rule, and
    /// `None` where every control that names the rule is advisory or none does.
    ///
    /// [The check layer](../../../../docs/spec/check-layer.md): severity is the check's, and posture is the control's. The
    /// posture is read from the register this run carries, which the lock
    /// decides, so a promotion is a change to configuration alone and no check
    /// or cache key moves with it (owner ruling on #2015, 2026-11-22). Where
    /// more than one blocking control names the rule, the first in declaration
    /// order is the one a report names.
    ///
    /// A blocking control that declares `spares: [white_space]` passes over a
    /// finding whose change touched white space alone and whose prior bytes
    /// rebuild the recorded stamp, and the next blocking control that names
    /// the rule is read instead. The finding stays live at its own severity
    /// and is reported (#2100). See [`Run::spared_by`].
    ///
    /// A blocking control that declares `spares: [{leading_white_space:
    /// [<pattern>, ...]}]` passes over such a finding where the touched files
    /// also changed their indentation, on the same terms, but only where one
    /// of its patterns matches every such file. A re-indent at a path no
    /// pattern names still blocks (#2278). The two spares combine file by
    /// file: each touched file must be spared by one of them.
    ///
    /// A blocking control that declares `spares: [existing]` passes over a
    /// finding that stood before the change, on the same terms (#2103). See
    /// [`existing`].
    pub fn blocked_by(&self, finding: &Finding) -> Option<&str> {
        let classified = self.class_of(finding);
        let stood = self.existing.stood(finding);
        self.blocking_controls(finding.rule)
            .find(|control| {
                !classified.is_some_and(|classified| spares_change(control, classified))
                    && !(stood && control.spares.contains(&register::Spare::Existing))
            })
            .map(|control| control.id.as_str())
    }

    /// The blocking control that would have stopped a strict run on `finding`
    /// and spares it, where no other blocking control names its rule, and
    /// `None` otherwise (#2100).
    pub fn spared_by(&self, finding: &Finding) -> Option<&str> {
        match self.blocked_by(finding) {
            Some(_) => None,
            None => self
                .blocking_controls(finding.rule)
                .next()
                .map(|control| control.id.as_str()),
        }
    }

    /// What the change did to the files `finding`'s edge reaches, where it is
    /// a suspect finding on a `source-tree` edge of a change-scoped run.
    pub fn class_of(&self, finding: &Finding) -> Option<&spare::Classified> {
        self.classes
            .iter()
            .find(|classified| classified.of(finding))
    }

    /// Every `posture: blocking` control that discharges `rule`, in
    /// declaration order.
    fn blocking_controls(&self, rule: &'static str) -> impl Iterator<Item = &register::Health> {
        self.register.controls.iter().filter(move |control| {
            control.posture == Some(register::Posture::Blocking)
                && matches!(&control.mechanism, register::Mechanism::Rule(named) if named == rule)
        })
    }

    /// Every live finding a blocking control discharges, with that control.
    ///
    /// Live alone: a finding the adoption block holds or a directive hides is
    /// not in [`Run::findings`], so the ratchet holds a blocking finding the
    /// same way it holds an error.
    pub fn blocking(&self) -> Vec<(&Finding, &str)> {
        self.findings
            .iter()
            .filter_map(|finding| self.blocked_by(finding).map(|control| (finding, control)))
            .collect()
    }

    /// Whether a `--strict` invocation fails on this run: a live finding is an
    /// error, or a live finding of any severity is one a blocking control
    /// discharges.
    pub fn fails_strict(&self) -> bool {
        self.findings
            .iter()
            .any(|finding| self.fails_strict_on(finding))
    }

    /// Whether `finding`, were it live, would fail a `--strict` invocation on
    /// its own: it is an error, or a blocking control discharges it.
    ///
    /// The per-finding form of [`Run::fails_strict`], which reads it, so the
    /// two cannot drift apart. `headwater infer` reads it to propose as debt
    /// only the findings that would fail a strict run. A warning gates nothing,
    /// so parking one would only hide it (#1989).
    pub fn fails_strict_on(&self, finding: &Finding) -> bool {
        finding.severity == Severity::Error || self.blocked_by(finding).is_some()
    }

    /// Findings per severity, in severity order, so that two reports line up.
    pub fn counts(&self) -> Vec<(Severity, usize)> {
        [Severity::Error, Severity::Warn, Severity::Info]
            .into_iter()
            .map(|severity| {
                (
                    severity,
                    self.findings
                        .iter()
                        .filter(|finding| finding.severity == severity)
                        .count(),
                )
            })
            .collect()
    }

    /// Instances per rule, in the order [`RULES`] lists them.
    pub fn per_rule(&self) -> Vec<(&'static str, usize)> {
        RULES
            .iter()
            .map(|rule| {
                (
                    *rule,
                    self.instances
                        .iter()
                        .filter(|instance| instance.rule == *rule)
                        .count(),
                )
            })
            .collect()
    }

    /// The run as text.
    ///
    /// Coverage comes first and it accounts for every file, whatever `detail`
    /// then prints. Same order and same argument as the census and the graph: a
    /// reader who checks nothing else still sees the denominator, and "no
    /// findings across 36 of 36" and "no findings across 30 of 36" are not the
    /// same result.
    ///
    /// `mode` is the color decision the caller already made, threaded down to
    /// every [`Finding::render`] the same way. See `crate::paint`'s module
    /// comment for why this function reads no stream itself.
    pub fn render(&self, detail: Detail, mode: crate::paint::ColorMode) -> String {
        use std::fmt::Write;
        let mut out = String::new();
        // The change first, because it is the input that decides which
        // instances reached a verdict at all, and coverage below counts the
        // ones that did not.
        if let Some(change) = &self.change {
            out.push_str(&change.render());
        }
        // The filter beside the change, for the same reason: it is an input,
        // and a reader of a narrowed report learns here what it held back
        // (#2101).
        if let Some(filter) = &self.filter {
            out.push_str(&filter.render());
        }
        out.push_str(&self.coverage.render());
        // The governed scope that was not counted, beside coverage for its
        // reason: it says what this run did not read (#2099).
        if let Some(notice) = &self.scope_notice {
            let _ = writeln!(out, "{notice}");
        }
        // A run without a change that a control spares `existing` in blocks
        // no finding of that rule, and says why (#2103).
        if let Some(notice) = self.existing.notice() {
            let _ = writeln!(out, "{notice}");
        }
        // Distribution and federation (docs/spec/distribution-and-federation.md) puts the count of open pairs "beside coverage", and the assurance model (docs/spec/assurance-model.md)
        // says what it adds there: a payload that never shrinks is visible from
        // the second run rather than at its expiry.
        out.push_str(&self.adoption.render(mode));
        // The check layer (docs/spec/check-layer.md) puts the read set here, "beside its coverage numbers". The
        // size is beside them and the union is an artifact of its own, because
        // a hash of every document is a thing a gate reads and a thing a
        // recorded report would re-bless on every edit to a paragraph.
        let _ = writeln!(out, "{}", self.read_set.summary());
        for (rule, count) in self.per_rule() {
            if count > 0 {
                let _ = writeln!(out, "  {count:5} instances of {rule}");
            }
        }

        // The assurance model (docs/spec/assurance-model.md) puts the suppression inventory in the coverage report, and
        // this is it. It is above the rule list rather than below the findings
        // for the reason coverage is above everything: a reader who stops here
        // has read what this run did not report as well as what it did.
        out.push_str(&self.suppressions.render());

        // What each rule sees. The check layer (docs/spec/check-layer.md) asks that the count of the barriers be a
        // number a reader can read, rather than a property discovered under
        // load, and this is that number written out per rule.
        //
        // What each rule *serves* used to be here too, one line under the
        // scope. It is in the register below now, from the obligation's side,
        // with the disposition and the control beside it. Two printings of one
        // binding is what the assurance model (docs/spec/assurance-model.md) rules against in the declarations, and a
        // report is no different.
        //
        // `Detail::Brief` leaves the whole block out, the per-rule count of
        // links compared with it (#1990).
        if detail != Detail::Brief {
            let _ = writeln!(
                out,
                "{}",
                crate::paint::paint(
                    crate::paint::Role::Heading,
                    "rules, and for each the scope that binds it",
                    mode
                )
            );
            for served in &self.served {
                let _ = writeln!(out, "  {}\n    {}", served.rule, served.scope.render());
                // The denominator of a rule that is silent over a clean corpus, so
                // a reader can tell "compared 1019 and all agree" from "compared
                // nothing". The finding count is the rule's share of the run's
                // own total below, and the totals print no count of findings, so
                // they print the denominator alone (#1347).
                //
                // The line never ends in `<n> findings`. Scripts read the run's
                // total as the first line of that shape, and a per-rule line that
                // matched it came before the total and turned their tallies to 0.
                // Each of the two rules reports at most one finding per link, so
                // "of them with a finding" counts findings and links alike.
                if let Some(compared) = served.compared {
                    match detail {
                        Detail::Totals => {
                            let _ = writeln!(out, "    {compared} links compared");
                        }
                        _ => {
                            let reported = self
                                .findings
                                .iter()
                                .filter(|finding| finding.rule == served.rule)
                                .count();
                            let _ = writeln!(
                                out,
                                "    {compared} links compared, {reported} of them with a finding"
                            );
                        }
                    }
                }
            }
        }

        // The assurance model (docs/spec/assurance-model.md) makes the register a projection of the two declarations, and
        // the coverage report — "what fraction of obligations are verified, by
        // severity, with the gap list" — generated from it. This is that.
        out.push_str(&self.register.render());
        // Beside the register for its reason: a run that only counted the
        // verifications could not show which were observed and which were
        // only declared (#937).
        out.push_str(&self.verifications.render());
        // What each lexical pattern set produced, beside the register for its
        // reason: a zero there is a clean corpus or a dead set, and this says
        // which. A count of findings, so the totals leave it out (#1492).
        if detail != Detail::Totals {
            out.push_str(&self.saturation.render());
        }

        if detail != Detail::Totals {
            let _ = writeln!(out, "{} findings", self.findings.len());
            for (severity, count) in self.counts() {
                if count > 0 {
                    let _ = writeln!(
                        out,
                        "  {count:5} {}",
                        crate::paint::severity_word(severity, mode)
                    );
                }
            }
            // What the adoption block holds out of the total above, by
            // severity, so a run whose debt is parked does not read as clean
            // (#1989). Beside the total, because that is where a reader looks.
            //
            // The line never ends in `findings`: scripts read the first line of
            // that shape as the run's total. And it carries no rule name, so the
            // census audit does not read it as a record of a finding.
            if let Some(held) = self.adoption.held_by_severity() {
                let _ = writeln!(out, "  {held}");
            }
        }

        if detail == Detail::EveryInstance {
            out.push_str("\ninstances\n");
            for instance in &self.instances {
                let _ = writeln!(
                    out,
                    "  {} {}\n    {}",
                    instance.rule,
                    instance.paths().join(" + "),
                    match &instance.outcome {
                        Outcome::Passed => "passed".to_string(),
                        Outcome::Failed(_) => "failed".to_string(),
                        Outcome::Skipped(reason) => format!("skipped: {reason}"),
                    }
                );
            }
        }

        if !self.findings.is_empty() && detail != Detail::Totals {
            out.push('\n');
            for finding in &self.findings {
                out.push_str(&finding.render(mode));
            }
        }
        out
    }
}
