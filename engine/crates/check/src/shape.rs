// SPDX-License-Identifier: Apache-2.0
//! The declarations the Shape and Graph checks are generated from: `facets`,
//! `kinds` and `identifier_schemes`.
//!
//! The same posture as [`crate::register`], [`headwater_census::shelves`] and
//! [`headwater_graph::declarations`], for the same reason. Nothing here
//! validates a taxonomy. The meta-schema owns shape, `taxonomy validate` owns
//! referential integrity, and this module reads what a generated check needs
//! and refuses only what it cannot use.
//!
//! # Why this is not an addition to `headwater_census::shelves`
//!
//! That module opens by saying what it is: "the two declarations kind
//! resolution reads, and nothing else". It reads the `abstract` flag on a kind
//! and no other field, on purpose, because the meta-schema owns shape.
//! [#56](https://github.com/headwater-ai/headwater/issues/56) left the choice
//! open between widening that reader and adding one. Adding one keeps each
//! reader's list of fields equal to what its own phase needs, which is the
//! property that makes any of them readable.
//!
//! # The `is_a` chain, and the three checks that need it
//!
//! A kind inherits from its parent. `governed_document` requires four facets
//! and `design_spec` requires two more, so a design spec owes six. A relation
//! that declares `to: [governed_document]` admits a `review_record`, because a
//! review record is one. Neither fact is in a document, and both are one walk
//! up [`Kind::is_a`].
//!
//! The walk is bounded by the number of declared kinds. A taxonomy whose `is_a`
//! edges form a cycle is a taxonomy `taxonomy validate` refuses, and a check
//! that looped on one would hang a run instead of reporting it.

use crate::finding::Severity;
use headwater_census::shelves::DeclarationError;
use headwater_yaml::{Mapping, Span, Value};

/// The facet and kind declarations of a resolved taxonomy.
#[derive(Clone, Debug, Default)]
pub struct Shape {
    /// In declaration order, because a report is read by a person.
    pub facets: Vec<Facet>,
    pub kinds: Vec<Kind>,
    /// `purposes`, the reader intents the corpus serves. [The taxonomy model](../../../../docs/spec/taxonomy-model.md) declares them
    /// once at the taxonomy level and has kinds reference them, and
    /// [AI integration](../../../../docs/spec/ai-integration.md#intent-time-routing)
    /// routes a task description over them before it reads any prose.
    pub purposes: Vec<Purpose>,
    /// `regimes.voice`, which a Document check reads through the kind that
    /// binds it.
    pub voice: Vec<VoiceRegime>,
    /// `regimes.language`, on the same terms.
    pub language: Vec<LanguageRegime>,
    /// `regimes.lifecycle`, which a Document check reads through the kind that
    /// binds it. The state machine a taxonomy declares had one reader before
    /// this, in `taxonomy validate`, and that reader decides the soundness of
    /// the declaration rather than the movement of a document.
    pub lifecycle: Vec<LifecycleRegime>,
    /// `identifier_schemes`, which a kind reaches through `identifier.scheme`.
    pub identifier_schemes: Vec<IdentifierScheme>,
    /// The consumer surface of HW-DR-0077, read down to what
    /// [`crate::surface`] needs. Empty for a taxonomy that declares none, and
    /// an empty surface generates no instance.
    pub surface: Surface,
}

/// The part of the declared consumer surface that a check reads.
///
/// [HW-DR-0077](../../../../docs/decisions/0077-the-consumer-surface-is-what-an-adopter-receives-runs-and-must-have-installed-and-it-is-a-closed-and-declared-list.md)
/// names four populations. The documents an adopter reads and the roots of the
/// population local to the repository are the two lists a page is held
/// against, and the declared commands are what its shell blocks are held
/// against. The declared programs are what a bare local root is held against,
/// so that a program is not read as a directory of the same name. The rest of
/// the block is declaration that no check reads. The
/// `consumer_surface` projection of `headwater-generate` renders it as a page.
#[derive(Clone, Debug, Default)]
pub struct Surface {
    /// Globs over repository paths, `*` inside one segment and `**` across any.
    pub adopter_documents: Vec<String>,
    /// Directory prefixes, each ending in `/`.
    pub local_roots: Vec<String>,
    /// The programs a page for an adopter may tell them to run, by name.
    /// [`crate::command`] reads it, and it is the only list that rule reads.
    pub commands: Vec<String>,
    /// Every program the surface declares by name: `commands`,
    /// `prerequisites`, and the `depends_on` of each integration point.
    /// [`crate::surface`] reads it, so that a bare token that names a declared
    /// program is not read as a local root of the same name.
    pub programs: Vec<String>,
}

/// An identifier scheme: the shape a minted identifier takes.
///
/// Three members, and this reader keeps all three. `pattern` and `namespace`
/// decide what an identifier looks like, and no document-scoped rule reads
/// anything else of a scheme ([`crate::identifier`]). `allocation` decides how
/// one is issued, which is a corpus-grained question about collision and reuse,
/// and [`crate::claim`] is the corpus-grained rule that asks it.
#[derive(Clone, Debug)]
pub struct IdentifierScheme {
    pub name: String,
    /// The template, as declared. It is quoted back in a finding, so it is held
    /// as written rather than as parsed.
    pub pattern: String,
    /// The one part of the template that an overlay may not change
    /// ([the taxonomy model](../../../../docs/spec/taxonomy-model.md#the-immutable-core)).
    pub namespace: String,
    /// `minted-once` or `reconcile-first`, as declared, and nothing where the
    /// scheme declares neither. Held as written, because it is quoted back.
    pub allocation: Option<String>,
    pub span: Span,
}

/// A voice regime: the constructions its prose does not use.
///
/// The member is a list of category names and never patterns.
/// [The register of open obligations](../../../../docs/spec/open-obligations.md) records the meta-schema
/// gap that no value set states the names, so the engine knows a closed set of
/// them and an instance that meets a name outside it skips with a reason. A
/// regime that forbids nothing is the narrative regime, and it generates no
/// instance at all.
#[derive(Clone, Debug)]
pub struct VoiceRegime {
    pub name: String,
    pub forbid: Vec<String>,
    pub span: Span,
}

/// One lifecycle regime: the state machine the documents of a kind move
/// through.
///
/// `transitions` is held as declared, from-state to the states it may reach. A
/// state the map does not name reaches nothing, and that absence is what makes
/// a state terminal. `retain_terminal` says whether a document standing at one
/// of those states may leave the corpus, which is a rule about a change to the
/// corpus rather than about a movement of one document. It is read here, and
/// [`crate::retention`] is the rule that reads it.
#[derive(Clone, Debug)]
pub struct LifecycleRegime {
    pub name: String,
    /// The state a new document opens in.
    pub initial: String,
    /// From-state to the states it may reach, in declaration order.
    pub transitions: Vec<(String, Vec<String>)>,
    /// Whether a document standing at a terminal state of this regime is kept.
    ///
    /// Three answers, and the `Option` holds them apart at the parse rather
    /// than at the consumer. `Some(true)` retains, `Some(false)` permits the
    /// deletion, and `None` is a regime that says nothing. A reader that
    /// folded the last two together would turn silence into a permission, and
    /// the corpus that meant to say nothing would read as one that had ruled.
    pub retain_terminal: Option<bool>,
    pub span: Span,
}

impl LifecycleRegime {
    /// The states one state may move to.
    ///
    /// An absent entry and an empty list are one answer: neither reaches
    /// anything, and a regime that wrote the second meant the first.
    pub fn exits(&self, from: &str) -> &[String] {
        self.transitions
            .iter()
            .find(|(state, _)| state == from)
            .map(|(_, targets)| targets.as_slice())
            .unwrap_or_default()
    }

