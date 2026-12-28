// SPDX-License-Identifier: Apache-2.0
//! `taxonomy validate`, over a resolved taxonomy.
//!
//! [The taxonomy model](../../../../docs/spec/taxonomy-model.md#the-meta-schema) lists
//! what the verb checks. Two of those items are decidable over one source and
//! `headwater-meta` runs them before anything merges. Three decide a merge and
//! [`crate::resolve`] runs them as it merges. The rest read the *result*, and
//! this module is the rest.
//!
//! # The accounting is the deliverable, and not the rules alone
//!
//! [`RULES`] holds every item of [the taxonomy model](../../../../docs/spec/taxonomy-model.md)'s list with where it runs, and
//! [`Ran::Partly`] is the entry that earns the table. Several rules are decided
//! in part here and in part nowhere, because the part that is missing needs a
//! declaration that the language does not have. A validator that reported those
//! as passes would be the silent pass that
//! [the assurance model](../../../../docs/spec/assurance-model.md) exists to remove, and
//! one that reported them as failures would refuse every taxonomy there is.
//! So each one states what it decided and what it did not, and
//! `headwater taxonomy validate` prints the statement.
//!
//! # A finding here names an address and no line
//!
//! A merged tree carries the span of each node and not the file it came from,
//! so a caret drawn from one would point into whichever source happened to
//! declare it. Every finding here therefore names the declaration by address —
//! `kinds.evaluation.purpose` — which is the coordinate that survives a merge.
//! The address is also what an overlay writes, so a reader can go from a finding
//! to the operation that caused it.

use crate::error::{ResolveError, ResolveErrorKind};
use crate::package::CONSUMER;
use crate::shelf_path::{self, DEFERRED_NAMESPACE};
use headwater_meta::identifier::Template;
use headwater_meta::Pattern;
use headwater_paint::{paint, ColorMode, Role};
use headwater_yaml::{Mapping, Span, Value};
use std::collections::{BTreeMap, BTreeSet};

