// SPDX-License-Identifier: Apache-2.0
//! `headwater generate`, and `--check` over what it wrote last time.
//!
//! [The engine architecture](../../../../docs/spec/engine-architecture.md#projections) gives
//! the contract in four lines. A projection is a generated artifact, the
//! taxonomy declares each one, `generate` writes it, and `generate --check`
//! fails when a committed output differs from what this corpus and this lock
//! produce now.
//!
//! # The kinds are two value sets, not one
//!
//! [The engine architecture](../../../../docs/spec/engine-architecture.md) names the kinds the engine implements,
//! [Q19](../../../../docs/spec/decisions.md) adds `transcription`, and
//! [AI integration](../../../../docs/spec/ai-integration.md#a-run-produces-a-snapshot-and-a-document)
//! adds `probe_result`. Collecting them for the meta-schema showed that they do
//! not form one set. Eleven are declarable: a taxonomy names the kind and the
//! output path, and
//! [principle 1](../../../../docs/spec/vision-and-scope.md#design-principles)
//! makes the path a schema decision. Two are engine-defined. [The assurance model](../../../../docs/spec/assurance-model.md) makes the
//! register "engine-defined and non-optional", and
//! [Q14](../../../../docs/spec/decisions.md#q14--discovery-surface) fixes the
//! corpus descriptor at `.headwater/corpus.json`. Both for the same reason: a
//! reader who must consult the taxonomy to find an artifact already knows what
//! the artifact would tell them. A declaration of either would put a second copy
//! of one artifact at a path the engine did not fix.
//!
//! So [`Kind`] carries all thirteen and [`Kind::declarable`] separates them.
//! The meta-schema's enum holds the eleven. The tenth is `verb_index`, and
//! [#257](https://github.com/headwater-ai/headwater/issues/257) added it: its
//! rows are the dispatch table of this binary and its empty cell is a verb that
//! no document describes. The eleventh is `consumer_surface`, and
//! [#1051](https://github.com/headwater-ai/headwater/issues/1051) added it: its
//! rows are the `surface` block of the taxonomy.
//!
//! # The marker is the record of the previous run
//!
//! [The `headwater generate` contract](../../../../docs/interfaces/headwater-generate.md#description):
//! "It refuses to overwrite a file that lacks the generated-file marker." The
//! sentence this engine was first built from added "and did not come from a
//! previous run". Read literally that is two permissions, and the second one
//! needs the engine to remember what it wrote. It does not need to. The marker in the file *is*
//! the record, and a manifest beside the file would be a second statement of one
//! fact, which is the drift
//! [principle 2](../../../../docs/spec/vision-and-scope.md#design-principles)
//! rules against. So this engine reads one permission from the bytes on disk:
//!
//! - the path holds nothing — write it,
//! - the path holds a file that carries the marker — overwrite it,
//! - the path holds anything else — refuse, and say which path.
//!
//! An authored document is never destroyed, which is the property the contract
//! asks the marker for.
//!
//! **Where the marker sits is the format's business, and it is found either
//! way.** A commented format carries it on the first line. JSON has no comment,
//! so the descriptor carries the same sentence in a top-level member, and
//! [`headwater_mark::carries_marker`] reads whichever of the two a path admits.
//! The alternative was to rule that a path the engine fixes needs no marker, and
//! that rule ends with this engine overwriting a file an adopter wrote by hand.
//!
//! The wording and the two rules live in `headwater-mark` rather than here,
//! because the census reads a marker too and it cannot depend on this crate.
//! That crate's header says why.
//!
//! # A marked file that no declaration writes
//!
//! The marker is a claim, and this verb is what tests it. A file inside the
//! corpus root that carries the marker is a file the census excuses from every
//! document check, so the line would otherwise be a self-service exemption: add
//! it to an authored document and nothing reports that document again. So a run
//! reads the census beside the plan, and a marked file that no output claims is
//! [`Orphaned`] — a stale artifact of a declaration that was removed or
//! repointed, or a marker somebody wrote by hand. Both are errors, and the
//! remedy for both is to delete the file or to restore the declaration.
//!
//! One marked file that no output claims is not an orphan: a file that the
//! consumer declaration states another repository generated, where the tree
//! bears the statement out (#2557). [`delivered`] says what a run holds the
//! statement to, and the report names each file that it accepts.
//!
//! # No output states when it was generated, and the export verb is where the
//! # exception lives
//!
//! `--check` compares bytes. A timestamp inside a generated file makes every run
//! differ from the last one, so the gate reports drift on a corpus nobody
//! touched. Every marker this module writes is therefore a function of the kind
//! alone. [Distribution and federation](../../../../docs/spec/distribution-and-federation.md) asks a *filtered export* to state "when it was generated", and
//! that sentence and this one cannot both hold for an artifact that `--check`
//! covers.
//!
//! They hold for different artifacts, which is what settles it. **The time is
//! injected and never read**, exactly as
//! [the check layer](../../../../docs/spec/check-layer.md#determinism-concretely)
//! injects the clock into a check rather than let one call a syscall. A
//! committed export is held to regeneration and gets no time, so `plan` passes
//! none. An export that leaves the repository is the artifact [distribution and federation](../../../../docs/spec/distribution-and-federation.md) is talking
//! about, and `headwater export --at <date>` supplies its time: to the output of
//! `--format`, and to a declared export that states `committed: false`, which
//! `headwater export` builds at publish time and no gate compares. Same corpus,
//! same lock, same injected clock, byte-identical output, in both cases.

use headwater_census::census::Census;
use headwater_census::resolve::{shelf_for, ShelfMatch};
use headwater_census::shelves::DeclarationError;
use headwater_check::paint::{dim, paint, visible, ColorMode, Role};
use headwater_query::{Document, Pointer, Surface};
use headwater_yaml::value::{Mapping, Value};
use headwater_yaml::Span;
use std::collections::BTreeSet;
use std::path::Path;

pub mod agent_rules;
pub mod consumer_surface;
mod copy;
pub mod delivered;
mod derived;
pub mod descriptor;
pub mod emitters;
pub mod export;
pub mod identity;
mod probe_result;
pub mod profile;
pub mod relation_view;
mod shelf_index;
mod shelf_sections;
pub mod site;
mod site_nav;
pub mod unclaimed;
mod verb_index;

pub use profile::{Admission, Clause, Emitter, Filter, Grain, Profile};

/// What the descriptor states that neither the graph nor the census holds.
///
/// Plain strings, and never the lock or the consumer declaration whole. The
/// descriptor states a few members of each, so this holds those members and no
/// more. [`headwater_census::walk::Corpus::declared`] takes the same posture
/// over the exclusions. The one type of the resolver here is
/// [`Site`](headwater_resolve::sites::Site), because a site has optional parts
/// that a tuple of strings would leave unnamed.
#[derive(Clone, Debug, Default)]
pub struct Identity {
    /// The corpus roots, as the consumer declaration wrote them, in the order
    /// it lists them (#2105).
    pub corpus_roots: Vec<String>,
    /// Each declared exclusion, with the reason it states.
    pub exclusions: Vec<(String, String)>,
    /// Each site that `corpus.sites` declares, in the order of the declaration,
    /// and nothing where it declares none (#2550).
    pub sites: Vec<headwater_resolve::sites::Site>,
    /// The taxonomy package the consumer took, and the version it pinned.
    pub package: String,
    pub version: String,
    /// The digest of the canonical taxonomy text: the "taxonomy lock hash"
    /// that a run reports beside its findings
    /// ([checks and cache](../../../../docs/subsystems/checks-and-cache.md)).
    pub lock: String,
    /// The digest of the bytes of the lock file, which an export states as
    /// `source.lock` (#2221). `None` where no lock file holds the taxonomy:
    /// a candidate of `taxonomy diff`, and a test that builds an identity by
    /// hand.
    pub lock_file: Option<String>,
}

impl Identity {
    /// The directory every path of the site is relative to: the deepest
    /// directory that holds every corpus root ([`headwater site`]).
    ///
    /// No root is the repository root, `""`, as an empty `corpus_root` was
    /// before. One root is that root in its normal form, so `docs`, `docs/`
    /// and `./docs` write one navigation, and `.` is the repository root
    /// (#2252, #2528). Several roots give
    /// their common directory, compared by whole directory name: `docs` and
    /// `docs-b` give `""`, never `docs`. MkDocs reads one `docs_dir`, so a site
    /// of several roots needs one directory that every `nav:` path starts
    /// from; taking the first root instead would write a navigation that names
    /// no page of the others and reads as complete (#2105).
    ///
    /// A root from a consumer declaration arrives in its normal form already.
    /// A caller that fills [`Identity`] by hand may write a root in another
    /// spelling, so each one is read through `headwater_resolve::roots::normal`
    /// here too: an empty segment and `.` are read away, and `..` takes one
    /// segment back. The resolver has already refused a root that climbs out
    /// of the repository.
    ///
    /// [`headwater site`]: ../../../../docs/interfaces/headwater-site.md#the-site-root
    pub fn site_root(&self) -> String {
        let normal: Vec<String> = self
            .corpus_roots
            .iter()
            .map(|root| headwater_resolve::roots::normal(root))
            .collect();
        let segments = |root: &'_ String| -> Vec<String> {
            root.split('/')
                .filter(|segment| !segment.is_empty())
                .map(str::to_string)
                .collect()
        };
        let (first, rest) = match normal.as_slice() {
            [] => return String::new(),
            [one] => return one.clone(),
            [first, rest @ ..] => (first, rest),
        };
        let mut common = segments(first);
        for root in rest {
            let other = segments(root);
            let shared = common
                .iter()
                .zip(&other)
                .take_while(|(a, b)| a == b)
                .count();
            common.truncate(shared);
        }
        common.join("/")
    }
}

#[cfg(test)]
mod site_root_tests {
    use super::Identity;

    fn site_root(roots: &[&str]) -> String {
        Identity {
            corpus_roots: roots.iter().map(|root| root.to_string()).collect(),
            ..Identity::default()
        }
        .site_root()
    }

    /// No root is the repository root, as an empty `corpus_root` was before.
    #[test]
    fn no_root_is_the_repository_root() {
        assert_eq!(site_root(&[]), "");
    }

    /// One root is the site root, so a corpus with one root writes the
    /// navigation it wrote before.
    #[test]
    fn one_root_is_the_site_root_as_declared() {
        assert_eq!(site_root(&["docs"]), "docs");
    }

    /// #2252 and #2528: one root in another spelling is the same site root,
    /// and the repository root is the empty site root that no root gives.
    #[test]
    fn one_root_is_read_in_its_normal_form() {
        for spelling in ["docs/", "./docs", "./docs/"] {
            assert_eq!(site_root(&[spelling]), "docs", "`{spelling}`");
        }
        for spelling in ["", ".", "./"] {
            assert_eq!(site_root(&[spelling]), "", "`{spelling}`");
        }
    }

    #[test]
    fn a_root_and_a_root_deeper_elsewhere_give_the_repository_root() {
        assert_eq!(site_root(&["docs", "svc/b/docs"]), "");
    }

    #[test]
    fn two_roots_under_one_directory_give_that_directory() {
        assert_eq!(
            site_root(&["contexts/a/docs", "contexts/b/docs"]),
            "contexts"
        );
    }

    /// The comparison is by whole directory name: `docs` is a prefix of
    /// `docs-b` as text, and it is not a directory that holds it.
    #[test]
    fn a_shared_prefix_of_characters_is_no_common_directory() {
        assert_eq!(site_root(&["docs", "docs-b"]), "");
    }

    /// Roots arrive as declared, so a `.` segment and a trailing slash are
    /// read away before the comparison.
    #[test]
    fn roots_are_compared_after_their_spelling_is_read_away() {
        assert_eq!(site_root(&["./a/x/", "a/y"]), "a");
    }
}

/// What a probe result is generated from, supplied by the caller for the reason
/// [`Identity`] is supplied: this module opens no file of its own.
///
/// The two members are two of the three inputs
/// [AI integration](../../../../docs/spec/ai-integration.md#a-probe-result-is-citable-because-each-of-its-three-inputs-is-a-committed-artifact)
/// makes a result a function of. The third is the grader version, which is the
/// version of the crate that evaluates them and is nothing a caller passes.
///
/// A caller that supplies neither gets a plan that says so. That is the whole
/// posture of [`Unwritten`]: a declaration that produced no file states why,
/// rather than being dropped.
#[derive(Clone, Debug, Default)]
pub struct Runs {
    /// Why nothing composed a selection to grade against, where a plan gave a
    /// reason.
    ///
    /// A plan that refuses returns from inside the loop that composes its
    /// selection, so it holds the probes it had read and none of the rest. A
    /// caller that read that list and dropped this one would grade over the
    /// probes a planner reached before it stopped, which is a denominator no
    /// document declares and which moves with the order the paths sort in.
    /// [`Runs::graded_against`] is what keeps the two apart.
    ///
    /// Private, with the two below, so that [`Runs::graded_against`] is the
    /// only writer of any of them. The defect this type was introduced to fix
    /// was a caller assigning `plan.selected` here and dropping the refusal
    /// beside it, and a private field is what makes that assignment
    /// unwritable rather than merely wrong.
    refusal: Option<headwater_probe::plan::Refusal>,
    /// The probes of this corpus, as `headwater probe plan` composed them.
    ///
    /// From the plan and never from the transcript, because a selection read
    /// out of a recorded run would let a transcript name its own denominator.
    /// It is the whole of what a plan composed or it is empty, and never a
    /// part: see [`Runs::graded_against`].
    selected: Vec<headwater_probe::plan::Selected>,
    /// The digest over the identifiers of [`Runs::selected`], as the plan
    /// computed it.
    ///
    /// Carried rather than recomputed here, because a second derivation of one
    /// value is two values that can disagree, and the one they would disagree
    /// about is the one a transcript is compared against.
    selection: String,
    /// The bytes of every committed transcript.
    ///
    /// A census row carries what it parsed rather than the source it parsed,
    /// and the intake reads fenced blocks out of the source. So the caller that
    /// walked the tree supplies them.
    pub transcripts: Vec<Transcript>,
    /// The committed observation snapshot, `.headwater/observations.yml`, as
    /// the caller read it. A `relation_view` cell states the entry that names
    /// its document and the freshness of a verification against it
    /// (HW-DR-0114). Empty for a caller that read none, which every cell then
    /// states as not observed.
    pub observations: headwater_check::Observations,
}

impl Runs {
    /// Hold these transcripts to the selection one plan composed.
    ///
    /// The plan carries a selection and a refusal at once, and this is where
    /// the two stop being carried at once. A refusal that
    /// [`headwater_probe::plan::Refusal::stops_a_grade`] names takes the
    /// selection with it, so this type never holds the part of a selection a
    /// planner managed before it gave up. Every caller that grades goes through
    /// here, so there is one place the rule lives.
    pub fn graded_against(&mut self, plan: &headwater_probe::Plan) {
        match plan.gradable() {
            Err(refusal) => self.refusal = Some(refusal.clone()),
            Ok(selected) => {
                self.selected = selected.to_vec();
                self.selection = plan.selection.clone();
            }
        }
    }

    /// Why nothing is graded here, where a plan gave a reason.
    pub fn refusal(&self) -> Option<&headwater_probe::plan::Refusal> {
        self.refusal.as_ref()
    }

    /// The whole selection a plan composed, or nothing at all.
    pub fn selected(&self) -> &[headwater_probe::plan::Selected] {
        &self.selected
    }
}

/// One committed transcript: where it is, and the bytes the caller read.
#[derive(Clone, Debug)]
pub struct Transcript {
    /// Relative to the repository root, in the form the census wrote it.
    pub path: String,
    pub source: String,
}

headwater_check::enumerated! {
    /// A projection kind.
    ///
    /// Twelve of them. Ten a taxonomy declares, and two the engine defines. See
    /// the module header for why that split exists.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum Kind {
        ShelfIndex,
        /// One heading, and therefore one anchor, for each document on a shelf.
        ShelfSections,
        RelationView,
        AgentRules,
        SiteNav,
        GraphExport,
        Template,
        Transcription,
        /// [AI integration](../../../../docs/spec/ai-integration.md): the verdicts the grader returned over one committed transcript,
        /// written as a document of the corpus.
        ProbeResult,
        /// #257: every verb the binary dispatches, and the contract that describes
        /// it where one exists. The rows come from the engine rather than from the
        /// graph, and the empty cell is the point of the artifact.
        VerbIndex,
        /// #1051: the consumer surface of HW-DR-0077, as a page an adopter reads.
        /// The rows are the `surface` block of the taxonomy and nothing else.
        ConsumerSurface,
        /// [The assurance model](../../../../docs/spec/assurance-model.md): the register, engine-defined and non-optional.
        CoverageReport,
        /// Q14: `.headwater/corpus.json`, engine-defined and non-optional.
        CorpusDescriptor,
    }
    /// Every kind, declarable or engine-defined, in declaration order.
    ///
    /// [`headwater_check::enumerated!`] writes it from the variants above, so a
    /// fourteenth variant is in it (HW-OBL-0172). `DECLARABLE` in the `impl`
    /// below is still a hand-kept list. [`unbuilt`] and [`Kind::name`] hold it
    /// only as far as their exhaustive `match` forces an author into this file.
    const ALL;
}

impl Kind {
    /// The name as a taxonomy writes it, and as a report prints it.
    pub fn name(self) -> &'static str {
        match self {
            Kind::ShelfIndex => "shelf_index",
            Kind::ShelfSections => "shelf_sections",
            Kind::RelationView => "relation_view",
            Kind::AgentRules => "agent_rules",
            Kind::SiteNav => "site_nav",
            Kind::GraphExport => "graph_export",
            Kind::Template => "template",
            Kind::Transcription => "transcription",
            Kind::ProbeResult => "probe_result",
            Kind::VerbIndex => "verb_index",
            Kind::ConsumerSurface => "consumer_surface",
            Kind::CoverageReport => "coverage_report",
            Kind::CorpusDescriptor => "corpus_descriptor",
        }
    }

    /// The label a navigation entry gives the page this kind writes, for a
    /// generated page that is neither a shelf index nor a document of the
    /// graph. `None` for every kind whose output a `site_nav` already reaches
    /// another way, or never lists.
    ///
    /// A fixed string, because such a page carries no front matter and no
    /// `name` facet to read one from, and a label is the title MkDocs serves.
    pub fn page_label(self) -> Option<&'static str> {
        match self {
            Kind::ConsumerSurface => Some("The consumer surface"),
            // A view in the Markdown format is a served page, and the label is
            // the matrix HW-DR-0114 names. A CSV or JSON view is no page, and
            // the plan offers the navigation only its Markdown outputs.
            Kind::RelationView => Some("The traceability matrix"),
            _ => None,
        }
    }

    /// Whether a taxonomy may declare this kind.
    ///
    /// The two that it may not are the two whose output path the engine fixes.
    pub fn declarable(self) -> bool {
        !matches!(self, Kind::CoverageReport | Kind::CorpusDescriptor)
    }

    /// The declarable kinds, in the order the meta-schema lists them.
    pub const DECLARABLE: [Kind; 11] = [
        Kind::ShelfIndex,
        Kind::ShelfSections,
        Kind::RelationView,
        Kind::AgentRules,
        Kind::SiteNav,
        Kind::GraphExport,
        Kind::Template,
        Kind::Transcription,
        Kind::ProbeResult,
        Kind::VerbIndex,
        Kind::ConsumerSurface,
    ];

    fn parse(text: &str) -> Option<Kind> {
        Kind::DECLARABLE
            .into_iter()
            .find(|kind| kind.name() == text)
    }
}

/// What a generated document declares about itself: the `identity` block.
///
/// Three scalars, and the block is closed at three. See
/// [`crate::identity`] for the argument, and the meta-schema for the same
/// argument in the place a taxonomy author reads.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeclaredIdentity {
    /// The identifier the generated document carries, which is the identifier
    /// every edge into it already names.
    pub id: String,
    /// The kind the generated document resolves to. A kind, and never a facet:
    /// what the front matter needs in order to resolve it is the shelf's
    /// business and this engine reads it from the shelf.
    pub kind: String,
    /// What the document is called, and `None` for a declaration that states
    /// none. A *role* and never a facet name, for the reason [`label`] gives:
    /// `title` means something in one taxonomy and nothing in the next, so the
    /// engine writes this under whichever facet the taxonomy puts in the `name`
    /// role. Without it every emitter that labels a document falls through to
    /// the identifier.
    pub name: Option<String>,
}

/// One entry of the `projections` block.
#[derive(Clone, Debug)]
pub struct Declaration {
    pub kind: Kind,
    /// The shelves this projection covers. Empty means every shelf, which is
    /// what a declaration with no `for` says.
    pub shelves: Vec<String>,
    pub output: String,
    /// The profile this entry belongs to, and the half of it this entry states.
    pub membership: profile::Membership,
    /// What the written file is, for a projection whose output is a document of
    /// the corpus. `None` for a projection that writes a list beside the corpus,
    /// which is every declaration that shipped before this member existed.
    pub identity: Option<DeclaredIdentity>,
    /// Whether the tree holds the written file. `false` says that
    /// `headwater export` builds it at publish time, so `generate` does not
    /// write it and `--check` does not compare it. [Distribution and federation](../../../../docs/spec/distribution-and-federation.md): "whether an export
    /// is committed is a schema decision and not an engine default". Read on a
    /// `graph_export` alone, and `true` for a declaration that states nothing.
    pub committed: bool,
    /// The labeled top-level sections of a `site_nav`, in declared order. Empty
    /// for every other kind, and for a `site_nav` that states none, which then
    /// writes the flat list it wrote before the member existed (#1681).
    pub sections: Vec<NavSection>,
    /// The shelves a `site_nav` lists in the reading order that
    /// [`headwater_query::Surface::by_precedence`] derives, rather than in path
    /// order. Empty for every other kind, and for a `site_nav` that states
    /// none, which keeps path order on every shelf as
    /// [HW-DR-0108](../../../../docs/decisions/0108-the-site-sidebar-lists-a-shelf-in-path-order-and-the-shelf-index-keeps-the-reading-order.md)
    /// states. [HW-DR-0117](../../../../docs/decisions/0117-the-specification-series-names-a-part-by-its-slug-and-carries-no-sequence.md)
    /// amends that record for a shelf whose files carry no number.
    pub precedence: Vec<String>,
    /// The chain and the format of a `relation_view` (HW-DR-0114). `None` for
    /// every other kind, which [`relation_view::read`] refuses `relations` on.
    pub view: Option<relation_view::View>,
    /// The byte budget of an agent-facing projection (HW-DR-0115). `None` for
    /// every kind but `agent_rules`, which [`budget`] refuses the member on,
    /// and for an `agent_rules` that states none. #2088 makes an agent-facing
    /// projection without one invalid. Since #2090 the emitter withholds the
    /// rules past it, and `projection.budget.exceeded` reports them: see
    /// [`agent_rules::measure`].
    pub budget: Option<Budget>,
    /// The heading text of the one section of each source that an
    /// `agent_rules` copies into its rule file
    /// ([HW-DR-0174](../../../../docs/decisions/0174-an-agent-rules-projection-may-copy-one-named-section-of-its-source-into-the-rule-file.md)).
    /// `None` for every other kind, which [`copy_section`] refuses the member
    /// on, and for an `agent_rules` that names none, which writes the pointer
    /// alone, byte for byte as before the member existed.
    pub copy_section: Option<String>,
    /// What each row of a `shelf_index` shows beyond its name
    /// ([HW-DR-0180](../../../../docs/decisions/0180-a-shelf-index-that-asks-for-it-heads-each-bound-folder-labels-a-document-by-identifier-and-name-and-marks-every-state-that-is-not-live.md)).
    /// The default for every other kind, which [`show`] refuses the member on,
    /// and for a `shelf_index` that states none, which writes the flat list of
    /// names byte for byte as before the member existed.
    pub show: Show,
    /// The one marked region of an authored file that a `shelf_sections`
    /// fills with the whole body of each document on its shelf
    /// ([HW-DR-0181](../../../../docs/decisions/0181-a-shelf-sections-projection-may-fill-a-marked-region-of-an-authored-document-with-the-full-text-of-each-document-on-its-shelf.md)).
    /// `None` for every other kind, which [`region`] refuses the member on,
    /// and for a `shelf_sections` that names none, which writes its whole file
    /// byte for byte as before the member existed.
    pub region: Option<String>,
}

