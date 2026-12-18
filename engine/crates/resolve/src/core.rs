// SPDX-License-Identifier: Apache-2.0
//! The immutable core, checked on the result and never on an operation.
//!
//! [The taxonomy model](../../../../docs/spec/taxonomy-model.md#the-immutable-core):
//! "Core satisfaction is checked **after** overlay resolution, against the
//! resolved taxonomy. The check does not forbid particular operations. An
//! overlay is rejected when the *result* fails to satisfy a core requirement.
//! The error names the requirement and the operation that removed its last
//! satisfier."
//!
//! Both halves of that sentence are load-bearing in opposite directions. The
//! check reads the result, so an overlay may rename every shelf, relocate every
//! directory and replace the whole state vocabulary and still pass. The message
//! reads the operations, because an author who is told only that the result
//! fails has to find which of thirty lines did it.
//!
//! # The core is semantic, so a satisfier is a role and never a name
//!
//! [The taxonomy model](../../../../docs/spec/taxonomy-model.md): "It constrains *roles and purposes*, never names or paths." So a
//! `facet_role` requirement is satisfied by whichever facet carries the role,
//! whatever it is called, and a `purpose` requirement is satisfied by whichever
//! concrete kind serves it, through inheritance if that is how the kind gets
//! it. [The taxonomy model](../../../../docs/spec/taxonomy-model.md)'s own worked overlay renames every lifecycle state and stays
//! conformant, and only dropping the `terminal-retained` role would fail.
//!
//! # `lifecycle_sensitive` is read from either of two declarations
//!
//! The base writes `relation_family: succession` with `lifecycle_sensitive:
//! true`. [The taxonomy model](../../../../docs/spec/taxonomy-model.md) states the requirement in prose — "lineage remains
//! expressible and lifecycle-sensitive" — and names no field. A relation of
//! the family satisfies it when it declares `lifecycle_sensitive: true` itself,
//! or when it declares `on_target: {set_state: ...}`.
//!
//! The declared member is the word the requirement uses, and it is the only
//! reading that a relation which writes no state can meet: an `evidence`
//! family whose ends have a lifecycle is one. The `on_target` reading stays
//! because a relation that writes a state onto its target is
//! lifecycle-sensitive by construction, and because a taxonomy pinned to
//! headwater-standard 4.4.2 or earlier declares `supersedes` with `on_target`
//! and no member. Dropping it would refuse a published package that did not
//! change. A relation family whose members declare neither is expressible
//! lineage that no lifecycle follows, which is the case the requirement
//! exists to refuse.

/// Whether a role on a state value names a terminal state.
///
/// [The taxonomy model](../../../../docs/spec/taxonomy-model.md#the-immutable-core)
/// writes the role as `terminal-retained`, and the hyphen carries what happens
/// to the document rather than whether the state ends the machine. So the
/// prefix is the reading and the suffix is a taxonomy's business.
///
/// It reads a prefix and the meta-schema closes the set. `vocabulary_value.role`
/// admits `initial`, `live` and `terminal-retained` and no fourth value, so no
/// second terminal role reaches this function through a resolved taxonomy, and
/// a role that begins `terminal` without the hyphen does not either. That set
/// is one of the eight that
/// [HW-OBL-0049](../../../../docs/obligations/0049-the-meta-schema-closes-eight-value-sets-that-nothing-states.md)
/// records as closed on a guess. The prefix is what this reads if the set
/// opens, and today it is one value.
///
/// One function, because three components ask the question: `lifecycle
/// soundness` asks it of a declaration, [`satisfiers`] states it in prose as
/// the role a conformant overlay may not drop, and the check layer asks it of
/// the state a document stands in.
pub fn role_is_terminal(role: &str) -> bool {
    role.starts_with("terminal")
}

use crate::error::{ResolveError, ResolveErrorKind};
use crate::merge;
use crate::operation::{OpKind, Operation};
use headwater_yaml::{Mapping, Value};

/// One entry of `core.requires`.
#[derive(Clone, Debug)]
pub struct Requirement {
    /// The requirement as the package wrote it, for the message.
    pub text: String,
    pub kind: Kind,
}

#[derive(Clone, Debug)]
pub enum Kind {
    FacetRole(String),
    Purpose(String),
    RelationFamily {
        family: String,
        lifecycle_sensitive: bool,
    },
    IdentifierScheme(String),
    /// A requirement shape this engine does not know. It is carried rather than
    /// dropped, because a core requirement that silently does not run is the
    /// silent pass the core exists to prevent.
    Unknown,
}