/// Where one rule of `taxonomy validate` runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ran {
    /// Decided over one source by the meta-schema, before anything merged.
    Source(&'static str),
    /// Decided by the resolver, as part of the merge.
    Merge(&'static str),
    /// Decided here, over the resolved taxonomy.
    Resolved(&'static str),
    /// Decided here in part. The rest needs something that does not exist.
    Partly {
        decides: &'static str,
        waits: &'static str,
    },
}

/// The identity of the rule set that [`RULES`] and [`check`] carry, for
/// [`headwater_lock`](../../../../engine/crates/lock/src/lib.rs) to bind a lock
/// to.
///
/// `headwater_lock::read` checks a lock's format and its digest, and neither
/// says whether the 23 rules that validated it are the 23 rules this build of
/// the engine would run. A lock is written once, at `taxonomy resolve` time,
/// and a rule can gain or lose ground between that write and any later read —
/// this crate's own history, not a hypothetical: `#219` widened lifecycle
/// soundness from "reachable within the regime that names a state" to
/// "reachable in some lifecycle regime", which took a lock that a resolve had
/// already validated and made it accept taxonomies the same rule now refuses.
/// A hand-maintained number is what stands in for "this is what validated it",
/// because `env!("CARGO_PKG_VERSION")` is the wrong grain: it moves on a
/// change to this crate that touches no rule, and it stays put on a rule moved
/// out of this crate into another one this crate depends on.
///
/// **Any edit to a function this array reaches, or to [`check`] itself, that
/// changes what a taxonomy it accepted before now refuses, or the reverse,
/// must increment this number.** That is every one of the 23 rules [the taxonomy model](../../../../docs/spec/taxonomy-model.md)
/// lists: the 18 called from [`check`] below, plus the five that gate earlier
/// in the pipeline and never reach this file — structural conformance and
/// reference well-formedness at [`Source::validate`](crate::Source::validate),
/// core satisfiability, edge provenance and overlay confluence in
/// [`crate::resolve`] and [`crate::confluence`]. A rule whose wording changed
/// with no change to what it accepts or refuses does not need the bump; a rule
/// whose *verdict* over some taxonomy changed does.
///
/// 3: `projection targets` refuses a shelf path that is absolute or climbs out
/// of the repository, and a projection output that starts at `\` or a drive
/// (#1967).
///
/// 4: `context safety` refuses an `agent_rules` projection that states no
/// `budget` (#2088).
///
/// 5: `{namespace}` and `{namespace_lower}` are reserved in a shelf path and
/// bind no facet. `referential integrity` no longer reads a whole
/// `{namespace}` segment as the facet `namespace`, and `determinism` refuses
/// either name, in a `path` or a `layout`, when the corpus declares no
/// namespace to fill it with (#2339).
///
/// 6: `referential integrity` and `determinism` read `{root}` as the corpus
/// root and never as a binding of a facet named `root`. `determinism` refuses
/// a `{root}` that no consumer resolve filled, and a facet that takes a
/// reserved placeholder's name (#2340, HW-DR-0146).
///
/// 7: `determinism` ranks a literal segment above a wildcard at the same
/// position before the first `**`, so it accepts a shelf pair behind a leading
/// wildcard that it refused as a tie before (#2343, HW-DR-0150).
///
/// No bump for the facet role `carried` (#2108, HW-DR-0158). Structural
/// conformance accepts it and `facet canons` refuses a carried facet that a
/// declaration reads, but no lock written before that change can hold the
/// role, so no stored verdict differs, and a bump would make every adopter
/// re-resolve for nothing.
///
/// No bump for the `harness` of a projection (#2791, HW-DR-0202), for the same
/// reason: no lock written before that member can hold it.
///
/// No bump for a shelf path that is a list (#2842, HW-DR-0207). A `{root}` shelf
/// under several corpus roots was refused before, so no lock in hand changes
/// verdict, and an engine from before the list says that the shelf declares no
/// `path` and stops.
///
/// No bump for the root of a projection output (#2842, HW-DR-0207). Each of its
/// refusals is in [`shelf_path::fill`], which runs at a resolve and before these
/// rules, and an output that resolved before and still resolves is read here as
/// the same text, except `{root}` under one root, which is now a path under it.
/// `headwater generate` refuses the lock that still holds such an output.
///
/// No bump for a facet that takes its value from the corpus root (#2842,
/// HW-DR-0207), and none of the lock format: no lock in hand can hold
/// `value_from`, so no stored verdict differs.
pub const RULE_SET: u32 = 7;

/// Every rule that [the taxonomy model](../../../../docs/spec/taxonomy-model.md#the-meta-schema)
/// lists for `taxonomy validate`, in [the taxonomy model](../../../../docs/spec/taxonomy-model.md)'s own order, and where each runs.
///
/// The list is data because a caller reports what it ran. It is also the answer
/// to a question that cost this issue an afternoon: [the taxonomy model](../../../../docs/spec/taxonomy-model.md) lists twenty-three
/// items and the engine used to say twenty-one, because four of them appeared in
/// neither the run list nor the waiting list. A rule in neither list is the
/// exact silence these constants exist to prevent.
pub const RULES: [(&str, Ran); 23] = [
    (
        "structural conformance",
        Ran::Source("the declarations, their members, every scalar type and every closed set"),
    ),
    (
        "reference well-formedness",
        Ran::Source("every address and every `$`-reference parses, and stands where one may"),
    ),
    (
        "referential integrity",
        Ran::Resolved(
            "every name a declaration reads is declared, every relation endpoint is a kind or an \
             anchor kind, and every control discharges a declared obligation. A name that a \
             `remove` orphaned is reported against that `remove`. The `$`-reference half runs at \
             merge time, because a reference that reads nothing stops the merge",
        ),
    ),
    (
        "anchor integrity",
        Ran::Resolved("one resolver per anchor kind, and no two anchor kinds share a namespace"),
    ),
    (
        "identifier integrity",
        Ran::Resolved(
            "every scheme carries a namespace, every pattern reads as a template, and no two \
             schemes admit one string. The last is decided out of the parsed segments and not \
             out of the pattern text: a `{slug}` is terminal, so a template is a fixed run of \
             literal and digit positions with an optional free tail, and whether two such runs \
             meet is a comparison rather than an estimate",
        ),
    ),
    (
        "coverage",
        Ran::Resolved(
            "every shelf reaches a kind, every concrete kind is reached by a shelf, and an \
             abstract kind is reached by none",
        ),
    ),
    (
        "kind inheritance",
        Ran::Resolved(
            "`is_a` names a declared abstract kind, the chain terminates and holds no cycle, no \
             child un-requires or forbids what a parent requires, and a narrowed value set names \
             only values the facet declares and only values every kind above it admits",
        ),
    ),
    (
        "purpose completeness",
        Ran::Resolved(
            "every concrete kind has a purpose by declaration or inheritance, every declared \
             purpose is served, and no kind writes a blank `write_when`",
        ),
    ),
    (
        "determinism",
        Ran::Resolved(
            "no two shelf patterns can match one path at equal specificity. The overlap is \
             decided over the two patterns, so no corpus has to exist for the rule to fire",
        ),
    ),
    (
        "role uniqueness",
        Ran::Resolved("at most one facet claims each role of the closed registry"),
    ),
    (
        "lifecycle soundness",
        Ran::Resolved(
            "every state is a value of the state vocabulary, every state a regime names is \
             reachable from that regime's initial state, every state of the vocabulary is \
             reachable in at least one regime, and every state with no exit is declared terminal",
        ),
    ),
    (
        "relation coherence",
        Ran::Partly {
            decides: "a nucleus–satellite relation names its nucleus and a multinuclear one \
                      names none, `inherits` names facets that both ends carry, only a \
                      relation of the `evidence` family declares `evidence_at`, and \
                      `on_target.set_state` names a state that every kind at the `to` end can \
                      stand in",
            waits: "\"a family's default is not contradicted without explicit override\" states \
                    no rule that a validator can fail. A declared nuclearity is the explicit \
                    override, and the taxonomy model gives the count to `taxonomy audit`",
        },
    ),
    (
        "expectation well-formedness",
        Ran::Resolved(
            "every expectation names a declared relation or a declared inverse, endpoints that \
             the relation admits, a reachable target kind, and an origin facet that the \
             declaring kind requires",
        ),
    ),
    (
        "core satisfiability",
        Ran::Merge("checked on the result, naming the operation that removed the last satisfier"),
    ),
    (
        "facet canons",
        Ran::Partly {
            decides: "relevance, ascertainability and permanence, which the taxonomy model states are \
                      decidable from the schema alone",
            waits: "differentiation and orthogonality need a corpus, and the taxonomy model gives both to \
                    `taxonomy audit`",
        },
    ),
    (
        "kind rigidity",
        Ran::Resolved(
            "no kind name is a value of the state vocabulary, and none is a bare phase adjective",
        ),
    ),
    (
        "edge provenance",
        Ran::Merge(
            "the meta-schema requires `created_by` on every relation, and the resolver validates \
             the merged result against the meta-schema as well as each source. So a `remove` that \
             takes the member out is refused before these rules run, and a rule here would be \
             unreachable",
        ),
    ),
    (
        "attribute well-formedness",
        Ran::Resolved(
            "every instance attribute names a value space and an owning end, and no attribute is \
             called `to`",
        ),
    ),
    (
        "warrant integrity",
        Ran::Partly {
            decides: "every transcription projection pins a declared anchor kind, and that \
                      anchor kind names one resolver",
            waits: "whether a transcription writes over an authored path is a question about a \
                    corpus, and it belongs to the same rule as every other projection target",
        },
    ),
    (
        "context safety",
        Ran::Resolved(
            "every facet that carries the freshness role declares a staleness policy, and \
             every `agent_rules` projection, the one agent-facing declaration the language \
             has, declares a `budget` (HW-DR-0115). No declaration marks a kind agent-facing, \
             so no kind owes one",
        ),
    ),
    (
        "overlay confluence",
        Ran::Merge("pairwise over the leaves each operation writes, before anything merges"),
    ),
    (
        "mapping integrity",
        Ran::Partly {
            decides: "every kind and every facet value that a mapping names on this side is \
                      declared here",
            waits: "the far side. A mapping names kinds in another taxonomy, and nothing fetches \
                    or resolves one",
        },
    ),
    (
        "projection targets",
        Ran::Partly {
            decides: "every projection writes a relative path that stays inside the corpus root, \
                      every shelf path stays inside the repository, and every path a language \
                      regime lists outside the corpus root stays inside the repository and \
                      answers to one regime",
            waits: "the collision with an authored path, which needs the census. `generate \
                    --check` is where that lands",
        },
    ),
];

/// What no phase decides yet, and why. Empty: the last item, the blame half of
/// a dependent-key `remove`, is decided by [`crate::Resolution::validate`],
/// which names the `remove` that orphaned a bare name (HW-OBL-0032). The list
/// keeps its type and its counted heading, so an item that returns has a place.
pub const WAITING: [(&str, &str); 0] = [];

/// The accounting as a report: every rule, where it ran, and what it did not
/// decide.
///
/// `headwater taxonomy validate` prints this beside its verdict, because a
/// verdict with no statement of what was checked is the pass that
/// [the assurance model](../../../../docs/spec/assurance-model.md) refuses.
pub fn render(mode: ColorMode) -> String {
    let mut out = String::new();
    for (rule, ran) in RULES {
        let rule = paint(Role::Heading, rule, mode);
        match ran {
            Ran::Source(how) => out.push_str(&format!("  {rule}\n    over one source: {how}\n")),
            Ran::Merge(how) => out.push_str(&format!("  {rule}\n    at merge time: {how}\n")),
            Ran::Resolved(how) => out.push_str(&format!("  {rule}\n    on the result: {how}\n")),
            Ran::Partly { decides, waits } => out.push_str(&format!(
                "  {rule} (in part)\n    on the result: {decides}\n    not decided: {waits}\n"
            )),
        }
    }
    // The heading carries its own count, so a list that empties says so rather
    // than looking like a list nobody printed.
    out.push_str(&format!(
        "\n{}: {}\n",
        paint(Role::Heading, "not decided anywhere", mode),
        WAITING.len()
    ));
    for (rule, why) in WAITING {
        out.push_str(&format!("  {rule}\n    {why}\n"));
    }
    out
}

/// Every shelf that declares no display name, in declaration order.
///
/// A shelf key is written for a machine and read by a person the moment an
/// emitter prints it: `spec_series` was the label of a navigation group, the
/// `<title>` of a served page and the text of a search result, on the ten
/// shelves of this repository, until `shelves.<s>.title` was declared. So a
/// shelf with no display name is a shelf whose key a reader will meet.
pub fn undisplayed(taxonomy: &Mapping) -> Vec<&str> {
    View::new(taxonomy)
        .members("shelves")
        .into_iter()
        .filter(|(_, body)| text(body, "title").is_none())
        .map(|(shelf, _)| shelf)
        .collect()
}

/// [`undisplayed`] as the block `taxonomy validate` prints.
///
/// **It refuses nothing, and that is clause 1 of
/// [#538](https://github.com/headwater-ai/headwater/issues/538): a shelf that
/// declares no display name is a decision rather than a defect.** A taxonomy
/// whose keys read well in the corpus that wrote them is a taxonomy that needs
/// no display name, and the emitter falls through to the key. What a validator
/// owes such a corpus is the reading, not a refusal, because whether
/// `evaluations` is a label or an identifier is a judgment about an audience
/// that no rule here can take.
///
/// The heading carries its own count and prints at zero, on the precedent
/// [`render`] sets for `WAITING` and [`crate::Resolution::foundings`] sets for
/// a founding: a list that empties says so rather than looking like a list
/// nobody printed. The trailing note prints only beside a name, and it is the
/// one place the fall-through is written down for a reader of this verb.
pub fn display_names(taxonomy: &Mapping, mode: ColorMode) -> String {
    let bare = undisplayed(taxonomy);
    let mut out = format!(
        "{}: {}\n",
        paint(
            Role::Heading,
            "shelves that print their key for want of a display name",
            mode
        ),
        bare.len()
    );
    for shelf in &bare {
        out.push_str(&format!(
            "  {}\n",
            paint(Role::Path, &format!("shelves.{shelf}"), mode)
        ));
    }
    if !bare.is_empty() {
        out.push_str(
            "  Nothing here refuses. `shelves.<s>.title` is optional, and an emitter that \
             prints a shelf falls through to the key when none is declared. Declare one \
             wherever the key above is a name a reader would not have chosen.\n",
        );
    }
    out
}

/// The default nuclearity of each relation family, from [the taxonomy model](../../../../docs/spec/taxonomy-model.md)'s own table. A
/// family with no default has a blank cell there, and it is absent here.
///
/// It is public because `taxonomy audit` reports every relation that
/// contradicts the default its family gives (
/// [the taxonomy model](../../../../docs/spec/taxonomy-model.md#nuclearity)), and that
/// reading is the same table read from the other side. A second copy of it in
/// the audit crate could disagree with the one a validator runs, and the two
/// would then name different relations as overrides.
pub const FAMILY_NUCLEARITY: [(&str, &str); 4] = [
    ("succession", "multinuclear"),
    ("derivation", "nucleus-satellite"),
    ("composition", "nucleus-satellite"),
    ("association", "multinuclear"),
];

/// The phase adjectives that no kind may be named with. [The taxonomy model](../../../../docs/spec/taxonomy-model.md) states the list.
const PHASE_ADJECTIVES: [&str; 7] = [
    "draft",
    "pending",
    "proposed",
    "deprecated",
    "legacy",
    "temporary",
    "obsolete",
];

/// The engine-significant facet roles. The registry is closed and [the taxonomy model](../../../../docs/spec/taxonomy-model.md) states
/// it in the role-uniqueness rule itself.
///
/// [`CARRIED`] is a value of `facet.role` and is not in this list, because it
/// is not engine-significant: nothing looks a facet up by it, so it claims
/// nothing and any number of facets may hold it.
const ROLES: [&str; 7] = [
    "state",
    "state_entered",
    "created",
    "freshness",
    "scent",
    "name",
    "former_identifier",
];

/// The role of a facet that only a person reads (#2108). The engine types the
/// value and exports it, and no rule reads it. [`role_uniqueness`] skips it,
/// and [`facet_canons`] refuses it on a facet that a declaration reads.
const CARRIED: &str = "carried";

/// Run every rule that reads a resolved taxonomy.
pub fn check(taxonomy: &Mapping) -> Vec<ResolveError> {
    let view = View::new(taxonomy);
    let mut out = Vec::new();
    every_rule(&view, AbsentNamespace::Refuse, &mut out);
    out
}

/// What [`identifier_integrity`] does with a scheme that declares no namespace.
///
/// Two readers and not one rule with a filter on its messages. A consumer is
/// refused for the absence, because its declaration and its overlay are the
/// places the namespace can be declared, for one scheme in the overlay or once
/// for every scheme through the corpus key that [`crate::resolve`] has already copied into each scheme that
/// states none ([`crate::namespace`], #2029). A publisher is not, because a package leaves the namespace
/// to the corpus that adopts it, and so the publisher reads the scheme's
/// pattern under [`DEFERRED_NAMESPACE`] instead. A filter over the consumer's
/// findings would have hidden two clauses with the one it meant to drop: the
/// consumer's reading stops at the absence and never reads the pattern, so a
/// publisher who filtered it would never be told that the pattern is
/// unreadable, or that it admits a string another scheme admits.
#[derive(Clone, Copy, PartialEq, Eq)]
enum AbsentNamespace {
    /// The consumer's reading: the absence is a refusal, and the scheme is not
    /// read further.
    Refuse,
    /// The publisher's reading: the absence is the consumer's to answer, and
    /// the pattern is read under [`DEFERRED_NAMESPACE`].
    Defer,
}

/// The eighteen rules, in the order [`check`] reports them.
fn every_rule(view: &View, absent: AbsentNamespace, out: &mut Vec<ResolveError>) {
    referential_integrity(view, out);
    anchor_integrity(view, out);
    identifier_integrity(view, absent, out);
    coverage(view, out);
    kind_inheritance(view, out);
    purpose_completeness(view, out);
    determinism(view, out);
    role_uniqueness(view, out);
    lifecycle_soundness(view, out);
    relation_coherence(view, out);
    expectations(view, out);
    facet_canons(view, out);
    kind_rigidity(view, out);
    attributes(view, out);
    warrant_integrity(view, out);
    context_safety(view, out);
    mapping_integrity(view, out);
    projection_targets(view, out);
}

/// Referential integrity alone, which a publisher reads first.
///
/// A publish runs it before [`publishable`], because its findings are
/// addresses and the names they read are fewer, and the publisher is told how
/// many names (`dangles` in `package.rs`). The rendering is
/// [`referential_integrity`]'s and not a second one, so the sentence a
/// publisher reads at `taxonomy publish` and the sentence an adopter reads at
/// `taxonomy resolve` are the same bytes for the same defect. That is what
/// [#582](https://github.com/headwater-ai/headwater/issues/582) asked for by
/// "the same check": one rule, one traversal, one wording, two verbs.
pub fn referential(taxonomy: &Mapping) -> Vec<ResolveError> {
    let view = View::new(taxonomy);
    let mut out = Vec::new();
    referential_integrity(&view, &mut out);
    out
}

/// Every rule [`check`] runs, read the way a publisher is held to them.
///
/// [`check`] is the consumer's reading. One clause of the eighteen rules it
/// runs is consumer-side by design: [`identifier_integrity`] refuses a scheme
/// that declares no namespace, and its own message says why. A package leaves
/// the namespace to the corpus that adopts it, so that corpus has
/// to declare one, and a publisher cannot answer it. So this reading runs
/// the eighteen rules with that one clause deferred ([`AbsentNamespace`]), and
/// reads the pattern of such a scheme under [`DEFERRED_NAMESPACE`]. A namespace
/// that is the empty string is the package's own defect, and it is refused
/// here as it is at `resolve`.
///
/// Until [#2258](https://github.com/headwater-ai/headwater/issues/2258) a
/// publish ran [`referential`] alone, and a package that any other rule
/// refused published with exit 0 and its consumer met the refusal at
/// `resolve`. The comment on [`referential`] then set the condition for
/// widening: the measurement taken again against a package this repository
/// had not authored as its own. The nearest available was the second package,
/// `headwater/decision-records`, authored on its own tree in #2199. Measured on
/// `8f29580` with [`check`] in place of [`referential`] at both publish paths,
/// over the three sets this repository ships:
///
/// - `headwater/standard` with all eight shipped bundles: **14** findings, and
///   all 14 are the absent-namespace clause, one for each of its 14 schemes.
/// - the `starter` recipe's flattened output: **2** findings, both that clause.
/// - `headwater/decision-records`: **1** finding, that clause, for its 1 scheme.
///
/// Every other rule found **0** on each of the three. So this reading refuses
/// none of them, which the publish cases of those three packages hold. Nothing
/// outside this repository has been measured, and a package that trips a rule
/// none of these three trips is refused at `publish` as its consumer would be
/// at `resolve`, which is the behavior #2258 asks for.
///
/// A shelf `path` or `layout` that writes `{namespace}` or
/// `{namespace_lower}` is read the same way: the rules run over a copy whose
/// shelves are filled under [`DEFERRED_NAMESPACE`] ([`shelf_path::fill`]),
/// and the taxonomy the publisher writes keeps the placeholder (#2339). A
/// shelf path that opens with `{root}` is read under one deferred root,
/// `ROOT` ([`shelf_path::Placeholders::deferred`]), for the same reason, and a
/// projection output that names a root is read under it or under `ROOT-<id>`. So
/// two `{root}` shelves that tie are refused here, and a `{root}` shelf that
/// ties with a repository-relative one is found by the consumer whose root
/// makes the tie (HW-DR-0146).
pub fn publishable(taxonomy: &Mapping) -> Vec<ResolveError> {
    let filled = match shelf_path::fill(taxonomy.clone(), &shelf_path::Placeholders::deferred()) {
        Ok((filled, _)) => filled,
        Err(refused) => return refused,
    };
    let view = View::new(&filled);
    let mut out = Vec::new();
    every_rule(&view, AbsentNamespace::Defer, &mut out);
    out
}

// --- the view ---------------------------------------------------------------

/// A resolved taxonomy, read the way the rules ask questions of it.
struct View<'a> {
    root: &'a Mapping,
}

impl<'a> View<'a> {
    fn new(root: &'a Mapping) -> Self {
        Self { root }
    }

    /// The members of a declaration whose value is a mapping, in source order.
    fn members(&self, block: &str) -> Vec<(&'a str, &'a Mapping)> {
        let Some(map) = self.root.get(block).and_then(|node| node.value.as_map()) else {
            return Vec::new();
        };
        map.iter()
            .filter_map(|entry| {
                entry
                    .value
                    .value
                    .as_map()
                    .map(|body| (entry.key.value.as_str(), body))
            })
            .collect()
    }

    /// The items of a declaration whose value is a sequence of mappings.
    fn items(&self, block: &str) -> Vec<&'a Mapping> {
        let Some(items) = self.root.get(block).and_then(|node| node.value.as_seq()) else {
            return Vec::new();
        };
        items
            .iter()
            .filter_map(|item| item.value.as_map())
            .collect()
    }

    fn names(&self, block: &str) -> BTreeSet<&'a str> {
        self.members(block)
            .into_iter()
            .map(|(name, _)| name)
            .collect()
    }

    fn regimes(&self, family: &str) -> BTreeSet<&'a str> {
        let Some(regimes) = self
            .root
            .get("regimes")
            .and_then(|node| node.value.as_map())
        else {
            return BTreeSet::new();
        };
        let Some(map) = regimes.get(family).and_then(|node| node.value.as_map()) else {
            return BTreeSet::new();
        };
        map.iter().map(|entry| entry.key.value.as_str()).collect()
    }

    fn kind(&self, name: &str) -> Option<&'a Mapping> {
        self.members("kinds")
            .into_iter()
            .find(|(found, _)| *found == name)
            .map(|(_, body)| body)
    }

    /// Whether a kind is abstract, through the core schema.
    ///
    /// The reading this replaces compared the text of the scalar to `"true"`.
    /// A package that wrote `abstract: True` passed the meta-schema, which
    /// validates the member with the same function called here, and then had
    /// its one abstract kind read as concrete. Three rules read this answer,
    /// and none of the findings they then reported named `abstract`.
    fn is_abstract(&self, name: &str) -> bool {
        self.kind(name)
            .and_then(|body| headwater_yaml::core_schema::flag(body, "abstract"))
            .unwrap_or(false)
    }

    /// A kind and every kind above it, nearest first, with a cycle cut short.
    fn ancestry(&self, name: &str) -> Vec<&'a str> {
        let mut chain = Vec::new();
        let mut seen = BTreeSet::new();
        let mut current = self
            .members("kinds")
            .into_iter()
            .find(|(found, _)| *found == name)
            .map(|(found, _)| found);
        while let Some(step) = current {
            if !seen.insert(step) {
                break;
            }
            chain.push(step);
            current = self
                .kind(step)
                .and_then(|body| text(body, "is_a"))
                .and_then(|parent| {
                    self.members("kinds")
                        .into_iter()
                        .find(|(found, _)| *found == parent)
                        .map(|(found, _)| found)
                });
        }
        chain
    }

    /// Every facet a kind carries, required or optional, through the chain.
    fn facets_of(&self, kind: &str) -> BTreeSet<String> {
        let mut out = BTreeSet::new();
        for step in self.ancestry(kind) {
            let Some(contract) = self.kind(step).and_then(|body| block(body, "facets")) else {
                continue;
            };
            for key in ["require", "optional"] {
                out.extend(strings(contract, key));
            }
            out.extend(
                conditional_requirements(contract)
                    .into_iter()
                    .map(|(facet, _)| facet),
            );
        }
        out
    }

    fn required_facets_of(&self, kind: &str) -> BTreeSet<String> {
        let mut out = BTreeSet::new();
        for step in self.ancestry(kind) {
            let Some(contract) = self.kind(step).and_then(|body| block(body, "facets")) else {
                continue;
            };
            out.extend(strings(contract, "require"));
        }
        out
    }

    /// The facet that carries an engine role, if one does.
    fn facet_with_role(&self, role: &str) -> Option<&'a str> {
        self.members("facets")
            .into_iter()
            .find(|(_, body)| text(body, "role") == Some(role))
            .map(|(name, _)| name)
    }

    /// The values of the state vocabulary, read through the facet that carries
    /// the state role. The vocabulary is already resolved, so a value is either
    /// a scalar or a mapping with a `value` member.
    fn states(&self) -> Vec<(String, Option<String>)> {
        let Some(facet) = self.facet_with_role("state") else {
            return Vec::new();
        };
        let Some(values) = self
            .members("facets")
            .into_iter()
            .find(|(name, _)| *name == facet)
            .and_then(|(_, body)| body.get("values"))
            .and_then(|node| node.value.as_seq())
        else {
            return Vec::new();
        };
        values
            .iter()
            .filter_map(|item| match &item.value {
                Value::Scalar(scalar) => Some((scalar.text.clone(), None)),
                Value::Map(map) => text(map, "value")
                    .map(|value| (value.to_string(), text(map, "role").map(str::to_string))),
                Value::Seq(_) => None,
            })
            .collect()
    }

    /// Every shelf that reaches a kind, as kind name to shelf name.
    fn shelved_kinds(&self) -> BTreeMap<String, Vec<&'a str>> {
        let mut out: BTreeMap<String, Vec<&'a str>> = BTreeMap::new();
        for (shelf, body) in self.members("shelves") {
            let mut named = strings(body, "kinds");
            if let Some(one) = text(body, "kind") {
                named.push(one.to_string());
            }
            for kind in named {
                out.entry(kind).or_default().push(shelf);
            }
        }
        out
    }

    /// The lifecycle regime a kind is held to, through the chain that binds it.
    ///
    /// The nearest binding wins, and a kind whose whole chain binds none
    /// answers `None`. That is the reading
    /// [`headwater_check::Shape::lifecycle_of`](../../../../engine/crates/check/src/shape.rs)
    /// already takes over the same two declarations, and this one is written to
    /// match it rather than to be shorter: one binding read two ways is two
    /// things to keep true.
    fn lifecycle_of(&self, kind: &str) -> Option<&'a str> {
        self.ancestry(kind)
            .into_iter()
            .find_map(|step| self.kind(step).and_then(|body| text(body, "lifecycle")))
    }

    /// Every state a lifecycle regime names: its initial state, and both ends
    /// of every transition it declares.
    ///
    /// Named, rather than reachable from the initial state.
    /// [`lifecycle_soundness`] already refuses a regime that names a state it
    /// cannot reach, so over a taxonomy that passes that rule the two sets are
    /// one set. Where they differ, the reading that reports less is the one
    /// that leaves the other rule to name the defect it owns.
    fn lifecycle_states(&self, regime: &str) -> BTreeSet<String> {
        let mut out = BTreeSet::new();
        let Some(body) = self
            .root
            .get("regimes")
            .and_then(|node| node.value.as_map())
            .and_then(|regimes| regimes.get("lifecycle"))
            .and_then(|node| node.value.as_map())
            .and_then(|family| family.get(regime))
            .and_then(|node| node.value.as_map())
        else {
            return out;
        };
        if let Some(initial) = text(body, "initial") {
            out.insert(initial.to_string());
        }
        if let Some(transitions) = block(body, "transitions") {
            for entry in transitions {
                out.insert(entry.key.value.clone());
                for item in entry.value.value.as_seq().unwrap_or_default() {
                    if let Some(scalar) = item.value.as_scalar() {
                        out.insert(scalar.text.clone());
                    }
                }
            }
        }
        out
    }

    /// Every concrete kind that a name at an end of a relation stands for: the
    /// name itself when it is concrete, and its concrete descendants when it is
    /// abstract.
    ///
    /// [`admits`] asks the same question from the other side, of one kind at a
    /// time.
    fn concrete_under(&self, name: &str) -> Vec<&'a str> {
        self.members("kinds")
            .into_iter()
            .map(|(kind, _)| kind)
            .filter(|kind| !self.is_abstract(kind) && self.ancestry(kind).contains(&name))
            .collect()
    }
}