/// The `show` member of a `shelf_index`: three independent asks, each `false`
/// where the declaration does not name it (#2378).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Show {
    /// A heading for each value of a facet that the shelf path binds, nested
    /// in pattern order.
    pub bound_facets: bool,
    /// The identifier beside the name, as `ID — name`.
    pub identifier: bool,
    /// A mark after every row whose state is not the live one.
    pub state: bool,
}

impl Show {
    /// The three values `show` may name, in the order a refusal lists them.
    pub const VALUES: [&'static str; 3] = ["bound_facets", "identifier", "state"];

    /// Whether the declaration asked for anything, which is whether its bytes
    /// may differ from an index that states no `show`.
    pub fn any(&self) -> bool {
        self.bound_facets || self.identifier || self.state
    }
}

/// The two figures of a `budget`, in bytes (HW-DR-0115).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Budget {
    /// What one written file may hold.
    pub per_file: u64,
    /// What every file of the declaration may hold together.
    pub aggregate: u64,
}

/// One labeled top-level entry of a `site_nav` (#1681).
///
/// A section holds shelves, or groups that hold shelves, so that a reader's
/// navigation can say which shelves belong together. `noindex` asks every page
/// of the section's shelves to carry a robots `noindex`, and the emitter writes
/// that as a list of directories beside `nav:`, which a site template reads.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NavSection {
    pub title: String,
    pub noindex: bool,
    pub body: NavSectionBody,
}

/// What a [`NavSection`] holds: shelves directly, or labeled groups of them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NavSectionBody {
    Shelves(Vec<String>),
    Groups(Vec<NavGroup>),
}

/// One labeled group of shelves inside a [`NavSection`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NavGroup {
    pub title: String,
    pub shelves: Vec<String>,
}

impl NavSection {
    /// Every shelf the section names, in declared order.
    pub fn shelves(&self) -> Vec<&str> {
        match &self.body {
            NavSectionBody::Shelves(shelves) => shelves.iter().map(String::as_str).collect(),
            NavSectionBody::Groups(groups) => groups
                .iter()
                .flat_map(|group| group.shelves.iter().map(String::as_str))
                .collect(),
        }
    }
}

impl Declaration {
    /// The emitter target this entry writes through.
    ///
    /// An entry that names no `format` takes the native export. The native
    /// graph JSON is the one format that serves an adopter with no external
    /// consumer at all, so this engine makes it the target a declaration falls
    /// back to rather than an error a declaration has to avoid. No document
    /// states this default. It is this engine's own choice.
    pub fn emitter(&self) -> Emitter {
        self.membership.emitter.unwrap_or(Emitter::Json)
    }
}

/// The `projections` block of a resolved taxonomy.
#[derive(Clone, Debug, Default)]
pub struct Projections {
    pub declared: Vec<Declaration>,
    /// Every declared export profile, in the order the entries first name each
    /// one. Assembled by [`profile::group`], which refuses a profile that two
    /// entries describe differently.
    pub profiles: Vec<Profile>,
    /// The `surface` block, which a `consumer_surface` projection renders.
    /// `None` for a taxonomy that declares no block.
    pub surface: Option<consumer_surface::Declared>,
    /// The corpus root's path below the top level of its git work tree, as
    /// `git rev-parse --show-prefix` prints it, such as `ctx/`. Empty at the
    /// top level and outside a work tree. Not read from the lock: the caller
    /// that opens the corpus fills it with [`Projections::under`], and only
    /// where an `agent_rules` is declared, because that is the one kind that
    /// writes outside the root (HW-DR-0128). [`agent_rules`] says what it
    /// moves.
    pub prefix: String,
    /// Whether this repository states that it does not commit
    /// [`descriptor::PATH`] (#2578). Not read from the lock: the caller that
    /// opens the corpus fills it with
    /// [`Projections::with_descriptor_committed`]. It names the departure, so
    /// that the default value is the default of the engine.
    pub descriptor_uncommitted: bool,
    /// Each generated file of another repository that the consumer
    /// declaration states this repository holds (#2557). Not read from the
    /// lock: the caller that opens the corpus fills it with
    /// [`Projections::with_delivered`]. See [`delivered`].
    pub delivered: Vec<headwater_resolve::delivered::Delivered>,
    /// Where this repository writes its overlay (#2759). Not read from the
    /// lock: the caller that opens the corpus fills it with
    /// [`Projections::with_overlay`].
    pub overlay: headwater_resolve::declared_overlay::Place,
}

impl Projections {
    /// These projections, for a root whose `git rev-parse --show-prefix` is
    /// `prefix`.
    pub fn under(self, prefix: String) -> Self {
        Projections { prefix, ..self }
    }

    /// These projections, for a repository that states whether it commits its
    /// corpus descriptor.
    pub fn with_descriptor_committed(self, committed: bool) -> Self {
        Projections {
            descriptor_uncommitted: !committed,
            ..self
        }
    }

    /// These projections, for a repository that states the generated files
    /// that another repository delivered to it.
    pub fn with_delivered(self, delivered: Vec<headwater_resolve::delivered::Delivered>) -> Self {
        Projections { delivered, ..self }
    }

    /// These projections, for a repository whose overlay is at `overlay`,
    /// which is the place that a report tells its reader to edit.
    pub fn with_overlay(self, overlay: headwater_resolve::declared_overlay::Place) -> Self {
        Projections { overlay, ..self }
    }

    /// Whether any declaration is an `agent_rules`, which is the one kind
    /// [`Projections::prefix`] moves, so that a caller asks git only then.
    pub fn declares_agent_rules(&self) -> bool {
        self.declared
            .iter()
            .any(|declaration| declaration.kind == Kind::AgentRules)
    }

    /// The profile of a name, which is what `--profile` selects.
    pub fn profile(&self, name: &str) -> Option<&Profile> {
        self.profiles.iter().find(|one| one.name == name)
    }
}

impl Projections {
    /// Read `projections` from the root of a resolved taxonomy.
    ///
    /// Optional at this layer, like `obligations`. A taxonomy that declares none
    /// is a corpus that generates nothing, and that is a true report of a
    /// package which has declared no derived artifact.
    ///
    /// A kind outside the value set is refused here as well as by the
    /// meta-schema. The meta-schema runs over sources and this runs over a lock,
    /// and a lock written before the value set closed would otherwise reach the
    /// emitter with a name no emitter answers to.
    pub fn read(root: &Mapping) -> Result<Self, Vec<DeclarationError>> {
        let mut errors = Vec::new();
        let mut out = Projections {
            surface: consumer_surface::Declared::read(root),
            ..Projections::default()
        };
        let Some(node) = root.get("projections") else {
            return Ok(out);
        };
        let Value::Seq(items) = &node.value else {
            return Err(vec![DeclarationError {
                message: format!(
                    "`projections` is {}, and it lists projections",
                    node.value.kind_name()
                ),
                span: node.span,
            }]);
        };
        // Every `agent_rules` output as declared, with its index, for the
        // refusal of two on one template after the loop.
        let mut rule_outputs = Vec::new();
        // Every `shelf_index` and `shelf_sections` entry, for the refusal of
        // two shelves whose files expand onto one path (#2445).
        let mut shelf_outputs = Vec::new();
        for (index, item) in items.iter().enumerate() {
            let Value::Map(body) = &item.value else {
                errors.push(DeclarationError {
                    message: format!(
                        "`projections.{index}` is {}, and a projection is a block",
                        item.value.kind_name()
                    ),
                    span: item.span,
                });
                continue;
            };
            let kind = match body.get("kind").and_then(|node| node.value.as_scalar()) {
                Some(scalar) => match Kind::parse(&scalar.text) {
                    Some(kind) => kind,
                    None => {
                        errors.push(DeclarationError {
                            message: format!(
                                "`projections.{index}.kind` is `{}`, which is not a kind a \
                                 taxonomy may declare. The declarable kinds are {}",
                                scalar.text,
                                names(&Kind::DECLARABLE)
                            ),
                            span: item.span,
                        });
                        continue;
                    }
                },
                None => {
                    errors.push(DeclarationError {
                        message: format!("`projections.{index}` states no `kind`"),
                        span: item.span,
                    });
                    continue;
                }
            };
            let Some(output) = body.get("output").and_then(|node| node.value.as_scalar()) else {
                errors.push(DeclarationError {
                    message: format!("`projections.{index}` states no `output`"),
                    span: item.span,
                });
                continue;
            };
            // A resolve fills every root, so this is a lock that an engine from
            // before the fill wrote (#2842, HW-DR-0207). That engine made a
            // folder with the name of the placeholder.
            if !matches!(
                headwater_resolve::roots::placeholder(&output.text),
                Ok(None)
            ) {
                errors.push(DeclarationError {
                    message: format!(
                        "`projections.{index}.output` is `{}`, and nothing filled the corpus \
                         root in it, so the lock is from an earlier engine. Run `headwater \
                         taxonomy resolve`",
                        output.text
                    ),
                    span: item.span,
                });
                continue;
            }
            // The census reads the marker only in these formats. A file at any
            // other extension would be generated and never censused as such, so
            // a copy that a repointed declaration left behind would be an
            // orphan nothing reports (#1344).
            if !headwater_mark::marks_format(&output.text) {
                errors.push(DeclarationError {
                    message: format!(
                        "`projections.{index}.output` is `{}`, and the census reads the \
                         generated-file marker only in a file ending in {}. Name an output \
                         with one of these extensions",
                        output.text,
                        headwater_mark::MARKED_FORMATS
                            .iter()
                            .map(|extension| format!("`.{extension}`"))
                            .collect::<Vec<_>>()
                            .join(", ")
                    ),
                    span: item.span,
                });
                continue;
            }
            let shelves = scalars(body, "for");
            // Read before the readers of each kind, so a `budget` on the wrong
            // kind is the refusal an author reads, and not whatever else that
            // kind's entry left out.
            let budget = match budget(body, kind, index) {
                Ok(budget) => budget,
                Err(message) => {
                    errors.push(DeclarationError {
                        message,
                        span: item.span,
                    });
                    continue;
                }
            };
            let copy_section = match copy_section(body, kind, index, &output.text) {
                Ok(copy_section) => copy_section,
                Err(message) => {
                    errors.push(DeclarationError {
                        message,
                        span: item.span,
                    });
                    continue;
                }
            };
            let show = match show(body, kind, index) {
                Ok(show) => show,
                Err(message) => {
                    errors.push(DeclarationError {
                        message,
                        span: item.span,
                    });
                    continue;
                }
            };
            if let Err(message) = filter_on(body, kind, index) {
                errors.push(DeclarationError {
                    message,
                    span: item.span,
                });
                continue;
            }
            if let Err(message) = ignored_keys(body, kind, index) {
                errors.push(DeclarationError {
                    message,
                    span: item.span,
                });
                continue;
            }
            let view = match relation_view::read(root, body, kind, index, &shelves, &output.text) {
                Ok(view) => view,
                Err(message) => {
                    errors.push(DeclarationError {
                        message,
                        span: item.span,
                    });
                    continue;
                }
            };
            let sections = match sections(body, kind, index, &shelves) {
                Ok(sections) => sections,
                Err(message) => {
                    errors.push(DeclarationError {
                        message,
                        span: item.span,
                    });
                    continue;
                }
            };
            let precedence = match precedence(body, kind, index) {
                Ok(precedence) => precedence,
                Err(message) => {
                    errors.push(DeclarationError {
                        message,
                        span: item.span,
                    });
                    continue;
                }
            };
            // A view's `format` is its own, `markdown`, `csv` or `json`, and
            // never an export emitter: `json` there would enroll the entry in
            // the emitter set of its profile, and `csv` would be refused as no
            // emitter at all. So the profile reader does not see it.
            let membership = match view.is_some() {
                true => {
                    let without = Mapping::new(
                        body.iter()
                            .filter(|entry| entry.key.value != "format")
                            .cloned()
                            .collect(),
                    );
                    profile::Membership::read(&without, index, item.span, &mut errors)
                }
                false => profile::Membership::read(body, index, item.span, &mut errors),
            };
            if let Err(message) = filter_facets(root, &membership.filter, kind, index, None) {
                errors.push(DeclarationError {
                    message,
                    span: item.span,
                });
                continue;
            }
            let identity = identity::read(body, kind, index, item.span, &mut errors);
            let committed = match committed(body, kind, index) {
                Ok(committed) => committed,
                Err(message) => {
                    errors.push(DeclarationError {
                        message,
                        span: item.span,
                    });
                    continue;
                }
            };
            let region = match region(
                body,
                kind,
                index,
                &output.text,
                &shelves,
                identity.is_some(),
            ) {
                Ok(region) => region,
                Err(message) => {
                    errors.push(DeclarationError {
                        message,
                        span: item.span,
                    });
                    continue;
                }
            };
            if matches!(kind, Kind::ShelfIndex | Kind::ShelfSections) {
                shelf_outputs.push(ShelfOutput {
                    index,
                    shelves: shelves.clone(),
                    output: output.text.clone(),
                    kind,
                    identity: identity.is_some(),
                    committed,
                    region: region.clone(),
                    span: item.span,
                });
            }
            if kind == Kind::AgentRules {
                rule_outputs.push((index, output.text.clone(), item.span));
                // A placeholder the emitter cannot fill would be text in a
                // file name (HW-DR-0171). `{dir}` is the per-directory form's,
                // which the plan polices whole (HW-DR-0140).
                for placeholder in agent_rules::placeholders(&output.text) {
                    if agent_rules::FILLED.contains(&placeholder) || placeholder == agent_rules::DIR
                    {
                        continue;
                    }
                    errors.push(DeclarationError {
                        message: format!(
                            "`projections.{index}.output` holds the placeholder `{placeholder}`, \
                             and an `agent_rules` output fills only `{{name}}`, `{{id}}` and \
                             `{{folder}}`, besides `{{dir}}` in the output `{{dir}}/AGENTS.md`. \
                             HW-DR-0171 refuses a placeholder the emitter cannot fill, rather \
                             than write it into a file name"
                        ),
                        span: item.span,
                    });
                }
            }
            out.declared.push(Declaration {
                kind,
                shelves,
                output: output.text.clone(),
                membership,
                identity,
                committed,
                sections,
                precedence,
                view,
                budget,
                copy_section,
                show,
                region,
            });
        }
        // Two `agent_rules` on one template would put two budgets on every
        // file it names, and each run would write the file under one and
        // prune it under the other (#2111). Two shelves can hold one stem, so
        // differing `for` lists do not keep the paths apart. Two templates
        // that differ and still meet on one path are the plan's to withhold.
        for (at, (index, output, span)) in rule_outputs.iter().enumerate() {
            if let Some((first, _, _)) = rule_outputs[..at]
                .iter()
                .find(|(_, earlier, _)| earlier == output)
            {
                errors.push(DeclarationError {
                    message: format!(
                        "`projections.{index}` and `projections.{first}` name the one output \
                         `{output}`, and both are `agent_rules`, so two budgets would govern one \
                         file. Give each its own output"
                    ),
                    span: *span,
                });
            }
        }
        errors.extend(shelf_path_clashes(root, &shelf_outputs));
        // The grouping runs over what read, so a taxonomy with one bad entry
        // reports that entry rather than a disagreement between it and the rest.
        if errors.is_empty() {
            let memberships: Vec<profile::Membership> = out
                .declared
                .iter()
                .map(|declaration| {
                    let mut membership = declaration.membership.clone();
                    // The filter of an `agent_rules` is its own. In a profile
                    // it would cut the `graph_export` of every unnamed entry,
                    // which reads the filter of `default` (HW-DR-0169).
                    if declaration.kind == Kind::AgentRules {
                        membership.filter = profile::Filter::default();
                    }
                    membership
                })
                .collect();
            match profile::group(&memberships) {
                Ok(profiles) => out.profiles = profiles,
                Err(found) => errors.extend(found),
            }
        }
        // A named profile is one audience, so a shelf projection in it that
        // states no filter takes the profile's (#2397). `default` passes none
        // on, by the owner's ruling on #2397: an entry that names no profile
        // prints what it printed before unless it states a filter of its own.
        // A `graph_export` is not filled here. It reads the profile's filter
        // already, in every profile, `default` included (HW-DR-0169).
        if errors.is_empty() {
            for (index, declaration) in out.declared.iter_mut().enumerate() {
                if !inherits(declaration) {
                    continue;
                }
                let Some(profile) = out
                    .profiles
                    .iter()
                    .find(|profile| profile.name == declaration.membership.name)
                else {
                    continue;
                };
                if profile.filter.is_empty() {
                    continue;
                }
                // The filter was written on another entry, and a filter on a
                // `graph_export` has had no facet name checked at read. Read it
                // here as this entry's, or an inherited clause over an
                // undeclared facet would make this entry admit nothing.
                if let Err(message) = filter_facets(
                    root,
                    &profile.filter,
                    declaration.kind,
                    index,
                    Some(&profile.name),
                ) {
                    errors.push(DeclarationError {
                        message,
                        span: declaration.membership.span,
                    });
                    continue;
                }
                declaration.membership.filter = profile.filter.clone();
            }
        }
        match errors.is_empty() {
            true => Ok(out),
            false => Err(errors),
        }
    }
}

/// The `committed` member of one projection, `true` where it is absent.
///
/// `false` is taken by three kinds, each read by a build step that runs
/// `headwater export`. A `graph_export` is the first (#1261). A `shelf_index`
/// and a `site_nav` are the other two (HW-DR-0154): each holds one row for each
/// document, so two pull requests that each add the next document of a
/// numbered shelf change one place of it and conflict. A `shelf_index` keeps a
/// pointer page at its path, so a link to it still resolves in the tree, and a
/// `site_nav` writes nothing there. `false` is refused on every other kind,
/// because each is read in the tree: a verb index and a consumer surface are
/// pages a reader opens, and a projection with an `identity` is a document of
/// the corpus. The meta-schema refuses a value that is not a boolean over the
/// sources, and this refuses it over a lock for the reason
/// [`Projections::read`] gives.
/// The kinds that take `committed: false`. See [`committed`].
pub const UNCOMMITTABLE: &[Kind] = &[Kind::GraphExport, Kind::ShelfIndex, Kind::SiteNav];

fn committed(body: &Mapping, kind: Kind, index: usize) -> Result<bool, String> {
    let Some(node) = body.get("committed") else {
        return Ok(true);
    };
    let committed = match node.value.as_scalar().map(|scalar| scalar.text.as_str()) {
        Some("true") => true,
        Some("false") => false,
        _ => {
            return Err(format!(
                "`projections.{index}.committed` is not `true` or `false`"
            ))
        }
    };
    match committed || UNCOMMITTABLE.contains(&kind) {
        true => Ok(committed),
        false => Err(format!(
            "`projections.{index}` is a `{}` and states `committed: false`, and only a {} \
             takes that member. Every other kind is read in the tree, so its file is committed",
            kind.name(),
            UNCOMMITTABLE
                .iter()
                .map(|kind| format!("`{}`", kind.name()))
                .collect::<Vec<_>>()
                .join(", a ")
        )),
    }
}

/// The `budget` member of one projection, `None` where it is absent
/// (HW-DR-0115).
///
/// Only an `agent_rules` takes it, because only an agent-facing projection
/// writes what an agent loads into its context, and the budget is what bounds
/// that load. The meta-schema cannot say "on one kind", so the refusal of every
/// other kind is here. The meta-schema refuses a figure that is not an integer
/// over the sources, and this refuses one that is not a positive integer over
/// a lock, for the reason [`Projections::read`] gives: a zero budget admits no
/// file at all, which no declaration means.
fn budget(body: &Mapping, kind: Kind, index: usize) -> Result<Option<Budget>, String> {
    let Some(node) = body.get("budget") else {
        return Ok(None);
    };
    if kind != Kind::AgentRules {
        return Err(format!(
            "`projections.{index}` is a `{}` and states `budget`, and only an `agent_rules` \
             takes `budget`. A budget bounds what an agent loads, and no other kind writes \
             for an agent",
            kind.name()
        ));
    }
    let Value::Map(figures) = &node.value else {
        return Err(format!(
            "`projections.{index}.budget` is {}, and a budget is a block of `per_file` and \
             `aggregate`",
            node.value.kind_name()
        ));
    };
    let figure = |key: &str| -> Result<u64, String> {
        let text = figures
            .get(key)
            .and_then(|node| node.value.as_scalar())
            .map(|scalar| scalar.text.as_str());
        match text.and_then(|text| text.parse::<u64>().ok()) {
            Some(bytes) if bytes > 0 => Ok(bytes),
            _ => Err(format!(
                "`projections.{index}.budget.{key}` is {}, and a budget figure is a positive \
                 whole number of bytes",
                match text {
                    Some(text) => format!("`{text}`"),
                    None => "absent".to_string(),
                }
            )),
        }
    };
    let per_file = figure("per_file")?;
    let aggregate = figure("aggregate")?;
    // Equal is coherent, because one rule may fill the whole aggregate. More
    // is not: every file larger than `aggregate` is pruned whatever `per_file`
    // says, so the figure states a bound that never applies (#2111).
    if per_file > aggregate {
        return Err(format!(
            "`projections.{index}.budget.per_file` is {per_file}, which is more than \
             `aggregate` {aggregate}, and one file cannot hold more than every file together. \
             Lower `per_file` to {aggregate} or less, or raise `aggregate`"
        ));
    }
    Ok(Some(Budget {
        per_file,
        aggregate,
    }))
}

/// The `copy_section` member of one projection, `None` where it is absent
/// ([HW-DR-0174](../../../../docs/decisions/0174-an-agent-rules-projection-may-copy-one-named-section-of-its-source-into-the-rule-file.md)).
///
/// Only an `agent_rules` takes it, for the reason only one takes `budget`: no
/// other kind writes for an agent. The per-directory output refuses it too,
/// because a file there holds one list entry for each source in a directory
/// (HW-DR-0140), and a section in each entry would put the text of several
/// documents into one file. An empty name matches no heading anybody meant.
fn copy_section(
    body: &Mapping,
    kind: Kind,
    index: usize,
    output: &str,
) -> Result<Option<String>, String> {
    let Some(node) = body.get("copy_section") else {
        return Ok(None);
    };
    if kind != Kind::AgentRules {
        return Err(format!(
            "`projections.{index}` is a `{}` and states `copy_section`, and only an \
             `agent_rules` takes `copy_section`. It copies a section of a source into the \
             rule file an agent loads, and no other kind writes for an agent",
            kind.name()
        ));
    }
    let Some(name) = node.value.as_scalar() else {
        return Err(format!(
            "`projections.{index}.copy_section` is {}, and it names one heading as its text",
            node.value.kind_name()
        ));
    };
    let name = name.text.trim();
    if name.is_empty() {
        return Err(format!(
            "`projections.{index}.copy_section` is empty, and it names one heading as its \
             text, such as `Requirements`"
        ));
    }
    if agent_rules::per_directory(output) {
        return Err(format!(
            "`projections.{index}` states `copy_section`, and the output \
             `{{dir}}/AGENTS.md` writes one list entry for each source (HW-DR-0140), so a \
             copied section would put the text of several documents into one file. \
             HW-DR-0174 refuses it there. Declare a `.github/instructions/` or a \
             `.claude/rules/` output, or drop `copy_section`"
        ));
    }
    Ok(Some(name.to_string()))
}

