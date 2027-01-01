// SPDX-License-Identifier: Apache-2.0
//! The export profile: the declaration that says what leaves a corpus.
//!
//! [Distribution and federation](../../../../docs/spec/distribution-and-federation.md#an-export-profile-carries-a-filter)
//! makes an export profile "an entry under `projections`" that names an
//! audience, an emitter target, an output path, a filter over facet values and
//! a tombstone grain. The meta-schema already declares every one of those
//! members. What did not exist until now is a reader for them, so
//! [`crate::Projections::read`] kept a kind and an output path and dropped the
//! rest, and the corpus descriptor recorded that a taxonomy could declare no
//! profile at all.
//!
//! # A profile is a group of entries, and the name is what groups them
//!
//! [Distribution and federation](../../../../docs/spec/distribution-and-federation.md) asks that "every projection inside a profile regenerates from the
//! filtered graph", so a profile holds more than one projection. The
//! meta-schema writes `profile` on each entry, which makes the name the thing
//! that groups them. Two entries that name one profile are two artifacts for
//! one audience.
//!
//! That leaves one question the specification does not reach: the filter and the
//! tombstone grain sit on each entry, so two entries of one profile could
//! declare two different filters. **They may not, and the engine refuses a
//! disagreement.** A profile is an audience, a filter is what that audience may
//! see, and two answers for one audience is the same defect confluence refuses
//! in an overlay ([distribution and federation](../../../../docs/spec/distribution-and-federation.md)).
//! One of the two would win, the winner would be whichever the reader reached
//! last, and the artifact that lost would carry more than the profile permits.
//!
//! # An entry that names no profile is in `default`
//!
//! [Distribution and federation](../../../../docs/spec/distribution-and-federation.md): "A corpus with one audience declares one profile with no filter,
//! which is the first release." So an entry that names no profile is not
//! profile-less, it is the one profile. The engine names it `default` rather
//! than leave it anonymous, because `--profile` selects by name and a name that
//! cannot be typed cannot be selected. An adopter who then declares a profile
//! called `default` merges into it, and the confluence rule above holds them to
//! one filter.
//!
//! # A shelf projection takes the filter of its named profile
//!
//! An entry that states no filter is still one artifact for its audience, so
//! a `shelf_index`, `shelf_sections` or `relation_view` in a named profile
//! takes the profile's filter at read ([`crate::Projections::read`] fills it
//! after [`group`]). `default` passes none on to those three kinds: an entry
//! that names no profile prints what it printed before unless it states a
//! filter of its own (owner ruling on #2397). A `graph_export` reads
//! [`Profile::filter`] itself, in every profile, `default` included, which is
//! the behavior HW-DR-0169 measured and the ruling leaves alone.
//!
//! The filter of an `agent_rules` is the exception: it joins no profile, and
//! [`crate::Projections::read`] clears it before [`group`] (#2989). A rule file
//! is in no export, so a filter on it says nothing of what an audience may see.
//! The reader refuses an `agent_rules` that states a `filter` and a `profile`.

use headwater_census::shelves::DeclarationError;
use headwater_yaml::value::{Mapping, Value};
use headwater_yaml::Span;

/// The profile name an entry that declares none belongs to.
pub const DEFAULT: &str = "default";

headwater_check::enumerated! {
    /// An emitter target: the vocabulary an export speaks.
    ///
    /// Seven, from [Q13](../../../../docs/spec/decisions.md#q13--linkml-and-shacl-as-substrate)'s
    /// staging order. Two are built. The other five parse, because a taxonomy that
    /// names one has declared something legal and the engine owes it a reason
    /// rather than "not a format". Q13 puts each of the five behind a named
    /// external consumer, and none exists.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum Emitter {
        /// The native property graph, with no loss.
        Json,
        /// JSON Schema for front matter.
        JsonSchema,
        Shacl,
        Rdf,
        Skos,
        Okf,
        LinkMl,
    }
    /// Every target, in the order [the engine architecture](../../../../docs/spec/engine-architecture.md) writes them on the verb.
    const ALL;
}

