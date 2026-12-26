// SPDX-License-Identifier: Apache-2.0
//! [`Route`] and [`Explanation`], in the shape a program reads.
//!
//! [#321](https://github.com/headwater-ai/headwater/issues/321) asks that
//! `route` and `explain` "emit JSON that `python3 -m json.tool` parses". These
//! two documents are that JSON. They are the first machine surface either read
//! has ever had: the MCP server served both as [`Route::render`] and
//! [`Explanation::render`] inside a text block, and a caller who wanted the
//! parts had to take them out of prose. The MCP `route` tool now carries the
//! route document, less its folded `text`, as its `structuredContent` (#1248).
//!
//! # Three rules that hold for every document this module writes
//!
//! **The version is the document's own shape and never the engine's.** It is
//! the rule `headwater_adapter::json::VERSION` states for the finding shape,
//! and for the same reason: a consumer outside this repository holds no clone
//! of the engine, so the bytes have to name what they are. Two engines that
//! write one shape should not make a reader re-read it.
//!
//! **An absent value is an absent member.** [`Json`] carries no `null`
//! ([Q2](../../../../docs/spec/decisions.md#q2--schema-format)), so an
//! `Option::None` writes nothing at all rather than a member with an empty
//! string in it. A member whose absence would be ambiguous is written on every
//! run instead, and each one below says so where that is the case.
//!
//! **Every function here destructures its source exhaustively.** A field added
//! to [`Route`], [`Pointer`], [`Explanation`], [`Permitted`] or [`Neighbour`]
//! and not to the document below does not compile. That is the guard this
//! module has instead of a census: the finding shape is audited by
//! `headwater_adapter::census` because a run holds a set of findings whose
//! membership is the claim, and a read holds one value whose *fields* are the
//! claim. A field is a thing the compiler can count and a set member is not.

use crate::explain::{Permitted, Sibling, SiblingEdge, SiblingEdges};
use crate::route::{Evidence, Matched, Route, Silence, Ungoverned};
use crate::{Explanation, Lifecycle, Neighbour, Pointer};
use headwater_graph::declarations::Governs;
use headwater_yaml::json::Json;

/// The version of the two documents this module writes.
///
/// One constant for both, because they ship together and a reader who pins one
/// is pinning this module. `1.0` is the first. A member added to an element, as
/// `reach` and then `targets` (#1092) were, removes nothing a `1.0` reader
/// reads, so neither moved it.
///
/// `1.1` added a third value of `evidence.by` on a route pointer: `name`, with
/// a `words` member, for a document the task named by its declared name
/// (HW-DR-0109). It moved the version where a member did not, because the
/// contract page closed the set at `anchor` and `terms`, so a `1.0` reader may
/// read every pointer that is not `anchor` as ranked and look for a `rank` that
/// this pointer has none of. A `1.0` document never writes `name`.
///
/// `1.2` changed what `relation` means on an edge written under its inverse
/// key (#1901). A `1.1` document named every outbound edge by the canonical
/// relation and every inbound one by its inverse, so an author's
/// `superseded_by` printed as `supersedes` on the end that wrote it. A `1.2`
/// document names the relation as this document stands to the far end, from
/// both ends. No member was added or removed, but a `1.1` reader that undid the
/// old naming would now undo a correct one, so the version moved.
///
/// `1.3` added a fourth value of `evidence.by` on a route pointer:
/// `identifier`, with an `identifiers` member, for a document the task named by
/// its live or former identifier (#2025). It moved the version for the reason
/// `1.1` did: the contract page closed the set at `anchor`, `name` and `terms`,
/// so a `1.2` reader may read this pointer as ranked. A `1.2` document never
/// writes `identifier`.
///
/// The `digest` member of a related edge, with `current`, `recorded` and
/// `baseline` (#2016), is a member added to an element, as `reach` was, so it
/// moved nothing.
///
/// `1.4` added `siblings` to the explain document: what each sibling corpus
/// of the same repository points at the document with (#2220). It is a member
/// added, and it moved the version all the same, because its absence is an
/// answer of its own. `headwater explain` at `1.4` writes `siblings` on every
/// document it explains, so an empty list says that no sibling points here. A
/// `1.3` document never writes it, and a reader that took the missing member
/// for "none" would tell an author that nothing depends on a document that a
/// sibling does depend on. The route document did not change.
///
/// The `summaries` member of the route document, with `ranked` and `without`
/// (#2464), is a member added to an element, as `ungoverned` was, so it
/// moved nothing.
///
/// `1.5` added `state`, `live` and `replaced_by` to a pointer and to the
/// explain document: whether the document is in force, and what replaced it
/// (#2775). It moved the version for the reason `1.4` did. A `1.5` pointer
/// writes `live` and `replaced_by` always, so `"live": true` and an empty list
/// are answers. A `1.4` pointer writes neither, and a reader that took the
/// missing member for "in force" would act on a replaced document.
pub const VERSION: &str = "1.5";