/// The `region` member of one projection, `None` where it is absent
/// ([HW-DR-0181](../../../../docs/decisions/0181-a-shelf-sections-projection-may-fill-a-marked-region-of-an-authored-document-with-the-full-text-of-each-document-on-its-shelf.md)).
///
/// Only a `shelf_sections` takes it, and only over one shelf into one
/// authored Markdown file. Each refusal is a shape the writer could not hold:
/// `{shelf}` and several shelves write several files, and an `identity`
/// writes front matter into a file whose author already wrote it. [`committed`]
/// already refuses `committed: false` on a `shelf_sections`.
/// The name is held to the marker grammar of HW-DR-0126, so a name that no
/// marker can carry is refused here and not at the first write.
fn region(
    body: &Mapping,
    kind: Kind,
    index: usize,
    output: &str,
    shelves: &[String],
    identity: bool,
) -> Result<Option<String>, String> {
    let Some(node) = body.get("region") else {
        return Ok(None);
    };
    if kind != Kind::ShelfSections {
        return Err(format!(
            "`projections.{index}` is a `{}` and states `region`, and only a `shelf_sections` \
             takes `region`. It fills one marked region of an authored file with the documents \
             of one shelf",
            kind.name()
        ));
    }
    let Some(name) = node.value.as_scalar() else {
        return Err(format!(
            "`projections.{index}.region` is {}, and it names one region of the output file",
            node.value.kind_name()
        ));
    };
    let name = name.text.trim();
    if !headwater_graph::anchors::is_region_name(name) {
        return Err(format!(
            "`projections.{index}.region` is `{name}`, and a region name opens with a letter or \
             a digit and holds only letters, digits, `_`, `.` and `-`, as the marker \
             `headwater:region <name>` reads it (HW-DR-0126)"
        ));
    }
    let refuse = |why: &str| {
        Err(format!(
            "`projections.{index}` states `region`, and {why}. HW-DR-0181 fills one region of \
             one authored file with the documents of one shelf"
        ))
    };
    if output.contains(shelf_index::SHELF) {
        return refuse("its output holds `{shelf}`, which writes one file for each shelf");
    }
    if shelves.len() != 1 {
        return refuse(&format!(
            "its `for` names {} shelves. Name exactly one",
            shelves.len()
        ));
    }
    if identity {
        return refuse(
            "it states `identity`, and the authored file already carries its own front matter",
        );
    }
    let markdown = std::path::Path::new(output)
        .extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| matches!(extension, "md" | "markdown"));
    if !markdown {
        return refuse(&format!(
            "its output `{output}` is not a Markdown file, which is the one format whose region \
             this engine fills"
        ));
    }
    Ok(Some(name.to_string()))
}

/// The `show` member of one projection, all `false` where it is absent
/// ([HW-DR-0180](../../../../docs/decisions/0180-a-shelf-index-that-asks-for-it-heads-each-bound-folder-labels-a-document-by-identifier-and-name-and-marks-every-state-that-is-not-live.md)).
///
/// Only a `shelf_index` takes it. A `shelf_sections` already heads each
/// document with its name and links its identifier, and every other kind
/// writes no row of a shelf. The meta-schema closes the value set, and this
/// reader states the refusal in the engine's words for a source that the
/// meta-schema did not read first. It takes no facet name: the folder binding
/// is the one way a shelf is partitioned (HW-DR-0139), and #2263 removed the
/// member that grouped by a named facet.
fn show(body: &Mapping, kind: Kind, index: usize) -> Result<Show, String> {
    let Some(node) = body.get("show") else {
        return Ok(Show::default());
    };
    let values = "`bound_facets`, `identifier` and `state`";
    if kind != Kind::ShelfIndex {
        return Err(format!(
            "`projections.{index}` is a `{}` and states `show`, and only a `shelf_index` takes \
             `show`. It asks what each row of the list shows, and no other kind writes one row \
             for each document of a shelf",
            kind.name()
        ));
    }
    let Value::Seq(items) = &node.value else {
        return Err(format!(
            "`projections.{index}.show` is {}, and it lists what each row shows: one or more of \
             {values}",
            node.value.kind_name()
        ));
    };
    if items.is_empty() {
        return Err(format!(
            "`projections.{index}.show` is empty, and an empty list asks for nothing. Name one \
             or more of {values}, or drop `show`"
        ));
    }
    let mut out = Show::default();
    let mut named: Vec<String> = Vec::new();
    for item in items {
        let text = match item.value.as_scalar() {
            Some(scalar) => scalar.text.trim().to_string(),
            None => {
                return Err(format!(
                    "`projections.{index}.show` holds {}, and it names one or more of {values}",
                    item.value.kind_name()
                ))
            }
        };
        if named.contains(&text) {
            return Err(format!(
                "`projections.{index}.show` names `{text}` twice, and each of {values} is \
                 named once"
            ));
        }
        match text.as_str() {
            "bound_facets" => out.bound_facets = true,
            "identifier" => out.identifier = true,
            "state" => out.state = true,
            _ => {
                return Err(format!(
                    "`projections.{index}.show` names `{text}`, and it takes {values}. It names \
                     no facet: a heading comes from the folder that the shelf path binds"
                ))
            }
        }
        named.push(text);
    }
    Ok(out)
}

/// The kinds whose emitter applies a `filter`, in the order the meta-schema
/// lists them
/// ([HW-DR-0169](../../../../docs/decisions/0169-a-filter-on-a-relation-view-chooses-its-start-documents-and-a-kind-that-cannot-apply-a-filter-refuses-one.md)).
pub const FILTERED: [Kind; 5] = [
    Kind::ShelfIndex,
    Kind::ShelfSections,
    Kind::RelationView,
    Kind::AgentRules,
    Kind::GraphExport,
];

/// The refusal of a `filter` on a kind whose emitter never reads one (#2379),
/// and of a `filter` beside a `profile` on an `agent_rules` (#2989).
///
/// The meta-schema declares `filter` on every kind and cannot say "on five",
/// so before this a filter on a `site_nav` validated, resolved and
/// generated, and the file came out byte for byte as if it had none. A
/// declaration that changes nothing is refused rather than kept, in the form
/// [`budget`] uses. `template` and `transcription` are not built, and each
/// already says why it writes nothing, so neither is refused here.
///
/// A profile is one audience with one filter, and a rule file is in no
/// export, so the filter of an `agent_rules` is its own and joins no profile.
/// An entry that states both would read as the filter of that audience, and
/// every other entry of the profile would ignore it.
fn filter_on(body: &Mapping, kind: Kind, index: usize) -> Result<(), String> {
    if body.get("filter").is_none() {
        return Ok(());
    }
    // Refused unless the kind is listed as one that applies a filter, so a
    // kind added later refuses a filter until its emitter reads one.
    let unbuilt = matches!(kind, Kind::Template | Kind::Transcription);
    if kind == Kind::AgentRules && body.get("profile").is_some() {
        return Err(format!(
            "`projections.{index}` is an `agent_rules` and states `filter` and `profile`. A \
             profile is one audience with one filter, and a rule file is in no export, so the \
             filter of an `agent_rules` is its own and a `profile` here selects nothing. Remove \
             `profile`"
        ));
    }
    if FILTERED.contains(&kind) || unbuilt {
        return Ok(());
    }
    Err(format!(
        "`projections.{index}` is a `{}` and states `filter`, and only {} apply a filter. A \
         `{}` writes what it writes whatever a filter says, so this one would change nothing. \
         Remove it, or state it on the `graph_export` of the same `profile`",
        kind.name(),
        names(&FILTERED),
        kind.name()
    ))
}

/// Whether a declaration takes the filter of its profile when it states none
/// (#2397): a shelf projection in a profile other than `default`.
fn inherits(declaration: &Declaration) -> bool {
    matches!(
        declaration.kind,
        Kind::ShelfIndex | Kind::ShelfSections | Kind::RelationView
    ) && declaration.membership.name != profile::DEFAULT
        && declaration.membership.filter.is_empty()
}

/// The refusal of a `tombstone`, a `format` or a `for` on a kind whose emitter
/// never reads it (#2397).
///
/// The meta-schema declares the three keys on every kind, so before this each
/// one validated, resolved and generated on a kind that writes the same bytes
/// whatever it says. A `tombstone` on a shelf entry was worse than inert: the
/// grain reached the `graph_export` of the same profile through
/// [`profile::group`], from an entry whose own file writes no tombstone. Each
/// refusal is in the form [`filter_on`] uses, and for the reason it gives,
/// `template` and `transcription` are not refused here.
fn ignored_keys(body: &Mapping, kind: Kind, index: usize) -> Result<(), String> {
    if matches!(kind, Kind::Template | Kind::Transcription) {
        return Ok(());
    }
    let name = kind.name();
    if body.get("tombstone").is_some() && kind != Kind::GraphExport {
        return Err(format!(
            "`projections.{index}` is a `{name}` and states `tombstone`, and only a \
             `graph_export` takes `tombstone`. A `{name}` writes no tombstone. State it on the \
             `graph_export` of the same `profile`, which is the one artifact a grain changes"
        ));
    }
    if body.get("format").is_some() && !matches!(kind, Kind::GraphExport | Kind::RelationView) {
        return Err(format!(
            "`projections.{index}` is a `{name}` and states `format`, and only a \
             `graph_export` and a `relation_view` take `format`. A `{name}` writes one format \
             whatever this says, so it would change nothing. Remove it"
        ));
    }
    if body.get("for").is_some() && kind == Kind::ConsumerSurface {
        return Err(format!(
            "`projections.{index}` is a `{name}` and states `for`, and a `{name}` reads no \
             shelf. It renders the `surface` block of the taxonomy whatever `for` names, so \
             this would change nothing. Remove it"
        ));
    }
    Ok(())
}

/// The refusal of a filter clause over a facet the taxonomy does not declare,
/// on a shelf projection (#2379), and of a clause value the facet does not
/// declare, on every kind that applies a filter (#2397).
///
/// A clause over a facet no document can state admits nothing when it
/// includes and withholds nothing when it excludes, so one misspelled facet
/// turns a filtered view back into an unfiltered one at exit 0. A
/// `graph_export` is not read for the facet name: its export refuses the same
/// clause as [`export::Refusal::Unevaluable`], and moving that refusal would
/// change what `headwater export` does. A misspelled value, such as
/// `supersedd`, does the same thing one value at a time, and nothing refused
/// it on any kind, so the value check reads the `graph_export` too. A facet
/// that declares no `values` is an open set, and any value is one a document
/// may state.
///
/// `inherited` names the profile when the filter is not the entry's own but
/// the one [`Projections::read`] gave it, so that the refusal does not point
/// at a `filter` the entry never wrote.
fn filter_facets(
    root: &Mapping,
    filter: &profile::Filter,
    kind: Kind,
    index: usize,
    inherited: Option<&str>,
) -> Result<(), String> {
    if !FILTERED.contains(&kind) {
        return Ok(());
    }
    let declared = root.get("facets").and_then(|node| node.value.as_map());
    for (direction, clauses) in [("include", &filter.include), ("exclude", &filter.exclude)] {
        let at = match inherited {
            None => format!("`projections.{index}.filter.{direction}`"),
            Some(profile) => format!(
                "`projections.{index}` takes the filter of the profile `{profile}`, and its \
                 `{direction}`"
            ),
        };
        for clause in clauses {
            let Some(facet) = declared.and_then(|facets| facets.get(&clause.facet)) else {
                if kind == Kind::GraphExport {
                    continue;
                }
                return Err(format!(
                    "{at} names the facet `{}`, and this taxonomy declares no such facet. No \
                     document states it, so the `{}` {}. Name a facet the taxonomy declares",
                    clause.facet,
                    kind.name(),
                    match direction {
                        "include" => "would admit no document and write nothing",
                        _ => "would withhold nothing, as if the filter were not there",
                    }
                ));
            };
            let Some(values) = facet.value.as_map().and_then(declared_values) else {
                continue;
            };
            if let Some(value) = clause.values.iter().find(|value| !values.contains(value)) {
                return Err(format!(
                    "{at} names the value `{value}` of the facet `{}`, which declares only {}. \
                     A document that conforms states no other value, so the clause {} by it. \
                     Name a value the facet declares",
                    clause.facet,
                    values
                        .iter()
                        .map(|value| format!("`{value}`"))
                        .collect::<Vec<_>>()
                        .join(", "),
                    match direction {
                        "include" => "would admit no document",
                        _ => "would withhold no document",
                    }
                ));
            }
        }
    }
    Ok(())
}

/// The values a facet declares, in the two forms a resolved taxonomy writes:
/// a scalar, or a block whose `value` is the scalar. `None` where the facet
/// declares no `values` list, which is an open set.
fn declared_values(facet: &Mapping) -> Option<Vec<String>> {
    let Value::Seq(items) = &facet.get("values")?.value else {
        return None;
    };
    Some(
        items
            .iter()
            .filter_map(|item| match &item.value {
                Value::Scalar(scalar) => Some(scalar.text.clone()),
                Value::Map(map) => map
                    .get("value")
                    .and_then(|node| node.value.as_scalar())
                    .map(|scalar| scalar.text.clone()),
                Value::Seq(_) => None,
            })
            .collect(),
    )
}

/// One `shelf_index` or `shelf_sections` entry as read, for
/// [`shelf_path_clashes`].
struct ShelfOutput {
    index: usize,
    shelves: Vec<String>,
    output: String,
    kind: Kind,
    identity: bool,
    committed: bool,
    /// The region of the output that the entry fills, where it states one.
    region: Option<String>,
    span: Span,
}

/// Whether the emitter withholds every file of this entry. These are the
/// shapes that `shelf_index::emit` and `shelf_sections::emit` report as
/// unwritten before they reach a shelf, and each of them names its own reason
/// there. A literal output over several shelves is one of them, so this
/// refusal does not report that shape a second time.
fn writes_nothing(entry: &ShelfOutput, shelves: usize) -> bool {
    let several = shelves > 1;
    (several && (!entry.output.contains(shelf_index::SHELF) || entry.identity))
        || (entry.kind == Kind::ShelfIndex && !entry.committed && entry.identity)
}

/// Two shelves whose shelf files expand onto one path (#2445).
///
/// `{shelf}` expands to the literal prefix of a shelf's `path`
/// ([`shelf_index::directory_of`]), so `docs/design/{domain}/**` and
/// `docs/design/{domain}/notes/**` both expand to `docs/design`. Each shelf's
/// file would then write over the other's, and `generate` would end on a cycle
/// that names neither shelf. The plan is read here, before any document is
/// read, so an empty shelf or a filter that admits nothing does not hide the
/// clash until a document arrives. One shelf on one path in two entries is
/// not refused here: that is one file planned twice, such as one index in two
/// profiles, and not two shelves over one file. A shelf name the taxonomy does
/// not declare is skipped, because referential integrity reports it.
fn shelf_path_clashes(root: &Mapping, entries: &[ShelfOutput]) -> Vec<DeclarationError> {
    let declared: Vec<(String, Vec<String>)> = match root.get("shelves").map(|node| &node.value) {
        Some(Value::Map(shelves)) => shelves
            .iter()
            .filter_map(|entry| {
                let Value::Map(body) = &entry.value.value else {
                    return None;
                };
                // Every path: a shelf under several corpus roots has one for
                // each, and each gets a file of its own (HW-DR-0207).
                let folders = headwater_resolve::shelf_path::paths(body)
                    .into_iter()
                    .map(shelf_index::directory_of)
                    .collect();
                Some((entry.key.value.clone(), folders))
            })
            .collect(),
        _ => Vec::new(),
    };
    // (path, index of the entry, shelf), in declaration order and then `for`
    // order, so each clash is reported once and in a stable order.
    let mut planned: Vec<(String, usize, String)> = Vec::new();
    let mut errors = Vec::new();
    // A region entry writes inside one file and never the file, so it meets
    // another entry only on the same region of the same file. Two regions of
    // one file are two entries that never meet (HW-DR-0181).
    let mut regions: Vec<(&str, &str, usize)> = Vec::new();
    for entry in entries {
        let Some(region) = entry.region.as_deref() else {
            continue;
        };
        if let Some((_, _, first)) = regions
            .iter()
            .find(|(output, name, _)| *output == entry.output && *name == region)
        {
            errors.push(DeclarationError {
                message: format!(
                    "`projections.{first}` and `projections.{}` both fill the region `{region}` \
                     of `{}`, and each would write over the other. Give one of them its own \
                     region",
                    entry.index, entry.output
                ),
                span: entry.span,
            });
            continue;
        }
        regions.push((&entry.output, region, entry.index));
    }
    for entry in entries.iter().filter(|entry| entry.region.is_none()) {
        let wanted: Vec<&String> = match entry.shelves.is_empty() {
            true => declared.iter().map(|(name, _)| name).collect(),
            false => entry.shelves.iter().collect(),
        };
        if writes_nothing(entry, wanted.len()) {
            continue;
        }
        for name in wanted {
            let Some((_, folders)) = declared.iter().find(|(declared, _)| declared == name) else {
                continue;
            };
            // One identity names one file, so the emitter writes none of these.
            let expands = entry.output.contains(shelf_index::SHELF);
            if entry.identity && expands && folders.len() > 1 {
                continue;
            }
            // The first clash of two shelves is the whole report: two `{root}`
            // shelves that share a folder share it under every corpus root.
            for directory in folders {
                let path = shelf_index::placed(&entry.output, directory);
                if let Some((_, first, other)) = planned
                    .iter()
                    .find(|(earlier, _, other)| *earlier == path && other != name)
                {
                    let which = match *first == entry.index {
                        true => format!("`projections.{first}` writes `{path}` for"),
                        false => format!(
                            "`projections.{first}` and `projections.{}` both write `{path}`, for",
                            entry.index
                        ),
                    };
                    // The prefix is named only where it is what made the path.
                    let why = match entry.output.contains(shelf_index::SHELF) {
                        true => format!(
                            " `{{shelf}}` is the literal prefix of a shelf's `path`, and for \
                         `{name}` that is `{directory}`."
                        ),
                        false => String::new(),
                    };
                    errors.push(DeclarationError {
                        message: format!(
                        "{which} the shelves `{other}` and `{name}`.{why} The second file would \
                         write over the first. Give one of them its own `output`"
                    ),
                        span: entry.span,
                    });
                    break;
                }
                planned.push((path, entry.index, name.clone()));
            }
        }
    }
    errors
}

/// The scalar items of a sequence member, in order. A member that is absent or
/// not a sequence reads as empty, the reading `for` has always had here; the
/// meta-schema refuses the wrong shape over the sources.
fn scalars(body: &Mapping, key: &str) -> Vec<String> {
    let Some(Value::Seq(items)) = body.get(key).map(|node| &node.value) else {
        return Vec::new();
    };
    items
        .iter()
        .filter_map(|item| item.value.as_scalar())
        .map(|scalar| scalar.text.clone())
        .collect()
}

/// The `sections` member of one projection, empty where it is absent (#1681).
///
/// Only a `site_nav` takes it, because only a `site_nav` writes one file over
/// many shelves that a reader navigates. A section states a `title`, and
/// exactly one of `for` (its shelves) and `groups` (labeled lists of shelves).
/// A shelf is named in one place across the whole declaration, the top-level
/// `for` included, because a shelf written twice in one navigation is two
/// sidebar entries for one page and MkDocs serves the page under whichever it
/// reads last. Whether each name is a declared shelf is the resolve's reading
/// and the emitter's, as it is for `for`.
fn sections(
    body: &Mapping,
    kind: Kind,
    index: usize,
    top: &[String],
) -> Result<Vec<NavSection>, String> {
    let Some(node) = body.get("sections") else {
        return Ok(Vec::new());
    };
    if kind != Kind::SiteNav {
        return Err(format!(
            "`projections.{index}` is a `{}` and states `sections`, and only a `site_nav` \
             takes `sections`",
            kind.name()
        ));
    }
    let Value::Seq(items) = &node.value else {
        return Err(format!(
            "`projections.{index}.sections` is {}, and it lists sections",
            node.value.kind_name()
        ));
    };
    let mut out = Vec::new();
    let mut named: Vec<String> = top.to_vec();
    for (at, item) in items.iter().enumerate() {
        let here = format!("projections.{index}.sections.{at}");
        let Value::Map(section) = &item.value else {
            return Err(format!("`{here}` is not a block"));
        };
        let title =
            text_of(section, "title").ok_or_else(|| format!("`{here}` states no `title`"))?;
        let noindex = match section.get("noindex").map(|node| node.value.as_scalar()) {
            None => false,
            Some(Some(scalar)) if scalar.text == "true" => true,
            Some(Some(scalar)) if scalar.text == "false" => false,
            Some(_) => return Err(format!("`{here}.noindex` is not `true` or `false`")),
        };
        let body = match (section.get("for"), section.get("groups")) {
            (Some(_), None) => NavSectionBody::Shelves(scalars(section, "for")),
            (None, Some(node)) => {
                let Value::Seq(groups) = &node.value else {
                    return Err(format!("`{here}.groups` is not a list"));
                };
                let mut read = Vec::new();
                for (g, group) in groups.iter().enumerate() {
                    let Value::Map(group) = &group.value else {
                        return Err(format!("`{here}.groups.{g}` is not a block"));
                    };
                    let title = text_of(group, "title")
                        .ok_or_else(|| format!("`{here}.groups.{g}` states no `title`"))?;
                    read.push(NavGroup {
                        title,
                        shelves: scalars(group, "for"),
                    });
                }
                NavSectionBody::Groups(read)
            }
            _ => {
                return Err(format!(
                    "`{here}` takes `for` or `groups`, not both and not neither"
                ))
            }
        };
        let section = NavSection {
            title,
            noindex,
            body,
        };
        for shelf in section.shelves() {
            if named.iter().any(|name| name == shelf) {
                return Err(format!(
                    "`projections.{index}` names the shelf `{shelf}` twice, across `for` and \
                     `sections`, and a shelf is written in one place of a navigation"
                ));
            }
            named.push(shelf.to_string());
        }
        out.push(section);
    }
    Ok(out)
}

/// The `precedence` member of one projection, empty where it is absent
/// (#2137).
///
/// Only a `site_nav` takes it. It lists the shelves whose documents the
/// navigation prints in the derived reading order rather than in path order. A
/// shelf of minted numbers keeps path order, which is numeric order there, so
/// this is a list the taxonomy writes shelf by shelf and never an inference
/// from a layout. Whether each name is a declared shelf is the emitter's
/// reading, as it is for `for`.
fn precedence(body: &Mapping, kind: Kind, index: usize) -> Result<Vec<String>, String> {
    let Some(node) = body.get("precedence") else {
        return Ok(Vec::new());
    };
    if kind != Kind::SiteNav {
        return Err(format!(
            "`projections.{index}` is a `{}` and states `precedence`, and only a `site_nav` \
             takes `precedence`",
            kind.name()
        ));
    }
    let Value::Seq(_) = &node.value else {
        return Err(format!(
            "`projections.{index}.precedence` is {}, and it lists shelves",
            node.value.kind_name()
        ));
    };
    Ok(scalars(body, "precedence"))
}

fn text_of(map: &Mapping, key: &str) -> Option<String> {
    map.get(key)
        .and_then(|node| node.value.as_scalar())
        .map(|scalar| scalar.text.clone())
}

fn names(kinds: &[Kind]) -> String {
    kinds
        .iter()
        .map(|kind| format!("`{}`", kind.name()))
        .collect::<Vec<_>>()
        .join(", ")
}

/// One file this run would write.
#[derive(Clone, Debug)]
pub struct Output {
    /// Relative to the repository root, in the form the declaration wrote it.
    /// An `agent_rules` file of a root in a subfolder opens with
    /// [`Plan::above`], because it is written at the top level of the work
    /// tree (HW-DR-0128).
    pub path: String,
    pub kind: Kind,
    /// The whole file, marker included.
    pub bytes: String,
    /// Whether the tree holds this file, from [`Declaration::committed`].
    /// For the corpus descriptor, which no declaration names, it is what the
    /// repository states ([`Projections::descriptor_uncommitted`]).
    /// An uncommitted output stays in the plan, so the orphan rule still sees
    /// its path as claimed. [`write`](fn@write) and [`check`] skip it, and [`publish`]
    /// writes it. An uncommitted descriptor is the exception: [`write`](fn@write)
    /// writes it, because a reader opens it in the tree, and [`check`] reads it
    /// and never fails for its absence or its content.
    pub committed: bool,
    /// The `output` of the declaration that produced this file, as the
    /// taxonomy wrote it, template and all. `None` for the corpus descriptor,
    /// which the engine writes at a fixed path and no declaration names. A
    /// refusal over an authored file reads it, so that the reader learns which
    /// declaration owns the path and what to change (#1984).
    pub declared: Option<String>,
}

