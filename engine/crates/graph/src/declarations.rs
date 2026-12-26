// SPDX-License-Identifier: Apache-2.0
//! The two declarations the graph build reads: `relations` and `anchors`.
//!
//! The same posture as [`headwater_census::shelves`], for the same reason.
//! Nothing here validates a taxonomy. The meta-schema owns shape and it is
//! [M2](https://github.com/headwater-ai/headwater/milestone/2). This module
//! reads what edge resolution needs and refuses only what it cannot use.
//!
//! # What edge resolution needs, and why each field is here
//!
//! **`to`** decides what a target *is*. [The conceptual model](../../../../docs/spec/conceptual-model.md#external-anchor)
//! says a relation endpoint is a declared kind or a declared anchor kind and
//! never a bare string, so the declared target set is what tells the resolver
//! whether to look in the identifier index or to hand the string to an anchor
//! resolver. A relation that declares no `to` is refused here: every one of its
//! targets would be unresolvable, and reporting that once against the
//! declaration is more use than reporting it once per edge.
//!
//! **`inverse`** is needed because a document may declare either half. This
//! corpus does: `cited_by` appears in front matter 81 times and
//! `cites_evidence` the same 81, and the two are one edge seen from its two
//! ends. Resolution has to recognize the inverse name, or every reciprocal half
//! in the corpus reads as an undeclared relation.
//!
//! **`from`** is carried and never read here. Whether the two endpoint kinds
//! are permitted is a Graph check
//! ([#56](https://github.com/headwater-ai/headwater/issues/56)), and an edge
//! carries the kinds at both ends so that the check has them.
//!
//! **`reciprocal`** is carried and never read here either, for the reason that
//! makes it worth carrying. A reciprocity check is *generated* from the
//! relation declaration rather than written
//! ([the check layer](../../../../docs/spec/check-layer.md#the-five-origins-of-a-check)),
//! so the declared value is the whole input to it. Resolution never consults
//! it, because a half that nobody wrote is a missing edge rather than a
//! mis-resolved one.
//!
//! **`lifecycle_sensitive`** is on the same terms, and it is written at two
//! grains that this module unions. A `relations:` block writes it about one
//! relation, and `core.requires` writes it about a whole *family*, which
//! [`headwater_resolve::core`] reads. This module calls that reader rather than
//! reading the block a second time: the family a relation names and the
//! families a core requirement marks are one join, and two crates that each did
//! it their own way would answer one question twice. A relation is sensitive
//! when either reading marks it, which HW-DR-0065 rules, and
//! [authoring and lifecycle](../../../../docs/spec/authoring-and-lifecycle.md#lifecycle) is
//! the rule that reads the answer.
//!
//! **`sets_target_state`** is `on_target.set_state`, the one declaration in the
//! language that makes a relation act on the state of its target. A rule about
//! the state a target stands in has to know which relation *put* it there.

use headwater_census::shelves::DeclarationError;
use headwater_yaml::{Mapping, Span, Value};

/// The relation types and the anchor kinds of a resolved taxonomy.
#[derive(Clone, Debug, Default)]
pub struct Declarations {
    /// In declaration order, because a report is read by a person.
    pub relations: Vec<Relation>,
    pub anchors: Vec<AnchorKind>,
}