// --- the rules --------------------------------------------------------------

/// Every name that a declaration reads is a name that something declares.
///
/// This is the half of referential integrity that no `$`-reference reaches. A
/// shelf writes `kind: decision` as a bare string, and the meta-schema types
/// that position as a string and says nothing about it naming a kind. The
/// resolver could not compute the dependent set of a `remove` for that reason.
/// It does not have to: a `remove` that orphans a name leaves a declaration
/// reading a name that nothing declares, and that is what this rule finds.
///
/// The traversal is [`dangling_names`] and this is the rendering of it. One
/// traversal answers both questions a dangling name raises — the refusal a
/// reader gets, and which other declaration would have supplied the name — so
/// there is no second reading of the resolved taxonomy to drift against this
/// one. See [`crate::selection`], which asks the second question.
///
/// This rule finds the orphan over the result, and the result does not say
/// which operation made it. [`crate::Resolution::validate`] has the operations,
/// so it is what reports a refusal against the `remove` that took out the
/// declaration, with [`Dangling::declarations`] and [`Dangling::blamed`].
fn referential_integrity(view: &View, out: &mut Vec<ResolveError>) {
    const RULE: &str = "referential integrity";
    for found in dangling_names(view) {
        out.push(refusal(RULE, &found.at, found.message()));
    }
}

/// A name a declaration reads that nothing in the resolved taxonomy declares.
///
/// The address, the sort of thing the name was read as, and the name itself,
/// kept apart. [`referential_integrity`] renders these three into the sentence
/// a reader gets, and that sentence is the only place they are joined: a
/// consumer of this reading takes the fields, never the prose.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Dangling {
    /// The address of the declaration that reads the name.
    pub at: String,
    /// What the position types the name as: `kind`, `purpose`, `facet`, and so
    /// on. The message says "no {what} of that name is declared".
    pub what: String,
    /// The name that nothing declares.
    pub name: String,
}

impl Dangling {
    /// The sentence `referential_integrity` reports.
    pub fn message(&self) -> String {
        let sentence = format!(
            "reads `{}`, and no {} of that name is declared",
            self.name, self.what
        );
        // A shelf path reads a facet in one way only: a whole `{name}`
        // segment. Before that segment bound a facet it named a folder of
        // that literal name, so a taxonomy written then is refused here, and
        // the refusal says what changed.
        if self.what == "facet" && self.at.starts_with("shelves.") && self.at.ends_with(".path") {
            return format!(
                "{sentence}. A whole `{{{name}}}` segment of a shelf path binds the facet \
                 `{name}`, and it no longer names a folder called `{{{name}}}`: declare the \
                 facet, or rename the folder and the segment",
                name = self.name
            );
        }
        sentence
    }

    /// The sentence when a `remove` took out the declaration of the name.
    ///
    /// It names both ends, because the author fixes one of them: the removed
    /// address, or the declaration that still reads the name.
    pub fn blamed(&self, removed: &str) -> String {
        format!(
            "removing `{removed}` leaves `{}` reading `{}`, and no {} of that name is declared",
            self.at, self.name, self.what
        )
    }

    /// Every address that would declare the name, as segments.
    ///
    /// This is read off `what`, the sort the position types the name as, and
    /// never off the name alone: a kind and a facet can share a name, and a
    /// `remove` of the kind did not orphan the facet. A declared inverse has no
    /// key of its own, so `relation or declared inverse` offers the relation
    /// key only, and an orphaned inverse keeps the unblamed sentence.
    pub fn declarations(&self) -> Vec<Vec<String>> {
        let under = |block: &str| vec![block.to_string(), self.name.clone()];
        match self.what.as_str() {
            "kind" => vec![under("kinds")],
            "anchor kind" => vec![under("anchors")],
            "kind or anchor kind" => vec![under("kinds"), under("anchors")],
            "facet" => vec![under("facets")],
            "purpose" => vec![under("purposes")],
            "identifier scheme" => vec![under("identifier_schemes")],
            "shelf" => vec![under("shelves")],
            "relation" | "relation or declared inverse" => vec![under("relations")],
            "obligation" => vec![under("obligations")],
            what => match what.strip_suffix(" regime") {
                Some(family) => vec![vec![
                    "regimes".to_string(),
                    family.to_string(),
                    self.name.clone(),
                ]],
                None => Vec::new(),
            },
        }
    }
}

/// Every name a resolved taxonomy reads and does not declare.
///
/// The same traversal `taxonomy validate` refuses on, exposed for a caller that
/// has a question about the names rather than about the verdict.
pub fn dangling(taxonomy: &Mapping) -> Vec<Dangling> {
    dangling_names(&View::new(taxonomy))
}

fn dangling_names(view: &View) -> Vec<Dangling> {
    let mut out: Vec<Dangling> = Vec::new();
    let kinds = view.names("kinds");
    let facets = view.names("facets");
    let purposes = view.names("purposes");
    let anchors = view.names("anchors");
    let relations = view.names("relations");
    let schemes = view.names("identifier_schemes");
    let shelves = view.names("shelves");
    let voice = view.regimes("voice");
    let lifecycle = view.regimes("lifecycle");
    let language = view.regimes("language");

    let mut reads = |at: String, what: &str, name: &str, declared: &BTreeSet<&str>| {
        if !declared.contains(name) {
            out.push(Dangling {
                at,
                what: what.to_string(),
                name: name.to_string(),
            });
        }
    };

    for (kind, body) in view.members("kinds") {
        let at = |member: &str| format!("kinds.{kind}.{member}");
        if let Some(parent) = text(body, "is_a") {
            reads(at("is_a"), "kind", parent, &kinds);
        }
        if let Some(purpose) = text(body, "purpose") {
            reads(at("purpose"), "purpose", purpose, &purposes);
        }
        for (member, declared) in [
            ("voice", &voice),
            ("lifecycle", &lifecycle),
            ("language", &language),
        ] {
            if let Some(regime) = text(body, member) {
                reads(at(member), &format!("{member} regime"), regime, declared);
            }
        }
        if let Some(scheme) = block(body, "identifier").and_then(|node| text(node, "scheme")) {
            reads(
                at("identifier.scheme"),
                "identifier scheme",
                scheme,
                &schemes,
            );
        }
        if let Some(contract) = block(body, "facets") {
            for member in ["require", "optional", "forbid"] {
                for facet in strings(contract, member) {
                    reads(at(&format!("facets.{member}")), "facet", &facet, &facets);
                }
            }
            for (facet, _) in narrowings(contract) {
                reads(at("facets.values"), "facet", &facet, &facets);
            }
            for (facet, condition) in conditional_requirements(contract) {
                reads(at("facets.require_when"), "facet", &facet, &facets);
                for (named, _) in condition {
                    reads(
                        at(&format!("facets.require_when.{facet}")),
                        "facet",
                        &named,
                        &facets,
                    );
                }
            }
        }
        if let Some(contract) = block(body, "sections") {
            for (section, condition) in conditional_requirements(contract) {
                for (named, _) in condition {
                    reads(
                        at(&format!("sections.require_when.{section}")),
                        "facet",
                        &named,
                        &facets,
                    );
                }
            }
        }
    }

    for (shelf, body) in view.members("shelves") {
        let at = |member: &str| format!("shelves.{shelf}.{member}");
        for member in ["kind", "default_kind"] {
            if let Some(kind) = text(body, member) {
                reads(at(member), "kind", kind, &kinds);
            }
        }
        for kind in strings(body, "kinds") {
            reads(at("kinds"), "kind", &kind, &kinds);
        }
        // A whole `{name}` segment of a shelf path binds the facet `name`,
        // except a reserved name, which `resolve` fills and binds nothing. A
        // publisher reads this rule over a taxonomy that still holds them.
        if let Some(path) = as_written(body) {
            let pattern = Pattern::shelf(path);
            for (_, facet) in pattern.bound() {
                if !shelf_path::is_reserved(facet) {
                    reads(at("path"), "facet", facet, &facets);
                }
            }
        }
        for facet in strings(body, "overridable") {
            reads(at("overridable"), "facet", &facet, &facets);
        }
        if let Some(facet) = text(body, "discriminator") {
            reads(at("discriminator"), "facet", facet, &facets);
        }
    }

    // An endpoint is a declared kind or a declared anchor kind, and an abstract
    // kind is a legal endpoint because endpoints resolve through the chain.
    let endpoints: BTreeSet<&str> = kinds.union(&anchors).copied().collect();
    for (relation, body) in view.members("relations") {
        let at = |member: &str| format!("relations.{relation}.{member}");
        for end in ["from", "to"] {
            for name in strings(body, end) {
                reads(at(end), "kind or anchor kind", &name, &endpoints);
            }
        }
        for facet in strings(body, "inherits") {
            reads(at("inherits"), "facet", &facet, &facets);
        }
    }

    // A scope entry's `reached_by` names the kinds whose edges satisfy it
    // (#2459). An abstract kind is a legal name, because a listed kind admits
    // every kind below it, as an endpoint does.
    for (anchor, body) in view.members("anchors") {
        let entries = body.get("scope").and_then(|node| node.value.as_seq());
        for (index, entry) in entries.into_iter().flatten().enumerate() {
            let Some(entry) = entry.value.as_map() else {
                continue;
            };
            for kind in strings(entry, "reached_by") {
                reads(
                    format!("anchors.{anchor}.scope.{index}.reached_by"),
                    "kind",
                    &kind,
                    &kinds,
                );
            }
        }
    }

    for (index, body) in view.items("projections").into_iter().enumerate() {
        let at = |member: &str| format!("projections.{index}.{member}");
        for shelf in strings(body, "for") {
            reads(at("for"), "shelf", &shelf, &shelves);
        }
        // The chain of a `relation_view` names relations by their canonical
        // names (HW-DR-0114). A misspelled step is a resolve error rather than
        // a column that silently stays empty.
        for relation in strings(body, "relations") {
            reads(at("relations"), "relation", &relation, &relations);
        }
        // A `site_nav` section names shelves directly or through its groups,
        // and a misspelled one is a resolve error rather than a shelf that
        // silently leaves the navigation (#1681).
        let sections = body.get("sections").and_then(|node| node.value.as_seq());
        for (s, section) in sections.into_iter().flatten().enumerate() {
            let Some(section) = section.value.as_map() else {
                continue;
            };
            for shelf in strings(section, "for") {
                reads(at(&format!("sections.{s}.for")), "shelf", &shelf, &shelves);
            }
            let groups = section.get("groups").and_then(|node| node.value.as_seq());
            for (g, group) in groups.into_iter().flatten().enumerate() {
                let Some(group) = group.value.as_map() else {
                    continue;
                };
                for shelf in strings(group, "for") {
                    reads(
                        at(&format!("sections.{s}.groups.{g}.for")),
                        "shelf",
                        &shelf,
                        &shelves,
                    );
                }
            }
        }
        if let Some(anchor) = block(body, "from").and_then(|node| text(node, "anchor")) {
            reads(at("from.anchor"), "anchor kind", anchor, &anchors);
        }
    }

    for (index, body) in core_requirements(view).into_iter().enumerate() {
        let at = |member: &str| format!("core.requires.{index}.{member}");
        if let Some(purpose) = text(body, "purpose") {
            reads(at("purpose"), "purpose", purpose, &purposes);
        }
        if let Some(scheme) = text(body, "identifier_scheme") {
            reads(
                at("identifier_scheme"),
                "identifier scheme",
                scheme,
                &schemes,
            );
        }
    }

    // A control names the obligations it discharges, as bare strings that only
    // a rule over the result can check. This is where a `remove` that orphans an
    // obligation lands, and it is the whole of what the taxonomy can decide
    // about the binding: which *rule* a mechanism names is the engine's rule set
    // rather than a declaration, so no rule here reads it.
    let obligations = view.names("obligations");
    for (control, body) in view.members("controls") {
        let at = format!("controls.{control}.discharges");
        for obligation in strings(body, "discharges") {
            reads(at.clone(), "obligation", &obligation, &obligations);
        }
    }

    // An expectation names a relation or the declared inverse of one. The
    // inverse is what a kind at the receiving end has to write, and the section
    // on expectations reads it in that direction.
    let inverses: BTreeSet<&str> = view
        .members("relations")
        .into_iter()
        .filter_map(|(_, body)| text(body, "inverse"))
        .collect();
    let namable: BTreeSet<&str> = relations.union(&inverses).copied().collect();
    for (kind, expectation) in expectations_of(view) {
        let at = format!("kinds.{kind}.relations.expect.{}", id_of(expectation));
        if let Some(relation) = text(expectation, "relation") {
            reads(
                format!("{at}.relation"),
                "relation or declared inverse",
                relation,
                &namable,
            );
        }
        if let Some(target) = text(expectation, "to_kind") {
            reads(format!("{at}.to_kind"), "kind", target, &kinds);
        }
    }

    out
}

