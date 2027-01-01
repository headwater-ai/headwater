// SPDX-License-Identifier: Apache-2.0
//! The run in the finding shape [the assurance model](../../../../docs/spec/assurance-model.md) already declares.
//!
//! [The assurance model](../../../../docs/spec/assurance-model.md#findings) fixes it:
//! "Every finding, from every mechanism, has one shape", and the worked
//! document there carries `rule`, `severity`, `obligation`, `path`, `line`,
//! `message`, `remediation` and `fixable`. Those eight members are the members
//! below, in that order, plus `column`, which the engine keeps because two
//! findings on one line are otherwise ordered by their message.
//!
//! # This is not an adapter, and the distinction is the point of the crate
//!
//! No platform reads this. It is the neutral surface that
//! [the design departures](../../../../docs/spec/design-departures.md) leaves for an
//! adapter that this repository did not write: a forge, a tracker or a cloud
//! that nobody here privileged, whose author reads bytes rather than links a
//! Rust library. The two adapters beside it — [`crate::sarif`] and
//! [`crate::markdown`] — read the same run through the same crate, and neither
//! reads this.
//!
//! # The loss set of a format that is nobody else's vocabulary
//!
//! Every finding of the run is here, live, held and hidden alike, with the
//! escape that holds each one beside it, and every field of every finding is a
//! member. [`crate::census`] is what holds that half: a finding the output does
//! not name is a defect in this module, not a fact about the corpus.
//!
//! A run carries more than its findings, and the census reads no further. This
//! module declared an empty loss set for its first year on the argument that a
//! loss is a member of a *target* vocabulary a run has no value for, and that
//! the shape here is the engine's own rather than a target somebody else fixed.
//! That argument holds for a member this shape could add on demand. It does not
//! hold for a value the engine computes, a run carries, and these bytes do not
//! write, which is the same test [`crate::text::LOSS`] was written under. See
//! [`LOSS`] for the one such value.

use crate::{reported, Carrier, Loss, Reported, Subject};
use headwater_census::census::Census;
use headwater_check::register::Bound;
use headwater_check::{Coverage, Instance, Outcome, Run, Scoped};
use headwater_yaml::json::Json;
use std::collections::HashSet;

