// SPDX-License-Identifier: Apache-2.0
//! What a `relation_view` declaration may state, read over a lock (#2018,
//! HW-DR-0114).
//!
//! Clause 2 of #2018: the engine takes `relations` on a `relation_view` and on
//! no other kind, and it refuses a chain whose steps do not join. Each case
//! below is one refusal, beside the declaration that it would accept, so that a
//! reader that refused everything fails as surely as one that refused nothing.

use headwater_generate::relation_view::{Format, View};
use headwater_generate::{Kind, Projections};

/// A small taxonomy root: the three kinds of the verification chain, an
/// abstract parent, two anchors and the relations between them, as the
/// `requirement-verification` entry declares them, and one facet for the
/// filter cases of #2379.
const TAXONOMY: &str = "\
facets:
  status: {values: [current, superseded]}
  area: {type: string}
  stage: {values: [{value: open}, {value: closed}]}
kinds:
  governed_document: {abstract: true}
  requirement: {is_a: governed_document}
  acceptance_criterion: {is_a: governed_document}
  verification: {is_a: governed_document}
anchors:
  code_path: {resolver: source-tree}
  check_rule: {resolver: check-rule}
  test_site: {resolver: comment-scan}
relations:
  verified_by: {from: [requirement], to: [acceptance_criterion, check_rule]}
  proven_by: {from: [acceptance_criterion], to: [verification]}
  cited_in: {from: [verification], to: [test_site]}
  traces_to: {from: [governed_document], to: [governed_document, code_path]}
  governs: {from: [governed_document], to: [code_path]}