impl Emitter {
    /// The name as `--format` writes it and as a taxonomy declares it.
    pub fn name(self) -> &'static str {
        match self {
            Emitter::Json => "json",
            Emitter::JsonSchema => "jsonschema",
            Emitter::Shacl => "shacl",
            Emitter::Rdf => "rdf",
            Emitter::Skos => "skos",
            Emitter::Okf => "okf",
            Emitter::LinkMl => "linkml",
        }
    }

    pub fn parse(text: &str) -> Option<Emitter> {
        Emitter::ALL.into_iter().find(|one| one.name() == text)
    }

    /// Where this target sits in [`Emitter::ALL`].
    ///
    /// `ALL` is a hand-kept array, and the refusal in `export.rs` now counts it
    /// and lists the built half of it, so a target missing from `ALL` makes the
    /// engine's own sentence wrong rather than merely incomplete. This is the
    /// exhaustive `match` that array is checked against, in
    /// `all_holds_every_emitter_at_the_position_the_match_gives_it`: an eighth
    /// variant cannot compile without an arm here, and an arm whose index
    /// disagrees with `ALL` fails that test naming the target.
    ///
    /// # What it still does not catch
    ///
    /// A variant whose arm here is a fresh index past the end of `ALL`, and
    /// which is added to `ALL` nowhere, compiles and passes. No test can reach a
    /// variant that no list names, so closing that needs a macro or a derive
    /// crate that enumerates variants, and this engine has neither.
    pub fn position(self) -> usize {
        match self {
            Emitter::Json => 0,
            Emitter::JsonSchema => 1,
            Emitter::Shacl => 2,
            Emitter::Rdf => 3,
            Emitter::Skos => 4,
            Emitter::Okf => 5,
            Emitter::LinkMl => 6,
        }
    }

    /// Whether this engine emits it.
    ///
    /// [The `headwater export` contract](../../../../docs/interfaces/headwater-export.md#description):
    /// "The engine ships `json` and `jsonschema`, and each later format waits
    /// for a consumer who asks for it."
    ///
    /// An exhaustive `match` rather than a `matches!`, because the refusal in
    /// `export.rs` reads this to say which emitters ship. Under `matches!` an
    /// eighth variant is silently unbuilt and the sentence stays true by
    /// accident; here the author has to say which half it joins.
    pub fn is_built(self) -> bool {
        match self {
            Emitter::Json | Emitter::JsonSchema => true,
            Emitter::Shacl | Emitter::Rdf | Emitter::Skos | Emitter::Okf | Emitter::LinkMl => false,
        }
    }
}

#[cfg(test)]
mod emitter_tests {
    use super::Emitter;

    /// `ALL` agrees with the exhaustive `match` in `Emitter::position`.
    ///
    /// `ALL` is the only enumeration of this enum that any code has, and
    /// `export.rs` counts it into a sentence a specification part quotes. The
    /// compiler holds `name`, `is_built` and `position` complete, and this holds
    /// `ALL` against the last of the three.
    ///
    /// # Watched failing
    ///
    /// Deleting `Emitter::Okf` from `ALL` reddens this at index 5, naming the
    /// emitter that sits there and the position it claims.
    #[test]
    fn all_holds_every_emitter_at_the_position_the_match_gives_it() {
        for (at, emitter) in Emitter::ALL.into_iter().enumerate() {
            assert_eq!(
                emitter.position(),
                at,
                "`Emitter::ALL` holds `{}` at index {at} and `Emitter::position` puts it at {}. \
                 One of the two is missing a target the other has",
                emitter.name(),
                emitter.position()
            );
        }
    }
}

/// The tombstone grain: what a reader of a filtered view learns about what is
/// missing.
///
/// [Distribution and federation](../../../../docs/spec/distribution-and-federation.md) gives the two values and makes `counted` the default.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Grain {
    /// One tombstone for each rule that withheld a document: the rule
    /// identifier, the number of documents withheld, and the digest of each
    /// withheld identifier. It marks no position. A placeholder at the
    /// position of each cut is the stated target and not what ships (#1436).
    Counted,
    /// The view states that it is filtered. Nothing else.
    Sealed,
}

impl Grain {
    pub fn name(self) -> &'static str {
        match self {
            Grain::Counted => "counted",
            Grain::Sealed => "sealed",
        }
    }

    fn parse(text: &str) -> Option<Grain> {
        match text {
            "counted" => Some(Grain::Counted),
            "sealed" => Some(Grain::Sealed),
            _ => None,
        }
    }
}

/// One clause of a filter: a facet, and the values it names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Clause {
    pub facet: String,
    pub values: Vec<String>,
}

/// A filter over facet values.
///
/// # Two directions, and only one of them is default-deny
///
/// [Distribution and federation](../../../../docs/spec/distribution-and-federation.md) asks for a filter that is **default-deny**: "a node class, an edge
/// class, or an attribute that no profile names does not travel", because "a
/// filter stated as a list of exclusions grows a hole every time the schema
/// grows". [The taxonomy model](../../../../docs/spec/taxonomy-model.md)'s own example writes an exclusion. Both are here, and they are
/// not two spellings of one rule.
///
/// - An `include` clause is default-deny over one facet. A document travels only
///   when it states that facet and states one of the named values. A document
///   that states no value for the facet does **not** travel, which is the part
///   that makes it deny by default: a facet value added to the taxonomy next
///   month reaches no profile until somebody names it.
/// - An `exclude` clause names values that do not travel, and it grows the hole
///   [distribution and federation](../../../../docs/spec/distribution-and-federation.md) warns about. It is admitted because the specification's own example
///   uses one, and because a corpus whose confidentiality facet is required has
///   no hole to grow.
///
/// A document travels when it satisfies every `include` clause and no `exclude`
/// clause. An empty filter withholds nothing, which is the first release's one
/// profile.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Filter {
    pub include: Vec<Clause>,
    pub exclude: Vec<Clause>,
}