/// One resolver per anchor kind, one anchor kind per resolver namespace, and
/// a scope entry's `marker` that is one file name (#2460).
fn anchor_integrity(view: &View, out: &mut Vec<ResolveError>) {
    const RULE: &str = "anchor integrity";
    let mut claimed: BTreeMap<&str, &str> = BTreeMap::new();
    for (anchor, body) in view.members("anchors") {
        let entries = body.get("scope").and_then(|node| node.value.as_seq());
        for (index, entry) in entries.into_iter().flatten().enumerate() {
            let Some(marker) = entry.value.as_map().and_then(|entry| entry.get("marker")) else {
                continue;
            };
            let refused = match marker.value.as_scalar().map(|scalar| scalar.text.as_str()) {
                None => Some("is not a file name".to_string()),
                Some("") => Some("is empty".to_string()),
                Some(name) if name.contains('/') || name.contains('\\') => {
                    Some(format!("reads `{name}`, which is a path"))
                }
                Some(name) if name.contains(['*', '?', '[', '{']) => {
                    Some(format!("reads `{name}`, which is a pattern"))
                }
                Some("." | "..") => Some("names a folder and not a file".to_string()),
                Some(name) if name.trim() != name => Some(format!(
                    "reads `{name}`, which opens or ends with white space that no file name the \
                     walk returns carries"
                )),
                Some(_) => None,
            };
            if let Some(why) = refused {
                out.push(refusal(
                    RULE,
                    &format!("anchors.{anchor}.scope.{index}.marker"),
                    format!(
                        "{why}. A marker is one file name, such as `pom.xml`, and a folder of \
                         the entry that holds a file of that name is one unit, so a path or a \
                         pattern would mark no folder the reader can name"
                    ),
                ));
            }
        }
        let Some(resolver) = text(body, "resolver") else {
            out.push(refusal(
                RULE,
                &format!("anchors.{anchor}"),
                "names no resolver, and an anchor kind names exactly one".to_string(),
            ));
            continue;
        };
        if let Some(other) = claimed.insert(resolver, anchor) {
            out.push(refusal(
                RULE,
                &format!("anchors.{anchor}.resolver"),
                format!(
                    "claims the resolver namespace `{resolver}`, and `anchors.{other}` \
                         already claims it. One string would then resolve two ways"
                ),
            ));
        }
    }
}

/// A namespace on every scheme, a readable pattern on every scheme, and no two
/// schemes that admit one string.
///
/// The disjointness half is [`Template::disjoint`], which is exact over the
/// grammar [the taxonomy model](../../../../docs/spec/taxonomy-model.md) writes. It replaced a comparison of the text before each
/// pattern's first placeholder, which was sound and incomplete: it refused
/// `{namespace}-DR-{seq:04d}` beside `{namespace}-DR-{seq:06d}`, where no string
/// is both exactly four digits and exactly six. The parse that decides it was
/// already in this engine, one crate away, and this rule carrying a second and
/// weaker reading of one grammar is what
/// [#210](https://github.com/headwater-ai/headwater/issues/210) reports.
fn identifier_integrity(view: &View, absent: AbsentNamespace, out: &mut Vec<ResolveError>) {
    const RULE: &str = "identifier integrity";
    // The third member is whether the namespace was deferred, which only the
    // publisher's reading does.
    let mut parsed: Vec<(&str, &str, bool, Template)> = Vec::new();
    for (scheme, body) in view.members("identifier_schemes") {
        // Three states and not two. The meta-schema lets a package omit
        // `namespace`, so an absent key means the choice is open and an empty
        // one means a consumer answered it with nothing. Collapsing them into
        // one `Option` would report a package defect against a consumer.
        let (namespace, deferred) = match text(body, "namespace") {
            None if absent == AbsentNamespace::Defer => (DEFERRED_NAMESPACE, true),
            None => {
                out.push(refusal(
                    RULE,
                    &format!("identifier_schemes.{scheme}"),
                    format!(
                        "carries no namespace after resolution. The namespace is the prefix of \
                         this corpus's own document numbers, as ACME is in ACME-DR-0001. A \
                         package leaves it to the corpus that adopts it, so this corpus has to \
                         declare one. Write `namespace: <PREFIX>` under `corpus:` in `{CONSUMER}` \
                         to cover every scheme that states none. The same line at the top of the \
                         overlay also works. To cover this scheme alone, write \
                         `identifier_schemes.{scheme}.namespace: <PREFIX>` under `add` in the \
                         overlay"
                    ),
                ));
                continue;
            }
            Some("") => {
                out.push(refusal(
                    RULE,
                    &format!("identifier_schemes.{scheme}.namespace"),
                    "is the empty string, which names nobody. The namespace is the part of an \
                     identifier that tells this corpus's records from another corpus's"
                        .to_string(),
                ));
                continue;
            }
            Some(found) => (found, false),
        };
        // A pattern this engine cannot read is a scheme it can say nothing
        // about: not what it admits, and so not whether another scheme admits
        // the same string. The generated check skips such a scheme and
        // `headwater new` refuses to mint under it, and this is the third
        // reader of the same fact, at the one moment where a taxonomy is
        // refused rather than reported around.
        let pattern = text(body, "pattern").unwrap_or_default();
        match Template::parse(pattern, namespace) {
            Ok(template) => parsed.push((scheme, namespace, deferred, template)),
            Err(why) => out.push(refusal(
                RULE,
                &format!("identifier_schemes.{scheme}.pattern"),
                format!("cannot be read, so nothing can be said about what it admits: {why}"),
            )),
        }
    }
    // Every pair is compared, whatever its namespaces. Two namespaces that
    // differ do not keep two schemes apart, because one namespace plus a
    // literal can spell the other: `{namespace}-{slug}` under
    // `ZED-SPECIFICATION` and `{namespace}-SPECIFICATION-{slug}` under `ZED`
    // both admit `ZED-SPECIFICATION-scope` (#1357). `disjoint` reads the
    // namespace as literal characters, so it decides that pair as it decides
    // any other.
    // A kind mints under the scheme its nearest ancestor names, the way the
    // check layer reads it (`Shape::identifier_scheme_of`), and an abstract
    // kind mints nothing, because no document is one.
    let mut minted_by: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for (kind, _) in view.members("kinds") {
        if view.is_abstract(kind) {
            continue;
        }
        let scheme = view.ancestry(kind).into_iter().find_map(|step| {
            view.kind(step)
                .and_then(|body| block(body, "identifier"))
                .and_then(|node| text(node, "scheme"))
        });
        if let Some(scheme) = scheme {
            minted_by.entry(scheme).or_default().push(kind);
        }
    }
    let describe = |scheme: &str, namespace: &str, deferred: bool| {
        let minters = match minted_by.get(scheme).map(Vec::as_slice) {
            None | Some([]) => "no kind mints under it".to_string(),
            Some([kind]) => format!("kind `{kind}` mints under it"),
            Some(kinds) => format!(
                "kinds {} mint under it",
                kinds
                    .iter()
                    .map(|kind| format!("`{kind}`"))
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
        };
        if deferred {
            format!(
                "`{scheme}` leaves its namespace to the consumer, and is read here under one \
                 namespace shared with every scheme that does, and {minters}"
            )
        } else {
            format!("`{scheme}` is in namespace `{namespace}`, and {minters}")
        }
    };
    for (index, (scheme, namespace, deferred, template)) in parsed.iter().enumerate() {
        for (other, other_namespace, other_deferred, other_template) in &parsed[index + 1..] {
            // A scheme whose namespace is deferred, beside one that declares
            // its own, is a pair only the consumer's namespace decides: the
            // placeholder would compare a real namespace with a word nobody
            // declared. Two deferred schemes are compared, under one value.
            if deferred != other_deferred {
                continue;
            }
            if !template.disjoint(other_template) {
                out.push(refusal(
                    RULE,
                    &format!("identifier_schemes.{scheme}.pattern"),
                    format!(
                        "and `identifier_schemes.{other}.pattern` admit one string, so two \
                         records could carry one identifier. {}. {}",
                        describe(scheme, namespace, *deferred),
                        describe(other, other_namespace, *other_deferred)
                    ),
                ));
            }
        }
    }
}

/// Every shelf reaches a kind, every concrete kind is reached, and an abstract
/// kind is reached by nothing.
fn coverage(view: &View, out: &mut Vec<ResolveError>) {
    const RULE: &str = "coverage";
    for (shelf, body) in view.members("shelves") {
        if text(body, "kind").is_none() && strings(body, "kinds").is_empty() {
            out.push(refusal(
                RULE,
                &format!("shelves.{shelf}"),
                "resolves to no kind, so every document under it is unclassifiable".to_string(),
            ));
        }
    }
    let shelved = view.shelved_kinds();
    for (kind, _) in view.members("kinds") {
        let reached = shelved.get(kind);
        match (view.is_abstract(kind), reached) {
            (false, None) => out.push(refusal(
                RULE,
                &format!("kinds.{kind}"),
                "is concrete and no shelf reaches it, so no document can ever be one".to_string(),
            )),
            (true, Some(shelves)) => out.push(refusal(
                RULE,
                &format!("kinds.{kind}"),
                format!(
                    "is abstract and `shelves.{}` reaches it. No document resolves to an \
                     abstract kind",
                    shelves[0]
                ),
            )),
            _ => {}
        }
    }
}

/// `is_a` names a declared abstract kind, the chain terminates, and no child
/// weakens what a parent requires.
fn kind_inheritance(view: &View, out: &mut Vec<ResolveError>) {
    const RULE: &str = "kind inheritance";
    for (kind, body) in view.members("kinds") {
        let Some(parent) = text(body, "is_a") else {
            continue;
        };
        let at = format!("kinds.{kind}.is_a");
        if view.kind(parent).is_none() {
            continue; // referential integrity reported it
        }
        if !view.is_abstract(parent) {
            out.push(refusal(
                RULE,
                &at,
                format!("names `{parent}`, which is concrete. A parent is an abstract kind"),
            ));
        }
        // The chain is walked with a seen set, so a cycle shortens it rather
        // than hanging. A chain that does not reach a root has a cycle in it.
        let chain = view.ancestry(kind);
        let top = chain.last().copied().unwrap_or(kind);
        if view.kind(top).and_then(|body| text(body, "is_a")).is_some() {
            out.push(refusal(
                RULE,
                &at,
                format!(
                    "is in a cycle: {}. Inheritance is a chain and it terminates",
                    chain.join(" is_a ")
                ),
            ));
            continue;
        }
        // A conditional requirement is a requirement for this purpose: a child
        // that forbids it voids the parent's contract on every document the
        // condition holds for.
        let required_above: BTreeSet<String> = chain[1..]
            .iter()
            .flat_map(|step| {
                view.kind(step)
                    .and_then(|body| block(body, "facets"))
                    .map(|contract| {
                        let mut owed = strings(contract, "require");
                        owed.extend(
                            conditional_requirements(contract)
                                .into_iter()
                                .map(|(facet, _)| facet),
                        );
                        owed
                    })
                    .unwrap_or_default()
            })
            .collect();
        let Some(contract) = block(body, "facets") else {
            continue;
        };
        for facet in strings(contract, "forbid") {
            if required_above.contains(&facet) {
                out.push(refusal(
                    RULE,
                    &format!("kinds.{kind}.facets.forbid"),
                    format!(
                        "forbids `{facet}`, and a kind above it requires the same facet. \
                         A child may not void a contract that a reader of the parent trusts"
                    ),
                ));
            }
        }
    }
    narrowed_value_sets(view, out);
    conditional_requirements_hold(view, out);
    conditional_sections_hold(view, out);
}

/// A conditional requirement names a facet the chain does not already require
/// or forbid, and a condition every facet of which is declared at a value it
/// holds, and only one kind in a chain names a given facet under it.
///
/// [The taxonomy model](../../../../docs/spec/taxonomy-model.md) forbids a
/// child to un-require what a parent requires, and a condition on a facet the
/// chain requires outright is an un-require on every document the condition
/// misses. A child may require outright what a parent requires under a
/// condition, because that strengthens the contract, so that direction is not
/// refused. [HW-DR-0119](../../../../docs/decisions/0119-a-kind-requires-a-facet-while-another-facet-holds-a-named-value.md)
/// records the member.
fn conditional_requirements_hold(view: &View, out: &mut Vec<ResolveError>) {
    const RULE: &str = "kind inheritance";
    let declared: BTreeMap<&str, &Mapping> = view.members("facets").into_iter().collect();

    for (kind, body) in view.members("kinds") {
        let Some(contract) = block(body, "facets") else {
            continue;
        };
        let chain = view.ancestry(kind);
        let contract_of = |step: &str| view.kind(step).and_then(|body| block(body, "facets"));
        let required: BTreeSet<String> = chain
            .iter()
            .flat_map(|step| {
                contract_of(step)
                    .map(|contract| strings(contract, "require"))
                    .unwrap_or_default()
            })
            .collect();
        let forbidden: BTreeSet<String> = chain
            .iter()
            .flat_map(|step| {
                contract_of(step)
                    .map(|contract| strings(contract, "forbid"))
                    .unwrap_or_default()
            })
            .collect();

        for (facet, condition) in conditional_requirements(contract) {
            let at = format!("kinds.{kind}.facets.require_when.{facet}");
            condition_is_sound(&at, &condition, &declared, Some(&facet), out, || {
                format!(
                    "requires `{facet}` under no condition at all. `facets.require` is \
                     how a kind requires a facet on every document"
                )
            });
            let outright = declared
                .get(facet.as_str())
                .is_some_and(|body| text(body, "required") == Some("true"));
            if outright || required.contains(&facet) {
                out.push(refusal(
                    RULE,
                    &at,
                    format!(
                        "requires `{facet}` under a condition, and this kind, a kind above \
                         it or the facet itself already requires it on every document. A \
                         condition there takes the requirement away wherever it misses"
                    ),
                ));
            }
            if forbidden.contains(&facet) {
                out.push(refusal(
                    RULE,
                    &at,
                    format!(
                        "requires `{facet}` under a condition, and this kind or one above \
                         it forbids the same facet"
                    ),
                ));
            }
            for step in chain.iter().skip(1) {
                let names_it = contract_of(step).is_some_and(|above| {
                    conditional_requirements(above)
                        .iter()
                        .any(|(name, _)| *name == facet)
                });
                if names_it {
                    out.push(refusal(
                        RULE,
                        &at,
                        format!(
                            "requires `{facet}` under a condition, and `{step}` above it \
                             names the same facet under one. One kind in a chain states \
                             when a facet is owed"
                        ),
                    ));
                }
            }
            for (named, value) in &condition {
                if *named == facet {
                    out.push(refusal(
                        RULE,
                        &at,
                        format!(
                            "requires `{facet}` while `{facet}` itself is `{value}`, a \
                             condition no document that lacks the facet can meet"
                        ),
                    ));
                }
            }
        }
    }
}

/// The half of a condition's soundness that does not depend on what it
/// conditions: it names at least one facet, and each facet it names holds the
/// value it names among its declared values. `facets.require_when` and
/// `sections.require_when` both call it, so a condition is refused on the same
/// terms whatever it owes. `empty` is the refusal of an empty condition, which
/// names the unconditional member the caller has. A facet named `except` is
/// skipped, because the caller refuses it on terms of its own, and a facet no
/// declaration names is skipped, because referential integrity reports it.
fn condition_is_sound(
    at: &str,
    condition: &[(String, String)],
    declared: &BTreeMap<&str, &Mapping>,
    except: Option<&str>,
    out: &mut Vec<ResolveError>,
    empty: impl FnOnce() -> String,
) {
    const RULE: &str = "kind inheritance";
    if condition.is_empty() {
        out.push(refusal(RULE, at, empty()));
    }
    for (named, value) in condition {
        if Some(named.as_str()) == except {
            continue;
        }
        let Some(body) = declared.get(named.as_str()) else {
            continue; // referential integrity reported it
        };
        let values = value_set(body);
        if !values.is_empty() && !values.contains(value) {
            out.push(refusal(
                RULE,
                at,
                format!("is owed while `{named}` is `{value}`, which is not one of its values"),
            ));
        }
    }
}

/// A conditional section names a section the chain does not already require,
/// one key of a map names one heading, only one kind in a chain names a given
/// section under it, and its condition is sound on the terms
/// [`condition_is_sound`] states.
///
/// The section half of [`conditional_requirements_hold`], and refused for the
/// same reasons: a condition on a section the chain requires outright takes
/// the requirement away wherever it misses, and two kinds that state when one
/// section is owed leave a reader to guess which. A child may require outright
/// what a parent requires under a condition. A name compares as a heading
/// does, trimmed and in lower case, because `section.required.missing` reads
/// `Review` and `review` as one heading.
/// [HW-DR-0182](../../../../docs/decisions/0182-a-kind-requires-a-section-while-a-facet-holds-a-named-value.md)
/// records the member.
fn conditional_sections_hold(view: &View, out: &mut Vec<ResolveError>) {
    const RULE: &str = "kind inheritance";
    let declared: BTreeMap<&str, &Mapping> = view.members("facets").into_iter().collect();
    let heading = |name: &str| name.trim().to_lowercase();

    for (kind, body) in view.members("kinds") {
        let Some(contract) = block(body, "sections") else {
            continue;
        };
        let chain = view.ancestry(kind);
        let contract_of = |step: &str| view.kind(step).and_then(|body| block(body, "sections"));
        let required: BTreeSet<String> = chain
            .iter()
            .flat_map(|step| {
                contract_of(step)
                    .map(|contract| strings(contract, "require"))
                    .unwrap_or_default()
            })
            .map(|name| heading(&name))
            .collect();

        let mut seen: BTreeMap<String, String> = BTreeMap::new();
        for (section, condition) in conditional_requirements(contract) {
            let at = format!("kinds.{kind}.sections.require_when.{section}");
            if let Some(first) = seen.insert(heading(&section), section.clone()) {
                out.push(refusal(
                    RULE,
                    &at,
                    format!(
                        "names `{section}`, and `{first}` in the same map names the same \
                         heading, because a heading matches in any case and with its \
                         surrounding space trimmed"
                    ),
                ));
            }
            condition_is_sound(&at, &condition, &declared, None, out, || {
                format!(
                    "requires `{section}` under no condition at all. `sections.require` \
                     is how a kind requires a section on every document"
                )
            });
            if required.contains(&heading(&section)) {
                out.push(refusal(
                    RULE,
                    &at,
                    format!(
                        "requires `{section}` under a condition, and this kind or a kind \
                         above it already requires it on every document. A condition \
                         there takes the requirement away wherever it misses"
                    ),
                ));
            }
            for step in chain.iter().skip(1) {
                let names_it = contract_of(step).is_some_and(|above| {
                    conditional_requirements(above)
                        .iter()
                        .any(|(name, _)| heading(name) == heading(&section))
                });
                if names_it {
                    out.push(refusal(
                        RULE,
                        &at,
                        format!(
                            "requires `{section}` under a condition, and `{step}` above it \
                             names the same section under one. One kind in a chain states \
                             when a section is owed"
                        ),
                    ));
                }
            }
        }
    }
}

/// A narrowing names an enumerated facet the kind carries, names only values
/// that facet declares, and never admits a value a kind above it excluded.
///
/// The four refusals are one rule because they are one mistake seen from four
/// sides: a narrowing that says something the facet's own declaration does not
/// hold. [HW-DR-0066](../../../../docs/decisions/0066-a-kind-narrows-the-value-set-of-an-enumerated-facet-and-nothing-else-can.md)
/// rules the widening case, and it rules it the way [the taxonomy model](../../../../docs/spec/taxonomy-model.md) already rules an
/// un-require: a child may not void a contract that a reader of the parent
/// trusts, and a wider value set voids one exactly as an un-require does.
fn narrowed_value_sets(view: &View, out: &mut Vec<ResolveError>) {
    const RULE: &str = "kind inheritance";
    let declared: BTreeMap<String, Vec<String>> = view
        .members("facets")
        .into_iter()
        .map(|(facet, body)| (facet.to_string(), value_set(body)))
        .collect();

    for (kind, body) in view.members("kinds") {
        let Some(contract) = block(body, "facets") else {
            continue;
        };
        let at = format!("kinds.{kind}.facets.values");
        let forbidden: BTreeSet<String> = view
            .ancestry(kind)
            .into_iter()
            .flat_map(|step| {
                view.kind(step)
                    .and_then(|body| block(body, "facets"))
                    .map(|contract| strings(contract, "forbid"))
                    .unwrap_or_default()
            })
            .collect();

        for (facet, named) in narrowings(contract) {
            let Some(values) = declared.get(&facet) else {
                continue; // referential integrity reported it
            };
            if values.is_empty() {
                out.push(refusal(
                    RULE,
                    &at,
                    format!(
                        "narrows `{facet}`, which declares no value set. A narrowing names \
                         values of a closed set, and a facet that enumerates nothing has \
                         none to name"
                    ),
                ));
                continue;
            }
            if named.is_empty() {
                out.push(refusal(
                    RULE,
                    &at,
                    format!(
                        "narrows `{facet}` to no value at all, so no document of this kind \
                         could ever be valid. `facets.forbid` is how a kind takes a facet \
                         away"
                    ),
                ));
                continue;
            }
            if forbidden.contains(&facet) {
                out.push(refusal(
                    RULE,
                    &at,
                    format!(
                        "narrows `{facet}`, and this kind or one above it forbids the same \
                         facet. A forbidden facet has no values on this kind to narrow"
                    ),
                ));
            }
            for value in &named {
                if !values.contains(value) {
                    out.push(refusal(
                        RULE,
                        &at,
                        format!(
                            "narrows `{facet}` to `{value}`, which `facets.{facet}.values` \
                             does not hold. A narrowing takes values away and it adds none"
                        ),
                    ));
                }
            }
            // The chain above this kind, narrowest first. A value every
            // narrowing above admits is a value this one may name.
            for step in view.ancestry(kind).into_iter().skip(1) {
                let Some(above) = view
                    .kind(step)
                    .and_then(|body| block(body, "facets"))
                    .map(narrowings)
                else {
                    continue;
                };
                let Some((_, admitted)) = above.into_iter().find(|(name, _)| *name == facet) else {
                    continue;
                };
                for value in &named {
                    if values.contains(value) && !admitted.contains(value) {
                        out.push(refusal(
                            RULE,
                            &at,
                            format!(
                                "narrows `{facet}` to `{value}`, and `{step}` above it does \
                                 not admit that value. A child may not void a contract that \
                                 a reader of the parent trusts"
                            ),
                        ));
                    }
                }
            }
        }
    }
}

/// Every purpose a resolved taxonomy declares and no concrete kind serves, in
/// the order the taxonomy declares them.
///
/// The same traversal the purpose-completeness refusal reports from, exposed
/// for a caller that has a question about the purposes rather than about the
/// verdict, as [`dangling`] is for the names. [`crate::selection`] reads it to
/// say which bundle would serve one, and because it is this function and not a
/// second reading of what a kind serves, the advice and the refusal cannot
/// disagree about which purposes are unserved.
pub fn unserved(taxonomy: &Mapping) -> Vec<String> {
    unserved_purposes(&View::new(taxonomy))
}

/// The purpose a kind serves: its own, else its nearest ancestor's.
fn purpose_of<'a>(view: &View<'a>, kind: &str) -> Option<&'a str> {
    view.ancestry(kind)
        .into_iter()
        .find_map(|step| view.kind(step).and_then(|body| text(body, "purpose")))
}