    /// Whether a state of this regime is terminal: named by the machine, and
    /// reaching nothing.
    ///
    /// Both halves are required. A state the machine never names is not a
    /// terminal state of it, it is a state this regime has no place for, and
    /// [`crate::lifecycle_state`] is what reports a document standing there.
    /// Reading the second half alone would call every such value terminal,
    /// because [`Self::exits`] answers nothing for a state it does not hold.
    pub fn terminal(&self, state: &str) -> bool {
        self.states().contains(&state) && self.exits(state).is_empty()
    }

    /// Whether this regime declares an edge from one state to another.
    ///
    /// It answers about a declared edge and never about a document that did
    /// not move. A caller that folded the two together would make a regime
    /// with no self edge refuse every document it carries unchanged.
    pub fn admits(&self, from: &str, to: &str) -> bool {
        self.exits(from).iter().any(|state| state == to)
    }

    /// Every state this regime names, in declaration order: the initial state,
    /// then each from-state and the states it reaches.
    ///
    /// This is the set a document of a kind that binds this regime may stand
    /// in, and reading it is what makes a lifecycle regime a per-kind
    /// narrowing of one shared state vocabulary rather than a second copy of
    /// it. A state the vocabulary holds and this declaration never writes is a
    /// state this machine has no place for, and [`crate::lifecycle_state`] is
    /// the rule that says so about a document.
    ///
    /// Reachability is not asked here. A state this regime names and cannot
    /// reach from `initial` is a defect of the declaration, and `lifecycle
    /// soundness` in the resolver is the component that owns it. A check that
    /// folded the two would report one declaration defect once per document of
    /// every kind that binds the regime.
    pub fn states(&self) -> Vec<&str> {
        let mut states: Vec<&str> = Vec::new();
        // A regime that declares no initial state is not a machine, and the
        // empty string that absence reads as is not a state either. It is
        // dropped here, so the caller meets a regime that names nothing rather
        // than one that names one impossible value.
        for state in std::iter::once(&self.initial).chain(
            self.transitions
                .iter()
                .flat_map(|(from, targets)| std::iter::once(from).chain(targets.iter())),
        ) {
            if !state.is_empty() && !states.contains(&state.as_str()) {
                states.push(state.as_str());
            }
        }
        states
    }
}

/// One term a corpus retired.
///
/// [The taxonomy model](../../../../docs/spec/taxonomy-model.md#the-language-regime-carries-the-terms-that-the-corpus-retired):
/// "Each entry carries the term, a required reason, and an optional
/// replacement", and the replacement is what decides whether the fix is a
/// substitution or a rewrite.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RetiredTerm {
    pub term: String,
    pub reason: String,
    pub replacement: Option<String>,
    /// The words that exempt an occurrence of the term directly after one.
    pub not_after: Vec<String>,
}

/// A language regime: the tag, and the controlled language the prose is held to.
///
/// `controlled` and `profile` are two strings and the meta-schema marks both as
/// a gap, for a reason it states: [the taxonomy model](../../../../docs/spec/taxonomy-model.md) names `none`, `ste-house` and
/// `ste-strict`, and this repository's own overlay writes `ASD-STE100` with a
/// separate `profile`. So the engine matches what it knows and skips the rest,
/// which is the same posture as an unreadable participation window.
#[derive(Clone, Debug)]
pub struct LanguageRegime {
    pub name: String,
    /// BCP 47, as declared. `en-US` is the only spelling variant this engine
    /// has a rule for, and a tag it does not know decides nothing.
    pub tag: String,
    /// The controlled language, and nothing for a regime that declares none.
    pub controlled: Option<String>,
    pub profile: Option<String>,
    /// How the source is written, and nothing for a regime that fixes no form.
    /// A closed set in the meta-schema, so a value outside it never arrives.
    pub source_form: Option<String>,
    /// The terms this corpus retired, in the order the regime lists them.
    pub retired_terms: Vec<RetiredTerm>,
    /// The British spellings this regime declares beside the built-in table of
    /// the language rule, each as the spelling it refuses, lowercased, and the
    /// one it writes, in the order the lock lists them (#1471). Empty for a
    /// regime that declares none.
    pub spellings: Vec<(String, String)>,
    /// The checks of the controlled language that this regime does not run, by
    /// the names [`crate::language::Check`] gives them (#2794). Empty for a
    /// regime that exempts none. A closed set in the meta-schema, so a name
    /// outside it never arrives.
    pub exempt: Vec<String>,
    /// Paths outside the corpus root that this regime holds, as patterns
    /// relative to the repository root, in the order the regime lists them.
    /// Empty for a regime that lists none. See
    /// [HW-DR-0084](../../../../docs/decisions/0084-a-language-rule-reaches-front-door-prose-outside-the-corpus-root-and-no-other-rule-does.md).
    pub outside_root: Vec<String>,
    pub span: Span,
}

/// A facet, read down to what a generated check needs.
#[derive(Clone, Debug)]
pub struct Facet {
    pub name: String,
    /// What the facet is for. The invariant core names roles rather than facet
    /// names, and a participation expectation says `since: state_entered`
    /// rather than `since: status_since`.
    pub role: Option<String>,
    /// `type`, the scalar type the declaration gives the value, and nothing for
    /// a facet that declares none.
    ///
    /// Read as written, on the same terms as [`FacetValue::role`]. The
    /// meta-schema owns the set of type names, so a name this engine has no
    /// rule for decides nothing rather than something invented. Two rules read
    /// it, and their populations do not overlap: [`crate::facet_blank`] reads
    /// `string`, and [`crate::facet_type`] reads every other type it can parse.
    pub value_type: Option<String>,
    /// Whether every document declares it, whatever its kind.
    pub required: bool,
    /// The values the facet admits, and empty for a facet that declares no set.
    /// A vocabulary reference is already resolved in the lock, so both spellings
    /// arrive here as a list.
    pub values: Vec<FacetValue>,
    /// How many days a value of this facet stands for before it is stale.
    ///
    /// The one bar a taxonomy declares about time that is not a participation
    /// window, and it has two readers. `taxonomy audit` reads it over relation
    /// halves. [`crate::freshness`] reads it over documents, and only where a
    /// control of the lock names `freshness.window.exceeded`.
    pub stale_after_days: Option<i64>,
    pub span: Span,
}

impl Facet {
    /// The admitted values, in declaration order.
    ///
    /// One projection of one list rather than a second field beside it. A
    /// second field is where the value set and the roles would drift.
    pub fn admitted(&self) -> Vec<&str> {
        self.values
            .iter()
            .map(|value| value.value.as_str())
            .collect()
    }

    /// The role the vocabulary gives one value, and nothing for a value this
    /// facet does not admit or for one that declares no role.
    ///
    /// The two absences are one answer on purpose: a caller asking what a value
    /// is *for* gets nothing in both cases, and whether the facet admits it at
    /// all is [`Facet::admitted`]'s question and a different rule's finding.
    pub fn role_of(&self, value: &str) -> Option<&str> {
        self.values
            .iter()
            .find(|held| held.value == value)
            .and_then(|held| held.role.as_deref())
    }
}

/// One admitted value of a facet, and what the vocabulary says it is for.
///
/// The role is why this is a pair rather than a string. A plain enumeration is
/// a list of scalars and every value of it carries none. A vocabulary entry is
/// a mapping, and the `role` beside the value is what tells a live state from a
/// terminal one — the reading [`crate::lifecycle_state::StateFacet`] owns and
/// [`crate::dependency`] is the rule that needed it.
#[derive(Clone, Debug)]
pub struct FacetValue {
    pub value: String,
    /// `initial`, `live`, `terminal-retained` and whatever else a vocabulary
    /// writes. Read as written: the meta-schema owns the value set, and a role
    /// this engine does not know decides nothing rather than something invented.
    pub role: Option<String>,
}