#[derive(Clone, Debug)]
pub struct Relation {
    pub name: String,
    /// The kinds that may sit at the source end.
    pub from: Vec<String>,
    /// The kinds and anchor kinds that may sit at the target end.
    pub to: Vec<String>,
    /// The name of the other half, when the relation declares one.
    pub inverse: Option<String>,
    /// What the relation says about the half nobody wrote.
    pub reciprocal: Reciprocal,
    /// The relation family, which is one of [the taxonomy model](../../../../docs/spec/taxonomy-model.md)'s six. Read as written: the
    /// meta-schema owns the value set, and a family this engine does not know
    /// derives no reading order rather than an invented one.
    pub family: Option<String>,
    /// Whether the lifecycle of the two ends is part of what this relation
    /// means, which the relation declares for itself or a `core.requires` entry
    /// demands of its family.
    ///
    /// The two readings are a union and never an override (HW-DR-0065): the
    /// member on the relation body marks this relation and says nothing about
    /// its family, and the flag on a core requirement marks every relation of
    /// the family it names. A relation that declares neither is not sensitive,
    /// and a relation that names no family can still mark itself.
    pub lifecycle_sensitive: bool,
    /// The state an edge of this relation writes onto its target, from
    /// `on_target.set_state`.
    ///
    /// It is the declaration that separates a target this relation *put* in a
    /// state from one that some other history left there.
    pub sets_target_state: Option<String>,
    /// The condition under which an instance of this relation is incoherent,
    /// from `invalid_when.both`: each `(facet, value)` pair must hold at both
    /// ends, in declaration order.
    ///
    /// [The taxonomy model](../../../../docs/spec/taxonomy-model.md) declares
    /// `invalid_when: {both: {status: current}}` on `conflicts_with`, and the
    /// meta-schema admits `both` alone. Empty where the relation declares no
    /// condition. `headwater_check::invalid_pair` is the reader.
    pub invalid_when: Vec<(String, String)>,
    /// `nuclearity`, and `nucleus` beside it: which end stands alone.
    pub nuclearity: Option<String>,
    pub nucleus: Option<String>,
    /// `evidence_at`: which end of an `evidence`-family relation is the
    /// evidence, `from` or `to`, as written. Absent means `to`, which is the
    /// reading every evidence relation had before the member existed.
    ///
    /// [The taxonomy model](../../../../docs/spec/taxonomy-model.md) leaves the direction of a relation to its author, so the family
    /// cannot say which end substantiates the other. `discharges` points from
    /// the evaluation that is the evidence to the obligation it substantiates,
    /// and `traces_to` points from the claim to its evidence (#1511).
    /// `headwater_check::basis` is the reader, through
    /// [`Relation::evidence_at_source`].
    pub evidence_at: Option<String>,
    /// The actor the taxonomy expects to pay for edges of this type, from
    /// [the taxonomy model](../../../../docs/spec/taxonomy-model.md)'s closed set: `author`, `scaffold`, `generator`, `hook`, `agent`,
    /// `import`. The meta-schema requires it and closes the set, so a relation
    /// that reaches here with none is a relation `taxonomy validate` already
    /// refused. It is read as written, and nothing here supplies a default.
    ///
    /// [Q4](../../../../docs/decisions/0004-relation-storage.md) keeps this on
    /// the relation type rather than on an edge instance. So it states an intent
    /// about a whole relation, and it is the only thing the graph holds that
    /// separates an imported edge from an authored one.
    pub created_by: Option<String>,
    /// The names of the instance attributes the relation declares under
    /// `attributes:`, in declaration order.
    ///
    /// [The taxonomy model](../../../../docs/spec/taxonomy-model.md#instance-attributes-and-which-end-owns-each-one)
    /// says an attribute the relation type does not declare is a finding. The
    /// one reader today is `headwater_check::suspect`, which offers to write
    /// `verified_revision` onto an edge only where the relation declares it,
    /// so that a fix never writes the attribute a later rule refuses.
    pub attributes: Vec<String>,
    /// The names of the declared attributes whose `owner` is `source`, in
    /// declaration order: a subset of [`Relation::attributes`].
    ///
    /// [The taxonomy model](../../../../docs/spec/taxonomy-model.md#instance-attributes-and-which-end-owns-each-one)
    /// gives the value of such an attribute on a relation that declares an
    /// inverse to the source end, and the inverse half mirrors it. Two rules
    /// read this list: `headwater_check::reciprocity` copies each value into
    /// the half it writes, and `headwater_check::attribute_diverged` reports a
    /// back-link whose value differs from its source (#1721).
    pub source_owned: Vec<String>,
    /// The span of the relation's name, which a finding about the
    /// *declaration* points at.
    pub span: Span,
}

