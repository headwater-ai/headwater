// SPDX-License-Identifier: Apache-2.0
//! A Graph-origin check at corpus grain: a document whose prose names another
//! document's identifier and declares no relation to it is offered the
//! relations the taxonomy declares for the pair (#1977), except a relation of
//! the `succession` family (#2049).
//!
//! # The edge the author meant
//!
//! "This follows from HW-DR-0089" in the body of an obligation is a citation a
//! reader follows, and it is not an edge: [the conceptual model](../../../../docs/spec/conceptual-model.md) says no syntax promotes prose
//! into a relation. When the front matter declares no `traces_to`, the graph
//! never learns that the obligation rests on the decision, and nothing that
//! reads the graph sees it. The phase B forensics of #1881 found three of four
//! `add_document` failures were this. A rule cannot tell which relation the
//! author meant, or whether the mention was an aside. It can tell the author
//! that the taxonomy offers one, which is what Q4's advisory check on prose
//! links promised (see [`headwater_graph::links`]).
//!
//! # This rule computes nothing it does not have to
//!
//! [`headwater_graph::mentions::bind`] reads the author's own prose, finds each
//! token that is exactly an identifier of another document, and keeps the
//! first mention of each pair with the kinds of both ends. This rule reads
//! that list, the edges and the relation declarations, and nothing else.
//!
//! # When it is silent
//!
//! - **An edge joins the pair**, in either direction and on either half: the
//!   source wrote it, or the named document wrote it, or either wrote the
//!   inverse. An edge whose target did not bind still names the identifier as
//!   written, and it silences the pair too, because its defect is
//!   `relation.target.unresolved`'s news. A missing reciprocal half is
//!   `relation.reciprocity.missing`'s, and not this rule's.
//! - **No relation admits the pair.** A candidate is a relation whose `from`
//!   admits the source's kind and whose `to` admits the named document's kind,
//!   through the `is_a` chain as [`crate::endpoint`] reads it, in the forward
//!   direction only. With no candidate there is nothing to offer.
//!   [HW-OBL-0055](../../../../docs/obligations/0055-the-tradition-has-no-relation-for-the-link-that-this-corpus.md)
//!   records that the tradition has no relation for this corpus's most common
//!   citation, one specification part naming another. A taxonomy that declares
//!   none for a pair gets no note on it.
//! - **Only a relation of the `succession` family admits the pair.** The offer
//!   leaves out every relation whose declared `family` is `succession`, and a
//!   pair with nothing else to offer gets no note. To replace a document is a
//!   deliberate act, and a prose mention is never evidence of one, so an offer
//!   that named a replacement relation, and an example remedy that declared
//!   one, pointed the author at the wrong edge (owner ruling on #2049,
//!   2026-12-07). The rule reads the family that each relation declares in its
//!   own taxonomy and keeps no list of relation names. A relation that
//!   declares no family is kept, because without a declaration nothing calls
//!   it a replacement. A taxonomy whose `traces_to` admits every governed
//!   document at both ends, as `headwater/standard` does, still offers it for
//!   every typed pair, and the note names it so that the author can see how
//!   little the offer says.
//! - **Either end has no kind.** A kind is what a relation's ends are made of.
//! - **The source is generated.** `headwater generate` writes its prose and its
//!   front matter, so nobody can declare the relation in it, and the remedy
//!   this rule names would be overwritten by the next run.
//!
//! A `relations:` block that names a relation the taxonomy does not declare
//! makes no edge, so a misspelled `trace_to` leaves the pair unjoined and
//! this note stands beside the error that names the misspelling.
//!
//! # Why the corpus grain
//!
//! [`crate::link_identifier`]'s argument: the verdict depends on the named
//! document's identifier and kind and on an edge the named document can
//! write, and none of those is a byte of the citing document. A
//! document-scoped key would keep a pass that a renumbering or an inverse
//! half removed elsewhere made false.
//!
//! # Severity, and why there is no patch
//!
//! Info. Whether a mention is a dependency is a judgment only the author can
//! make, so the control is permanently advisory, and on this repository's own
//! corpus the population is large enough that a warning would bury the rest
//! of the report. No patch, because which relation is meant, if any, is the
//! author's call.