/// The version of this document's own shape.
///
/// A consumer outside the repository reads these bytes and holds no clone, so
/// the shape has to name itself. It is not the engine's version: two engines
/// that write one shape should not make a reader re-read it.
///
/// `1.1` added [`change`], and the bump is what makes its absence a statement.
/// The member is written for a change-scoped run and for no other, so a reader
/// of a `1.1` document that carries none knows the run read the whole corpus. A
/// reader of a `1.0` document knows only that this producer had no such member
/// to write, and those two are exactly the pair the member exists to separate.
///
/// `1.2` added the skip accounting to [`coverage`], and the bump does the same
/// work for a value that is present on every run rather than absent on most.
/// `"skipped": 0` at `1.2` says every instance of the run reached a verdict. The
/// same document at `1.1` says only that this producer had no member for the
/// ones that did not, and a consumer that read the four counts alone read
/// `3498 instances` off a run where 585 of them decided nothing.
///
/// `1.3` added the routing of each skip: every entry of `coverage.skips` now
/// carries `documents`, the census rows that class of skip was routed to with
/// the rules that skipped over each, and `unrouted`, the instances of that class
/// that were routed to no document at all. The bump separates the same pair the
/// two above separate. A `1.3` document that writes `"documents": []` and
/// `"unrouted": 4` says every instance of that class fell outside the census
/// rows, and the same class in a `1.2` document says only that this producer had
/// no member for where a skip fell. Before `1.3` two runs of one corpus that
/// skipped the same number of instances under one class over **different**
/// documents wrote one artifact, because the only member that moved was a
/// content digest of the read set.
///
/// `1.4` added `verified` and `verified_alone` to [`change`]. `verified` counts
/// the documents a `verified` line names that a row of the corpus holds, and it
/// overlaps the other counts, because such a line may sit beside a line that
/// names a version of the same document. `verified_alone` counts the ones that
/// only a `verified` line names, which is the class none of the others holds.
/// So at `1.4` `added + carried + unreadable + verified_alone` plus the length
/// of `unmatched` is `documents`. A `1.3` document of a change that named a
/// document by a `verified` line alone counted it in `documents` and in no
/// member beside it, and a consumer that added the members found the sum short
/// with nothing to say why (#1398).
///
/// `1.5` added `compared` to the entries of `rules` for
/// `link.identifier.mismatch` and `link.fragment.unresolved`, and to no other
/// entry: how many links the rule compared, whether they pass or not. Each rule
/// is silent over a corpus whose links all pass, and it is silent over a
/// corpus that has none of the links it reads, and the member is what tells
/// the two apart. A `1.5` document that writes `"compared": 0` says the rule
/// examined nothing. The same entry in a `1.4` document says only that this
/// producer had no member for the count (#1347).
///
/// `1.6` added `unstated` to [`change`]: each `verified\t<document>\t<target>`
/// pair that names no edge of its document, as an object with `document` and
/// `target`. Such a pair stamps nothing. A `1.6` document that writes
/// `"unstated": []` says every pair named an edge. A `1.5` document said
/// nothing of a pair whose target its document does not govern, and it named
/// a pair whose document no row holds only by that document's path in
/// `unmatched` (#1631).
///
/// `1.7` added `blocked_by` to a live finding that a `posture: blocking`
/// control discharges: the identifier of that control. Such a finding stops a
/// strict run whatever its severity. A `1.7` finding without the member is not
/// blocked by any control. A `1.6` document said nothing of posture, so a
/// consumer could not tell from it why a strict run over a corpus with no
/// error failed (#2015).
///
/// `1.8` added two members to a live `relation.target.suspect` finding of a
/// change-scoped run whose edge is a `source-tree` anchor. `touched` holds
/// `matched`, the count of entries the edge's patterns match without the
/// document that declares it, `files`, each
/// manifest path the edge reaches with its `class` (`added`, `removed`,
/// `white_space` or `content`), and `white_space`, true where every touched
/// file is white space and the prior bytes rebuild the recorded stamp.
/// `spared_by` names the blocking control that leaves the finding out of its
/// gate because it declares `spares: [white_space]`. A `1.7` document carried
/// neither, so a consumer could not tell a white-space edit from a change of
/// content (#2100, #2028). A `class` can also be `leading_white_space`, a
/// re-indent, and `spared_by` can name a control that spares it at the file
/// patterns it declares (#2278). That added a value and no member, so the
/// version did not move, as `existing` did not move it (#2103).
///
/// `1.9` added `filter`, a top-level member of a run that `check --path`
/// narrowed: `patterns` as the command line wrote them, `held_back`, the
/// count of live findings the filter removed, and `unmatched`, each pattern
/// that matches no file and no finding. Every document was still evaluated,
/// and `findings` holds only what the filter admits. A `1.9` document
/// without the member is a run with no filter. A `1.8` document could not
/// report one context of a corpus alone (#2101).
///
/// `1.10` added `tree`, a top-level member of every run after `clock`: the
/// corpus tree, one `sha256:` digest over every row of the census, its path,
/// its class and the digest of its bytes. It names the state the run
/// evaluated, and it moves when a file that no check reads arrives, which the
/// read set does not. A `1.9` document could not say which state of the corpus
/// its verdict was about (HW-OBL-0028).
///
/// `1.11` added `outside` to `change`, after `unmatched`: the paths the
/// manifest named outside the corpus root, as it wrote them from the git top
/// level, in path order and once each. From `1.11`, `unmatched` no longer
/// holds them, and `added + carried + unreadable + verified_alone` plus the
/// lengths of `unmatched` and `outside` is `documents`. A `1.10` document
/// listed both in `unmatched`, where an outside path could spell like a
/// corpus path that no row holds (#2112).
///
/// Three of the shapes here have a second reader: [`change`], [`filter`] and
/// [`coverage`] are what the SARIF property bag carries, so this constant versions them for that
/// artifact too and [`crate::sarif`] writes it there.
///
/// `docs/interfaces/headwater-check.md` states this history for a reader who
/// holds no clone, and `tests/interface_page.rs` fails when this constant
/// names a version the page does not (#1451). Raise both together.
pub const VERSION: &str = "1.11";

