// SPDX-License-Identifier: Apache-2.0
//! Scope: what one check may read, carried by the type it receives.
//!
//! [The check layer](../../../../docs/spec/check-layer.md#scope--the-declaration-everything-else-rests-on)
//! states what the declaration buys: "the view exposes *only* what the scope
//! declared. A `Document`-scoped check physically cannot read a sibling." It
//! states the cost of the alternative too. A scope that nothing enforces "would
//! silently corrupt every cache key derived from it", so [the check layer](../../../../docs/spec/check-layer.md) lists scope
//! enforcement as a
//! [correctness root](../../../../docs/spec/check-layer.md#the-correctness-roots).
//!
//! # The declaration is a type, and this module is where that holds
//!
//! [The check layer](../../../../docs/spec/check-layer.md#the-declaration-is-a-type-not-a-returned-value)
//! rules out a `scope()` method: "a scope that a check *returns* is a second
//! fact beside the argument it receives. Nothing connects them, so a check can
//! declare `Document` and still be handed a view that reads the corpus."
//!
//! One trait per scope removes the second fact. Three properties of this module
//! enforce it:
//!
//! 1. **A view has private fields, and only this module builds one.** A check
//!    cannot widen the view it was handed, and it cannot construct a wider one.
//! 2. **[`Scope`] has private fields and no public constructor.** A check
//!    cannot mint a scope. The engine derives the reported scope from the
//!    trait, in [`document_scope`], [`edge_scope`], [`neighbourhood_scope`] and
//!    [`corpus_scope`], and each one reads only its own trait.
//! 3. **The view owns the read set, and the check never does.** An instance
//!    records what the view carried, so a check cannot under-report what it
//!    read. [The check layer](../../../../docs/spec/check-layer.md) uses that set for two things: the cache key, and the read
//!    set that keeps a verdict honest under merge. Each read carries the census
//!    digest of the file. A key over a path alone would survive every edit to
//!    the document it names.
//!
//! # The failing fixture is a program that must not compile
//!
//! [The check layer](../../../../docs/spec/check-layer.md) asks each correctness root for a fixture that fails. Where the
//! enforcement is a type, that fixture is a program the compiler refuses: a
//! `compile_fail` doctest. Stable rustdoc does not check the error code, so a
//! block that fails for another reason, such as a missing import, also passes.
//! So each block below has a compiling twin, and the two differ only in the
//! forbidden line (HW-OBL-0079).
//!
//! A document-scoped check that reads the corpus does not compile, because
//! [`DocumentView`] has no corpus accessor. [`CorpusView::edges`] is one that
//! a wider view has:
//!
//! ```compile_fail
//! use headwater_check::{DocumentCheck, DocumentView, Outcome};
//! struct Sibling;
//! impl DocumentCheck for Sibling {
//!     const RULE: &'static str = "example.sibling.read";
//!     const VERSION: u32 = 1;
//!     fn evaluate(&self, view: &DocumentView<'_>) -> Outcome {
//!         let _ = view.edges();
//!         Outcome::Passed
//!     }
//! }
//! ```
//!
//! Its twin reads the document's own path, and compiles:
//!
//! ```
//! use headwater_check::{DocumentCheck, DocumentView, Outcome};
//! struct Sibling;
//! impl DocumentCheck for Sibling {
//!     const RULE: &'static str = "example.sibling.read";
//!     const VERSION: u32 = 1;
//!     fn evaluate(&self, view: &DocumentView<'_>) -> Outcome {
//!         let _ = view.path();
//!         Outcome::Passed
//!     }
//! }
//! ```
//!
//! Code outside this crate that mints a wider [`Scope`] does not compile,
//! because its fields are private:
//!
//! ```compile_fail
//! use headwater_check::scope::document_scope;
//! use headwater_check::{DocumentCheck, DocumentView, Grain, Outcome, Scope};
//! struct Own;
//! impl DocumentCheck for Own {
//!     const RULE: &'static str = "example.scope.minted";
//!     const VERSION: u32 = 1;
//!     fn evaluate(&self, _: &DocumentView<'_>) -> Outcome {
//!         Outcome::Passed
//!     }
//! }
//! let scope: Scope = Scope { grain: Grain::Corpus, ..document_scope::<Own>() };
//! assert_eq!(scope, document_scope::<Own>());
//! ```
//!
//! Its twin takes the scope that the engine derives from the trait, and
//! compiles:
//!
//! ```
//! use headwater_check::scope::document_scope;
//! use headwater_check::{DocumentCheck, DocumentView, Grain, Outcome, Scope};
//! struct Own;
//! impl DocumentCheck for Own {
//!     const RULE: &'static str = "example.scope.minted";
//!     const VERSION: u32 = 1;
//!     fn evaluate(&self, _: &DocumentView<'_>) -> Outcome {
//!         Outcome::Passed
//!     }
//! }
//! let scope: Scope = document_scope::<Own>();
//! assert_eq!(scope, document_scope::<Own>());
//! ```
//!
//! # What a check still declares, and what it cannot
//!
//! The grain comes from the trait. `NEEDS_BODY`, `NEEDS_PHASE_A` and
//! `NEEDS_CLOCK` stay declarations, because each states an input the check
//! needs and none of them claims a grain. One rule enforces all three: a view
//! returns nothing to a check that did not declare the input.
//!
//! `NEEDS_PHASE_A` is the third of them and the newest.
//! [`headwater_graph::Trouble`] is what the graph build could not make of one
//! document, and a rule that reports a phase-A defect has to read it. It
//! arrives **on the view**, restricted to the one document the instance is
//! over, rather than on the check. A check that held the whole report could
//! look a sibling's path up as easily as its own, and that is the widening this
//! module makes impossible.
//!
//! `VERSION` is the other declaration, and it is the one component of a cache
//! key that no input supplies. It says which edition of a rule reached a
//! verdict, so a change to what a rule decides invalidates the entries the
//! earlier edition wrote. Nothing derives it: two editions of a rule read the
//! same documents and the same lock, and they differ only in code. So an author
//! raises it by hand.
//!
//! `tests/editions.rs` catches an author who forgets, where a recorded corpus
//! shows it. `fixtures/editions-ledger/` holds, in one file for each rule over each
//! recorded corpus it reaches, its `VERSION`, a fingerprint of the corpus and
//! a digest of what the cache would store for every verdict it reaches there.
//! A digest that moves while `VERSION` and the corpus stay fails, and
//! `HEADWATER_BLESS` does not re-record it. An edit to a corpus is re-recorded
//! by bless only when this binary over the corpus as the ledger recorded it,
//! rebuilt from git, still reaches the recorded verdicts. So a rule change in
//! the same commit as an edit to its corpus fails too. The ledger cannot see
//! three things: a change that no recorded corpus exercises, a rule with no
//! instance on any of them (the test lists each one with the reason), and a
//! change visible only against a warm cache that an older binary wrote. The last is the digest over the compiled rule that
//! [Open obligations](../../../../docs/spec/open-obligations.md)
//! still carries.
//!
//! # The clock is one declaration with two uses, and that is the point
//!
//! `NEEDS_CLOCK` decides two things through one value of [`Scope`]. It decides
//! whether a view carries [`crate::Context::now`], and whether the cache key
//! carries the same date. The two cannot drift, because the instantiation
//! functions below bind the clock once and hand that binding to the view and to
//! [`crate::cache`].
//!
//! That answers the hole [the register of open obligations](../../../../docs/spec/open-obligations.md) recorded against the key. A check that reads
//! the clock and does not key on it serves yesterday's verdict today. The
//! `--no-cache` differential cannot see it, because both sides of that
//! comparison hold one value of the clock.
//!
//! # The prior version is the second declaration of that shape
//!
//! `NEEDS_PRIOR` decides the same two things through one value of [`Scope`].
//! [`prior_for`] is the second half of [`clock_for`]: one call per
//! instantiation, and its result goes to the view and to the cache key. A run
//! where the prior version differs therefore keys differently, and a cached
//! verdict cannot survive a change to the version it was about.
//!
//! [The check layer](../../../../docs/spec/check-layer.md) makes the prior version available **only in change-scoped
//! evaluation**, and that is where the two declarations part. A run with no
//! change cannot hand one over. It does not pass the instance either. The
//! engine creates every instance of such a check and reports it as skipped,
//! with the reason [`CHANGE_SCOPED_ONLY`], because a check that quietly
//! contributes nothing in the mode a repository actually runs is the silent
//! pass
//! [the assurance model](../../../../docs/spec/assurance-model.md#no-silent-passes-every-document-is-accounted-for)
//! exists to prevent.
//!
//! The view carries the front matter of the same document at an earlier state,
//! so no scope widens. A document-scoped check still reads one document and
//! still cannot reach a sibling.
//!
//! # Where the instance set comes from
//!
//! A check is a template, and the engine instantiates it per target. The
//! generation step reads the taxonomy alone. It asks `instantiates` about a
//! kind or a relation name and never about a document, so a check cannot choose
//! its own targets out of the corpus. That is the same failure as a returned
//! scope, one level up.
//!
//! Order is the census's for a document check and for a neighbourhood check,
//! and the graph's edge order for an edge check. All three are path order, so a
//! run reports its instances in one order and `fixtures/check.report` records
//! it.

use crate::cache::Cache;
use crate::change::{Committed, Departed, Prior, Stated, Unread};
use crate::context::{Context, Date};
use crate::instance::{Input, Instance, Outcome};
use headwater_census::census::{Census, Outcome as Classification};
use headwater_census::resolve::Step;
use headwater_doc::Body;
use headwater_graph::{Direction, Edge, Graph, Target, Trouble};
use headwater_resolve::roots::Named;
use headwater_yaml::{Mapping, Span};
use std::collections::{HashMap, HashSet};

/// A typed row that carries no document. Unreachable, and recorded rather than
/// dropped: an instance that vanishes is a document that coverage calls
/// unchecked for a reason nobody can read.
const NO_DOCUMENT: &str = "the row carries no document to read";

/// The unit one instance is created over.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Grain {
    /// One document: its front matter, and its body when the check asks.
    Document,
    /// One relation instance and both endpoints.
    Edge,
    /// One document and the documents one relation away from it.
    ///
    /// [The check layer](../../../../docs/spec/check-layer.md#what-this-leaves-open)
    /// leaves the depth open and suspects the grain is unnecessary: "if no real
    /// check needs depth > 1, the correct move is to cut it and to keep `Edge`
    /// as the only relational scope". The depth is fixed at 1 here for that
    /// reason, and the sentence is answered rather than dodged in
    /// [`crate::participation`]: an `Edge` instance exists per edge, and a
    /// participation expectation is about an edge that nobody declared.
    Neighbourhood { depth: u8 },
    /// Everything. [The check layer](../../../../docs/spec/check-layer.md) calls these the barriers.
    Corpus,
    /// The resolved taxonomy, and no document at all.
    ///
    /// [The check layer](../../../../docs/spec/check-layer.md#scope--the-declaration-everything-else-rests-on)
    /// names this grain beside the four drawn over the corpus, and
    /// `tests/check_layer_scope.rs` holds its list to this enum. A rule that
    /// reads the taxonomy rather than the corpus fits none of the four, and
    /// [`crate::register`] holds two: an obligation that carries no disposition
    /// and a control whose mechanism this engine does not implement are both
    /// defects of the taxonomy, and neither has a document to point at.
    ///
    /// The grain is here rather than folded into [`Grain::Corpus`] because the
    /// two read different things. A corpus-grained rule reads every row of the
    /// census, and its verdict moves when a document moves. A taxonomy-grained
    /// one reads the lock, and its verdict moves when the lock moves. To call
    /// the second one corpus-grained would put a document in a read set that no
    /// document was ever read for.
    /// [HW-OBL-0067](../../../../docs/obligations/0067-a-rule-that-reads-the-taxonomy-has-no-grain-in-spec-12s-list.md)
    /// recorded that [the check layer](../../../../docs/spec/check-layer.md)'s list once left this grain out.
    Taxonomy,
}

impl Grain {
    /// The word a report prints.
    pub fn name(self) -> &'static str {
        match self {
            Grain::Document => "document",
            Grain::Edge => "edge",
            Grain::Neighbourhood { .. } => "neighbourhood",
            Grain::Corpus => "corpus",
            Grain::Taxonomy => "taxonomy",
        }
    }

    /// Whether an instance of this grain is **routed** to the documents it
    /// reads, which is the question [`crate::coverage`] asks of it.
    ///
    /// [The assurance model](../../../../docs/spec/assurance-model.md#no-silent-passes-every-document-is-accounted-for)
    /// states OB-COV-2 as "every classified document is routed to at least one
    /// check", and routing is the generation step: a template, a declaration,
    /// and one instance per target. The three grains above route, and their
    /// targets are documents or the edges between them. The two below do not.
    /// A corpus-grained instance exists once and its target is the corpus, so
    /// it is nobody's routing however many documents it reads.
    ///
    /// The distinction is here because the alternative deletes a rule. A
    /// corpus-scoped instance reads every document, so a coverage report that
    /// counted reading would call every document checked, and
    /// `coverage.document_unchecked` could never fire again. One rule would
    /// then declare the whole corpus covered, which is the silent pass the
    /// census exists to prevent.
    pub fn routes(self) -> bool {
        match self {
            Grain::Document | Grain::Edge | Grain::Neighbourhood { .. } => true,
            Grain::Corpus | Grain::Taxonomy => false,
        }
    }
}

/// What one check instance may read.
///
/// The fields are private and no public constructor exists, so no check
/// outside this crate can build one. That is the point: a `Scope` is derived
/// from the trait a check implements, and it is never a second fact beside it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Scope {
    grain: Grain,
    needs_body: bool,
    needs_phase_a: bool,
    needs_clock: bool,
    needs_prior: bool,
    needs_claims: bool,
    needs_observations: bool,
    needs_declarer_prior: bool,
    needs_end_neighbours: bool,
}

impl Scope {
    pub(crate) const fn document(
        needs_body: bool,
        needs_phase_a: bool,
        needs_clock: bool,
        needs_prior: bool,
    ) -> Self {
        Scope {
            grain: Grain::Document,
            needs_body,
            needs_phase_a,
            needs_clock,
            needs_prior,
            needs_claims: false,
            needs_observations: false,
            needs_declarer_prior: false,
            needs_end_neighbours: false,
        }
    }

    pub(crate) const fn edge(
        needs_clock: bool,
        needs_observations: bool,
        needs_declarer_prior: bool,
        needs_end_neighbours: bool,
    ) -> Self {
        Scope {
            grain: Grain::Edge,
            needs_body: false,
            needs_phase_a: false,
            needs_clock,
            needs_prior: false,
            needs_claims: false,
            needs_observations,
            needs_declarer_prior,
            needs_end_neighbours,
        }
    }

    pub(crate) const fn neighbourhood(needs_clock: bool) -> Self {
        Scope {
            grain: Grain::Neighbourhood { depth: 1 },
            needs_body: false,
            needs_phase_a: false,
            needs_clock,
            needs_prior: false,
            needs_claims: false,
            needs_observations: false,
            needs_declarer_prior: false,
            needs_end_neighbours: false,
        }
    }

    pub(crate) const fn corpus(needs_phase_a: bool, needs_prior: bool, needs_claims: bool) -> Self {
        Scope {
            grain: Grain::Corpus,
            needs_body: false,
            needs_phase_a,
            needs_clock: false,
            needs_prior,
            needs_claims,
            needs_observations: false,
            needs_declarer_prior: false,
            needs_end_neighbours: false,
        }
    }

    pub(crate) const fn taxonomy() -> Self {
        Scope {
            grain: Grain::Taxonomy,
            needs_body: false,
            needs_phase_a: false,
            needs_clock: false,
            needs_prior: false,
            needs_claims: false,
            needs_observations: false,
            needs_declarer_prior: false,
            needs_end_neighbours: false,
        }
    }