impl Output {
    /// Whether this output yields its path to a file that is there and is not
    /// this engine's: an `agent_rules` file of the per-directory form, which
    /// HW-DR-0140 rules is written only where no hand-written file is.
    pub fn yields(&self) -> bool {
        self.kind == Kind::AgentRules
            && self
                .declared
                .as_deref()
                .is_some_and(agent_rules::per_directory)
    }
}

/// One region of an authored file that this run would fill
/// ([HW-DR-0181](../../../../docs/decisions/0181-a-shelf-sections-projection-may-fill-a-marked-region-of-an-authored-document-with-the-full-text-of-each-document-on-its-shelf.md)).
///
/// The engine owns the bytes between the two marker lines and nothing else,
/// so this carries those bytes alone. [`run`] reads the file, finds the region
/// with [`headwater_graph::anchors::region_range`], and compares or replaces
/// exactly those bytes.
#[derive(Clone, Debug)]
pub struct Region {
    /// The authored file, relative to the root, as the declaration names it.
    pub path: String,
    /// The region name, between the markers.
    pub name: String,
    /// The bytes of the region, without either marker line.
    pub bytes: String,
}

impl Region {
    /// `path#name`, the form a report line and a stale region take, and the
    /// identity HW-DR-0126 gives a region.
    pub fn at(&self) -> String {
        headwater_graph::anchors::region_identity(&self.path, &self.name)
    }
}

/// A projection that produced no file, and why.
///
/// Reported rather than dropped. A generator that silently emitted nothing for
/// half its declarations is the silent pass that
/// [the assurance model](../../../../docs/spec/assurance-model.md) removes everywhere
/// else, and the reason is the part a reader acts on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unwritten {
    /// What the declaration or the engine named, for a reader to find it. A path
    /// is one path and never several joined, because a folder name can hold
    /// any separator, and a reader compares this member with a path. The
    /// paths that share one line of the report are in [`Plan::one_line`].
    pub at: String,
    pub kind: Kind,
    pub reason: String,
}

/// A file inside the corpus root that carries the marker and that no
/// declaration writes.
///
/// The marker is a claim that this engine wrote the file, and the census
/// believes it: a marked file is excused from every document check, because the
/// content of a generated file is a function of its emitter rather than of its
/// author. So the claim has to be tested somewhere, and this is the only place
/// that can test it, because testing it needs the plan.
///
/// Two things reach here and the remedy differs. A **stale artifact** is the
/// common one: a declaration was removed or its output path was repointed, and
/// the file it used to write stayed behind. Nothing regenerates it, so it says
/// whatever the corpus said on the day it was last written. A **hand-written
/// marker** is the other, and it is the one that matters more: the line is one
/// an author could otherwise add to any document to exempt it from every check,
/// silently and permanently. Reported, it exempts nothing.
#[derive(Clone, Debug)]
pub struct Orphaned {
    pub path: String,
    /// The kind the marker claims, when it claims one.
    pub kind: Option<String>,
    /// Why the declaration that writes this path produced nothing on this run,
    /// where one names the path and declined it.
    ///
    /// The two states need two remedies and printing one of them for both is
    /// how a reader is told to destroy evidence. A file no declaration writes
    /// is deleted. A file a declaration declined to rewrite is the last thing
    /// an earlier run derived, and the remedy is whatever the reason names.
    pub declined: Option<String>,
}

/// The article before the name of a kind. A marker can name any text, so this
/// reads the first letter and not the kind.
pub(crate) fn article(kind: &str) -> &'static str {
    match kind.starts_with(['a', 'e', 'i', 'o', 'u']) {
        true => "an",
        false => "a",
    }
}

impl Orphaned {
    fn line(&self) -> String {
        let claim = match &self.kind {
            Some(kind) => format!("carries {} `{kind}` generated-file marker", article(kind)),
            None => "carries a generated-file marker that names no kind".to_string(),
        };
        match &self.declined {
            Some(reason) => format!(
                "{claim}, and the declaration that writes it produced nothing on this run: \
                 {reason}. So these bytes are what an earlier run derived and this corpus no \
                 longer derives them. Fix what the reason names rather than delete the file"
            ),
            None => format!(
                "{claim}, and no declaration writes this path. Nothing regenerates this file and \
                 no check reads it. Delete it, or restore the declaration that wrote it"
            ),
        }
    }
}

/// A committed transcript that one of the five confirmations refused, and the
/// result derived for it therefore carries no verdict at all. A write run
/// writes that result only where the state of the transcript releases the
/// refusal. Where the state holds it, the run writes nothing (#1466).
///
/// **This is reported by the run and not only by the file.** The refusal text
/// *is* the derived output, so `generate --check` regenerates it faithfully and
/// a corpus can hold a result with zero verdicts through every gate it has. One
/// did: `f615fb86` landed a transcript and moved `.headwater/taxonomy.lock` in
/// the same commit, so the first confirmation refused the recording on the day
/// it merged, and three governed documents then stated measurements taken off a
/// result that held none. Nothing anywhere printed a word about it.
///
/// A recording that pins an identity, landing in the same commit that moves
/// that identity, invalidates itself atomically. That is what this type exists
/// to make audible.
#[derive(Clone, Debug)]
pub struct RefusedTranscript {
    /// The transcript, relative to the corpus root, in census order.
    pub transcript: String,
    /// The path of the result derived for it, which holds the refusal and no
    /// verdict. A write run writes it only where [`RefusedTranscript::held`]
    /// is false.
    pub output: String,
    /// Which of the five confirmations refused it, from
    /// [`headwater_probe::intake::CONFIRMATIONS`] rather than from a literal
    /// here.
    pub confirmation: &'static str,
    /// The refusal in the words the probe crate already uses, which names both
    /// digests where the confirmation is the taxonomy.
    pub why: String,
    /// Whether this refusal fails the run.
    ///
    /// A transcript the corpus says a reader may rely on is evidence, and a
    /// refused one is evidence of nothing, so the run fails. Every other
    /// transcript is reported and does not fail, because the remedy for a
    /// refusal is a fresh recording rather than an edit anybody can make, and a
    /// gate a contributor cannot clear is a gate that gets removed. Claiming
    /// reliance on a refused transcript is what fails, which is the moment a
    /// reader would otherwise start citing it.
    ///
    /// Reliance is the `live` role on the state the document declares, and
    /// `headwater_generate::probe_result::claims_reliance` is where the
    /// taxonomy answers it.
    pub held: bool,
    /// Every document of this corpus that links the transcript or the result,
    /// in path order, once each.
    ///
    /// **A state releases a refusal and says nothing about who reads the
    /// recording.** `0149a92c` retired a refused transcript to a state whose
    /// role is terminal, the run went green, and two obligation records went on
    /// stating a rate the result does not carry. The state of the recording is
    /// the wrong place to look for that, because the documents that read it are
    /// not the document that declares the state.
    ///
    /// So this list is reported and it fails nothing, which is
    /// [HW-DR-0062](../../../../docs/decisions/0062-a-refused-recording-is-held-by-the-reliance-its-state-claims-and-not-by-promotion.md)'s
    /// posture one hop out: the corpus names where a reader would meet a
    /// measurement that does not exist, and a person decides what each sentence
    /// should now say. `headwater_generate::probe_result::readers` is where the
    /// set is taken, off the links the graph build already bound.
    pub readers: Vec<String>,
}

impl RefusedTranscript {
    /// The line a run prints under the transcript's path.
    pub fn line(&self) -> String {
        let posture = match self.held {
            true => "nothing in this corpus says that no reader relies on it, so this run fails",
            false => {
                "the state it stands in says that no reader relies on it, so this run reports it \
                 and does not fail. Moving it to a state that claims reliance, without a fresh \
                 recording, is what fails"
            }
        };
        format!(
            "{} refused it: {}. The result at `{}` therefore carries no verdict, and any rate \
             taken off it is a rate over none. {posture}. {}",
            self.confirmation,
            self.why,
            self.output,
            self.read_by()
        )
    }

    /// What the run says about the documents that read this recording.
    ///
    /// Both directions are printed, because a list that is empty says
    /// something: it is the one reading under which a refusal costs the corpus
    /// nothing but the recording itself.
    pub fn read_by(&self) -> String {
        match self.readers.as_slice() {
            [] => "No document of this corpus links the transcript or the result, so no sentence \
                   of this corpus rests on it"
                .to_string(),
            readers => format!(
                "{} of this corpus link the transcript or the result, and each one is where a \
                 reader meets a measurement that does not exist: {}",
                match readers.len() {
                    1 => "1 document".to_string(),
                    many => format!("{many} documents"),
                },
                readers.join(", ")
            ),
        }
    }
}

/// A committed transcript that recorded a lock, a read set or a selection this
/// tree no longer composes, and the result this run wrote for it.
///
/// A committed result pins only what it read (the owner's ruling on #1481,
/// 2026-10-03). Its page names the three recorded digests and compares none
/// of them with the tree, so none of these moves changes its bytes, and an
/// unrelated merge cannot eject a queued pull request through it. The
/// comparison lives here instead, in the printed run, which is never
/// committed.
///
/// A moved read set is a document edit, because no lock move changes the
/// bytes of a document, and it keeps every verdict (#1338). A moved lock is
/// graded where the read set of the transcript's probes is one this tree
/// composes (#1292). A selection this tree cannot recover from the probes the
/// transcript names is graded over those probes alone, so a probe the run was
/// planned over and never ran is not reported by the result.
///
/// **This never fails a run.** The staleness of a measurement is a fact about
/// the measurement, and [the recorder contract](../../../../docs/spec/the-recorder-contract.md) rules that no exit status carries it. The run
/// names the result so that the author of the move meets it.
#[derive(Clone, Debug, Default)]
pub struct MovedSinceRecording {
    /// The transcript, relative to the corpus root, in census order.
    pub transcript: String,
    /// The result this run wrote for it, which holds the verdicts.
    pub output: String,
    /// The read set the transcript recorded, where this tree composes another.
    pub read_set: Option<String>,
    /// The lock the transcript recorded, where this tree carries another and
    /// the transcript was graded anyway.
    pub lock: Option<String>,
    /// The selection the transcript recorded, where this tree cannot recover
    /// it from the probes the transcript names.
    pub selection: Option<String>,
}

impl MovedSinceRecording {
    /// Whether anything moved, which is whether the run names the transcript.
    pub fn moved(&self) -> bool {
        self.read_set.is_some() || self.lock.is_some() || self.selection.is_some()
    }

    /// The line a run prints under the transcript's path.
    pub fn line(&self) -> String {
        let mut moved = Vec::new();
        if let Some(recorded) = &self.read_set {
            moved.push(format!(
                "the read set of its probes is not {recorded} any more, so a document a session \
                 was pointed at changed"
            ));
        }
        if let Some(recorded) = &self.lock {
            moved.push(format!(
                "it was planned against taxonomy {recorded} and this tree carries another"
            ));
        }
        if let Some(recorded) = &self.selection {
            moved.push(format!(
                "this corpus cannot recover the selection {recorded} from the probes it names, so \
                 it is graded over those probes alone"
            ));
        }
        format!(
            "{}. The result at `{}` keeps every verdict and compares none of this with the tree, \
             so its bytes did not move for it. This fails nothing. `headwater probe stale` names \
             what moved",
            moved.join("; "),
            self.output
        )
    }
}

/// Two compared arms of one run, where either arm holds a refused session that
/// the recorder or the probe declaration caused.
///
/// # A campaign is a comparison of two results
///
/// Four of the six intake refusals are conditions of the recorder and not of
/// the session, so an arm whose recorder wrote fewer keys reports a rate over
/// fewer sessions, and comparing it with the other arm reads a difference in
/// the recorder as a difference in the corpus.
///
/// The first version of this type failed the run wherever the two arms'
/// refused counts differed at all, on the rule "A difference in refused
/// sessions between arms is a defect of the run and not a finding." That rule
/// counted a session that did nothing as a defect too, and across hundreds of
/// sessions per arm one such session would discard a paid batch. The owner
/// ruled on #980 (2026-09-28) that the two classes are different facts: a
/// refusal the recorder or the declaration caused is a defect, whose remedy is
/// to record the session again, and a refusal the session caused is data,
/// printed per arm in each result. See
/// [`headwater_probe::grade::Refusal::is_session`].
///
/// # This always fails the run
///
/// Unlike [`RefusedTranscript`], no state a transcript declares releases it. A
/// state names whether a reader may rely on one recording, and this is not a
/// claim about one recording: it is a claim that two recordings compare, and
/// the remedy is to record the defective sessions again rather than an edit to
/// either document's `status`.
#[derive(Clone, Debug)]
pub struct DefectiveArms {
    /// The selection digest both transcripts share.
    pub selection: String,
    pub model: String,
    pub served_version: String,
    /// The treated arm of the comparison, relative to the corpus root.
    pub present: String,
    /// The control arm of the comparison, relative to the corpus root.
    pub absent: String,
    pub present_defects: usize,
    pub absent_defects: usize,
}

impl DefectiveArms {
    /// The line a run prints under the pair.
    pub fn line(&self) -> String {
        format!(
            "`{}` (treated) and `{}` (control) share selection `{}` on `{}` at `{}`, and they \
             hold {} and {} that the recorder or the probe declaration caused. A defect of the \
             recorder is not a finding, so this run fails rather than comparing two results \
             over sessions nobody graded",
            self.present,
            self.absent,
            self.selection,
            self.model,
            self.served_version,
            count(self.present_defects, "refused session"),
            count(self.absent_defects, "refused session"),
        )
    }
}

/// One campaign key — one selection, model and served version — whose
/// present or absent side carries more than one transcript.
///
/// # Why this is reported rather than paired by path order
///
/// The pairing this type guards against sorted each arm's transcripts by
/// path and zipped them by position. A stale or re-recorded transcript left
/// beside its replacement is a real shape a corpus takes, not a contrived
/// one, and once it landed the extra transcript zipped against whichever
/// transcript of the other arm happened to sort next to it. The genuine
/// pair — the two transcripts a reader actually means to compare — then
/// never reached [`DefectiveArms`] at all, and a run with a real
/// defect in one of them could report none.
///
/// Nothing in the run identity [AI integration](../../../../docs/spec/ai-integration.md) fixes before a run names which present
/// transcript pairs with which absent one beyond the selection, the model
/// and the served version. So once either side of one key holds more than
/// one transcript, there is no key left to pair by, and guessing is what
/// this type exists to refuse: it is reported and it always fails the run,
/// the same posture [`DefectiveArms`] takes and for the same reason — no
/// state either transcript declares is the remedy for it, and the remedy is
/// retiring the stale transcript rather than an edit to either document.
#[derive(Clone, Debug)]
pub struct AmbiguousArms {
    /// The selection digest every transcript under this key shares.
    pub selection: String,
    pub model: String,
    pub served_version: String,
    /// Every present-arm transcript under this key, in path order.
    pub present: Vec<String>,
    /// Every absent-arm transcript under this key, in path order.
    pub absent: Vec<String>,
    /// Each component arm (#1472) with a transcript under this key, by its
    /// name, with its transcripts in path order.
    pub components: Vec<(String, Vec<String>)>,
}

impl AmbiguousArms {
    /// The line a run prints under the key.
    pub fn line(&self) -> String {
        if !self.components.is_empty() {
            // A component arm is not a side of a present/absent pair, so the
            // line names every arm the key holds and no pair (#1472).
            let arms: Vec<(&str, &Vec<String>)> =
                [("present", &self.present), ("absent", &self.absent)]
                    .into_iter()
                    .filter(|(_, paths)| !paths.is_empty())
                    .chain(
                        self.components
                            .iter()
                            .map(|(arm, paths)| (arm.as_str(), paths)),
                    )
                    .collect();
            let counts: Vec<String> = arms
                .iter()
                .map(|(arm, paths)| count(paths.len(), &format!("`{arm}`-arm transcript")))
                .collect();
            let listed: Vec<String> = arms
                .iter()
                .map(|(arm, paths)| format!("{arm} [{}]", paths.join(", ")))
                .collect();
            return format!(
                "selection `{}` on `{}` at `{}` carries {}, and more than one transcript of one \
                 arm is not a comparison this run can make without guessing which transcript a \
                 reader means: {}",
                self.selection,
                self.model,
                self.served_version,
                counts.join(" and "),
                listed.join(", "),
            );
        }
        format!(
            "selection `{}` on `{}` at `{}` carries {} and {}, and more than one transcript on \
             either side is not a pair this run can compare without guessing which present \
             transcript belongs with which absent one: present [{}], absent [{}]",
            self.selection,
            self.model,
            self.served_version,
            count(self.present.len(), "present-arm transcript"),
            count(self.absent.len(), "absent-arm transcript"),
            self.present.join(", "),
            self.absent.join(", "),
        )
    }
}

/// A count and its noun.
fn count(how_many: usize, noun: &str) -> String {
    match how_many {
        1 => format!("1 {noun}"),
        other => format!("{other} {noun}s"),
    }
}

/// A file the census could not read, carried so that the run names it.
///
/// No projection holds a document the census could not read, so every output
/// is silent about it, and a run that printed nothing about the file left the
/// author with no word of why it is missing from an index (#1966). The report
/// names it, as `headwater check` does. It never enters
/// [`Report::has_errors`]: the gate on an unreadable file is the check's, and
/// a run that writes nothing for it has written what the corpus derives.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnreadableDocument {
    /// Relative to the repository root, with `/` separators.
    pub path: String,
    /// Why the census could not read it, with the line and column where the
    /// reader gave one.
    pub detail: String,
}

impl UnreadableDocument {
    /// Every unreadable row of the census, in its order.
    pub fn of(census: &Census) -> Vec<UnreadableDocument> {
        census
            .rows
            .iter()
            .filter(|row| {
                matches!(
                    row.outcome,
                    headwater_census::census::Outcome::Unreadable(_)
                )
            })
            .map(|row| UnreadableDocument {
                path: row.path.clone(),
                detail: row.outcome.detail(),
            })
            .collect()
    }
}

/// Everything one run would write, and everything it would not.
#[derive(Clone, Debug, Default)]
pub struct Plan {
    pub outputs: Vec<Output>,
    /// The regions of authored files this run would fill (HW-DR-0181). Apart
    /// from [`Plan::outputs`], because an output is a whole file that the
    /// engine owns and a region is not: nothing that reads an output's path,
    /// such as the orphan rule or a site navigation, reads a region.
    pub regions: Vec<Region>,
    pub unwritten: Vec<Unwritten>,
    /// The reasons that speak for several folders of one shelf. The report
    /// prints the paths that share such a reason on one line (HW-DR-0207).
    pub one_line: std::collections::BTreeSet<String>,
    /// Committed transcripts a confirmation refused. Where the state of the
    /// transcript holds the refusal, a write run refuses before its first
    /// write and writes nothing (#1466). Where the state releases it, the file
    /// is written, because the refusal is what the file says, and this is the
    /// run saying it too.
    pub refused: Vec<RefusedTranscript>,
    /// Committed transcripts that recorded a lock, a read set or a selection
    /// this tree no longer composes. See [`MovedSinceRecording`].
    pub moved_since_recording: Vec<MovedSinceRecording>,
    /// Compared arms that hold a refused session the recorder or the probe
    /// declaration caused. See [`DefectiveArms`].
    pub defective_arms: Vec<DefectiveArms>,
    /// Campaign keys whose present or absent side could not be paired at all,
    /// because one of them holds more than one transcript. See
    /// [`AmbiguousArms`].
    pub ambiguous_arms: Vec<AmbiguousArms>,
    /// Files the census could not read. See [`UnreadableDocument`].
    pub unreadable: Vec<UnreadableDocument>,
    /// Marked files that no output claims: inside the corpus root, and in an
    /// agent harness's rule directories outside it (#2091). Empty for a
    /// plan that covers a subset of the declarations, because a subset cannot
    /// tell a file it does not write from a file nobody writes: see
    /// [`export_plan`].
    pub orphaned: Vec<Orphaned>,
    /// The stated files of another repository that this plan accepts, which
    /// are therefore not in [`Plan::orphaned`] (#2557). See [`delivered`].
    pub delivered: Vec<delivered::Accepted>,
    /// The stated entries that this plan refuses, each with the reason. See
    /// [`delivered::Refused`].
    pub misdelivered: Vec<delivered::Refused>,
    /// The paths of the rule files an `agent_rules` withholds: under its
    /// budget (#2090), under its filter (#2989), or for another refusal. Each
    /// one but those of a filter is also an [`Unwritten`] that says why. A
    /// marked file at one of these paths is what an earlier run wrote, and an
    /// agent harness would keep loading it, so `--check` holds it as stale and
    /// a write removes it. The orphan rule skips a path listed here, inside
    /// the corpus and outside it.
    ///
    /// No path here is also in [`Plan::outputs`]. A write would remove the
    /// file it had just written, and `--check` would then hold it missing, so
    /// `generate` and `generate --check` would never agree (#2111). A path two
    /// `agent_rules` declarations name is therefore pruned once and written by
    /// neither.
    pub pruned: Vec<String>,
    /// The sources an `agent_rules` output gives no path of their own: two
    /// sources on one path, a source that cannot fill a placeholder, and the
    /// sources on a path two declarations name. Each is also named by an
    /// [`Unwritten`] that says why. A source here gets no file, so the run
    /// fails, without and with `--check` (HW-DR-0171).
    pub unserved: Vec<String>,
    /// The `agent_rules` declarations whose output gives no source a path, so
    /// none of their sources gets a file. Each is also named by an
    /// [`Unwritten`] that says why. The fault is in the declaration, so it is
    /// here with no source at all, and it fails the run as
    /// [`Plan::unserved`] does (HW-DR-0211).
    pub pathless: Vec<Pathless>,
    /// Every path a `site_nav` output names, in the order it names them, as a
    /// path from the repository root. `headwater site` reads this rather than
    /// the YAML a nav writes, so the verb and the file hold one list. Empty for
    /// a plan with no `site_nav` declaration.
    pub navigation: Vec<String>,
    /// The walk from the corpus root up to the top level of its work tree,
    /// one `../` for each directory of [`Projections::prefix`]. An
    /// `agent_rules` output of a root in a subfolder opens with it, because
    /// it is written at the top level (HW-DR-0128). The containment guard of
    /// a write strips exactly this from such a path and holds the rest, so no
    /// other kind and no longer walk passes it. Empty at the top level.
    pub above: String,
    /// [`Projections::descriptor_uncommitted`], which [`plan`] and
    /// [`export_plan`] both carry here. [`check`] reads it before it reads an
    /// output, because the plan of an export holds no descriptor and the
    /// emitter set is compared there too.
    pub descriptor_uncommitted: bool,
}

/// What the engine writes with no declaration at all.
///
/// One of the two engine-defined kinds is emitted and one is not. The register
/// is listed here with its reason, so that a run states the whole of what a
/// projection layer owes rather than the part that is built. [The assurance model](../../../../docs/spec/assurance-model.md) calls the
/// register "a projection like any other" and asks this verb to hold it to
/// regeneration; building the rest of the verb is what showed why it cannot
/// yet. The descriptor had the same entry until it acquired an emitter, and the
/// difference between the two is the clock.
///
/// The reason comes from [`unbuilt`] rather than from a copy here, because two
/// statements of one kind's status drift apart and this pair already had: the
/// register was named unbuilt here and "this engine emits it" there.
fn engine_defined() -> Vec<Unwritten> {
    unbuilt(Kind::CoverageReport)
        .into_iter()
        .map(|reason| Unwritten {
            at: "the register".to_string(),
            kind: Kind::CoverageReport,
            reason: reason.to_string(),
        })
        .collect()
}