impl Filter {
    pub fn is_empty(&self) -> bool {
        self.include.is_empty() && self.exclude.is_empty()
    }

    /// Whether a document with these facet values travels, and the rule that
    /// withheld it when it does not.
    ///
    /// The rule identifier is built from the declaration and never from the
    /// document. [Distribution and federation](../../../../docs/spec/distribution-and-federation.md): "Free prose in a tombstone is a channel, and a reason
    /// that quotes the document is a leak wearing a label. The rule identifier
    /// is what a reader needs to ask for access, and it is all that they get."
    /// So the identifier names the profile, the direction and the facet, and it
    /// never names the value that matched.
    pub fn admits(&self, profile: &str, facets: &Mapping) -> Admission {
        for clause in &self.include {
            let held = values_at(facets, &clause.facet);
            if !held.iter().any(|value| clause.values.contains(value)) {
                return Admission::Withheld(format!("{profile}.include.{}", clause.facet));
            }
        }
        for clause in &self.exclude {
            let held = values_at(facets, &clause.facet);
            if held.iter().any(|value| clause.values.contains(value)) {
                return Admission::Withheld(format!("{profile}.exclude.{}", clause.facet));
            }
        }
        Admission::Carried
    }
}

/// What a filter decided about one document.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Admission {
    Carried,
    /// Withheld, and the identifier of the rule that withheld it.
    Withheld(String),
}

/// The values a document states for a facet.
///
/// A scalar is one value and a sequence is several, because a facet may be
/// declared either way and a filter over `audience: [engineer, operator]` has to
/// see both. A facet the document does not state has no values at all, which is
/// what makes an `include` clause deny by default.
fn values_at(facets: &Mapping, name: &str) -> Vec<String> {
    let Some(node) = facets.get(name) else {
        return Vec::new();
    };
    match &node.value {
        Value::Seq(items) => items
            .iter()
            .filter_map(|item| item.value.as_scalar())
            .map(|scalar| scalar.text.clone())
            .collect(),
        other => other
            .as_scalar()
            .map(|scalar| vec![scalar.text.clone()])
            .unwrap_or_default(),
    }
}

/// An export profile: one audience, one filter, one tombstone grain, and every
/// projection that serves it.
#[derive(Clone, Debug)]
pub struct Profile {
    /// The audience it serves, which is the name `--profile` selects.
    pub name: String,
    pub filter: Filter,
    pub tombstone: Grain,
    /// The index in [`crate::Projections::declared`] of each entry that names
    /// this profile, in declaration order.
    pub entries: Vec<usize>,
}

/// What one `projections` entry says about the profile it belongs to.
///
/// Held separately from [`Profile`] because a profile is assembled from every
/// entry that names it, and an entry states only its own half.
#[derive(Clone, Debug)]
pub struct Membership {
    pub name: String,
    /// The emitter target, and `None` for an entry that names none. A
    /// `graph_export` that names none takes [`Emitter::Json`], the native
    /// export, because that is the one an adopter gets without asking for a
    /// vocabulary.
    pub emitter: Option<Emitter>,
    pub filter: Filter,
    /// The grain as the entry wrote it, and `None` where it wrote none. Kept
    /// apart from the default so that two entries of one profile, one silent
    /// and one explicit, do not read as a disagreement.
    pub tombstone: Option<Grain>,
    pub span: Span,
}