/// A reader intent the corpus serves, as `purposes` declares it.
///
/// Both members are prose an author wrote for a reader, and routing reads them
/// as the terms a task description is matched against. `answers` carries the
/// questions the purpose answers, which is the closest thing a taxonomy holds
/// to a task description, so it is the stronger of the two signals.
#[derive(Clone, Debug)]
pub struct Purpose {
    pub name: String,
    /// What a document serving this purpose is for, in one sentence.
    pub intent: Option<String>,
    /// The questions this purpose answers, as the declaration writes them.
    pub answers: Vec<String>,
    pub span: Span,
}

/// A kind, read down to what a generated check needs.
#[derive(Clone, Debug)]
pub struct Kind {
    pub name: String,
    pub is_a: Option<String>,
    /// The reader intent this kind serves, as this kind declares it. [The taxonomy model](../../../../docs/spec/taxonomy-model.md)
    /// permits a concrete kind to inherit one from an abstract parent, and
    /// [`Shape::purpose_of`] is the inherited answer.
    pub purpose: Option<String>,
    /// `write_when`, the sentence that says when to write a document of this
    /// kind, as this kind declares it (#1580). [`Shape::write_when_of`] is the
    /// inherited answer.
    pub write_when: Option<String>,
    /// `facets.require`, as this kind declares it and without its ancestors.
    /// [`Shape::required_facets`] is the inherited set.
    pub require: Vec<String>,
    /// `facets.require_when`, as this kind declares it and without its
    /// ancestors: one entry per facet this kind owes only while a condition
    /// holds, in declaration order, with the condition as `(facet, value)`
    /// pairs. [`Shape::requirement_condition`] is the inherited answer, and
    /// [`Shape::required_facets`] still lists the facet.
    pub require_when: Vec<(String, Vec<(String, String)>)>,
    /// `provenance.require`, as this kind declares it and without its
    /// ancestors: the members of the provenance block a document of this kind
    /// owes. The meta-schema closes the set at `evidence_basis` (#2376).
    /// [`Shape::required_provenance`] is the inherited set.
    pub provenance_require: Vec<String>,
    pub forbid: Vec<String>,
    /// `facets.values`, as this kind declares it: one entry per enumerated
    /// facet this kind narrows, in declaration order, and the values of that
    /// facet it means. [`Shape::admitted_values`] is the inherited answer.
    ///
    /// Empty for a kind that narrows nothing, which is not the same statement
    /// as narrowing to nothing. A kind that narrows nothing admits whatever the
    /// facet declares, and a kind that wrote an empty list here would admit no
    /// value at all — a contradiction `taxonomy validate` refuses, so this
    /// layer never has to decide which of the two an empty list meant.
    pub narrows: Vec<(String, Vec<String>)>,
    /// The name of the voice regime this kind binds, inherited through
    /// [`Shape::voice_of`].
    pub voice: Option<String>,
    /// The name of the language regime, on the same terms.
    pub language: Option<String>,
    /// The name of the lifecycle regime, on the same terms. A kind that names
    /// none, and whose ancestors name none, has no declared state machine and
    /// no movement of its documents is illegal.
    pub lifecycle: Option<String>,
    /// `identifier.scheme`, the name of the scheme a document of this kind is
    /// minted under. A kind that names none, and whose ancestors name none,
    /// generates no identifier instance.
    pub identifier_scheme: Option<String>,
    /// `sections.require`, as this kind declares it. [`Shape::required_sections`]
    /// is the inherited set.
    pub sections: Vec<String>,
    /// `sections.require_when`, as this kind declares it: each section the
    /// kind owes only while a condition holds, and the condition, a facet and
    /// the one value it must carry (HW-DR-0182). [`Shape::section_condition`]
    /// is the inherited answer.
    pub sections_when: Vec<(String, Vec<(String, String)>)>,
    /// `relations.expect`, which is where a windowed participation expectation
    /// is declared ([the taxonomy model](../../../../docs/spec/taxonomy-model.md#participation-expectations)).
    pub expectations: Vec<Expectation>,
    pub span: Span,
}

/// One windowed participation expectation, as the taxonomy declares it.
///
/// Three fields are optional because a value this engine cannot read is kept
/// rather than dropped. A dropped expectation is an instance that never
/// existed, and a coverage report cannot say why. A kept one is an instance
/// that skips with a reason, which is what
/// [the assurance model](../../../../docs/spec/assurance-model.md#no-silent-passes-every-document-is-accounted-for)
/// asks for.
#[derive(Clone, Debug)]
pub struct Expectation {
    pub id: String,
    /// The relation name as the declaration writes it, which may be an inverse.
    pub relation: String,
    /// The kind the far end must be, or any kind when the declaration names
    /// none.
    pub to_kind: Option<String>,
    /// The facet values a document must carry for this expectation to apply.
    pub when: Vec<(String, String)>,
    /// The window in whole days, and nothing for a window this engine cannot
    /// read.
    pub within_days: Option<i64>,
    /// The facet *role* the window is measured from.
    pub since_role: String,
    /// The severity of the finding, and nothing for a word outside the set.
    pub severity: Option<Severity>,
    pub rationale: Option<String>,
}