/// Read `core.requires` out of a taxonomy.
pub fn read(tree: &Mapping) -> Vec<Requirement> {
    let Some(items) = merge::lookup(tree, &["core".into(), "requires".into()])
        .and_then(|node| node.value.as_seq())
    else {
        return Vec::new();
    };
    items
        .iter()
        .filter_map(|item| item.value.as_map())
        .map(|entry| {
            let field = |name: &str| {
                entry
                    .get(name)
                    .and_then(|value| value.value.as_scalar())
                    .map(|scalar| scalar.text.clone())
            };
            // A boolean is read through the core schema and never off the
            // text of the scalar. The meta-schema declares this member
            // `boolean` and validates it with the same function, so `True` and
            // `TRUE` arrive here as declarations that already passed
            // validation. A comparison against the literal `"true"` read both
            // of them as false, which turns a stated requirement into an
            // unstated one, and it read the quoted string `"true"` — which the
            // meta-schema refuses — as the boolean.
            let flag = |name: &str| headwater_yaml::core_schema::flag(entry, name).unwrap_or(false);
            let kind = if let Some(role) = field("facet_role") {
                Kind::FacetRole(role)
            } else if let Some(purpose) = field("purpose") {
                Kind::Purpose(purpose)
            } else if let Some(family) = field("relation_family") {
                Kind::RelationFamily {
                    family,
                    lifecycle_sensitive: flag("lifecycle_sensitive"),
                }
            } else if let Some(scheme) = field("identifier_scheme") {
                Kind::IdentifierScheme(scheme)
            } else {
                Kind::Unknown
            };
            Requirement {
                text: describe(entry),
                kind,
            }
        })
        .collect()
}

/// Every node that satisfies a requirement, by path.
///
/// The paths are what the message needs. A requirement that fails on the result
/// and held in the base lost a specific declaration, and the operation to blame
/// is the one whose address covers it.
pub fn satisfiers(tree: &Mapping, requirement: &Requirement) -> Vec<Vec<String>> {
    match &requirement.kind {
        Kind::FacetRole(role) => named_with(tree, "facets", |body| {
            scalar(body, "role").as_deref() == Some(role.as_str())
        }),
        Kind::Purpose(purpose) => {
            let declared = merge::lookup(tree, &["purposes".into(), purpose.clone()]).is_some();
            if !declared {
                return Vec::new();
            }
            let mut found = vec![vec!["purposes".to_string(), purpose.clone()]];
            // `abstract` is a declared boolean and it is read through the
            // core schema, never off the text of the scalar. The text
            // comparison this replaces read `True` and `TRUE` as false, which
            // let an abstract kind stand as a concrete satisfier: a purpose
            // that no document can ever answer would have been reported as
            // answered, and nothing else here would have said so.
            found.extend(named_with(tree, "kinds", |body| {
                !headwater_yaml::core_schema::flag(body, "abstract").unwrap_or(false)
                    && serves(tree, body) == Some(purpose.clone())
            }));
            // A purpose that no concrete kind serves is not served at all, and
            // the declaration on its own is not a satisfier.
            if found.len() == 1 {
                return Vec::new();
            }
            found
        }
        Kind::RelationFamily {
            family,
            lifecycle_sensitive,
        } => named_with(tree, "relations", |body| {
            scalar(body, "family").as_deref() == Some(family.as_str())
                && (!lifecycle_sensitive || is_lifecycle_sensitive(body))
        }),
        Kind::IdentifierScheme(scheme) => {
            match merge::lookup(tree, &["identifier_schemes".into(), scheme.clone()]) {
                Some(_) => vec![vec!["identifier_schemes".to_string(), scheme.clone()]],
                None => Vec::new(),
            }
        }
        Kind::Unknown => Vec::new(),
    }
}

/// Whether a relation's declaration marks it lifecycle-sensitive.
///
/// Either reading marks it, as
/// [HW-DR-0065](../../../../docs/decisions/0065-a-relation-declares-lifecycle-sensitive-for-itself-and-a-core-requirement-demands-it-of-a-family.md)
/// decides: the declared `lifecycle_sensitive` member, read through the core
/// schema as `read_relation` in the graph crate reads it, or an `on_target`
/// that writes a state. The `core.requires` flag is not a third reading,
/// because a requirement that satisfied itself would refuse nothing.
fn is_lifecycle_sensitive(body: &Mapping) -> bool {
    headwater_yaml::core_schema::flag(body, "lifecycle_sensitive").unwrap_or(false)
        || body
            .get("on_target")
            .and_then(|node| node.value.as_map())
            .and_then(|node| node.get("set_state"))
            .is_some()
}