fn unserved_purposes(view: &View) -> Vec<String> {
    let served: BTreeSet<&str> = view
        .members("kinds")
        .into_iter()
        .filter(|(kind, _)| !view.is_abstract(kind))
        .filter_map(|(kind, _)| purpose_of(view, kind))
        .collect();
    view.members("purposes")
        .into_iter()
        .filter(|(purpose, _)| !served.contains(*purpose))
        .map(|(purpose, _)| purpose.to_string())
        .collect()
}

/// Every concrete kind has a purpose, and every purpose is served.
fn purpose_completeness(view: &View, out: &mut Vec<ResolveError>) {
    const RULE: &str = "purpose completeness";
    for (kind, body) in view.members("kinds") {
        // `write_when` stands beside the purpose and says when to write one
        // (#1580). A blank sentence tells a writer nothing, and a reader would
        // print it where the gap sentence belongs, or let it hide an
        // ancestor's sentence. So absent and blank are two states, as they are
        // for a namespace, and only absent is an answer.
        if text(body, "write_when").is_some_and(|sentence| sentence.trim().is_empty()) {
            out.push(refusal(
                RULE,
                &format!("kinds.{kind}.write_when"),
                "is blank, which tells a writer nothing. Write the sentence that says when \
                 to write a document of this kind, or remove the member so that the kind \
                 takes its nearest ancestor's"
                    .to_string(),
            ));
        }
        if purpose_of(view, kind).is_none() && !view.is_abstract(kind) {
            out.push(refusal(
                RULE,
                &format!("kinds.{kind}"),
                "declares no purpose and inherits none. Every concrete kind serves a reader \
                 intent"
                    .to_string(),
            ));
        }
    }
    for purpose in unserved_purposes(view) {
        out.push(refusal(
            RULE,
            &format!("purposes.{purpose}"),
            "is declared and no concrete kind serves it, so no document can answer it".to_string(),
        ));
    }
}