impl Shape {
    /// Read `facets` and `kinds` from the root of a resolved taxonomy.
    ///
    /// Both are optional at this layer. A taxonomy that declares neither
    /// generates no Shape check, which is a true report of a taxonomy that
    /// declares nothing for one to be generated from.
    pub fn read(root: &Mapping) -> Result<Self, Vec<DeclarationError>> {
        let mut errors = Vec::new();
        let mut shape = Shape::default();

        if let Some(facets) = root.get("facets") {
            match &facets.value {
                Value::Map(map) => {
                    for entry in map {
                        match read_facet(&entry.key.value, &entry.value.value, entry.key.span) {
                            Ok(facet) => shape.facets.push(facet),
                            Err(error) => errors.push(error),
                        }
                    }
                }
                other => errors.push(DeclarationError {
                    message: format!("`facets` is {}, and it names facets", other.kind_name()),
                    span: facets.span,
                }),
            }
        }

        if let Some(kinds) = root.get("kinds") {
            match &kinds.value {
                Value::Map(map) => {
                    for entry in map {
                        match read_kind(&entry.key.value, &entry.value.value, entry.key.span) {
                            Ok(kind) => shape.kinds.push(kind),
                            Err(error) => errors.push(error),
                        }
                    }
                }
                other => errors.push(DeclarationError {
                    message: format!("`kinds` is {}, and it names kinds", other.kind_name()),
                    span: kinds.span,
                }),
            }
        }

        if let Some(purposes) = root.get("purposes") {
            match &purposes.value {
                Value::Map(map) => {
                    for entry in map {
                        let body = entry.value.value.as_map();
                        shape.purposes.push(Purpose {
                            name: entry.key.value.clone(),
                            intent: body.and_then(|map| scalar(map, "intent")),
                            answers: body.map(|map| sequence(map, "answers")).unwrap_or_default(),
                            span: entry.key.span,
                        });
                    }
                }
                other => errors.push(DeclarationError {
                    message: format!(
                        "`purposes` is {}, and it names reader intents",
                        other.kind_name()
                    ),
                    span: purposes.span,
                }),
            }
        }

        if let Some(schemes) = root.get("identifier_schemes") {
            match &schemes.value {
                Value::Map(map) => {
                    for entry in map {
                        let Some(body) = entry.value.value.as_map() else {
                            errors.push(DeclarationError {
                                message: format!(
                                    "identifier scheme `{}` is {}, and a scheme is a mapping",
                                    entry.key.value,
                                    entry.value.value.kind_name()
                                ),
                                span: entry.key.span,
                            });
                            continue;
                        };
                        shape.identifier_schemes.push(IdentifierScheme {
                            name: entry.key.value.clone(),
                            pattern: scalar(body, "pattern").unwrap_or_default(),
                            namespace: scalar(body, "namespace").unwrap_or_default(),
                            allocation: scalar(body, "allocation"),
                            span: entry.key.span,
                        });
                    }
                }
                other => errors.push(DeclarationError {
                    message: format!(
                        "`identifier_schemes` is {}, and it names identifier schemes",
                        other.kind_name()
                    ),
                    span: schemes.span,
                }),
            }
        }

        if let Some(surface) = root.get("surface").and_then(|node| node.value.as_map()) {
            shape.surface = Surface {
                adopter_documents: sequence(surface, "adopter_documents"),
                local_roots: sequence(surface, "local_roots")
                    .into_iter()
                    .map(|root| match root.ends_with('/') {
                        true => root,
                        false => format!("{root}/"),
                    })
                    .collect(),
                commands: sequence(surface, "commands"),
                programs: programs(surface),
            };
        }

        if let Some(regimes) = root.get("regimes").and_then(|node| node.value.as_map()) {
            if let Some(voice) = regimes.get("voice").and_then(|node| node.value.as_map()) {
                for entry in voice {
                    let Some(map) = entry.value.value.as_map() else {
                        continue;
                    };
                    shape.voice.push(VoiceRegime {
                        name: entry.key.value.clone(),
                        forbid: sequence(map, "forbid"),
                        span: entry.key.span,
                    });
                }
            }
            if let Some(language) = regimes.get("language").and_then(|node| node.value.as_map()) {
                for entry in language {
                    let Some(map) = entry.value.value.as_map() else {
                        continue;
                    };
                    shape.language.push(LanguageRegime {
                        name: entry.key.value.clone(),
                        tag: scalar(map, "tag").unwrap_or_default(),
                        controlled: scalar(map, "controlled"),
                        profile: scalar(map, "profile"),
                        source_form: scalar(map, "source_form"),
                        retired_terms: retired_terms(map),
                        spellings: spellings(map),
                        exempt: sequence(map, "exempt"),
                        outside_root: sequence(map, "outside_root"),
                        span: entry.key.span,
                    });
                }
            }
            if let Some(lifecycle) = regimes
                .get("lifecycle")
                .and_then(|node| node.value.as_map())
            {
                for entry in lifecycle {
                    let Some(map) = entry.value.value.as_map() else {
                        continue;
                    };
                    shape.lifecycle.push(LifecycleRegime {
                        name: entry.key.value.clone(),
                        initial: scalar(map, "initial").unwrap_or_default(),
                        transitions: transitions(map),
                        // `flag` is the one reader of a declared boolean in
                        // this engine, and the `Option` it returns is kept.
                        // The meta-schema declares the member `boolean`, so a
                        // value that is not one never reaches a resolved lock:
                        // `taxonomy validate` refuses it at the source. What
                        // reaches here is a declared `true`, a declared
                        // `false`, or nothing at all.
                        retain_terminal: headwater_yaml::core_schema::flag(map, "retain_terminal"),
                        span: entry.key.span,
                    });
                }
            }
        }

        if errors.is_empty() {
            Ok(shape)
        } else {
            Err(errors)
        }
    }

    /// The voice regime a kind is held to, through the chain that binds it.
    ///
    /// A kind that binds none, and whose ancestors bind none, answers to no
    /// voice rule. That is the narrative case of
    /// [authoring and lifecycle](../../../../docs/spec/authoring-and-lifecycle.md#voice), and
    /// it is an absence rather than a regime that permits everything.
    pub fn voice_of(&self, kind: &str) -> Option<&VoiceRegime> {
        let name = self
            .ancestry(kind)
            .iter()
            .find_map(|step| step.voice.clone())?;
        self.voice.iter().find(|regime| regime.name == name)
    }

    /// The identifier scheme a kind mints under, through the chain that names
    /// it.
    ///
    /// Single-valued, so it walks the chain the way [`Shape::voice_of`] does
    /// rather than accumulating the way [`Shape::required_facets`] does: a
    /// document carries one identifier and not one per ancestor. A kind that
    /// names a scheme no `identifier_schemes` block declares reads as no scheme
    /// rather than as an invented one, for the reason [`Shape::purpose_of`]
    /// gives.
    pub fn identifier_scheme_of(&self, kind: &str) -> Option<&IdentifierScheme> {
        let name = self
            .ancestry(kind)
            .into_iter()
            .find_map(|step| step.identifier_scheme.clone())?;
        self.identifier_schemes
            .iter()
            .find(|scheme| scheme.name == name)
    }

    /// Which `id` values this corpus claims, for the graph build
    /// ([HW-DR-0166](../../../../docs/decisions/0166-an-id-value-is-a-claimed-identifier-only-where-a-scheme-covers-it.md)):
    /// the parsed pattern of every declared scheme, and every kind that mints
    /// under a scheme through [`Shape::identifier_scheme_of`]. A pattern that
    /// does not parse is left out, so it admits nothing, and its kinds still
    /// count by the kind half.
    pub fn claims(&self) -> headwater_graph::Claims {
        headwater_graph::Claims {
            templates: self
                .identifier_schemes
                .iter()
                .filter_map(|scheme| {
                    headwater_meta::identifier::Template::parse(&scheme.pattern, &scheme.namespace)
                        .ok()
                })
                .collect(),
            kinds: self
                .kinds
                .iter()
                .filter(|kind| self.identifier_scheme_of(&kind.name).is_some())
                .map(|kind| kind.name.clone())
                .collect(),
        }
    }

    /// Whether a string opens the way some declared scheme's identifiers open,
    /// whatever kind mints under that scheme and whatever the rest of the
    /// string goes on to say.
    ///
    /// [`headwater_meta::identifier::Template::prefix`] is the looser question
    /// this reads: a target one digit short of a declared `{seq}` width, or
    /// with a slug this corpus never minted, still answers `true` here, and
    /// [`Shape::identifier_scheme_of`] plus `Template::admits` is what a
    /// caller reaches for the exact question. `headwater explain` and the
    /// `explain` tool of `headwater mcp` ask this before they ask whether a
    /// target is a path. So the verb refuses a typo'd identifier in the words
    /// of an identifier rather than the words of a path
    /// ([#845](https://github.com/headwater-ai/headwater/issues/845)).
    ///
    /// A scheme with an unreadable pattern, or with no fixed prefix at all
    /// (a pattern that opens on `{slug}`), answers `false` for that scheme and
    /// is skipped rather than treated as a prefix every string admits.
    pub fn identifier_shaped(&self, target: &str) -> bool {
        self.identifier_schemes.iter().any(|scheme| {
            let Ok(template) =
                headwater_meta::identifier::Template::parse(&scheme.pattern, &scheme.namespace)
            else {
                return false;
            };
            let prefix = template.prefix();
            !prefix.is_empty() && target.starts_with(prefix.as_str())
        })
    }

    /// The lifecycle regime a kind is held to, through the chain that binds
    /// it.
    ///
    /// A kind that binds none, and whose ancestors bind none, answers to no
    /// transition rule. That is an absence rather than a machine that admits
    /// everything, which is the same reading [`Shape::voice_of`] takes.
    pub fn lifecycle_of(&self, kind: &str) -> Option<&LifecycleRegime> {
        let name = self
            .ancestry(kind)
            .iter()
            .find_map(|step| step.lifecycle.clone())?;
        self.lifecycle.iter().find(|regime| regime.name == name)
    }

    /// The language regime a kind is held to, on the same terms.
    pub fn language_of(&self, kind: &str) -> Option<&LanguageRegime> {
        let name = self
            .ancestry(kind)
            .iter()
            .find_map(|step| step.language.clone())?;
        self.language.iter().find(|regime| regime.name == name)
    }

    /// What each language regime lists outside the corpus root, for
    /// [`headwater_census::outside::take`]. A regime that lists nothing is
    /// left out.
    pub fn outside_root(&self) -> Vec<headwater_census::outside::Listed> {
        self.language
            .iter()
            .filter(|regime| !regime.outside_root.is_empty())
            .map(|regime| headwater_census::outside::Listed {
                regime: regime.name.clone(),
                patterns: regime.outside_root.clone(),
            })
            .collect()
    }