impl Relation {
    /// Whether the relation declares `evidence_at: from`, so that the document
    /// at the source end is the evidence and the target makes the claim. Every
    /// other value, and the absence of one, keeps the reading `to`.
    pub fn evidence_at_source(&self) -> bool {
        self.evidence_at.as_deref() == Some("from")
    }
}

/// Which end of an edge governs the reading of the pair.
///
/// [The taxonomy model](../../../../docs/spec/taxonomy-model.md#reading-precedence-is-derived):
/// "When two documents are linked, no declaration states which one governs the
/// reading. Properties already declared entail it." So this is derived here and
/// never read off a member, and the cut `dominance` field is the thing this
/// function replaces.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Governs {
    /// The declaring end governs.
    Source,
    /// The far end governs.
    Target,
    /// [The taxonomy model](../../../../docs/spec/taxonomy-model.md)'s fourth clause: "Everything else carries no reading order."
    Neither,
}

impl Relation {
    /// The end that governs the reading, from what this relation declares.
    ///
    /// [The taxonomy model](../../../../docs/spec/taxonomy-model.md)'s four clauses, in its own order, and they are total over the six
    /// families. A nucleus–satellite relation that names no `nucleus` derives
    /// nothing: `taxonomy validate` refuses that declaration, and a reader that
    /// guessed an end would order a pair by a coin toss.
    pub fn governs(&self) -> Governs {
        // The nucleus clause, read off `nucleus` rather than off `nuclearity`.
        // A family carries a default nuclearity that `taxonomy validate`
        // applies, so a relation can be nucleus–satellite with no `nuclearity`
        // line at all. `nucleus` is the member that means nothing under any
        // other nuclearity, and reading it here keeps that default table in the
        // one place that owns it.
        match self.nucleus.as_deref() {
            Some("from") => return Governs::Source,
            Some("to") => return Governs::Target,
            _ => {}
        }
        match self.family.as_deref() {
            // "On succession, the successor governs" — the declaring end, since
            // `supersedes` is written from the successor.
            Some("succession") => Governs::Source,
            // "On governance between two documents, the source governs."
            Some("governance") => Governs::Source,
            _ => Governs::Neither,
        }
    }
}

/// What a relation declares about its other half.
///
/// [The taxonomy model](../../../../docs/spec/taxonomy-model.md#behavior-at-the-limits)
/// gives the vocabulary. The set is closed here, and a value outside it reads
/// as [`Reciprocal::Unknown`] rather than as an error, because the meta-schema
/// owns the value set and it is
/// [M2](https://github.com/headwater-ai/headwater/milestone/2). A generated
/// check reads `Required` and nothing else, so an unrecognized value produces
/// no instance instead of a guess.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reciprocal {
    /// The relation declares nothing, so the half nobody wrote is not missing.
    Absent,
    /// Both documents declare the pair, and a half that nobody wrote is a
    /// finding.
    Required,
    /// The relation is its own inverse.
    Symmetric,
    /// A word this engine does not know, kept as written so that a report can
    /// name it.
    Unknown(String),
}

/// A non-document node type that a relation may target.
#[derive(Clone, Debug)]
pub struct AnchorKind {
    pub name: String,
    /// The single component that owns identity for this anchor type
    /// ([the taxonomy model](../../../../docs/spec/taxonomy-model.md#behavior-at-the-limits)).
    pub resolver: String,
    /// A configuration string the named resolver reads at its own discretion,
    /// and that this crate does not interpret. `comment-scan` is the first
    /// resolver that reads one: the caller that builds a [`crate::anchors::CommentScan`]
    /// is the one place it is read, and the meta-schema comment on
    /// `anchor.pattern` states why it lives here rather than in a new root.
    pub pattern: Option<String>,
    /// The governed scope this anchor kind declares, one entry per item as it
    /// was written. [`crate::scope::Scope`] is the one reader, and an anchor
    /// kind that declares none carries an empty list (#951).
    pub scope: Vec<ScopeEntry>,
    pub span: Span,
}