/// No two shelf patterns claim one path at equal specificity, and every facet
/// a shelf path binds reads one value off one segment. No facet takes a
/// reserved placeholder's name, because a shelf's `{root}` or `{namespace}`
/// would then read as the corpus root or namespace and never as the facet
/// (HW-DR-0146).
fn determinism(view: &View, out: &mut Vec<ResolveError>) {
    const RULE: &str = "determinism";
    for (facet, _) in view.members("facets") {
        if shelf_path::is_reserved(facet) {
            let stands_for = match facet == shelf_path::ROOT {
                true => "the corpus root",
                false => "the corpus namespace",
            };
            out.push(refusal(
                RULE,
                &format!("facets.{facet}"),
                format!(
                    "cannot be declared: `{facet}` is the name of the reserved placeholder \
                     `{{{facet}}}`, which a shelf reads as {stands_for}, so a shelf path \
                     could never bind this facet. Rename the facet"
                ),
            ));
        }
    }
    // A facet that takes its value from the corpus root (HW-DR-0207). The kind,
    // a path and an identifier are each decided before any value is supplied, so
    // no document could state the value and none could be read for it.
    let from_root: BTreeSet<&str> = view
        .members("facets")
        .into_iter()
        .filter(|(_, body)| shelf_path::takes_root(body))
        .map(|(facet, _)| facet)
        .collect();
    for (shelf, body) in view.members("shelves") {
        if let Some(facet) = text(body, "discriminator").filter(|name| from_root.contains(name)) {
            out.push(refusal(
                RULE,
                &format!("shelves.{shelf}.discriminator"),
                format!(
                    "is `{facet}`, which takes its value from the corpus root. Kind resolution \
                     reads the discriminator from the front matter before the root gives any \
                     value, so the root could never decide the kind"
                ),
            ));
        }
    }
    for (at, pattern) in mutable_positions(view) {
        for facet in placeholders(&pattern) {
            if from_root.contains(facet.as_str()) {
                let remedy = match at.starts_with("shelves.") && at.ends_with(".path") {
                    true => ". Open the path with `{root}` to stand under each corpus root",
                    false => "",
                };
                out.push(refusal(
                    RULE,
                    &at,
                    format!(
                        "writes `{{{facet}}}`, and `{facet}` takes its value from the corpus \
                         root, so `{pattern}` would give it a second one{remedy}"
                    ),
                ));
            }
        }
    }
    for (shelf, body) in view.members("shelves") {
        let Some(path) = as_written(body) else {
            continue;
        };
        let at = format!("shelves.{shelf}.path");
        // A reserved name left after `resolve` means this corpus declares no
        // namespace to fill it with. A publisher reads a filled copy, so it
        // never reaches here (`publishable`).
        for (member, written) in [("path", Some(path)), ("layout", text(body, "layout"))] {
            let Some(written) = written else {
                continue;
            };
            for name in placeholders(written)
                .into_iter()
                .filter(|name| shelf_path::is_namespace(name))
            {
                out.push(refusal(
                    RULE,
                    &format!("shelves.{shelf}.{member}"),
                    format!(
                        "cannot be read: `{written}` writes `{{{name}}}`, which stands for the \
                         corpus namespace, and this corpus declares none. Write \
                         `namespace: <PREFIX>` under `corpus:` in `{CONSUMER}`. The same line at \
                         the top of the overlay also works"
                    ),
                ));
            }
        }
        // A placeholder inside a segment is not a binding, and the reader
        // that would take its value has no stated end to stop at.
        for segment in path.split('/') {
            if segment.contains('{') && headwater_meta::pattern::bound_name(segment).is_none() {
                for name in placeholders(segment)
                    .into_iter()
                    .filter(|name| !shelf_path::is_reserved(name))
                {
                    out.push(refusal(
                        RULE,
                        &at,
                        format!(
                            "cannot be read: `{path}` writes `{{{name}}}` inside the segment \
                             `{segment}`, and a shelf path binds a facet only as a whole \
                             segment, so nothing states where the value ends"
                        ),
                    ));
                }
            }
        }
        let pattern = Pattern::shelf(path);
        let mut bound = pattern.bound();
        // A reserved placeholder is no facet binding. A namespace name still
        // here is refused above. A `{root}` still here was never filled: the
        // resolution read no consumer declaration, and only a consumer's
        // resolve fills `{root}` (HW-DR-0146).
        bound.retain(|(_, name)| {
            if !shelf_path::is_reserved(name) {
                return true;
            }
            if *name != shelf_path::ROOT {
                return false;
            }
            out.push(refusal(
                RULE,
                &at,
                format!(
                    "cannot be read: `{path}` opens with `{{{name}}}`, which stands for the \
                     corpus root, and this resolution read no corpus declaration to fill it. \
                     Resolve it as a consumer, with `headwater taxonomy resolve`"
                ),
            ));
            false
        });
        let mut seen = BTreeSet::new();
        let mut twice = BTreeSet::new();
        for (_, facet) in &bound {
            if !seen.insert(*facet) {
                twice.insert(*facet);
            }
        }
        for facet in twice {
            out.push(refusal(
                RULE,
                &at,
                format!(
                    "binds `{facet}` in more than one segment of `{path}`, so one document \
                     could give it two values"
                ),
            ));
        }
        // A shelf that binds its own discriminator (HW-DR-0139, Out of scope).
        // Kind resolution reads the discriminator from the front matter before
        // any folder binding, so the document must state it. A stated value
        // equal to the folder then draws `shelf.placement_is_primary`, whose
        // remedy is to remove the line, and removing it un-types the document.
        // `overridable` changes none of that, so the refusal does not read it.
        if let Some(discriminator) = text(body, "discriminator") {
            if bound.iter().any(|(_, facet)| *facet == discriminator) {
                out.push(refusal(
                    RULE,
                    &at,
                    format!(
                        "binds `{discriminator}`, the discriminator of this shelf, in `{path}`. \
                         Kind resolution reads the discriminator from the front matter before \
                         any folder binding, so the folder could never decide the kind, and a \
                         stated value that equals the folder is a restatement whose remedy \
                         un-types the document"
                    ),
                ));
            }
        }
    }
    let shelves: Vec<(&str, Vec<Pattern>)> = view
        .members("shelves")
        .into_iter()
        .map(|(name, body)| {
            let paths = shelf_path::paths(body);
            (name, paths.into_iter().map(Pattern::shelf).collect())
        })
        .collect();
    for (index, (shelf, patterns)) in shelves.iter().enumerate() {
        for (other, other_patterns) in &shelves[index + 1..] {
            // The first tied pair is the whole report: two `{root}` shelves
            // that tie under one corpus root tie under each of them, and one
            // edit repairs them all.
            let tied = patterns.iter().find_map(|pattern| {
                let tie = |other: &&Pattern| {
                    pattern.overlaps(other) && pattern.specificity() == other.specificity()
                };
                Some((pattern, other_patterns.iter().find(tie)?))
            });
            if let Some((pattern, other_pattern)) = tied {
                out.push(refusal(
                    RULE,
                    &format!("shelves.{shelf}.path"),
                    format!(
                        "`{}` and `shelves.{other}.path` `{}` can match one path and neither is \
                         more specific, so the kind of that path is a coin flip",
                        pattern.source(),
                        other_pattern.source()
                    ),
                ));
            }
        }
    }
}

/// At most one facet per engine role. [`CARRIED`] is not an engine role, so
/// any number of facets may hold it.
fn role_uniqueness(view: &View, out: &mut Vec<ResolveError>) {
    const RULE: &str = "role uniqueness";
    let mut claimed: BTreeMap<&str, &str> = BTreeMap::new();
    for (facet, body) in view.members("facets") {
        let Some(role) = text(body, "role") else {
            continue;
        };
        if role == CARRIED {
            continue;
        }
        if !ROLES.contains(&role) {
            out.push(refusal(
                RULE,
                &format!("facets.{facet}.role"),
                format!(
                    "is `{role}`, which is outside the closed registry ({}). To add a role is a \
                     meta-schema change",
                    ROLES.join(", ")
                ),
            ));
            continue;
        }
        if let Some(other) = claimed.insert(role, facet) {
            out.push(refusal(
                RULE,
                &format!("facets.{facet}.role"),
                format!("claims `{role}`, and `facets.{other}` already claims it"),
            ));
        }
    }
}

/// The role the state vocabulary gives one value, for a message that names it.
///
/// An empty string where the value carries no role, because the one caller
/// reads this only on the arm where a `terminal-` role is what it found.
fn role_of(states: &[(String, Option<String>)], state: &str) -> String {
    states
        .iter()
        .find(|(value, _)| value == state)
        .and_then(|(_, role)| role.clone())
        .unwrap_or_default()
}

/// Connected, with an initial state, and one reading of which states end it.
fn lifecycle_soundness(view: &View, out: &mut Vec<ResolveError>) {
    const RULE: &str = "lifecycle soundness";
    let states = view.states();
    let known: BTreeSet<&str> = states.iter().map(|(value, _)| value.as_str()).collect();
    let retained: BTreeSet<&str> = states
        .iter()
        .filter(|(_, role)| role.as_deref().is_some_and(crate::core::role_is_terminal))
        .map(|(value, _)| value.as_str())
        .collect();

    let Some(regimes) = view
        .root
        .get("regimes")
        .and_then(|node| node.value.as_map())
    else {
        return;
    };
    let Some(family) = regimes
        .get("lifecycle")
        .and_then(|node| node.value.as_map())
    else {
        return;
    };
    // Every state any regime of the family reaches, and the initial state each
    // one starts from. Both are read after the loop, because the question they
    // answer is about the family and not about one member of it.
    let mut anywhere: BTreeSet<String> = BTreeSet::new();
    let mut initials: Vec<String> = Vec::new();
    for entry in family {
        let regime = entry.key.value.as_str();
        let Some(body) = entry.value.value.as_map() else {
            continue;
        };
        let mut stranded: BTreeSet<&str> = BTreeSet::new();
        let at = |member: &str| format!("regimes.lifecycle.{regime}.{member}");
        let initial = text(body, "initial").unwrap_or_default();
        initials.push(format!("`{regime}` from `{initial}`"));
        if !known.is_empty() && !known.contains(initial) {
            out.push(refusal(
                RULE,
                &at("initial"),
                format!("is `{initial}`, which the state vocabulary does not hold"),
            ));
        }

        let transitions = block(body, "transitions").cloned().unwrap_or_default();
        let mut exits: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for entry in &transitions {
            let from = entry.key.value.clone();
            let targets: Vec<String> = entry
                .value
                .value
                .as_seq()
                .unwrap_or_default()
                .iter()
                .filter_map(|item| item.value.as_scalar())
                .map(|scalar| scalar.text.clone())
                .collect();
            for state in std::iter::once(&from).chain(targets.iter()) {
                if !known.is_empty() && !known.contains(state.as_str()) {
                    out.push(refusal(
                        RULE,
                        &at("transitions"),
                        format!("names `{state}`, which the state vocabulary does not hold"),
                    ));
                }
            }
            exits.insert(from, targets);
        }

        // Connected, and the question is asked twice because two different
        // things can be broken.
        //
        // Within one regime: a state this regime *names* and cannot reach from
        // its own initial state is a machine with a piece that does not join
        // it. That is a defect of this declaration wherever else the state may
        // be reachable.
        //
        // Across the family: a state of the vocabulary that no regime reaches
        // is a state no document can ever be in, which is a declaration that
        // reads as a promise. That reading used to be taken per regime, and it
        // made two regimes over one vocabulary undeclarable — the moment a
        // second regime carried the extra state, the first failed for not
        // carrying it. Per regime is right while one regime exists, and a
        // taxonomy that narrows a state set per kind declares more than one.
        // [#219](https://github.com/headwater-ai/headwater/issues/219).
        let mut reached: BTreeSet<String> = BTreeSet::new();
        let mut frontier = vec![initial.to_string()];
        while let Some(state) = frontier.pop() {
            if !reached.insert(state.clone()) {
                continue;
            }
            frontier.extend(exits.get(&state).cloned().unwrap_or_default());
        }
        for named in exits
            .iter()
            .flat_map(|(from, targets)| std::iter::once(from).chain(targets.iter()))
        {
            if !reached.contains(named) && !stranded.contains(named.as_str()) {
                stranded.insert(named.as_str());
                out.push(refusal(
                    RULE,
                    &at("transitions"),
                    format!(
                        "names `{named}` and does not reach it from `{initial}`, so this regime \
                         holds a state its own documents cannot get to"
                    ),
                ));
            }
        }
        anywhere.extend(reached.iter().cloned());

        // Terminality, said once. The `terminal-` role on the vocabulary value
        // is the declaration and the machine is the derivation, and this engine
        // reads both: `lifecycle.dependency.on_terminal` asks the role, and
        // `lifecycle.deletion.not_permitted` and `lifecycle.transition
        // .not_permitted` ask the machine. A state a regime reaches is
        // therefore terminal to both readings or to neither, and each half of
        // that is refused here.
        //
        // The `terminal` member this rule once read was the third way to say
        // it. It reached no reader but the escape on the first half below, so a
        // state it named was terminal to the machine and not to the role, and
        // the two rules above then answered differently about one state.
        for state in &reached {
            let leaves = exits.get(state).is_some_and(|targets| !targets.is_empty());
            let terminal = retained.contains(state.as_str());
            if leaves != terminal {
                continue;
            }
            let message = match leaves {
                true => format!(
                    "gives `{state}` an exit, and the `{}` role on its value names it terminal. \
                     One rule reads the role and another reads the machine, so a state is \
                     terminal to both or to neither",
                    role_of(&states, state)
                ),
                false => format!(
                    "gives `{state}` no exit and nothing declares it terminal. A terminal state \
                     is named by a `terminal-` role on its value"
                ),
            };
            out.push(refusal(RULE, &at("transitions"), message));
        }
    }

    // The family-level half. It reports at `regimes.lifecycle` rather than at
    // one regime, because no single regime is the one that should have carried
    // the state, and a report that picked one would name a file the author has
    // no reason to open.
    let tried = initials.join(", ");
    for (state, _) in &states {
        if !anywhere.contains(state) {
            out.push(refusal(
                RULE,
                "regimes.lifecycle",
                format!(
                    "leaves `{state}` unreachable in every lifecycle regime ({tried}), so no \
                     document of any kind reaches it"
                ),
            ));
        }
    }
}

/// Nuclearity, its nucleus, and the facets that `inherits` names.
fn relation_coherence(view: &View, out: &mut Vec<ResolveError>) {
    const RULE: &str = "relation coherence";
    for (relation, body) in view.members("relations") {
        let at = |member: &str| format!("relations.{relation}.{member}");
        let family = text(body, "family").unwrap_or_default();
        let default = FAMILY_NUCLEARITY
            .iter()
            .find(|(name, _)| *name == family)
            .map(|(_, nuclearity)| *nuclearity);
        let nuclearity = text(body, "nuclearity").or(default);
        match (nuclearity, text(body, "nucleus")) {
            (Some("nucleus-satellite"), None) => out.push(refusal(
                RULE,
                &at("nucleus"),
                format!(
                    "is absent, and this relation is nucleus–satellite{}. The family cannot \
                     supply which end is the nucleus, because that is the direction its author \
                     chose",
                    if text(body, "nuclearity").is_none() {
                        format!(" by the default of the `{family}` family")
                    } else {
                        String::new()
                    }
                ),
            )),
            (Some("multinuclear"), Some(end)) => out.push(refusal(
                RULE,
                &at("nucleus"),
                format!(
                    "names `{end}`, and a multinuclear relation has no nucleus. Both ends \
                         stand alone"
                ),
            )),
            _ => {}
        }

        // `evidence_at` says which end of an evidence relation is the
        // evidence. Another family has no such end, and the one reader of the
        // member, `headwater_check::basis`, reads it on evidence relations
        // alone, so on another family it states something nothing reads
        // (HW-DR-0103).
        if family != "evidence" {
            if let Some(end) = text(body, "evidence_at") {
                out.push(refusal(
                    RULE,
                    &at("evidence_at"),
                    format!(
                        "names `{end}`, and this relation is of the `{family}` family. Only a \
                         relation of the `evidence` family has an end that is the evidence, and \
                         nothing reads the member on another family"
                    ),
                ));
            }
        }

        // `on_target.set_state` names a state that every kind at the `to` end
        // can stand in. The scope is stated here so that a later reader does
        // not open it again.
        //
        // Only the `to` list is read. `on_target` writes the target end of the
        // edge and says nothing about the source end.
        //
        // A name at the `to` end that no kind declares is skipped, the way the
        // `inherits` clause below skips it and for its reason: it is an anchor
        // kind, or referential integrity has already reported it.
        //
        // An abstract kind at the `to` end stands for its concrete
        // descendants, and each descendant's own binding is read. That is the
        // rule and not a refinement of it. All seventeen lifecycle bindings of
        // this repository's own taxonomy sit on children of its one abstract
        // kind, so a direct lookup of `lifecycle` on the `to` name would find
        // nothing, report nothing, and pass the instance
        // [#225](https://github.com/headwater-ai/headwater/issues/225) was
        // filed about.
        //
        // A concrete kind that binds no lifecycle regime is skipped. It can
        // stand at no state at all, so a relation that writes one onto it is a
        // different defect with a different remedy, and this rule can pick
        // neither. An anchor-adjacent kind is the common case, and the register of open obligations (docs/spec/open-obligations.md)
        // carries the finding.
        if let Some(state) = block(body, "on_target").and_then(|written| text(written, "set_state"))
        {
            let mut seen: BTreeSet<&str> = BTreeSet::new();
            for end in strings(body, "to") {
                if view.kind(&end).is_none() {
                    continue; // an anchor kind, or already reported
                }
                for target in view.concrete_under(&end) {
                    if !seen.insert(target) {
                        continue; // reached through two names of one `to` list
                    }
                    let Some(regime) = view.lifecycle_of(target) else {
                        continue;
                    };
                    let named = view.lifecycle_states(regime);
                    // An empty set is a regime that nothing declares, which
                    // referential integrity reports at the kind that binds it.
                    if named.is_empty() || named.contains(state) {
                        continue;
                    }
                    out.push(refusal(
                        RULE,
                        &at("on_target.set_state"),
                        format!(
                            "writes `{state}`, and `kinds.{target}` at the `to` end binds the \
                             `{regime}` lifecycle regime, which never names it. A relation \
                             writes a state that the kind it writes onto can stand in"
                        ),
                    ));
                }
            }
        }

        // `inherits` names facets that exist on both ends.
        let inherits = strings(body, "inherits");
        if inherits.is_empty() {
            continue;
        }
        for end in ["from", "to"] {
            for kind in strings(body, end) {
                if view.kind(&kind).is_none() {
                    continue; // an anchor kind, or already reported
                }
                let carried = view.facets_of(&kind);
                for facet in &inherits {
                    if !carried.contains(facet) {
                        out.push(refusal(
                            RULE,
                            &at("inherits"),
                            format!(
                                "names `{facet}`, and `kinds.{kind}` at the `{end}` end does not \
                                 carry it. A satellite inherits a facet that both ends have"
                            ),
                        ));
                    }
                }
            }
        }
    }
}