    /// Every input flag this scope declares, by the name [the check layer](../../../../docs/spec/check-layer.md)'s `Scope`
    /// block gives it, with its value.
    ///
    /// The body destructures `Scope` with no `..`, so a ninth field does not
    /// compile (E0027) until its author names it here. The list is then held
    /// against [the check layer](../../../../docs/spec/check-layer.md) by `tests/check_layer_scope.rs`, which fails until the
    /// specification names the new flag. The compiler's help offers
    /// `needs_x: _` and `..`, which compile, so the same file also reads the
    /// fields of this struct from source and holds this list to them. That
    /// chain is what keeps the block in
    /// [the check layer](../../../../docs/spec/check-layer.md) from falling behind this type, which it did by two flags before
    /// #1407.
    pub const fn flags(&self) -> [(&'static str, bool); 8] {
        let Scope {
            grain: _,
            needs_body,
            needs_phase_a,
            needs_clock,
            needs_prior,
            needs_claims,
            needs_observations,
            needs_declarer_prior,
            needs_end_neighbours,
        } = *self;
        [
            ("needs_body", needs_body),
            ("needs_phase_a", needs_phase_a),
            ("needs_clock", needs_clock),
            ("needs_prior", needs_prior),
            ("needs_claims", needs_claims),
            ("needs_observations", needs_observations),
            ("needs_declarer_prior", needs_declarer_prior),
            ("needs_end_neighbours", needs_end_neighbours),
        ]
    }

    pub fn grain(&self) -> Grain {
        self.grain
    }

    pub fn needs_body(&self) -> bool {
        self.needs_body
    }

    /// Whether an instance of this scope receives what phase A could not make
    /// of its document. It joins the cache key on the same terms the body does
    /// not need to: a report about one document is a function of that
    /// document's bytes, which the read set already carries, and the flag is in
    /// the key because it changes what the instance read.
    pub fn needs_phase_a(&self) -> bool {
        self.needs_phase_a
    }

    /// Whether an instance of this scope receives the injected clock, and so
    /// whether its cache key carries one. One fact, both uses.
    pub fn needs_clock(&self) -> bool {
        self.needs_clock
    }

    /// Whether an instance of this scope receives the version of its document
    /// that stood before the change, and so whether its cache key carries the
    /// hash of that version. One fact, both uses, as the clock is.
    ///
    /// It is also what makes an instance of this scope skip in a full-corpus
    /// run, because that is the run that has no change to take one from.
    pub fn needs_prior(&self) -> bool {
        self.needs_prior
    }

    /// Whether an instance of this edge scope receives the version of the
    /// document that declared its entry as it stood before the change, and so
    /// whether its cache key carries that version. One fact, both uses, as the
    /// clock is.
    ///
    /// It differs from [`Scope::needs_prior`] in one way. An instance of this
    /// scope does not skip in a run with no change. It runs, and it is handed
    /// no prior version, and its key says so. A rule reads the input to decide
    /// what it may offer, never whether it may decide at all (#1259).
    pub fn needs_declarer_prior(&self) -> bool {
        self.needs_declarer_prior
    }

    /// Whether an instance of this edge scope receives the documents one
    /// relation away from either end that its rule selects, with their front
    /// matter and their own neighbours, and so whether its read set carries
    /// each such document's digest and its cache key the flag.
    ///
    /// A neighbour is not an endpoint, so neither endpoint's digest moves when
    /// a neighbour arrives, leaves or changes. The read set is what moves: an
    /// arrival or a departure changes its members, and an edit changes a
    /// digest in it. A rule that read a neighbour without this flag would be
    /// cached against a key that cannot see the document it read, which is
    /// the correctness bug [the check layer](../../../../docs/spec/check-layer.md#determinism-concretely)
    /// names (#1541).
    pub fn needs_end_neighbours(&self) -> bool {
        self.needs_end_neighbours
    }

    /// Whether an instance of this scope receives the identifier claim store,
    /// and so whether its cache key carries the flag and its read set carries
    /// the store's digest. One fact, both uses, as the clock is.
    ///
    /// The store is not a document and it lives outside the corpus root, so it
    /// reaches an instance through this flag and through nothing else. A flag
    /// that changed what an instance read and did not reach the key is the
    /// correctness bug
    /// [the check layer](../../../../docs/spec/check-layer.md#determinism-concretely)
    /// names.
    pub fn needs_claims(&self) -> bool {
        self.needs_claims
    }

    /// Whether an instance of this scope receives the committed observation
    /// snapshot, and so whether its cache key carries the flag and its read
    /// set carries the snapshot's digest. One fact, both uses, as the clock
    /// is.
    ///
    /// The snapshot is not one of the edge's two endpoints, so neither
    /// endpoint's digest moves when only the snapshot changes: it reaches an
    /// instance through this flag and through nothing else, on
    /// [`Scope::needs_claims`]'s own terms. A flag that changed what an
    /// instance read and did not reach the key is the correctness bug
    /// [the check layer](../../../../docs/spec/check-layer.md#determinism-concretely)
    /// names, and it is the bug [#937](https://github.com/headwater-ai/headwater/issues/937)
    /// found live: a rule reading [`crate::observation::Observations`]
    /// straight from its own struct field, with no input in its read set to
    /// show for it, is cached against a key that cannot see an edit to the
    /// file it just read.
    pub fn needs_observations(&self) -> bool {
        self.needs_observations
    }

    /// The scope as one line of a report, in [the check layer](../../../../docs/spec/check-layer.md)'s own words for the
    /// grain. A reader who counts the barriers reads them here.
    pub fn render(&self) -> String {
        let carries = match (self.grain, self.needs_body) {
            (Grain::Document, false) => "one document and its front matter",
            (Grain::Document, true) => "one document, its front matter and its body",
            (Grain::Edge, _) => "one relation instance and both endpoints",
            (Grain::Neighbourhood { .. }, _) => {
                "one document and the documents one relation away from it"
            }
            (Grain::Corpus, _) => "every row of the census",
            (Grain::Taxonomy, _) => "the resolved taxonomy, and no document",
        };
        // Phase A's report, where the rule declared it. A reader who counts the
        // barriers has to see that this instance read one more thing than front
        // matter, and the two grains that declare it read two different sets:
        // one document's news at document grain, and the identity of every
        // document at corpus grain.
        let phase_a = match (self.needs_phase_a, self.grain) {
            (false, _) => "",
            (true, Grain::Corpus) => {
                ", and what phase A could not make of each document's identity"
            }
            (true, _) => ", and what phase A could not make of it",
        };
        // The clock is named because it is an input like any other, and because
        // the check layer (docs/spec/check-layer.md) puts it in the cache key. A reader who asks why a warm run
        // re-evaluated one rule and not another reads the answer here.
        let clock = match self.needs_clock {
            true => ", and the injected clock",
            false => "",
        };
        // The other temporal input, named on the same terms. A reader who asks
        // why every instance of one rule skipped over a whole corpus reads the
        // answer here: this scope is available only in change-scoped evaluation.
        // The two grains that declare it read two different things, and one
        // sentence for both would tell a reader of a corpus-scoped rule that it
        // was handed one document.
        let prior = match (self.needs_prior, self.grain) {
            (false, _) => "",
            (true, Grain::Corpus) => {
                ", and the version of each path the change named that no row of this corpus holds"
            }
            (true, _) => ", and the version of it that stood before the change",
        };
        // The one input of this engine that is not a document and not an
        // injected value. A reader who asks how a rule reaches a directory
        // beside the corpus root reads the answer here.
        let claims = match self.needs_claims {
            true => ", and the identifier claim store",
            false => "",
        };
        // The other input outside the corpus, named on [`Scope::needs_claims`]'s
        // own terms: a reader who asks how a rule reaches the committed
        // observation snapshot beside its two endpoints reads the answer here.
        let observations = match self.needs_observations {
            true => ", and the committed observation snapshot",
            false => "",
        };
        // The edge grain's own temporal input, named on the prior's terms. A
        // reader who asks why one rule's verdict moved with a change manifest
        // while every instance of it still ran reads the answer here.
        let declarer_prior = match self.needs_declarer_prior {
            true => ", and the version of the declaring document that stood before the change, where the run carries one",
            false => "",
        };
        // The one input of the edge grain that is a third document. A reader
        // who asks why an edge verdict moved when neither endpoint changed
        // reads the answer here.
        let end_neighbours = match self.needs_end_neighbours {
            true => ", and the documents one relation away from either end that the rule selects",
            false => "",
        };
        // The check layer (docs/spec/check-layer.md) calls the corpus-scoped checks the barriers, and the word is
        // last so that it reads as a statement about the scope rather than
        // about the inputs listed before it.
        let barrier = match self.grain {
            Grain::Corpus => ", and it is a barrier",
            _ => "",
        };
        format!(
            "{} scope, {carries}{phase_a}{clock}{prior}{claims}{observations}{declarer_prior}{end_neighbours}{barrier}",
            self.grain.name()
        )
    }
}

/// The emitter targets a check exports to, and the empty set is the common
/// value.
///
/// [The check layer](../../../../docs/spec/check-layer.md#exportable_as-is-a-set-with-a-partition-rule)
/// states the bar a name in this set has to clear: the emitted constraint
/// catches exactly what the native check catches, in both directions. A
/// construct that misses a document the check reports is a partial
/// translation, and a construct that rejects a document the check accepts is
/// worse, because a loss set cannot record it. A differential test is what
/// permits a value here, and `engine/crates/generate/tests/differential.rs`
/// is that test.
///
/// The declaration sits on the check rather than in a table beside it, for the
/// reason the scope does. A second list of rules is a list that drifts.
pub type ExportTargets = &'static [&'static str];

/// A check over one document.
pub trait DocumentCheck {
    const RULE: &'static str;
    /// Which edition of this rule reached a verdict. See the module comment:
    /// it keys the cache, and raising it is what invalidates every entry an
    /// earlier edition wrote. Raise it whenever `tests/editions.rs` reports
    /// that this rule's verdicts moved, then re-record with `HEADWATER_BLESS=1`.
    /// Raise the rule version when a rule's behavior changes, in the file that
    /// implements the rule, because a constant left at its old value serves the
    /// old verdicts from a warm cache.
    const VERSION: u32;
    /// The emitter targets this check exports to. See [`ExportTargets`]. The
    /// default is the empty set, because most checks reach nothing a schema
    /// language can say, and a default of "unexported" cannot claim coverage
    /// by accident.
    const EXPORTABLE_AS: ExportTargets = &[];
    /// Whether the view carries the body. A check that does not declare it
    /// receives nothing from [`DocumentView::body`], so the declaration is the
    /// access rather than a note beside it.
    const NEEDS_BODY: bool = false;
    /// Whether the view carries what phase A could not make of this document,
    /// on the same terms: a check that does not declare it receives nothing
    /// from [`DocumentView::phase_a`].
    ///
    /// It is what a rule that routes a structural finding needs, and it is
    /// deliberately not a handle on the graph. The view carries the report for
    /// the one document the instance is over and no other, so a rule that
    /// reports a phase-A defect still cannot read a sibling.
    const NEEDS_PHASE_A: bool = false;
    /// Whether the view carries the injected clock, on the same terms and with
    /// one more consequence: it joins the cache key.
    const NEEDS_CLOCK: bool = false;
    /// Whether the view carries the version of this document that stood before
    /// the change, on the clock's terms and with one more consequence again:
    /// [the check layer](../../../../docs/spec/check-layer.md) makes the input available only in change-scoped evaluation, so
    /// every instance of this check in a full-corpus run is reported as skipped.
    ///
    /// It is the input transition legality needs. One value of a facet cannot
    /// say how it was reached, so a rule about a movement reads the state the
    /// document moved from.
    const NEEDS_PRIOR: bool = false;

    /// The generation step: whether this template has an instance over a
    /// document of this kind. It reads the taxonomy and never the corpus.
    fn instantiates(&self, kind: &str) -> bool {
        let _ = kind;
        true
    }

    /// The second half of the generation step: whether this template has an
    /// instance over the document at this corpus-relative path. It reads the
    /// taxonomy and the path the census walked, and never the document.
    ///
    /// A rule whose population is a declared list of paths rather than a set
    /// of kinds selects here, so a document off the list has no instance
    /// rather than an instance that passes unread (#1051). The default selects
    /// every path.
    fn selects(&self, path: &str) -> bool {
        let _ = path;
        true
    }

    fn evaluate(&self, view: &DocumentView<'_>) -> Outcome;

    /// Why this rule cannot read all that the taxonomy asks of it over this
    /// kind, where [`DocumentCheck::evaluate`] still decides the rest. It
    /// reads the taxonomy and never the document.
    ///
    /// The answer becomes a skipped instance beside the verdict, because an
    /// outcome is a verdict or a skip and never both (#2666). A rule that can
    /// decide nothing returns [`Outcome::Skipped`] from `evaluate` and `None`
    /// here, or the document would carry one reason two times.
    fn unread(&self, kind: &str) -> Option<String> {
        let _ = kind;
        None
    }
}

/// What one edge-scoped instance is created over.
///
/// Both members are one relation instance, which is the grain
/// [the check layer](../../../../docs/spec/check-layer.md#scope--the-declaration-everything-else-rests-on) fixes for
/// this trait. They differ over what counts as one, and the difference is
/// whether the target resolved.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EdgeUnit {
    /// The pair that
    /// [Q4](../../../../docs/spec/decisions.md#q4--relation-storage)
    /// identifies: a source identifier, a relation, and a target document. Two
    /// reciprocal halves are one instance of it, and an edge whose target is
    /// not a document is no instance at all, because there is no second
    /// endpoint to read.
    Pair,
    /// One entry of one `relations:` block, whatever its target became.
    ///
    /// A rule about the target *string* has to reach an entry whose string
    /// bound to nothing, and a pair cannot carry one. A target that no document
    /// answers to has no far end, so nothing at that end can have written the
    /// other half. Two halves of one bound pair are two instances here, and
    /// correctly so: they are two strings, written by two authors, in two
    /// files, and each one is right or wrong on its own.
    Entry,
}

/// A check over one relation instance and both of its endpoints.
pub trait EdgeCheck {
    const RULE: &'static str;
    /// As [`DocumentCheck::VERSION`].
    ///
    /// Raise the rule version when a rule's behavior changes.
    const VERSION: u32;
    /// As [`DocumentCheck::EXPORTABLE_AS`].
    const EXPORTABLE_AS: ExportTargets = &[];
    /// As [`DocumentCheck::NEEDS_CLOCK`].
    const NEEDS_CLOCK: bool = false;
    /// As [`CorpusCheck::NEEDS_CLAIMS`], for the committed observation
    /// snapshot rather than the claim store: a rule that reads
    /// [`crate::observation::Observations`] declares it here, so the
    /// snapshot's digest joins this rule's own per-instance read set and its
    /// cache key, on [`Scope::needs_observations`]'s terms. A rule that reads
    /// the snapshot without setting this is cached against a key that never
    /// moves when the file it read does.
    const NEEDS_OBSERVATIONS: bool = false;
    /// Whether an instance receives the version of the document that declared
    /// its entry as it stood before the change. See
    /// [`Scope::needs_declarer_prior`] and [`EdgeView::declarer_prior`].
    const NEEDS_DECLARER_PRIOR: bool = false;
    /// Whether an instance receives the documents one relation away from
    /// either end that [`EdgeCheck::reads_neighbour`] selects. See
    /// [`Scope::needs_end_neighbours`] and [`EdgeView::end_neighbours`].
    const NEEDS_END_NEIGHBOURS: bool = false;
    /// What one instance of this check covers. See [`EdgeUnit`].
    ///
    /// The trait declares it, and the runner does not pass it. The reason is
    /// the reason the grain is a trait: a unit the caller chose is a second
    /// fact beside the check, and nothing holds the two together.
    ///
    /// It stays off [`Scope`] because it selects which instances exist. A
    /// scope states what one instance may read, and that is also the whole of
    /// what a cache key covers.
    const UNIT: EdgeUnit = EdgeUnit::Pair;

    /// The generation step, as [`DocumentCheck::instantiates`], over the name
    /// of the relation an edge declares.
    fn instantiates(&self, relation: &str) -> bool {
        let _ = relation;
        true
    }

    /// Which neighbours of an end this check reads, for a check that sets
    /// [`EdgeCheck::NEEDS_END_NEIGHBOURS`]. `neighbour` is one document one
    /// relation away from an end, as that end sees it. Every neighbour this
    /// selects joins the instance's read set, so a check selects the
    /// neighbours its verdict can depend on and no others: each one it selects
    /// and never reads is a cache entry that moves for nothing.
    fn reads_neighbour(&self, neighbour: &Neighbour<'_>) -> bool {
        let _ = neighbour;
        false
    }