/// One item of `anchors.<kind>.scope`.
///
/// An item is a pattern string, or a mapping that names the pattern and the
/// kinds whose `governance` edges satisfy it (#2459). The string form is the
/// mapping with no list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScopeEntry {
    /// The pattern as the taxonomy wrote it.
    pub pattern: String,
    /// The kinds whose edges reach a file of this entry, as written. Empty
    /// means an edge from a document of any kind does. A listed kind admits
    /// every kind that descends from it, as a relation endpoint does.
    pub reached_by: Vec<String>,
    /// The file name that marks a folder of this entry as one unit, such as
    /// `pom.xml`, and `None` where the entry reads per file (#2460).
    /// [`crate::scope::Reach::unit_of`] reads it.
    pub marker: Option<String>,
}

impl ScopeEntry {
    /// An entry written as a plain pattern, which any kind's edge satisfies
    /// and which reads per file.
    pub fn pattern(pattern: &str) -> ScopeEntry {
        ScopeEntry {
            pattern: pattern.to_string(),
            reached_by: Vec::new(),
            marker: None,
        }
    }
}

/// Which way round a document declared an edge.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Direction {
    /// The document declared the relation under its own name, so the document
    /// is the source of the edge the relation declares.
    AsDeclared,
    /// The document declared the relation under its inverse name, so the
    /// document is the *target* of the edge the relation declares.
    Inverse,
}

/// A relation name as an author wrote it, resolved against the declarations.
#[derive(Clone, Copy, Debug)]
pub struct Named<'a> {
    pub relation: &'a Relation,
    pub direction: Direction,
}

impl Declarations {
    /// Read `relations` and `anchors` from the root of a resolved taxonomy.
    ///
    /// Both are optional. A taxonomy that declares no relations builds a graph
    /// of nodes and no edges, which is a true report of a corpus that declares
    /// no edges either.
    pub fn read(root: &Mapping) -> Result<Self, Vec<DeclarationError>> {
        let mut errors = Vec::new();
        let mut declarations = Declarations::default();

        let sensitive = lifecycle_sensitive_families(root);

        if let Some(relations) = root.get("relations") {
            match &relations.value {
                Value::Map(map) => {
                    for entry in map {
                        match read_relation(&entry.key.value, &entry.value.value, entry.key.span) {
                            Ok(mut relation) => {
                                // A union, not an assignment. `read_relation`
                                // has already read what this relation declares
                                // about itself, and a core requirement over its
                                // family marks it too.
                                relation.lifecycle_sensitive |= relation
                                    .family
                                    .as_deref()
                                    .is_some_and(|family| sensitive.iter().any(|f| f == family));
                                declarations.relations.push(relation);
                            }
                            Err(error) => errors.push(error),
                        }
                    }
                }
                other => errors.push(DeclarationError {
                    message: format!(
                        "`relations` is {}, and it names relation types",
                        other.kind_name()
                    ),
                    span: relations.span,
                }),
            }
        }

        if let Some(anchors) = root.get("anchors") {
            match &anchors.value {
                Value::Map(map) => {
                    for entry in map {
                        match read_anchor(&entry.key.value, &entry.value.value, entry.key.span) {
                            Ok(anchor) => declarations.anchors.push(anchor),
                            Err(error) => errors.push(error),
                        }
                    }
                }
                other => errors.push(DeclarationError {
                    message: format!(
                        "`anchors` is {}, and it names anchor kinds",
                        other.kind_name()
                    ),
                    span: anchors.span,
                }),
            }
        }

        if errors.is_empty() {
            Ok(declarations)
        } else {
            Err(errors)
        }
    }

    /// Resolve a relation name as an author wrote it.
    ///
    /// A name matches a relation directly, or it matches the inverse a relation
    /// declares. Nothing else is a relation, and a front-matter key that
    /// reaches neither is reported against the document rather than guessed at.
    pub fn named(&self, name: &str) -> Option<Named<'_>> {
        if let Some(relation) = self.relations.iter().find(|r| r.name == name) {
            return Some(Named {
                relation,
                direction: Direction::AsDeclared,
            });
        }
        self.relations
            .iter()
            .find(|r| r.inverse.as_deref() == Some(name))
            .map(|relation| Named {
                relation,
                direction: Direction::Inverse,
            })
    }

    pub fn anchor(&self, name: &str) -> Option<&AnchorKind> {
        self.anchors.iter().find(|anchor| anchor.name == name)
    }
}