/// What the refusal of an unsatisfied `facet_role: freshness` adds after the
/// sentence that requires the window: the long window for a team with no
/// review cycle.
const FRESHNESS_REMEDY: &str = "Keep a facet in the freshness role. A team with no review cycle \
                                sets a long `stale_after_days` on it, such as 3650";

/// Check the core on the result, and blame the operation that emptied it.
pub fn check(
    base: &Mapping,
    resolved: &Mapping,
    operations: &[Operation],
    sources: &[String],
) -> Vec<ResolveError> {
    let mut out = Vec::new();
    for requirement in read(resolved) {
        if !satisfiers(resolved, &requirement).is_empty() {
            continue;
        }
        let before = satisfiers(base, &requirement);
        let blame = before
            .iter()
            .find_map(|lost| culprit(operations, sources, lost));
        let hint = match &requirement.kind {
            Kind::FacetRole(role) if role == "freshness" => Some(format!(
                "{}. {FRESHNESS_REMEDY}",
                crate::rules::WINDOW_REQUIRED
            )),
            _ => None,
        };
        out.push(ResolveError::new(
            ResolveErrorKind::CoreUnsatisfied {
                requirement: requirement.text.clone(),
                blame,
                hint,
            },
            "",
            "core.requires",
            headwater_yaml::Span::default(),
        ));
    }
    out
}

/// The operation that covers a lost satisfier, deletions first.
fn culprit(operations: &[Operation], sources: &[String], lost: &[String]) -> Option<String> {
    let covers = |operation: &&Operation| {
        let address = operation.address.segments();
        lost.starts_with(address) || address.starts_with(lost)
    };
    let name =
        |operation: &Operation| format!("`{}` in {}", operation.at(), sources[operation.source]);
    operations
        .iter()
        .filter(covers)
        .find(|operation| operation.kind == OpKind::Remove)
        .or_else(|| operations.iter().rfind(covers))
        .map(name)
}

/// The purpose a kind serves, its own or the one it inherits.
fn serves(tree: &Mapping, body: &Mapping) -> Option<String> {
    let mut body = body.clone();
    // The chain terminates because it is bounded by the number of kinds, and a
    // cycle in `is_a` is `taxonomy validate`'s finding rather than a hang here.
    for _ in 0..64 {
        if let Some(purpose) = scalar(&body, "purpose") {
            return Some(purpose);
        }
        let parent = scalar(&body, "is_a")?;
        body = merge::lookup(tree, &["kinds".into(), parent])?
            .value
            .as_map()?
            .clone();
    }
    None
}

/// The names in `block` whose body satisfies a test, as paths.
fn named_with(tree: &Mapping, block: &str, test: impl Fn(&Mapping) -> bool) -> Vec<Vec<String>> {
    let Some(map) = merge::lookup(tree, &[block.to_string()]).and_then(|node| node.value.as_map())
    else {
        return Vec::new();
    };
    map.iter()
        .filter(|entry| entry.value.value.as_map().is_some_and(&test))
        .map(|entry| vec![block.to_string(), entry.key.value.clone()])
        .collect()
}

fn scalar(map: &Mapping, key: &str) -> Option<String> {
    map.get(key)
        .and_then(|node| node.value.as_scalar())
        .map(|scalar| scalar.text.clone())
}

/// A requirement written back the way the package wrote it.
fn describe(entry: &Mapping) -> String {
    entry
        .iter()
        .map(|item| match &item.value.value {
            Value::Scalar(scalar) => format!("{}: {}", item.key.value, scalar.text),
            other => format!("{}: {}", item.key.value, other.kind_name()),
        })
        .collect::<Vec<_>>()
        .join(", ")
}

#[cfg(test)]
mod tests {
    use super::*;

    const BASE: &str = "\
purposes:
  rationale: {intent: why}
facets:
  status: {role: state}
kinds:
  governed_document: {abstract: true}
  decision: {is_a: governed_document, purpose: rationale}
relations:
  supersedes: {family: succession, on_target: {set_state: superseded}}
core:
  requires:
    - facet_role: state
    - purpose: rationale
    - relation_family: succession
      lifecycle_sensitive: true
";

    fn tree(source: &str) -> Mapping {
        headwater_yaml::load(source)
            .expect("the fixture loads")
            .value
            .as_map()
            .expect("a mapping")
            .clone()
    }