/// What this engine does not emit, for the kinds no declaration named.
///
/// A reason is a property of this engine rather than of the reader's corpus,
/// so it cannot sit behind a declaration of the kind it is the reason for. The
/// question an adopter asks is "does this emitter exist", and it is asked
/// before the declaration is written, not after. Before this, four of the five
/// reasons [`unbuilt`] holds reached a reader only where a taxonomy had
/// already declared the kind, and no run over this repository's own corpus
/// ever printed one.
///
/// A declared kind is left out here, because the `other =>` arm of [`plan`]
/// already reports it at its own output path. `coverage_report` is left out
/// too: it is not declarable, and [`engine_defined`] pushes it.
///
/// The iteration is over [`Kind::ALL`] rather than over a set, so the order is
/// the order that list holds and two plans over one tree hold the same bytes.
fn undeclared(projections: &Projections) -> Vec<Unwritten> {
    let declared: Vec<Kind> = projections
        .declared
        .iter()
        .map(|declaration| declaration.kind)
        .collect();
    Kind::ALL
        .into_iter()
        .filter(|kind| kind.declarable() && !declared.contains(kind))
        .filter_map(|kind| {
            unbuilt(kind).map(|reason| Unwritten {
                at: "no declaration names one".to_string(),
                kind,
                reason: reason.to_string(),
            })
        })
        .collect()
}

/// Build the plan: what every declaration and the engine itself would write.
///
/// The declarations come from the lock and the [`Identity`] from the lock and
/// the consumer declaration. Both are inputs rather than reads, so that one
/// plan is a function of its arguments and two plans over one tree hold the
/// same bytes.
pub fn plan(
    surface: &Surface<'_>,
    census: &Census,
    projections: &Projections,
    identity: &Identity,
    runs: &Runs,
    verbs: &[headwater_verbs::Verb],
) -> Plan {
    let mut plan = Plan {
        unreadable: UnreadableDocument::of(census),
        above: agent_rules::above(&projections.prefix),
        descriptor_uncommitted: projections.descriptor_uncommitted,
        ..Plan::default()
    };
    // A `site_nav` reads the outputs of every other declaration, so it runs
    // after all of them rather than in its turn. See the second loop below.
    let mut navs: Vec<&Declaration> = Vec::new();
    // Every `agent_rules` is measured before any emits, because a path two of
    // them name is withheld from both, and neither can know that alone (#2111).
    let mut rules = agent_rules::Measurements::of(surface, census, projections);
    for (index, declaration) in projections.declared.iter().enumerate() {
        match declaration.kind {
            Kind::ShelfIndex => shelf_index::emit(surface, census, declaration, &mut plan),
            Kind::ShelfSections => shelf_sections::emit(surface, census, declaration, &mut plan),
            Kind::GraphExport => graph_export(
                surface,
                projections,
                declaration,
                None,
                &export::Source::of_lock(
                    identity.lock_file.clone(),
                    export::Stated::Absent(export::COMMITTED.to_string()),
                ),
                &mut plan,
            ),
            Kind::ProbeResult => {
                probe_result::emit(surface, census, declaration, runs, identity, &mut plan);
            }
            Kind::VerbIndex => verb_index::emit(surface, declaration, verbs, &mut plan),
            Kind::AgentRules => agent_rules::emit(&mut rules, index, declaration, &mut plan),
            Kind::RelationView => {
                relation_view::emit(surface, census, declaration, &runs.observations, &mut plan);
            }
            Kind::ConsumerSurface => {
                consumer_surface::emit(projections.surface.as_ref(), declaration, &mut plan);
            }
            Kind::SiteNav => navs.push(declaration),
            // Only a declarable kind with no emitter arm above reaches here,
            // and `unbuilt` answers `Some` for every one of those. A `None`
            // would mean an emitter exists and no arm dispatches to it, which
            // is nothing this plan can report at a declaration.
            other => {
                if let Some(reason) = unbuilt(other) {
                    plan.unwritten.push(Unwritten {
                        at: declaration.output.clone(),
                        kind: other,
                        reason: reason.to_string(),
                    });
                }
            }
        }
    }
    // The second pass. A generated shelf index is no node of the graph, so a
    // `site_nav` cannot find one among the documents and has to read it from
    // what this plan already holds. Running the navs last rather than in
    // declaration order is what makes the result independent of the order the
    // overlay lists its projections in: a nav declared above a shelf index
    // and a nav declared below one write the same file.
    //
    // A shelf index declared `committed: false` is two outputs at one path, a
    // pointer page and the full list (HW-DR-0154). The navigation links the
    // path once all the same: it takes the first of a shelf's index paths in
    // order, and a shelf index carries no page label.
    for declaration in navs {
        let written: Vec<String> = plan
            .outputs
            .iter()
            .map(|output| output.path.clone())
            .collect();
        let pages: Vec<(String, &str)> = plan
            .outputs
            .iter()
            .filter(|output| output.path.ends_with(".md"))
            .filter_map(|output| {
                output
                    .kind
                    .page_label()
                    .map(|label| (output.path.clone(), label))
            })
            .collect();
        site_nav::emit(
            surface,
            census,
            declaration,
            identity,
            &written,
            &pages,
            &mut plan,
        );
    }
    descriptor::emit(surface, identity, projections, &mut plan);
    plan.unwritten.extend(shelf_index::uncovered(
        surface,
        &projections.declared,
        &projections.overlay,
    ));
    plan.unwritten.extend(undeclared(projections));
    plan.unwritten.extend(engine_defined());
    // The path of a source that one filter withholds can be the path of an
    // admitted source, of another `agent_rules` or of another kind. Only the
    // complete plan knows, and a write would remove what it had just written.
    let mut named: BTreeSet<String> = plan
        .outputs
        .iter()
        .map(|output| output.path.clone())
        .collect();
    plan.pruned.retain(|path| named.insert(path.clone()));
    // Every declaration has had its turn, so the output set is complete and a
    // marked file outside it is a marked file nothing writes. The one
    // exception is a file that the declaration states another repository
    // delivered, where the tree bears the statement out.
    (plan.delivered, plan.misdelivered) = delivered::held(
        census,
        &projections.delivered,
        &plan.outputs,
        &plan.unwritten,
        &plan.pruned,
    );
    plan.orphaned = orphaned(
        census,
        &plan.outputs,
        &plan.unwritten,
        &plan.pruned,
        &plan.delivered,
    );
    plan
}

/// Marked files the census found that no output in this plan claims.
///
/// The census is the input rather than a second walk, for the reason every
/// phase after it reads it: two walks of one tree can disagree, and this one
/// would disagree by reporting a file as unwritten that the other never saw.
///
/// The census rows are read, and so are the marked files the census kept in an
/// agent harness's rule directories outside the corpus root (#2091). A leftover
/// `AGENTS.md` is among them only where the caller asked for that walk, which
/// `generate` and `conformance` do and `check` does not (#2524). A path in
/// `pruned` is not an orphan, inside the corpus or outside it, because an
/// `agent_rules` withholds it and the write removes it as
/// [`Verdict::Removed`]. A path in `accepted` is not an orphan,
/// because the declaration states that another repository wrote the file and
/// [`delivered::held`] accepted the statement.
fn orphaned(
    census: &Census,
    outputs: &[Output],
    unwritten: &[Unwritten],
    pruned: &[String],
    accepted: &[delivered::Accepted],
) -> Vec<Orphaned> {
    let rows = census.rows.iter().filter_map(|row| match &row.outcome {
        headwater_census::census::Outcome::Generated { projection, .. } => {
            Some((&row.path, projection))
        }
        _ => None,
    });
    let outside = census
        .marked_outside
        .iter()
        .map(|marked| (&marked.path, &marked.projection));
    rows.chain(outside)
        .filter(|(path, _)| !pruned.contains(path))
        .filter(|(path, _)| !outputs.iter().any(|output| &output.path == *path))
        .filter(|(path, _)| !accepted.iter().any(|accepted| &accepted.path == *path))
        .map(|(path, projection)| Orphaned {
            path: path.clone(),
            kind: projection.clone(),
            declined: unwritten
                .iter()
                .find(|unwritten| &unwritten.at == path)
                .map(|unwritten| unwritten.reason.clone()),
        })
        .collect()
}

/// The plan for `headwater export`: the declared exports, and nothing else.
///
/// The same emitter, the same census and the same marker rule that `plan` uses
/// for a `graph_export`, over the subset one profile names. `selected` is what
/// `--profile` supplies; `None` takes every declared profile, which is the rule
/// of `docs/interfaces/headwater-export.md` that "with no `--profile`, the
/// command writes every declared profile, so a filtered audience is never left
/// out by accident".
///
/// A profile the taxonomy does not declare is an error rather than an empty
/// plan. An empty plan reports success over nothing, and a caller who mistyped
/// a profile name would read that as an export.
///
/// `generated_at` is what `--at` supplies. It dates an export that its
/// declaration states `committed: false`, because `headwater export` builds
/// that file at publish time and no gate compares it (#1343). A committed
/// export in the selection refuses the whole plan before anything is emitted:
/// `generate --check` holds that file by byte, so a date inside it fails the
/// gate on a day when nothing changed, and dating only the others would leave
/// the caller believing every export carries the date.
pub fn export_plan(
    surface: &Surface<'_>,
    projections: &Projections,
    selected: Option<&str>,
    generated_at: Option<&str>,
    source: &export::Source,
) -> Result<Plan, String> {
    if let Some(name) = selected {
        if projections.profile(name).is_none() {
            return Err(match projections.profiles.is_empty() {
                true => format!("no profile is called `{name}`, and this taxonomy declares none"),
                false => format!(
                    "no profile is called `{name}`. This taxonomy declares {}",
                    projections
                        .profiles
                        .iter()
                        .map(|profile| format!("`{}`", profile.name))
                        .collect::<Vec<_>>()
                        .join(", ")
                ),
            });
        }
    }
    let chosen = projections.declared.iter().filter(|declaration| {
        declaration.kind == Kind::GraphExport
            && selected.is_none_or(|name| name == declaration.membership.name)
    });
    if generated_at.is_some() {
        let committed = chosen
            .clone()
            .filter(|declaration| declaration.committed)
            .map(|declaration| format!("`{}`", declaration.output))
            .collect::<Vec<_>>();
        if !committed.is_empty() {
            return Err(format!(
                "--at dates an export that is built at publish time, and {} {} committed. \
                 `generate --check` holds a committed export by byte, so a date inside it \
                 would fail the gate on a day when nothing changed. Name a target with \
                 --format, or name with --profile a profile whose declared exports all state \
                 `committed: false`",
                committed.join(", "),
                match committed.len() {
                    1 => "is",
                    _ => "are",
                },
            ));
        }
    }
    let mut plan = Plan {
        descriptor_uncommitted: projections.descriptor_uncommitted,
        ..Plan::default()
    };
    for declaration in chosen {
        graph_export(
            surface,
            projections,
            declaration,
            generated_at,
            source,
            &mut plan,
        );
    }
    Ok(plan)
}

/// The plan for `headwater export --into`: every output declared `committed:
/// false` (HW-DR-0154).
///
/// `full` is the plan `generate` builds, and its uncommitted outputs other
/// than a graph export are taken from it: the full list of a shelf index, a
/// site navigation, and the corpus descriptor of a repository that does not
/// commit it (#2578). `exports` is what [`export_plan`] builds, and its
/// uncommitted outputs are the graph exports, so `--profile` and `--at` reach
/// them as they do without `--into`. A committed output of either plan is left
/// out, because the tree holds it and `generate` writes it there. Nothing is
/// orphaned in a plan that covers a subset, for the reason [`Plan::orphaned`]
/// gives. The plan keeps what `exports` could not write, so the report names
/// an export that was refused or not built. It takes no [`Plan::above`],
/// because no `agent_rules` file states `committed: false`.
pub fn published(full: &Plan, exports: &Plan) -> Plan {
    let outputs = full
        .outputs
        .iter()
        .filter(|output| !output.committed && output.kind != Kind::GraphExport)
        .chain(exports.outputs.iter().filter(|output| !output.committed))
        .cloned()
        .collect();
    Plan {
        outputs,
        unwritten: exports.unwritten.clone(),
        ..Plan::default()
    }
}

/// One declared `graph_export`, written through the emitter its profile names.
///
/// [Distribution and federation](../../../../docs/spec/distribution-and-federation.md): "A graph export is a projection like the others. The taxonomy
/// declares its output path, so whether an export is committed is a schema
/// decision and not an engine default. A committed export is held to regeneration
/// by `generate --check`, exactly as a shelf index is."
///
/// Two things stop a declaration from producing a file, and both are reported
/// rather than dropped. An emitter that this release does not build is one. A
/// census with an omission that no loss reason covers is the other, and that one
/// is a defect in this engine rather than in the taxonomy. Writing the file
/// anyway would commit the artifact whose trustworthiness the census exists to
/// establish.
///
/// A generation time reaches only an export declared `committed: false`. An
/// artifact that `--check` compares by byte cannot carry a clock reading, so
/// `plan` passes none, and [`export_plan`] refuses `--at` before it reaches a
/// committed declaration. The marker follows the same flag: a committed export
/// says `generate --check` holds it, and an uncommitted one says that
/// `headwater export` builds it and that no gate compares it (#1343).
fn graph_export(
    surface: &Surface<'_>,
    projections: &Projections,
    declaration: &Declaration,
    generated_at: Option<&str>,
    source: &export::Source,
    plan: &mut Plan,
) {
    let name = declaration.membership.name.clone();
    let Some(profile) = projections.profile(&name) else {
        plan.unwritten.push(Unwritten {
            at: declaration.output.clone(),
            kind: Kind::GraphExport,
            reason: format!("names the profile `{name}`, and no entry assembled one"),
        });
        return;
    };
    // A committed export states no commit, for the reason it states no date:
    // `generate --check` holds the file by byte, and a file cannot name the
    // commit that holds it (#2221).
    let (generated_at, built, source) = match declaration.committed {
        true => (
            None,
            export::Built::ByGenerate,
            source.without_commit(export::COMMITTED),
        ),
        false => (generated_at, export::Built::AtPublish, source.clone()),
    };
    match export::emit_marked(
        surface,
        profile,
        declaration.emitter(),
        generated_at,
        built,
        &source,
    ) {
        Ok(emission) if emission.census.is_defective() => plan.unwritten.push(Unwritten {
            at: declaration.output.clone(),
            kind: Kind::GraphExport,
            reason: format!(
                "the projection census found {} node and {} edge omissions that no declared \
                 loss reason covers, which is a defect in this emitter. Run `headwater export \
                 --profile {name}` to read them",
                emission.census.nodes.unaccounted, emission.census.edges.unaccounted
            ),
        }),
        Ok(emission) => plan.outputs.push(Output {
            path: declaration.output.clone(),
            kind: Kind::GraphExport,
            bytes: emission.bytes,
            committed: declaration.committed,
            declared: Some(declaration.output.clone()),
        }),
        Err(refusal) => plan.unwritten.push(Unwritten {
            at: declaration.output.clone(),
            kind: Kind::GraphExport,
            reason: refusal.reason(),
        }),
    }
}

/// Why a kind produces nothing yet, or `None` where this engine emits it.
///
/// Named rather than ignored, and each one names what it waits on. This is
/// the posture the binary already takes over `headwater query`: a surface the
/// specification lists and this engine does not implement is reported as that,
/// and never as an empty result.
///
/// This is the only statement of the built/unbuilt split, over all thirteen
/// kinds rather than over the declarable eleven. Every reason here reaches the
/// report of every run: [`engine_defined`] reads the register's reason from
/// here rather than holding a second copy, [`undeclared`] carries the reason of
/// a declarable kind no declaration named, and the `other =>` arm of [`plan`]
/// carries the reason of one a declaration did name. `engine_architecture_projections.rs`
/// holds the whole set against one run, and
/// `engine/crates/generate/tests/engine_architecture_projections.rs` holds [the engine architecture](../../../../docs/spec/engine-architecture.md)'s
/// projection-kinds block against it. The `match` is exhaustive, so a
/// fourteenth variant is `E0004` here before it is anything else.
pub fn unbuilt(kind: Kind) -> Option<&'static str> {
    match kind {
        Kind::Template => Some(
            "a template is the permitted relations, facets and sections of a kind, which \
             `headwater explain` already prints. What no document states is the file it goes in",
        ),
        Kind::Transcription => Some(
            "a transcription needs a resolver that reads text from a pinned snapshot, and Q19 \
             leaves whether it ships at all to the first adopter who asks",
        ),
        Kind::CoverageReport => Some(
            "its content is a function of the clock as well as of the corpus and the lock, \
             because a migration task lapses and a suppression expires on a date. A committed \
             copy would fail this check on a morning when nothing changed. The register of open obligations carries it",
        ),
        Kind::AgentRules
        | Kind::ShelfIndex
        | Kind::ShelfSections
        | Kind::RelationView
        | Kind::GraphExport
        | Kind::ProbeResult
        | Kind::VerbIndex
        | Kind::ConsumerSurface
        | Kind::SiteNav
        | Kind::CorpusDescriptor => None,
    }
}

/// What happened to one output.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Verdict {
    /// Written, and nothing was there before.
    Written,
    /// Written over this engine's own earlier output.
    Rewritten,
    /// Already exactly these bytes.
    Unchanged,
    /// A file is there, it carries no marker, and this engine will not destroy
    /// it. `kind` and `declared` name the declaration that owns the path, so
    /// the line can say which `output` to change (#1984). `declared` is `None`
    /// for the corpus descriptor, whose path no declaration names.
    Occupied {
        kind: Kind,
        declared: Option<String>,
    },
    /// Something is at the path, and this engine cannot read it: a file that
    /// is not UTF-8, a directory, or a file with no read permission (#2603).
    /// The engine read no marker, so it does not know whose the content is,
    /// and it will not destroy it. `error` is the reason that the read failed.
    /// `kind` and `declared` are as in `Occupied`.
    Unread {
        kind: Kind,
        declared: Option<String>,
        error: String,
    },
    /// `--check` only: committed bytes differ from what this corpus produces.
    Differs,
    /// `--check` only: nothing is committed at the path.
    Missing,
    /// Not written and not compared: the declaration states `committed:
    /// false`, so `headwater export` builds the file at publish time and the
    /// tree does not hold it. A copy a local export left there is not read.
    Uncommitted,
    /// `--check` only: the repository states that it does not commit its
    /// corpus descriptor, and the tree does not hold one (#2578). Not an
    /// error, because this is the state of every clean clone.
    DescriptorAbsent,
    /// `--check` only: the repository states that it does not commit its
    /// corpus descriptor, and the copy in the tree is not current (#2578). Not
    /// an error, because a failure on a file that no commit holds would fail
    /// on one machine and pass on another for one commit.
    DescriptorNotCurrent,
    /// Not written and not compared: the kind writes content whose marker the
    /// census does not read at this path's extension, so the census would not
    /// count the file as generated and the orphan rule could never report it.
    MarkerUnread,
    /// Not written and not compared: the path is absolute or climbs above the
    /// repository root, so a write would land outside the repository (#1967).
    /// `taxonomy resolve` and the lock reader refuse such a path first, so this
    /// verdict is the writer's own guard and not the place an author meets it.
    Escapes,
    /// The write failed, and this is what the operating system said.
    Failed(String),
    /// A write only: this pass would have written the file, and did not,
    /// because the pass refused before its first write (#1466). Not an error by
    /// itself: the refusal is what fails the run, and the report names it.
    Withheld,
    /// `--check` only: a marked file is at a path where an `agent_rules`
    /// withholds a rule (#2090, #2989), so an agent harness would keep loading
    /// it. See [`Plan::pruned`].
    Pruned,
    /// A write only: the marked file at a path where an `agent_rules`
    /// withholds a rule was removed (#2090, #2989).
    Removed,
    /// Not written and not compared: a per-directory `agent_rules` file
    /// (HW-DR-0140), and something other than a marked regular file is at its
    /// path. A file a person wrote there is the normal state of a repository
    /// that keeps its own `AGENTS.md`, so the projection yields to it, and a
    /// symlink is never followed or written through.
    Yielded,
    /// Not written and not compared: a region of an authored file
    /// (HW-DR-0181) that the file does not hold, or a file that is absent,
    /// generated or not readable as text. `name` and `reason` say which, and
    /// `declared` names the `output` of the declaration, so the line names
    /// what to change (HW-DR-0135). `unreadable` is true for the last one,
    /// where nobody can mark a region until the file is text (#2720).
    RegionRefused {
        declared: String,
        name: String,
        reason: String,
        unreadable: bool,
    },
}

impl Verdict {
    /// Whether this verdict fails the run.
    ///
    /// `Occupied` fails a write and a check alike. A projection whose path an
    /// authored document holds is a schema defect, and it is the one the marker
    /// rule exists to surface rather than to work around. `Yielded` is the one
    /// departure, and it is on purpose: for a per-directory `AGENTS.md` a file
    /// a person wrote is not a defect, and HW-DR-0140 rules that the
    /// projection skips it and reports it.
    pub fn is_error(&self) -> bool {
        matches!(
            self,
            Verdict::Occupied { .. }
                | Verdict::Unread { .. }
                | Verdict::Differs
                | Verdict::Missing
                | Verdict::MarkerUnread
                | Verdict::Escapes
                | Verdict::Pruned
                | Verdict::Failed(_)
                | Verdict::RegionRefused { .. }
        )
    }

    /// Whether a write that gives this verdict refuses before its first file.
    /// [`Report::refuses_before_writing`] and the closing sentence of a check
    /// both ask here, so the sentence never names `headwater generate` as the
    /// remedy for a finding that the command refuses on (#2720).
    fn stops_a_write(&self) -> bool {
        matches!(
            self,
            Verdict::Occupied { .. }
                | Verdict::Unread { .. }
                | Verdict::MarkerUnread
                | Verdict::Escapes
                | Verdict::RegionRefused { .. }
        )
    }

    /// Whether this verdict fails the run with no text of the output read, so
    /// the run compared nothing at the path.
    fn compared_nothing(&self) -> bool {
        matches!(
            self,
            Verdict::Unread { .. } | Verdict::MarkerUnread | Verdict::Escapes
        )
    }