    /// Every section a document of this kind owes, in one order.
    ///
    /// The values of one facet a kind admits, in the facet's own declaration
    /// order.
    ///
    /// The whole declared set for a facet that no kind in the chain narrows,
    /// and otherwise the intersection of every narrowing in the chain with it.
    /// Intersection rather than replacement, and it is the same ruling that
    /// [`Shape::required_facets`] rests on: [the taxonomy model](../../../../docs/spec/taxonomy-model.md) gives a child no way to void
    /// a contract a reader of the parent trusts, and a child that admitted a
    /// value its parent excluded would void one exactly as an un-require would
    /// ([HW-DR-0066](../../../../docs/decisions/0066-a-kind-narrows-the-value-set-of-an-enumerated-facet-and-nothing-else-can.md)).
    /// `taxonomy validate` refuses the widening at the declaration, so the
    /// intersection here reports a taxonomy that never resolved rather than
    /// deciding anything of its own.
    ///
    /// Three absences, and they are three different answers. Nothing for a
    /// facet this taxonomy does not declare. An empty list for a facet that
    /// declares no value set, which is the same answer [`Facet::admitted`]
    /// gives and means "this facet enumerates nothing". The whole declared set
    /// for a kind this taxonomy does not declare, because a kind nothing
    /// declares narrows nothing, exactly as a declared kind that names no
    /// narrowing does; no caller here produces one, since both readers iterate
    /// `Shape::kinds`.
    pub fn admitted_values(&self, kind: &str, facet: &str) -> Option<Vec<&str>> {
        let declared = self.facet(facet)?.admitted();
        let mut admitted = declared;
        for step in self.ancestry(kind) {
            let Some((_, narrowed)) = step.narrows.iter().find(|(name, _)| name == facet) else {
                continue;
            };
            admitted.retain(|value| narrowed.iter().any(|named| named == value));
        }
        Some(admitted)
    }

    /// Inherited the way [`Shape::required_facets`] is inherited, and from the
    /// root of the chain down, so the order a report prints does not move when
    /// a kind gains a parent. A section has no `forbid`, because the
    /// meta-schema declares none: a contract states `require` and `optional`,
    /// and what is neither is a heading the contract says nothing about.
    ///
    /// A section the chain owes under `sections.require_when` is listed too,
    /// as [`Shape::required_facets`] lists a facet owed under a condition, so
    /// that `explain`, `taxonomy kinds` and MCP name it.
    /// [`Shape::section_condition`] says when it is owed, and
    /// [`Shape::sections_owed`] is the list at the values of one document.
    pub fn required_sections(&self, kind: &str) -> Vec<String> {
        let mut required: Vec<String> = Vec::new();
        for step in self.ancestry(kind).iter().rev() {
            let conditional = step.sections_when.iter().map(|(name, _)| name);
            for name in step.sections.iter().chain(conditional) {
                let key = section_key(name);
                if !required.iter().any(|known| section_key(known) == key) {
                    required.push(name.clone());
                }
            }
        }
        required
    }

    /// The condition under which a document of `kind` owes `section`, or
    /// `None` when it owes the section whatever it states.
    ///
    /// The section half of [`Shape::requirement_condition`], on its terms: a
    /// section that any kind in the chain names under `sections.require` is
    /// owed outright, because a child that requires outright what a parent
    /// requires conditionally only strengthens the contract. Otherwise the
    /// nearest kind that names the section under `sections.require_when`
    /// gives the condition, and `taxonomy validate` refuses a chain in which
    /// two kinds name it. Names compare as a heading does: trimmed and in
    /// lower case.
    pub fn section_condition(&self, kind: &str, section: &str) -> Option<&[(String, String)]> {
        let key = section_key(section);
        let ancestry = self.ancestry(kind);
        if ancestry
            .iter()
            .any(|step| step.sections.iter().any(|name| section_key(name) == key))
        {
            return None;
        }
        ancestry.into_iter().find_map(|step| {
            step.sections_when
                .iter()
                .find(|(name, _)| section_key(name) == key)
                .map(|(_, condition)| condition.as_slice())
        })
    }

    /// The sections a document of `kind` owes at the values `front` states:
    /// [`Shape::required_sections`] less each conditional section whose
    /// condition does not hold on `front`.
    ///
    /// The one answer that `section.required.missing`,
    /// `scaffold.placeholder.unwritten`, `headwater new` and `headwater split`
    /// read, so the four never disagree about what a state owes. A reader
    /// passes the mapping it holds the document to: a check passes
    /// [`crate::scope::DocumentView::resolved`], so a value a bound folder
    /// supplies counts (HW-DR-0139).
    pub fn sections_owed(&self, kind: &str, front: &Mapping) -> Vec<String> {
        self.sections_owed_by(kind, |facet| {
            front
                .get(facet)
                .and_then(|node| node.value.as_scalar())
                .map(|scalar| scalar.text.as_str())
        })
    }

