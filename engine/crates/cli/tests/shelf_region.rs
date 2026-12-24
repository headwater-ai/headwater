// SPDX-License-Identifier: Apache-2.0
//! A `shelf_sections` projection that states `region` fills one marked region
//! of an authored document with the whole body of each document on its shelf,
//! and the rest of the file stays as its author wrote it (#2370, HW-DR-0181).
//!
//! Every case starts from one tree: the stub root, an authored decision
//! `docs/decisions/0002-the-widget-requirements.md` whose `## Decision`
//! section holds the markers of the region `requirements`, and two
//! requirements on the `verified_requirements` shelf. Each requirement carries
//! a `### Rationale` sub-heading, a link to the other requirement and a link
//! to its own `#rationale`. The overlay declares the projection as an adopter
//! writes it.
//!
//! The decisive case is the first: `generate` fills the region and leaves
//! every other byte, `--check` holds it, an edit outside the region is never
//! stale, and an edit of one byte inside it is.

use crate::common;
use common::Root;

/// The authored file that holds the region.
const SPEC: &str = "docs/decisions/0002-the-widget-requirements.md";

/// The two requirements, in identifier order.
const A: &str = "docs/requirements/0001-the-widget-starts-on-demand.md";
const B: &str = "docs/requirements/0002-the-widget-stops-at-low-level.md";

/// The region markers, as the author writes them.
const OPEN: &str = "<!-- headwater:region requirements -->";
const CLOSE: &str = "<!-- headwater:endregion requirements -->";

/// The declaration, as an adopter writes it.
const DECLARED: &str = "    - kind: shelf_sections\n      for: [verified_requirements]\n      output: docs/decisions/0002-the-widget-requirements.md\n      region: requirements\n";

/// The relation the adopter's requirements declare to their specification.
const SATISFIES: &str = "  relations.satisfies:\n    family: evidence\n    from: [requirement]\n    to:   [governed_document]\n    cardinality: many\n    created_by: author\n";

/// The authored decision, with `region` standing under its `## Requirements`
/// heading between its prose.
fn spec(region: &str) -> String {
    format!(
        "---\nid: HW-DR-0002\ntitle: The widget requirements\nstatus: current\n\
         status_since: 2026-08-01\nlast_verified: 2026-08-01\n\
         summary: The widget meets each requirement on its shelf.\nprovenance:\n  \
         warrant: asserted\n  agency: human\n  evidence_basis: unevidenced\n---\n\n\
         # The widget requirements\n\n## Context\n\nThe widget is a small pump. Its \
         requirements live on their own shelf.\n\n## Decision\n\nThe widget meets the \
         requirements below.\n\n## Requirements\n\n{region}\n## Consequences\n\nA reader finds every \
         requirement in one page.\n"
    )
}

/// The region as an author first writes it: the two markers and nothing
/// between them.
fn empty() -> String {
    format!("{OPEN}\n{CLOSE}\n")
}

/// One requirement, which traces to the decision and links the requirement
/// `other` and its own rationale. `extra` stands at the end of its context.
fn requirement(id: &str, title: &str, other: &str, extra: &str) -> String {
    format!(
        "---\nid: {id}\nstatus: current\nstatus_since: 2026-08-01\n\
         summary: \"{title}, so the tank holds its level.\"\nlast_verified: 2026-08-01\n\
         title: \"{title}\"\nprovenance:\n  warrant: asserted\n  agency: human\n  \
         evidence_basis: unevidenced\nrelations:\n  satisfies:\n    - HW-DR-0002\n---\n\n\
         # {title}\n\n## Context\n\nThe pump serves one tank. The [other requirement]({other}) \
         states the other half, and the [rationale](#rationale) says why.{extra}\n\n\
         ### Rationale\n\nA tank that overflows floods the room.\n\n## Requirement\n\n\
         {title}.\n\n## Verification\n\nA bench test shows it.\n"
    )
}

/// The stub root with the decision, the two requirements, their claims and,
/// where `declare` is set, the region projection. `region` is what stands
/// between the decision's prose, and `extra_a` is appended to the context of
/// the first requirement.
fn root(label: &str, region: &str, declare: bool, extra_a: &str) -> Root {
    let region = region.to_string();
    let extra_a = extra_a.to_string();
    Root::shaped(label, move |at| {
        let write = |path: &str, text: &str| {
            let to = at.join(path);
            std::fs::create_dir_all(to.parent().expect("it has a parent"))
                .expect("the directory is made");
            std::fs::write(to, text).expect("the file writes");
        };
        write(SPEC, &spec(&region));
        write(
            A,
            &requirement(
                "HW-REQ-0001",
                "The widget starts on demand",
                "0002-the-widget-stops-at-low-level.md",
                &extra_a,
            ),
        );
        write(
            B,
            &requirement(
                "HW-REQ-0002",
                "The widget stops at low level",
                "0001-the-widget-starts-on-demand.md",
                "",
            ),
        );
        // The claim files, so that `identifier.claim.missing`, an error, does
        // not stand in for the finding a case reads. The stub root's own
        // decision carries none, so it is claimed here too.
        write(
            ".headwater/ids/decision_id/HW-DR-0001",
            "docs/decisions/0001-the-warrant-a-person-set.md\n",
        );
        write(
            ".headwater/ids/decision_id/HW-DR-0002",
            &format!("{SPEC}\n"),
        );
        write(
            ".headwater/ids/requirement_id/HW-REQ-0001",
            &format!("{A}\n"),
        );
        write(
            ".headwater/ids/requirement_id/HW-REQ-0002",
            &format!("{B}\n"),
        );
        // The adopter's edge: a requirement `satisfies` the specification
        // it belongs to. The standard package declares no such relation, so
        // the overlay adds it, as the adopter's overlay does.
        let overlay = at.join(".headwater/overlay.yml");
        let text = std::fs::read_to_string(&overlay).expect("the overlay reads");
        assert!(text.contains("\nadd:\n"), "the overlay adds declarations");
        std::fs::write(
            &overlay,
            text.replacen("\nadd:\n", &format!("\nadd:\n{SATISFIES}"), 1),
        )
        .expect("the overlay writes");
        if declare {
            let text = std::fs::read_to_string(&overlay).expect("the overlay reads");
            let from = "\n  projections:\n";
            assert!(text.contains(from), "the overlay declares projections");
            std::fs::write(
                &overlay,
                text.replacen(from, &format!("{from}{DECLARED}"), 1),
            )
            .expect("the overlay writes");
        }
    })
}