    fn evaluate(&self, view: &EdgeView<'_>) -> Outcome;
}

/// A check over the whole corpus: [the check layer](../../../../docs/spec/check-layer.md)'s barrier.
///
/// There is no `instantiates`, and the absence is the grain. Every other trait
/// here generates one instance per target out of a declaration, and this one
/// has a single target that no declaration selects. So the count of the
/// barriers is the count of the corpus-scoped rules, which is the number
/// [the check layer](../../../../docs/spec/check-layer.md#scope--the-declaration-everything-else-rests-on)
/// asks a reader to be able to read rather than discover under load.
///
/// A rule belongs here when its subject is a relation between two documents
/// that no edge connects. Two documents that claim one identifier are the
/// case: nothing links them, so [`Grain::Neighbourhood`] does not reach them,
/// and a document-scoped instance reads one of the two, so its key survives
/// every edit to the other one.
pub trait CorpusCheck {
    const RULE: &'static str;
    /// As [`DocumentCheck::VERSION`].
    ///
    /// Raise the rule version when a rule's behavior changes.
    const VERSION: u32;
    /// As [`DocumentCheck::EXPORTABLE_AS`].
    const EXPORTABLE_AS: ExportTargets = &[];
    /// Whether the view carries what phase A could not make of the identity of
    /// any document, on [`DocumentCheck::NEEDS_PHASE_A`]'s terms.
    ///
    /// The document-grained flag hands a rule the report about its own file and
    /// nothing else, which is what keeps that grain honest. There is no such
    /// restriction to make here: this scope reads the corpus, so the report it
    /// receives is the corpus-wide one.
    const NEEDS_PHASE_A: bool = false;

    /// Whether the view carries the paths the change named that no row of this
    /// corpus holds, and the version of each one.
    ///
    /// [`DocumentCheck::NEEDS_PRIOR`] hands one document the version of
    /// itself, which no rule about a document that left can use: there is no
    /// row to instantiate over, so there is no such instance. This flag is the
    /// corpus-grained half of the same input, and it carries the same
    /// consequence — an instance of a rule that declares it skips in a run that
    /// names no change, because that run has no change to take one from.
    const NEEDS_PRIOR: bool = false;

    /// Whether the view carries the identifier claim store.
    ///
    /// The store is at `.headwater/ids`, beside the corpus and not inside it,
    /// so no census row covers it and no read set would carry it by accident.
    /// A rule that declares this receives [`crate::claim::Claims`]
    /// and one more [`Input`] in its read set, whose digest is over the store's
    /// canonical listing. See [`crate::claim`].
    ///
    /// It carries none of [`CorpusCheck::NEEDS_PRIOR`]'s consequence. An absent
    /// store is an empty store rather than a missing input, so an instance that
    /// declares this runs in every run, which is what the drift it reports
    /// requires: a rule that skipped in a plain `headwater check` would be
    /// dormant in exactly the run that reads this corpus end to end.
    const NEEDS_CLAIMS: bool = false;

    /// Whether the view carries every prose link the build bound, with what
    /// each one resolved to.
    ///
    /// It has no [`Scope`] flag, and it joins the key of a corpus-scoped
    /// instance as one `resolution` line, `links <digest>`, over what each
    /// link bound to. The links themselves are a *reading of* the documents
    /// this instance already reads, derived by the build from those same
    /// bytes, so the read set names them already. Their bindings are not all
    /// that. A link whose target is a file outside the corpus root, a census
    /// row that carries no document, or nothing at all is bound by asking the
    /// tree, and no row of the read set carries the answer. So the build's
    /// binding of every link is hashed into the key, and creating or deleting
    /// such a target moves it (#2454). A line for a binding the read set
    /// already covers moves no key that a document did not move, so the line
    /// costs a warm run nothing on an unchanged tree.
    const NEEDS_LINKS: bool = false;

    /// Whether the view carries the heading anchors of every document of this
    /// corpus, by path.
    ///
    /// It joins no cache key, and the argument is [`CorpusCheck::NEEDS_LINKS`]'s
    /// exactly: the anchors are a *reading of* the documents this instance
    /// already reads, derived from the same bytes the read set names, so a key
    /// component here would hash those bytes twice and cold-start every cache
    /// of every adopting corpus for a fact no verdict depends on.
    ///
    /// It is declared rather than taken silently, because a rule that reads an
    /// input it never named is what these declarations exist to stop, and a
    /// reader of this trait should see every input a rule takes without reading
    /// its body. See [`crate::fragment`].
    const NEEDS_ANCHORS: bool = false;

    /// Whether the view carries every edge of the graph and every generated
    /// document of the census.
    ///
    /// It joins no cache key, on [`CorpusCheck::NEEDS_LINKS`]'s terms. The
    /// edges are a reading of the documents this instance already reads, and
    /// a generated document is a row that carries a document, so it is in the
    /// read set already. [`crate::state_set_twice`] reads the edges
    /// `headwater generate` reads, onto the documents it writes, and
    /// [`crate::mention`] reads them to find whether a pair is joined.
    const NEEDS_GRAPH: bool = false;

    /// Whether the view carries the first prose mention of each document by
    /// each other document, as [`headwater_graph::mentions`] bound them.
    ///
    /// It joins no cache key, on [`CorpusCheck::NEEDS_LINKS`]'s terms: a
    /// mention is a reading of the bodies this instance already reads, and
    /// the identifier and kind of the named document are readings of the
    /// rows of the same read set. See [`crate::mention`].
    const NEEDS_MENTIONS: bool = false;

    /// Whether the view carries the marked files the projection plan claims no
    /// output for, as [`Context::orphaned`] holds them.
    ///
    /// It joins the cache key, and it is the one corpus input here that does
    /// so outside the read set. `headwater generate` computes the set from the
    /// lock and the tree, and this crate cannot repeat that computation, so
    /// the caller injects it. A key without it would keep a cached "fired"
    /// verdict through the change that turned the page into an orphan. It is
    /// not an [`Input`], because a read set lists paths a later
    /// `headwater gate` reads back from disk, and this set is not a file. So
    /// it goes into the key on the terms of an anchor target: as the
    /// `resolution` line that [`crate::cache`] writes for something outside
    /// the corpus told this run. See [`crate::state_set_twice`].
    const NEEDS_ORPHANED: bool = false;

    /// Whether the view carries the marked files at a path no projection
    /// declaration can write, as [`Context::unclaimed`] holds them.
    ///
    /// It joins the cache key on [`CorpusCheck::NEEDS_ORPHANED`]'s terms, as
    /// a `resolution` line. The set is not a reading of the read set: a marked
    /// file with no front matter carries no document, so its row is in no
    /// read set, and a warm run would serve the verdict from before the file
    /// arrived. A run whose context holds no set makes no instance of a rule
    /// that declared this, so its instance count says whether the set was
    /// computed. See [`crate::generated_unclaimed`].
    const NEEDS_UNCLAIMED: bool = false;

    /// Whether the view carries every document whose kind resolution stopped,
    /// with the reason and the span the derivation recorded.
    ///
    /// It joins no cache key, on [`CorpusCheck::NEEDS_ANCHORS`]'s terms. A
    /// stopped resolution is a reading of a row this instance already reads:
    /// the row carries a document, so the read set names its bytes, and the
    /// shelves that stopped it are in the lock, whose digest is in every key.
    /// See [`crate::discriminator`].
    const NEEDS_UNRESOLVED: bool = false;

    /// Whether the view carries every path under the corpus root that no
    /// shelf claims, with or without front matter, in census order.
    ///
    /// It joins the cache key on [`CorpusCheck::NEEDS_UNCLAIMED`]'s terms, as
    /// a `resolution` line over the sorted paths. A file with no front matter
    /// carries no document, so its row is in no read set, and a warm run
    /// would serve the verdict from before the file arrived. This is the one
    /// difference from [`CorpusCheck::NEEDS_UNRESOLVED`], which keeps only
    /// the rows that carry a document. See [`crate::document_untyped`].
    const NEEDS_UNSHELVED: bool = false;

    /// Whether the view carries every census row that a shelf claims and
    /// that has no front matter, with the census row's sentence, in census
    /// order.
    ///
    /// It joins the cache key on [`CorpusCheck::NEEDS_UNSHELVED`]'s terms, as
    /// a `resolution` line over the path and sentence of each row. The row
    /// carries no document, so it is in no read set, and a warm run would
    /// serve the verdict from before the file arrived or gained its block.
    /// See [`crate::front_matter_missing`].
    const NEEDS_UNTYPED_ON_SHELF: bool = false;

    /// Whether the view carries every census row whose entry the census could
    /// not read, with the class, the position and the reason, in census order.
    ///
    /// It joins the cache key on [`CorpusCheck::NEEDS_UNSHELVED`]'s terms, as
    /// a `resolution` line over the path, class, position and reason of each
    /// row. An `unreadable` row and an `unwalkable` row carry no document, so
    /// neither is in a read set, and a warm run would serve the verdict from
    /// before an entry broke or was repaired. See [`crate::entry_unread`].
    const NEEDS_UNREAD: bool = false;

    fn evaluate(&self, view: &CorpusView<'_>) -> Outcome;
}

/// A check over one document and the documents one relation away from it.
pub trait NeighbourhoodCheck {
    const RULE: &'static str;
    /// As [`DocumentCheck::VERSION`].
    ///
    /// Raise the rule version when a rule's behavior changes.
    const VERSION: u32;
    /// As [`DocumentCheck::EXPORTABLE_AS`].
    const EXPORTABLE_AS: ExportTargets = &[];
    /// As [`DocumentCheck::NEEDS_CLOCK`].
    const NEEDS_CLOCK: bool = false;

    /// The generation step, as [`DocumentCheck::instantiates`], over the kind
    /// of the document at the centre.
    fn instantiates(&self, kind: &str) -> bool {
        let _ = kind;
        true
    }

    fn evaluate(&self, view: &NeighbourhoodView<'_>) -> Outcome;
}

/// The scope of a document-scoped check, derived from its trait.
pub fn document_scope<C: DocumentCheck>() -> Scope {
    Scope::document(
        C::NEEDS_BODY,
        C::NEEDS_PHASE_A,
        C::NEEDS_CLOCK,
        C::NEEDS_PRIOR,
    )
}

/// The scope of an edge-scoped check, derived from its trait.
pub fn edge_scope<C: EdgeCheck>() -> Scope {
    Scope::edge(
        C::NEEDS_CLOCK,
        C::NEEDS_OBSERVATIONS,
        C::NEEDS_DECLARER_PRIOR,
        C::NEEDS_END_NEIGHBOURS,
    )
}

/// The scope of a neighbourhood-scoped check, derived from its trait.
pub fn neighbourhood_scope<C: NeighbourhoodCheck>() -> Scope {
    Scope::neighbourhood(C::NEEDS_CLOCK)
}

/// The scope of a corpus-scoped check, derived from its trait.
pub fn corpus_scope<C: CorpusCheck>() -> Scope {
    Scope::corpus(C::NEEDS_PHASE_A, C::NEEDS_PRIOR, C::NEEDS_CLAIMS)
}

/// The edition of a document-scoped check, derived from its trait.
///
/// A report reads this the way it reads the scope, and for the same reason:
/// [`crate::ReadSet`] publishes the version of every rule that ran, and a
/// version written beside a rule rather than read off it is a second fact that
/// nothing holds to the first.
pub fn document_version<C: DocumentCheck>() -> u32 {
    C::VERSION
}

/// The edition of an edge-scoped check, derived from its trait.
pub fn edge_version<C: EdgeCheck>() -> u32 {
    C::VERSION
}

/// The edition of a neighbourhood-scoped check, derived from its trait.
pub fn neighbourhood_version<C: NeighbourhoodCheck>() -> u32 {
    C::VERSION
}

/// The edition of a corpus-scoped check, derived from its trait.
pub fn corpus_version<C: CorpusCheck>() -> u32 {
    C::VERSION
}

/// The export targets of a document-scoped check, derived from its trait.
pub fn document_exports<C: DocumentCheck>() -> ExportTargets {
    C::EXPORTABLE_AS
}

/// The export targets of an edge-scoped check, derived from its trait.
pub fn edge_exports<C: EdgeCheck>() -> ExportTargets {
    C::EXPORTABLE_AS
}

/// The export targets of a neighbourhood-scoped check, derived from its trait.
pub fn neighbourhood_exports<C: NeighbourhoodCheck>() -> ExportTargets {
    C::EXPORTABLE_AS
}

/// The export targets of a corpus-scoped check, derived from its trait.
pub fn corpus_exports<C: CorpusCheck>() -> ExportTargets {
    C::EXPORTABLE_AS
}

/// The clock a check of this scope receives, and nothing for one that did not
/// declare it.
///
/// One function, called once per instantiation, and its result goes to the view
/// and to the cache key. That is what makes the two incapable of disagreeing.
fn clock_for(scope: Scope, ctx: &Context) -> Option<Date> {
    match scope.needs_clock() {
        true => Some(ctx.now()),
        false => None,
    }
}

/// The prior version of one document, for a scope that declared the input.
///
/// [`clock_for`]'s second half, and the same rule: called once per instance, and
/// the value it returns goes to the view and to the cache key.
///
/// Three answers rather than two, because a run that cannot supply the input is
/// not the same as an input a document has no value for.
enum PriorFor<'a> {
    /// A scope that did not declare the input. The view carries nothing.
    NotDeclared,
    /// The version this instance is held against.
    Bound(Prior<'a>),
    /// No verdict is possible, and the text is the reason a report prints. The
    /// run has no change, or the caller named a version this engine could not
    /// read.
    Skip(String),
}

/// The reason [the check layer](../../../../docs/spec/check-layer.md) fixes for an instance of a prior-reading check in a run
/// that carries no change.
///
/// The words are the specification's own, and a reader who greps a report for
/// them lands on the sentence that rules them.
pub const CHANGE_SCOPED_ONLY: &str = "change-scoped-only";

fn prior_for<'a>(scope: Scope, ctx: &'a Context, path: &str) -> PriorFor<'a> {
    if !scope.needs_prior() {
        return PriorFor::NotDeclared;
    }
    let Some(change) = ctx.change() else {
        return PriorFor::Skip(format!(
            "{CHANGE_SCOPED_ONLY}: the prior version is available only in change-scoped \
             evaluation, and this run carries no change"
        ));
    };
    match change.prior_of(path) {
        Ok(prior) => PriorFor::Bound(prior),
        Err(why) => PriorFor::Skip(why.to_string()),
    }
}

/// One document, and nothing else.
///
/// There is no accessor for a second document, for the taxonomy, or for the
/// graph. That absence is the enforcement: a check that wants a sibling has to
/// implement a wider trait, and the runner then keys its cache accordingly.
pub struct DocumentView<'a> {
    path: &'a str,
    digest: Option<&'a str>,
    kind: &'a str,
    placed_on: Option<&'a str>,
    facets: &'a Mapping,
    /// The front matter with the values a bound folder supplies, and the
    /// front matter itself where the folder supplies none (HW-DR-0139).
    resolved: &'a Mapping,
    /// The derivation the census recorded, and nothing outside the root.
    derivation: Option<&'a headwater_census::resolve::Resolution>,
    body: Option<&'a Body>,
    phase_a: Option<Trouble<'a>>,
    clock: Option<Date>,
    prior: Option<Prior<'a>>,
    /// The language regime that lists this path outside the corpus root, and
    /// nothing for a census row. See [`over_outside_root`].
    regime: Option<&'a str>,
}