fn read_relation(name: &str, value: &Value, span: Span) -> Result<Relation, DeclarationError> {
    let map = value.as_map().ok_or_else(|| DeclarationError {
        message: format!(
            "relation `{name}` is {}, and a relation type is a mapping",
            value.kind_name()
        ),
        span,
    })?;

    let to = sequence(map, "to").ok_or_else(|| DeclarationError {
        message: format!(
            "relation `{name}` declares no `to`, so no target of it can resolve to anything"
        ),
        span,
    })?;

    let scalar = |key: &str| {
        map.get(key)
            .and_then(|value| value.value.as_scalar())
            .map(|scalar| scalar.text.clone())
    };

    Ok(Relation {
        name: name.to_string(),
        from: sequence(map, "from").unwrap_or_default(),
        to,
        family: scalar("family"),
        // What this relation declares about itself. [`Declarations::read`]
        // unions the families a core requirement marks onto it, because that
        // block is in reach there and not here.
        //
        // Read through the core schema and never off the text of the scalar,
        // for the reason [`headwater_resolve::core`] states where it reads the
        // same word: `True` and `TRUE` are the same declaration, and the quoted
        // string the meta-schema refuses is not one.
        lifecycle_sensitive: headwater_yaml::core_schema::flag(map, "lifecycle_sensitive")
            .unwrap_or(false),
        sets_target_state: map
            .get("on_target")
            .and_then(|value| value.value.as_map())
            .and_then(|on_target| on_target.get("set_state"))
            .and_then(|value| value.value.as_scalar())
            .map(|scalar| scalar.text.clone()),
        invalid_when: map
            .get("invalid_when")
            .and_then(|value| value.value.as_map())
            .and_then(|condition| condition.get("both"))
            .and_then(|value| value.value.as_map())
            .map(|both| {
                both.entries()
                    .iter()
                    .filter_map(|entry| {
                        entry
                            .value
                            .value
                            .as_scalar()
                            .map(|scalar| (entry.key.value.clone(), scalar.text.clone()))
                    })
                    .collect()
            })
            .unwrap_or_default(),
        nuclearity: scalar("nuclearity"),
        nucleus: scalar("nucleus"),
        evidence_at: scalar("evidence_at"),
        created_by: scalar("created_by"),
        attributes: map
            .get("attributes")
            .and_then(|value| value.value.as_map())
            .map(|block| {
                block
                    .entries()
                    .iter()
                    .map(|entry| entry.key.value.clone())
                    .collect()
            })
            .unwrap_or_default(),
        source_owned: map
            .get("attributes")
            .and_then(|value| value.value.as_map())
            .map(|block| {
                block
                    .entries()
                    .iter()
                    .filter(|entry| {
                        entry
                            .value
                            .value
                            .as_map()
                            .and_then(|declaration| declaration.get("owner"))
                            .and_then(|owner| owner.value.as_scalar())
                            .is_some_and(|owner| owner.text == "source")
                    })
                    .map(|entry| entry.key.value.clone())
                    .collect()
            })
            .unwrap_or_default(),
        inverse: map
            .get("inverse")
            .and_then(|value| value.value.as_scalar())
            .map(|scalar| scalar.text.clone()),
        reciprocal: match map
            .get("reciprocal")
            .and_then(|value| value.value.as_scalar())
            .map(|scalar| scalar.text.as_str())
        {
            None => Reciprocal::Absent,
            Some("required") => Reciprocal::Required,
            Some("symmetric") => Reciprocal::Symmetric,
            Some(other) => Reciprocal::Unknown(other.to_string()),
        },
        span,
    })
}