/// What a run carries that these bytes do not write.
///
/// One entry, and it is not a member this shape refused. `Coverage` holds one
/// [`headwater_check::coverage::Document`] per census row, and each of those
/// rows holds a `class`, a `created` and a `ran`. [`coverage`] below writes a
/// corpus total for each of the three, folded into `classified`, `checked` and
/// `instances`, and it writes a row for a document only where a skip fell on
/// it. So a consumer can ask whether a document was checked and never how
/// thoroughly, and the run holds the answer either way.
///
/// The entry is a declaration and not a promise to emit. A row per document of
/// the corpus is a second census inside a check artifact, which is a question
/// no reader has asked for and a payload every reader would pay for, so
/// [`Carrier::Nowhere`] is the honest carrier rather than a member added to
/// make the set empty again. Declaring it costs no emitted byte, which is why
/// [`VERSION`] does not move for it.
pub const LOSS: &[Loss] = &[Loss {
    field: "the per-document account of coverage",
    reason: "a run holds a `class`, a `created` and a `ran` for every row of the census, and \
             this block writes the corpus total of each and a row only for a document some \
             skip fell on. A row per document is a second census inside a check artifact",
    carrier: Carrier::Nowhere,
}];

/// One run as JSON.
///
/// The census is here for one value, its corpus tree, which this function
/// takes from the census rather than from its caller (HW-OBL-0028).
pub fn render(run: &Run, census: &Census, subject: &Subject<'_>) -> String {
    document(run, &census.tree_digest(), subject).render_pretty()
}

/// The `check --path` filter of a run, as the JSON document and the SARIF
/// property bag carry it (#2101).
pub fn filter(filtered: &headwater_check::filter::Filtered) -> Json {
    let strings =
        |list: &[String]| Json::Array(list.iter().map(|one| Json::string(one.clone())).collect());
    Json::object([
        ("patterns", strings(&filtered.patterns)),
        ("held_back", number(filtered.held_back)),
        ("unmatched", strings(&filtered.unmatched)),
    ])
}

/// The change a run was scoped to, in the shape this document and the SARIF
/// property bag both write.
///
/// One shape with two readers rather than two shapes that agree until somebody
/// edits one of them. [`crate::sarif`] calls this: a consumer that holds both
/// artifacts of one run should not have to learn the same six values twice.
///
/// The `Option` is the caller's and never this function's. Nothing reaches here
/// except a run that was scoped, so a full-corpus run writes no member at all,
/// which is the statement [`Scoped`]'s own declaration makes.
pub fn change(scoped: &Scoped) -> Json {
    Json::object([
        ("documents", number(scoped.named.documents)),
        ("added", number(scoped.named.added)),
        ("carried", number(scoped.named.carried)),
        ("unreadable", number(scoped.named.unreadable)),
        // `verified` overlaps the classes above, and `verified_alone` is the
        // class none of them holds, so the classes sum to `documents` (#1398).
        ("verified", number(scoped.named.verified)),
        ("verified_alone", number(scoped.named.verified_alone)),
        // The paths, and not the count that `Named` holds beside them. A caller
        // who mistyped one character needs the path, and a count sends them to
        // read their own manifest against a census by hand. The length is the
        // count, so the two cannot disagree here.
        (
            "unmatched",
            Json::Array(
                scoped
                    .unmatched
                    .iter()
                    .map(|path| Json::string(path.clone()))
                    .collect(),
            ),
        ),
        // The paths outside the corpus root, as the manifest wrote them from
        // the git top level. A member of its own, because one can spell like
        // a path in `unmatched` (#2112).
        (
            "outside",
            Json::Array(
                scoped
                    .outside
                    .iter()
                    .map(|path| Json::string(path.clone()))
                    .collect(),
            ),
        ),
        // Each `verified` pair that names no edge of its document, whole. It
        // stamps nothing, and a pair whose document no row holds would reach
        // `unmatched` only as its first path (#1631).
        (
            "unstated",
            Json::Array(
                scoped
                    .unstated
                    .iter()
                    .map(|(document, target)| {
                        Json::object([
                            ("document", Json::string(document.clone())),
                            ("target", Json::string(target.clone())),
                        ])
                    })
                    .collect(),
            ),
        ),
        ("promotions", number(scoped.promotions)),
    ])
}