impl<'a> DocumentView<'a> {
    /// Relative to the repository root, with `/` separators.
    pub fn path(&self) -> &'a str {
        self.path
    }

    /// The kind the census resolved for this document.
    ///
    /// The empty string for a path outside the corpus root, which no kind
    /// binds. No kind has that name, so no `instantiates` accepts it.
    pub fn kind(&self) -> &'a str {
        self.kind
    }

    /// The language regime that lists this path outside the corpus root, and
    /// nothing for a document under it. A check that reads it looks its
    /// binding up by this name rather than by [`DocumentView::kind`].
    pub fn outside_regime(&self) -> Option<&'a str> {
        self.regime
    }

    /// The shelf whose placement carried the kind, and nothing when a
    /// discriminator in front matter carried it instead. Read back from the
    /// derivation the census recorded, so it cannot disagree with the kind.
    pub fn placed_on(&self) -> Option<&'a str> {
        self.placed_on
    }

    /// The front matter, as the author declared it. A rule about what the
    /// file says reads this, and so does every writer of the file.
    pub fn facets(&self) -> &'a Mapping {
        self.facets
    }

    /// The facets every other reader reads: the front matter, with each value
    /// a bound shelf's folder supplies where the front matter states none
    /// (HW-DR-0139). A supplied entry carries the span of the front-matter
    /// block, so a finding about it reports at line 1.
    pub fn resolved(&self) -> &'a Mapping {
        self.resolved
    }

    /// The derivation the census recorded for this document, and nothing for
    /// a path outside the corpus root.
    pub fn derivation(&self) -> Option<&'a headwater_census::resolve::Resolution> {
        self.derivation
    }

    /// The body, and only for a check that declared `NEEDS_BODY`.
    pub fn body(&self) -> Option<&'a Body> {
        self.body
    }

    /// What phase A could not make of **this** document, and only for a check
    /// that declared `NEEDS_PHASE_A`.
    ///
    /// It is the graph build's own answer rather than a second reading of the
    /// same front matter. See [`headwater_graph::Trouble`] for why a check that
    /// re-derived it would be a second definition of one defect.
    pub fn phase_a(&self) -> Option<&Trouble<'a>> {
        self.phase_a.as_ref()
    }

    /// The injected date, and only for a check that declared `NEEDS_CLOCK`.
    pub fn now(&self) -> Option<Date> {
        self.clock
    }

    /// The version of this document that stood before the change, and only for
    /// a check that declared `NEEDS_PRIOR`.
    ///
    /// A check that declared it is never handed `None`: an instance with no
    /// prior version to bind is skipped before a view exists. The option is the
    /// declaration, on the same terms as [`DocumentView::body`].
    pub fn prior(&self) -> Option<Prior<'a>> {
        self.prior
    }

    /// What this view lets a check read: one document, and the hash of it.
    pub fn reads(&self) -> Vec<Input> {
        vec![Input::new(self.path, self.digest)]
    }
}

/// One relation instance, both endpoints, and the halves that declared it.
///
/// A pair is one target however many documents wrote it, which is
/// [Q4](../../../../docs/spec/decisions.md#q4--relation-storage)'s identity
/// for an edge: the source identifier, the relation name, and the normalized
/// target. Position in a list is not part of it. The path of a document stands
/// in for its identifier where that is blank (#2910).
pub struct EdgeView<'a> {
    relation: &'a str,
    declared: Option<&'a Edge>,
    inverse: Option<&'a Edge>,
    /// The two ends in the direction the relation declares, source first, and
    /// nothing for an instance whose far end is not a document. See
    /// [`EdgeView::ends`].
    ends: Option<(EdgeEnd<'a>, EdgeEnd<'a>)>,
    /// The front matter of the document that declared the half this instance
    /// is keyed on. See [`EdgeView::declarer_facets`].
    declarer: Option<&'a Mapping>,
    /// See [`EdgeView::declarer_body_digest`].
    declarer_body_digest: Option<&'a headwater_doc::BodyDigest>,
    /// The version of the declaring document that stood before the change.
    /// See [`EdgeView::declarer_prior`].
    declarer_prior: Option<Prior<'a>>,
    /// See [`EdgeView::declarer_verified`], [`EdgeView::target_named`] and
    /// [`EdgeView::edge_verified`].
    stated: Stated,
    clock: Option<Date>,
    reads: Vec<Input>,
    resolution: String,
    /// See [`EdgeView::end_neighbours`]. Empty for a check that does not set
    /// [`EdgeCheck::NEEDS_END_NEIGHBOURS`].
    end_neighbours: Vec<EndNeighbour<'a>>,
}

/// One document one relation away from an end of an edge, which the edge's
/// check selected with [`EdgeCheck::reads_neighbour`].
///
/// It carries more than a [`Neighbour`] does: the document's front matter and
/// its own neighbours, because the one rule that reads it asks what state the
/// document stands at and what else it links. Its digest is in the instance's
/// read set, which is what lets it carry front matter at all.
#[derive(Clone, Debug)]
pub struct EndNeighbour<'a> {
    /// Which end of the edge this document is a neighbour of.
    pub at: End,
    /// The document, as that end sees it.
    pub neighbour: Neighbour<'a>,
    /// Its front matter, and nothing where the census parsed no document there.
    pub facets: Option<&'a Mapping>,
    /// The documents one relation away from it, in the order the edges
    /// arrived. An edge between it and an end of the instance is declared in
    /// one of the two, and both are in the read set.
    pub neighbours: Vec<Neighbour<'a>>,
}

/// What `change` states about `edge`, which the document at its source path
/// declares. The target is named by any spelling [`target_names`] lists, or by
/// a path one of its patterns matches, which covers a file the change deleted
/// from under a pattern (#1520). The declaring document is not such a path,
/// because the edge's digest leaves it out (#2982).
fn stated(change: &crate::change::Change, edge: &Edge) -> Stated {
    Stated::of(
        change,
        &edge.source.path,
        &target_names(edge),
        &target_patterns(edge),
        edge.left_out(),
    )
}

/// The normalized patterns of an anchor target, and nothing for any other.
fn target_patterns(edge: &Edge) -> Vec<headwater_meta::Pattern> {
    match &edge.target {
        Target::Anchor { patterns, .. } => patterns
            .iter()
            .map(|member| headwater_meta::Pattern::new(&member.pattern))
            .collect(),
        _ => Vec::new(),
    }
}

/// Whether a `verified\t<document>\t<target>` line names `edge`: the document
/// at its source path is `document`, and `target` names the target under the
/// test [`Stated::of`] applies. A pair no edge of the graph answers is listed
/// in the report, because it stamps nothing (#1631).
pub(crate) fn names_edge(edge: &Edge, document: &str, target: &str) -> bool {
    edge.source.path == document && reaches_edge(edge, target)
}

/// Whether `path` names what `edge` targets, under the test [`Stated::of`]
/// applies. [`crate::spare`] reads it to find the touched files of a suspect
/// edge, and leaves out [`Edge::left_out`] as [`stated`] does, so the files it
/// classifies are the ones the change was said to name (#2100).
pub(crate) fn reaches_edge(edge: &Edge, path: &str) -> bool {
    crate::change::reaches(&target_names(edge), &target_patterns(edge), path)
}

/// Every literal spelling of what `edge` targets that a change can name: the
/// target as the entry writes it and each list member. Sorted, with no
/// duplicate. An anchor's normalized patterns are not here: [`stated`] matches
/// each path against them, and every pattern matches its own text and every
/// path the resolver found under it. A document target's path is not here
/// either, because the one rule that reads [`Stated`] skips a document target
/// (#1520).
fn target_names(edge: &Edge) -> Vec<&str> {
    let mut names: Vec<&str> = std::iter::once(edge.raw_target.as_str())
        .chain(edge.raw_targets.iter().map(String::as_str))
        .collect();
    names.sort_unstable();
    names.dedup();
    names
}

/// One end of a relation instance, in the direction the relation declares.
///
/// [The check layer](../../../../docs/spec/check-layer.md#scope--the-declaration-everything-else-rests-on)
/// fixes an edge-scoped instance at "one relation instance **and both
/// endpoints**", and the front matter here is that clause read literally. It is
/// not the depth-1 boundary that [`Neighbour`] holds: a neighbourhood has as
/// many neighbours as the corpus wrote, so a front matter on each one would
/// make that grain a corpus view, while an edge has exactly two ends and the
/// read set already hashes both of them.
#[derive(Clone, Copy, Debug)]
pub struct EdgeEnd<'a> {
    /// The name of the document at this end, which is its path where its `id`
    /// is blank ([`headwater_graph::edges::name_of`]). It is a name to print
    /// and not an identifier to write: a rule whose patch writes an `id` reads
    /// the edge (#2910).
    pub id: &'a str,
    pub path: &'a str,
    pub kind: &'a str,
    facets: Option<&'a Mapping>,
    generated: bool,
    digest: Option<&'a str>,
}

impl<'a> EdgeEnd<'a> {
    /// The front matter of the document at this end, as its author wrote it.
    ///
    /// Nothing where the census carries no parsed document for the path, which
    /// is an absence rather than empty front matter: a rule that read the two
    /// as one would report a document nobody could open as one that declared
    /// nothing.
    pub fn facets(&self) -> Option<&'a Mapping> {
        self.facets
    }

    /// Whether this engine wrote the file at this end.
    ///
    /// The census's answer, carried here rather than re-derived: the marker has
    /// one predicate, `headwater_mark::carries_marker`, and the census is the
    /// one caller of it over a corpus. A rule that opened the marker key itself
    /// would be a second reading of which files this engine wrote, and the two
    /// could then disagree about one file.
    ///
    /// It rides beside [`EdgeEnd::facets`] because the two answer one question
    /// together. [Authoring and lifecycle](../../../../docs/spec/authoring-and-lifecycle.md) gives a generated document a warrant the engine derives
    /// and no declared one, so a rule holding the front matter alone reads an
    /// absence where there is an answer. [`headwater_doc::warrant_of`] is what
    /// takes the pair.
    pub fn generated(&self) -> bool {
        self.generated
    }

    /// The census's own digest of the bytes at this end, and nothing where
    /// the census read none.
    ///
    /// The same digest [`Digests::input`] carries into the read set, so a
    /// rule that compares it against a value recorded elsewhere — a
    /// committed observation snapshot, for [`crate::verification`] — is
    /// comparing against the exact bytes this run's read set already keys
    /// on, rather than opening the file a second time.
    pub fn digest(&self) -> Option<&'a str> {
        self.digest
    }
}

impl<'a> EdgeView<'a> {
    /// Build the view over the halves of one pair. It returns nothing when no
    /// half carries a direction, which is what an empty group produces. It
    /// returns rather than panics for the reason a check never panics: one bad
    /// group must not silence the rest of the corpus.
    ///
    /// The digests come from the census, because the walk that read a document
    /// is what recorded its digest. An edge carries no bytes of its own. It is
    /// declared inside the front matter of one of its endpoints, so hashing
    /// both endpoints covers the relation name, the target and every instance
    /// attribute on it.
    fn over(
        halves: &[&'a Edge],
        census: &'a Census,
        digests: &Digests,
        clock: Option<Date>,
        prior_of: impl Fn(&str) -> Option<Prior<'a>>,
        stated_of: impl Fn(&Edge) -> Stated,
    ) -> Option<Self> {
        let declared = halves
            .iter()
            .copied()
            .find(|edge| edge.direction == Direction::AsDeclared);
        let inverse = halves
            .iter()
            .copied()
            .find(|edge| edge.direction == Direction::Inverse);

        // The read set names the declaring end first, and the declared
        // direction wins when both ends wrote their half. So one pair reads
        // the same two documents in the same order whatever the verdict is.
        let anchor = declared.or(inverse)?;
        let mut reads = vec![digests.input(&anchor.source.path)];
        if let Target::Document { path, .. } = &anchor.target {
            // A self-edge is one file at both ends, and one instance counts
            // once against one document however many times it names it.
            if !reads.iter().any(|input| &input.path == path) {
                reads.push(digests.input(path));
            }
        }

        // The two ends, normalized once. An author may write either half, so
        // the document that declared the entry sits at the source end or at the
        // target end depending on the direction the graph resolved. Doing it
        // here rather than in each rule is what stops two rules from disagreeing
        // about which end of one edge is which.
        let ends = match &anchor.target {
            Target::Document { id, path, kind } => {
                let (writer_facets, writer_generated, writer_digest) =
                    read_at(census, &anchor.source.path);
                let writer = EdgeEnd {
                    id: anchor.source.name(),
                    path: &anchor.source.path,
                    kind: &anchor.source.kind,
                    facets: writer_facets,
                    generated: writer_generated,
                    digest: writer_digest,
                };
                let (other_facets, other_generated, other_digest) = read_at(census, path);
                let other = EdgeEnd {
                    id: headwater_graph::edges::name_of(id, path),
                    path,
                    kind,
                    facets: other_facets,
                    generated: other_generated,
                    digest: other_digest,
                };
                Some(match anchor.direction {
                    Direction::AsDeclared => (writer, other),
                    Direction::Inverse => (other, writer),
                })
            }
            _ => None,
        };

        Some(EdgeView {
            relation: anchor.declared.as_str(),
            declared,
            inverse,
            ends,
            declarer: read_at(census, &anchor.source.path).0,
            declarer_body_digest: body_digest_at(census, &anchor.source.path),
            declarer_prior: prior_of(&anchor.source.path),
            stated: stated_of(anchor),
            clock,
            reads,
            resolution: anchor.target.resolution(),
            end_neighbours: Vec::new(),
        })
    }

    /// The documents one relation away from either end that this check
    /// selected, and only for a check that declared `NEEDS_END_NEIGHBOURS`.
    ///
    /// Each one appears once for each end it neighbours, in source-end order
    /// and then in the order the edges arrived. An end of this instance can be
    /// a neighbour of the other end, and it appears here when the check
    /// selects it.
    pub fn end_neighbours(&self) -> &[EndNeighbour<'a>] {
        &self.end_neighbours
    }

    /// What the target of this edge bound to, for the cache key and for
    /// nothing else.
    ///
    /// It is taken from the same half the read set is taken from, so one
    /// instance names one binding however many documents wrote a half of it.
    /// At [`EdgeUnit::Pair`] both halves are documents by construction, and
    /// both are in the read set above. At [`EdgeUnit::Entry`] the half is the
    /// entry, and this is the only component of the key that names what its
    /// target string reached.
    fn resolution(&self) -> &str {
        &self.resolution
    }

    /// The relation this pair declares, after a name resolved to its type.
    pub fn relation(&self) -> &'a str {
        self.relation
    }

    /// The half written from the source end, when a document wrote it.
    pub fn declared_half(&self) -> Option<&'a Edge> {
        self.declared
    }

    /// The half written from the target end, when a document wrote it.
    pub fn inverse_half(&self) -> Option<&'a Edge> {
        self.inverse
    }

    /// The two ends of this relation instance, source first, in the direction
    /// the relation declares.
    ///
    /// Nothing when the far end is not a document: an anchor, a withheld target
    /// and an unbound one are all a relation with one endpoint, and there is no
    /// second document to read. At [`EdgeUnit::Pair`] that never happens, and at
    /// [`EdgeUnit::Entry`] it is most of what the unit exists to reach.
    pub fn ends(&self) -> Option<(EdgeEnd<'a>, EdgeEnd<'a>)> {
        self.ends
    }

    /// The front matter of the document that declared this instance's half,
    /// whatever the far end is.
    ///
    /// [`EdgeView::ends`] is nothing for an anchor target, because there is
    /// no second document. The declaring document is still there, it is
    /// already the first member of [`EdgeView::reads`], and a rule about an
    /// anchor edge can need what its author stated about it: its freshness
    /// facet, held against [`EdgeView::declarer_prior`], is what
    /// [`crate::suspect`] reads before it offers a fix that records a
    /// verification. Nothing where the census carries no parsed document for
    /// the path.
    pub fn declarer_facets(&self) -> Option<&'a Mapping> {
        self.declarer
    }

    /// The body digest of the document that declared this instance's half as
    /// it stands now, which is `headwater_doc::Document::body_digest`.
    ///
    /// The declaring document's bytes are already the first member of
    /// [`EdgeView::reads`], so this adds nothing to the key. Held against the
    /// `body_digest` of [`EdgeView::declarer_prior`], it says whether the text
    /// of the body moved in the change, which is what
    /// [`crate::body_changed`] reads (#2020). Nothing where the census carries
    /// no parsed document for the path.
    ///
    /// The digest is computed on this call and not when the view is made, so
    /// a run whose rules never ask computes none (#2226).
    pub fn declarer_body_digest(&self) -> Option<&'a str> {
        self.declarer_body_digest
            .map(headwater_doc::BodyDigest::get)
    }

    /// The injected date, and only for a check that declared `NEEDS_CLOCK`.
    pub fn now(&self) -> Option<Date> {
        self.clock
    }

    /// The version of the document that declared this instance's half as it
    /// stood before the change, and only for a check that declared
    /// `NEEDS_DECLARER_PRIOR`.
    ///
    /// Nothing in a run that carries no change, and nothing where the caller
    /// named a prior version this engine could not read. Both are a run in
    /// which the change states nothing about the document, so a rule reads the
    /// two alike. [`Prior::Unchanged`] is a change that does not carry the
    /// document.
    pub fn declarer_prior(&self) -> Option<Prior<'a>> {
        self.declarer_prior
    }

    /// Whether the change states that the author re-read the document that
    /// declared this instance's half, with a `verified` line, and only for a
    /// check that declared `NEEDS_DECLARER_PRIOR`.
    ///
    /// It is held apart from [`EdgeView::declarer_prior`] because it is not a
    /// version of the document: a rule that reads the prior version must not
    /// see it as one (#1376). False in a run that carries no change.
    pub fn declarer_verified(&self) -> bool {
        self.stated.document
    }

    /// Whether an `added` or a `prior` line of the change names this edge's
    /// target, or a path the target's pattern matches, other than the document
    /// that declares the edge (#2982), and only for a check that declared `NEEDS_DECLARER_PRIOR`. A re-verified document stamps an edge
    /// only where the person re-read what it reaches, because each edge
    /// carries its own `verified_revision` (#1520). False in a run that
    /// carries no change.
    pub fn target_named(&self) -> bool {
        self.stated.target
    }

    /// Whether a `verified\t<document>\t<target>` line of the change names
    /// this edge, and only for a check that declared `NEEDS_DECLARER_PRIOR`.
    /// It states that the person re-read this one edge, whatever the change
    /// says about the rest of the document (#1520). False in a run that
    /// carries no change.
    pub fn edge_verified(&self) -> bool {
        self.stated.edge
    }

    /// Whether the run asked for a baseline stamp with `--baseline`, and only
    /// for a check that declared `NEEDS_DECLARER_PRIOR` (#2016). It states no
    /// reading of this edge.
    pub fn baseline(&self) -> bool {
        self.stated.baseline
    }

    /// Everything the change states beside the prior version, for the cache
    /// key and for nothing else.
    pub(crate) fn stated(&self) -> Stated {
        self.stated
    }

    /// Both endpoints: [the check layer](../../../../docs/spec/check-layer.md) fixes an edge-scoped read set at "one relation
    /// instance **and both endpoints**", and coverage counts the instance
    /// against each of them.
    pub fn reads(&self) -> &[Input] {
        &self.reads
    }
}