/// Both streams of a run, for a failure message.
fn text(ran: &common::Ran) -> String {
    format!("stdout:\n{}\nstderr:\n{}", ran.out, ran.err)
}

fn read(root: &Root, path: &str) -> String {
    std::fs::read_to_string(root.at.join(path)).expect("the file reads")
}

fn write(root: &Root, path: &str, text: &str) {
    std::fs::write(root.at.join(path), text).expect("the file writes");
}

/// The bytes between the two marker lines of `file`.
fn region_of(file: &str) -> &str {
    let open = file.find(OPEN).expect("the region opens") + OPEN.len() + 1;
    let close = file.find(CLOSE).expect("the region closes");
    &file[open..close]
}

/// The bytes outside the region of `file`: everything before the opening
/// marker line and everything from the closing one.
fn outside(file: &str) -> String {
    let open = file.find(OPEN).expect("the region opens") + OPEN.len() + 1;
    let close = file.find(CLOSE).expect("the region closes");
    format!("{}{}", &file[..open], &file[close..])
}

/// The reported findings of a check run on `path` whose text holds `needle`.
/// A finding is a line that opens with two spaces and the path, and the
/// deeper lines under it. A finding that a directive suppressed is listed
/// with `not reported`, and it is not counted.
fn findings_on(ran: &common::Ran, path: &str, needle: &str) -> usize {
    let head = format!("  {path}:");
    let mut count = 0;
    let mut open: Option<String> = None;
    for line in ran.out.lines() {
        if line.starts_with("  ") && !line.starts_with("   ") {
            if let Some(finding) = open.take() {
                count += usize::from(reported(&finding, needle));
            }
            if line.starts_with(&head) {
                open = Some(String::new());
            }
            continue;
        }
        if let Some(finding) = open.as_mut() {
            finding.push_str(line);
            finding.push('\n');
        }
    }
    count + open.map_or(0, |finding| usize::from(reported(&finding, needle)))
}

fn reported(finding: &str, needle: &str) -> bool {
    finding.contains(needle) && !finding.contains("not reported")
}

/// The decisive case (HW-DR-0181).
#[test]
fn a_region_is_filled_held_and_only_its_own_bytes_are_stale() {
    let root = root("filled", &empty(), true, "");
    let before = read(&root, SPEC);

    let generated = root.run(&["generate"]);
    assert_eq!(generated.code, Some(0), "{}", text(&generated));
    let after = read(&root, SPEC);
    assert_eq!(
        outside(&after),
        outside(&before),
        "no byte outside the region moves"
    );
    let region = region_of(&after);
    // One entry for each requirement, one level below `## Decision`, in the
    // reading order, each with its pointer line and its whole body.
    let a = region
        .find("\n### The widget starts on demand\n")
        .unwrap_or_else(|| panic!("the first entry\n{region}"));
    let b = region
        .find("\n### The widget stops at low level\n")
        .unwrap_or_else(|| panic!("the second entry\n{region}"));
    assert!(a < b, "the reading order\n{region}");
    assert!(
        region.contains("[HW-REQ-0001](../requirements/0001-the-widget-starts-on-demand.md) — The widget starts on demand, so the tank holds its level."),
        "the pointer line\n{region}"
    );
    // The body moves down: its title to level 4, its sections to 5, its
    // rationale to 6.
    for heading in [
        "\n#### The widget starts on demand\n",
        "\n##### Context\n",
        "\n###### Rationale\n",
        "\n##### Verification\n",
        "A tank that overflows floods the room.",
    ] {
        assert_eq!(
            region.matches(heading).count(),
            match heading.starts_with("\n####") {
                true if heading.contains("starts") => 1,
                _ => 2,
            },
            "{heading:?}\n{region}"
        );
    }
    assert!(
        !region.contains("\nid: "),
        "no front matter is copied\n{region}"
    );

    let held = root.run(&["generate", "--check"]);
    assert_eq!(held.code, Some(0), "{}", text(&held));

    // An edit outside the region is the author's, and never stale.
    write(
        &root,
        SPEC,
        &after.replace(
            "The widget is a small pump.",
            "The widget is a very small pump.",
        ),
    );
    let outside_edit = root.run(&["generate", "--check"]);
    assert_eq!(outside_edit.code, Some(0), "{}", text(&outside_edit));

    // One byte inside the region is stale, and the line names the region.
    let edited = read(&root, SPEC).replacen("floods the room", "floods the rooms", 1);
    write(&root, SPEC, &edited);
    let inside_edit = root.run(&["generate", "--check"]);
    assert_eq!(inside_edit.code, Some(1), "{}", text(&inside_edit));
    assert!(
        text(&inside_edit).contains(&format!("{SPEC}#requirements")),
        "{}",
        text(&inside_edit)
    );

    // A write puts the region back and leaves the author's edit outside it.
    let rewritten = root.run(&["generate"]);
    assert_eq!(rewritten.code, Some(0), "{}", text(&rewritten));
    let again = read(&root, SPEC);
    assert_eq!(region_of(&again), region, "the region is written back");
    assert!(
        again.contains("The widget is a very small pump."),
        "{again}"
    );

    // The third direction: an edit to a source makes the region stale, so the
    // region is derived and not a snapshot somebody typed.
    write(
        &root,
        A,
        &read(&root, A).replace("floods the room", "floods the plant room"),
    );
    let source_edit = root.run(&["generate", "--check"]);
    assert_eq!(source_edit.code, Some(1), "{}", text(&source_edit));
    assert!(
        text(&source_edit).contains(&format!("{SPEC}#requirements")),
        "{}",
        text(&source_edit)
    );
    let regenerated = root.run(&["generate"]);
    assert_eq!(regenerated.code, Some(0), "{}", text(&regenerated));
    assert!(
        region_of(&read(&root, SPEC)).contains("floods the plant room"),
        "the region follows its source"
    );
}