/// What a run looked at, in the shape this document and the SARIF property bag
/// both write.
///
/// One shape with two readers, for the reason [`change`] is one. The four counts
/// were the whole of it until #233: a consumer read `3498 instances` and could
/// not see that 585 of them reached no verdict, which crosses [the assurance model](../../../../docs/spec/assurance-model.md)'s rule that
/// a skip is visible rather than silent.
///
/// **Every member is written on every run, including a zero and an empty list.**
/// The absence of a member is [`change`]'s statement and it cannot be this one's:
/// coverage stands on every run, so a reader that met no `skipped` member could
/// not tell a run that skipped nothing from a producer that does not report
/// skips. [`VERSION`] is what separates those two, and the value separates
/// nothing on its own.
///
/// Which document each skipped instance fell on is a member here since `1.3`,
/// inside the `skips` entry for its class. It was the one value of [`Coverage`]
/// that reached no format at all, which put a limit on what this block can
/// distinguish: two runs of one corpus that skipped the same number of instances
/// under one class, over different documents, wrote the same coverage block and
/// differed only in a content digest of the read set. A digest moves on any edit
/// and says nothing about what went unmeasured, so the one difference a consumer
/// could see was the one that misled them.
pub fn coverage(coverage: &Coverage, instances: &[Instance]) -> Json {
    Json::object([
        ("seen", number(coverage.seen())),
        ("classified", number(coverage.classified())),
        ("checked", number(coverage.checked())),
        ("generated", number(coverage.generated())),
        ("instances", number(coverage.instances)),
        // The count that is comparable with `instances` above: an instance that
        // reached no verdict, counted once whatever it was routed to. See
        // `Coverage::skips` for the two ways a count read off the documents is
        // not that number.
        ("skipped", number(coverage.skipped())),
        ("skips", skips(coverage, instances)),
        // The paths, and not the count of them, for the reason `change` names
        // its unmatched paths: a check that read outside the census read
        // outside the set every guarantee here is computed over, and the reader
        // who can act on that needs the path.
        (
            "unaccounted",
            Json::Array(
                coverage
                    .unaccounted
                    .iter()
                    .map(|path| Json::string(path.clone()))
                    .collect(),
            ),
        ),
    ])
}

/// Each class of skip, with the instances it covers and where they fell.
///
/// Two arms, and the second is the one a document-keyed member would leave out.
///
/// `documents` is the routing, read off [`Coverage::documents`] in census order.
/// One entry per census row that class of skip was routed to, with the rules
/// that skipped over that row and a count named `routings`.
///
/// `unrouted` is the other arm. A corpus-scoped instance is routed to no
/// document at all — `lifecycle.deletion.not_permitted` is the live one — and an
/// instance that read only paths the census never walked is routed to none
/// either. Neither reaches `documents`, so a reader of that member alone cannot
/// tell "this class fell on no document" from "this producer does not report
/// where a skip fell". This member is what separates them, and it is written on
/// every run including a zero for the same reason every other member here is.
///
/// # The three numbers, and the relation that actually holds between them
///
/// `instances` and `unrouted` count **instances**, once each whatever they were
/// routed to. `routings` counts **routings**. So the arithmetic a reader reaches
/// for is wrong, and it is wrong in one direction only:
///
/// > the routings of a class, summed, plus its `unrouted`, is **at least** its
/// > `instances`, and larger by one for every extra endpoint a routed instance
/// > was routed to.
///
/// A document-scoped instance is routed to one census row and contributes one
/// routing. An edge-scoped one is routed to both of its endpoints and
/// contributes two, so a class holding a single edge-scoped skip reports
/// `instances: 1`, one or two rows summing to `routings: 2`, and `unrouted: 0`.
/// Equality holds exactly where no routed instance of the class is edge-scoped,
/// which is most classes and is not a property of the shape.
///
/// What does partition the instances is the *presence* of a row rather than the
/// count on it: every instance of the class was routed to at least one census
/// row, and then it appears under `documents`, or it was routed to none, and
/// then it is counted in `unrouted`. Never both, and never neither.
fn skips(coverage: &Coverage, instances: &[Instance]) -> Json {
    let walked: HashSet<&str> = coverage
        .documents
        .iter()
        .map(|document| document.path.as_str())
        .collect();
    // One pass over the instance record rather than one per class, and over the
    // record rather than over the documents: the documents hold the routing,
    // and this is the count of what the routing never reached.
    let mut unrouted: Vec<usize> = vec![0; coverage.skips().len()];
    for instance in instances {
        let Outcome::Skipped(reason) = &instance.outcome else {
            continue;
        };
        if instance.grain.routes() && instance.paths().iter().any(|path| walked.contains(path)) {
            continue;
        }
        if let Some(at) = coverage
            .skips()
            .iter()
            .position(|(known, _)| known == reason)
        {
            unrouted[at] += 1;
        }
    }
    Json::Array(
        coverage
            .skips()
            .iter()
            .zip(unrouted)
            .map(|((reason, instances), unrouted)| {
                Json::object([
                    ("reason", Json::string(reason.clone())),
                    ("instances", number(*instances)),
                    ("documents", routed(coverage, reason)),
                    ("unrouted", number(unrouted)),
                ])
            })
            .collect(),
    )
}