/// An expectation names endpoints the relation admits, a reachable target, and
/// an origin facet that the declaring kind requires.
fn expectations(view: &View, out: &mut Vec<ResolveError>) {
    const RULE: &str = "expectation well-formedness";
    let shelved = view.shelved_kinds();
    for (kind, expectation) in expectations_of(view) {
        let at = format!("kinds.{kind}.relations.expect.{}", id_of(expectation));
        let target = text(expectation, "to_kind").unwrap_or_default();
        if view.kind(target).is_some() && !shelved.contains_key(target) {
            out.push(refusal(
                RULE,
                &format!("{at}.to_kind"),
                format!(
                    "names `{target}`, which no shelf reaches. An expectation over a kind that \
                     no document can be is a finding that can never clear"
                ),
            ));
        }

        // The named relation may be an inverse, and then the ends are swapped.
        if let Some(named) = text(expectation, "relation") {
            if let Some((from, to)) = endpoints(view, named) {
                if !admits(view, &from, kind) {
                    out.push(refusal(
                        RULE,
                        &format!("{at}.relation"),
                        format!(
                            "names `{named}`, and `kinds.{kind}` is not at its source end. \
                             An expectation is declared on the kind that writes the edge"
                        ),
                    ));
                }
                if !target.is_empty() && view.kind(target).is_some() && !admits(view, &to, target) {
                    out.push(refusal(
                        RULE,
                        &format!("{at}.to_kind"),
                        format!(
                            "names `{target}`, and `{named}` does not admit it at its target end"
                        ),
                    ));
                }
            }
        }

        // The origin facet has to be required on the kind that declares the
        // expectation, or the window silently never starts.
        let since = text(expectation, "since").unwrap_or_default();
        if let Some(facet) = view.facet_with_role(since) {
            if !view.required_facets_of(kind).contains(facet) {
                out.push(refusal(
                    RULE,
                    &format!("{at}.since"),
                    format!(
                        "is `{since}`, whose facet is `{facet}`, and `kinds.{kind}` does not \
                         require it. A window measured from a facet that a document may omit \
                         never starts"
                    ),
                ));
            }
        } else if !since.is_empty() {
            out.push(refusal(
                RULE,
                &format!("{at}.since"),
                format!("is `{since}`, and no facet carries that role"),
            ));
        }

        // A state condition names a facet and a value that facet holds.
        for (facet, value) in conditions(expectation) {
            let declared = view
                .members("facets")
                .into_iter()
                .find(|(name, _)| *name == facet);
            let Some((_, body)) = declared else {
                out.push(refusal(
                    RULE,
                    &format!("{at}.when"),
                    format!("names `{facet}`, and no facet of that name is declared"),
                ));
                continue;
            };
            let values = value_set(body);
            if !values.is_empty() && !values.contains(&value) {
                out.push(refusal(
                    RULE,
                    &format!("{at}.when"),
                    format!("expects `{facet}` to be `{value}`, which is not one of its values"),
                ));
            }
        }
    }
}

/// Relevance, ascertainability and permanence. [The taxonomy model](../../../../docs/spec/taxonomy-model.md) states that the three are
/// decidable from the schema alone, and gives differentiation and orthogonality
/// to `taxonomy audit`.
///
/// A facet in the role [`CARRIED`] passes relevance because it says that only
/// a person reads it, and it is refused where a declaration does read it,
/// because the role is then false (#2108).
fn facet_canons(view: &View, out: &mut Vec<ResolveError>) {
    const RULE: &str = "facet canons";
    let read = facets_read(view);
    let reads = declared_reads(view);
    for (facet, body) in view.members("facets") {
        let at = |member: &str| format!("facets.{facet}.{member}");

        if text(body, "role") == Some(CARRIED) {
            for (address, _) in reads.iter().filter(|(_, read)| read.as_str() == facet) {
                out.push(refusal(
                    RULE,
                    address,
                    format!(
                        "carried: reads `{facet}`, whose role `carried` says that no rule reads \
                         it. Remove `facets.{facet}.role`, or remove the read"
                    ),
                ));
            }
        }

        // The engine writes the value of a facet in one of its roles, and the
        // identifier of a root is text (HW-DR-0207).
        if shelf_path::takes_root(body) {
            if let Some(role) = text(body, "role").filter(|role| *role != CARRIED) {
                out.push(refusal(
                    RULE,
                    &at(shelf_path::VALUE_FROM),
                    format!(
                        "takes the value from the corpus root, and the facet is in the engine \
                         role `{role}`, whose value the engine writes. Remove one of the two"
                    ),
                ));
            }
            if let Some(declared) = text(body, "type").filter(|declared| *declared != "string") {
                out.push(refusal(
                    RULE,
                    &at("type"),
                    format!(
                        "is `{declared}`, and `{facet}` takes the identifier of the corpus root, \
                         which is a `string`"
                    ),
                ));
            }
        }

        if !read.contains(facet) {
            out.push(refusal(
                RULE,
                &format!("facets.{facet}"),
                "relevance: nothing reads it. No kind requires it, no shelf discriminates on it, \
                 no expectation reads it, no projection filters on it, and it carries no engine \
                 role"
                    .to_string(),
            ));
        }

        let values = value_set(body);
        if !values.is_empty() {
            let guidance = block(body, "guidance").cloned().unwrap_or_default();
            for value in &values {
                if guidance.get(value).is_none() {
                    out.push(refusal(
                        RULE,
                        &at("guidance"),
                        format!(
                            "ascertainability: `{value}` carries no guidance, so nothing states \
                             when an author picks it"
                        ),
                    ));
                }
            }
        }

        match text(body, "volatility") {
            None => out.push(refusal(
                RULE,
                &format!("facets.{facet}"),
                "permanence: declares no `volatility`, so nothing says whether a value of it may \
                 be used where a rename is expensive"
                    .to_string(),
            )),
            Some("mutable") => {
                for (at, text) in mutable_positions(view) {
                    if placeholders(&text).contains(facet) {
                        out.push(refusal(
                            RULE,
                            &at,
                            format!(
                                "permanence: reads `{facet}`, which is `mutable`. A value that \
                                 changes may not appear in an identifier, a path or a shelf \
                                 pattern, because every reference to it dies at the change"
                            ),
                        ));
                    }
                }
            }
            Some(_) => {}
        }
    }
}

/// No kind is a state, and none is a bare phase adjective.
fn kind_rigidity(view: &View, out: &mut Vec<ResolveError>) {
    const RULE: &str = "kind rigidity";
    let states: BTreeSet<String> = view.states().into_iter().map(|(value, _)| value).collect();
    for (kind, _) in view.members("kinds") {
        if states.contains(kind) {
            out.push(refusal(
                RULE,
                &format!("kinds.{kind}"),
                "collides with a value of the state vocabulary. A kind is rigid and a state is \
                 not, so a document would change identity as it matured"
                    .to_string(),
            ));
        }
        if PHASE_ADJECTIVES.contains(&kind) {
            out.push(refusal(
                RULE,
                &format!("kinds.{kind}"),
                "is a bare phase adjective, which names a state rather than a species of \
                 document"
                    .to_string(),
            ));
        }
    }
}

/// An instance attribute names a value space and an owning end.
fn attributes(view: &View, out: &mut Vec<ResolveError>) {
    const RULE: &str = "attribute well-formedness";
    for (relation, body) in view.members("relations") {
        let Some(declared) = block(body, "attributes") else {
            continue;
        };
        for entry in declared {
            let name = entry.key.value.as_str();
            let at = format!("relations.{relation}.attributes.{name}");
            if name == "to" {
                out.push(refusal(
                    RULE,
                    &at,
                    "is called `to`, which is the key that names the other end of the edge"
                        .to_string(),
                ));
            }
            let Some(attribute) = entry.value.value.as_map() else {
                continue;
            };
            // The owning end is a required member of the shape, so the
            // meta-schema decides it over every source and over the merged
            // result. The value space is not, so it is decided here.
            if text(attribute, "type").is_none() && strings(attribute, "values").is_empty() {
                out.push(refusal(
                    RULE,
                    &at,
                    "names no value space. An attribute takes a type or a value set, and it \
                     takes it from the facet set rather than inventing one"
                        .to_string(),
                ));
            }
        }
    }
}

/// A transcription pins an anchor kind that names one resolver.
fn warrant_integrity(view: &View, out: &mut Vec<ResolveError>) {
    const RULE: &str = "warrant integrity";
    for (index, body) in view.items("projections").into_iter().enumerate() {
        if text(body, "kind") != Some("transcription") {
            continue;
        }
        let at = format!("projections.{index}");
        let Some(anchor) = block(body, "from").and_then(|node| text(node, "anchor")) else {
            out.push(refusal(
                RULE,
                &at,
                "is a transcription and pins nothing. A transcribed document carries the \
                 identity of the snapshot it copies"
                    .to_string(),
            ));
            continue;
        };
        let declared = view
            .members("anchors")
            .into_iter()
            .find(|(name, _)| *name == anchor);
        if declared.is_some_and(|(_, body)| text(body, "resolver").is_none()) {
            out.push(refusal(
                RULE,
                &format!("{at}.from.anchor"),
                format!("pins `{anchor}`, which names no resolver, so the pin resolves nowhere"),
            ));
        }
    }
}

/// The sentence of the taxonomy model that requires a freshness window, which
/// both refusals of a taxonomy with no window cite: context safety's here, and
/// the core's for `facet_role: freshness` in [`crate::core::check`].
pub(crate) const WINDOW_REQUIRED: &str =
    "A freshness window is required (docs/spec/taxonomy-model.md#the-immutable-core)";

/// Context safety, as far as a declaration exists for it: every `agent_rules`
/// projection states a `budget`, a projection that names the agent tools it is
/// for is one that a tool reads and names each once, and the facet that carries the freshness role
/// states a staleness policy. The budget half runs whether or not any facet
/// carries that role. Whether a present budget is well formed is the
/// meta-schema's and the generator's reader's to say, not this rule's.
fn context_safety(view: &View, out: &mut Vec<ResolveError>) {
    const RULE: &str = "context safety";
    for (index, body) in view.items("projections").into_iter().enumerate() {
        if let Some(why) = crate::tool::refused(body) {
            out.push(refusal(RULE, &format!("projections.{index}"), why));
        }
        if text(body, "kind") == Some("agent_rules") && body.get("budget").is_none() {
            out.push(refusal(
                RULE,
                &format!("projections.{index}"),
                "is an `agent_rules` and states no `budget`, so nothing bounds what it writes \
                 into an agent's context. A budget is `per_file` and `aggregate`, in bytes \
                 (HW-DR-0115)"
                    .to_string(),
            ));
        }
    }
    let Some(facet) = view.facet_with_role("freshness") else {
        return;
    };
    let declared = view
        .members("facets")
        .into_iter()
        .find(|(name, _)| *name == facet)
        .map(|(_, body)| text(body, "stale_after_days").is_some());
    if declared == Some(false) {
        out.push(refusal(
            RULE,
            &format!("facets.{facet}"),
            format!(
                "carries the freshness role and declares no staleness policy, so nothing \
                 decides when a verification has expired. {WINDOW_REQUIRED}. A team with no \
                 review cycle sets a long one: `override: {{facets.{facet}.stale_after_days: \
                 3650}}` in its overlay"
            ),
        ));
    }
}

/// The half of a mapping that this taxonomy can decide.
fn mapping_integrity(view: &View, out: &mut Vec<ResolveError>) {
    const RULE: &str = "mapping integrity";
    let kinds = view.names("kinds");
    for (index, body) in view.items("mappings").into_iter().enumerate() {
        let at = |member: &str| format!("mappings.{index}.{member}");
        if let Some(named) = block(body, "kinds") {
            for entry in named {
                let name = entry.key.value.as_str();
                if !kinds.contains(name) {
                    out.push(refusal(
                        RULE,
                        &at("kinds"),
                        format!("maps `{name}`, and no kind of that name is declared here"),
                    ));
                }
            }
        }
        if let Some(named) = block(body, "facet_values") {
            for entry in named {
                let key = entry.key.value.as_str();
                let Some((facet, value)) = key.split_once('.') else {
                    out.push(refusal(
                        RULE,
                        &at("facet_values"),
                        format!(
                            "keys `{key}`, and the key is a facet and one of its values \
                                 joined by a dot"
                        ),
                    ));
                    continue;
                };
                let declared = view
                    .members("facets")
                    .into_iter()
                    .find(|(name, _)| *name == facet);
                match declared {
                    None => out.push(refusal(
                        RULE,
                        &at("facet_values"),
                        format!("maps `{facet}`, and no facet of that name is declared here"),
                    )),
                    Some((_, body)) => {
                        let values = value_set(body);
                        if !values.is_empty() && !values.iter().any(|held| held == value) {
                            out.push(refusal(
                                RULE,
                                &at("facet_values"),
                                format!(
                                    "maps `{facet}.{value}`, and `{facet}` holds no such value"
                                ),
                            ));
                        }
                    }
                }
            }
        }
    }
}

/// The refusals of `projection targets` that read a declared path of the
/// resolved taxonomy alone: a shelf path and a projection output.
///
/// `headwater_lock::read` runs this over the `resolved` block of every lock it
/// reads, after the digest check, so a lock edited by hand and re-digested is
/// held to the rule that refused the same path at `taxonomy resolve` (#1967).
pub fn contained(taxonomy: &Mapping) -> Vec<ResolveError> {
    let mut out = Vec::new();
    declared_paths(&View::new(taxonomy), &mut out);
    out
}