/// A `shelf_sections` with no `region` writes the whole file it wrote before
/// the member existed, so an authored file at its output is still refused.
#[test]
fn a_region_declaration_writes_between_the_markers_and_never_the_whole_file() {
    let root = root("whole", &empty(), true, "");
    let generated = root.run(&["generate"]);
    assert_eq!(generated.code, Some(0), "{}", text(&generated));
    let after = read(&root, SPEC);
    assert!(
        after.starts_with("---\nid: HW-DR-0002\n"),
        "the file keeps its front matter and gains no marker\n{after}"
    );
    assert!(!after.contains("headwater:generated"), "{after}");
}

/// The pointer line of one entry: the first line that links `path`.
fn pointer_line<'a>(page: &'a str, path: &str) -> &'a str {
    page.lines()
        .find(|line| line.contains(&format!("{path})")) && line.starts_with('['))
        .unwrap_or_else(|| panic!("a pointer line for `{path}`\n{page}"))
}

/// The decisive case of #2551 for the mark: a whole `shelf_sections` file and
/// a region both mark every state that is not live on the pointer line, and
/// never in the heading, because a citation names the heading. A draft and a
/// terminal document are marked, and a live one is not. The kind takes no
/// `show`, so nothing in the declaration asks for the mark.
#[test]
fn a_shelf_sections_file_and_a_region_mark_every_state_that_is_not_live() {
    let root = root("marks", &empty(), true, "");
    // Two more requirements beside the two live ones: one at the initial
    // state and one at a terminal state. The first requirement stays at
    // `current`.
    for (path, id, title, state) in [
        (
            "docs/requirements/0003-the-widget-reports-its-level.md",
            "HW-REQ-0003",
            "The widget reports its level",
            "draft",
        ),
        (
            "docs/requirements/0004-the-widget-rings-a-bell.md",
            "HW-REQ-0004",
            "The widget rings a bell",
            "deprecated",
        ),
    ] {
        let text = requirement(id, title, "0001-the-widget-starts-on-demand.md", "").replacen(
            "status: current\n",
            &format!("status: {state}\n"),
            1,
        );
        assert!(text.contains(&format!("status: {state}\n")), "{text}");
        write(&root, path, &text);
        write(
            &root,
            &format!(".headwater/ids/requirement_id/{id}"),
            &format!("{path}\n"),
        );
    }
    // The whole file, declared beside the region over the same shelf.
    let overlay = read(&root, ".headwater/overlay.yml");
    assert!(overlay.contains(DECLARED), "the region is declared");
    write(
        &root,
        ".headwater/overlay.yml",
        &overlay.replacen(
            DECLARED,
            &format!(
                "{DECLARED}    - kind: shelf_sections\n      for: [verified_requirements]\n      output: docs/registers/requirements.md\n"
            ),
            1,
        ),
    );
    let resolved = root.run(&["taxonomy", "resolve"]);
    assert_eq!(resolved.code, Some(0), "{}", text(&resolved));
    let generated = root.run(&["generate"]);
    assert_eq!(generated.code, Some(0), "{}", text(&generated));

    let whole = read(&root, "docs/registers/requirements.md");
    let spec = read(&root, SPEC);
    for (form, page, base) in [
        ("whole file", whole.as_str(), "../requirements/"),
        ("region", region_of(&spec), "../requirements/"),
    ] {
        let draft = pointer_line(page, &format!("{base}0003-the-widget-reports-its-level.md"));
        assert!(
            draft.starts_with(&format!(
                "[HW-REQ-0003]({base}0003-the-widget-reports-its-level.md) (draft) — "
            )),
            "{form}: a draft is marked on its pointer line\n{draft}"
        );
        let live = pointer_line(page, &format!("{base}0001-the-widget-starts-on-demand.md"));
        assert!(
            live.starts_with(&format!(
                "[HW-REQ-0001]({base}0001-the-widget-starts-on-demand.md) — "
            )),
            "{form}: a live document carries no mark\n{live}"
        );
        let ended = pointer_line(page, &format!("{base}0004-the-widget-rings-a-bell.md"));
        assert!(
            ended.starts_with(&format!(
                "[HW-REQ-0004]({base}0004-the-widget-rings-a-bell.md) (deprecated) — "
            )),
            "{form}: a terminal document keeps its mark\n{ended}"
        );
        // The heading is an anchor that a citation names, so no state
        // reaches it.
        let headings: Vec<&str> = page.lines().filter(|line| line.starts_with('#')).collect();
        assert!(
            headings
                .iter()
                .any(|line| line.ends_with(" The widget reports its level")),
            "{form}: the draft has its heading\n{headings:?}"
        );
        for heading in headings {
            assert!(
                !heading.contains("(draft)") && !heading.contains("(deprecated)"),
                "{form}: no mark in a heading: {heading}"
            );
        }
    }

    let held = root.run(&["generate", "--check"]);
    assert_eq!(held.code, Some(0), "{}", text(&held));
}