/// The census rows one class of skip was routed to, in census order.
///
/// A row that class never fell on writes no entry, so the member is the routing
/// and not a second copy of the census. The rules are in the order they first
/// skipped over the row and each is named once, because a rule that skipped four
/// instances over one document is one fact for a reader and four lines for
/// nobody.
///
/// The count on each row is named `routings` and not `instances`, and the word
/// is the whole of what tells a reader the two are different populations. An
/// edge-scoped instance is routed to both of its endpoints, so it is one
/// instance and two routings, and a member called `instances` sitting under a
/// sibling `instances` that counts instances would report the same word for two
/// numbers that do not add up together.
fn routed(coverage: &Coverage, reason: &str) -> Json {
    Json::Array(
        coverage
            .documents
            .iter()
            .filter_map(|document| {
                let mut rules: Vec<&'static str> = Vec::new();
                let mut routings = 0;
                for (rule, fell) in &document.skipped {
                    if fell != reason {
                        continue;
                    }
                    routings += 1;
                    if !rules.contains(rule) {
                        rules.push(rule);
                    }
                }
                (routings > 0).then(|| {
                    Json::object([
                        ("path", Json::string(document.path.clone())),
                        (
                            "rules",
                            Json::Array(rules.into_iter().map(Json::string).collect()),
                        ),
                        ("routings", number(routings)),
                    ])
                })
            })
            .collect(),
    )
}

fn document(run: &Run, tree: &str, subject: &Subject<'_>) -> Json {
    let mut members: Vec<(&'static str, Json)> = vec![
        ("version", Json::string(VERSION)),
        ("tool", Json::string(crate::TOOL)),
        (
            "taxonomy",
            Json::object([
                ("package", Json::string(subject.package)),
                ("version", Json::string(subject.version)),
                ("lock", Json::string(subject.lock)),
            ]),
        ),
        ("clock", Json::string(subject.now)),
        // The state this run evaluated, over every row of the census (1.10).
        ("tree", Json::string(tree)),
    ];
    // Above coverage, for the reason the text report puts it above coverage: it
    // is the input that decides which instances reached a verdict at all, and
    // the counts below count the ones that did not.
    if let Some(scoped) = &run.change {
        members.push(("change", change(scoped)));
    }
    // After the change and for its reason: an input a reader needs to know
    // what the findings below leave out (#2101).
    if let Some(filtered) = &run.filter {
        members.push(("filter", filter(filtered)));
    }
    members.extend([
        ("coverage", coverage(&run.coverage, &run.instances)),
        ("rules", Json::Array(run.served.iter().map(rule).collect())),
        (
            "findings",
            Json::Array(reported(run).iter().map(finding).collect()),
        ),
        // The read set, in full, with a digest per input. Checks and cache asks a
        // run to report it beside the findings, and the reader that needs it is
        // a gate holding this verdict against a later tree.
        (
            "read_set",
            Json::Array(
                run.read_set
                    .inputs
                    .iter()
                    .map(|input| {
                        Json::object([
                            ("path", Json::string(input.path.clone())),
                            (
                                "digest",
                                match &input.digest {
                                    Some(digest) => Json::string(digest.clone()),
                                    // Absent rather than empty. A gate can
                                    // decide nothing about an input whose
                                    // content nothing identified, and an empty
                                    // string is a value it could compare.
                                    None => Json::Array(Vec::new()),
                                },
                            ),
                        ])
                    })
                    .collect(),
            ),
        ),
    ]);
    Json::object(members)
}