    #[test]
    fn the_base_satisfies_its_own_core() {
        let base = tree(BASE);
        assert!(check(&base, &base, &[], &[]).is_empty());
    }

    /// The whole point of a semantic core: rename everything, keep the roles.
    #[test]
    fn a_renamed_facet_that_keeps_the_role_still_satisfies_the_core() {
        let base = tree(BASE);
        let renamed = tree(&BASE.replace("  status: {role: state}", "  phase: {role: state}"));
        assert!(check(&base, &renamed, &[], &[]).is_empty());
    }

    #[test]
    fn a_purpose_that_only_an_abstract_kind_serves_is_not_served() {
        let base = tree(BASE);
        let abstracted = tree(&BASE.replace(
            "  decision: {is_a: governed_document, purpose: rationale}",
            "  decision: {is_a: governed_document}",
        ));
        let found = check(&base, &abstracted, &[], &[]);
        assert_eq!(found.len(), 1);
        assert!(found[0].to_string().contains("purpose: rationale"));
    }

    #[test]
    fn a_succession_relation_that_touches_no_state_does_not_satisfy_the_core() {
        let base = tree(BASE);
        let inert = tree(&BASE.replace(
            "  supersedes: {family: succession, on_target: {set_state: superseded}}",
            "  supersedes: {family: succession}",
        ));
        assert_eq!(check(&base, &inert, &[], &[]).len(), 1);
    }

    /// A taxonomy whose `evidence` family must be lifecycle-sensitive, with
    /// `cites` spelled `{cites}` so each case writes its own relation. It is
    /// its own string rather than an edit of `BASE`, because the boolean case
    /// below rewrites every `lifecycle_sensitive: true` in `BASE`.
    fn evidence(cites: &str) -> String {
        format!(
            "\
purposes:
  rationale: {{intent: why}}
facets:
  status: {{role: state}}
kinds:
  decision: {{purpose: rationale}}
relations:
  supersedes: {{family: succession, on_target: {{set_state: superseded}}}}
  cites: {cites}
core:
  requires:
    - facet_role: state
    - purpose: rationale
    - relation_family: succession
      lifecycle_sensitive: true
    - relation_family: evidence
      lifecycle_sensitive: true
"
        )
    }

    /// HW-DR-0065: a relation is lifecycle-sensitive when either reading marks
    /// it. A citation writes no state onto what it cites, so before the member
    /// was read no relation of an evidence family could satisfy a requirement
    /// that it be lifecycle-sensitive.
    #[test]
    fn an_evidence_family_requirement_is_satisfied_by_a_relation_that_declares_the_word_and_writes_no_state(
    ) {
        let taxonomy = tree(&evidence("{family: evidence, lifecycle_sensitive: true}"));
        assert!(check(&taxonomy, &taxonomy, &[], &[]).is_empty());
    }

    /// The requirement is not vacuous: without the member, and with no
    /// `on_target`, nothing satisfies it.
    #[test]
    fn an_evidence_relation_that_declares_neither_reading_does_not_satisfy_the_core() {
        let taxonomy = tree(&evidence("{family: evidence}"));
        let found = check(&taxonomy, &taxonomy, &[], &[]);
        assert_eq!(found.len(), 1);
        assert!(found[0].to_string().contains("relation_family: evidence"));
    }

    /// The member is a boolean read through the core schema, as
    /// `read_relation` reads it, and never as its text.
    #[test]
    fn the_declared_member_is_read_as_the_core_schema_resolves_it() {
        for spelling in ["true", "True", "TRUE"] {
            let taxonomy = tree(&evidence(&format!(
                "{{family: evidence, lifecycle_sensitive: {spelling}}}"
            )));
            assert!(
                check(&taxonomy, &taxonomy, &[], &[]).is_empty(),
                "`lifecycle_sensitive: {spelling}` marks the relation"
            );
        }
        for spelling in ["\"true\"", "false"] {
            let taxonomy = tree(&evidence(&format!(
                "{{family: evidence, lifecycle_sensitive: {spelling}}}"
            )));
            assert_eq!(
                check(&taxonomy, &taxonomy, &[], &[]).len(),
                1,
                "`lifecycle_sensitive: {spelling}` does not mark the relation"
            );
        }
    }