/// A projection writes a relative path inside the corpus, and a shelf claims
/// paths inside the repository.
fn declared_paths(view: &View, out: &mut Vec<ResolveError>) {
    const RULE: &str = "projection targets";
    // A shelf path is read from the repository root, as `docs/decisions/**`
    // is, and both writers that place a document join it to that root. So one
    // that is absolute or climbs out names a place outside the repository that
    // `new` would write into and the census would walk (#1967).
    for (name, body) in view.members("shelves") {
        for path in shelf_path::paths(body) {
            if let Some(escape) = crate::containment::escapes(path) {
                out.push(refusal(
                    RULE,
                    &format!("shelves.{name}.path"),
                    format!("is `{path}`, {}", escape.reason()),
                ));
            }
        }
    }
    for (index, body) in view.items("projections").into_iter().enumerate() {
        let Some(output) = text(body, "output") else {
            continue;
        };
        let at = format!("projections.{index}.output");
        if crate::containment::escapes(output) == Some(crate::containment::Escape::Absolute) {
            out.push(refusal(
                RULE,
                &at,
                format!("is `{output}`, which is absolute. A projection writes inside the corpus"),
            ));
        }
        if output.split('/').any(|segment| segment == "..") {
            out.push(refusal(
                RULE,
                &at,
                format!("is `{output}`, which climbs above the corpus root"),
            ));
        }
    }
}

/// Every declared path stays where it is read from, and one literal path that
/// a language regime lists outside the corpus root answers to one regime.
fn projection_targets(view: &View, out: &mut Vec<ResolveError>) {
    const RULE: &str = "projection targets";
    declared_paths(view, out);

    // HW-DR-0084 clause 2, the half that needs no tree: a path a language
    // regime lists outside the corpus root still stays inside the repository,
    // and one literal path answers to one regime. The half that needs the tree
    // is `language.outside_root.refused` in `headwater check`.
    let Some(language) = view
        .root
        .get("regimes")
        .and_then(|node| node.value.as_map())
        .and_then(|regimes| regimes.get("language"))
        .and_then(|node| node.value.as_map())
    else {
        return;
    };
    let mut listed: BTreeMap<String, String> = BTreeMap::new();
    for entry in language {
        let regime = entry.key.value.as_str();
        let Some(body) = entry.value.value.as_map() else {
            continue;
        };
        for (index, pattern) in strings(body, "outside_root").into_iter().enumerate() {
            let at = format!("regimes.language.{regime}.outside_root.{index}");
            if pattern.starts_with('/') || pattern.starts_with('\\') || pattern.contains(':') {
                out.push(refusal(
                    RULE,
                    &at,
                    format!(
                        "is `{pattern}`, which is absolute. A path outside the corpus root is \
                         still a path inside the repository"
                    ),
                ));
            }
            if pattern.split(['/', '\\']).any(|segment| segment == "..") {
                out.push(refusal(
                    RULE,
                    &at,
                    format!("is `{pattern}`, which climbs out of the repository with `..`"),
                ));
            }
            let normalized = pattern
                .split(['/', '\\'])
                .filter(|segment| !segment.is_empty() && *segment != ".")
                .collect::<Vec<_>>()
                .join("/");
            if normalized.contains(['*', '?']) {
                continue;
            }
            match listed.get(&normalized) {
                Some(other) if other != regime => out.push(refusal(
                    RULE,
                    &at,
                    format!(
                        "is `{pattern}`, which `regimes.language.{other}.outside_root` lists as \
                         well. A path answers to one regime"
                    ),
                )),
                Some(_) => {}
                None => {
                    listed.insert(normalized, regime.to_string());
                }
            }
        }
    }
}

// --- shared readings --------------------------------------------------------

/// Every facet that something in the taxonomy reads. This is the relevance
/// canon's denominator, and it is deliberately generous: a facet that any
/// declaration touches is read, because the canon asks whether the facet does
/// work and not whether a check exists for it yet.
fn facets_read(view: &View) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for (facet, body) in view.members("facets") {
        if text(body, "role").is_some() {
            out.insert(facet.to_string());
        }
    }
    for (kind, _) in view.members("kinds") {
        out.extend(view.facets_of(kind));
        if let Some(contract) = view.kind(kind).and_then(|body| block(body, "facets")) {
            out.extend(strings(contract, "forbid"));
            out.extend(narrowings(contract).into_iter().map(|(facet, _)| facet));
        }
        if let Some(contract) = view.kind(kind).and_then(|body| block(body, "sections")) {
            for (_, condition) in conditional_requirements(contract) {
                out.extend(condition.into_iter().map(|(facet, _)| facet));
            }
        }
    }
    for (_, body) in view.members("shelves") {
        if let Some(facet) = text(body, "discriminator") {
            out.insert(facet.to_string());
        }
        for text in [as_written(body), text(body, "layout")]
            .into_iter()
            .flatten()
        {
            out.extend(placeholders(text));
        }
    }
    for (_, body) in view.members("relations") {
        out.extend(strings(body, "inherits"));
        if let Some(condition) = block(body, "invalid_when").and_then(|node| block(node, "both")) {
            out.extend(condition.iter().map(|entry| entry.key.value.clone()));
        }
    }
    for (_, expectation) in expectations_of(view) {
        out.extend(conditions(expectation).into_iter().map(|(facet, _)| facet));
    }
    for body in view.items("projections") {
        if let Some(filter) = block(body, "filter") {
            for member in ["include", "exclude"] {
                if let Some(set) = block(filter, member) {
                    out.extend(set.iter().map(|entry| entry.key.value.clone()));
                }
            }
        }
        if let Some(output) = text(body, "output") {
            out.extend(placeholders(output));
        }
    }
    out
}

/// Every read of a facet that a declaration makes, as the address that makes
/// it and the facet it reads. This is the test of the role [`CARRIED`], and it
/// differs from [`facets_read`] three ways. It names the address, because a
/// refusal points at the read. It leaves out `facets.optional`, which states
/// which kind expects a facet and enforces nothing, and the role clause, which
/// is the claim under test. And it adds a `{name}` in an identifier scheme
/// `pattern`, which relevance does not count and which does read the value.
fn declared_reads(view: &View) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for (kind, body) in view.members("kinds") {
        if let Some(contract) = block(body, "sections") {
            for (section, condition) in conditional_requirements(contract) {
                let address = format!("kinds.{kind}.sections.require_when.{section}");
                for (facet, _) in condition {
                    out.push((address.clone(), facet));
                }
            }
        }
        let Some(contract) = block(body, "facets") else {
            continue;
        };
        let at = |member: &str| format!("kinds.{kind}.facets.{member}");
        for member in ["require", "forbid"] {
            for facet in strings(contract, member) {
                out.push((at(member), facet));
            }
        }
        for (facet, condition) in conditional_requirements(contract) {
            let address = at(&format!("require_when.{facet}"));
            out.push((address.clone(), facet));
            for (other, _) in condition {
                out.push((address.clone(), other));
            }
        }
        for (facet, _) in narrowings(contract) {
            out.push((at(&format!("values.{facet}")), facet));
        }
    }
    for (shelf, body) in view.members("shelves") {
        if let Some(facet) = text(body, "discriminator") {
            out.push((format!("shelves.{shelf}.discriminator"), facet.to_string()));
        }
    }
    for (relation, body) in view.members("relations") {
        for facet in strings(body, "inherits") {
            out.push((format!("relations.{relation}.inherits"), facet));
        }
        if let Some(condition) = block(body, "invalid_when").and_then(|node| block(node, "both")) {
            for entry in condition {
                out.push((
                    format!("relations.{relation}.invalid_when"),
                    entry.key.value.clone(),
                ));
            }
        }
    }
    for (kind, expectation) in expectations_of(view) {
        for (facet, _) in conditions(expectation) {
            out.push((
                format!("kinds.{kind}.relations.expect.{}.when", id_of(expectation)),
                facet,
            ));
        }
    }
    for (index, body) in view.items("projections").into_iter().enumerate() {
        if let Some(filter) = block(body, "filter") {
            for member in ["include", "exclude"] {
                if let Some(set) = block(filter, member) {
                    for entry in set {
                        out.push((
                            format!("projections.{index}.filter.{member}"),
                            entry.key.value.clone(),
                        ));
                    }
                }
            }
        }
        if let Some(output) = text(body, "output") {
            for facet in placeholders(output) {
                out.push((format!("projections.{index}.output"), facet));
            }
        }
    }
    for (address, pattern) in mutable_positions(view) {
        for facet in placeholders(&pattern) {
            out.push((address.clone(), facet));
        }
    }
    out
}

/// Every position where a facet value would be written into a name that
/// something else points at, with the address that declares it.
fn mutable_positions(view: &View) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for (scheme, body) in view.members("identifier_schemes") {
        if let Some(pattern) = text(body, "pattern") {
            out.push((
                format!("identifier_schemes.{scheme}.pattern"),
                pattern.to_string(),
            ));
        }
    }
    for (shelf, body) in view.members("shelves") {
        for (member, text) in [("path", as_written(body)), ("layout", text(body, "layout"))] {
            if let Some(text) = text {
                out.push((format!("shelves.{shelf}.{member}"), text.to_string()));
            }
        }
    }
    out
}

/// Every `{name}` in a pattern, with any format specifier dropped, because
/// `{sequence:02d}` reads the facet `sequence`.
pub(crate) fn placeholders(text: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    let mut rest = text;
    while let Some(open) = rest.find('{') {
        let Some(close) = rest[open..].find('}') else {
            break;
        };
        let inner = &rest[open + 1..open + close];
        let name = inner.split(':').next().unwrap_or(inner);
        if !name.is_empty() {
            out.insert(name.to_string());
        }
        rest = &rest[open + close + 1..];
    }
    out
}

/// Every declared value of a facet, whether the value set was written out or
/// arrived through a resolved reference.
fn value_set(facet: &Mapping) -> Vec<String> {
    let Some(values) = facet.get("values").and_then(|node| node.value.as_seq()) else {
        return Vec::new();
    };
    values
        .iter()
        .filter_map(|item| match &item.value {
            Value::Scalar(scalar) => Some(scalar.text.clone()),
            Value::Map(map) => text(map, "value").map(str::to_string),
            Value::Seq(_) => None,
        })
        .collect()
}

/// `facets.values` on one kind, as declared: the facet each key names and the
/// values it admits.
///
/// A member whose value is not a list of scalars is dropped, because structural
/// conformance refuses it at the source and a second reading of it here would
/// report one defect twice.
fn narrowings(contract: &Mapping) -> Vec<(String, Vec<String>)> {
    let Some(values) = contract.get("values").and_then(|node| node.value.as_map()) else {
        return Vec::new();
    };
    values
        .iter()
        .filter_map(|entry| {
            let items = entry.value.value.as_seq()?;
            Some((
                entry.key.value.clone(),
                items
                    .iter()
                    .filter_map(|item| item.value.as_scalar())
                    .map(|scalar| scalar.text.clone())
                    .collect(),
            ))
        })
        .collect()
}

/// Every expectation in the taxonomy, with the kind that declares it.
fn expectations_of<'a>(view: &View<'a>) -> Vec<(&'a str, &'a Mapping)> {
    let mut out = Vec::new();
    for (kind, body) in view.members("kinds") {
        let Some(expect) = block(body, "relations")
            .and_then(|node| node.get("expect"))
            .and_then(|node| node.value.as_seq())
        else {
            continue;
        };
        for item in expect {
            if let Some(map) = item.value.as_map() {
                out.push((kind, map));
            }
        }
    }
    out
}

/// The `id` of an expectation, which is what a message calls it by.
fn id_of(expectation: &Mapping) -> String {
    text(expectation, "id").unwrap_or("<unnamed>").to_string()
}

/// The `when` condition of an expectation, as facet and value pairs.
fn conditions(expectation: &Mapping) -> Vec<(String, String)> {
    block(expectation, "when")
        .map(condition_pairs)
        .unwrap_or_default()
}

/// `facets.require_when` on one kind, as declared, and `sections.require_when`
/// on the same terms: each facet or section the kind owes under a condition, and the condition as facet and value pairs. A member
/// whose value is not a mapping is dropped, because structural conformance
/// refuses it at the source.
fn conditional_requirements(contract: &Mapping) -> Vec<(String, Vec<(String, String)>)> {
    let Some(owed) = block(contract, "require_when") else {
        return Vec::new();
    };
    owed.iter()
        .filter_map(|entry| {
            let condition = entry.value.value.as_map()?;
            Some((entry.key.value.clone(), condition_pairs(condition)))
        })
        .collect()
}

/// A `{facet: value}` condition, the shape an expectation's `when` and a
/// kind's `facets.require_when` share, as facet and value pairs.
fn condition_pairs(when: &Mapping) -> Vec<(String, String)> {
    when.iter()
        .filter_map(|entry| {
            entry
                .value
                .value
                .as_scalar()
                .map(|scalar| (entry.key.value.clone(), scalar.text.clone()))
        })
        .collect()
}

/// The source and target ends of a relation named forward or by its inverse.
fn endpoints(view: &View, named: &str) -> Option<(Vec<String>, Vec<String>)> {
    for (relation, body) in view.members("relations") {
        let from = strings(body, "from");
        let to = strings(body, "to");
        if relation == named {
            return Some((from, to));
        }
        if text(body, "inverse") == Some(named) {
            return Some((to, from));
        }
    }
    None
}

/// Whether an endpoint list admits a kind, through the inheritance chain.
fn admits(view: &View, end: &[String], kind: &str) -> bool {
    view.ancestry(kind)
        .into_iter()
        .any(|step| end.iter().any(|admitted| admitted == step))
}

fn core_requirements<'a>(view: &View<'a>) -> Vec<&'a Mapping> {
    view.root
        .get("core")
        .and_then(|node| node.value.as_map())
        .and_then(|core| core.get("requires"))
        .and_then(|node| node.value.as_seq())
        .map(|items| {
            items
                .iter()
                .filter_map(|item| item.value.as_map())
                .collect()
        })
        .unwrap_or_default()
}

fn block<'a>(map: &'a Mapping, key: &str) -> Option<&'a Mapping> {
    map.get(key).and_then(|node| node.value.as_map())
}

fn text<'a>(map: &'a Mapping, key: &str) -> Option<&'a str> {
    map.get(key)
        .and_then(|node| node.value.as_scalar())
        .map(|scalar| scalar.text.as_str())
}

/// The path of a shelf for a rule that judges what its author wrote after the
/// root: the bindings and the placeholders. Under several corpus roots every
/// member of the list has them alike, because one declared path made them all
/// and a root holds no placeholder, so the first member answers for the shelf
/// and a defect is reported once. A rule about where the paths stand reads
/// [`shelf_path::paths`] instead.
fn as_written(shelf: &Mapping) -> Option<&str> {
    shelf_path::paths(shelf).into_iter().next()
}

fn strings(map: &Mapping, key: &str) -> Vec<String> {
    map.get(key)
        .and_then(|node| node.value.as_seq())
        .map(|items| {
            items
                .iter()
                .filter_map(|item| item.value.as_scalar())
                .map(|scalar| scalar.text.clone())
                .collect()
        })
        .unwrap_or_default()
}

fn refusal(rule: &'static str, at: &str, message: String) -> ResolveError {
    ResolveError::new(
        ResolveErrorKind::Invalid { rule, message },
        "the resolved taxonomy",
        at,
        Span::default(),
    )
}