/// The relation families that a core requirement marks `lifecycle_sensitive`.
///
/// [`headwater_resolve::core::read`] is the reader, so the flag is parsed once
/// in the engine and the meaning of a `core.requires` entry is stated in one
/// place. A requirement shape that reader does not know carries no family, so
/// it marks nothing.
fn lifecycle_sensitive_families(root: &Mapping) -> Vec<String> {
    headwater_resolve::core::read(root)
        .into_iter()
        .filter_map(|requirement| match requirement.kind {
            headwater_resolve::core::Kind::RelationFamily {
                family,
                lifecycle_sensitive: true,
            } => Some(family),
            _ => None,
        })
        .collect()
}

fn read_anchor(name: &str, value: &Value, span: Span) -> Result<AnchorKind, DeclarationError> {
    let map = value.as_map().ok_or_else(|| DeclarationError {
        message: format!(
            "anchor kind `{name}` is {}, and an anchor kind is a mapping",
            value.kind_name()
        ),
        span,
    })?;

    // The taxonomy model (docs/spec/taxonomy-model.md) requires exactly one resolver per anchor kind, and the requirement
    // is about identity rather than about tidiness: the resolver is what
    // normalizes two spellings of one target into one node. An anchor kind with
    // no resolver has no identity, so it is refused here rather than carried.
    let resolver = map
        .get("resolver")
        .and_then(|value| value.value.as_scalar())
        .map(|scalar| scalar.text.clone())
        .ok_or_else(|| DeclarationError {
            message: format!(
                "anchor kind `{name}` names no `resolver`, so nothing owns its identity"
            ),
            span,
        })?;

    let pattern = map
        .get("pattern")
        .and_then(|value| value.value.as_scalar())
        .map(|scalar| scalar.text.clone());

    let scope = scope_entries(map);

    Ok(AnchorKind {
        name: name.to_string(),
        resolver,
        pattern,
        scope,
        span,
    })
}

/// The items of `scope`, each a pattern string or a mapping with a `pattern`,
/// and with a `reached_by` list and a `marker` where it names them.
///
/// A mapping with no `pattern` is no entry: the meta-schema refuses it before
/// a declaration is read, so nothing here has to name it.
fn scope_entries(map: &Mapping) -> Vec<ScopeEntry> {
    let Some(value) = map.get("scope") else {
        return Vec::new();
    };
    if let Some(scalar) = value.value.as_scalar() {
        return vec![ScopeEntry::pattern(&scalar.text)];
    }
    let Some(items) = value.value.as_seq() else {
        return Vec::new();
    };
    items
        .iter()
        .filter_map(|item| {
            if let Some(scalar) = item.value.as_scalar() {
                return Some(ScopeEntry::pattern(&scalar.text));
            }
            let entry = item.value.as_map()?;
            let pattern = entry.get("pattern")?.value.as_scalar()?.text.clone();
            Some(ScopeEntry {
                pattern,
                reached_by: sequence(entry, "reached_by").unwrap_or_default(),
                marker: entry
                    .get("marker")
                    .and_then(|node| node.value.as_scalar())
                    .map(|scalar| scalar.text.clone()),
            })
        })
        .collect()
}