    /// [`Shape::sections_owed`], for a reader that holds the values a
    /// document will state rather than its front matter: the scaffolder, which
    /// has a field for each facet it writes and a value for each folder the
    /// path binds. `value_of` answers with the scalar a facet carries, or
    /// `None` where the document will carry none.
    pub fn sections_owed_by<'v>(
        &self,
        kind: &str,
        value_of: impl Fn(&str) -> Option<&'v str>,
    ) -> Vec<String> {
        self.required_sections(kind)
            .into_iter()
            .filter(|section| {
                self.section_condition(kind, section)
                    .is_none_or(|condition| condition_holds_by(condition, &value_of))
            })
            .collect()
    }

    pub fn facet(&self, name: &str) -> Option<&Facet> {
        self.facets.iter().find(|facet| facet.name == name)
    }

    pub fn kind(&self, name: &str) -> Option<&Kind> {
        self.kinds.iter().find(|kind| kind.name == name)
    }

    /// The facet that carries a role, and nothing when no facet does.
    ///
    /// The first one wins. Two facets in one role is a taxonomy defect that
    /// `taxonomy validate` owns, and guessing between them here would put a
    /// second opinion about it in the check layer.
    pub fn facet_in_role(&self, role: &str) -> Option<&Facet> {
        self.facets
            .iter()
            .find(|facet| facet.role.as_deref() == Some(role))
    }

    /// A kind and every kind it descends from, nearest first.
    ///
    /// Bounded by the number of declared kinds, so a cycle stops rather than
    /// hangs. See the module comment.
    pub fn ancestry(&self, name: &str) -> Vec<&Kind> {
        let mut chain = Vec::new();
        let mut next = Some(name.to_string());
        while let Some(current) = next {
            let Some(kind) = self.kind(&current) else {
                break;
            };
            if chain.len() >= self.kinds.len() {
                break;
            }
            chain.push(kind);
            next = kind.is_a.clone();
        }
        chain
    }

    /// The purpose a kind serves, through the chain that declares it.
    ///
    /// [The taxonomy model](../../../../docs/spec/taxonomy-model.md): "Every concrete kind declares the reader intent that it serves,
    /// or inherits it from an abstract parent." So this walks the same chain
    /// [`Shape::voice_of`] walks, and a kind under a parent that declares one
    /// serves it. A name no `purposes` block declares reads as no purpose
    /// rather than as an invented one: `taxonomy validate` owns referential
    /// integrity, and a reader that invented a node would hide the defect.
    pub fn purpose_of(&self, kind: &str) -> Option<&Purpose> {
        let name = self
            .ancestry(kind)
            .into_iter()
            .find_map(|step| step.purpose.clone())?;
        self.purposes.iter().find(|purpose| purpose.name == name)
    }

    /// When to write a document of a kind, through the chain that declares
    /// it: the kind's own `write_when`, or its nearest ancestor's. `None`
    /// where no kind in the chain declares one, which the caller reports as
    /// a gap rather than filling.
    pub fn write_when_of(&self, kind: &str) -> Option<&str> {
        self.ancestry(kind)
            .into_iter()
            .find_map(|step| step.write_when.as_deref())
    }

    /// Whether a kind is an `ancestor`, itself included.
    ///
    /// This is what makes `to: [governed_document]` admit a `review_record`. A
    /// relation endpoint that compared the two names directly would report
    /// every inherited endpoint in the corpus as a violation.
    pub fn descends_from(&self, kind: &str, ancestor: &str) -> bool {
        self.ancestry(kind).iter().any(|step| step.name == ancestor)
    }

    /// Every member of the provenance block a document of this kind owes,
    /// through the chain: the kind's own `provenance.require` and each of its
    /// ancestors', from the root of the chain down, without repeats.
    ///
    /// It is read apart from [`Shape::required_facets`], because the
    /// provenance block is the engine's and a member of it is not a declared
    /// facet. A taxonomy may also declare a facet named `evidence_basis`, and
    /// the two would then be one name for two things (#2376).
    pub fn required_provenance(&self, kind: &str) -> Vec<String> {
        let mut required: Vec<String> = Vec::new();
        for step in self.ancestry(kind).iter().rev() {
            for name in &step.provenance_require {
                if !required.contains(name) {
                    required.push(name.clone());
                }
            }
        }
        required
    }

    /// Every facet a document of this kind owes, in one order.
    ///
    /// Three declarations decide it, and this is the only place they are read
    /// together. A facet that declares `required: true` is owed by every
    /// document. A kind's `facets.require` adds to that, and so does each of
    /// its ancestors'. A kind's `facets.forbid` takes away, because a kind that
    /// forbids a facet and inherits a requirement for it is a contradiction
    /// that `taxonomy validate` reports — and telling an author to add a facet
    /// their own kind forbids would be a second, wrong report of it.
    pub fn required_facets(&self, kind: &str) -> Vec<String> {
        let ancestry = self.ancestry(kind);
        let forbidden: Vec<&str> = ancestry
            .iter()
            .flat_map(|step| step.forbid.iter().map(String::as_str))
            .collect();

        let mut required: Vec<String> = Vec::new();
        let owe = |name: &str, required: &mut Vec<String>| {
            if !forbidden.contains(&name) && !required.iter().any(|known| known == name) {
                required.push(name.to_string());
            }
        };

        // Facet declaration order first, then the kinds from the root of the
        // chain down. So the order a report prints is the order a taxonomy
        // reads, and it does not move when a kind gains a parent.
        for facet in self.facets.iter().filter(|facet| facet.required) {
            owe(&facet.name, &mut required);
        }
        for step in ancestry.iter().rev() {
            for name in &step.require {
                owe(name, &mut required);
            }
            for (name, _) in &step.require_when {
                owe(name, &mut required);
            }
        }
        required
    }

    /// The condition under which a document of this kind owes `facet`, or
    /// `None` when it owes the facet unconditionally or not at all.
    ///
    /// [`Shape::required_facets`] lists a conditionally owed facet, so that
    /// `headwater new`, `explain` and every other reader of the contract still
    /// name it. This is the one answer that says when the facet is owed, and
    /// `facet.required.missing` is the rule that reads it. A facet that
    /// declares `required: true`, or that any kind in the chain names under
    /// `facets.require`, is owed whatever the condition says, because a child
    /// that requires outright what a parent requires conditionally only
    /// strengthens the contract. Otherwise the nearest kind in the chain that
    /// names the facet under `facets.require_when` gives the condition, and
    /// `taxonomy validate` refuses a chain in which two kinds name it.
    pub fn requirement_condition(&self, kind: &str, facet: &str) -> Option<&[(String, String)]> {
        let ancestry = self.ancestry(kind);
        let outright = self
            .facets
            .iter()
            .any(|declared| declared.required && declared.name == facet)
            || ancestry
                .iter()
                .any(|step| step.require.iter().any(|name| name == facet));
        if outright {
            return None;
        }
        ancestry.into_iter().find_map(|step| {
            step.require_when
                .iter()
                .find(|(name, _)| name == facet)
                .map(|(_, condition)| condition.as_slice())
        })
    }
}

fn read_facet(name: &str, value: &Value, span: Span) -> Result<Facet, DeclarationError> {
    let map = value.as_map().ok_or_else(|| DeclarationError {
        message: format!(
            "facet `{name}` is {}, and a facet is a mapping",
            value.kind_name()
        ),
        span,
    })?;
    Ok(Facet {
        name: name.to_string(),
        role: scalar(map, "role"),
        value_type: scalar(map, "type"),
        required: headwater_yaml::core_schema::flag(map, "required").unwrap_or(false),
        values: read_values(map),
        stale_after_days: scalar(map, "stale_after_days")
            .as_deref()
            .and_then(|text| text.trim().parse().ok()),
        span,
    })
}

/// The value set of a facet, in either of the two forms a resolved taxonomy
/// writes.
///
/// A vocabulary entry is a mapping with a `value`, because the value carries a
/// lifecycle role beside it. A plain enumeration is a list of scalars. The role
/// travels with the value from here, because a rule that folds a state set into
/// live and terminal reads the role and nothing else says it.
fn read_values(map: &Mapping) -> Vec<FacetValue> {
    let Some(items) = map.get("values").and_then(|node| node.value.as_seq()) else {
        return Vec::new();
    };
    items
        .iter()
        .filter_map(|item| match &item.value {
            Value::Map(entry) => scalar(entry, "value").map(|value| FacetValue {
                value,
                role: scalar(entry, "role"),
            }),
            other => other.as_scalar().map(|scalar| FacetValue {
                value: scalar.text.clone(),
                role: None,
            }),
        })
        .collect()
}

fn read_kind(name: &str, value: &Value, span: Span) -> Result<Kind, DeclarationError> {
    let map = value.as_map().ok_or_else(|| DeclarationError {
        message: format!(
            "kind `{name}` is {}, and a kind is a mapping",
            value.kind_name()
        ),
        span,
    })?;
    let facets = map.get("facets").and_then(|node| node.value.as_map());
    Ok(Kind {
        name: name.to_string(),
        is_a: scalar(map, "is_a"),
        purpose: scalar(map, "purpose"),
        // A blank sentence is no sentence. `taxonomy validate` refuses one in
        // a source, and a lock that carries one anyway reads as a kind that
        // declares none, so it neither prints an empty line nor hides an
        // ancestor's sentence.
        write_when: scalar(map, "write_when").filter(|sentence| !sentence.trim().is_empty()),
        require: facets
            .map(|map| sequence(map, "require"))
            .unwrap_or_default(),
        require_when: facets.map(conditional_requirements).unwrap_or_default(),
        provenance_require: map
            .get("provenance")
            .and_then(|node| node.value.as_map())
            .map(|provenance| sequence(provenance, "require"))
            .unwrap_or_default(),
        forbid: facets
            .map(|map| sequence(map, "forbid"))
            .unwrap_or_default(),
        narrows: facets.map(narrowings).unwrap_or_default(),
        voice: scalar(map, "voice"),
        language: scalar(map, "language"),
        lifecycle: scalar(map, "lifecycle"),
        identifier_scheme: map
            .get("identifier")
            .and_then(|node| node.value.as_map())
            .and_then(|identifier| scalar(identifier, "scheme")),
        sections: map
            .get("sections")
            .and_then(|node| node.value.as_map())
            .map(|sections| sequence(sections, "require"))
            .unwrap_or_default(),
        sections_when: map
            .get("sections")
            .and_then(|node| node.value.as_map())
            .map(conditional_requirements)
            .unwrap_or_default(),
        expectations: read_expectations(map),
        span,
    })
}