/// A state with no role is not live, so it is marked too (#2551). The overlay
/// adds the value `parked` with no role, its guidance, and the transitions
/// that reach and leave it. A whole file and the region both write
/// ` (parked)` on the pointer line of a requirement at that state, and a
/// `current` entry beside it stays unmarked.
#[test]
fn a_shelf_sections_file_and_a_region_mark_a_state_that_has_no_role() {
    let root = root("role-less", &empty(), true, "");
    let path = "docs/requirements/0003-the-widget-reports-its-level.md";
    let parked = requirement(
        "HW-REQ-0003",
        "The widget reports its level",
        "0001-the-widget-starts-on-demand.md",
        "",
    )
    .replacen("status: current\n", "status: parked\n", 1);
    assert!(parked.contains("status: parked\n"), "{parked}");
    write(&root, path, &parked);
    write(
        &root,
        ".headwater/ids/requirement_id/HW-REQ-0003",
        &format!("{path}\n"),
    );

    let overlay = read(&root, ".headwater/overlay.yml");
    assert!(overlay.contains(DECLARED), "the region is declared");
    assert_eq!(overlay.matches("\nadd:\n").count(), 1, "{overlay}");
    assert_eq!(overlay.matches("\nadd_to:\n").count(), 1, "{overlay}");
    let overlay = overlay
        .replacen(
            DECLARED,
            &format!(
                "{DECLARED}    - kind: shelf_sections\n      for: [verified_requirements]\n      output: docs/registers/requirements.md\n"
            ),
            1,
        )
        .replacen(
            "\nadd:\n",
            "\nadd:\n  facets.status.guidance.parked: the document waits, and nothing may rely on it\n  regimes.lifecycle.standard.transitions.parked: [current]\n",
            1,
        )
        .replacen(
            "\nadd_to:\n",
            "\nadd_to:\n  vocabularies.lifecycle_state:\n    - {value: parked}\n  regimes.lifecycle.standard.transitions.draft: [parked]\n",
            1,
        );
    write(&root, ".headwater/overlay.yml", &overlay);
    let resolved = root.run(&["taxonomy", "resolve"]);
    assert_eq!(resolved.code, Some(0), "{}", text(&resolved));
    let generated = root.run(&["generate"]);
    assert_eq!(generated.code, Some(0), "{}", text(&generated));

    let whole = read(&root, "docs/registers/requirements.md");
    let spec = read(&root, SPEC);
    for (form, page) in [("whole file", whole.as_str()), ("region", region_of(&spec))] {
        let line = pointer_line(page, "../requirements/0003-the-widget-reports-its-level.md");
        assert!(
            line.starts_with(
                "[HW-REQ-0003](../requirements/0003-the-widget-reports-its-level.md) (parked) — "
            ),
            "{form}: a state with no role is marked on its pointer line\n{line}"
        );
        let live = pointer_line(page, "../requirements/0001-the-widget-starts-on-demand.md");
        assert!(
            live.starts_with(
                "[HW-REQ-0001](../requirements/0001-the-widget-starts-on-demand.md) — "
            ),
            "{form}: a live document carries no mark\n{live}"
        );
    }
}

/// Each marker defect is refused, names the declaration, fails a write and a
/// check, and leaves the file byte for byte as it was.
#[test]
fn a_region_whose_markers_are_missing_doubled_or_out_of_order_is_refused_and_untouched() {
    let cases = [
        ("missing", String::new(), "holds no region `requirements`"),
        (
            "opens-twice",
            format!("{OPEN}\n{OPEN}\n{CLOSE}\n"),
            "opens twice",
        ),
        (
            "closes-twice",
            format!("{OPEN}\n{CLOSE}\n{CLOSE}\n"),
            "closes twice",
        ),
        (
            "out-of-order",
            format!("{CLOSE}\n{OPEN}\n"),
            "closes before it opens",
        ),
    ];
    for (label, region, reason) in cases {
        let root = root(label, &region, true, "");
        let before = read(&root, SPEC);
        for arguments in [&["generate"][..], &["generate", "--check"][..]] {
            let ran = root.run(arguments);
            assert_eq!(ran.code, Some(1), "{label} {arguments:?}\n{}", text(&ran));
            let said = text(&ran);
            assert!(said.contains(reason), "{label} {arguments:?}\n{said}");
            assert!(
                said.contains("`shelf_sections` declaration with output `docs/decisions/0002-the-widget-requirements.md` and region `requirements`"),
                "{label} {arguments:?}: the refusal names the declaration\n{said}"
            );
            assert_eq!(read(&root, SPEC), before, "{label} {arguments:?}");
        }
    }
}

/// A region projection never makes a file, and never writes into a file that
/// carries the generated-file marker.
#[test]
fn a_region_in_a_file_that_is_absent_or_generated_is_refused() {
    let root = root("absent", &empty(), true, "");
    std::fs::remove_file(root.at.join(SPEC)).expect("the decision is removed");
    let ran = root.run(&["generate"]);
    assert_eq!(ran.code, Some(1), "{}", text(&ran));
    assert!(text(&ran).contains("never makes a file"), "{}", text(&ran));
    assert!(!root.at.join(SPEC).exists(), "no file is made");

    let root = self::root("marked", &empty(), true, "");
    let marked = read(&root, SPEC).replacen(
        "---\nid: HW-DR-0002\n",
        "---\n\"headwater:generated\": shelf_sections\nid: HW-DR-0002\n",
        1,
    );
    write(&root, SPEC, &marked);
    let ran = root.run(&["generate", "--check"]);
    assert_eq!(ran.code, Some(1), "{}", text(&ran));
    assert!(
        text(&ran).contains("carries the generated-file marker"),
        "{}",
        text(&ran)
    );
    assert_eq!(read(&root, SPEC), marked);
}