/// Which end of a declared relation a document sits at.
///
/// An author may write either half, so the name in front matter does not say
/// this. The direction the graph resolved does.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum End {
    Source,
    Target,
}

/// One document one relation away, and the relation that reaches it.
#[derive(Clone, Copy, Debug)]
pub struct Neighbour<'a> {
    /// The relation type, after a name resolved to it. Never the name an author
    /// wrote, because the two halves of one pair write two different names.
    pub relation: &'a str,
    /// Which end of that relation the document at the centre sits at.
    pub end: End,
    pub path: &'a str,
    pub kind: &'a str,
    pub id: &'a str,
    /// The entry that declared this edge, wherever it was written.
    pub span: Span,
}

/// One edge the document at the center declared whose target the source
/// withheld under a declared export filter.
///
/// It is not a neighbour: nothing is at its far end that a rule could read.
/// It is not a dead edge either, because
/// [distribution and federation](../../../../docs/spec/distribution-and-federation.md)
/// rules that a withheld target is never a defect. A rule that counts the
/// edges a document has needs to tell the two apart, and
/// [`crate::evidence_absent`] skips with a reason where only a withheld edge
/// could have satisfied it (#2376).
#[derive(Clone, Copy, Debug)]
pub struct WithheldEdge<'a> {
    /// The relation type, as [`Neighbour::relation`].
    pub relation: &'a str,
    /// Which end of that relation the document at the center sits at.
    pub end: End,
    /// The entry that declared the edge.
    pub span: Span,
}

/// One document, and the documents one relation away from it.
///
/// The centre is a full document view. A neighbour is an identity and a kind
/// and nothing more: no front matter, no body. That is the depth-1 boundary,
/// and it is what stops this grain from becoming a corpus view with extra
/// steps.
pub struct NeighbourhoodView<'a> {
    path: &'a str,
    kind: &'a str,
    facets: &'a Mapping,
    resolved: &'a Mapping,
    neighbours: Vec<Neighbour<'a>>,
    withheld: Vec<WithheldEdge<'a>>,
    clock: Option<Date>,
    reads: Vec<Input>,
}

impl<'a> NeighbourhoodView<'a> {
    pub fn path(&self) -> &'a str {
        self.path
    }

    pub fn kind(&self) -> &'a str {
        self.kind
    }

    /// The front matter of the document at the centre, as its author wrote it.
    pub fn facets(&self) -> &'a Mapping {
        self.facets
    }

    /// The facets of the document at the centre as every other reader reads
    /// them: the front matter, with each value a bound shelf's folder supplies
    /// where the front matter states none (HW-DR-0139). See
    /// [`DocumentView::resolved`].
    pub fn resolved(&self) -> &'a Mapping {
        self.resolved
    }

    /// Every document one relation away, without repeats, in the graph's edge
    /// order.
    pub fn neighbours(&self) -> &[Neighbour<'a>] {
        &self.neighbours
    }

    /// Every edge the center declared whose target was withheld, in the
    /// graph's edge order. See [`WithheldEdge`].
    pub fn withheld(&self) -> &[WithheldEdge<'a>] {
        &self.withheld
    }

    /// The injected date, and only for a check that declared `NEEDS_CLOCK`.
    pub fn now(&self) -> Option<Date> {
        self.clock
    }

    /// The centre and every neighbour. A neighbour's kind is a fact its own
    /// front matter decided, so an edit to that file changes what this instance
    /// decided and has to invalidate it.
    pub fn reads(&self) -> &[Input] {
        &self.reads
    }
}

/// The corpus, as the one rule that reads it needs it.
///
/// The read set is every census row that **carries a document**, and that set
/// is the derivation rather than a choice. `Index::build` opens no file: it
/// reads the identifier facet of each row that carries a document, and a row
/// that carries none contributed nothing and could not have. A row the walk
/// never read has no digest either, and an input with no digest is one
/// [`crate::cache`] refuses to key at all, so a read set that held every row
/// would leave this instance permanently unkeyed and the barrier permanently
/// re-evaluated.
///
/// Every transition into and out of that set moves the key. A file that gains
/// front matter gains a row with a document. One that loses it leaves the set.
/// A new file arrives as a new input. An exclusion pattern is in the lock, and
/// the lock digest is a component of every key. So there is no edit to this
/// corpus that changes what this rule decides and leaves its key where it was.
pub struct CorpusView<'a> {
    identity: Option<&'a [headwater_graph::index::Reported]>,
    departed: &'a [Departed<'a>],
    unread: &'a [Unread<'a>],
    committed: &'a [Committed<'a>],
    added: &'a [&'a str],
    scope: Option<&'a [headwater_graph::scope::Reach]>,
    roots: Option<Named<'a>>,
    claims: Option<&'a crate::claim::Claims>,
    links: Option<&'a [headwater_graph::links::Link]>,
    mentions: Option<&'a [headwater_graph::mentions::Mention]>,
    anchors: Option<&'a crate::fragment::Anchors>,
    edges: Option<&'a [Edge]>,
    generated: Option<Vec<Generated<'a>>>,
    orphaned: Option<&'a std::collections::BTreeSet<String>>,
    unclaimed: Option<&'a std::collections::BTreeMap<String, Option<String>>>,
    unresolved: Option<Vec<Unresolved<'a>>>,
    unshelved: Option<Vec<&'a str>>,
    untyped_on_shelf: Option<Vec<crate::front_matter_missing::Missing<'a>>>,
    not_read: Option<Vec<crate::entry_unread::NotRead<'a>>>,
    reads: Vec<Input>,
}

/// Every census row whose resolution stopped because no shelf claims its
/// path, whether or not the file carries front matter, in census order.
fn unshelved(census: &Census) -> Vec<&str> {
    census
        .rows
        .iter()
        .filter(|row| {
            matches!(
                &row.outcome,
                Classification::Untyped(headwater_census::census::Untyped::Unresolved {
                    reason: headwater_census::resolve::Untyped::NoShelf,
                    ..
                })
            )
        })
        .map(|row| row.path.as_str())
        .collect()
}

/// One document that carries front matter and whose kind resolution stopped,
/// which the census counts as untyped and no document-scoped template reaches.
#[derive(Clone, Copy, Debug)]
pub struct Unresolved<'a> {
    pub path: &'a str,
    /// The step that stopped, as the census row states it.
    pub reason: &'a headwater_census::resolve::Untyped,
    /// Where the derivation anchored the stop. It is a span of the document
    /// for a discriminator that was read, and a span of the lock for one that
    /// was not, so a rule reads it together with the reason.
    pub span: Option<Span>,
}

/// One document the census classified as generated and resolved a kind for,
/// which is a document `headwater generate` writes the facets of.
#[derive(Clone, Copy, Debug)]
pub struct Generated<'a> {
    pub path: &'a str,
    /// The identifier the index read off it. A generated file that declares
    /// none is not here, because an edge names a document by its identifier.
    pub id: &'a str,
    pub kind: &'a str,
    /// Its front matter, as the last run of the emitter wrote it.
    pub facets: &'a Mapping,
}

impl<'a> CorpusView<'a> {
    /// Every edge of the graph, and only for a check that declared
    /// `NEEDS_GRAPH`.
    pub fn edges(&self) -> Option<&'a [Edge]> {
        self.edges
    }

    /// Every generated document with a kind, in census order, and only for a
    /// check that declared `NEEDS_GRAPH`.
    pub fn generated(&self) -> Option<&[Generated<'a>]> {
        self.generated.as_deref()
    }

    /// The marked files no output of the projection plan claims, and only for
    /// a check that declared `NEEDS_ORPHANED`.
    pub fn orphaned(&self) -> Option<&'a std::collections::BTreeSet<String>> {
        self.orphaned
    }

    /// The marked files at a path no declaration can write, with the kind
    /// each marker names, and only for a check that declared
    /// `NEEDS_UNCLAIMED`.
    pub fn unclaimed(&self) -> Option<&'a std::collections::BTreeMap<String, Option<String>>> {
        self.unclaimed
    }

    /// A view carrying nothing but the unclaimed marked files, for the tests
    /// of the rule that reads them. `cfg(test)` on [`CorpusView::only_links`]'s
    /// terms.
    #[cfg(test)]
    pub(crate) fn only_unclaimed(
        unclaimed: Option<&'a std::collections::BTreeMap<String, Option<String>>>,
    ) -> Self {
        CorpusView {
            identity: None,
            departed: &[],
            unread: &[],
            committed: &[],
            added: &[],
            scope: None,
            roots: None,
            claims: None,
            links: None,
            mentions: None,
            anchors: None,
            edges: None,
            generated: None,
            orphaned: None,
            unclaimed,
            unresolved: None,
            unshelved: None,
            untyped_on_shelf: None,
            not_read: None,
            reads: Vec::new(),
        }
    }

    /// Every document whose kind resolution stopped, in census order, and only
    /// for a check that declared `NEEDS_UNRESOLVED`.
    pub fn unresolved(&self) -> Option<&[Unresolved<'a>]> {
        self.unresolved.as_deref()
    }

    /// Every path under the corpus root that no shelf claims, with or
    /// without front matter, in census order, and only for a check that
    /// declared `NEEDS_UNSHELVED`.
    pub fn unshelved(&self) -> Option<&[&'a str]> {
        self.unshelved.as_deref()
    }

    /// Every census row that a shelf claims and that has no front matter, in
    /// census order, and only for a check that declared
    /// `NEEDS_UNTYPED_ON_SHELF`.
    pub fn untyped_on_shelf(&self) -> Option<&[crate::front_matter_missing::Missing<'a>]> {
        self.untyped_on_shelf.as_deref()
    }

    /// A view carrying nothing but the shelf rows with no front matter, for
    /// the tests of the rule that reads them, on
    /// [`CorpusView::only_unshelved`]'s terms.
    #[cfg(test)]
    pub(crate) fn only_untyped_on_shelf(
        untyped_on_shelf: Option<Vec<crate::front_matter_missing::Missing<'a>>>,
    ) -> Self {
        CorpusView {
            untyped_on_shelf,
            ..CorpusView::only_unresolved(None)
        }
    }

    /// A view carrying nothing but the paths no shelf claims, for the tests
    /// of the rule that reads them. `cfg(test)` on
    /// [`CorpusView::only_links`]'s terms.
    #[cfg(test)]
    pub(crate) fn only_unshelved(unshelved: Option<Vec<&'a str>>) -> Self {
        CorpusView {
            unshelved,
            ..CorpusView::only_unresolved(None)
        }
    }

    /// Every census row whose entry the census could not read, in census
    /// order, and only for a check that declared `NEEDS_UNREAD`.
    pub fn not_read(&self) -> Option<&[crate::entry_unread::NotRead<'a>]> {
        self.not_read.as_deref()
    }

    /// A view carrying nothing but the unread rows, for the tests of the rule
    /// that reads them. `cfg(test)` on [`CorpusView::only_links`]'s terms.
    #[cfg(test)]
    pub(crate) fn only_not_read(not_read: Option<Vec<crate::entry_unread::NotRead<'a>>>) -> Self {
        CorpusView {
            not_read,
            ..CorpusView::only_unresolved(None)
        }
    }

    /// What the identifier index could not make of any document, and only for
    /// a check that declared `NEEDS_PHASE_A`.
    ///
    /// It is the build's own answer rather than a second reading of the same
    /// front matter, which is [`DocumentView::phase_a`]'s reason and one more
    /// besides. Whether two documents claim one identifier is a judgment over
    /// both shelves of the index in one order, and a rule that re-derived it
    /// from the corpus would be a second definition of the defect that decides
    /// which of the two the graph already bound every edge to.
    pub fn identity(&self) -> Option<&'a [headwater_graph::index::Reported]> {
        self.identity
    }

    /// What the change named that no row of this corpus holds, and only for a
    /// check that declared `NEEDS_PRIOR`.
    ///
    /// Empty is a real answer for a run whose change named no such path. A run
    /// that has no change at all never reaches a view: the runner skips the
    /// instance with the reason, the way it does for a document-scoped rule
    /// that declared the same input.
    pub fn departed(&self) -> &[Departed<'a>] {
        self.departed
    }

    /// What the change named that no row of this corpus holds and whose prior
    /// version did not read, with the reason, and only for a check that
    /// declared `NEEDS_PRIOR` (HW-OBL-0127).
    ///
    /// The bytes of each entry that opened are in the read set, on the terms
    /// of [`CorpusView::departed`]. See
    /// [`crate::change::Change::unread`].
    pub fn unread(&self) -> &[Unread<'a>] {
        self.unread
    }

    /// Every document the change carries that a row holds, with the version
    /// that stood before the change, and only for a check that declared
    /// `NEEDS_PRIOR` (#1573).
    ///
    /// The current version of each is in the read set as a census row, and
    /// the prior digests are in the key: the runner writes them into it
    /// itself, because the read set names a path once and that path already
    /// carries its current digest. Without them a cached verdict over one
    /// tree would survive a change that names a different prior version (the
    /// corpus-grain form of HW-OBL-0117). See
    /// [`crate::change::Change::committed`].
    pub fn committed(&self) -> &[Committed<'a>] {
        self.committed
    }

    /// Every path an `added` line of the change names, in path order, and
    /// only for a check that declared `NEEDS_PRIOR` (#1573).
    ///
    /// A path here may have no census row, so the runner puts each one in the
    /// read set itself, with a digest over the line that names it. Without
    /// that a cached verdict would survive a later change that adds a file.
    /// See [`crate::change::Change::added`].
    pub fn added(&self) -> &[&'a str] {
        self.added
    }

    /// What each declared governed-scope pattern admits from the tree, as the
    /// graph build walked it, and only for a check that declared
    /// `NEEDS_GRAPH`.
    pub fn scope(&self) -> Option<&'a [headwater_graph::scope::Reach]> {
        self.scope
    }

    /// The corpus roots the graph build bound the edges under, and only for a
    /// check that declared `NEEDS_GRAPH`. A target the resolvers did not read
    /// fills its `{root}` from these
    /// ([`headwater_graph::anchors::fill_root`], #2497).
    pub fn roots(&self) -> Option<Named<'a>> {
        self.roots
    }

    /// The identifier claim store, and only for a check that declared
    /// `NEEDS_CLAIMS`.
    ///
    /// An empty store and no store are two different answers, and the option is
    /// the difference: a run whose scope did not admit the store receives
    /// `None`, and a repository that has minted nothing receives an empty
    /// [`crate::claim::Claims`]. The first is a rule reading what it did not
    /// declare and the second is a fact about a corpus.
    pub fn claims(&self) -> Option<&'a crate::claim::Claims> {
        self.claims
    }

    /// Every prose link the build bound and what each one resolved to, and only
    /// for a check that declared `NEEDS_LINKS`.
    ///
    /// It is the build's own set rather than a second reading of the same
    /// bodies, on [`CorpusView::identity`]'s terms: what counts as a prose
    /// link, which ones are somebody else's quotation, and what a destination
    /// normalizes to are all decisions [`headwater_graph::links`] already made,
    /// and the report already prints the answer.
    ///
    /// `None` is a run whose scope did not admit them, and an empty slice is a
    /// corpus that writes no prose link at all. See [`crate::link_path`].
    pub fn links(&self) -> Option<&'a [headwater_graph::links::Link]> {
        self.links
    }

    /// The first prose mention of each document by each other document, and
    /// only for a check that declared `NEEDS_MENTIONS`.
    ///
    /// `None` is a run whose scope did not admit them, and an empty slice is a
    /// corpus whose prose names no identifier of another document.
    pub fn mentions(&self) -> Option<&'a [headwater_graph::mentions::Mention]> {
        self.mentions
    }

    /// The heading anchors of every document of this corpus, and only for a
    /// check that declared `NEEDS_ANCHORS`.
    ///
    /// `None` is a run whose scope did not admit them. A corpus that writes no
    /// heading at all is an index that answers `false` for every fragment,
    /// which is a different thing and a real verdict.
    pub fn anchors(&self) -> Option<&'a crate::fragment::Anchors> {
        self.anchors
    }

    /// Every document this view was built over. See the type comment for why
    /// the set is the rows that carry a document rather than every row.
    pub fn reads(&self) -> &[Input] {
        &self.reads
    }

    /// A view carrying nothing but the links, for the tests of the one rule
    /// that reads them. It is `cfg(test)` so that no shipped path can build a
    /// view whose read set does not come from a census.
    #[cfg(test)]
    pub(crate) fn only_links(links: Option<&'a [headwater_graph::links::Link]>) -> Self {
        CorpusView {
            identity: None,
            departed: &[],
            unread: &[],
            committed: &[],
            added: &[],
            scope: None,
            roots: None,
            claims: None,
            links,
            mentions: None,
            anchors: None,
            edges: None,
            generated: None,
            orphaned: None,
            unclaimed: None,
            unresolved: None,
            unshelved: None,
            untyped_on_shelf: None,
            not_read: None,
            reads: Vec::new(),
        }
    }

    /// A view carrying nothing but the claim store, for the tests of the rule
    /// that reads it alone. `cfg(test)` on [`CorpusView::only_links`]'s terms.
    #[cfg(test)]
    pub(crate) fn only_claims(claims: Option<&'a crate::claim::Claims>) -> Self {
        CorpusView {
            identity: None,
            departed: &[],
            unread: &[],
            committed: &[],
            added: &[],
            scope: None,
            roots: None,
            claims,
            links: None,
            mentions: None,
            anchors: None,
            edges: None,
            generated: None,
            orphaned: None,
            unclaimed: None,
            unresolved: None,
            unshelved: None,
            untyped_on_shelf: None,
            not_read: None,
            reads: Vec::new(),
        }
    }

    /// A view carrying nothing but the stopped resolutions, for the tests of
    /// the rule that reads them. `cfg(test)` on [`CorpusView::only_links`]'s
    /// terms.
    #[cfg(test)]
    pub(crate) fn only_unresolved(unresolved: Option<Vec<Unresolved<'a>>>) -> Self {
        CorpusView {
            identity: None,
            departed: &[],
            unread: &[],
            committed: &[],
            added: &[],
            scope: None,
            roots: None,
            claims: None,
            links: None,
            mentions: None,
            anchors: None,
            edges: None,
            generated: None,
            orphaned: None,
            unclaimed: None,
            unresolved,
            unshelved: None,
            untyped_on_shelf: None,
            not_read: None,
            reads: Vec::new(),
        }
    }

    /// A view carrying the links and the anchors, for the tests of the rule
    /// that reads both. `cfg(test)` on [`CorpusView::only_links`]'s terms.
    #[cfg(test)]
    pub(crate) fn only_links_and_anchors(
        links: Option<&'a [headwater_graph::links::Link]>,
        anchors: Option<&'a crate::fragment::Anchors>,
    ) -> Self {
        CorpusView {
            identity: None,
            departed: &[],
            unread: &[],
            committed: &[],
            added: &[],
            scope: None,
            roots: None,
            claims: None,
            links,
            mentions: None,
            anchors,
            edges: None,
            generated: None,
            orphaned: None,
            unclaimed: None,
            unresolved: None,
            unshelved: None,
            untyped_on_shelf: None,
            not_read: None,
            reads: Vec::new(),
        }
    }
}