/// One route as JSON.
pub fn route(route: &Route) -> String {
    of_route(route).render_pretty()
}

/// One route as the MCP `route` tool carries it in `structuredContent`: the
/// `route --json` document with every member but `text` (#1248).
///
/// `text` is the report folded at eighty columns for a terminal, and a fold
/// inside a name or a summary is a newline a client could read as structure.
/// The MCP answer carries the report once, unfolded, in its text block.
pub fn route_structured(route: &Route) -> Json {
    match of_route(route) {
        Json::Object(members) => Json::Object(
            members
                .into_iter()
                .filter(|(key, _)| key != "text")
                .collect(),
        ),
        other => other,
    }
}

/// A list of pointers as `{"pointers": [...]}`, each element the pointer
/// `route` writes. The MCP `governing_docs_for_path` tool carries it as its
/// `structuredContent` (#1248).
pub fn pointers_value(pointers: &[Pointer]) -> Json {
    Json::object([(
        "pointers",
        Json::Array(pointers.iter().map(of_pointer).collect()),
    )])
}

/// The code-file answer of `explain` as JSON: [`pointers_value`], so it is
/// the `structuredContent` of the MCP `governing_docs_for_path` tool (#1968).
pub fn governed(governed: &crate::explain::Governed) -> String {
    pointers_value(&governed.pointers).render_pretty()
}

/// One explanation as JSON.
pub fn explain(explanation: &Explanation) -> String {
    explain_bounded(explanation, None)
}

/// One explanation as JSON, with each `reach.members[i].paths` cut to its
/// first `paths_at_most` entries.
///
/// `None` writes every entry, which is what [`explain`] writes. The bound
/// cuts the list and never a count: `matched`, `total` and `governed_entries`
/// still count every entry the pattern reached. The edit hook passes the
/// bound it lists up to, because it reads the document once for each count
/// it needs and each read parses all of it again (#1346).
pub fn explain_bounded(explanation: &Explanation, paths_at_most: Option<usize>) -> String {
    of_explanation(explanation, paths_at_most).render_pretty()
}