/// A defect in a copied body is reported once, on its source, and `--fix`
/// corrects the source and writes nothing inside the region.
#[test]
fn a_finding_in_a_copied_body_is_reported_once_on_its_source() {
    let root = root(
        "once",
        &empty(),
        true,
        " The behaviour of the pump is grey.",
    );
    let generated = root.run(&["generate"]);
    assert_eq!(generated.code, Some(0), "{}", text(&generated));
    let filled = read(&root, SPEC);
    assert!(region_of(&filled).contains("behaviour"), "{filled}");

    let checked = root.run(&["check"]);
    let on_source = findings_on(&checked, A, "behaviour");
    assert_eq!(on_source, 1, "{}", text(&checked));
    let on_copy = findings_on(&checked, SPEC, "behaviour");
    assert_eq!(on_copy, 0, "{}", text(&checked));

    let fixed = root.run(&["check", "--fix"]);
    assert!(
        read(&root, A).contains("The behavior of the pump"),
        "{}",
        text(&fixed)
    );
    assert_eq!(
        read(&root, SPEC),
        filled,
        "--fix writes nothing in the region"
    );
}

/// A `scope=file` directive copied out of a source suppresses nothing in the
/// authored prose of the file the copy lands in.
#[test]
fn a_copied_file_directive_suppresses_nothing_in_the_authored_prose() {
    let directive = "\n\n<!-- headwater allow=language.controlled.not_met scope=file until=2027-12-31 reason=false_positive note=a copy -->";
    let root = root("directive", &empty(), true, directive);
    let generated = root.run(&["generate"]);
    assert_eq!(generated.code, Some(0), "{}", text(&generated));
    let filled = read(&root, SPEC);
    assert!(region_of(&filled).contains("scope=file"), "{filled}");
    write(
        &root,
        SPEC,
        &filled.replace(
            "The widget is a small pump.",
            "The widget is a small pump in a grey behaviour.",
        ),
    );
    let checked = root.run(&["check"]);
    let found = findings_on(&checked, SPEC, "behaviour");
    assert_eq!(found, 1, "{}", text(&checked));

    // The control arm: with the declaration gone the region is the author's
    // prose, so the same directive is read and suppresses the finding. A
    // directive that suppressed nothing anywhere would pass the case above.
    let overlay = read(&root, ".headwater/overlay.yml");
    write(
        &root,
        ".headwater/overlay.yml",
        &overlay.replacen(DECLARED, "", 1),
    );
    let resolved = root.run(&["taxonomy", "resolve"]);
    assert_eq!(resolved.code, Some(0), "{}", text(&resolved));
    let checked = root.run(&["check"]);
    let found = findings_on(&checked, SPEC, "behaviour");
    assert_eq!(found, 0, "{}", text(&checked));
}

/// The links of a copy resolve, and the proof runs with the declaration gone,
/// so that the region is the author's prose and every rule reads it. A filter
/// that hid every finding in the region would pass with the declaration
/// there, and cannot pass here.
#[test]
fn the_links_of_a_copy_resolve_with_the_declaration_removed() {
    let root = root("links", &empty(), true, "");
    let generated = root.run(&["generate"]);
    assert_eq!(generated.code, Some(0), "{}", text(&generated));
    let filled = read(&root, SPEC);
    let region = region_of(&filled);
    // Each fragment link points at its own source, so two copies of one
    // sub-heading leave no citation that names the wrong one.
    for link in [
        "(../requirements/0001-the-widget-starts-on-demand.md#rationale)",
        "(../requirements/0002-the-widget-stops-at-low-level.md#rationale)",
        "(../requirements/0002-the-widget-stops-at-low-level.md)",
        "(../requirements/0001-the-widget-starts-on-demand.md)",
    ] {
        assert!(region.contains(link), "{link}\n{region}");
    }

    let overlay = read(&root, ".headwater/overlay.yml");
    write(
        &root,
        ".headwater/overlay.yml",
        &overlay.replacen(DECLARED, "", 1),
    );
    let resolved = root.run(&["taxonomy", "resolve"]);
    assert_eq!(resolved.code, Some(0), "{}", text(&resolved));
    let checked = root.run(&["check"]);
    let unresolved = findings_on(&checked, SPEC, "link.");
    assert_eq!(unresolved, 0, "{}", text(&checked));
    // The rules did read the region: a defect written into it is found once
    // the declaration is gone.
    write(
        &root,
        SPEC,
        &filled.replacen("floods the room", "floods the behaviour room", 1),
    );
    let checked = root.run(&["check"]);
    let found = findings_on(&checked, SPEC, "behaviour");
    assert_eq!(found, 1, "{}", text(&checked));
}

/// A note in a folder that holds neither a requirement nor the decision, so
/// the path to it from a requirement is not the path to it from the decision.
const NOTE: &str = "docs/requirements/notes/pump.md";

/// The context of the first requirement for the two cases below: a reference
/// link, a shortcut link and an external reference link, with their
/// definitions after the paragraph.
const REFERENCES: &str = " See [the pump note][r], [r] and [the RFC][x].\n\n[r]: notes/pump.md \"T\"\n[x]: https://www.rfc-editor.org/rfc/rfc9110";

/// The count of `\n` bytes in `text` that no `\r` precedes.
fn bare_line_feeds(text: &str) -> usize {
    let bytes = text.as_bytes();
    (0..bytes.len())
        .filter(|at| bytes[*at] == b'\n' && (*at == 0 || bytes[*at - 1] != b'\r'))
        .count()
}