/// The digest of each document the census read, by path.
///
/// An edge-scoped view is built from the graph, and a digest is a fact the
/// census holds. This is the one lookup between them, so that no phase invents
/// a hash for a file the walk never read.
pub struct Digests {
    /// In the census's own order, which is path order, so a lookup is a binary
    /// search and never a scan of the corpus per edge.
    by_path: Vec<(String, Option<String>)>,
}

impl Digests {
    pub fn of(census: &Census) -> Self {
        Digests {
            by_path: census
                .rows
                .iter()
                .map(|row| (row.path.clone(), row.digest.clone()))
                .collect(),
        }
    }

    /// One input. A path the census never walked carries no digest, so nothing
    /// over it is keyed, which is the same answer as a file that was not read.
    pub fn input(&self, path: &str) -> Input {
        let digest = self
            .by_path
            .binary_search_by(|(known, _)| known.as_str().cmp(path))
            .ok()
            .and_then(|index| self.by_path[index].1.as_deref());
        Input::new(path, digest)
    }
}

/// What the census holds for one path: the front matter it parsed, whether
/// this engine wrote the file, and the digest of the bytes it read there.
///
/// Nothing for the front matter where the census parsed none, which is an
/// absence rather than empty front matter. `false` for the marker where the
/// census walked no such path at all, because a path outside the census is a
/// path this engine has no record of writing. Nothing for the digest on the
/// same terms: a path the walk never reached carries no bytes to hash.
///
/// The census is the one reader of the corpus, and this is the second lookup
/// into it from an edge-scoped view. [`Digests`] is the first, and it binary
/// searches the same list; the difference is that this one borrows out of the
/// census rather than copying, so it takes the census by reference at the point
/// of use instead of being built once.
///
/// One lookup returns all three facts rather than three functions searching
/// the same list, and the tuple is what [`EdgeEnd`] carries.
fn read_at<'a>(census: &'a Census, path: &str) -> (Option<&'a Mapping>, bool, Option<&'a str>) {
    let Ok(index) = census
        .rows
        .binary_search_by(|row| row.path.as_str().cmp(path))
    else {
        return (None, false, None);
    };
    let row = &census.rows[index];
    (
        row.document.as_ref().map(|document| &document.facets),
        matches!(row.outcome, Classification::Generated { .. }),
        row.digest.as_deref(),
    )
}

/// The body digest of the parsed document at `path`, by the lookup
/// [`read_at`] makes, and nothing where the census holds no parsed document
/// there (#2020).
fn body_digest_at<'a>(census: &'a Census, path: &str) -> Option<&'a headwater_doc::BodyDigest> {
    let index = census
        .rows
        .binary_search_by(|row| row.path.as_str().cmp(path))
        .ok()?;
    census.rows[index]
        .document
        .as_ref()
        .map(|document| document.lazy_body_digest())
}

/// Instantiate a document-scoped check over a census.
///
/// One instance per typed document the check generates over. An untyped row
/// has no kind and so no document instance, and the census already reports it
/// with its own outcome.
///
/// The graph is here for one reason. A check that declared `NEEDS_PHASE_A`
/// receives what the build could not make of *its* document. A row the census
/// classified as generated is not a typed row, so no instance is created over
/// one and no phase-A report about one reaches a rule. That is [the engine architecture](../../../../docs/spec/engine-architecture.md)'s
/// exemption holding at this grain, and not a second decision here: the
/// content of a generated file is a function of its emitter, and
/// `generate --check` holds it.
pub fn over_documents<C: DocumentCheck>(
    check: &C,
    census: &Census,
    graph: &Graph,
    ctx: &Context,
    cache: &mut Cache,
) -> Vec<Instance> {
    let scope = document_scope::<C>();
    // Bound once. The same value reaches the view and the key, which is what
    // makes a clock-reading check impossible to leave out of its own key.
    let clock = clock_for(scope, ctx);
    let mut instances = Vec::new();
    for row in &census.rows {
        let Classification::Typed { kind, derivation } = &row.outcome else {
            continue;
        };
        if !check.instantiates(kind) || !check.selects(&row.path) {
            continue;
        }
        // Bound once, before anything else about this row is read. A run with
        // no change reaches this arm for every instance of the rule, so the
        // skipped count of a full-corpus run is the instance count exactly, and
        // a reader can hold the two numbers against each other.
        let prior = match prior_for(scope, ctx, &row.path) {
            PriorFor::NotDeclared => None,
            PriorFor::Bound(prior) => Some(prior),
            PriorFor::Skip(why) => {
                cache.undecided();
                instances.push(Instance::skipped(
                    C::RULE,
                    Grain::Document,
                    vec![Input::new(&row.path, row.digest.as_deref())],
                    &why,
                ));
                continue;
            }
        };
        let Some(document) = &row.document else {
            cache.undecided();
            instances.push(Instance::skipped(
                C::RULE,
                Grain::Document,
                vec![Input::new(&row.path, row.digest.as_deref())],
                NO_DOCUMENT,
            ));
            continue;
        };

        let view = DocumentView {
            path: &row.path,
            digest: row.digest.as_deref(),
            kind,
            placed_on: derivation.steps.iter().find_map(|step| match step {
                Step::PlacementCarriesTheKind { shelf, .. } => Some(shelf.as_str()),
                _ => None,
            }),
            facets: &document.facets,
            resolved: row.facets().unwrap_or(&document.facets),
            derivation: Some(derivation),
            body: match C::NEEDS_BODY {
                true => Some(&document.body),
                false => None,
            },
            // Built per row and only where the trait asked for it, so a rule
            // that did not declare the input pays nothing and receives nothing.
            phase_a: match C::NEEDS_PHASE_A {
                true => Some(graph.about(&row.path)),
                false => None,
            },
            clock,
            prior,
            regime: None,
        };
        // The target of a document-scoped instance is the document, so the
        // path is its identity as well as its one input.
        let reads = view.reads();
        // No resolution: a document-scoped instance reads one document, and a
        // document is a corpus path that the read set above already names.
        // The prior version is the same binding the view holds, which is what
        // stops a cached verdict from surviving a change to the version it was
        // about.
        let outcome = cache.outcome(
            C::RULE,
            C::VERSION,
            scope,
            &row.path,
            &reads,
            clock,
            prior,
            Stated::NONE,
            None,
            || check.evaluate(&view),
        );
        instances.push(Instance::of(C::RULE, Grain::Document, reads, outcome));
        // Beside the verdict and never through [`Cache::outcome`]: the key
        // would be the key of the verdict above, so a warm run would serve its
        // findings a second time in place of this reason (#2666).
        if let Some(why) = check.unread(kind) {
            cache.undecided();
            instances.push(Instance::skipped(
                C::RULE,
                Grain::Document,
                vec![Input::new(&row.path, row.digest.as_deref())],
                &why,
            ));
        }
        // The prior version of the same document, where a control spares
        // `existing` for this rule and the change carries a version that
        // parsed. Never keyed, so it runs on a warm cache too (#2103).
        if let Some(pass) = cache.existing_for(C::RULE) {
            if let Some(before) = ctx
                .change()
                .and_then(|change| change.prior_document(&row.path))
            {
                let found = prior_findings(check, &view, before);
                pass.record(C::RULE, &row.path, found.as_deref());
            }
        }
    }
    instances
}

/// What `check` finds over `before`, the prior version of the document `now`
/// is a view of, and `None` where it cannot be run there.
///
/// A rule that reads phase A or the prior version is not run: phase A is the
/// current graph's, and the version before the prior one is not in the
/// change. Either would answer about a document other than the prior one, so
/// the finding blocks instead (#2103).
fn prior_findings<C: DocumentCheck>(
    check: &C,
    now: &DocumentView<'_>,
    before: &headwater_doc::Document,
) -> Option<Vec<crate::finding::Finding>> {
    if C::NEEDS_PHASE_A || C::NEEDS_PRIOR {
        return None;
    }
    // The prior version sits at the same path, so the folder supplies the
    // same values to it where it states none.
    let filled = now
        .derivation
        .and_then(|derivation| derivation.fill(&before.facets, before.block));
    let view = DocumentView {
        path: now.path,
        digest: None,
        kind: now.kind,
        placed_on: now.placed_on,
        facets: &before.facets,
        resolved: filled.as_ref().unwrap_or(&before.facets),
        derivation: now.derivation,
        body: match C::NEEDS_BODY {
            true => Some(&before.body),
            false => None,
        },
        phase_a: None,
        clock: now.clock,
        prior: None,
        regime: None,
    };
    match check.evaluate(&view) {
        Outcome::Passed => Some(Vec::new()),
        Outcome::Failed(found) => Some(found),
        Outcome::Skipped(_) => None,
    }
}

/// A document-scoped check that also reads a path outside the corpus root
/// that a language regime lists.
///
/// [HW-DR-0084](../../../../docs/decisions/0084-a-language-rule-reaches-front-door-prose-outside-the-corpus-root-and-no-other-rule-does.md)
/// clause 5 gives three rules such a path and no other rule. The trait is the
/// enforcement: [`over_outside_root`] takes only a check that implements it,
/// and only the three language rules do, so no registration can hand an
/// outside path to a fourth rule by calling the wrong runner.
pub trait OutsideCheck: DocumentCheck {
    /// The generation step for an outside path: whether this template binds
    /// the regime that lists it. It reads the taxonomy and never the file.
    fn binds_regime(&self, regime: &str) -> bool;
}

/// Instantiate a check over the paths outside the corpus root that a language
/// regime lists.
///
/// One instance per listed path whose regime the check binds. The view carries
/// the regime rather than a kind, and it carries no phase-A report, no clock
/// and no prior version: none of the three rules declares any of them, and a
/// path that is not a node has no phase-A report to carry. A check that
/// declared one would read `None` where it expects a value, so the runner
/// refuses the pairing at compile time with the assertion below.
///
/// The census holds these paths outside its rows, so they never reach
/// [`over_documents`] and never join the coverage denominator.
pub fn over_outside_root<C: OutsideCheck>(
    check: &C,
    census: &Census,
    cache: &mut Cache,
) -> Vec<Instance> {
    const {
        assert!(
            !C::NEEDS_PHASE_A && !C::NEEDS_CLOCK && !C::NEEDS_PRIOR,
            "an outside path carries no phase-A report, clock or prior version"
        );
    }
    let scope = document_scope::<C>();
    let mut instances = Vec::new();
    for row in &census.outside.rows {
        if !check.binds_regime(&row.regime) {
            continue;
        }
        let Some(document) = &row.document else {
            cache.undecided();
            instances.push(Instance::skipped(
                C::RULE,
                Grain::Document,
                vec![Input::new(&row.path, row.digest.as_deref())],
                row.unread.as_deref().unwrap_or(NO_DOCUMENT),
            ));
            continue;
        };
        let view = DocumentView {
            path: &row.path,
            digest: row.digest.as_deref(),
            kind: "",
            placed_on: None,
            // Front-door prose usually declares no facets, and the census
            // gives such a file an empty mapping. A file that does declare
            // some is read as written, and the scent facet reaches the rules
            // exactly as it does for a document under the root.
            facets: &document.facets,
            // No shelf binds a path outside the root, so the folder supplies
            // nothing.
            resolved: &document.facets,
            derivation: None,
            body: match C::NEEDS_BODY {
                true => Some(&document.body),
                false => None,
            },
            phase_a: None,
            clock: None,
            prior: None,
            regime: Some(&row.regime),
        };
        let reads = view.reads();
        let outcome = cache.outcome(
            C::RULE,
            C::VERSION,
            scope,
            &row.path,
            &reads,
            None,
            None,
            Stated::NONE,
            None,
            || check.evaluate(&view),
        );
        instances.push(Instance::of(C::RULE, Grain::Document, reads, outcome));
    }
    instances
}