/// The route document.
///
/// # `pointers` is written on every run, and that is what a caller decides on
///
/// A route that offers nothing writes `"pointers": []`, and a route that offers
/// three writes three. That member is the answer to the only question a caller
/// of this verb asks — did the corpus have anything for this task — and
/// `.claude/hooks/intent.sh` is the caller that asks it. Before this document
/// existed that hook decided by running `grep -q ' — '` over the rendered
/// report, because an em dash inside a summary was the only machine-visible
/// difference between a pointer line and the four ways `route` reports silence.
/// An author who wrote a summary with no em dash in it, or a prose line that
/// happened to hold one, moved that decision.
///
/// # `text` is the rendered report, and it is here because one run has two
/// readers
///
/// The hook above decides from `pointers` and then puts something in an agent's
/// context, and what belongs there is the report a person reads. A hook that
/// composed those lines out of the members below would be a second copy of
/// [`Pointer::render`], which is the drift this crate is written to avoid — the
/// MCP server and the terminal already share that one rendering. So the
/// document carries it, byte for byte, and `engine/crates/cli/tests/json.rs`
/// holds the two runs against each other.
///
/// The other three documents this change adds carry no such member. This one
/// has a reader for it and none of them does.
fn of_route(route: &Route) -> Json {
    let Route {
        task,
        terms,
        separating,
        distinctive,
        anchors,
        matched,
        pointers: _,
        evidence: _,
        withheld,
        silence,
        ungoverned,
        summaries,
    } = route;
    let mut members: Vec<(&'static str, Json)> = vec![
        ("version", Json::string(VERSION)),
        ("task", Json::string(task.clone())),
        ("terms", strings(terms)),
        ("separating", strings(separating)),
        ("distinctive", strings(distinctive)),
        ("anchors", strings(anchors)),
        (
            "matched",
            Json::Array(matched.iter().map(of_matched).collect()),
        ),
        (
            "pointers",
            Json::Array(
                route
                    .offers()
                    .map(|(pointer, evidence)| of_offer(pointer, evidence))
                    .collect(),
            ),
        ),
        ("withheld", number(*withheld)),
        // Written on every run, empty or not, so a reader can tell "the task
        // named no such path" from an engine that predates the member (#953).
        (
            "ungoverned",
            Json::Array(ungoverned.iter().map(of_ungoverned).collect()),
        ),
        // Written on every run, and 0 and 0 where nothing ranked, for the
        // reason `ungoverned` is (#2464).
        (
            "summaries",
            Json::object([
                ("ranked", number(summaries.ranked)),
                ("without", number(summaries.without)),
            ]),
        ),
    ];
    if let Some(silence) = silence {
        members.push(("silence", of_silence(silence)));
    }
    // Plain, unconditionally. A JSON document is a machine format, and
    // `main.rs` reads the terminal only for `Format::Text`. An escape sequence
    // inside a string member would reach a program that never asked for one.
    members.push((
        "text",
        Json::string(route.render(headwater_check::paint::ColorMode::Plain)),
    ));
    Json::object(members)
}

fn of_ungoverned(entry: &Ungoverned) -> Json {
    let Ungoverned { path, relations } = entry;
    Json::object([
        ("path", Json::string(path.clone())),
        ("relations", strings(relations)),
    ])
}

fn of_matched(matched: &Matched) -> Json {
    let Matched { purpose, score } = matched;
    Json::object([
        ("purpose", Json::string(purpose.clone())),
        ("score", number(*score as usize)),
    ])
}

/// Why a route offered nothing, as a token and as the sentence the report
/// prints.
///
/// Both, because they answer different questions. `reason` is what a caller
/// branches on and it is stable across every rewording of the prose beside it.
/// `says` is [`Silence::name`] rather than a second wording of it.
fn of_silence(silence: &Silence) -> Json {
    Json::object([
        ("reason", Json::string(silence.token())),
        ("says", Json::string(silence.name())),
    ])
}

/// One pointer a route offers, with the evidence for it.
///
/// `evidence` is an object with a `by` token. `anchor` means the task named a
/// path the document governs, `anchors` lists them, and `suspect` lists the
/// edges onto them whose recorded revision moved (#953). `terms` means a term of
/// the task reached the document, and `terms`, `rank` and `of` state which
/// terms and where the document stood in the order by score before the matched
/// purposes took turns. No member is a score, and none is named for a
/// confidence: the scores are counts of term overlap, and HW-DR-0070 rules that
/// nothing a pointer carries may imply a calibration.
fn of_offer(pointer: &Pointer, evidence: Option<&Evidence>) -> Json {
    let Json::Object(mut members) = of_pointer(pointer) else {
        unreachable!("a pointer is an object");
    };
    if let Some(evidence) = evidence {
        members.push(("evidence".into(), of_evidence(evidence)));
    }
    Json::Object(members)
}

fn of_evidence(evidence: &Evidence) -> Json {
    match evidence {
        Evidence::Named { anchors, suspect } => Json::object([
            ("by", Json::string("anchor")),
            ("anchors", strings(anchors)),
            (
                "suspect",
                Json::Array(
                    suspect
                        .iter()
                        .map(|edge| {
                            Json::object([
                                ("target", Json::string(&edge.target)),
                                ("verified", Json::string(&edge.verified)),
                                ("current", Json::string(&edge.current)),
                            ])
                        })
                        .collect(),
                ),
            ),
        ]),
        Evidence::Identified { identifiers, .. } => Json::object([
            ("by", Json::string("identifier")),
            ("identifiers", strings(identifiers)),
        ]),
        Evidence::Titled { words } => {
            Json::object([("by", Json::string("name")), ("words", strings(words))])
        }
        Evidence::Ranked { terms, rank, of } => Json::object([
            ("by", Json::string("terms")),
            ("terms", strings(terms)),
            ("rank", number(*rank)),
            ("of", number(*of)),
        ]),
    }
}