    /// `True` is the boolean the core schema resolves, so a requirement that
    /// spells it that way is the same requirement. The reading here was a
    /// comparison against the text `true`, which read the two other spellings
    /// of the boolean as false and so stopped asking for the thing the
    /// requirement asks for. The failure is silent by construction: a weaker
    /// requirement is satisfied by more taxonomies, not by fewer.
    #[test]
    fn a_boolean_is_read_as_the_core_schema_resolves_it_and_never_as_its_text() {
        let base = tree(BASE);
        for spelling in ["true", "True", "TRUE"] {
            let stated = BASE.replace(
                "lifecycle_sensitive: true",
                &format!("lifecycle_sensitive: {spelling}"),
            );
            let inert = tree(&stated.replace(
                "  supersedes: {family: succession, on_target: {set_state: superseded}}",
                "  supersedes: {family: succession}",
            ));
            assert_eq!(
                check(&base, &inert, &[], &[]).len(),
                1,
                "`lifecycle_sensitive: {spelling}` states the requirement"
            );
        }
        // The quoted form is a string and the meta-schema refuses it, so it
        // states no requirement here either.
        let quoted = tree(
            &BASE
                .replace("lifecycle_sensitive: true", "lifecycle_sensitive: \"true\"")
                .replace(
                    "  supersedes: {family: succession, on_target: {set_state: superseded}}",
                    "  supersedes: {family: succession}",
                ),
        );
        assert!(check(&base, &quoted, &[], &[]).is_empty());
    }

    /// The other direction of the same defect, and the silent one.
    ///
    /// A purpose is satisfied by a concrete kind that serves it, and an
    /// abstract kind is filtered out because no document is ever one. The
    /// reading here compared the text of the scalar, so `abstract: True` made
    /// the abstract kind count as a concrete satisfier and a purpose that no
    /// document can answer resolved clean. Nothing downstream reports that: a
    /// satisfied core requirement produces no message at all.
    #[test]
    fn an_abstract_kind_satisfies_no_purpose_whatever_the_boolean_is_spelled() {
        let base = tree(BASE);
        for spelling in ["true", "True", "TRUE"] {
            // The only kind left that serves `rationale` is the abstract one.
            let stated = BASE.replace(
                "  governed_document: {abstract: true}\n",
                &format!("  governed_document: {{abstract: {spelling}, purpose: rationale}}\n"),
            );
            // and the concrete kind that also serves it is gone.
            let stated = stated.replace(
                "  decision: {is_a: governed_document, purpose: rationale}\n",
                "",
            );
            let after = tree(&stated);
            let found = check(&base, &after, &[], &[]);
            assert_eq!(
                found.len(),
                1,
                "`abstract: {spelling}` keeps the kind out of the satisfiers of `rationale`, \
                 and instead: {}",
                crate::render_errors(&found)
            );
            assert!(found[0].to_string().contains("purpose: rationale"));
        }
    }

    #[test]
    fn the_message_names_the_operation_that_removed_the_last_satisfier() {
        let base = tree(BASE);
        let after = tree(&BASE.replace("  status: {role: state}\n", ""));
        let root = headwater_yaml::load("remove:\n  - facets.status\n").expect("loads");
        let operations = crate::operation::read(0, "overlay", &root).expect("operations");
        let found = check(&base, &after, &operations, &["overlay.yml".to_string()]);
        assert_eq!(found.len(), 1);
        assert!(
            found[0]
                .to_string()
                .contains("`remove.facets.status` in overlay.yml removed its last satisfier"),
            "{}",
            found[0]
        );
        assert!(
            !found[0].to_string().contains("freshness window"),
            "only the freshness requirement names the window: {}",
            found[0]
        );
    }

    /// The freshness requirement, and no other, cites the sentence that
    /// requires a window and names the long window.
    #[test]
    fn an_unsatisfied_freshness_requirement_names_the_window_and_the_remedy() {
        let source = BASE.replace(
            "    - facet_role: state\n",
            "    - facet_role: state\n    - facet_role: freshness\n",
        );
        let base = tree(&source.replace(
            "  status: {role: state}\n",
            "  status: {role: state}\n  checked: {role: freshness}\n",
        ));
        let after = tree(&source);
        let found = check(&base, &after, &[], &[]);
        assert_eq!(found.len(), 1, "{}", crate::render_errors(&found));
        let message = found[0].to_string();
        assert!(
            message
                .starts_with("the core requires facet_role: freshness, and nothing satisfies it. "),
            "{message}"
        );
        assert!(message.contains(crate::rules::WINDOW_REQUIRED), "{message}");
        assert!(
            message.contains("sets a long `stale_after_days`"),
            "{message}"
        );
    }
}