fn rule(served: &headwater_check::Serves) -> Json {
    let mut members: Vec<(&'static str, Json)> = vec![
        ("rule", Json::string(served.rule)),
        ("scope", Json::string(served.scope.grain().name())),
        ("version", number(served.version as usize)),
        (
            "obligations",
            match &served.obligation {
                Bound::To(one) => Json::Array(vec![Json::string(one.clone())]),
                Bound::Several(many) => {
                    Json::Array(many.iter().map(|one| Json::string(one.clone())).collect())
                }
                Bound::Unnamed => Json::Array(Vec::new()),
            },
        ),
    ];
    // Written for the two rules that carry it, and absent on every other
    // entry: see [`VERSION`] at `1.5`.
    if let Some(compared) = served.compared {
        members.push(("compared", number(compared)));
    }
    Json::object(members)
}

fn finding(entry: &Reported<'_>) -> Json {
    let finding = entry.finding;
    let mut members: Vec<(&'static str, Json)> = vec![
        ("rule", Json::string(finding.rule)),
        ("severity", Json::string(crate::severity(finding.severity))),
    ];
    if let Some(obligation) = &finding.obligation {
        members.push(("obligation", Json::string(obligation.clone())));
    }
    members.push(("path", Json::string(finding.path.clone())));
    members.push(("line", number(finding.line)));
    members.push(("column", number(finding.column)));
    members.push(("message", Json::string(finding.message.clone())));
    members.push(("remediation", Json::string(finding.remediation.clone())));
    members.push(("fixable", Json::Bool(finding.fixable())));
    // What became of it. A consumer that reads this member alone can partition
    // the set three ways, which is the question a CI surface exists to answer.
    members.push((
        "escape",
        match entry.escape {
            Some(escape) => Json::string(escape.name()),
            None => Json::string("none"),
        },
    ));
    // Why a live finding below `error` stops a strict run: the control that
    // blocks it (#2015). Written whether or not `--strict` was passed, because
    // these bytes do not depend on the flag.
    if let Some(control) = entry.blocked_by {
        members.push(("blocked_by", Json::string(control)));
    }
    // The blocking control that leaves this finding out of its gate, because
    // the change touched white space alone (#2100). See [`VERSION`] at `1.8`.
    if let Some(control) = entry.spared_by {
        members.push(("spared_by", Json::string(control)));
    }
    // What the change did to each file the edge reaches, and the count they
    // are read against (#2100, #2028). See [`VERSION`] at `1.8`.
    if let Some(touched) = entry.touched {
        members.push((
            "touched",
            Json::object([
                ("matched", number(touched.matched)),
                ("white_space", Json::Bool(touched.white_space)),
                (
                    "files",
                    Json::Array(
                        touched
                            .touched
                            .iter()
                            .map(|(path, class)| {
                                Json::object([
                                    ("path", Json::string(path.clone())),
                                    ("class", Json::string(class.name())),
                                ])
                            })
                            .collect(),
                    ),
                ),
            ]),
        ));
    }
    if let Some(task) = entry.task {
        members.push((
            "held_by",
            Json::object([
                ("task", Json::string(task.id.clone())),
                ("owner", Json::string(task.owner.clone())),
                ("until", Json::string(task.until.render())),
            ]),
        ));
    }
    if let Some(directive) = entry.directive {
        members.push((
            "hidden_by",
            Json::object([
                ("path", Json::string(directive.path.clone())),
                ("line", number(directive.line)),
                ("reason", Json::string(directive.reason.name())),
                ("until", Json::string(directive.until.render())),
                ("note", Json::string(directive.note.clone())),
            ]),
        ));
    }
    Json::object(members)
}

fn number(value: usize) -> Json {
    Json::Raw(value.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each `verified` pair that names no edge is one object with both paths,
    /// in the order the run holds them (#1631). The recorded fixtures hold
    /// only the empty array.
    #[test]
    fn each_unstated_pair_is_an_object_with_its_document_and_target() {
        let scoped = Scoped {
            named: headwater_check::change::Named::default(),
            unmatched: vec!["lib.sh".to_string()],
            outside: Vec::new(),
            unstated: vec![
                ("docs/a.md".to_string(), "nope.sh".to_string()),
                ("lib.sh".to_string(), "docs/a.md".to_string()),
            ],
            promotions: 0,
        };
        let text = change(&scoped).render_pretty();
        let squeezed: String = text.split_whitespace().collect();
        assert!(
            squeezed.contains(
                "\"unstated\":[{\"document\":\"docs/a.md\",\"target\":\"nope.sh\"},\
                 {\"document\":\"lib.sh\",\"target\":\"docs/a.md\"}]"
            ),
            "{text}"
        );
    }
}