use crate::finding::{Finding, Severity};
use crate::instance::Outcome;
use crate::scope::{CorpusCheck, CorpusView};
use crate::shape::Shape;
use headwater_graph::declarations::Relation;
use headwater_graph::edges::{Edge, Target};
use headwater_graph::mentions::Mention;
use headwater_graph::Declarations;
use std::collections::HashSet;

pub const RULE: &str = "relation.mention.undeclared";

/// [`crate::link_path`]'s `NO_LINKS`, for the mentions.
const NO_MENTIONS: &str = "the view carries no bound prose mentions for this corpus";

/// The view carried the mentions and not the edges, which the scope never
/// does. Recorded rather than read as "no edge", because that reading would
/// report every mention of the corpus.
const NO_EDGES: &str = "the view carries no edges for this corpus";

/// The family whose edges record that one document replaces or revises
/// another. One of the six that [the taxonomy model](../../../../docs/spec/taxonomy-model.md)
/// names, read as written. A relation of this family is never offered for a
/// mention (#2049).
const SUCCESSION: &str = "succession";

/// The check, generated from the relation declarations and the kind hierarchy.
pub struct Mentioned<'a> {
    /// The relations that declare both endpoint sets, in declaration order,
    /// on [`crate::endpoint::Endpoints`]'s terms, except each relation of the
    /// `succession` family. A relation that declares no family is kept.
    declared: Vec<&'a Relation>,
    shape: &'a Shape,
}

impl<'a> Mentioned<'a> {
    pub fn over(declarations: &'a Declarations, shape: &'a Shape) -> Self {
        Mentioned {
            declared: declarations
                .relations
                .iter()
                .filter(|relation| !relation.from.is_empty() && !relation.to.is_empty())
                .filter(|relation| relation.family.as_deref() != Some(SUCCESSION))
                .collect(),
            shape,
        }
    }

    fn admits(&self, permitted: &[String], kind: &str) -> bool {
        permitted
            .iter()
            .any(|allowed| self.shape.descends_from(kind, allowed))
    }

    /// The relations the source could declare toward the named document, in
    /// declaration order, with no relation of the `succession` family.
    fn candidates(&self, mention: &Mention) -> Vec<&'a str> {
        let (Some(from), Some(to)) = (&mention.source_kind, &mention.named_kind) else {
            return Vec::new();
        };
        self.declared
            .iter()
            .filter(|relation| self.admits(&relation.from, from) && self.admits(&relation.to, to))
            .map(|relation| relation.name.as_str())
            .collect()
    }
}

impl CorpusCheck for Mentioned<'_> {
    const RULE: &'static str = self::RULE;
    /// Edition 2 offers no relation of the `succession` family (#2049).
    /// Edition 1 offered every relation that admits the pair.
    /// Edition 3 reads as a mention only an `id` that a scheme covers, so a
    /// word such as `catalog` that another tool wrote as an `id` is not one
    /// ([HW-DR-0166](../../../../docs/decisions/0166-an-id-value-is-a-claimed-identifier-only-where-a-scheme-covers-it.md)).
    ///
    /// **Edition four, on 2026-12-28 ([#2817](https://github.com/headwater-ai/headwater/issues/2817)).**
    /// The body scan reads a footnote as text, so a marker is not a link and a link inside a footnote is one.
    /// The document, the lock and the rule are all unchanged, so a warm cache from the previous engine would serve the old verdict.
    /// No recorded corpus of `tests/editions.rs` holds a footnote, so this number alone holds the change (HW-OBL-0074).
    ///
    /// Edition five reads no blank `id` as a name. A document with `id: null`
    /// made each `null` in prose a mention of it (#2862).
    ///
    /// Raise the rule version when a rule's behavior changes.
    const VERSION: u32 = 5;
    const NEEDS_MENTIONS: bool = true;
    const NEEDS_GRAPH: bool = true;

    fn evaluate(&self, view: &CorpusView<'_>) -> Outcome {
        let Some(mentions) = view.mentions() else {
            return Outcome::Skipped(NO_MENTIONS.to_string());
        };
        let Some(edges) = view.edges() else {
            return Outcome::Skipped(NO_EDGES.to_string());
        };
        let joined = joined(edges);
        // A generated document's prose is the generator's, so its author has
        // no front matter to declare a relation in.
        let generated: HashSet<&str> = view
            .generated()
            .unwrap_or_default()
            .iter()
            .map(|document| document.path)
            .collect();
        Outcome::failed(
            mentions
                .iter()
                .filter(|mention| !generated.contains(mention.source_path.as_str()))
                .filter(|mention| !joined.contains(&pair(&mention.source_id, &mention.named)))
                .filter_map(|mention| finding(mention, &self.candidates(mention)))
                .collect(),
        )
    }
}