/// Instantiate an edge-scoped check over a graph.
///
/// The unit comes off the trait, and it decides what one instance covers.
/// [`EdgeUnit::Pair`] groups the two reciprocal halves of one Q4 triple and
/// reaches no edge whose target is not a document, because `declared_triple`
/// returns nothing for one. [`EdgeUnit::Entry`] takes every declared edge as
/// written, which is the only unit that reaches a target that bound to
/// nothing.
///
/// One function rather than two, because the grouping is the only difference
/// and everything after it — the view, the read set, the key, the cache — has
/// to be the same for both. Two functions is where the two would drift.
///
/// `observations` is handed to every caller on [`over_corpus`]'s own terms for
/// `claims`: a check that does not set [`EdgeCheck::NEEDS_OBSERVATIONS`] pays
/// nothing for it and never sees it in its read set, and one that does gets
/// the snapshot's digest folded into its own per-instance key rather than only
/// into the run's top-level read set, which is where [#937](https://github.com/headwater-ai/headwater/issues/937)
/// found it missing.
pub fn over_edges<C: EdgeCheck>(
    check: &C,
    census: &Census,
    graph: &Graph,
    digests: &Digests,
    observations: &crate::observation::Observations,
    ctx: &Context,
    cache: &mut Cache,
) -> Vec<Instance> {
    let scope = edge_scope::<C>();
    let clock = clock_for(scope, ctx);
    // The edges arrive in path order, so the groups come out in a stable order
    // with no sort here. The index finds a key's group in constant time, and
    // the groups stay in the vector in the order their first edge arrived: a
    // search of every group for each edge was quadratic in the edges of a
    // document, once for each edge-scoped rule (#1968).
    let mut pairs: Vec<(String, Vec<&Edge>)> = Vec::new();
    let mut group_of: HashMap<String, usize> = HashMap::new();
    for edge in &graph.edges {
        let Some(key) = (match C::UNIT {
            EdgeUnit::Pair => edge
                .declared_triple()
                .and_then(
                    |(source, relation, target)| match check.instantiates(&relation) {
                        true => Some(format!("{source}\u{1f}{relation}\u{1f}{target}")),
                        false => None,
                    },
                ),
            // The authored triple, which the graph already holds to be unique
            // inside one document: a repeated one is `Problem::RepeatedTriple`
            // and declares no second edge. The name is the one an author wrote
            // rather than the relation it resolves to, because two halves of
            // one pair are two entries at this unit and they carry two names.
            EdgeUnit::Entry => match check.instantiates(&edge.declared) {
                true => {
                    let (source, name, target) = edge.triple();
                    Some(format!("{source}\u{1f}{name}\u{1f}{target}"))
                }
                false => None,
            },
        }) else {
            continue;
        };
        match group_of.get(&key) {
            Some(&group) => pairs[group].1.push(edge),
            None => {
                group_of.insert(key.clone(), pairs.len());
                pairs.push((key, vec![edge]));
            }
        }
    }

    // Built once for the rule, and only for a rule that reads the neighbours
    // of its ends: no other edge rule pays for it.
    let adjacency = C::NEEDS_END_NEIGHBOURS.then(|| Adjacency::of(graph));

    let mut instances = Vec::with_capacity(pairs.len());
    for (triple, halves) in &pairs {
        // One call per instance, and its result goes to the view and to the
        // cache key, as the clock's does.
        let declarer_prior = |path: &str| match (scope.needs_declarer_prior(), ctx.change()) {
            (true, Some(change)) => change.prior_of(path).ok(),
            _ => None,
        };
        let stated = |edge: &Edge| match (scope.needs_declarer_prior(), ctx.change()) {
            (true, Some(change)) => Stated {
                baseline: ctx.baseline(),
                ..stated(change, edge)
            },
            (true, None) => Stated {
                baseline: ctx.baseline(),
                ..Stated::NONE
            },
            _ => Stated::NONE,
        };
        let Some(mut view) = EdgeView::over(halves, census, digests, clock, declarer_prior, stated)
        else {
            continue;
        };
        // The triple is the identity Q4 gives an edge, and it is what tells
        // two instances apart that read the same two documents. One pair of
        // documents can carry two relations, and their read sets are equal.
        let mut reads = view.reads().to_vec();
        // The neighbours of each end that the rule selects, on
        // [`Scope::needs_end_neighbours`]'s terms. Each one's digest joins the
        // read set once, after the two endpoints and in the order the
        // neighbours are listed, so one pair reads the same documents in the
        // same order whatever the verdict is. An arrival or a departure
        // changes the members of the read set, and an edit changes a digest
        // in it, so either one moves the key.
        if let (Some(adjacency), Some((source, target))) = (&adjacency, view.ends()) {
            let mut selected = Vec::new();
            for (at, end) in [(End::Source, source), (End::Target, target)] {
                for neighbour in adjacency.of_path(end.path) {
                    // An anchor is not a document and has no digest to read.
                    if neighbour.path.is_empty() || !check.reads_neighbour(&neighbour) {
                        continue;
                    }
                    if !reads.iter().any(|input| input.path == neighbour.path) {
                        reads.push(digests.input(neighbour.path));
                    }
                    selected.push(EndNeighbour {
                        at,
                        neighbour,
                        facets: read_at(census, neighbour.path).0,
                        neighbours: adjacency.of_path(neighbour.path),
                    });
                }
            }
            view.end_neighbours = selected;
        }
        // The one input outside the two endpoints, added only where the check
        // declared it, on [`Scope::needs_claims`]'s own terms: an absent
        // snapshot adds nothing (it is not an input this run read), an
        // unreadable one adds the path with no digest (which `Cache::key`
        // refuses to key on, so the instance is evaluated fresh every run
        // until the file is readable again), and a read one adds its digest,
        // so an edit to `.headwater/observations.yml` is an edit this
        // instance's own key can see.
        if C::NEEDS_OBSERVATIONS {
            if let Some(digest) = observations.read_set_digest() {
                reads.push(Input::new(crate::observation::PATH, digest));
            }
        }
        // The one scope that reaches a resolver. See [`crate::cache`]: the
        // identity of an anchor edge is the same string on both sides of the
        // change that falsifies its verdict, so the binding is named in the key
        // beside it.
        let outcome = cache.outcome(
            C::RULE,
            C::VERSION,
            scope,
            triple,
            &reads,
            clock,
            // No prior version of the edge, for the reason the check layer (docs/spec/check-layer.md) gives: a
            // change names documents, and an edge is not one. What a change
            // says about the document that declared the edge is the one prior
            // an edge reads, and only where the check declared it. The key
            // writes it on `Scope::needs_declarer_prior`'s terms.
            view.declarer_prior(),
            view.stated(),
            Some(view.resolution()),
            || check.evaluate(&view),
        );
        instances.push(Instance::of(C::RULE, Grain::Edge, reads, outcome));
    }
    instances
}

/// Instantiate a neighbourhood-scoped check over a census and a graph.
///
/// One instance per typed document the check generates over, as at document
/// grain. What differs is the view and so the read set: the centre, plus every
/// document one relation away from it.
pub fn over_neighbourhoods<C: NeighbourhoodCheck>(
    check: &C,
    census: &Census,
    graph: &Graph,
    digests: &Digests,
    ctx: &Context,
    cache: &mut Cache,
) -> Vec<Instance> {
    let scope = neighbourhood_scope::<C>();
    let clock = clock_for(scope, ctx);
    let adjacency = Adjacency::of(graph);

    let mut instances = Vec::new();
    for row in &census.rows {
        let Classification::Typed { kind, .. } = &row.outcome else {
            continue;
        };
        if !check.instantiates(kind) {
            continue;
        }
        let Some(document) = &row.document else {
            cache.undecided();
            instances.push(Instance::skipped(
                C::RULE,
                Grain::Neighbourhood { depth: 1 },
                vec![Input::new(&row.path, row.digest.as_deref())],
                NO_DOCUMENT,
            ));
            continue;
        };

        let neighbours = adjacency.of_path(&row.path);
        let mut reads = vec![Input::new(&row.path, row.digest.as_deref())];
        // The paths already read, beside the list that keeps their order, so
        // that a document of many neighbours is not searched once for each of
        // them (#1968).
        let mut read_paths: HashSet<&str> = HashSet::from([row.path.as_str()]);
        for neighbour in &neighbours {
            // A bound-anchor neighbour carries the empty marker at `path`
            // rather than a real one (see `Adjacency::of`): there is no file
            // to hash, so it costs the read set nothing and its binding goes
            // into the resolution below instead.
            if !neighbour.path.is_empty() && read_paths.insert(neighbour.path) {
                reads.push(digests.input(neighbour.path));
            }
        }

        let view = NeighbourhoodView {
            path: &row.path,
            kind,
            facets: &document.facets,
            resolved: row.facets().unwrap_or(&document.facets),
            neighbours,
            withheld: adjacency.withheld_of_path(&row.path),
            clock,
            reads: reads.clone(),
        };
        // `Adjacency` now admits an anchor neighbour
        // ([#855](https://github.com/headwater-ai/headwater/issues/855)), so
        // this grain can reach one the same way `over_edges` already does, and
        // its key has to carry the binding the same way: `Some(view.resolution())`
        // there, `adjacency.anchor_resolution_of_path` here, folded over every
        // anchor this document's neighbours reach rather than at most one.
        let outcome = cache.outcome(
            C::RULE,
            C::VERSION,
            scope,
            &row.path,
            &reads,
            clock,
            None,
            Stated::NONE,
            adjacency.anchor_resolution_of_path(&row.path),
            || check.evaluate(&view),
        );
        instances.push(Instance::of(
            C::RULE,
            Grain::Neighbourhood { depth: 1 },
            reads,
            outcome,
        ));
    }
    instances
}

/// The target of the one instance a corpus-scoped check creates.
///
/// A target tells two instances apart that read the same documents. There is
/// one instance of a corpus-scoped rule, so this is a constant, and it is in
/// the key for the reason every other target is: it says what the instance was
/// about, and no read set says that.
const CORPUS: &str = "the corpus";