/// The `transitions` map of one regime, as declared.
///
/// A member whose value is not a list of scalars is dropped rather than
/// guessed at. The meta-schema owns the shape of a declaration, and a state
/// invented here would be an edge no source wrote.
fn transitions(regime: &Mapping) -> Vec<(String, Vec<String>)> {
    let Some(map) = regime
        .get("transitions")
        .and_then(|node| node.value.as_map())
    else {
        return Vec::new();
    };
    map.iter()
        .map(|entry| {
            let targets = entry
                .value
                .value
                .as_seq()
                .unwrap_or_default()
                .iter()
                .filter_map(|item| item.value.as_scalar())
                .map(|scalar| scalar.text.clone())
                .collect();
            (entry.key.value.clone(), targets)
        })
        .collect()
}

fn read_expectations(kind: &Mapping) -> Vec<Expectation> {
    let Some(items) = kind
        .get("relations")
        .and_then(|node| node.value.as_map())
        .and_then(|relations| relations.get("expect"))
        .and_then(|node| node.value.as_seq())
    else {
        return Vec::new();
    };
    items
        .iter()
        .filter_map(|item| {
            let map = item.value.as_map()?;
            // A relation and an origin are what make this an expectation at
            // all. A declaration missing either states nothing this engine can
            // check, and `taxonomy validate` is where that is reported.
            let relation = scalar(map, "relation")?;
            let since_role = scalar(map, "since")?;
            Some(Expectation {
                id: scalar(map, "id").unwrap_or_else(|| relation.clone()),
                relation,
                to_kind: scalar(map, "to_kind"),
                when: map
                    .get("when")
                    .and_then(|node| node.value.as_map())
                    .map(|when| {
                        when.iter()
                            .filter_map(|entry| {
                                let value = entry.value.value.as_scalar()?;
                                Some((entry.key.value.clone(), value.text.clone()))
                            })
                            .collect()
                    })
                    .unwrap_or_default(),
                within_days: scalar(map, "within").as_deref().and_then(days),
                since_role,
                severity: match scalar(map, "severity") {
                    None => Some(Severity::Warn),
                    Some(word) => match word.as_str() {
                        "error" => Some(Severity::Error),
                        "warn" => Some(Severity::Warn),
                        "info" => Some(Severity::Info),
                        // A word outside the set. Kept as an unreadable
                        // severity rather than guessed at, because guessing
                        // would report at a loudness nobody declared.
                        _ => None,
                    },
                },
                rationale: scalar(map, "rationale"),
            })
        })
        .collect()
}

/// A window as whole days. `30d` and `30` are the two spellings this reads.
///
/// Anything else is a window this engine cannot read, and the instance that
/// would have used it skips with a reason rather than assuming a length.
fn days(text: &str) -> Option<i64> {
    let text = text.trim();
    let digits = text.strip_suffix('d').unwrap_or(text);
    digits.parse().ok().filter(|days| *days >= 0)
}

fn scalar(map: &Mapping, key: &str) -> Option<String> {
    map.get(key)
        .and_then(|node| node.value.as_scalar())
        .map(|scalar| scalar.text.clone())
}

/// Every program a `surface` block names, sorted and without repeats.
fn programs(surface: &Mapping) -> Vec<String> {
    let mut found = sequence(surface, "commands");
    found.extend(sequence(surface, "prerequisites"));
    if let Some(points) = surface
        .get("integration_points")
        .and_then(|node| node.value.as_map())
    {
        for point in points {
            if let Some(map) = point.value.value.as_map() {
                found.extend(sequence(map, "depends_on"));
            }
        }
    }
    found.sort();
    found.dedup();
    found
}

fn sequence(map: &Mapping, key: &str) -> Vec<String> {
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

/// The retired terms of one language regime.
///
/// An entry without a `term` or without a `reason` is dropped rather than
/// guessed at: the meta-schema requires both, so a source that reaches here
/// missing one has already been refused, and inventing a reason would put words
/// in a finding that no taxonomy wrote.
/// `facets.values`, as a kind declares it.
///
/// A member whose value is not a list of scalars is dropped rather than
/// guessed at, on the same terms as every other reader in this file: the
/// meta-schema owns the shape of a declaration, and a narrowing this engine
/// cannot read is a shape defect that `taxonomy validate` reports once.
/// Whether a condition of `facets.require_when` or `sections.require_when`
/// holds on `front`: every facet it names carries, as a scalar, the one value
/// it names.
///
/// The one copy of the test. `facet.required.missing`,
/// `section.required.missing`, `scaffold.placeholder.unwritten` and the
/// scaffolder ask it, so a condition reads the same wherever it is read. A
/// facet that is absent, or that holds a list or a mapping, does not carry the
/// value, so the condition fails and nothing is owed under it.
pub fn condition_holds(condition: &[(String, String)], front: &Mapping) -> bool {
    condition_holds_by(condition, |facet| {
        front
            .get(facet)
            .and_then(|node| node.value.as_scalar())
            .map(|scalar| scalar.text.as_str())
    })
}

/// [`condition_holds`], over a reader of values rather than a mapping:
/// `value_of` answers with the scalar a facet carries, or `None`.
pub fn condition_holds_by<'v>(
    condition: &[(String, String)],
    value_of: impl Fn(&str) -> Option<&'v str>,
) -> bool {
    condition
        .iter()
        .all(|(facet, value)| value_of(facet) == Some(value.as_str()))
}

/// A section name as a heading compares it: trimmed and in lower case, the
/// reduction `section.required.missing` applies to a heading.
fn section_key(name: &str) -> String {
    name.trim().to_lowercase()
}

/// `facets.require_when` of one kind, as declared, and `sections.require_when`
/// on the same terms. A member whose value is not a mapping of scalars is
/// dropped rather than guessed at, because the meta-schema owns the shape and
/// `taxonomy validate` reports it.
fn conditional_requirements(facets: &Mapping) -> Vec<(String, Vec<(String, String)>)> {
    let Some(owed) = facets
        .get("require_when")
        .and_then(|node| node.value.as_map())
    else {
        return Vec::new();
    };
    owed.iter()
        .filter_map(|entry| {
            let condition = entry.value.value.as_map()?;
            Some((
                entry.key.value.clone(),
                condition
                    .iter()
                    .filter_map(|pair| {
                        let value = pair.value.value.as_scalar()?;
                        Some((pair.key.value.clone(), value.text.clone()))
                    })
                    .collect(),
            ))
        })
        .collect()
}