/// The tree of the two cases below after one `generate`: the decision written
/// with the line end `line_end` in every line, and the first requirement with
/// [`REFERENCES`]. Returns the decision before and after the run.
fn referenced(label: &str, line_end: &str) -> (Root, String, String) {
    let root = root(label, &empty(), true, REFERENCES);
    std::fs::create_dir_all(root.at.join(NOTE).parent().expect("it has a parent"))
        .expect("the directory is made");
    write(&root, NOTE, "# The pump\n\nA note.\n");
    let before = read(&root, SPEC).replace('\n', line_end);
    write(&root, SPEC, &before);
    let generated = root.run(&["generate"]);
    assert_eq!(generated.code, Some(0), "{}", text(&generated));
    let after = read(&root, SPEC);
    (root, before, after)
}

/// The decisive case of #2552, first half: a region takes the line end of its
/// opening marker line. A file that is CRLF only stays CRLF only, `--check`
/// holds the region it wrote, and the LF file gets the bytes it got before.
#[test]
fn a_region_of_a_crlf_file_is_written_with_crlf_and_held() {
    let (root, before, after) = referenced("crlf", "\r\n");
    assert_eq!(bare_line_feeds(&before), 0, "the case starts CRLF only");
    assert_eq!(
        bare_line_feeds(&after),
        0,
        "no line of the file ends in LF alone\n{after:?}"
    );
    assert!(after.len() > before.len() + 500, "the region is filled");
    // `outside` cuts one byte after the opening marker, which is the `\r` of
    // its line end here, on both sides of the comparison.
    assert_eq!(
        outside(&after),
        outside(&before),
        "no byte outside the region moves"
    );
    // The LF file holds the same lines, each with LF.
    let (_, _, lf) = referenced("crlf-lf-twin", "\n");
    assert_eq!(lf.matches('\r').count(), 0, "an LF file gains no CR");
    assert_eq!(
        after.replace("\r\n", "\n"),
        lf,
        "the two files hold the same lines"
    );

    // The region the run wrote is the region the next run expects.
    let held = root.run(&["generate", "--check"]);
    assert_eq!(held.code, Some(0), "{}", text(&held));
    let again = root.run(&["generate"]);
    assert_eq!(again.code, Some(0), "{}", text(&again));
    assert_eq!(read(&root, SPEC), after, "a second run writes nothing");
    assert!(
        text(&again).contains(&format!("{SPEC}#requirements\n    unchanged")),
        "{}",
        text(&again)
    );

    // An edit outside the region is the author's, and never stale.
    write(
        &root,
        SPEC,
        &after.replace(
            "The widget is a small pump.",
            "The widget is a very small pump.",
        ),
    );
    let outside_edit = root.run(&["generate", "--check"]);
    assert_eq!(outside_edit.code, Some(0), "{}", text(&outside_edit));

    // One LF line end inside the region is stale: the comparison is over the
    // bytes, in the line end of the file.
    let edited = read(&root, SPEC);
    let room = edited
        .find("floods the room.\r\n")
        .expect("a line of the region");
    let mixed = edited.replacen("floods the room.\r\n", "floods the room.\n", 1);
    assert!(room > edited.find(OPEN).expect("the region opens"));
    write(&root, SPEC, &mixed);
    let mixed_check = root.run(&["generate", "--check"]);
    assert_eq!(mixed_check.code, Some(1), "{}", text(&mixed_check));
    write(&root, SPEC, &edited);

    // A changed source makes the region stale, and a write follows it in CRLF.
    write(
        &root,
        A,
        &read(&root, A).replace("floods the room", "floods the plant room"),
    );
    let source_edit = root.run(&["generate", "--check"]);
    assert_eq!(source_edit.code, Some(1), "{}", text(&source_edit));
    assert!(
        text(&source_edit).contains(&format!("{SPEC}#requirements")),
        "{}",
        text(&source_edit)
    );
    let regenerated = root.run(&["generate"]);
    assert_eq!(regenerated.code, Some(0), "{}", text(&regenerated));
    assert!(
        text(&regenerated).contains(&format!("{SPEC}#requirements\n"))
            && !text(&regenerated).contains(&format!("{SPEC}#requirements\n    unchanged")),
        "{}",
        text(&regenerated)
    );
    let followed = read(&root, SPEC);
    assert!(followed.contains("floods the plant room"), "{followed}");
    assert!(followed.contains("The widget is a very small pump."));
    assert_eq!(bare_line_feeds(&followed), 0, "{followed:?}");
}

/// A file of mixed line ends: the region takes the line end of its opening
/// marker line, and the lines outside it keep theirs.
#[test]
fn a_region_takes_the_line_end_of_its_opening_marker_line() {
    for (marker_end, other_end) in [("\r\n", "\n"), ("\n", "\r\n")] {
        let root = root(&format!("mixed-{}", marker_end.len()), &empty(), true, "");
        let before = read(&root, SPEC).replace('\n', other_end).replacen(
            &format!("{OPEN}{other_end}"),
            &format!("{OPEN}{marker_end}"),
            1,
        );
        write(&root, SPEC, &before);
        let generated = root.run(&["generate"]);
        assert_eq!(generated.code, Some(0), "{}", text(&generated));
        let after = read(&root, SPEC);
        let open = after.find(OPEN).expect("the region opens") + OPEN.len() + marker_end.len();
        let close = after.find(CLOSE).expect("the region closes");
        let region = &after[open..close];
        assert!(region.len() > 500, "the region is filled");
        match marker_end {
            "\r\n" => assert_eq!(bare_line_feeds(region), 0, "{region:?}"),
            _ => assert_eq!(region.matches('\r').count(), 0, "{region:?}"),
        }
        assert_eq!(
            format!("{}{}", &after[..open], &after[close..]),
            before,
            "the lines outside the region keep their bytes"
        );
        let held = root.run(&["generate", "--check"]);
        assert_eq!(held.code, Some(0), "{}", text(&held));
    }
}