impl Membership {
    /// Read the profile members of one `projections` entry.
    pub(crate) fn read(
        body: &Mapping,
        index: usize,
        span: Span,
        errors: &mut Vec<DeclarationError>,
    ) -> Membership {
        let name = body
            .get("profile")
            .and_then(|node| node.value.as_scalar())
            .map(|scalar| scalar.text.clone())
            .unwrap_or_else(|| DEFAULT.to_string());

        let emitter = match body.get("format").and_then(|node| node.value.as_scalar()) {
            Some(scalar) => match Emitter::parse(&scalar.text) {
                Some(emitter) => Some(emitter),
                None => {
                    errors.push(DeclarationError {
                        message: format!(
                            "`projections.{index}.format` is `{}`, and the emitter targets are {}",
                            scalar.text,
                            list(&Emitter::ALL.map(|one| one.name()))
                        ),
                        span,
                    });
                    None
                }
            },
            None => None,
        };

        let tombstone = match body
            .get("tombstone")
            .and_then(|node| node.value.as_scalar())
        {
            Some(scalar) => match Grain::parse(&scalar.text) {
                Some(grain) => Some(grain),
                None => {
                    errors.push(DeclarationError {
                        message: format!(
                            "`projections.{index}.tombstone` is `{}`, and the grains are \
                             `counted` and `sealed`",
                            scalar.text
                        ),
                        span,
                    });
                    None
                }
            },
            None => None,
        };

        let mut filter = Filter::default();
        if let Some(node) = body.get("filter") {
            match node.value.as_map() {
                Some(map) => {
                    filter.include = clauses(map, "include");
                    filter.exclude = clauses(map, "exclude");
                }
                None => errors.push(DeclarationError {
                    message: format!(
                        "`projections.{index}.filter` is {}, and a filter is a block of \
                         `include` and `exclude`",
                        node.value.kind_name()
                    ),
                    span,
                }),
            }
        }

        Membership {
            name,
            emitter,
            filter,
            tombstone,
            span,
        }
    }
}

fn clauses(filter: &Mapping, direction: &str) -> Vec<Clause> {
    let Some(map) = filter.get(direction).and_then(|node| node.value.as_map()) else {
        return Vec::new();
    };
    map.iter()
        .map(|entry| Clause {
            facet: entry.key.value.clone(),
            values: match &entry.value.value {
                Value::Seq(items) => items
                    .iter()
                    .filter_map(|item| item.value.as_scalar())
                    .map(|scalar| scalar.text.clone())
                    .collect(),
                other => other
                    .as_scalar()
                    .map(|scalar| vec![scalar.text.clone()])
                    .unwrap_or_default(),
            },
        })
        .collect()
}

fn list(names: &[&str]) -> String {
    names
        .iter()
        .map(|name| format!("`{name}`"))
        .collect::<Vec<_>>()
        .join(", ")
}

/// Group every entry by the profile it names, and refuse a disagreement.
///
/// The confluence rule of the module header, enforced. Two entries that name one
/// profile and declare two filters are refused, and so are two that declare two
/// tombstone grains. The profile carries the filter and the grain that any
/// entry declares. A `graph_export` reads both from the profile, and
/// [`crate::Projections::read`] gives the filter to a shelf projection of a
/// named profile that states none. So an adopter writes the filter once and
/// adds a shelf index to the same audience without repeating it. `default`
/// passes no filter on to a shelf projection (#2397). The caller clears the
/// filter of an `agent_rules`, which is in no profile (#2989).
pub(crate) fn group(memberships: &[Membership]) -> Result<Vec<Profile>, Vec<DeclarationError>> {
    let mut profiles: Vec<Profile> = Vec::new();
    let mut errors = Vec::new();
    for (index, membership) in memberships.iter().enumerate() {
        let at = match profiles.iter().position(|one| one.name == membership.name) {
            Some(at) => at,
            None => {
                profiles.push(Profile {
                    name: membership.name.clone(),
                    filter: Filter::default(),
                    tombstone: Grain::Counted,
                    entries: Vec::new(),
                });
                profiles.len() - 1
            }
        };
        let profile = &mut profiles[at];
        profile.entries.push(index);

        if !membership.filter.is_empty() {
            match profile.filter.is_empty() {
                true => profile.filter = membership.filter.clone(),
                false if profile.filter != membership.filter => errors.push(DeclarationError {
                    message: format!(
                        "`projections.{index}` is in the profile `{}` and declares a second \
                         filter for it. A profile is one audience, so it has one filter, and \
                         two would leave the artifact that lost carrying more than the profile \
                         permits",
                        membership.name
                    ),
                    span: membership.span,
                }),
                false => {}
            }
        }

        if let Some(grain) = membership.tombstone {
            match profile.entries.len() == 1 {
                true => profile.tombstone = grain,
                false if declared_grain(memberships, profile) != Some(grain) => {
                    errors.push(DeclarationError {
                        message: format!(
                            "`projections.{index}` is in the profile `{}` and declares the \
                             tombstone grain `{}`, which is not the grain another entry of that \
                             profile declares",
                            membership.name,
                            grain.name()
                        ),
                        span: membership.span,
                    });
                }
                false => profile.tombstone = grain,
            }
        }
    }
    match errors.is_empty() {
        true => Ok(profiles),
        false => Err(errors),
    }
}

/// The grain the earlier entries of a profile already declared, if any.
fn declared_grain(memberships: &[Membership], profile: &Profile) -> Option<Grain> {
    profile
        .entries
        .iter()
        .filter_map(|at| memberships.get(*at))
        .find_map(|membership| membership.tombstone)
}