/// One pointer.
///
/// `unwarranted` is written on every pointer, including `false`. It is a
/// two-valued fact rather than a value that may be missing, and [AI integration](../../../../docs/spec/ai-integration.md) requires
/// a pointer to an `asserted` document to state that warrant, so a consumer
/// that met no member could not tell a warranted document from a producer with
/// nothing to say about warrants.
fn of_pointer(pointer: &Pointer) -> Json {
    let Pointer {
        path,
        id,
        kind,
        name,
        purpose,
        summary,
        unwarranted,
        // Rust-only, for the renderings: `unwarranted` is the contract, and a
        // new member here would be a change to the MCP contract row.
        outside: _,
        lifecycle,
    } = pointer;
    let mut members: Vec<(&'static str, Json)> = vec![
        ("path", Json::string(path.clone())),
        ("kind", Json::string(kind.clone())),
    ];
    if let Some(id) = id {
        members.push(("id", Json::string(id.clone())));
    }
    if let Some(name) = name {
        members.push(("name", Json::string(name.clone())));
    }
    if let Some(purpose) = purpose {
        members.push(("purpose", Json::string(purpose.clone())));
    }
    if let Some(summary) = summary {
        members.push(("summary", Json::string(summary.clone())));
    }
    members.extend(of_lifecycle(lifecycle));
    members.push(("unwarranted", Json::Bool(*unwarranted)));
    Json::object(members)
}

/// The members `state`, `live` and `replaced_by`, which a pointer and the
/// explain document both carry (#2775).
///
/// `state` is absent where the document states none that its facet admits.
/// `live` and `replaced_by` are written always, as [`VERSION`] says.
fn of_lifecycle(lifecycle: &Lifecycle) -> Vec<(&'static str, Json)> {
    let mut members = Vec::new();
    if let Some(state) = &lifecycle.state {
        members.push(("state", Json::string(state.clone())));
    }
    members.push(("live", Json::Bool(lifecycle.live())));
    members.push((
        "replaced_by",
        Json::Array(
            lifecycle
                .replaced_by
                .iter()
                .map(|successor| {
                    let mut members = vec![("path", Json::string(successor.path.clone()))];
                    if let Some(id) = &successor.id {
                        members.push(("id", Json::string(id.clone())));
                    }
                    members.push(("live", Json::Bool(successor.live)));
                    Json::object(members)
                })
                .collect(),
        ),
    ));
    members
}