/// A sequence of scalars, or a single scalar read as a sequence of one.
///
/// The scalar form is the same sugar the authored relation entry uses, and a
/// declaration that writes `to: evaluation` means the same thing as
/// `to: [evaluation]`.
fn sequence(map: &Mapping, key: &str) -> Option<Vec<String>> {
    let value = map.get(key)?;
    if let Some(scalar) = value.value.as_scalar() {
        return Some(vec![scalar.text.clone()]);
    }
    let items = value.value.as_seq()?;
    Some(
        items
            .iter()
            .filter_map(|item| item.value.as_scalar())
            .map(|scalar| scalar.text.clone())
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const SOURCE: &str = "\
relations:
  cites_evidence:
    family: evidence
    from: [design_spec, decision_register]
    to:   [evaluation]
    inverse: cited_by
    reciprocal: required
  governs:
    family: governance
    from: [design_spec]
    to:   [code_path]
anchors:
  code_path: {resolver: source-tree}
";

    fn read(source: &str) -> Result<Declarations, Vec<DeclarationError>> {
        let root = headwater_yaml::load(source).expect("the fixture loads");
        Declarations::read(root.value.as_map().expect("a mapping"))
    }

    #[test]
    fn a_relation_reads_with_its_endpoints_and_its_inverse() {
        let declarations = read(SOURCE).expect("reads");
        let cites = &declarations.relations[0];
        assert_eq!(cites.to, ["evaluation"]);
        assert_eq!(cites.inverse.as_deref(), Some("cited_by"));
        assert_eq!(
            declarations.anchor("code_path").unwrap().resolver,
            "source-tree"
        );
    }

    /// The generated reciprocity check reads this and nothing else, so a value
    /// outside the closed set may not read as `required` and may not vanish.
    #[test]
    fn the_reciprocal_declaration_reads_as_a_closed_set_with_a_home_for_the_rest() {
        let declarations = read(SOURCE).expect("reads");
        assert_eq!(declarations.relations[0].reciprocal, Reciprocal::Required);
        assert_eq!(declarations.relations[1].reciprocal, Reciprocal::Absent);

        let invented =
            read("relations:\n  r:\n    to: [x]\n    reciprocal: mutual\n").expect("reads");
        assert_eq!(
            invented.relations[0].reciprocal,
            Reciprocal::Unknown("mutual".into())
        );
    }

    /// A core requirement marks every relation of the family it names, and no
    /// relation of another family. A taxonomy that states no such requirement
    /// marks nothing through this reading, which is the arm that keeps the
    /// fixture trees of this engine silent.
    #[test]
    fn a_core_requirement_marks_the_relations_of_the_family_it_names() {
        let source = concat!(
            "relations:\n",
            "  supersedes: {family: succession, to: [d], on_target: {set_state: superseded}}\n",
            "  refines:    {family: derivation, to: [d]}\n",
            "core:\n",
            "  requires:\n",
            "    - relation_family: succession\n",
            "      lifecycle_sensitive: true\n",
        );
        let marked = read(source).expect("the declarations read");
        let flag = |declarations: &Declarations, name: &str| {
            declarations
                .named(name)
                .expect("declared")
                .relation
                .lifecycle_sensitive
        };
        assert!(flag(&marked, "supersedes"));
        assert!(!flag(&marked, "refines"));
        assert_eq!(
            marked.relations[0].sets_target_state.as_deref(),
            Some("superseded")
        );
        assert_eq!(marked.relations[1].sets_target_state, None);
        assert!(marked.relations.iter().all(|r| r.invalid_when.is_empty()));

        // The same relations, with the requirement stating nothing about the
        // lifecycle. Nothing is sensitive, and the inverse name reads the same
        // flag as the name it inverts.
        let quiet = read(&source.replace("      lifecycle_sensitive: true\n", "")).expect("reads");
        assert!(!flag(&quiet, "supersedes"));

        // And with no `core` block at all.
        let none = read(SOURCE).expect("reads");
        assert!(none.relations.iter().all(|r| !r.lifecycle_sensitive));
    }

    /// `invalid_when.both` reads as its `(facet, value)` pairs in declaration
    /// order, and a relation that declares no condition reads as none.
    #[test]
    fn invalid_when_reads_every_pair_of_its_both_condition() {
        let source = concat!(
            "relations:\n",
            "  conflicts_with: {to: [d], invalid_when: {both: {status: current, lifecycle: live}}}\n",
            "  constrains:     {to: [d]}\n",
        );
        let read = read(source).expect("the declarations read");
        assert_eq!(
            read.relations[0].invalid_when,
            vec![
                ("status".to_string(), "current".to_string()),
                ("lifecycle".to_string(), "live".to_string()),
            ]
        );
        assert!(read.relations[1].invalid_when.is_empty());
    }

    /// A relation declares the word for itself, and the two readings union.
    ///
    /// HW-DR-0065 rules the union: the member on a relation marks that relation
    /// and asserts nothing about its family, and a core requirement marks every
    /// relation of the family it names. A reader that assigned the family join
    /// over the relation body loses the first arm, and a reader that stopped at
    /// the body loses the second.
    #[test]
    fn a_relation_declares_the_word_for_itself_and_the_two_readings_union() {
        let source = concat!(
            "relations:\n",
            "  supersedes: {family: succession, to: [d]}\n",
            "  cites:      {family: evidence, to: [d], lifecycle_sensitive: true}\n",
            "  mentions:   {family: association, to: [d]}\n",
            "  quiet:      {family: evidence, to: [d], lifecycle_sensitive: false}\n",
            "core:\n",
            "  requires:\n",
            "    - relation_family: succession\n",
            "      lifecycle_sensitive: true\n",
        );
        let read = read(source).expect("the declarations read");
        let flag = |name: &str| {
            read.named(name)
                .expect("declared")
                .relation
                .lifecycle_sensitive
        };
        // The family requirement marks its own, and the declaration marks its
        // own, and neither reaches a relation that neither names.
        assert!(flag("supersedes"), "the family requirement was lost");
        assert!(flag("cites"), "the relation's own declaration was lost");
        assert!(!flag("mentions"), "an unmarked relation was marked");
        assert!(!flag("quiet"), "an explicit false was read as true");
    }

    #[test]
    fn an_inverse_name_resolves_to_the_relation_that_declares_it() {
        let declarations = read(SOURCE).expect("reads");
        let named = declarations.named("cited_by").expect("an inverse half");
        assert_eq!(named.relation.name, "cites_evidence");
        assert_eq!(named.direction, Direction::Inverse);
        assert_eq!(
            declarations.named("cites_evidence").unwrap().direction,
            Direction::AsDeclared
        );
        assert!(declarations.named("invented").is_none());
    }

    #[test]
    fn a_relation_with_no_target_set_is_refused_at_its_own_line() {
        let errors = read("relations:\n  broken:\n    from: [decision]\n").expect_err("refused");
        assert_eq!(errors[0].span.start.line, 2);
        assert!(
            errors[0].to_string().contains("declares no `to`"),
            "{}",
            errors[0]
        );
    }

    #[test]
    fn an_anchor_kind_with_no_resolver_has_no_identity_and_is_refused() {
        let errors = read("anchors:\n  code_path: {}\n").expect_err("refused");
        assert!(
            errors[0].to_string().contains("names no `resolver`"),
            "{}",
            errors[0]
        );
    }

    /// [The taxonomy model](../../../../docs/spec/taxonomy-model.md)'s four clauses, one per relation, and the fourth is the one that
    /// has to stay silent. A declaration that carried a reading order for
    /// `is_alternative_to` would misstate what the relation asserts.
    #[test]
    fn reading_precedence_is_derived_from_the_family_and_the_nucleus() {
        let declarations = read(
            "relations:\n  \
             supersedes: {family: succession, to: [d], inverse: superseded_by}\n  \
             governs: {family: governance, to: [d]}\n  \
             refines: {family: derivation, to: [d], nuclearity: nucleus-satellite, nucleus: to}\n  \
             contains: {family: composition, to: [d], nucleus: from}\n  \
             is_alternative_to: {family: association, to: [d]}\n  \
             traces_to: {family: evidence, to: [d]}\n",
        )
        .expect("the declarations read");
        let governs = |name: &str| {
            declarations
                .named(name)
                .expect("declared")
                .relation
                .governs()
        };
        assert_eq!(governs("supersedes"), Governs::Source, "the successor");
        assert_eq!(governs("governs"), Governs::Source, "the constraint");
        assert_eq!(governs("refines"), Governs::Target, "the nucleus");
        assert_eq!(governs("contains"), Governs::Source, "the nucleus");
        assert_eq!(governs("is_alternative_to"), Governs::Neither);
        assert_eq!(governs("traces_to"), Governs::Neither);
    }

    /// A family this engine does not know derives no order, rather than the
    /// order of whichever clause the match arm happened to reach.
    #[test]
    fn a_family_outside_the_six_derives_no_reading_order() {
        let declarations =
            read("relations:\n  invented: {family: astrology, to: [d]}\n").expect("it reads");
        assert_eq!(declarations.relations[0].governs(), Governs::Neither);
    }
}