fn narrowings(facets: &Mapping) -> Vec<(String, Vec<String>)> {
    let Some(values) = facets.get("values").and_then(|node| node.value.as_map()) else {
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

fn retired_terms(map: &Mapping) -> Vec<RetiredTerm> {
    let Some(items) = map
        .get("retired_terms")
        .and_then(|node| node.value.as_seq())
    else {
        return Vec::new();
    };
    items
        .iter()
        .filter_map(|item| {
            let entry = item.value.as_map()?;
            Some(RetiredTerm {
                term: scalar(entry, "term")?,
                reason: scalar(entry, "reason")?,
                replacement: scalar(entry, "replacement"),
                not_after: sequence(entry, "not_after"),
            })
        })
        .collect()
}

/// The `spellings` map of a regime, each key lowercased on read, because the
/// rule compares it with a word it has lowercased.
fn spellings(map: &Mapping) -> Vec<(String, String)> {
    let Some(entries) = map.get("spellings").and_then(|node| node.value.as_map()) else {
        return Vec::new();
    };
    entries
        .iter()
        .filter_map(|entry| {
            let american = entry.value.value.as_scalar()?.text.clone();
            Some((entry.key.value.to_lowercase(), american))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shape(source: &str) -> Shape {
        let root = headwater_yaml::load(source).expect("the source loads");
        Shape::read(root.value.as_map().expect("a mapping")).expect("the shape reads")
    }

    const SOURCE: &str = "\
facets:
  status:
    role: state
    required: true
    values:
      - {value: draft, role: initial}
      - {value: current, role: live}
  status_since:
    role: state_entered
    required: true
  doc_type:
    required: false
    values: [design_spec, evaluation]
kinds:
  governed_document:
    abstract: true
    facets: {require: [status, status_since]}
  design_spec:
    is_a: governed_document
    facets: {require: [doc_type]}
  evaluation:
    is_a: governed_document
    facets: {forbid: [doc_type]}
    relations:
      expect:
        - id: evidence-cited
          relation: cited_by
          to_kind: decision_register
          when: {status: current}
          within: 30d
          since: state_entered
          severity: warn
          rationale: an evaluation that no register cites closed nothing
";

    #[test]
    fn a_regime_reads_its_declared_spellings_with_each_key_lowercased() {
        let shape = shape(
            "\
regimes:
  language:
    house:
      tag: en-GB
      spellings:
        Centre: center
        defence: defense
    plain:
      tag: en-US
",
        );
        let house = &shape.language[0];
        assert_eq!(
            house.spellings,
            [
                ("centre".to_owned(), "center".to_owned()),
                ("defence".to_owned(), "defense".to_owned())
            ]
        );
        assert!(shape.language[1].spellings.is_empty());
    }

    #[test]
    fn a_value_set_reads_from_a_vocabulary_and_from_a_plain_list() {
        let shape = shape(SOURCE);
        assert_eq!(
            shape.facet("status").expect("declared").admitted(),
            ["draft", "current"]
        );
        assert_eq!(
            shape.facet("doc_type").expect("declared").admitted(),
            ["design_spec", "evaluation"]
        );
        // The role travels with the value out of a vocabulary, and a plain
        // enumeration carries none.
        let status = shape.facet("status").expect("declared");
        assert_eq!(status.values[0].role.as_deref(), Some("initial"));
        assert_eq!(status.values[1].role.as_deref(), Some("live"));
        assert!(shape.facet("doc_type").expect("declared").values[0]
            .role
            .is_none());
        assert!(shape
            .facet("status_since")
            .expect("declared")
            .values
            .is_empty());
    }

    const SCHEMES: &str = "\
identifier_schemes:
  decision_id:
    pattern: \"{namespace}-DR-{seq:04d}\"
    namespace: HW
  spec_id:
    pattern: \"{namespace}-SPEC-{slug}\"
    namespace: HW
";

    /// The decisive case: a target one digit short of `decision_id`'s declared
    /// width is not a document this scheme mints, and it is still shaped like
    /// one — the question `headwater explain` asks before it asks whether a
    /// target is a path (#845).
    #[test]
    fn a_target_shaped_like_a_declared_scheme_is_identifier_shaped_even_short_of_its_width() {
        let shape = shape(SCHEMES);
        assert!(shape.identifier_shaped("HW-DR-0040"));
        assert!(shape.identifier_shaped("HW-DR-004"));
        assert!(shape.identifier_shaped("HW-DR-9999"));
        assert!(shape.identifier_shaped("HW-SPEC-glossary"));
        assert!(!shape.identifier_shaped("docs/spec/decisions.md"));
        assert!(!shape.identifier_shaped(""));
    }

    /// The chain is what a required-facet check reads, and it is the whole of
    /// the difference between a kind and its parent.
    #[test]
    fn a_kind_owes_what_its_ancestors_require() {
        let shape = shape(SOURCE);
        assert_eq!(
            shape.required_facets("design_spec"),
            ["status", "status_since", "doc_type"]
        );
        assert_eq!(
            shape.required_facets("governed_document"),
            ["status", "status_since"]
        );
    }

    /// A kind that forbids a facet does not owe it, whatever an ancestor or a
    /// global `required: true` says. The contradiction is the taxonomy's to
    /// report, and a check that reported it too would send an author to add a
    /// key their own kind refuses.
    #[test]
    fn a_forbidden_facet_is_never_owed() {
        let shape = shape(&SOURCE.replace("      - {value: draft, role: initial}\n", ""));
        assert!(!shape
            .required_facets("evaluation")
            .contains(&"doc_type".to_string()));
    }

    #[test]
    fn a_kind_descends_from_its_ancestors_and_from_itself() {
        let shape = shape(SOURCE);
        assert!(shape.descends_from("design_spec", "governed_document"));
        assert!(shape.descends_from("design_spec", "design_spec"));
        assert!(!shape.descends_from("governed_document", "design_spec"));
        assert!(!shape.descends_from("design_spec", "evaluation"));
    }

    /// A cycle stops rather than hanging the run that met it.
    #[test]
    fn a_cycle_in_the_chain_terminates() {
        let shape = shape("kinds:\n  a: {is_a: b}\n  b: {is_a: a}\n");
        assert_eq!(shape.ancestry("a").len(), 2);
        assert!(!shape.descends_from("a", "c"));
    }

    #[test]
    fn an_expectation_reads_its_window_its_origin_and_its_severity() {
        let shape = shape(SOURCE);
        let expectation = &shape.kind("evaluation").expect("declared").expectations[0];
        assert_eq!(expectation.id, "evidence-cited");
        assert_eq!(expectation.relation, "cited_by");
        assert_eq!(expectation.to_kind.as_deref(), Some("decision_register"));
        assert_eq!(
            expectation.when,
            [("status".to_string(), "current".to_string())]
        );
        assert_eq!(expectation.within_days, Some(30));
        assert_eq!(expectation.since_role, "state_entered");
        assert_eq!(expectation.severity, Some(Severity::Warn));
        assert_eq!(
            shape
                .facet_in_role("state_entered")
                .map(|facet| facet.name.as_str()),
            Some("status_since")
        );
    }

    /// A window this engine cannot read is kept as unreadable, so the instance
    /// that meets it skips with a reason instead of vanishing.
    #[test]
    fn an_unreadable_window_or_severity_is_kept_as_unreadable() {
        let shape = shape(
            "kinds:\n  k:\n    relations:\n      expect:\n        \
             - {relation: r, since: state_entered, within: soon, severity: loud}\n",
        );
        let expectation = &shape.kind("k").expect("declared").expectations[0];
        assert_eq!(expectation.within_days, None);
        assert_eq!(expectation.severity, None);
        // And with no `id`, the relation names it, so a report never prints an
        // expectation with no name at all.
        assert_eq!(expectation.id, "r");
    }

    /// A purpose is declared once and referenced by kinds, and a concrete kind
    /// may inherit the one its abstract parent declares.
    #[test]
    fn a_kind_serves_the_purpose_it_declares_or_the_one_it_inherits() {
        let shape = shape(
            "purposes:\n  \
             rationale:\n    intent: explain why a choice was made\n    \
             answers: [\"why is it this way\", \"what was rejected\"]\n\
             kinds:\n  \
             governed_document: {abstract: true, purpose: rationale}\n  \
             decision: {is_a: governed_document}\n  \
             note: {purpose: nowhere}\n  \
             bare: {}\n",
        );
        let purpose = shape.purposes.first().expect("declared");
        assert_eq!(purpose.name, "rationale");
        assert_eq!(
            purpose.intent.as_deref(),
            Some("explain why a choice was made")
        );
        assert_eq!(purpose.answers.len(), 2);

        assert_eq!(
            shape.purpose_of("decision").map(|p| p.name.as_str()),
            Some("rationale"),
            "the parent declares it"
        );
        // A purpose no `purposes` block declares is no purpose here. Referential
        // integrity is `taxonomy validate`'s, and a reader that invented the
        // node would hide the defect from the report that names it.
        assert!(shape.purpose_of("note").is_none());
        assert!(shape.purpose_of("bare").is_none());
    }
}