/// Instantiate a corpus-scoped check over a census and a graph.
///
/// One instance, whatever the corpus holds. That is the count [the check layer](../../../../docs/spec/check-layer.md) calls the
/// barrier count, and it is the tell that separates this grain from a
/// document-scoped rule with a wide read set: the instance count moves by one
/// and the read set moves by the size of the corpus.
pub fn over_corpus<C: CorpusCheck>(
    check: &C,
    census: &Census,
    graph: &Graph,
    claims: &crate::claim::Claims,
    ctx: &Context,
    cache: &mut Cache,
) -> Vec<Instance> {
    // A rule that reads the unclaimed set makes no instance where the caller
    // computed none, so the count states what was tested. See
    // `NEEDS_UNCLAIMED`.
    if C::NEEDS_UNCLAIMED && ctx.unclaimed().is_none() {
        return Vec::new();
    }
    let scope = corpus_scope::<C>();
    let mut reads: Vec<Input> = census
        .rows
        .iter()
        .filter(|row| row.document.is_some())
        .map(|row| Input::new(&row.path, row.digest.as_deref()))
        .collect();
    // The corpus-grained half of `prior_for`, and the same three answers. A
    // rule that did not declare the input receives nothing and pays nothing. A
    // rule that declared it and met a run with no change reports the skip
    // rather than an empty set, because "the change named no departed path" and
    // "there is no change" are the two readings that must not become one.
    let (departed, unread, committed, added) = match (C::NEEDS_PRIOR, ctx.change()) {
        (false, _) => (Vec::new(), Vec::new(), Vec::new(), Vec::new()),
        (true, Some(change)) => (
            change.departed(),
            change.unread(),
            change.committed(),
            change.added(),
        ),
        (true, None) => {
            cache.undecided();
            return vec![Instance::skipped(
                C::RULE,
                Grain::Corpus,
                reads,
                format!(
                    "{CHANGE_SCOPED_ONLY}: the prior version is available only in change-scoped \
                     evaluation, and this run carries no change"
                ),
            )];
        }
    };
    // The prior bytes of a departed path are an input this instance reads, so
    // they are in the read set and therefore in the key. Without them a verdict
    // about a document that left would survive the change that put it back.
    // The digest is over the version the caller named, which is the only
    // version of it this run ever saw.
    reads.extend(
        departed
            .iter()
            .map(|entry| Input::new(entry.path, Some(entry.digest))),
    );
    // The bytes of each unread departure that may have been a document are an
    // input too, for the same reason: without them a warm run would serve the
    // verdict from before the change that deleted it (HW-OBL-0127). A source
    // file is not one, because no change to its bytes can make it a document,
    // so a change that edits source moves no key here. A prior version that
    // did not open has no digest, and the instance then goes unkeyed, which is
    // the honest answer for an input this run could not read.
    reads.extend(
        unread
            .iter()
            .filter(|entry| entry.may_be_a_document())
            .map(|entry| Input::new(entry.path, entry.digest)),
    );
    // Each added path that no row carrying a document already lists, which is
    // every source file a change adds. The input is the manifest's statement
    // that the path was added, so its digest is over that line: the bytes of
    // the file decide nothing a rule here reads, and the line is what moves
    // when a later change adds a file. Without it a cached verdict would
    // survive the change that adds an ungoverned one (#1573). The gate never
    // trusts a change-scoped verdict, so it never compares this digest with
    // the bytes on disk.
    // One set of the listed paths, built only when the change adds something,
    // so the test is a lookup and never a scan of the corpus per added path.
    if !added.is_empty() {
        let listed: std::collections::BTreeSet<String> =
            reads.iter().map(|input| input.path.clone()).collect();
        for path in &added {
            if listed.contains(*path) {
                continue;
            }
            let digest = headwater_hash::digest(format!("added\t{path}").as_bytes());
            reads.push(Input::new(*path, Some(digest.as_str())));
        }
    }
    // The store, named in the read set with a digest. `readset.rs` says an
    // input a run read has to appear or the union is not a union, and
    // `cache.rs` refuses to key an instance carrying an input with no digest,
    // so a store named and not hashed would leave both claim rules permanently
    // re-evaluated. The path is a directory rather than a file, which is why
    // `headwater gate`'s reader answers for it specially.
    if C::NEEDS_CLAIMS {
        let digest = claims.digest();
        reads.push(Input::new(crate::claim::STORE, Some(digest.as_str())));
    }
    // Built here and only where the trait asked for it, so a rule that did not
    // declare the input pays nothing and receives nothing. It derives from the
    // rows already in `reads` above, which is why no input joins the read set
    // with it. See `NEEDS_ANCHORS`.
    let anchors = match C::NEEDS_ANCHORS {
        true => Some(crate::fragment::Anchors::of(census, &graph.sites)),
        false => None,
    };
    let view = CorpusView {
        identity: match C::NEEDS_PHASE_A {
            true => Some(&graph.index.defects),
            false => None,
        },
        departed: &departed,
        unread: &unread,
        committed: &committed,
        added: &added,
        // Walked by the graph build from the tree, on the terms of `edges`
        // below: the patterns are in the lock, and the lock is in every key.
        scope: match C::NEEDS_GRAPH {
            true => Some(&graph.scope),
            false => None,
        },
        // The roots the edges were bound under, so a prior target fills its
        // `{root}` as the resolvers filled a current one (#2497). No input
        // joins the read set with them, on the terms of `edges` below, which
        // were filled from the same roots: a root names the folder the census
        // walks, so a root that moves a document moves its path in the read
        // set above, and the prior digests are on their own lines. That does
        // not hold for an identifier, so roots that have them join the key on
        // the `roots` line below.
        roots: match C::NEEDS_GRAPH {
            true => Some(graph.named_roots()),
            false => None,
        },
        claims: match C::NEEDS_CLAIMS {
            true => Some(claims),
            false => None,
        },
        // No input joins the read set with them, because the links are
        // derived from the documents already listed above. What each one bound
        // to joins the key on a `resolution` line below, and the comment on
        // `NEEDS_LINKS` is where that is argued.
        links: match C::NEEDS_LINKS {
            true => Some(&graph.links),
            false => None,
        },
        // No input joins the read set with them, on the same argument. See
        // `NEEDS_MENTIONS`.
        mentions: match C::NEEDS_MENTIONS {
            true => Some(&graph.mentions),
            false => None,
        },
        anchors: anchors.as_ref(),
        // No input joins the read set with them either. See `NEEDS_GRAPH`.
        edges: match C::NEEDS_GRAPH {
            true => Some(&graph.edges),
            false => None,
        },
        generated: match C::NEEDS_GRAPH {
            true => Some(
                census
                    .rows
                    .iter()
                    .filter_map(|row| match (&row.outcome, &row.document) {
                        (
                            Classification::Generated {
                                kind: Some(kind), ..
                            },
                            Some(document),
                        ) => graph
                            .index
                            .typed
                            .iter()
                            .find(|node| node.path == row.path)
                            .map(|node| Generated {
                                path: &row.path,
                                id: &node.id,
                                kind,
                                facets: &document.facets,
                            }),
                        _ => None,
                    })
                    .collect(),
            ),
            false => None,
        },
        orphaned: match C::NEEDS_ORPHANED {
            true => Some(ctx.orphaned()),
            false => None,
        },
        unclaimed: match C::NEEDS_UNCLAIMED {
            true => ctx.unclaimed(),
            false => None,
        },
        // Only the rows that carry a document, which are the rows already in
        // `reads` above, so no input joins the read set with them. See
        // `NEEDS_UNRESOLVED`. A row with no front matter that no shelf claims
        // is also `Unresolved`, and it carries no document, so it is not here.
        unresolved: match C::NEEDS_UNRESOLVED {
            true => Some(
                census
                    .rows
                    .iter()
                    .filter(|row| row.document.is_some())
                    .filter_map(|row| match &row.outcome {
                        Classification::Untyped(
                            headwater_census::census::Untyped::Unresolved { reason, derivation },
                        ) => Some(Unresolved {
                            path: &row.path,
                            reason,
                            span: derivation.span,
                        }),
                        _ => None,
                    })
                    .collect(),
            ),
            false => None,
        },
        // Every row that no shelf claims, with a document or without one. A
        // row with no front matter is in no read set, so the set joins the
        // key below. See `NEEDS_UNSHELVED`.
        unshelved: C::NEEDS_UNSHELVED.then(|| unshelved(census)),
        // Every shelf row with no front matter. None carries a document, so
        // the set joins the key below. See `NEEDS_UNTYPED_ON_SHELF`.
        untyped_on_shelf: C::NEEDS_UNTYPED_ON_SHELF
            .then(|| crate::front_matter_missing::rows(census)),
        // Every row the census could not read. None carries a document, so
        // the set joins the key below. See `NEEDS_UNREAD`.
        not_read: C::NEEDS_UNREAD.then(|| crate::entry_unread::rows(census, ctx.tree_absent())),
        reads: reads.clone(),
    };
    // The orphan set, in the key and not in the read set. See
    // `NEEDS_ORPHANED`. The digest is over the sorted paths, one to a line,
    // so an empty set writes a line of its own and a rule that declared the
    // input never keys on its absence.
    let orphaned = C::NEEDS_ORPHANED.then(|| {
        let listing: String = ctx
            .orphaned()
            .iter()
            .map(|path| format!("{path}\n"))
            .collect();
        format!("orphaned {}", headwater_hash::digest(listing.as_bytes()))
    });
    // No clock. `CorpusCheck` declares none, so `clock_for` would have nothing
    // to bind and the key would carry nothing about a day. The first
    // corpus-scoped rule that reads a date brings the declaration with it, on
    // the terms the other three traits already state.
    //
    // No `prior` argument either, and this is the one place the two grains key
    // differently. A document-scoped instance is held against one version and
    // writes that one hash. A corpus-scoped one is held against a set. The
    // departed priors are in the read set above, because no row lists their
    // paths. The committed priors are not: a row already lists each of those
    // paths at its current digest, and the read set names a path once. So
    // their digests join the key here, on the `resolution` line, as one digest
    // over the sorted `committed <path> <digest>` lines. Without it two runs
    // over one tree whose manifests name different prior versions share a
    // key, and a cached pass survives the change that drops a `governs` entry
    // (#1573; HW-OBL-0117 is the edge-grain record of the same defect). A
    // rule that did not declare `NEEDS_PRIOR` writes no such line.
    let committed_key = C::NEEDS_PRIOR.then(|| {
        let listing: String = committed
            .iter()
            .map(|entry| format!("committed {} {}\n", entry.path, entry.digest))
            .collect();
        format!("committed {}", headwater_hash::digest(listing.as_bytes()))
    });
    // The unclaimed set, in the key on the orphan set's terms. See
    // `NEEDS_UNCLAIMED`. One line per file, with the kind its marker names,
    // because the finding prints the kind.
    let unclaimed = match (C::NEEDS_UNCLAIMED, ctx.unclaimed()) {
        (true, Some(set)) => {
            let listing: String = set
                .iter()
                .map(|(path, kind)| format!("{path}\t{}\n", kind.as_deref().unwrap_or("")))
                .collect();
            Some(format!(
                "unclaimed {}",
                headwater_hash::digest(listing.as_bytes())
            ))
        }
        _ => None,
    };
    // The paths no shelf claims, in the key on the orphan set's terms. See
    // `NEEDS_UNSHELVED`.
    let unshelved = C::NEEDS_UNSHELVED.then(|| {
        let mut paths = unshelved(census);
        paths.sort_unstable();
        let listing: String = paths.iter().map(|path| format!("{path}\n")).collect();
        format!("unshelved {}", headwater_hash::digest(listing.as_bytes()))
    });
    // The shelf rows with no front matter, in the key on the orphan set's
    // terms, one line for each with the path and the sentence the finding
    // prints. See `NEEDS_UNTYPED_ON_SHELF`.
    let untyped_on_shelf = C::NEEDS_UNTYPED_ON_SHELF.then(|| {
        let mut listing: Vec<String> = crate::front_matter_missing::rows(census)
            .iter()
            .map(crate::front_matter_missing::Missing::key_line)
            .collect();
        listing.sort_unstable();
        format!(
            "untyped-on-shelf {}",
            headwater_hash::digest(listing.concat().as_bytes())
        )
    });
    // The rows the census could not read, in the key on the orphan set's
    // terms, one line for each with every field the finding prints. See
    // `NEEDS_UNREAD`.
    let not_read = C::NEEDS_UNREAD.then(|| {
        let mut listing: Vec<String> = crate::entry_unread::rows(census, ctx.tree_absent())
            .iter()
            .map(crate::entry_unread::NotRead::key_line)
            .collect();
        listing.sort_unstable();
        format!(
            "unread {}",
            headwater_hash::digest(listing.concat().as_bytes())
        )
    });
    // What each prose link bound to, in the key on the orphan set's terms. See
    // `NEEDS_LINKS`. A binding to a file outside the corpus root, to a path
    // where nothing stands, or to a census row with no document is a fact
    // about the tree that no row of the read set carries, so creating or
    // deleting that file has to move the key here (#2454). One line for each
    // link, every binding tagged and none skipped: a line for a binding the
    // read set already covers moves no key that a document did not move.
    let bindings = C::NEEDS_LINKS.then(|| {
        let mut listing: Vec<String> = graph.links.iter().map(binding_line).collect();
        listing.sort_unstable();
        format!(
            "links {}",
            headwater_hash::digest(listing.concat().as_bytes())
        )
    });
    // How a declared site reads a link and an anchor (HW-DR-0179). A change
    // of `root` or `page_extension` moves a binding, and the `links` line
    // follows it, but a change of `anchors` moves no binding, so a rule that
    // reads links or anchors keys the sites themselves. With no site the line
    // is absent, and every key is the key of an engine that had no sites.
    let declared_sites = (C::NEEDS_LINKS || C::NEEDS_ANCHORS)
        .then(|| headwater_resolve::sites::digest(&graph.sites))
        .flatten()
        .map(|digest| format!("sites {digest}"));
    // The identifier of each root, with its path. Two identifiers can change
    // places while every path stays, and then no document moves and each
    // `{root:<id>}` edge binds somewhere else (#2842, HW-DR-0207). An edge
    // instance keys what its edge bound to. A corpus instance does not, so this
    // line is what moves its key. With no identifier the line is absent, and
    // every key is the key of an engine that had none.
    let named_roots = (C::NEEDS_GRAPH && !graph.root_ids.is_empty()).then(|| {
        let pairs = graph.root_ids.iter().zip(&graph.roots);
        let listing: String = pairs.map(|(id, root)| format!("{id}\t{root}\n")).collect();
        format!("roots {}", headwater_hash::digest(listing.as_bytes()))
    });
    let lines: Vec<String> = [
        named_roots,
        orphaned,
        unclaimed,
        unshelved,
        untyped_on_shelf,
        not_read,
        bindings,
        declared_sites,
        committed_key,
    ]
    .into_iter()
    .flatten()
    .collect();
    let resolution = (!lines.is_empty()).then(|| lines.join("\n"));
    let outcome = cache.outcome(
        C::RULE,
        C::VERSION,
        scope,
        CORPUS,
        &reads,
        None,
        None,
        Stated::NONE,
        resolution.as_deref(),
        || check.evaluate(&view),
    );
    vec![Instance::of(C::RULE, Grain::Corpus, reads, outcome)]
}

/// One line of the `links` resolution line: the citing path, the destination
/// as written, and what the build bound it to, tab-separated.
///
/// The tag is the binding's variant, with the census class for a corpus
/// binding, because the class decides whether `link.path.unresolved` reports
/// the link. `External` and `SameDocument` carry no path, and they are tagged
/// rather than skipped so that the listing states every link the rule reads.
fn binding_line(link: &headwater_graph::links::Link) -> String {
    use headwater_graph::links::Binding;
    let (tag, path) = match &link.binding {
        Binding::Corpus { path, class, .. } => (format!("corpus:{class}"), path.as_str()),
        Binding::Repository { path } => ("repository".to_string(), path.as_str()),
        Binding::Missing { path } => ("missing".to_string(), path.as_str()),
        Binding::Unnormalizable { .. } => ("unnormalizable".to_string(), ""),
        Binding::SameDocument => ("same-document".to_string(), ""),
        Binding::External => ("external".to_string(), ""),
    };
    format!(
        "{}\t{}\t{tag}\t{path}\n",
        link.source_path, link.destination
    )
}

/// Every document one relation away from each document, built once per run.
///
/// A pair that both ends declared produces two edges, and both of them reach
/// the same two documents by the same relation. So the entries are deduplicated
/// on the identity that a check reads — the relation, the end, and the far
/// document — and never on the edge, which would count one neighbour twice.
///
/// Each table is a map on the path, because a search of every document for
/// each edge was linear in the documents, and the dedup of a neighbour is a set
/// beside its list, because a search of every neighbour already pushed was
/// quadratic in the edges of one document (#1968). The list keeps the order
/// the edges arrived in, which is the order a rule reads.
struct Adjacency<'a> {
    by_path: HashMap<&'a str, Neighbours<'a>>,
    /// One folded string per document that declares at least one bound-anchor
    /// edge: every such anchor's own binding, in edge order, joined by `\n`.
    ///
    /// `EdgeView::resolution` carries one anchor's binding into an edge-scoped
    /// key (`over_edges`, `Some(view.resolution())`), because one `EdgeView` is
    /// at most one edge. A neighbourhood is depth 1 over as many edges as the
    /// document declares, so its key needs as many bindings, folded for the
    /// reason [HW-OBL-0117](../../../../docs/obligations/0117-a-cached-verdict-about-an-anchor-survives-the-change-that-falsifies-it.md)
    /// already gives an edge-scoped key one: the identity of a bound anchor is
    /// what it resolved to, not the string an author wrote, so a change to the
    /// binding with no change to any read-set byte still has to move the key.
    ///
    /// A withheld target folds in here too. A rule can read a withheld edge
    /// ([`NeighbourhoodView::withheld`]), and a withheld target that becomes
    /// a dead one moves no byte of the read set, so without its own binding in
    /// the key a warm run would serve the verdict the withheld edge decided
    /// (#2376).
    anchor_resolutions_by_path: HashMap<&'a str, String>,
    /// The withheld edges of each document that declared one.
    withheld_by_path: HashMap<&'a str, Vec<WithheldEdge<'a>>>,
}

/// The neighbours of one document in the order the edges arrived, and the
/// identity of each, so that a second edge to the same neighbour is found in
/// constant time.
#[derive(Default)]
struct Neighbours<'a> {
    list: Vec<Neighbour<'a>>,
    seen: HashSet<(&'a str, End, &'a str, &'a str)>,
}

impl<'a> Adjacency<'a> {
    fn of(graph: &'a Graph) -> Self {
        let mut adjacency = Adjacency {
            by_path: HashMap::new(),
            anchor_resolutions_by_path: HashMap::new(),
            withheld_by_path: HashMap::new(),
        };
        for edge in &graph.edges {
            match &edge.target {
                Target::Document { id, path, kind } => {
                    // The direction says which end of the *declared* relation
                    // each document sits at, whichever name its author reached
                    // for.
                    let (near, far) = match edge.direction {
                        Direction::AsDeclared => (End::Source, End::Target),
                        Direction::Inverse => (End::Target, End::Source),
                    };
                    adjacency.push(
                        &edge.source.path,
                        Neighbour {
                            relation: &edge.declared,
                            end: near,
                            path,
                            kind,
                            id,
                            span: edge.span,
                        },
                    );
                    adjacency.push(
                        path,
                        Neighbour {
                            relation: &edge.declared,
                            end: far,
                            path: &edge.source.path,
                            kind: &edge.source.kind,
                            id: &edge.source.id,
                            span: edge.span,
                        },
                    );
                }
                Target::Anchor {
                    anchor_kind,
                    normalized,
                    ..
                } => {
                    // An anchor never declares anything, so it is only ever
                    // the far end, and only the declaring document gets a
                    // neighbour: there is no anchor-side list to push the
                    // reciprocal onto
                    // ([#855](https://github.com/headwater-ai/headwater/issues/855)).
                    // `kind` and `id` are exactly what `Target::Anchor`
                    // already carries. `path` has no answer an anchor can
                    // give — it is not a document and the corpus assigns it
                    // no path — so it is the empty string, an absent marker
                    // rather than a real one: `Neighbour::path` is read for
                    // identity only inside `Adjacency::push`'s own dedup,
                    // which an empty string satisfies the same as any other
                    // value, and the one caller outside this module that
                    // reads it, `over_neighbourhoods`'s read-set loop, skips
                    // exactly this marker rather than asking `Digests` to
                    // hash it.
                    let near = match edge.direction {
                        Direction::AsDeclared => End::Source,
                        Direction::Inverse => End::Target,
                    };
                    adjacency.push(
                        &edge.source.path,
                        Neighbour {
                            relation: &edge.declared,
                            end: near,
                            path: "",
                            kind: anchor_kind,
                            id: normalized,
                            span: edge.span,
                        },
                    );
                    adjacency.push_resolution(&edge.source.path, edge.target.resolution());
                }
                Target::Withheld { .. } => {
                    // As an anchor, only the declaring document holds it.
                    let near = match edge.direction {
                        Direction::AsDeclared => End::Source,
                        Direction::Inverse => End::Target,
                    };
                    adjacency
                        .withheld_by_path
                        .entry(&edge.source.path)
                        .or_default()
                        .push(WithheldEdge {
                            relation: &edge.declared,
                            end: near,
                            span: edge.span,
                        });
                    adjacency.push_resolution(&edge.source.path, edge.target.resolution());
                }
                _ => continue,
            }
        }
        adjacency
    }

    fn push(&mut self, path: &'a str, neighbour: Neighbour<'a>) {
        let entry = self.by_path.entry(path).or_default();
        let identity = (
            neighbour.relation,
            neighbour.end,
            neighbour.path,
            neighbour.id,
        );
        if entry.seen.insert(identity) {
            entry.list.push(neighbour);
        }
    }

    fn push_resolution(&mut self, path: &'a str, resolution: String) {
        match self.anchor_resolutions_by_path.get_mut(path) {
            Some(existing) => {
                existing.push('\n');
                existing.push_str(&resolution);
            }
            None => {
                self.anchor_resolutions_by_path.insert(path, resolution);
            }
        }
    }

    fn of_path(&self, path: &str) -> Vec<Neighbour<'a>> {
        self.by_path
            .get(path)
            .map(|neighbours| neighbours.list.clone())
            .unwrap_or_default()
    }

    fn withheld_of_path(&self, path: &str) -> Vec<WithheldEdge<'a>> {
        self.withheld_by_path.get(path).cloned().unwrap_or_default()
    }

    /// Every bound anchor's own binding this document's neighbours reach, and
    /// every withheld target it declares, folded into one string for the
    /// cache key. `None` where none of this document's edges bind to an
    /// anchor or is withheld, so a document with no such edge costs the key
    /// nothing new.
    fn anchor_resolution_of_path(&self, path: &str) -> Option<&str> {
        self.anchor_resolutions_by_path
            .get(path)
            .map(String::as_str)
    }
}