    fn line(&self) -> String {
        match self {
            Verdict::Written => "written".to_string(),
            Verdict::Rewritten => "rewritten".to_string(),
            Verdict::Unchanged => "unchanged".to_string(),
            Verdict::Occupied { kind, declared } => {
                let held = "a file is there and it carries no generated-file marker, so this \
                            engine will not overwrite it";
                match declared {
                    Some(declared) => format!(
                        "{held}. The `{}` declaration with output `{declared}` owns this path: \
                         change that `output`, or move the authored file",
                        kind.name()
                    ),
                    None => format!(
                        "{held}. The engine defines this path itself, and no \
                         declaration names it: move the authored file"
                    ),
                }
            }
            Verdict::Unread {
                kind,
                declared,
                error,
            } => {
                let held = format!(
                    "something is there that this engine cannot read ({error}), so this engine \
                     will not write over it"
                );
                match declared {
                    Some(declared) => format!(
                        "{held}. The `{}` declaration with output `{declared}` owns this path: \
                         change that `output`, or move what is there",
                        kind.name()
                    ),
                    None => format!(
                        "{held}. The engine defines this path itself, and no \
                         declaration names it: move what is there"
                    ),
                }
            }
            Verdict::Differs => {
                "committed, and it is not what this corpus and this lock produce".to_string()
            }
            Verdict::Missing => "not committed, and this run would write it".to_string(),
            Verdict::Uncommitted => "built at publish time by `headwater export`, and not \
                 written or compared here"
                .to_string(),
            Verdict::DescriptorAbsent => "not committed, as this repository states in \
                 `descriptor.committed`, and not in this tree. `headwater generate` writes it"
                .to_string(),
            Verdict::DescriptorNotCurrent => "not committed, as this repository states in \
                 `descriptor.committed`, and the copy in this tree is not current. \
                 `headwater generate` writes it again"
                .to_string(),
            Verdict::MarkerUnread => "not written: this kind writes content whose marker the \
                 census does not read at this extension, so a copy left behind would be an \
                 orphan nothing reports. A graph export is JSON, a navigation file is YAML, and \
                 a page is Markdown: name the output with the extension of what the kind writes"
                .to_string(),
            Verdict::Escapes => "not written: the path is absolute or climbs above the \
                 repository root, and this engine writes nothing outside the repository"
                .to_string(),
            Verdict::Failed(error) => format!("not written: {error}"),
            Verdict::Withheld => {
                "not written, because the run refused before it wrote this file".to_string()
            }
            Verdict::Pruned => "a marked rule file is there, and this run writes none: a budget, \
                 a filter or another refusal withholds it, so an agent would keep loading it. \
                 `headwater generate` removes it"
                .to_string(),
            Verdict::Removed => "removed, because this run writes no rule there: a budget, a \
                 filter or another refusal withholds it"
                .to_string(),
            Verdict::Yielded => "not written: a file that carries no generated-file marker \
                 is there, and a per-directory `AGENTS.md` never writes over one (HW-DR-0140). \
                 The pointers it would hold are not in this directory"
                .to_string(),
            Verdict::RegionRefused {
                declared,
                name,
                reason,
                unreadable,
            } => format!(
                "not written: {reason}. The `shelf_sections` declaration with output \
                 `{declared}` and region `{name}` names it: {}, or change the declaration",
                match unreadable {
                    true => "put a UTF-8 text file that this engine can read at that path",
                    false => "mark the region in that file",
                }
            ),
        }
    }
}

/// `--check` only: the committed artifacts were written by an emitter set that
/// is not this build's.
///
/// The premise of the whole comparison is that both sides were produced by the
/// same emitters. [`crate::emitters`] carries why that premise needs a witness
/// and why nothing derives one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Producer {
    /// The emitter set the committed descriptor records.
    pub recorded: u32,
    /// The [`crate::emitters::EMITTER_SET`] this build carries.
    pub current: u32,
}

impl Producer {
    /// The one sentence a run with a producer difference ends with.
    ///
    /// It names no remedy, and that is the point. A projection that differs
    /// because the corpus moved and one that differs because an emitter moved
    /// are the same diff, so a run in this state cannot say which command
    /// helps. Naming one anyway is how the two engines flip-flop.
    pub fn line(&self) -> String {
        format!(
            "the committed {} records emitter set {}, and this engine writes emitter set {}. \
             A projection that differs below can be a corpus that moved or an emitter that \
             moved, and this run cannot tell which. Settle which engine this repository \
             regenerates with before you act on anything above",
            descriptor::PATH,
            self.recorded,
            self.current,
        )
    }
}

/// One line of the report.
#[derive(Clone, Debug)]
pub struct Wrote {
    pub path: String,
    pub kind: Kind,
    pub verdict: Verdict,
    /// The `sha256:` digest of the file this run left on disk, in the form a
    /// `harvests` pin takes (#1310). `headwater export` alone sets it, and
    /// only where the file then holds the bytes the plan derived: a written,
    /// a rewritten or an unchanged output.
    pub digest: Option<String>,
}

/// An `agent_rules` declaration whose output gives no source a path. See
/// [`Plan::pathless`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pathless {
    /// The index of the declaration in `projections`.
    pub index: usize,
    /// The output as declared.
    pub output: String,
}

impl Pathless {
    /// The declaration by its address and its output, as every message names
    /// it.
    pub fn named(&self) -> String {
        format!("`projections.{}` ({})", self.index, self.output)
    }
}

/// What a run of the verb did.
#[derive(Clone, Debug, Default)]
pub struct Report {
    pub wrote: Vec<Wrote>,
    pub unwritten: Vec<Unwritten>,
    /// Carried from the plan. See [`Plan::one_line`].
    pub one_line: std::collections::BTreeSet<String>,
    /// Carried from the plan, because a reader of a run reads a report and
    /// never a plan.
    pub refused: Vec<RefusedTranscript>,
    /// Carried from the plan, for the reason `refused` is. It never enters
    /// [`Report::has_errors`]. See [`MovedSinceRecording`].
    pub moved_since_recording: Vec<MovedSinceRecording>,
    /// Carried from the plan, for the reason `refused` is. See
    /// [`DefectiveArms`].
    pub defective_arms: Vec<DefectiveArms>,
    /// Carried from the plan, for the reason `refused` is. See
    /// [`AmbiguousArms`].
    pub ambiguous_arms: Vec<AmbiguousArms>,
    /// Carried from the plan, for the reason `refused` is. It never enters
    /// [`Report::has_errors`]. See [`UnreadableDocument`].
    pub unreadable: Vec<UnreadableDocument>,
    /// Marked files no declaration writes. An error in both directions of the
    /// verb: `generate` does not delete files, so writing the plan does not
    /// clear one.
    pub orphaned: Vec<Orphaned>,
    /// Carried from the plan: the stated files of another repository that the
    /// run accepted. Never an error, and printed by both directions of the
    /// verb, because an acceptance that prints nothing is a silent pass
    /// (#2557).
    pub delivered: Vec<delivered::Accepted>,
    /// Carried from the plan: the stated entries that the run refused. An
    /// error in both directions of the verb, and a refusal before the first
    /// write.
    pub misdelivered: Vec<delivered::Refused>,
    /// Carried from the plan, sorted and once each. An error in both
    /// directions of the verb, and not a refusal before the first write, so a
    /// write still writes every other file (HW-DR-0171). See
    /// [`Plan::unserved`].
    pub unserved: Vec<String>,
    /// Carried from the plan. An error on the terms of
    /// [`Report::unserved`]. See [`Plan::pathless`].
    pub pathless: Vec<Pathless>,
    /// Whether this run wrote anything, or only compared.
    pub checked: bool,
    /// `--check` only: the committed artifacts name an emitter set that is not
    /// this build's. `None` where they agree, and `None` where the committed
    /// descriptor records none at all, because an absent member is a descriptor
    /// an earlier engine wrote rather than a disagreement.
    pub producer: Option<Producer>,
    /// `--check` only: this run did not compare the emitter set, because the
    /// repository states that it does not commit its corpus descriptor
    /// (#2578). The number in an ignored file says nothing about which engine
    /// wrote the committed projections.
    pub producer_unread: bool,
    /// A write only: the number of passes [`write_settled`] ran, where every
    /// one of them wrote a file and the last therefore proves nothing. `None`
    /// for a run that settled and for every `--check`.
    pub unsettled: Option<usize>,
    /// A write or a publish only: the run found a refusal before its first
    /// write, so it wrote no file. False where a later pass refused after an
    /// earlier one wrote, as [`write_settled`] says. See
    /// [`Report::refuses_before_writing`].
    pub withheld: bool,
}

impl Report {
    pub fn has_errors(&self) -> bool {
        self.halts() || !self.unserved.is_empty() || !self.pathless.is_empty()
    }

    /// Every term of [`Report::has_errors`] but [`Report::unserved`] and
    /// [`Report::pathless`], which is what stops [`write_settled`] from
    /// writing another pass. A source with no path of its own, or a
    /// declaration that gives no source one, fails the run and does not stop
    /// the passes, because another pass can still settle every other file.
    fn halts(&self) -> bool {
        self.producer.is_some()
            || self.unsettled.is_some()
            || self.wrote.iter().any(|wrote| wrote.verdict.is_error())
            || !self.orphaned.is_empty()
            || !self.misdelivered.is_empty()
            || self.refused.iter().any(|refused| refused.held)
            || !self.defective_arms.is_empty()
            || !self.ambiguous_arms.is_empty()
    }

    /// Whether a write or a publish run refuses before its first write
    /// (#1466 for `generate`, #1510 for `headwater export`).
    ///
    /// These are the terms of [`Report::has_errors`] that a run knows before it
    /// writes a file and that leave the tree as it is. A path that the engine cannot read (`Unread`,
    /// #2603) is one of the verdicts that a run gives before it writes, so it
    /// adds no term. The others are not here: `producer`,
    /// `Differs` and `Missing` are `--check` only, and a `Failed` write, an
    /// unsettled run and a refusal on a later pass can only follow a write, as
    /// [`write_settled`] says. `unserved` and `pathless` are known before the
    /// write and cost no other projection its file, so they stop none. A
    /// refusal whose state releases it is not a refusal of the run, so it does
    /// not stop the write.
    pub fn refuses_before_writing(&self) -> bool {
        !self.ambiguous_arms.is_empty()
            || !self.defective_arms.is_empty()
            || self.refused.iter().any(|refused| refused.held)
            || !self.orphaned.is_empty()
            || !self.misdelivered.is_empty()
            || self.wrote.iter().any(|wrote| wrote.verdict.stops_a_write())
    }

    /// The one sentence a failing run ends with, or `None` where it did not
    /// fail.
    ///
    /// The choice lives here rather than in the caller because it is a fact
    /// about the run and not about the terminal it is printed to, and because
    /// there is one bar the caller cannot be trusted with: a producer
    /// difference must not carry the instruction to regenerate. A caller that
    /// composed the sentence itself would be a second place that decision
    /// could go wrong, and the fixture that holds the bar could only reach one
    /// of them.
    pub fn remedy(&self) -> Option<String> {
        // The sentence can quote a transcript path or an arm, which a
        // document supplies, so it goes through `visible` whole (#2069).
        let sentence = visible(&self.sentence()?).into_owned();
        Some(match self.withheld {
            true => format!(
                "{sentence}. This run refused before its first write, so it wrote nothing and the \
                 tree is as it was"
            ),
            false => sentence,
        })
    }

    /// The one sentence a failing run of `headwater export` ends with, or
    /// `None` where it did not fail.
    ///
    /// The drift sentence claims a difference, so it is for an export that the
    /// run compared, or tried to write. Three states come before it. A
    /// producer difference is one in which this run cannot know what a
    /// difference means. A publish that refused before its first write wrote
    /// nothing (#1510), and [`Report::remedy`] says so. A check of an output
    /// that it did not read compared nothing there (#2720).
    pub fn export_remedy(&self) -> Option<String> {
        const DRIFT: &str = "a declared export is not what this corpus and this lock produce";
        if let Some(producer) = &self.producer {
            return Some(producer.line());
        }
        if self.withheld {
            return self.remedy();
        }
        if !self.has_errors() {
            return None;
        }
        let failed = |unread: bool| {
            self.wrote
                .iter()
                .any(|wrote| wrote.verdict.is_error() && wrote.verdict.compared_nothing() == unread)
        };
        Some(match (failed(true), failed(false)) {
            (false, _) => DRIFT.to_string(),
            (true, false) => "this run did not read a declared export, so it did not compare it. \
                 The line under its path above says why"
                .to_string(),
            (true, true) => format!(
                "{DRIFT}. This run also did not read another declared export, so it did not \
                 compare that one. The line under each path above says which"
            ),
        })
    }

    /// The remedy for the failure, before [`Report::remedy`] says whether the
    /// run wrote anything.
    fn sentence(&self) -> Option<String> {
        if let Some(producer) = &self.producer {
            return Some(producer.line());
        }
        if !self.has_errors() {
            return None;
        }
        // Before the drift sentences, because both of them name a verb to run
        // and running this one again is what the passes already did.
        if let Some(passes) = self.unsettled {
            return Some(format!(
                "each of the {passes} passes of this run wrote a file, so the tree it left is not \
                 one `headwater generate --check` accepts. A projection reads a value that \
                 another projection writes, in a cycle that more passes do not settle, and that \
                 is a defect in the declarations or in this engine rather than in the corpus"
            ));
        }
        // Before the mismatch branch below and for the same reason one hop
        // earlier: an ambiguous key is what stops a pairing from being
        // chosen at all, and it is checked before a mismatch between a
        // pairing this run did manage to choose.
        if let Some(ambiguous) = self.ambiguous_arms.first() {
            return Some(format!(
                "{}. Retire the stale or superseded transcript on whichever arm carries more \
                 than one, so a pair this run can compare is the only one left",
                ambiguous.line()
            ));
        }
        // Before the refused-transcript branch and for the same reason: a
        // mismatch between two arms is a failure of the corpus and not of the
        // regeneration, and no state either transcript declares is the remedy
        // for it.
        if let Some(defective) = self.defective_arms.first() {
            return Some(format!(
                "{}. Record the defective sessions again, or find why the recorder wrote fewer \
                 keys for one arm",
                defective.line()
            ));
        }
        // Before the two below, because a refused transcript is a failure of
        // the corpus rather than of the regeneration, and the remedy for it is
        // the one thing regenerating cannot supply. A run that told a reader to
        // regenerate here would be telling them to rewrite the refusal.
        if let Some(refused) = self.refused.iter().find(|refused| refused.held) {
            return Some(format!(
                "`{}` is refused by {}, so a result for it can hold no verdict. Regenerating \
                 refuses again. Record the session again against this tree, or retire the \
                 transcript to a state whose role is terminal until somebody does",
                refused.transcript, refused.confirmation
            ));
        }
        // Before the drift sentences, because a second run of this verb
        // writes these sources no more than this one did (HW-DR-0171,
        // HW-DR-0211). A run can hold both faults, and each has its own
        // remedy, so it names both.
        let undeliverable: Vec<String> = [self.pathless_sentence(), self.unserved_sentence()]
            .into_iter()
            .flatten()
            .collect();
        if !undeliverable.is_empty() {
            return Some(undeliverable.join(". Also, "));
        }
        // Before the drift sentences, because a refused entry is a statement
        // of the declaration that the tree does not bear out. No marked file
        // need be there, and a second run of this verb refuses again (#2557).
        if !self.misdelivered.is_empty() {
            let named: Vec<String> = self
                .misdelivered
                .iter()
                .map(|refused| format!("`{}`", refused.path))
                .collect();
            return Some(format!(
                "`{}` in `.headwater/taxonomy.yml` states {} that this tree does not bear out: \
                 {}. The line under each path above says why. Correct or remove each entry, \
                 because a second run of this verb refuses again",
                headwater_resolve::delivered::DELIVERED,
                match named.len() {
                    1 => "1 entry".to_string(),
                    n => format!("{n} entries"),
                },
                named.join(", ")
            ));
        }
        // A projection that drifted and a marked file this run did not write
        // are two failures with two remedies, and printing the first remedy
        // for the second tells a reader to run the verb that cannot help. A
        // write refuses on an orphan and on the verdicts of `stops_a_write`,
        // and then it does not repair the drift beside one either. So the
        // drift sentence is last (#2720).
        let sentence = if !self.checked {
            "a projection did not write"
        } else if self.wrote.iter().any(|wrote| wrote.verdict.stops_a_write()) {
            "a projection cannot be written, and the line under its path above says why. \
             `headwater generate` refuses, and writes nothing, until that is corrected"
        } else if !self.orphaned.is_empty() {
            "a marked file is committed that this run does not write. Running this \
             verb again writes it no more, and the line under it above says why"
        } else {
            "a projection is not what this corpus and this lock produce. Run \
             `headwater generate` and commit the result"
        };
        Some(sentence.to_string())
    }

    /// The half of [`Report::sentence`] for the sources with no path of
    /// their own, or `None` where there is none.
    fn unserved_sentence(&self) -> Option<String> {
        if self.unserved.is_empty() {
            return None;
        }
        let named: Vec<String> = self
            .unserved
            .iter()
            .map(|source| format!("`{source}`"))
            .collect();
        let (count, them) = match named.len() {
            1 => ("1 source".to_string(), "it"),
            n => (format!("{n} sources"), "them"),
        };
        Some(format!(
            "an `agent_rules` output gives {count} no rule path of {} own, so no file is \
             written for {them}: {}. The line under each path above says why. Change the \
             output template, for example with `{{folder}}` or `{{id}}`, or rename a source",
            match named.len() {
                1 => "its",
                _ => "their",
            },
            named.join(", ")
        ))
    }

    /// The half of [`Report::sentence`] for the declarations that give no
    /// source a path, or `None` where there is none. It counts no source,
    /// because the fault stands with none.
    fn pathless_sentence(&self) -> Option<String> {
        if self.pathless.is_empty() {
            return None;
        }
        let named: Vec<String> = self.pathless.iter().map(Pathless::named).collect();
        Some(format!(
            "no rule file is written for {}, because an `agent_rules` output must give each \
             document a file of its own. The line under each output above says why. Write an \
             output that holds `{{name}}` or `{{id}}` and no `{{dir}}`, or exactly \
             `{{dir}}/AGENTS.md`",
            named.join(", ")
        ))
    }

    /// The report, which states what it did not do as well as what it did.
    ///
    /// `mode` is the terminal state of standard output, and
    /// `docs/interfaces/headwater-generate.md` is what it answers to: the
    /// default senses the stream and colors only there. A heading takes
    /// [`Role::Heading`], every path takes [`Role::Path`], and the verdict and
    /// reason lines under a path take dim weight, because HW-DR-0045's table
    /// gives already-stated context no hue. Nothing here is filled, so paint
    /// and layout do not meet — see `Route::render` for the case where they do.
    ///
    /// Every path and every line under one goes through `visible` before it
    /// is painted, because a path or a reason can quote a value that a
    /// document supplies (#2069). A clean value is borrowed back unchanged.
    pub fn render(&self, mode: ColorMode) -> String {
        let mut out = String::new();
        // First, because it is what decides whether anything below can be read
        // as drift at all.
        if let Some(producer) = &self.producer {
            out.push_str(&paint(Role::Heading, "producer identity", mode));
            out.push('\n');
            out.push_str(&format!(
                "  committed {}: emitter set {}\n",
                paint(Role::Path, descriptor::PATH, mode),
                producer.recorded
            ));
            out.push_str(&format!(
                "  this engine: emitter set {}\n\n",
                producer.current
            ));
        }
        if self.producer_unread {
            out.push_str(&dim(
                "emitter set: not compared, because this repository states in \
                 `descriptor.committed` that it does not commit the file that records it",
                mode,
            ));
            out.push_str("\n\n");
        }
        match self.checked {
            true => out.push_str(&paint(
                Role::Heading,
                "projections, held to regeneration",
                mode,
            )),
            false => out.push_str(&paint(Role::Heading, "projections", mode)),
        }
        // The newline is pushed after the paint and never inside it, here and
        // at the two headings below. An SGR reset written after `\n` would
        // leave the attribute open across the line break, which a terminal
        // renders as a bold blank line.
        out.push('\n');
        match self.wrote.is_empty() {
            true => out.push_str("  no declaration produced a file\n"),
            false => {
                for wrote in &self.wrote {
                    out.push_str(&format!(
                        "  {} {}\n",
                        wrote.kind.name(),
                        paint(Role::Path, &visible(&wrote.path), mode)
                    ));
                    out.push_str(&dim(
                        &format!("    {}", visible(&wrote.verdict.line())),
                        mode,
                    ));
                    out.push('\n');
                    // Under the verdict and never inside it, in the form a
                    // `harvests.<name>.digest` takes (#1310).
                    if let Some(digest) = &wrote.digest {
                        out.push_str(&dim(&format!("    digest {digest}"), mode));
                        out.push('\n');
                    }
                }
            }
        }
        // Before the two sections below. A result whose transcript was refused
        // is not drift and it is not an unwritten projection: the file is
        // exactly what this corpus derives, and what is wrong is the corpus.
        if !self.unreadable.is_empty() {
            out.push('\n');
            out.push_str(&paint(Role::Heading, "unreadable documents", mode));
            out.push('\n');
            for unreadable in &self.unreadable {
                out.push_str(&format!(
                    "  {}\n",
                    paint(Role::Path, &visible(&unreadable.path), mode)
                ));
                out.push_str(&dim(&format!("    {}", visible(&unreadable.detail)), mode));
                out.push('\n');
            }
        }
        if !self.refused.is_empty() {
            out.push('\n');
            out.push_str(&paint(Role::Heading, "refused transcripts", mode));
            out.push('\n');
            for refused in &self.refused {
                out.push_str(&format!(
                    "  {}\n",
                    paint(Role::Path, &visible(&refused.transcript), mode)
                ));
                out.push_str(&dim(&format!("    {}", visible(&refused.line())), mode));
                out.push('\n');
            }
        }
        if !self.moved_since_recording.is_empty() {
            out.push('\n');
            out.push_str(&paint(
                Role::Heading,
                "results whose recorded lock, read set or selection moved",
                mode,
            ));
            out.push('\n');
            for moved in &self.moved_since_recording {
                out.push_str(&format!(
                    "  {}\n",
                    paint(Role::Path, &visible(&moved.transcript), mode)
                ));
                out.push_str(&dim(&format!("    {}", visible(&moved.line())), mode));
                out.push('\n');
            }
        }
        if !self.defective_arms.is_empty() {
            out.push('\n');
            out.push_str(&paint(Role::Heading, "defective arms", mode));
            out.push('\n');
            for defective in &self.defective_arms {
                out.push_str(&format!(
                    "  {} / {}\n",
                    paint(Role::Path, &visible(&defective.present), mode),
                    paint(Role::Path, &visible(&defective.absent), mode)
                ));
                out.push_str(&dim(&format!("    {}", visible(&defective.line())), mode));
                out.push('\n');
            }
        }
        if !self.ambiguous_arms.is_empty() {
            out.push('\n');
            out.push_str(&paint(Role::Heading, "ambiguous arms", mode));
            out.push('\n');
            for ambiguous in &self.ambiguous_arms {
                out.push_str(&format!(
                    "  {}\n",
                    paint(Role::Path, &visible(&ambiguous.selection), mode)
                ));
                out.push_str(&dim(&format!("    {}", visible(&ambiguous.line())), mode));
                out.push('\n');
            }
        }
        if !self.orphaned.is_empty() {
            out.push('\n');
            out.push_str(&paint(
                Role::Heading,
                "marked, and written by no declaration",
                mode,
            ));
            out.push('\n');
            for orphaned in &self.orphaned {
                out.push_str(&format!(
                    "  {}\n",
                    paint(Role::Path, &visible(&orphaned.path), mode)
                ));
                out.push_str(&dim(&format!("    {}", visible(&orphaned.line())), mode));
                out.push('\n');
            }
        }
        if !self.misdelivered.is_empty() {
            out.push('\n');
            out.push_str(&paint(Role::Heading, delivered::REFUSED, mode));
            out.push('\n');
            for refused in &self.misdelivered {
                out.push_str(&format!(
                    "  {}\n",
                    paint(Role::Path, &visible(&refused.path), mode)
                ));
                out.push_str(&dim(&format!("    {}", visible(&refused.line())), mode));
                out.push('\n');
            }
        }
        if !self.delivered.is_empty() {
            out.push('\n');
            out.push_str(&paint(Role::Heading, delivered::ACCEPTED, mode));
            out.push('\n');
            for accepted in &self.delivered {
                out.push_str(&format!(
                    "  {}\n",
                    paint(Role::Path, &visible(&accepted.path), mode)
                ));
                out.push_str(&dim(&format!("    {}", visible(&accepted.line())), mode));
                out.push('\n');
            }
        }
        if !self.unwritten.is_empty() {
            out.push('\n');
            out.push_str(&paint(
                Role::Heading,
                "what this verb does not write, and why",
                mode,
            ));
            out.push('\n');
            for lines in self.unwritten.chunk_by(|one, next| {
                one.kind == next.kind
                    && one.reason == next.reason
                    && self.one_line.contains(&one.reason)
            }) {
                let unwritten = &lines[0];
                let paths: Vec<&str> = lines.iter().map(|line| line.at.as_str()).collect();
                out.push_str(&format!(
                    "  {} {}\n",
                    unwritten.kind.name(),
                    paint(Role::Path, &visible(&paths.join(", ")), mode)
                ));
                out.push_str(&dim(&format!("    {}", visible(&unwritten.reason)), mode));
                out.push('\n');
            }
        }
        out
    }
}