/// The decisive case of #2552, second half: no reference definition of a
/// source is left in a copy. Each reference link is written inline with the
/// title of its definition, and its path counts from the authored file, which
/// is not the path the source wrote.
#[test]
fn a_reference_definition_is_not_copied_and_its_links_are_inline() {
    let (root, _, filled) = referenced("definitions", "\n");
    let region = region_of(&filled);
    for label in ["[r]:", "[x]:"] {
        assert!(
            !region
                .lines()
                .any(|line| line.trim_start().starts_with(label)),
            "no line of the region defines `{label}`\n{region}"
        );
    }
    for link in [
        "[the pump note](../requirements/notes/pump.md \"T\")",
        "[r](../requirements/notes/pump.md \"T\")",
        "[the RFC](https://www.rfc-editor.org/rfc/rfc9110)",
    ] {
        assert!(region.contains(link), "{link}\n{region}");
    }
    // Where the definition block stood there is one blank line and not two.
    assert!(
        region.contains(
            "and [the RFC](https://www.rfc-editor.org/rfc/rfc9110).\n\n###### Rationale\n"
        ),
        "{region}"
    );
    assert!(
        !region.contains("\n\n\n"),
        "no run of blank lines\n{region:?}"
    );

    let held = root.run(&["generate", "--check"]);
    assert_eq!(held.code, Some(0), "{}", text(&held));

    // With the declaration gone the region is the author's prose, and every
    // link of it resolves.
    let overlay = read(&root, ".headwater/overlay.yml");
    write(
        &root,
        ".headwater/overlay.yml",
        &overlay.replacen(DECLARED, "", 1),
    );
    let resolved = root.run(&["taxonomy", "resolve"]);
    assert_eq!(resolved.code, Some(0), "{}", text(&resolved));
    let checked = root.run(&["check"]);
    let unresolved = findings_on(&checked, SPEC, "link.");
    assert_eq!(unresolved, 0, "{}", text(&checked));
    // The rule did read those links: the path the source wrote, which the
    // copy held before #2552, does not resolve from the authored file.
    write(
        &root,
        SPEC,
        &filled.replacen(
            "[r](../requirements/notes/pump.md \"T\")",
            "[r](notes/pump.md \"T\")",
            1,
        ),
    );
    let checked = root.run(&["check"]);
    let unresolved = findings_on(&checked, SPEC, "link.");
    assert_eq!(unresolved, 1, "{}", text(&checked));
}

/// Two bodies that each define one label land in one file. Each entry links
/// its own destination, because no definition is left for the two to share.
#[test]
fn two_bodies_that_define_one_label_each_link_their_own_destination() {
    let root = root("one-label", &empty(), true, "");
    for (path, other) in [
        (A, "0002-the-widget-stops-at-low-level.md"),
        (B, "0001-the-widget-starts-on-demand.md"),
    ] {
        let source = read(&root, path).replace(
            "says why.",
            &format!("says why. See [the other half][1].\n\n[1]: {other}"),
        );
        write(&root, path, &source);
    }
    let generated = root.run(&["generate"]);
    assert_eq!(generated.code, Some(0), "{}", text(&generated));
    let filled = read(&root, SPEC);
    let region = region_of(&filled);
    assert!(
        !region.lines().any(|line| line.starts_with("[1]:")),
        "{region}"
    );
    let second = region
        .find("\n### The widget stops at low level\n")
        .expect("the second entry");
    let (first, second) = region.split_at(second);
    assert!(
        first.contains("[the other half](../requirements/0002-the-widget-stops-at-low-level.md)"),
        "{first}"
    );
    assert!(
        second.contains("[the other half](../requirements/0001-the-widget-starts-on-demand.md)"),
        "{second}"
    );
}

/// A reference link in a row of a table keeps its row where the title of its
/// definition holds a `|` or runs over two lines, and a label that the body
/// defines twice leaves neither definition in the region. Left there, the
/// second would make a link of the author's own `[r]` outside the region.
#[test]
fn a_reference_link_in_a_table_keeps_its_row_and_a_repeated_label_leaves_no_definition() {
    let extra = "\n\n| A | B |\n|---|---|\n| [x][r] | two |\n| [y][s] | four |\n\n[r]: notes/pump.md \"Pump | Docs\"\n[R]: ./other.md\n[s]: notes/pump.md\n  \"Pump\n  docs\"";
    let root = root("table", &empty(), true, extra);
    std::fs::create_dir_all(root.at.join(NOTE).parent().expect("it has a parent"))
        .expect("the directory is made");
    write(&root, NOTE, "# The pump\n\nA note.\n");
    // The author's own text names the label and defines nothing.
    let authored = read(&root, SPEC).replace(
        "The widget is a small pump.",
        "The widget [r] is a small pump.",
    );
    write(&root, SPEC, &authored);
    let generated = root.run(&["generate"]);
    assert_eq!(generated.code, Some(0), "{}", text(&generated));
    let filled = read(&root, SPEC);
    let region = region_of(&filled);
    for row in [
        "\n| [x](../requirements/notes/pump.md \"Pump \\| Docs\") | two |\n",
        "\n| [y](../requirements/notes/pump.md \"Pump docs\") | four |\n",
    ] {
        assert!(region.contains(row), "{row}\n{region}");
    }
    for label in ["[r]:", "[R]:", "[s]:"] {
        assert!(
            !region
                .lines()
                .any(|line| line.trim_start().starts_with(label)),
            "no line of the region defines `{label}`\n{region}"
        );
    }
    assert!(!region.contains("other.md"), "{region}");
    assert_eq!(
        outside(&filled),
        outside(&authored),
        "the author's `[r]` is as written"
    );
    let held = root.run(&["generate", "--check"]);
    assert_eq!(held.code, Some(0), "{}", text(&held));
}