/// An unordered pair of identifiers, so that an edge in either direction is
/// one key.
fn pair<'a>(a: &'a str, b: &'a str) -> (&'a str, &'a str) {
    if a <= b {
        (a, b)
    } else {
        (b, a)
    }
}

/// Every pair of identifiers some edge joins: the document that wrote it and
/// each identifier its target names, as bound and as written.
fn joined(edges: &[Edge]) -> HashSet<(&str, &str)> {
    let mut out = HashSet::new();
    for edge in edges {
        let source = edge.source.id.as_str();
        if let Target::Document { id, .. } = &edge.target {
            out.insert(pair(source, id));
        }
        for written in &edge.raw_targets {
            out.insert(pair(source, written.trim()));
        }
    }
    out
}

/// One note for a mention the graph holds no edge for, when the taxonomy
/// offers at least one relation.
fn finding(mention: &Mention, candidates: &[&str]) -> Option<Finding> {
    let first = candidates.first()?;
    let named = &mention.named;
    let offered = candidates
        .iter()
        .map(|name| format!("`{name}`"))
        .collect::<Vec<_>>()
        .join(", ");
    let (relation, these) = match candidates.len() {
        1 => ("relation", "it"),
        _ => ("relations", "one of them"),
    };
    Some(Finding {
        rule: self::RULE,
        severity: Severity::Info,
        obligation: None,
        path: mention.source_path.clone(),
        line: mention.span.start.line,
        column: mention.span.start.col,
        message: format!(
            "the prose names `{named}` and the front matter declares no relation to it; \
             the taxonomy offers the {relation} {offered} from `{from}` to `{to}`",
            from = mention.source_kind.as_deref().unwrap_or_default(),
            to = mention.named_kind.as_deref().unwrap_or_default(),
        ),
        remediation: format!(
            "if this document rests on `{named}`, declare {these} under `relations:`, \
             for example `{first}: [{named}]`; if the mention is an aside, leave it. \
             A relation of the `succession` family is never offered for a mention, \
             because to replace a document is a deliberate act. \
             `headwater explain {named}` names the document, and `headwater explain` on \
             a relation says what it means"
        ),
        // See the module comment: which relation is meant is the author's call.
        patch: None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use headwater_yaml::{Position, Span};

    fn mention(source_kind: Option<&str>, named_kind: Option<&str>) -> Mention {
        Mention {
            source_path: "obligations/a.md".to_string(),
            source_id: "OBL-1".to_string(),
            source_kind: source_kind.map(str::to_string),
            named: "DEC-1".to_string(),
            named_path: "decisions/b.md".to_string(),
            named_kind: named_kind.map(str::to_string),
            span: Span::new(Position::new(9, 19, 0), Position::new(9, 24, 5)),
            times: 1,
        }
    }

    #[test]
    fn a_finding_names_every_candidate_in_order_and_carries_no_patch() {
        let found = finding(
            &mention(Some("obligation"), Some("decision")),
            &["traces_to", "cites"],
        )
        .expect("a finding");
        assert_eq!(found.severity, Severity::Info);
        assert_eq!((found.line, found.column), (9, 19));
        assert!(
            found
                .message
                .contains("relations `traces_to`, `cites` from `obligation` to `decision`"),
            "{found:#?}"
        );
        assert!(
            found.remediation.contains("`traces_to: [DEC-1]`"),
            "{found:#?}"
        );
        // The note says what the offer leaves out (#2049).
        assert!(
            found
                .remediation
                .contains("A relation of the `succession` family is never offered for a mention"),
            "{found:#?}"
        );
        assert!(!found.fixable(), "{found:#?}");
    }

    #[test]
    fn no_candidate_is_no_finding() {
        assert!(finding(&mention(Some("decision"), Some("obligation")), &[]).is_none());
    }

    fn edge(source: &str, written: &str, target: Target) -> Edge {
        Edge {
            source: headwater_graph::edges::Source {
                id: source.to_string(),
                path: "obligations/a.md".to_string(),
                kind: "obligation".to_string(),
                kind_span: None,
            },
            name: "traces_to".to_string(),
            declared: "traces_to".to_string(),
            direction: headwater_graph::declarations::Direction::AsDeclared,
            raw_target: written.to_string(),
            raw_targets: vec![written.to_string()],
            target,
            attributes: Vec::new(),
            created_by: None,
            span: Span::default(),
        }
    }

    /// An edge whose target bound to nothing still names the identifier as
    /// written, and the pair it names is joined: its defect is another
    /// rule's news.
    #[test]
    fn an_edge_that_bound_to_nothing_still_joins_the_pair_it_names() {
        let unbound = Target::Unbound(headwater_graph::edges::Unbound::NoSuchTarget {
            also_tried: Vec::new(),
            path: false,
        });
        let edges = [edge("OBL-1", "DEC-1", unbound)];
        assert!(joined(&edges).contains(&pair("DEC-1", "OBL-1")));
    }

    /// A bound edge joins its two documents whichever end wrote it.
    #[test]
    fn a_bound_edge_joins_its_documents_in_either_order() {
        let bound = Target::Document {
            id: "DEC-1".to_string(),
            path: "decisions/b.md".to_string(),
            kind: "decision".to_string(),
        };
        let edges = [edge("OBL-1", "decisions/b.md", bound)];
        let joined = joined(&edges);
        assert!(joined.contains(&pair("DEC-1", "OBL-1")));
        assert!(joined.contains(&pair("OBL-1", "DEC-1")));
    }

    #[test]
    fn a_pair_is_unordered() {
        assert_eq!(pair("OBL-1", "DEC-1"), pair("DEC-1", "OBL-1"));
    }

    /// A taxonomy over the relations given, in the order given, where both
    /// `obligation` and `decision` are `is_a: governed_document`.
    fn taxonomy(relations: &[&str]) -> String {
        format!(
            "\
relations:
{relations}kinds:
  governed_document:
    abstract: true
  obligation:
    is_a: governed_document
  decision:
    is_a: governed_document
",
            relations = relations.concat()
        )
    }

    /// One relation of the `succession` family.
    const SUPERSEDES: &str = "  supersedes:
    family: succession
    from: [governed_document]
    to:   [governed_document]
";

    /// One relation of another family.
    const TRACES_TO: &str = "  traces_to:
    family: evidence
    from: [governed_document]
    to:   [governed_document]
";

    /// One relation that declares no family.
    const CITES: &str = "  cites:
    from: [governed_document]
    to:   [governed_document]
";

    /// What the rule offers an obligation that names a decision.
    fn offered(source: &str) -> Vec<String> {
        let root = headwater_yaml::load(source).expect("the source loads");
        let root = root.value.as_map().expect("a mapping");
        let shape = Shape::read(root).expect("the shape reads");
        let declarations = Declarations::read(root).expect("the declarations read");
        Mentioned::over(&declarations, &shape)
            .candidates(&mention(Some("obligation"), Some("decision")))
            .into_iter()
            .map(str::to_string)
            .collect()
    }

    /// The owner's ruling on #2049: a mention is never offered a relation of
    /// the `succession` family, read from the family each relation declares,
    /// and a relation that declares no family stays in the offer. Where the
    /// succession relation is declared does not move the rest of the offer.
    #[test]
    fn a_relation_of_the_succession_family_is_never_offered_for_a_mention() {
        let first = taxonomy(&[SUPERSEDES, TRACES_TO, CITES]);
        assert_eq!(offered(&first), ["traces_to", "cites"]);
        let last = taxonomy(&[TRACES_TO, CITES, SUPERSEDES]);
        assert_eq!(offered(&last), ["traces_to", "cites"]);
    }

    /// A pair that only a succession relation admits has nothing to offer,
    /// so it gets no note.
    #[test]
    fn a_pair_only_a_succession_relation_admits_gets_no_finding() {
        let only = offered(&taxonomy(&[SUPERSEDES]));
        assert!(only.is_empty(), "{only:?}");
        let candidates: Vec<&str> = only.iter().map(String::as_str).collect();
        assert!(finding(&mention(Some("obligation"), Some("decision")), &candidates).is_none());
    }
}