shelves:
  verified_requirements: {path: docs/requirements/**, kind: requirement}
  verifications: {path: docs/verifications/**, kind: verification}
";

fn read(projections: &str) -> Result<Projections, Vec<String>> {
    let source = format!("{TAXONOMY}projections:\n{projections}");
    let root = headwater_yaml::load(&source)
        .expect("it loads")
        .value
        .as_map()
        .expect("a mapping")
        .clone();
    Projections::read(&root).map_err(|errors| {
        errors
            .into_iter()
            .map(|error| error.message)
            .collect::<Vec<_>>()
    })
}

fn view(relations: &str, extra: &str) -> String {
    format!(
        "  - kind: relation_view\n    for: [verified_requirements]\n    relations: [{relations}]\n    output: docs/matrix.md\n{extra}"
    )
}

fn refused(projections: &str, says: &str) {
    match read(projections) {
        Ok(_) => panic!("accepted, and it should be refused for `{says}`:\n{projections}"),
        Err(errors) => assert!(
            errors.iter().any(|error| error.contains(says)),
            "refused, and no refusal says `{says}`: {errors:?}"
        ),
    }
}

#[test]
fn the_chain_of_the_ruling_reads_and_states_its_steps_and_its_format() {
    let read = read(&view("verified_by, proven_by, cited_in", "")).expect("it reads");
    let [declaration] = read.declared.as_slice() else {
        panic!("one declaration: {:?}", read.declared);
    };
    assert_eq!(declaration.kind, Kind::RelationView);
    assert_eq!(
        declaration.view,
        Some(View {
            relations: vec![
                "verified_by".to_string(),
                "proven_by".to_string(),
                "cited_in".to_string()
            ],
            format: Format::Markdown,
        })
    );
}

/// `relations` on a `shelf_index` is refused, and the same entry without it
/// reads.
#[test]
fn relations_on_another_kind_is_refused() {
    let without =
        "  - kind: shelf_index\n    for: [verifications]\n    output: \"{shelf}/README.md\"\n";
    assert!(read(without).is_ok(), "{:?}", read(without).err());
    refused(
        &format!("{without}    relations: [proven_by]\n"),
        "only a `relation_view` takes `relations`",
    );
}

#[test]
fn a_view_with_no_relations_or_not_one_shelf_is_refused() {
    refused(
        "  - kind: relation_view\n    for: [verified_requirements]\n    output: docs/matrix.md\n",
        "states no `relations`",
    );
    refused(
        "  - kind: relation_view\n    relations: [verified_by]\n    output: docs/matrix.md\n",
        "names 0 shelves",
    );
    refused(
        "  - kind: relation_view\n    for: [verified_requirements, verifications]\n    relations: [verified_by]\n    output: docs/matrix.md\n",
        "names 2 shelves",
    );
}

#[test]
fn a_step_that_names_no_declared_relation_is_refused() {
    refused(
        &view("verified_by, proven_bye", ""),
        "names `proven_bye`, and no relation of that name is declared",
    );
}

/// `verified_by` reaches a criterion and `cited_in` runs from a verification,
/// so no path can take the second step. `verified_by` then `proven_by` joins.
#[test]
fn two_steps_that_do_not_join_are_refused() {
    assert!(read(&view("verified_by, proven_by", "")).is_ok());
    refused(
        &view("verified_by, cited_in", ""),
        "names `verified_by` and then `cited_in`, and they do not join",
    );
}

/// An abstract endpoint joins every kind below it, in both directions:
/// `traces_to` runs from `governed_document`, and a verification is one, and
/// `traces_to` reaches `governed_document`, which may be the criterion that
/// `proven_by` runs from.
#[test]
fn a_step_joins_through_the_kind_a_target_inherits_from() {
    for chain in [
        "verified_by, proven_by, traces_to",
        "verified_by, traces_to, proven_by",
    ] {
        assert!(
            read(&view(chain, "")).is_ok(),
            "{chain}: {:?}",
            read(&view(chain, "")).err()
        );
    }
}

/// A step that reaches only code ends every path, so it is the last step.
/// `governs` last reads, and `governs` before another step is refused.
#[test]
fn a_code_step_before_the_last_step_is_refused() {
    assert!(read(&view("verified_by, proven_by, governs", "")).is_ok());
    refused(
        &view("verified_by, proven_by, governs, traces_to", ""),
        "names `governs` at step 3, and it reaches only code",
    );
}

/// The first step runs from the kind the start shelf holds.
#[test]
fn a_start_shelf_that_does_not_join_the_first_step_is_refused() {
    refused(
        &view("proven_by", ""),
        "starts from the shelf `verified_requirements`, which holds `requirement`",
    );
}

/// A view reads its own `format`, and the output's extension is the format's.
/// `csv` belongs to a view alone.
#[test]
fn the_format_and_the_extension_of_a_view_agree_and_csv_is_a_view_s_alone() {
    let csv = "  - kind: relation_view\n    for: [verified_requirements]\n    relations: [verified_by]\n    output: docs/matrix.csv\n    format: csv\n";
    let read_csv = read(csv).expect("a CSV view reads");
    assert_eq!(
        read_csv.declared[0].view.as_ref().map(|view| view.format),
        Some(Format::Csv)
    );
    refused(
        &view("verified_by", "    format: csv\n"),
        "writes a file ending in `.csv`",
    );
    refused(
        &view("verified_by", "    format: html\n"),
        "`markdown`, `csv` or `json`",
    );
    refused(
        "  - kind: shelf_index\n    for: [verifications]\n    output: docs/verifications/README.csv\n",
        "only a `relation_view` writes a `.csv` file",
    );
}

/// A view's `format: json` is the view's own JSON, and never the export
/// emitter of the same name, so the entry joins no emitter set.
#[test]
fn a_json_view_is_not_an_export_emitter() {
    let json = "  - kind: relation_view\n    for: [verified_requirements]\n    relations: [verified_by]\n    output: docs/matrix.json\n    format: json\n";
    let read = read(json).expect("a JSON view reads");
    assert_eq!(read.declared[0].membership.emitter, None);
    assert_eq!(
        read.declared[0].view.as_ref().map(|view| view.format),
        Some(Format::Json)
    );
}

/// A `filter` on a kind whose emitter never reads one is refused, by index and
/// kind, with the kinds that take one named (#2379, HW-DR-0169). Before this,
/// each of these read, and the file came out as if the filter were not there.
#[test]
fn a_filter_on_a_kind_that_cannot_apply_one_is_refused() {
    let ignoring = [
        Kind::SiteNav,
        Kind::VerbIndex,
        Kind::ConsumerSurface,
        Kind::ProbeResult,
    ];
    for kind in Kind::DECLARABLE {
        let entry = format!(
            "  - kind: {}\n    output: \"out/{}.md\"\n    filter: {{include: {{status: [current]}}}}\n",
            kind.name(),
            kind.name()
        );
        let says = format!("is a `{}` and states `filter`", kind.name());
        match ignoring.contains(&kind) {
            true => refused(
                &entry,
                &format!(
                    "`projections.0` {says}, and only `shelf_index`, `shelf_sections`, \
                     `relation_view`, `agent_rules`, `graph_export` apply a filter"
                ),
            ),
            // A kind that applies a filter, and the two that are not built, may
            // be refused for what else the entry leaves out, never for this.
            false => {
                if let Err(errors) = read(&entry) {
                    assert!(
                        !errors.iter().any(|error| error.contains(&says)),
                        "a `{}` takes a filter: {errors:?}",
                        kind.name()
                    );
                }
            }
        }
    }
}

/// The five kinds that apply a filter read with one, so a reader that refused
/// every filter fails here.
#[test]
fn a_filter_on_a_kind_that_applies_one_reads() {
    let filter = "    filter: {exclude: {status: [superseded]}}\n";
    for entry in [
        format!("  - kind: shelf_index\n    for: [verified_requirements]\n    output: docs/a.md\n{filter}"),
        format!("  - kind: shelf_sections\n    for: [verified_requirements]\n    output: docs/b.md\n{filter}"),
        format!("  - kind: graph_export\n    output: export/c.json\n{filter}"),
        format!("  - kind: agent_rules\n    output: \".claude/rules/{{name}}.md\"\n{filter}"),
        view("verified_by", filter),
    ] {
        let read = read(&entry).unwrap_or_else(|errors| panic!("refused: {errors:?}\n{entry}"));
        assert!(
            !read.declared[0].membership.filter.is_empty(),
            "the filter is kept:\n{entry}"
        );
    }
}

/// A filter clause over a facet the taxonomy does not declare is refused on the
/// three shelf projections and on an `agent_rules`, in both directions, because one misspelling turns a
/// filtered file back into an unfiltered one (#2379). A `graph_export` still
/// reads it, and its export refuses it as `Refusal::Unevaluable`.
#[test]
fn a_filter_over_an_undeclared_facet_is_refused_on_a_shelf_projection() {
    for direction in ["include", "exclude"] {
        let filter = format!("    filter: {{{direction}: {{stauts: [superseded]}}}}\n");
        for entry in [
            format!("  - kind: shelf_index\n    for: [verified_requirements]\n    output: docs/a.md\n{filter}"),
            format!("  - kind: shelf_sections\n    for: [verified_requirements]\n    output: docs/b.md\n{filter}"),
            view("verified_by", &filter),
            format!("  - kind: agent_rules\n    output: \".claude/rules/{{name}}.md\"\n{filter}"),
        ] {
            refused(
                &entry,
                &format!(
                    "`projections.0.filter.{direction}` names the facet `stauts`, and this \
                     taxonomy declares no such facet"
                ),
            );
        }
        let export = format!("  - kind: graph_export\n    output: export/c.json\n{filter}");
        let read = read(&export).unwrap_or_else(|errors| panic!("refused: {errors:?}"));
        assert_eq!(read.declared[0].kind, Kind::GraphExport);
    }
}

/// A `tombstone`, a `format` or a `for` on a kind whose emitter never reads it
/// is refused, by index and kind, with the kinds that take it named (#2397).
/// Before this each read, and the file came out as if the key were not there.
/// A kind that reads the key, and the two that are not built, may be refused
/// for what else the entry leaves out, never for this.
#[test]
fn a_key_on_a_kind_that_does_not_read_it_is_refused() {
    let unbuilt = [Kind::Template, Kind::Transcription];
    let cases: [(&str, &str, &[Kind], &str); 3] = [
        (
            "tombstone",
            "    tombstone: sealed\n",
            &[Kind::GraphExport],
            "only a `graph_export` takes `tombstone`",
        ),
        (
            "format",
            "    format: json\n",
            &[Kind::GraphExport, Kind::RelationView],
            "only a `graph_export` and a `relation_view` take `format`",
        ),
        (
            "for",
            "    for: [verified_requirements]\n",
            &[
                Kind::ShelfIndex,
                Kind::ShelfSections,
                Kind::RelationView,
                Kind::AgentRules,
                Kind::SiteNav,
                Kind::GraphExport,
                Kind::ProbeResult,
                Kind::VerbIndex,
            ],
            "a `consumer_surface` reads no shelf",
        ),
    ];
    for (key, line, readers, remedy) in cases {
        for kind in Kind::DECLARABLE {
            let entry = format!(
                "  - kind: {}\n    output: \"out/{}.md\"\n{line}",
                kind.name(),
                kind.name()
            );
            let says = format!("is a `{}` and states `{key}`", kind.name());
            match readers.contains(&kind) || unbuilt.contains(&kind) {
                true => {
                    if let Err(errors) = read(&entry) {
                        assert!(
                            !errors.iter().any(|error| error.contains(&says)),
                            "a `{}` takes `{key}`: {errors:?}",
                            kind.name()
                        );
                    }
                }
                false => refused(&entry, &format!("`projections.0` {says}, and {remedy}")),
            }
        }
    }
    // The remedy names the move, because a grain on a shelf entry used to reach
    // the export of its profile.
    refused(
        "  - kind: shelf_index\n    for: [verifications]\n    output: docs/a.md\n    profile: partner\n    tombstone: sealed\n",
        "State it on the `graph_export` of the same `profile`",
    );
}

/// A filter value the facet does not declare is refused in both directions, on
/// the three shelf projections, on an `agent_rules` (#2989) and on a
/// `graph_export` (#2397). The declared
/// set is read in both forms a resolved taxonomy writes, a scalar and a block
/// with `value`, and a facet that declares no `values` is an open set.
#[test]
fn a_filter_value_the_facet_does_not_declare_is_refused() {
    for direction in ["include", "exclude"] {
        // The undeclared value alone, and after a declared one, so that a
        // check of the first value only fails here.
        for (facet, list, value, declares) in [
            (
                "status",
                "supersedd",
                "supersedd",
                "`current`, `superseded`",
            ),
            (
                "status",
                "current, supersedd",
                "supersedd",
                "`current`, `superseded`",
            ),
            ("stage", "shut", "shut", "`open`, `closed`"),
            ("stage", "open, closed, shut", "shut", "`open`, `closed`"),
        ] {
            let filter = format!("    filter: {{{direction}: {{{facet}: [{list}]}}}}\n");
            for entry in [
                format!("  - kind: shelf_index\n    for: [verified_requirements]\n    output: docs/a.md\n{filter}"),
                format!("  - kind: shelf_sections\n    for: [verified_requirements]\n    output: docs/b.md\n{filter}"),
                view("verified_by", &filter),
                format!("  - kind: agent_rules\n    output: \".claude/rules/{{name}}.md\"\n{filter}"),
                format!("  - kind: graph_export\n    output: export/c.json\n{filter}"),
            ] {
                refused(
                    &entry,
                    &format!(
                        "`projections.0.filter.{direction}` names the value `{value}` of the \
                         facet `{facet}`, which declares only {declares}"
                    ),
                );
            }
        }
        // A declared value in either form, and any value of an open facet, read.
        for clause in ["status: [superseded]", "stage: [closed]", "area: [billing]"] {
            let filter = format!("    filter: {{{direction}: {{{clause}}}}}\n");
            for entry in [
                format!("  - kind: shelf_index\n    for: [verified_requirements]\n    output: docs/a.md\n{filter}"),
                format!("  - kind: graph_export\n    output: export/c.json\n{filter}"),
            ] {
                read(&entry).unwrap_or_else(|errors| panic!("refused: {errors:?}\n{entry}"));
            }
        }
    }
}

/// A shelf projection in a named profile that states no filter takes the
/// profile's filter at read, so every emitter and the opening sentence of a
/// view see it. One in `default` takes none, and a `graph_export` keeps the
/// filter it states (#2397).
#[test]
fn a_shelf_projection_takes_the_filter_of_its_named_profile_at_read() {
    let export = "  - kind: graph_export\n    profile: partner\n    output: export/p.json\n    filter: {exclude: {status: [superseded]}}\n";
    let shelf = "  - kind: shelf_index\n    profile: partner\n    for: [verifications]\n    output: docs/p.md\n";
    let sections = "  - kind: shelf_sections\n    profile: partner\n    for: [verifications]\n    output: docs/q.md\n";
    let view = "  - kind: relation_view\n    profile: partner\n    for: [verified_requirements]\n    relations: [verified_by]\n    output: docs/r.md\n";
    let read = read(&format!("{export}{shelf}{sections}{view}"))
        .unwrap_or_else(|errors| panic!("refused: {errors:?}"));
    assert!(!read.declared[0].membership.filter.is_empty());
    for (at, kind) in [
        (1, "shelf_index"),
        (2, "shelf_sections"),
        (3, "relation_view"),
    ] {
        assert_eq!(
            read.declared[at].membership.filter, read.declared[0].membership.filter,
            "the `{kind}` in `partner` takes the profile's filter"
        );
    }

    let default = "  - kind: shelf_sections\n    for: [verifications]\n    output: docs/s.md\n    filter: {exclude: {status: [superseded]}}\n  - kind: shelf_index\n    for: [verifications]\n    output: docs/d.md\n";
    let read_default = accepted(default);
    assert!(
        read_default.declared[1].membership.filter.is_empty(),
        "`default` passes no filter on to a shelf projection"
    );
}

/// An inherited clause over an undeclared facet is refused on the entry that
/// inherits it, and the refusal says the filter is the profile's. A filter on a
/// `graph_export` has its facet name read by the export alone, so without this
/// the index would admit nothing at exit 0 (#2397).
#[test]
fn an_inherited_filter_over_an_undeclared_facet_is_refused_on_the_shelf_entry() {
    let export = "  - kind: graph_export\n    profile: partner\n    output: export/p.json\n    filter: {include: {stauts: [current]}}\n";
    let shelf = "  - kind: shelf_index\n    profile: partner\n    for: [verifications]\n    output: docs/p.md\n";
    read(export).unwrap_or_else(|errors| panic!("the export alone reads: {errors:?}"));
    refused(
        &format!("{export}{shelf}"),
        "`projections.1` takes the filter of the profile `partner`, and its `include` names the \
         facet `stauts`",
    );
}

fn accepted(projections: &str) -> Projections {
    read(projections).unwrap_or_else(|errors| panic!("refused: {errors:?}\n{projections}"))
}