/// The decisive case of #2552, second half: a copy keeps each reference
/// definition where the source wrote it and rewrites its destination, and it
/// removes no line and adds none. The body holds four shapes in which a
/// definition is what parts two blocks: it opens a list item, it stands
/// between two blocks of indented code, two of them stand between two lists,
/// and one stands between a list and an indented paragraph. The entry equals
/// the source byte for byte, except the destination of each definition and
/// each reference link, which is written inline.
#[test]
fn a_copy_keeps_each_definition_where_it_stands_and_rewrites_its_destination() {
    let shapes = |definition: &str, link: &str| {
        format!(
            "\n\n1. [a]: {definition}\n\n   first [x]{a}\n\n2. second\n\nShape two.\n\n    c1\n\n\
             [b]: {definition}\n\n    c2\n\nShape three.\n\n1. one [y]{c}\n\n[c]: {definition}\n\n\
             [d]: {definition}\n\n1. again\n\nShape four.\n\n- one\n\n [e]: {definition} \"T\"\n\n  para",
            a = link.replace('@', "a"),
            c = link.replace('@', "c"),
        )
    };
    let source = shapes("notes/pump.md", "[@]");
    let root = root("stands", &empty(), true, &source);
    std::fs::create_dir_all(root.at.join(NOTE).parent().expect("it has a parent"))
        .expect("the directory is made");
    write(&root, NOTE, "# The pump\n\nA note.\n");
    let generated = root.run(&["generate"]);
    assert_eq!(generated.code, Some(0), "{}", text(&generated));
    let filled = read(&root, SPEC);
    let region = region_of(&filled);
    let from = region.find("says why.").expect("the context") + "says why.".len();
    let to = from
        + region[from..]
            .find("\n\n###### Rationale\n")
            .expect("the heading after the context");
    assert_eq!(
        &region[from..to],
        shapes(
            "../requirements/notes/pump.md",
            "(../requirements/notes/pump.md)"
        ),
        "the entry is the source with each destination rewritten"
    );
    let held = root.run(&["generate", "--check"]);
    assert_eq!(held.code, Some(0), "{}", text(&held));

    // With the declaration gone the region is the author's prose, and every
    // link of it resolves.
    let overlay = read(&root, ".headwater/overlay.yml");
    write(
        &root,
        ".headwater/overlay.yml",
        &overlay.replacen(DECLARED, "", 1),
    );
    let resolved = root.run(&["taxonomy", "resolve"]);
    assert_eq!(resolved.code, Some(0), "{}", text(&resolved));
    let checked = root.run(&["check"]);
    let unresolved = findings_on(&checked, SPEC, "link.");
    assert_eq!(unresolved, 0, "{}", text(&checked));
}

/// A region marker is not a suppression directive, whether a declaration
/// names its region or not.
#[test]
fn a_region_marker_is_not_read_as_a_directive() {
    for declare in [true, false] {
        let root = root(&format!("marker-{declare}"), &empty(), declare, "");
        let checked = root.run(&["check"]);
        let refused = findings_on(&checked, SPEC, "directive");
        assert_eq!(refused, 0, "{declare}\n{}", text(&checked));
        for token in ["`region` is not", "`endregion` is not"] {
            assert!(
                !checked.out.contains(token),
                "{declare}: {token}\n{}",
                text(&checked)
            );
        }
    }
}

/// The adopter's shape end to end: the generated tree passes a strict check.
#[test]
fn a_generated_region_passes_a_strict_check() {
    let root = root("strict", &empty(), true, "");
    let generated = root.run(&["generate"]);
    assert_eq!(generated.code, Some(0), "{}", text(&generated));
    let strict = root.run(&["check", "--strict"]);
    assert_eq!(strict.code, Some(0), "{}", text(&strict));
}

/// Each whole decline writes no byte of the region, names the document that
/// stopped it, and fails nothing.
#[test]
fn a_region_that_cannot_be_written_whole_is_not_written() {
    // A heading past level 6: the region sits under a level-5 heading, so the
    // entries are at 6 and the body's headings would be at 7 and below.
    let deep = format!("##### Deep\n\n{}", empty());
    let root = root("deep", &deep, true, "");
    let before = read(&root, SPEC);
    let ran = root.run(&["generate"]);
    assert_eq!(read(&root, SPEC), before, "{}", text(&ran));
    assert!(text(&ran).contains("level 6"), "{}", text(&ran));

    // An entry past level 6: the region sits under a level-6 heading, so the
    // entry itself would be at 7, whatever the body holds.
    let deepest = format!("###### Deepest\n\n{}", empty());
    let root = self::root("deepest", &deepest, true, "");
    let before = read(&root, SPEC);
    let ran = root.run(&["generate"]);
    assert_eq!(read(&root, SPEC), before, "{}", text(&ran));
    assert!(
        text(&ran).contains("each entry would stand at level 7"),
        "{}",
        text(&ran)
    );

    // An entry name that is the text of a heading outside the region would
    // take that heading's anchor.
    let root = self::root(
        "taken",
        &format!("## The widget starts on demand\n\n{}", empty()),
        true,
        "",
    );
    let before = read(&root, SPEC);
    let ran = root.run(&["generate"]);
    assert_eq!(read(&root, SPEC), before, "{}", text(&ran));
    assert!(text(&ran).contains("outside the region"), "{}", text(&ran));

    // A body that holds a region marker would nest one region in another.
    let root = self::root(
        "nested",
        &empty(),
        true,
        "\n\n<!-- headwater:region inner -->\n<!-- headwater:endregion inner -->",
    );
    let before = read(&root, SPEC);
    let ran = root.run(&["generate"]);
    assert_eq!(read(&root, SPEC), before, "{}", text(&ran));
    assert!(text(&ran).contains("region marker"), "{}", text(&ran));
}