/// Write the plan.
///
/// One plan, written once. `headwater generate` calls [`write_settled`]
/// instead, because one plan is not always the tree the next plan reads.
pub fn write(root: &Path, plan: &Plan) -> Report {
    run(root, plan, Mode::Write)
}

/// Write the plan, the uncommitted outputs included.
///
/// This is `headwater export`, the publish step. An output declared
/// `committed: false` is built here and nowhere else, so this is the one
/// writer that does not skip it. [`write`](fn@write) and [`check`] leave it alone,
/// because the tree does not hold it.
///
/// It refuses before its first write as [`write`](fn@write) does: where
/// [`Report::refuses_before_writing`] holds, it writes no file, the
/// uncommitted outputs included, and [`Report::withheld`] says so (#1510).
pub fn publish(root: &Path, plan: &Plan) -> Report {
    run(root, plan, Mode::Publish)
}

/// What [`run`] does with each output.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    /// `generate`: write every committed output.
    Write,
    /// `export` with no `--check`: write every output.
    Publish,
    /// `--check`: compare every committed output, and write nothing.
    Check,
}

/// The most passes [`write_settled`] runs before it says the run did not
/// settle.
///
/// A chain of projections `n` deep settles in `n + 1` passes: one write per
/// link, and one pass that writes nothing and proves it. This repository's
/// deepest chain is two links, a `shelf_sections` summary that a `shelf_index`
/// prints. Four passes admit one link more than that, and a run that needs a
/// fifth is a cycle rather than a chain, which no number of passes settles.
pub const PASSES: usize = 4;

/// Write a plan, read the tree again, and repeat until a pass writes nothing.
///
/// # Why one pass is not enough
///
/// A plan reads the corpus as it is on disk, and a projection whose output
/// declares an identity is a document of that corpus.
/// [HW-DR-0063](../../../../docs/decisions/0063-every-required-facet-of-a-generated-document-is-derived-and-the-emitter-composes-the-summary.md)
/// has its emitter compose the summary, so a summary can carry a count that
/// the same run changes. A second projection that prints that summary, such as
/// the shelf index of the shelf the first output sits on, reads the value from
/// before the run. So one pass exited 0, `generate --check` then failed, and a
/// second pass repaired it
/// ([#842](https://github.com/headwater-ai/headwater/issues/842)). The commit
/// gate did not catch it, because a stale projection is no finding of `check`.
///
/// # Why passes, and not an order
///
/// Running the composing emitters first would fix the one chain known today,
/// and only by knowing which emitter reads which value. Each new projection
/// kind would then need a second declaration of what it reads and writes,
/// kept in step by hand. A pass reads the tree through the same loader as every
/// other run, so every value that one output feeds to another is covered, and
/// the pass that writes nothing is the proof that `--check` holds the result.
///
/// `planned` builds a plan from the tree as it is now. The caller owns the
/// loading, because the loader lives in the command line and a test builds its
/// own. A pass whose write failed stops the run, since a later plan would read
/// a tree that the failure left part written.
///
/// # What can still fail after a write
///
/// A pass refuses before its first write wherever the refusal can be known
/// then, and [`Report::refuses_before_writing`] names those six. A pass that
/// refuses therefore writes nothing. Where that is the first pass, the run
/// stops with the tree as it found it (#1466). Three failures can still come
/// after a write:
///
/// - [`Verdict::Failed`]: the operating system refused a write. No check
///   before the write can know that the write will fail.
/// - [`Report::unsettled`]: a cycle between projections. Only the writes of
///   each pass show that the next pass writes again.
/// - an error from `planned`, or a new refusal, on a later pass. The first
///   pass writes only marked outputs and never a transcript. So a later pass
///   reads something new only from this engine's own output, which is a
///   defect in this engine, or from a file another writer landed while the run
///   was between passes, such as a recorder. Nothing this run can check
///   before its first write sees a file that is not there yet.
///
/// Where a later pass refuses, the report lists what the earlier passes wrote,
/// and [`Report::withheld`] is false, so the report does not say that the run
/// wrote nothing.
///
/// The report states each path once, with what the first pass that changed
/// it did. The remaining sections come from the last pass, which is the one
/// that read the settled tree.
pub fn write_settled<E>(
    root: &Path,
    mut planned: impl FnMut() -> Result<Plan, E>,
) -> Result<Report, E> {
    let mut seen: Vec<Wrote> = Vec::new();
    let mut pass = 0;
    loop {
        pass += 1;
        let mut report = write(root, &planned()?);
        let changed = report.wrote.iter().any(|wrote| {
            matches!(
                wrote.verdict,
                Verdict::Written | Verdict::Rewritten | Verdict::Removed
            )
        });
        for wrote in &report.wrote {
            match seen.iter_mut().find(|earlier| earlier.path == wrote.path) {
                Some(earlier) if earlier.verdict == Verdict::Unchanged => {
                    earlier.verdict = wrote.verdict.clone();
                }
                Some(_) => {}
                None => seen.push(wrote.clone()),
            }
        }
        if !changed || report.halts() || pass == PASSES {
            report.wrote = seen;
            // A later pass that refused wrote nothing itself, and an earlier
            // pass did write, so the run as a whole did not leave the tree as
            // it found it and must not say it did.
            if report.wrote.iter().any(|wrote| {
                matches!(
                    wrote.verdict,
                    Verdict::Written | Verdict::Rewritten | Verdict::Removed
                )
            }) {
                report.withheld = false;
            }
            if changed && !report.halts() {
                report.unsettled = Some(pass);
            }
            return Ok(report);
        }
    }
}

/// Compare the plan against what is committed, and write nothing.
///
/// This is the same comparison `headwater taxonomy resolve --check` performs
/// over the lock: build what the sources produce, read what is committed, and
/// report the difference rather than repair it. The difference between the two
/// verbs is what they read. `resolve --check` reads the taxonomy sources, so it
/// answers "is this lock current". This reads the corpus *through* the lock, so
/// it answers "is this artifact current". A corpus edit moves this one and never
/// that one, which is why they are two flags and not one.
pub fn check(root: &Path, plan: &Plan) -> Report {
    run(root, plan, Mode::Check)
}

/// Whether a join of `path` onto the root would land outside the repository
/// (#1967). An `agent_rules` path of a root in a subfolder opens with
/// [`Plan::above`], the walk to the top level that the emitter added, so that
/// walk is stripped once and the rest is held as any other path is. A path of
/// any other kind is held whole.
fn escapes(plan: &Plan, kind: Kind, path: &str) -> bool {
    let held = match kind {
        Kind::AgentRules => path.strip_prefix(plan.above.as_str()).unwrap_or(path),
        _ => path,
    };
    headwater_resolve::containment::escapes(held).is_some()
}

/// Whether `path` holds something a per-directory output yields to: a
/// symlink, a directory or any other entry that is not a regular file, or a
/// regular file with no marker. Nothing at the path yields nothing.
fn yields_to(path: &Path, relative: &str) -> bool {
    match std::fs::symlink_metadata(path) {
        Err(_) => false,
        Ok(metadata) if !metadata.is_file() => true,
        Ok(_) => !std::fs::read_to_string(path)
            .is_ok_and(|text| headwater_mark::carries_marker(relative, &text)),
    }
}

fn run(root: &Path, plan: &Plan, mode: Mode) -> Report {
    let checking = mode == Mode::Check;
    // Before any artifact's bytes are compared, and only under `--check`: a
    // write stamps the current emitter set, so the writing path can never
    // produce a tree it would then refuse to trust.
    // A repository that does not commit the descriptor has no committed record
    // of the set, and the number in a local copy is not one.
    let producer_unread = checking && plan.descriptor_uncommitted;
    let producer = match checking && !producer_unread {
        false => None,
        true => committed_emitter_set(root).and_then(|recorded| {
            match recorded == emitters::EMITTER_SET {
                true => None,
                false => Some(Producer {
                    recorded,
                    current: emitters::EMITTER_SET,
                }),
            }
        }),
    };
    let mut report = Report {
        checked: checking,
        unwritten: plan.unwritten.clone(),
        one_line: plan.one_line.clone(),
        orphaned: plan.orphaned.clone(),
        delivered: plan.delivered.clone(),
        misdelivered: plan.misdelivered.clone(),
        refused: plan.refused.clone(),
        moved_since_recording: plan.moved_since_recording.clone(),
        defective_arms: plan.defective_arms.clone(),
        ambiguous_arms: plan.ambiguous_arms.clone(),
        unreadable: plan.unreadable.clone(),
        unserved: {
            let mut unserved = plan.unserved.clone();
            unserved.sort();
            unserved.dedup();
            unserved
        },
        pathless: plan.pathless.clone(),
        producer,
        producer_unread,
        ..Report::default()
    };
    // Each output this run would write, by its line in the report. Nothing is
    // written until every verdict is known, so that a refusal a later output
    // raises cannot follow a write an earlier one made (#1466).
    let mut pending: Vec<(usize, std::path::PathBuf, &str)> = Vec::new();
    for output in &plan.outputs {
        // Neither written nor compared, and the file is not read: a copy that
        // a local `headwater export` left there is the publish step's output,
        // and neither `generate` nor its gate owns it. The corpus descriptor is
        // not one of these: `generate` writes it whether or not the repository
        // commits it, because an agent opens it in the tree (#2578).
        let descriptor = output.kind == Kind::CorpusDescriptor;
        if !output.committed && !descriptor && mode != Mode::Publish {
            report.wrote.push(Wrote {
                path: output.path.clone(),
                kind: output.kind,
                verdict: Verdict::Uncommitted,
                digest: None,
            });
            continue;
        }
        // Each kind writes its own content format whatever the extension, and
        // the census reads the marker by the extension. An output whose marker
        // the census would not read is a file nothing reports once its
        // declaration moves (#1344), and one this verb could not overwrite
        // again, so it is neither written nor compared.
        if !headwater_mark::marks_format(&output.path)
            || !headwater_mark::carries_marker(&output.path, &output.bytes)
        {
            report.wrote.push(Wrote {
                path: output.path.clone(),
                kind: output.kind,
                verdict: Verdict::MarkerUnread,
                digest: None,
            });
            continue;
        }
        // The lock reader refuses a declared path that leaves the repository,
        // and this is the second guard: whatever the declaration, a join that
        // lands outside the root is neither read nor written (#1967).
        if escapes(plan, output.kind, &output.path) {
            report.wrote.push(Wrote {
                path: output.path.clone(),
                kind: output.kind,
                verdict: Verdict::Escapes,
                digest: None,
            });
            continue;
        }
        let path = root.join(&output.path);
        // A per-directory file yields to anything at its path that is not a
        // marked regular file, and the type is read before the content, so
        // that a symlink, even one to a marked file, is never followed
        // (HW-DR-0140).
        if output.yields() && yields_to(&path, &output.path) {
            report.wrote.push(Wrote {
                path: output.path.clone(),
                kind: output.kind,
                verdict: Verdict::Yielded,
                digest: None,
            });
            continue;
        }
        // The marker of a file that cannot be read is not known, so the run
        // neither writes there nor calls the output absent (#2603).
        let (committed, unread) = match text_at(&path) {
            Ok(text) => (text, None),
            Err(error) => (None, Some(error)),
        };
        let verdict = match (unread, &committed, checking) {
            // The failed read decides before everything else does, and under
            // every declaration: no arm below may take it for an absent file.
            (Some(error), _, _) => Verdict::Unread {
                kind: output.kind,
                declared: output.declared.clone(),
                error,
            },
            (None, Some(text), _) if text == &output.bytes => Verdict::Unchanged,
            // The marker decides before the difference does. A file that is
            // there and unmarked is authored, and reporting it as drift would
            // tell a reader to run the verb that destroys it.
            (None, Some(text), _) if !headwater_mark::carries_marker(&output.path, text) => {
                Verdict::Occupied {
                    kind: output.kind,
                    declared: output.declared.clone(),
                }
            }
            (None, Some(_), true) if descriptor && !output.committed => {
                Verdict::DescriptorNotCurrent
            }
            (None, None, true) if descriptor && !output.committed => Verdict::DescriptorAbsent,
            (None, Some(_), true) => Verdict::Differs,
            (None, None, true) => Verdict::Missing,
            (None, Some(_), false) => Verdict::Rewritten,
            (None, None, false) => Verdict::Written,
        };
        if matches!(verdict, Verdict::Written | Verdict::Rewritten) {
            pending.push((report.wrote.len(), path, &output.bytes));
        }
        // The digest of the plan's bytes, which `put` writes verbatim, so it
        // is the digest of the file once the write lands. A verdict that
        // leaves no such file takes it away below, once every write settled.
        let digest =
            (mode == Mode::Publish).then(|| headwater_hash::digest(output.bytes.as_bytes()));
        report.wrote.push(Wrote {
            path: output.path.clone(),
            kind: output.kind,
            verdict,
            digest,
        });
    }
    // Each region of an authored file (HW-DR-0181). The file is read once and
    // every region of it is spliced into one text, so two regions of one file
    // are one write that holds both.
    let mut filled: std::collections::BTreeMap<std::path::PathBuf, (String, Vec<usize>)> =
        std::collections::BTreeMap::new();
    for region in &plan.regions {
        let at = region.at();
        if escapes(plan, Kind::ShelfSections, &region.path) {
            report.wrote.push(Wrote {
                path: at,
                kind: Kind::ShelfSections,
                verdict: Verdict::Escapes,
                digest: None,
            });
            continue;
        }
        let path = root.join(&region.path);
        let refusal = |reason: String, unreadable: bool| Verdict::RegionRefused {
            declared: region.path.clone(),
            name: region.name.clone(),
            reason,
            unreadable,
        };
        let refused = |reason: String| refusal(reason, false);
        let text = match filled.get(&path) {
            Some((text, _)) => Ok(Some(text.clone())),
            None => text_at(&path),
        };
        let verdict = match text {
            Err(error) => refusal(
                format!(
                    "`{}` cannot be read as text ({error}), so no region of it is filled",
                    region.path
                ),
                true,
            ),
            Ok(None) => refused(format!(
                "`{}` is not there, and a region projection never makes a file",
                region.path
            )),
            Ok(Some(text)) if headwater_mark::carries_marker(&region.path, &text) => {
                refused(format!(
                "`{}` carries the generated-file marker, and a region is filled only in a file \
                 that a person wrote",
                region.path
            ))
            }
            Ok(Some(text)) => match headwater_graph::anchors::region_range(
                text.as_bytes(),
                &region.path,
                &region.name,
            ) {
                Err(reason) => refused(reason),
                Ok(range) if text[range.clone()] == region.bytes => Verdict::Unchanged,
                Ok(_) if checking => Verdict::Differs,
                Ok(range) => {
                    let spliced = format!(
                        "{}{}{}",
                        &text[..range.start],
                        region.bytes,
                        &text[range.end..]
                    );
                    let entry = filled.entry(path).or_default();
                    entry.0 = spliced;
                    entry.1.push(report.wrote.len());
                    Verdict::Rewritten
                }
            },
        };
        report.wrote.push(Wrote {
            path: at,
            kind: Kind::ShelfSections,
            verdict,
            digest: None,
        });
    }
    // A marked rule file at a path an `agent_rules` withholds is held as stale by
    // `--check` and removed by a write (#2090). An unmarked file there is
    // authored, and nothing here reads or removes it. A file that is not text
    // shows no marker, so it gets the same silence (#2720).
    let mut removals: Vec<(usize, std::path::PathBuf)> = Vec::new();
    for pruned in &plan.pruned {
        if escapes(plan, Kind::AgentRules, pruned) {
            continue;
        }
        let path = root.join(pruned);
        // A symlink is neither followed nor removed, even one to a marked
        // file: the link is not this engine's output.
        let regular = std::fs::symlink_metadata(&path).is_ok_and(|metadata| metadata.is_file());
        let marked = regular
            && std::fs::read_to_string(&path)
                .is_ok_and(|text| headwater_mark::carries_marker(pruned, &text));
        if !marked {
            continue;
        }
        if !checking {
            removals.push((report.wrote.len(), path));
        }
        report.wrote.push(Wrote {
            path: pruned.clone(),
            kind: Kind::AgentRules,
            verdict: match checking {
                true => Verdict::Pruned,
                false => Verdict::Removed,
            },
            digest: None,
        });
    }
    // `generate` (#1466) and `headwater export` (#1510) alike, because a
    // publish that refuses after a partial write leaves a published directory
    // half updated. `--check` writes nothing either way.
    report.withheld = mode != Mode::Check && report.refuses_before_writing();
    for (line, path, bytes) in pending {
        let verdict = &mut report.wrote[line].verdict;
        *verdict = match report.withheld {
            true => Verdict::Withheld,
            false => put(&path, bytes, verdict.clone()),
        };
    }
    for (path, (text, lines)) in filled {
        let verdict = match report.withheld {
            true => Verdict::Withheld,
            false => put(&path, &text, Verdict::Rewritten),
        };
        for line in lines {
            report.wrote[line].verdict = verdict.clone();
        }
    }
    // A digest names a file that holds the plan's bytes. An occupied path
    // holds authored bytes, a path that the engine cannot read holds bytes
    // that are not the plan's, and a write that was withheld or failed left
    // no such file.
    for wrote in &mut report.wrote {
        if !matches!(
            wrote.verdict,
            Verdict::Written | Verdict::Rewritten | Verdict::Unchanged
        ) {
            wrote.digest = None;
        }
    }
    for (line, path) in removals {
        let verdict = &mut report.wrote[line].verdict;
        // The refusal is read before the removal is tried, so a withheld run
        // leaves the file where it was.
        *verdict = match report.withheld {
            true => Verdict::Withheld,
            false => match std::fs::remove_file(&path) {
                Ok(()) => Verdict::Removed,
                Err(error) => Verdict::Failed(format!("cannot remove {}: {error}", path.display())),
            },
        };
    }
    report
}

/// The emitter set the committed corpus descriptor records, where it records
/// one.
///
/// `None` covers every way the number is not there to read, and a caller that
/// distinguished them would be acting on the shape of a file it did not write:
/// no descriptor is committed, the file will not parse, the member is absent
/// because an earlier engine wrote it, or the member is not a number. All four
/// are "this file states no producer", which is a fact about an older or a
/// hand-written descriptor and not a disagreement with this one. The bytes of
/// such a descriptor are then compared like any other projection, and the
/// ordinary stale verdict with its ordinary remedy is what a reader gets.
fn committed_emitter_set(root: &Path) -> Option<u32> {
    let text = std::fs::read_to_string(root.join(descriptor::PATH)).ok()?;
    let found = headwater_yaml::json::field(&text, &[descriptor::EMITTER_SET_MEMBER.to_string()])?;
    found.parse::<u32>().ok()
}

fn put(path: &Path, bytes: &str, ok: Verdict) -> Verdict {
    if let Some(parent) = path.parent() {
        if let Err(error) = std::fs::create_dir_all(parent) {
            return Verdict::Failed(format!("cannot create {}: {error}", parent.display()));
        }
    }
    match std::fs::write(path, bytes) {
        Ok(()) => ok,
        Err(error) => Verdict::Failed(format!("cannot write {}: {error}", path.display())),
    }
}

/// The shelf that claimed a path, by the function that claimed it.
///
/// The census recorded this when it classified the row. Asking the same function
/// again is not a second implementation of the rule, and it keeps this crate
/// from destructuring a derivation whose shape belongs to the census.
pub(crate) fn shelf_of<'a>(
    path: &str,
    surface: &Surface<'a>,
) -> Option<&'a headwater_census::shelves::Shelf> {
    match shelf_for(path, surface.taxonomy()) {
        ShelfMatch::Matched { shelf, .. } => Some(shelf),
        ShelfMatch::Stopped(_) => None,
    }
}