/// The explanation document, in the order [`Explanation::render`] prints it,
/// which is [the taxonomy model](../../../../docs/spec/taxonomy-model.md)'s own order.
///
/// `kind` is absent for a document the census did not type, and that is the
/// case this verb most exists for: `derivation` then carries the step that
/// stopped, and `facets`, `sections`, `permitted` and `related` are empty
/// because nothing is required of a document that is not one.
fn of_explanation(explanation: &Explanation, paths_at_most: Option<usize>) -> Json {
    let Explanation {
        path,
        id,
        kind,
        derivation,
        purpose,
        summary,
        warrant,
        lifecycle,
        facets,
        sections,
        permitted,
        related,
        // A caller refuses an unwalkable row before it asks for JSON, and a
        // refusal under `--json` writes nothing (HW-DR-0043, #1366).
        unwalkable: _,
        siblings,
    } = explanation;
    let mut members: Vec<(&'static str, Json)> = vec![
        ("version", Json::string(VERSION)),
        ("path", Json::string(path.clone())),
    ];
    if let Some(id) = id {
        members.push(("id", Json::string(id.clone())));
    }
    if let Some(kind) = kind {
        members.push(("kind", Json::string(kind.clone())));
    }
    members.push(("derivation", strings(derivation)));
    if let Some((name, intent)) = purpose {
        let mut purpose: Vec<(&'static str, Json)> = vec![("name", Json::string(name.clone()))];
        if let Some(intent) = intent {
            purpose.push(("intent", Json::string(intent.clone())));
        }
        members.push(("purpose", Json::object(purpose)));
    }
    if let Some(summary) = summary {
        members.push(("summary", Json::string(summary.clone())));
    }
    if let Some(warrant) = warrant {
        members.push(("warrant", Json::string(warrant.clone())));
    }
    // Absent for a document the census did not type, as `kind` is.
    if let Some(lifecycle) = lifecycle {
        members.extend(of_lifecycle(lifecycle));
    }
    members.extend([
        ("facets", strings(facets)),
        ("sections", strings(sections)),
        (
            "permitted",
            Json::Array(permitted.iter().map(of_permitted).collect()),
        ),
        (
            "related",
            Json::Array(
                related
                    .iter()
                    .map(|neighbour| of_neighbour(neighbour, paths_at_most))
                    .collect(),
            ),
        ),
    ]);
    if let Some(entries) = governed_entries(related) {
        members.push(("governed_entries", number(entries)));
    }
    // Written whenever a caller looked, empty or not, and never where nobody
    // did: an absent member says "not looked", and `[]` says "none" (#2220).
    if let Some(siblings) = siblings {
        members.push((
            "siblings",
            Json::Array(siblings.iter().map(of_sibling).collect()),
        ));
    }
    Json::object(members)
}

/// One sibling corpus: `corpus`, and then `inbound` where it was read or
/// `unread` with the reason where it was not. Never both and never neither,
/// because this module writes no `null`.
fn of_sibling(sibling: &Sibling) -> Json {
    let Sibling { corpus, edges } = sibling;
    let mut members: Vec<(&'static str, Json)> = vec![("corpus", Json::string(corpus.clone()))];
    match edges {
        SiblingEdges::Read(edges) => members.push((
            "inbound",
            Json::Array(
                edges
                    .iter()
                    .map(|SiblingEdge { relation, pointer }| {
                        Json::object([
                            ("relation", Json::string(relation.clone())),
                            ("pointer", of_pointer(pointer)),
                        ])
                    })
                    .collect(),
            ),
        )),
        SiblingEdges::Unread(reason) => members.push(("unread", Json::string(reason.clone()))),
    }
    Json::object(members)
}

/// How many distinct tree entries the document's own `governs` anchors reach,
/// taken as one union across every such edge. `reach.total` is the union of
/// one anchor, and two edges can reach one entry: a literal page and a glob
/// over its directory. The edit-time advisory states this number as the size
/// the editor has to check (#1093). `None` where no outbound `governs` edge
/// reaches anything.
fn governed_entries(related: &[Neighbour]) -> Option<usize> {
    let mut entries: std::collections::BTreeSet<&str> = std::collections::BTreeSet::new();
    let mut any = false;
    for neighbour in related {
        if neighbour.inbound || neighbour.relation != "governs" {
            continue;
        }
        let Some(reach) = &neighbour.reach else {
            continue;
        };
        any = true;
        for (_, paths) in &reach.members {
            entries.extend(paths.iter().map(String::as_str));
        }
    }
    any.then_some(entries.len())
}

fn of_permitted(permitted: &Permitted) -> Json {
    let Permitted {
        relation,
        to,
        inverse,
    } = permitted;
    let mut members: Vec<(&'static str, Json)> = vec![
        ("relation", Json::string(relation.clone())),
        ("to", strings(to)),
    ];
    if let Some(inverse) = inverse {
        members.push(("inverse", Json::string(inverse.clone())));
    }
    Json::object(members)
}

/// One edge, from the end being explained.
///
/// `inbound` is written always, for the reason `unwarranted` is: it is a
/// two-valued fact that says which end wrote the edge. `relation` reads from
/// this end whichever end wrote it, as [`Neighbour::relation`] states (#1901).
/// `cue_is_declared` is written wherever a cue is, and nowhere else, because it
/// is a fact about that cue rather than about the edge.
///
/// `governs` is a token rather than the bracketed phrase [`Neighbour::render`]
/// appends, because the phrase is a sentence and this is a value with three
/// states. `neither` is written rather than omitted, so a consumer never has to
/// decide whether an absent member means "no reading order" or "this producer
/// does not report one".
fn of_neighbour(neighbour: &Neighbour, paths_at_most: Option<usize>) -> Json {
    let Neighbour {
        relation,
        inbound,
        pointer,
        target,
        targets,
        cue,
        cue_is_declared,
        governs,
        reach,
        digest,
        // Not a member of the JSON shape: `governs` still names the end, and
        // the text rendering is where the pending reading is said (#1973).
        pending: _,
    } = neighbour;
    let mut members: Vec<(&'static str, Json)> = vec![
        ("relation", Json::string(relation.clone())),
        ("inbound", Json::Bool(*inbound)),
        ("target", Json::string(target.clone())),
        (
            "targets",
            Json::Array(targets.iter().cloned().map(Json::string).collect()),
        ),
    ];
    if let Some(pointer) = pointer {
        members.push(("pointer", of_pointer(pointer)));
    }
    if let Some(cue) = cue {
        members.push(("cue", Json::string(cue.clone())));
        members.push(("cue_is_declared", Json::Bool(*cue_is_declared)));
    }
    members.push((
        "governs",
        Json::string(match governs {
            Governs::Source => "source",
            Governs::Target => "target",
            Governs::Neither => "neither",
        }),
    ));
    if let Some(reach) = reach {
        members.push(("reach", of_reach(reach, paths_at_most)));
    }
    // The digest a stamp writes now and the one the edge records (#2016). An
    // edge with no recorded digest writes neither `recorded` nor `baseline`.
    if let Some(digest) = digest {
        let mut of = vec![("current", Json::string(digest.current.clone()))];
        if let Some(recorded) = &digest.recorded {
            of.push(("recorded", Json::string(recorded.clone())));
            of.push(("baseline", Json::Bool(digest.baseline)));
        }
        members.push(("digest", Json::object(of)));
    }
    Json::object(members)
}

/// How many entries an anchor reaches, in total and per pattern —
/// [HW-DR-0074](../../../../docs/decisions/0074-a-code-path-anchor-is-a-pattern-over-the-tree-and-it-binds-when-the-pattern-matches-at-least-one-entry.md)'s
/// denominator, so a client reads the same count a terminal renders.
///
/// `paths_at_most` cuts `paths` to its first entries, and `matched` still
/// counts every entry, so `matched` is the length of `paths` only where no
/// bound applies.
fn of_reach(reach: &headwater_graph::Reach, paths_at_most: Option<usize>) -> Json {
    Json::object([
        ("total", number(reach.total)),
        (
            "members",
            Json::Array(
                reach
                    .members
                    .iter()
                    .map(|(pattern, paths)| {
                        Json::object([
                            ("pattern", Json::string(pattern.clone())),
                            ("matched", number(paths.len())),
                            (
                                "paths",
                                strings(
                                    &paths[..paths_at_most
                                        .map_or(paths.len(), |at_most| at_most.min(paths.len()))],
                                ),
                            ),
                        ])
                    })
                    .collect(),
            ),
        ),
    ])
}

fn strings(values: &[String]) -> Json {
    Json::Array(
        values
            .iter()
            .map(|value| Json::string(value.clone()))
            .collect(),
    )
}

fn number(value: usize) -> Json {
    Json::Raw(value.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn silent(silence: Silence) -> Route {
        Route {
            task: "xyzzy".to_string(),
            terms: vec!["xyzzy".to_string()],
            separating: Vec::new(),
            distinctive: Vec::new(),
            anchors: Vec::new(),
            matched: Vec::new(),
            pointers: Vec::new(),
            evidence: Vec::new(),
            withheld: 0,
            silence: Some(silence),
            ungoverned: Vec::new(),
            summaries: Default::default(),
        }
    }

    /// Every silence carries a token, and no two silences share one.
    ///
    /// The tokens are what a caller branches on, so a duplicate would collapse
    /// two facts about a corpus that [AI integration](../../../../docs/spec/ai-integration.md) keeps apart on purpose.
    #[test]
    fn each_silence_is_named_by_a_token_of_its_own() {
        let every = [
            Silence::NoPurposes,
            Silence::NoTerms,
            Silence::NoPurposeMatched,
            Silence::NoDocumentReached,
        ];
        let mut seen: Vec<&str> = Vec::new();
        for silence in &every {
            let token = silence.token();
            assert!(!token.is_empty(), "{silence:?} carries no token");
            assert!(
                !seen.contains(&token),
                "{silence:?} shares the token `{token}` with another silence"
            );
            seen.push(token);
        }
    }

    /// A route with nothing in it still writes `pointers`, and writes it empty.
    ///
    /// This is the case `.claude/hooks/intent.sh` decides on, and the one an
    /// emitter that omitted empty members would break silently.
    #[test]
    fn a_silent_route_writes_an_empty_pointer_set_rather_than_no_member() {
        let document = of_route(&silent(Silence::NoPurposeMatched)).render_pretty();
        assert!(
            document.contains("\"pointers\": []"),
            "a silent route names an empty pointer set: {document}"
        );
        assert!(
            document.contains("\"reason\": \"no_purpose_matched\""),
            "and it says which silence it is: {document}"
        );
    }

    /// Each offered pointer carries its evidence, and no member of it is a
    /// score or names a confidence. HW-DR-0070 rules both.
    #[test]
    fn a_pointer_carries_evidence_and_no_member_implies_a_calibration() {
        let mut route = silent(Silence::NoTerms);
        route.silence = None;
        route.pointers = vec![Pointer {
            path: "docs/a.md".to_string(),
            id: None,
            kind: "decision".to_string(),
            name: None,
            purpose: Some("rationale".to_string()),
            summary: Some("a summary".to_string()),
            unwarranted: false,
            outside: None,
            lifecycle: Default::default(),
        }];
        route.evidence = vec![Evidence::Ranked {
            terms: vec!["xyzzy".to_string()],
            rank: 3,
            of: 9,
        }];
        let document = of_route(&route).render_pretty();
        for expected in [
            "\"evidence\": {",
            "\"by\": \"terms\"",
            "\"rank\": 3",
            "\"of\": 9",
        ] {
            assert!(document.contains(expected), "{expected} in {document}");
        }
        for refused in ["confidence", "probability", "score\":"] {
            assert!(!document.contains(refused), "{refused} in {document}");
        }
    }

    /// The `text` member is the report, byte for byte.
    #[test]
    fn the_text_member_is_the_rendered_report() {
        let route = silent(Silence::NoTerms);
        let document = of_route(&route);
        let Json::Object(members) = &document else {
            panic!("the route document is an object");
        };
        let text = members
            .iter()
            .find(|(key, _)| key == "text")
            .map(|(_, value)| value)
            .expect("the route document carries `text`");
        assert_eq!(
            text,
            &Json::string(route.render(headwater_check::paint::ColorMode::Plain))
        );
    }

    /// No escape byte reaches this document, whatever an author wrote.
    ///
    /// The writer escapes every control character below `0x20`, so a summary
    /// carrying an escape sequence arrives as the six characters `\u001b` and
    /// never reaches a consumer. #321's color clause asks for that
    /// independently of any terminal reading, and a summary is the one value
    /// here that is prose an author wrote.
    #[test]
    fn an_escape_sequence_in_a_summary_is_escaped_rather_than_carried() {
        let mut route = silent(Silence::NoTerms);
        route.silence = None;
        route.pointers = vec![Pointer {
            path: "docs/a.md".to_string(),
            id: None,
            kind: "decision".to_string(),
            name: None,
            purpose: None,
            summary: Some("a \u{1b}[31mred\u{1b}[0m summary".to_string()),
            unwarranted: false,
            outside: None,
            lifecycle: Default::default(),
        }];
        let document = of_route(&route).render_pretty();
        assert!(
            !document.contains('\u{1b}'),
            "no escape byte reaches the document"
        );
        assert!(
            document.contains("\\u001b[31mred"),
            "and the sequence is carried as an escape: {document}"
        );
    }
}