/// The mark a list row carries for a document that stands at a terminal state,
/// keyed by path, as ` (superseded)`.
///
/// A row of an index that carried no mark listed a superseded decision exactly
/// as it listed a current one (#1198). [Authoring and lifecycle](../../../../docs/spec/authoring-and-lifecycle.md) says a terminal document is kept
/// as a record and that nothing new may rest on it, so an index that a reader
/// picks a document from says which rows are records.
///
/// The role is read and never a state name, through
/// [`headwater_check::lifecycle_state::StateFacet`], which is the one fold of
/// the roles into live and terminal. So `deprecated` and `discharged` rows are
/// marked too, and a taxonomy that renames every state is read unchanged. The
/// mark writes the state as the document writes it. A [`Pointer`] carries the
/// state too, with what replaced the document (#2775). A row of an index takes
/// the state alone, as HW-DR-0180 rules, so it reads the facet here.
pub(crate) fn terminal_marks(
    surface: &Surface<'_>,
    documents: &[Document<'_>],
) -> std::collections::BTreeMap<String, String> {
    use headwater_check::lifecycle_state::{Standing, StateFacet, Stood};
    let facet = StateFacet::of(surface.shape());
    documents
        .iter()
        .filter_map(|document| match facet.stood(document.facets) {
            Stood::At(state) if facet.standing(state) == Standing::Terminal => {
                Some((document.path.to_string(), format!(" ({state})")))
            }
            _ => None,
        })
        .collect()
}

/// The mark a list row carries for a document whose state is not the live
/// one, keyed by path, in the form of [`terminal_marks`]: ` (draft)`.
///
/// A `shelf_index` that states `show: [state]` asks for it (HW-DR-0180), and
/// a `shelf_sections` file or region always carries it, because that kind
/// takes no `show` (#2551).
/// An initial, a terminal and a role-less state are marked. A live state, a
/// document that states none, and a value the facet does not declare are not:
/// the last is `check`'s finding, and a mark would print it as a state. The
/// role is read and never a state name, as in [`terminal_marks`].
pub(crate) fn unlive_marks(
    surface: &Surface<'_>,
    documents: &[Document<'_>],
) -> std::collections::BTreeMap<String, String> {
    use headwater_check::lifecycle_state::{Standing, StateFacet, Stood};
    let facet = StateFacet::of(surface.shape());
    documents
        .iter()
        .filter_map(|document| match facet.stood(document.facets) {
            Stood::At(state) if facet.standing(state) != Standing::Live => {
                Some((document.path.to_string(), format!(" ({state})")))
            }
            _ => None,
        })
        .collect()
}

/// A pointer per document, which is the form the reading order sorts.
pub(crate) fn pointers(surface: &Surface<'_>, documents: &[Document<'_>]) -> Vec<Pointer> {
    documents
        .iter()
        .map(|document| surface.pointer(document))
        .collect()
}

/// The name one document is rendered under, wherever an emitter of this crate
/// has room for exactly one string that stands for a document.
///
/// Two of the three emitters that render a list call this. `shelf_index` writes
/// a bullet and `site_nav` writes a navigation entry, and neither has room for
/// a second string. `shelf_sections` has room for two, so it writes the name as
/// the heading and the identifier as the link under it, and its own comment at
/// the line that builds that link states why. A caller with room for two is not
/// a caller of this function.
///
/// The declared `name`-role facet first, because that is what the document
/// calls itself and [the taxonomy model](../../../../docs/spec/taxonomy-model.md) puts a reader-facing name in a facet rather than in
/// body prose. The identifier next, for a kind that declares no name: it is
/// stable and it is short, and it is a poor label rather than no label. The
/// file name last, for the one shape that carries neither.
///
/// **One function, because two emitters disagreeing about this is the defect it
/// was extracted for.** `site_nav` read the `name` role and `shelf_index` read
/// the identifier alone, so the same document was "Vision and scope" in the
/// sidebar and `HW-SPEC-vision-and-scope` on the shelf's own index page. The
/// second reading also made the `title` facet look ineffective on the two
/// shelves that had carried one since the decision-record entry declared it:
/// `docs/decisions/README.md` listed 47 records as `HW-DR-nnnn` while every one
/// of them declared a title (#123, #427). A projection added later would have
/// had to choose between the two readings with nothing to say which was right.
pub(crate) fn label(pointer: &Pointer) -> String {
    pointer
        .name
        .clone()
        .or_else(|| pointer.id.clone())
        .unwrap_or_else(|| shelf_index::file_name(&pointer.path))
}

/// The name one *shelf* is rendered under, wherever an emitter of this crate
/// prints a shelf rather than a document.
///
/// The declared display name first, and the shelf's own key second. A key is
/// written for a machine — `spec_series`, `acceptance_criteria` — and a
/// corpus whose keys read well needs no declaration, so the fall-through is a
/// poor label rather than no label. It is the same order [`label`] takes over
/// a document, for the same reason.
///
/// **One function, and this one has three callers.** `site_nav` prints the
/// shelf twice, as a navigation group key and as the label of the index entry
/// under it; `shelf_index` prints it as the `# heading` of the shelf's own
/// index page; and `shelf_sections` prints it as the heading of
/// `docs/spec/open-questions.md`. Those are four writes across three
/// modules, and until this function existed each of them took the key
/// separately. That is the defect [`label`] was extracted for, one level up:
/// a shelf renamed for a reader in one emitter and not in another leaves one
/// shelf with two names, and nothing would say which was right.
///
/// The reach of the value is wider than the four writes, because MkDocs
/// serves a navigation label as the page's `<title>` and its search plugin
/// reads the same string. So the group key of `site_nav` reaches a browser
/// tab, a bookmark and a search result as well as the sidebar, which is why
/// [#538](https://github.com/headwater-ai/headwater/issues/538) could not be
/// answered in a theme: a template filter runs after the search index is
/// written and cannot reach it.
pub(crate) fn shelf_label(shelf: &headwater_census::shelves::Shelf) -> String {
    shelf.title.clone().unwrap_or_else(|| shelf.name.clone())
}

/// The text of the file at `path`, `None` where nothing is there, and the
/// reason where something is there that this engine cannot read.
///
/// The last is a directory, a file with no read permission, or a file that is
/// not UTF-8. A failed read taken for an absent file wrote over an authored
/// file (#2603), and it told the owner of a region that the file was not
/// there (#2720). A path below a regular file is the last too, and Windows
/// reports it as not found, so the error kind alone does not answer.
fn text_at(path: &Path) -> Result<Option<String>, String> {
    match std::fs::read_to_string(path) {
        Ok(text) => Ok(Some(text)),
        Err(error) if error.kind() != std::io::ErrorKind::NotFound => Err(error.to_string()),
        Err(_) => match below_a_file(path) {
            Some(reason) => Err(reason),
            None => Ok(None),
        },
    }
}

/// Why a path that the operating system reports as not found is still not a
/// path this run can write: a file is where one of its directories belongs.
///
/// Linux gives the read of such a path its own error kind. Windows gives the
/// kind of an absent file (#2603), and a write there fails after the run has
/// written its other files. So `text_at` asks this for every absent file, and
/// the usual answer costs one read of the parent directory's metadata.
fn below_a_file(path: &Path) -> Option<String> {
    for above in path.ancestors().skip(1) {
        match std::fs::metadata(above) {
            Ok(found) if found.is_dir() => return None,
            Ok(_) => return Some("a file is where a directory of this path belongs".to_string()),
            // Neither says what is higher up: Windows gives the first for a
            // path below a file, and Linux gives the second.
            Err(error)
                if matches!(
                    error.kind(),
                    std::io::ErrorKind::NotFound | std::io::ErrorKind::NotADirectory
                ) => {}
            Err(_) => return None,
        }
    }
    None
}

#[cfg(test)]
mod below_a_file_tests {
    use super::{below_a_file, text_at};

    /// A scratch directory of one case, removed when this value is dropped.
    struct Scratch(std::path::PathBuf);

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn scratch(name: &str) -> Scratch {
        let at = std::env::temp_dir().join(format!(
            "headwater-generate-below-a-file-{}-{name}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&at);
        std::fs::create_dir_all(&at).expect("the scratch directory is made");
        Scratch(at)
    }

    /// A file that is not UTF-8 and a directory each give a reason, and only
    /// an absent file is `None` (#2720).
    #[test]
    fn a_failed_read_is_an_absent_file_only_where_nothing_is_there() {
        let scratch = scratch("text-at");
        let root = &scratch.0;
        std::fs::write(root.join("latin-1.md"), b"caf\xe9\n").expect("the bytes are written");
        std::fs::write(root.join("text.md"), "text\n").expect("the file is written");
        std::fs::create_dir(root.join("folder")).expect("the directory is made");
        assert!(text_at(&root.join("latin-1.md")).is_err());
        assert!(text_at(&root.join("folder")).is_err());
        assert_eq!(text_at(&root.join("absent.md")), Ok(None));
        assert_eq!(
            text_at(&root.join("text.md")),
            Ok(Some("text\n".to_string()))
        );
    }

    /// The answer does not read the error kind of the platform, so this case
    /// holds on Linux what the read gives only on Windows.
    #[test]
    fn a_path_below_a_regular_file_is_named_at_each_depth() {
        let scratch = scratch("file");
        let root = &scratch.0;
        std::fs::write(root.join("exports"), "a file\n").expect("the file is written");
        for path in ["exports/control.json", "exports/deep/er/control.json"] {
            let said = below_a_file(&root.join(path));
            assert_eq!(
                said.as_deref(),
                Some("a file is where a directory of this path belongs"),
                "{path}"
            );
        }
    }

    /// An absent file in a directory, and one whose directories are absent
    /// too, are paths a run writes.
    #[test]
    fn an_absent_path_below_directories_is_not() {
        let scratch = scratch("absent");
        let root = &scratch.0;
        std::fs::create_dir(root.join("exports")).expect("the directory is made");
        for path in [
            "exports/control.json",
            "exports/deep/er/control.json",
            "new/a.json",
        ] {
            assert_eq!(below_a_file(&root.join(path)), None, "{path}");
        }
    }
}

#[cfg(test)]
mod article_tests {
    use super::Orphaned;

    /// The orphan line has `an` before `agent_rules` and `a` before a kind that
    /// opens with a consonant (#2699).
    #[test]
    fn an_orphan_line_has_the_article_of_its_kind() {
        for (kind, article) in [
            ("agent_rules", "an"),
            ("export", "an"),
            ("index", "an"),
            ("outline", "an"),
            ("upkeep", "an"),
            ("shelf_index", "a"),
            ("", "a"),
        ] {
            for declined in [None, Some("a reason".to_string())] {
                let line = Orphaned {
                    path: "docs/a.md".to_string(),
                    kind: Some(kind.to_string()),
                    declined,
                }
                .line();
                let wanted = format!("carries {article} `{kind}` generated-file marker, and ");
                assert!(line.starts_with(&wanted), "{line}");
            }
        }
    }
}

#[cfg(test)]
mod label_tests {
    use super::label;
    use headwater_query::Pointer;

    fn pointer(id: Option<&str>, name: Option<&str>) -> Pointer {
        Pointer {
            path: "docs/spec/vision-and-scope.md".into(),
            id: id.map(Into::into),
            kind: "design_spec".into(),
            name: name.map(Into::into),
            purpose: None,
            summary: None,
            unwarranted: false,
            outside: None,
            lifecycle: Default::default(),
        }
    }

    /// The arm that #427 declared the `title` facet to reach. A document that
    /// names itself is rendered under that name and never under its identifier.
    #[test]
    fn a_declared_name_is_the_label() {
        assert_eq!(
            label(&pointer(
                Some("HW-SPEC-vision-and-scope"),
                Some("Vision and scope")
            )),
            "Vision and scope"
        );
    }

    /// The fall-through, which is a poor label rather than no label. A kind
    /// that requires no `name`-role facet still renders in every list.
    #[test]
    fn a_document_with_no_name_falls_through_to_its_identifier() {
        assert_eq!(
            label(&pointer(Some("HW-REG-open-questions"), None)),
            "HW-REG-open-questions"
        );
    }

    /// The last arm. A generated document that declares no identity carries
    /// neither, and the file name is what is left.
    #[test]
    fn a_document_with_neither_falls_through_to_its_file_name() {
        assert_eq!(label(&pointer(None, None)), "vision-and-scope.md");
    }

    /// The precedence, asserted on its own. An identifier beside a name never
    /// wins: this is the reading `shelf_index` did not have, which left
    /// `docs/decisions/README.md` listing 47 titled records as `HW-DR-nnnn`.
    #[test]
    fn a_name_beats_an_identifier_rather_than_the_other_way_round() {
        let both = pointer(Some("HW-DR-0001"), Some("Implementation language"));
        assert_eq!(label(&both), "Implementation language");
        assert_ne!(label(&both), "HW-DR-0001");
    }
}

/// What the generate report paints, and the property that holds over all of it.
///
/// The same shape as `headwater_query::route::tests`, and the same caveat: a
/// call site wired to [`ColorMode::Plain`] forever passes every case here.
/// `tools/engine/color-fixtures.sh` attaches a real terminal, which is what catches
/// that.
#[cfg(test)]
mod paint_tests {
    use super::*;

    /// The text with every SGR sequence removed, written here rather than taken
    /// from the painter: the property below is that color adds escape sequences
    /// and moves no other byte, and a stripper built out of the painter could
    /// not state it.
    fn stripped(text: &str) -> String {
        let mut out = String::new();
        let mut chars = text.chars();
        while let Some(c) = chars.next() {
            if c != '\u{1b}' {
                out.push(c);
                continue;
            }
            for c in chars.by_ref() {
                if c == 'm' {
                    break;
                }
            }
        }
        out
    }

    /// A report with one of everything it can print. Every section is populated,
    /// because an empty section is a painted line the cases below never reach.
    fn report() -> Report {
        Report {
            wrote: vec![Wrote {
                path: "docs/decisions/README.md".to_string(),
                kind: Kind::ShelfIndex,
                verdict: Verdict::Unchanged,
                digest: Some(format!("sha256:{}", "0".repeat(64))),
            }],
            unwritten: vec![Unwritten {
                at: "docs/probes/".to_string(),
                kind: Kind::ProbeResult,
                reason: "no run composed a selection to grade".to_string(),
            }],
            one_line: Default::default(),
            refused: vec![RefusedTranscript {
                transcript: "docs/probe-runs/one.md".to_string(),
                output: "docs/probe-results/one.md".to_string(),
                confirmation: headwater_probe::intake::CONFIRMATIONS[0],
                why: "it was planned against taxonomy sha256:a and this tree carries sha256:b"
                    .to_string(),
                held: true,
                // Populated for the reason every other section here is: an
                // empty list takes the readers out of the printed line, and
                // the cases below would then paint a line nobody writes.
                readers: vec!["docs/obligations/0010-a-record.md".to_string()],
            }],
            moved_since_recording: vec![MovedSinceRecording {
                transcript: "docs/probe-runs/two.md".to_string(),
                output: "docs/probe-results/two.md".to_string(),
                read_set: Some("sha256:recorded".to_string()),
                lock: Some("sha256:recorded-lock".to_string()),
                selection: Some("sha256:recorded-selection".to_string()),
            }],
            defective_arms: vec![DefectiveArms {
                selection: "sha256:selection".to_string(),
                model: "a-model".to_string(),
                served_version: "a-model-20260701".to_string(),
                present: "docs/probe-runs/campaign-present.md".to_string(),
                absent: "docs/probe-runs/campaign-absent.md".to_string(),
                present_defects: 0,
                absent_defects: 1,
            }],
            ambiguous_arms: vec![AmbiguousArms {
                selection: "sha256:another-selection".to_string(),
                model: "a-model".to_string(),
                served_version: "a-model-20260701".to_string(),
                present: vec![
                    "docs/probe-runs/campaign-present-a.md".to_string(),
                    "docs/probe-runs/campaign-present-b.md".to_string(),
                ],
                absent: vec!["docs/probe-runs/campaign-absent-a.md".to_string()],
                components: Vec::new(),
            }],
            unreadable: vec![UnreadableDocument {
                path: "docs/decisions/0002-too-deep.md".to_string(),
                detail: "front matter: 3:513: collections nest more than 256 deep".to_string(),
            }],
            orphaned: vec![Orphaned {
                path: "docs/stale-index.md".to_string(),
                kind: Some("shelf_index".to_string()),
                declined: None,
            }],
            delivered: vec![delivered::Accepted {
                path: ".github/instructions/python.instructions.md".to_string(),
                by: "acme/hub".to_string(),
                kind: Some("agent_rules".to_string()),
            }],
            misdelivered: vec![delivered::Refused {
                path: ".github/instructions/go.instructions.md".to_string(),
                by: "acme/absent".to_string(),
                why: delivered::Why::NoPackage,
            }],
            // The report prints no section for it: the closing sentence
            // names each source, and the unwritten lines say why. The same
            // holds for `pathless`.
            unserved: Vec::new(),
            pathless: Vec::new(),
            checked: true,
            producer: Some(Producer {
                recorded: 1,
                current: 2,
            }),
            // No run sets this beside `producer`. It is here so that the cases
            // below reach the line.
            producer_unread: true,
            unsettled: None,
            withheld: false,
        }
    }

    /// A `--check` whose outputs have `verdicts`, and one marked file that no
    /// declaration writes where `orphan` says so.
    fn checked(verdicts: Vec<Verdict>, orphan: bool) -> Report {
        Report {
            wrote: verdicts
                .into_iter()
                .map(|verdict| Wrote {
                    path: "docs/decisions/README.md".to_string(),
                    kind: Kind::ShelfIndex,
                    verdict,
                    digest: None,
                })
                .collect(),
            orphaned: match orphan {
                true => report().orphaned,
                false => Vec::new(),
            },
            checked: true,
            ..Report::default()
        }
    }

    /// Every verdict that stops a write.
    fn refusing() -> Vec<Verdict> {
        let declared = "docs/decisions/README.md".to_string();
        vec![
            Verdict::Occupied {
                kind: Kind::ShelfIndex,
                declared: Some(declared.clone()),
            },
            Verdict::Unread {
                kind: Kind::ShelfIndex,
                declared: Some(declared.clone()),
                error: "it is a directory".to_string(),
            },
            Verdict::MarkerUnread,
            Verdict::Escapes,
            Verdict::RegionRefused {
                declared,
                name: "requirements".to_string(),
                reason: "it opens twice".to_string(),
                unreadable: false,
            },
        ]
    }

    /// The closing sentence of `generate --check` names the command as the
    /// remedy where, and only where, a write of the same report would not
    /// refuse (#2720).
    #[test]
    fn a_check_tells_a_reader_to_generate_only_where_a_write_would_not_refuse() {
        const RUN: &str = "Run `headwater generate`";
        for verdict in refusing() {
            for beside in [None, Some(Verdict::Missing)] {
                for orphan in [false, true] {
                    let mut verdicts: Vec<Verdict> = beside.clone().into_iter().collect();
                    verdicts.push(verdict.clone());
                    let report = checked(verdicts, orphan);
                    assert!(report.refuses_before_writing(), "{verdict:?}");
                    let said = report.remedy().expect("the check fails");
                    assert!(
                        said.contains("`headwater generate` refuses") && !said.contains(RUN),
                        "{verdict:?} beside {beside:?}: {said}"
                    );
                }
            }
        }
        for verdict in [Verdict::Differs, Verdict::Missing, Verdict::Pruned] {
            let report = checked(vec![verdict.clone()], false);
            assert!(!report.refuses_before_writing(), "{verdict:?}");
            let said = report.remedy().expect("the check fails");
            assert!(said.contains(RUN), "{verdict:?}: {said}");

            // The orphan stops the write, so the drift beside it is not
            // repaired either.
            let report = checked(vec![verdict.clone()], true);
            assert!(report.refuses_before_writing(), "{verdict:?}");
            let said = report.remedy().expect("the check fails");
            assert!(
                said.contains("a marked file is committed that this run does not write")
                    && !said.contains(RUN),
                "{verdict:?} beside an orphan: {said}"
            );
        }
    }

    /// `export --check` claims a difference only where it compared an output
    /// (#2720).
    #[test]
    fn an_export_check_claims_a_difference_only_where_it_compared() {
        const DIFFERS: &str = "a declared export is not what this corpus and this lock produce";
        const NOT_READ: &str = "did not read";
        for verdict in refusing() {
            let read = !matches!(
                verdict,
                Verdict::Unread { .. } | Verdict::MarkerUnread | Verdict::Escapes
            );
            let said = checked(vec![verdict.clone()], false)
                .export_remedy()
                .expect("the check fails");
            assert_eq!(said.contains(DIFFERS), read, "{verdict:?}: {said}");
            assert_eq!(said.contains(NOT_READ), !read, "{verdict:?}: {said}");
            let said = checked(vec![verdict.clone(), Verdict::Differs], false)
                .export_remedy()
                .expect("the check fails");
            assert!(said.contains(DIFFERS), "{verdict:?}: {said}");
            assert_eq!(said.contains(NOT_READ), !read, "{verdict:?}: {said}");
        }
        assert_eq!(
            checked(vec![Verdict::Unchanged], false).export_remedy(),
            None
        );
        // A write that failed says nothing about what was read.
        let mut wrote = checked(vec![Verdict::Failed("no space".to_string())], false);
        wrote.checked = false;
        assert_eq!(wrote.export_remedy().as_deref(), Some(DIFFERS));
        // A producer difference goes first, and it names no remedy.
        let mut other = checked(vec![Verdict::Differs], false);
        other.producer = report().producer;
        assert_eq!(
            other.export_remedy(),
            other.producer.map(|producer| producer.line())
        );
        // A publish that refused says that it wrote nothing.
        let mut withheld = checked(vec![refusing().remove(0)], false);
        withheld.checked = false;
        withheld.withheld = true;
        let said = withheld.export_remedy().expect("the publish fails");
        assert!(
            said.contains("it wrote nothing") && !said.contains(DIFFERS),
            "{said}"
        );
    }

    /// The place of the overlay goes on the projections and moves nothing else
    /// of them (#2759).
    #[test]
    fn the_place_of_the_overlay_is_the_one_field_that_with_overlay_moves() {
        use headwater_resolve::declared_overlay::Place;
        let placed = super::Projections::default()
            .under("ctx/".to_string())
            .with_overlay(Place::Block);
        assert_eq!(placed.overlay, Place::Block);
        assert_eq!(placed.prefix, "ctx/");
    }

    /// No control character from a path reaches the report or the remedy,
    /// and no line opens with `::` (#2069). Every path of the report holds a
    /// line feed that opens a workflow command and an escape sequence.
    #[test]
    fn a_hostile_path_is_written_as_visible_text() {
        let hostile = |path: &str| format!("{path}\n::error ::x\u{1b}[31m");
        let mut report = report();
        report.producer = None;
        for wrote in &mut report.wrote {
            wrote.path = hostile(&wrote.path);
        }
        for unwritten in &mut report.unwritten {
            unwritten.at = hostile(&unwritten.at);
            unwritten.reason = hostile(&unwritten.reason);
        }
        for refused in &mut report.refused {
            refused.transcript = hostile(&refused.transcript);
        }
        for moved in &mut report.moved_since_recording {
            moved.transcript = hostile(&moved.transcript);
        }
        for defective in &mut report.defective_arms {
            defective.present = hostile(&defective.present);
            defective.absent = hostile(&defective.absent);
        }
        for ambiguous in &mut report.ambiguous_arms {
            ambiguous.selection = hostile(&ambiguous.selection);
        }
        for unreadable in &mut report.unreadable {
            unreadable.path = hostile(&unreadable.path);
            unreadable.detail = hostile(&unreadable.detail);
        }
        for orphaned in &mut report.orphaned {
            orphaned.path = hostile(&orphaned.path);
        }
        let rendered = report.render(ColorMode::Plain);
        // The arms go first in the remedy, so the refused transcript is
        // reached only once they are gone.
        report.ambiguous_arms.clear();
        report.defective_arms.clear();
        let remedy = report
            .remedy()
            .expect("a refused transcript names a remedy");
        for text in [&rendered, &remedy] {
            assert!(!text.contains('\u{1b}'), "{}", text.escape_debug());
            let forged: Vec<&str> = text
                .lines()
                .filter(|line| line.trim_start().starts_with("::"))
                .collect();
            assert!(forged.is_empty(), "{forged:?}");
        }
        assert!(remedy.contains("one.md\\n::error ::x\\x1b[31m"), "{remedy}");
        // Eleven fields were made hostile, and a verdict line can quote one.
        assert!(
            rendered.matches("::error ::x\\x1b[31m").count() >= 11,
            "{rendered}"
        );
    }

    #[test]
    fn each_line_reaches_the_role_the_palette_gives_it() {
        struct Case {
            what: &'static str,
            opens_with: &'static str,
        }
        let cases = [
            Case {
                what: "the producer block is a heading, bold in the default color",
                opens_with: "\u{1b}[1mproducer identity\u{1b}[0m\n",
            },
            Case {
                what: "the descriptor path is a path, cyan",
                opens_with: "  committed \u{1b}[36m.headwater/corpus.json",
            },
            Case {
                what: "the projections block is a heading",
                opens_with: "\u{1b}[1mprojections, held to regeneration\u{1b}[0m\n",
            },
            Case {
                what: "a written path is a path",
                opens_with: "\u{1b}[36mdocs/decisions/README.md",
            },
            Case {
                what: "a verdict line is already-stated context, dim",
                opens_with: "\u{1b}[2m    ",
            },
            Case {
                what: "a digest line is dim, on its own line under the verdict (#1310)",
                opens_with: "unchanged\u{1b}[0m\n\u{1b}[2m    digest sha256:0000",
            },
            Case {
                what: "the defective-arms block is a heading",
                opens_with: "\u{1b}[1mdefective arms\u{1b}[0m\n",
            },
            Case {
                what: "the ambiguous-arms block is a heading",
                opens_with: "\u{1b}[1mambiguous arms\u{1b}[0m\n",
            },
            Case {
                what: "the orphan block is a heading",
                opens_with: "\u{1b}[1mmarked, and written by no declaration\u{1b}[0m\n",
            },
            Case {
                what: "the unwritten block is a heading",
                opens_with: "\u{1b}[1mwhat this verb does not write, and why\u{1b}[0m\n",
            },
        ];
        let painted = report().render(ColorMode::Ansi);
        for case in cases {
            assert!(
                painted.contains(case.opens_with),
                "{}: no `{}` in\n{painted}",
                case.what,
                case.opens_with.escape_debug()
            );
        }
    }

    /// Every SGR sequence closes before the line break it precedes. A reset
    /// written after `\n` leaves the attribute open across the break, which a
    /// terminal renders as a bold or dim blank line, and no piped run can see
    /// it.
    #[test]
    fn no_attribute_stays_open_across_a_line_break() {
        for line in report().render(ColorMode::Ansi).lines() {
            let opens = line.matches("\u{1b}[").count();
            let closes = line.matches("\u{1b}[0m").count();
            assert_eq!(
                opens,
                closes * 2,
                "an unclosed attribute on `{}`",
                line.escape_debug()
            );
        }
    }

    #[test]
    fn color_adds_escape_sequences_and_changes_nothing_else() {
        let report = report();
        assert_eq!(
            stripped(&report.render(ColorMode::Ansi)),
            report.render(ColorMode::Plain)
        );
    }

    #[test]
    fn plain_writes_no_escape_byte() {
        assert!(!report().render(ColorMode::Plain).contains('\u{1b}'));
    }

    /// A report with nothing in it takes the other arm of every branch, and the
    /// heading it does print is painted.
    #[test]
    fn an_empty_report_is_painted_too() {
        let empty = Report::default();
        let painted = empty.render(ColorMode::Ansi);
        assert!(
            painted.contains("\u{1b}[1mprojections\u{1b}[0m\n"),
            "{painted}"
        );
        assert_eq!(stripped(&painted), empty.render(ColorMode::Plain));
    }
}
