// SPDX-License-Identifier: Apache-2.0
//! A facet that takes its value from the corpus root (#2842, HW-DR-0207),
//! driven through the binary. The decisive case is
//! `shelf_root::a_facet_takes_its_value_from_the_root_of_the_document`, and the
//! cases here are the readers and the refusals beside it. There the package
//! declares the facet, and here the overlay of the consumer does.

use crate::shelf_root::{decision, findings_of, shared, Root, HERE, NAMED, THERE};

/// Every decision requires the facet, and no document states it.
const REQUIRED: &str = "add:
  facets.service: {type: string, volatility: stable, value_from: root}
  kinds.decision.facets: {require: [service]}
";

const DISAGREES: &str = "shelf.bound_facet.disagrees";
const RESTATED: &str = "shelf.placement_is_primary";
const MISSING: &str = "facet.required.missing";

/// Two roots and one decision under each.
fn required(label: &str) -> Root {
    let consumer = shared(label, NAMED, REQUIRED);
    consumer.resolved();
    consumer.written(HERE, 1);
    consumer.written(THERE, 2);
    consumer
}

/// The decision numbered `n` with `line` as the first of its front matter.
fn stating(n: usize, line: &str) -> String {
    decision(n).replacen("---\n", &format!("---\n{line}\n"), 1)
}

/// Each reader of the corpus reads the value of a document that states none:
/// the required rule, `explain`, `show`, the graph export, and the schema that
/// an editor reads.
#[test]
fn every_reader_takes_the_value_that_no_document_states() {
    let consumer = required("facet-readers");
    let strict = consumer.strict();
    assert_eq!(strict.code, Some(0), "{}{}", strict.out, strict.err);
    for (path, step) in [
        (HERE, "the corpus root `docs/a` gives `service: planner`"),
        (
            THERE,
            "the corpus root `svc/b/docs` gives `service: billing`",
        ),
    ] {
        let ran = consumer.run(&["explain", path]);
        assert!(ran.out.contains(step), "{ran:?}");
    }
    let ran = consumer.run(&["export", "--format", "json"]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    for value in ["planner", "billing"] {
        let member = format!("\"service\": \"{value}\"");
        assert_eq!(ran.out.matches(&member).count(), 1, "{}", ran.out);
    }
    let ran = consumer.run(&["export", "--format", "jsonschema"]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    let schema = "\"schema\": \"#/$defs/decision@decisions\"";
    assert_eq!(ran.out.matches(schema).count(), 2, "{}", ran.out);
    let (_, own) = ran.out.split_once("\"decision@decisions\": {").expect("it");
    let (own, _) = own.split_once("headwater:bindings").expect("the bindings");
    assert!(!own.contains("\"service\"\n"), "it requires none\n{own}");
}

/// A stated value that is not the identifier of the root is one error, and one
/// that is the identifier is one warning, whose fix removes the line. A document
/// that states another root's identifier can also move there.
#[test]
fn a_stated_value_differs_or_restates() {
    let consumer = required("facet-stated");
    let restated = decision(1);
    consumer.write(HERE, &stating(1, "service: \"planner\""));
    consumer.write(THERE, &stating(2, "service: planner"));

    let found = findings_of(&consumer, RESTATED);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(
        (found[0].path.as_str(), found[0].severity.as_str()),
        (HERE, "warn")
    );
    let says = "the corpus root `docs/a` gives `service: planner`, and this document restates it";
    assert_eq!(found[0].message, says);

    let found = findings_of(&consumer, DISAGREES);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(
        (found[0].path.as_str(), found[0].severity.as_str()),
        (THERE, "error")
    );
    assert_eq!(
        found[0].message,
        "the corpus root `svc/b/docs` gives `service: billing`, and this document declares `service: planner`"
    );
    assert!(
        found[0]
            .remediation
            .contains("supplies `billing`, or move the document under `docs/a`"),
        "{found:?}"
    );
    assert!(
        findings_of(&consumer, MISSING).is_empty(),
        "a stated value is a value"
    );

    let ran = consumer.run(&["check", "--fix"]);
    assert_eq!(consumer.read(HERE), restated, "{ran:?}");
    assert_eq!(consumer.read(THERE), stating(2, "service: planner"));
    assert!(findings_of(&consumer, RESTATED).is_empty());

    // No other root has the value, so there is no root to move to.
    for (line, declares) in [
        ("service: Billing", "declares `service: Billing`"),
        ("service: [billing]", "declares `service` as a sequence"),
        ("service: null", "declares a null `service`"),
    ] {
        consumer.write(THERE, &stating(2, line));
        let found = findings_of(&consumer, DISAGREES);
        assert_eq!(found.len(), 1, "{line}: {found:?}");
        assert!(found[0].message.ends_with(declares), "{found:?}");
        assert!(!found[0].remediation.contains("or move"), "{found:?}");
        assert!(findings_of(&consumer, RESTATED).is_empty(), "{line}");
    }
}

/// `null` and `true` are identifiers, and each is a value. A plain `null` in the
/// front matter states nothing, so it is not that identifier.
#[test]
fn an_identifier_that_yaml_reads_as_no_text_is_still_a_value() {
    let corpus = "  roots: {\"null\": docs/a, \"true\": svc/b/docs}\n";
    let consumer = shared("facet-null", corpus, REQUIRED);
    consumer.resolved();
    consumer.written(HERE, 1);
    consumer.written(THERE, 2);
    let strict = consumer.strict();
    assert_eq!(strict.code, Some(0), "{}{}", strict.out, strict.err);
    let ran = consumer.run(&["export", "--format", "json"]);
    for value in ["\"null\"", "\"true\""] {
        assert!(
            ran.out.contains(&format!("\"service\": {value}")),
            "{}",
            ran.out
        );
    }
    consumer.write(HERE, &stating(1, "service: null"));
    assert_eq!(findings_of(&consumer, DISAGREES).len(), 1);
    assert!(findings_of(&consumer, RESTATED).is_empty());
    consumer.write(HERE, &stating(1, "service: \"null\""));
    assert!(findings_of(&consumer, DISAGREES).is_empty());
    assert_eq!(findings_of(&consumer, RESTATED).len(), 1);
}

/// A declared value set holds the identifiers: a root whose identifier is
/// outside it is reported on each document under that root.
#[test]
fn a_value_set_closes_the_identifiers() {
    let closed = "values: [planner], guidance: {planner: it plans}, value_from";
    let closed = REQUIRED.replacen("value_from", closed, 1);
    let consumer = shared("facet-closed", NAMED, &closed);
    consumer.resolved();
    consumer.written(HERE, 1);
    consumer.written(THERE, 2);
    let found = findings_of(&consumer, "facet.value.not_permitted");
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].path, THERE);
    assert!(found[0].message.contains("billing"), "{found:?}");
}

/// A root with no identifier has no value to give, so the package that declares
/// the facet is refused at `resolve`, and no lock is written.
#[test]
fn a_root_with_no_identifier_is_refused_and_writes_no_lock() {
    for (label, corpus, says) in [
        ("one", "  root: docs/a\n", "`roots: {main: docs/a}`"),
        (
            "list",
            "  roots: [docs/a, svc/b]\n",
            "`roots: {<id>: docs/a, <id>: svc/b}`",
        ),
    ] {
        let consumer = shared(&format!("facet-{label}"), corpus, REQUIRED);
        let ran = consumer.resolve();
        assert_eq!(ran.code, Some(1), "{ran:?}");
        assert!(ran.err.contains("`facets.service.value_from`"), "{ran:?}");
        assert!(ran.err.contains(says), "{ran:?}");
        assert!(!consumer.at.join(".headwater/taxonomy.lock").exists());
    }
}

/// A decision under `billing` owes a section and a reviewer.
const BILLED: &str = "add:
  facets.service: {type: string, volatility: stable, value_from: root}
  facets.reviewer: {type: string, volatility: stable}
  kinds.decision.facets: {require: [service], require_when: {reviewer: {service: billing}}}
override:
  kinds.decision.sections:
    require: [Context, Decision, Consequences]
    require_when: {Settlement: {service: billing}}
";

/// `new` writes no line and no prompt for the facet, scaffolds the section that
/// a condition over it owes by the root of the directory, and refuses a value
/// that the caller states.
#[test]
fn new_leaves_the_facet_out_and_reads_its_value() {
    let consumer = shared("facet-new", NAMED, BILLED);
    consumer.resolved();
    let new = |directory: &str, more: &[&str]| {
        let mut arguments = vec![
            "new",
            "decision",
            "--title",
            "Named",
            "--directory",
            directory,
        ];
        arguments.extend(more);
        consumer.run(&arguments)
    };
    for more in [["--facet", "service=planner"], ["--facet", "service=other"]] {
        let ran = new("docs/a/decisions", &more);
        assert_eq!(ran.code, Some(1), "{ran:?}");
        for says in ["the corpus root of the document", "`--directory`"] {
            assert!(ran.err.contains(says), "{ran:?}");
        }
    }
    for (n, root, owed) in [(1, "docs/a", false), (2, "svc/b/docs", true)] {
        let ran = new(&format!("{root}/decisions"), &[]);
        assert_eq!(ran.code, Some(0), "{ran:?}");
        let text = consumer.read(&format!("{root}/decisions/000{n}-named.md"));
        assert!(!text.contains("service"), "{text}");
        assert_eq!(text.contains("## Settlement"), owed, "{text}");
        assert!(!ran.out.contains("  service"), "it asks for none: {ran:?}");
    }
}

/// `split` writes a document as `new` does: no line for the facet, and the
/// section that a condition over it owes by the root of the directory.
#[test]
fn split_leaves_the_facet_out_and_reads_its_value() {
    for (label, root, owed) in [("here", "docs/a", false), ("there", "svc/b/docs", true)] {
        let consumer = shared(&format!("facet-split-{label}"), NAMED, BILLED);
        consumer.resolved();
        let table = "| ID | Title | Context |\n|---|---|---|\n| X-1 | One | Because. |\n";
        consumer.write("register.md", table);
        let directory = format!("{root}/decisions");
        let ran = consumer.run(&[
            "split",
            "register.md",
            "--kind",
            "decision",
            "--id",
            "ID",
            "--title",
            "Title",
            "--section",
            "Context",
            "--directory",
            &directory,
            "--write",
        ]);
        assert_eq!(ran.code, Some(0), "{ran:?}");
        let text = consumer.read(&format!("{directory}/0001-one.md"));
        assert!(!text.contains("service"), "{text}");
        assert_eq!(text.contains("## Settlement"), owed, "{text}");
    }
}

/// A column cannot carry the facet, because the root of the directory gives its
/// value to every entry. `split` refuses the mapping as `new` refuses `--facet`.
#[test]
fn split_refuses_a_column_that_maps_to_the_facet() {
    let consumer = shared("facet-split-field", NAMED, BILLED);
    consumer.resolved();
    let table = "| ID | Title | Team |\n|---|---|---|\n| X-1 | One | planner |\n";
    consumer.write("register.md", table);
    let ran = consumer.run(&[
        "split",
        "register.md",
        "--kind",
        "decision",
        "--id",
        "ID",
        "--title",
        "Title",
        "--field",
        "Team=service",
        "--directory",
        "docs/a/decisions",
        "--write",
    ]);
    assert_eq!(ran.code, Some(1), "{ran:?}");
    let said = format!("{}{}", ran.out, ran.err);
    assert!(
        said.contains("a column cannot map to `service`, because the corpus root"),
        "{ran:?}"
    );
    assert!(!consumer.at.join("docs/a/decisions/0001-one.md").exists());
}

/// `infer --headers` proposes a header for an existing page. It states no value
/// that the corpus root gives, and it names what a condition over that value
/// makes a person owe.
#[test]
fn a_proposed_header_leaves_the_facet_out_and_reads_its_value() {
    let consumer = shared("facet-headers", NAMED, BILLED);
    consumer.resolved();
    for (root, owed) in [("docs/a", false), ("svc/b/docs", true)] {
        let at = format!("{root}/decisions/0003-three.md");
        consumer.write(
            &at,
            "# Decision 3\n\nStatus: accepted\n\nDate: 2026-12-08\n",
        );
        let ran = consumer.run(&[
            "infer",
            "--headers",
            &format!("{root}/decisions"),
            "--write",
        ]);
        assert_eq!(ran.code, Some(0), "{ran:?}");
        let text = consumer.read(&at);
        assert!(text.starts_with("---\n"), "a header is written: {ran:?}");
        assert!(
            !text.contains("service") && !ran.out.contains("service"),
            "{ran:?}"
        );
        assert_eq!(ran.out.contains("reviewer: "), owed, "{ran:?}");
    }
}

/// A folder and the corpus root can each give a facet of one document. A stated
/// folder value names another folder to move to, and a null names none.
#[test]
fn a_folder_and_the_root_each_give_a_facet_of_one_document() {
    let overlay = "add:
  facets.service: {type: string, volatility: stable, value_from: root}
  facets.area: {type: string, volatility: stable}
  kinds.decision.facets: {require: [service, area]}
override:
  shelves.decisions.path: \"{root}/decisions/{area}/**\"
";
    let consumer = shared("facet-both", NAMED, overlay);
    consumer.resolved();
    let path = "docs/a/decisions/pay/0001-one.md";
    consumer.written(path, 1);
    let ran = consumer.run(&["explain", path]);
    let (_, steps) = ran.out.split_once("`pay`").expect("the folder first");
    assert!(steps.contains("gives `service: planner`"), "{ran:?}");
    for rule in [DISAGREES, RESTATED, MISSING] {
        assert!(findings_of(&consumer, rule).is_empty(), "{rule}");
    }
    for (line, moves) in [("area: null", false), ("area: tax", true)] {
        consumer.write(path, &stating(1, line));
        let found = findings_of(&consumer, DISAGREES);
        assert_eq!(found.len(), 1, "{line}: {found:?}");
        assert_eq!(found[0].remediation.contains("or move"), moves, "{found:?}");
    }
}

/// One kind that requires a facet of its folder and a facet of its root, on a
/// shelf with a strict binding and on a shelf that lists the facet as
/// overridable.
const GUIDES: &str = "add:
  facets.service: {type: string, volatility: stable, value_from: root}
  facets.area: {type: string, volatility: stable}
  facets.reader: {type: string, volatility: stable}
  kinds.guide: {is_a: governed_document, purpose: rationale, facets: {require: [service, area, reader]}}
  shelves.guides: {title: Guides, path: \"{root}/guides/{area}/**\", homogeneous: true, kind: guide}
  shelves.open: {title: Open, path: \"{root}/open/{area}/**\", homogeneous: true, kind: guide, overridable: [area]}
";

/// A file with no front matter on each shelf of [`GUIDES`], in each root.
const UNTYPED: [&str; 4] = [
    "docs/a/guides/pay/one.md",
    "docs/a/open/pay/two.md",
    "svc/b/docs/guides/pay/three.md",
    "svc/b/docs/open/pay/four.md",
];

/// What [`GUIDES`] leaves for the author, in the order of the contract.
const OWED: [&str; 5] = [
    "status",
    "status_since",
    "summary",
    "last_verified",
    "reader",
];

fn untyped(label: &str) -> Root {
    let consumer = shared(label, NAMED, GUIDES);
    consumer.resolved();
    for path in UNTYPED {
        consumer.write(path, "# A guide\n\nOne.\n");
    }
    consumer
}

/// The facets that the message about the untyped file `path` names, in the
/// output of `verb`, where a line can wrap.
fn told(consumer: &Root, verb: &str, path: &str) -> Vec<String> {
    let ran = consumer.run(&[verb]);
    let words: Vec<&str> = ran.out.split_whitespace().collect();
    let words = words.join(" ");
    let after = words.split(path).skip(1).find(|text| {
        let own = text.split("Type it in place").next().unwrap_or_default();
        text.contains("Type it in place") && own.contains("no front matter")
    });
    let after = after.unwrap_or_else(|| panic!("{verb} {path}: {ran:?}"));
    let (_, list) = after.split_once(" that gives ").expect("a list of facets");
    let (list, _) = list.split_once(". `headwater new").expect("its end");
    let named = list.split('`').skip(1).step_by(2);
    named.map(str::to_string).collect()
}

/// The decisive case of #2983. The message about an untyped file names what its
/// author must write, so it names no facet that the folder or the corpus root
/// gives. `check` and `conformance` name the same list.
#[test]
fn the_message_about_an_untyped_file_names_no_facet_that_its_place_gives() {
    let consumer = untyped("facet-untyped-list");
    for path in UNTYPED {
        let named = told(&consumer, "check", path);
        assert_eq!(named, OWED, "{path}");
        assert_eq!(told(&consumer, "conformance", path), named, "{path}");
    }
}

/// An author who writes each facet that the message names, and no other, gets a
/// typed file, no value that restates its place, and no facet that is missing.
#[test]
fn a_file_typed_as_the_message_says_restates_nothing_and_misses_nothing() {
    let consumer = untyped("facet-untyped-typed");
    for path in UNTYPED {
        let named = told(&consumer, "check", path);
        assert!(!named.is_empty(), "{path}");
        let line = |name: &String| {
            let value = match name.as_str() {
                "status" => "current",
                "status_since" | "last_verified" => "2026-12-08",
                "area" => "pay",
                "service" if path.starts_with("docs/a/") => "planner",
                "service" => "billing",
                _ => "Some text.",
            };
            format!("{name}: {value}\n")
        };
        let header: String = named.iter().map(line).collect();
        consumer.write(path, &format!("---\n{header}---\n\n# A guide\n\nOne.\n"));
    }
    for rule in [RESTATED, DISAGREES, MISSING] {
        let found = findings_of(&consumer, rule);
        assert!(found.is_empty(), "{rule}: {found:?}");
    }
    let ran = consumer.run(&["check"]);
    assert!(!ran.out.contains("no front matter"), "{ran:?}");
}

/// A shelf that admits two kinds and declares a default kind types an untyped
/// file by that default. So its message names what the author must write too,
/// with the discriminator and without what the place of the file gives.
#[test]
fn a_shelf_with_a_default_kind_names_no_facet_that_its_place_gives() {
    let overlay = "add:
  facets.service: {type: string, volatility: stable, value_from: root}
  facets.area: {type: string, volatility: stable}
  facets.form: {type: string, volatility: stable, values: [guide, note], guidance: {guide: a guide, note: a note}}
  kinds.guide: {is_a: governed_document, purpose: rationale, facets: {require: [service, form, area]}}
  kinds.note: {is_a: governed_document, purpose: rationale, facets: {require: [form]}}
  shelves.mixed: {title: Mixed, path: \"{root}/mixed/{area}/*.md\", homogeneous: false, discriminator: form, kinds: [guide, note], default_kind: guide}
";
    let consumer = shared("facet-untyped-default", NAMED, overlay);
    consumer.resolved();
    for path in ["docs/a/mixed/pay/one.md", "svc/b/docs/mixed/pay/two.md"] {
        consumer.write(path, "# A guide\n\nOne.\n");
        let named = told(&consumer, "check", path);
        assert!(named.iter().any(|name| name == "form"), "{path}: {named:?}");
        for given in ["service", "area"] {
            assert!(!named.iter().any(|name| name == given), "{path}: {named:?}");
        }
        assert_eq!(told(&consumer, "conformance", path), named, "{path}");
    }
}

/// Under a stale lock, a document can stand under no root that the lock holds.
/// The rule then skips it for that reason, and not for a shelf that binds none.
#[test]
fn a_document_under_no_root_of_the_lock_is_skipped_by_name() {
    let shelf =
        "  shelves.later: {title: Later, path: \"docs/c/**\", homogeneous: true, kind: decision}\n";
    let consumer = shared("facet-unrooted", NAMED, &format!("{REQUIRED}{shelf}"));
    consumer.resolved();
    let declared = consumer.read(".headwater/taxonomy.yml");
    let moved = declared.replacen("planner: docs/a", "planner: docs/c", 1);
    consumer.write(".headwater/taxonomy.yml", &moved);
    consumer.written("docs/c/0001-one.md", 1);
    let ran = consumer.run(&["check", "--no-cache"]);
    let words: Vec<&str> = ran.out.split_whitespace().collect();
    let said = "skipped: the document is under no corpus root and on a shelf";
    assert!(words.join(" ").contains(said), "{ran:?}");
}

/// A shelf path that opens with folders of its own reaches a root through a
/// wildcard segment. `new` and the schema then read the root as they do for a
/// `{root}` shelf.
#[test]
fn a_shelf_with_a_wildcard_before_the_root_ends_is_given_the_facet() {
    let overlay =
        format!("{REQUIRED}override:\n  shelves.decisions.path: \"svc/*/docs/decisions/**\"\n");
    let consumer = shared("facet-wildcard", NAMED, &overlay);
    consumer.resolved();
    let ran = consumer.run(&[
        "new",
        "decision",
        "--title",
        "Named",
        "--directory",
        "svc/b/docs/decisions",
    ]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    let text = consumer.read("svc/b/docs/decisions/0001-named.md");
    assert!(!text.contains("service:"), "{text}");

    let ran = consumer.run(&["export", "--format", "jsonschema"]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    let (_, own) = ran
        .out
        .split_once("\"decision@decisions\": {")
        .unwrap_or_else(|| panic!("the shelf has its own definition\n{}", ran.out));
    let (own, _) = own.split_once("headwater:bindings").expect("the bindings");
    assert!(!own.contains("\"service\"\n"), "it requires none\n{own}");
}

/// Two facets can take the root of one document, and each of them is given.
#[test]
fn each_root_facet_of_a_document_is_given() {
    let overlay = "add:
  facets.service: {type: string, volatility: stable, value_from: root}
  facets.unit: {type: string, volatility: stable, value_from: root}
  kinds.decision.facets: {require: [service, unit]}
override:
  kinds.decision.sections:
    require: [Context, Decision, Consequences]
    require_when: {Settlement: {unit: planner}, Ledger: {service: billing}}
";
    let consumer = shared("facet-two", NAMED, overlay);
    consumer.resolved();
    let owes = |n, section: &str| format!("{}\n## {section}\n\nF.\n", decision(n));
    consumer.written(HERE, 1);
    consumer.written(THERE, 2);
    consumer.write(HERE, &owes(1, "Settlement"));
    consumer.write(THERE, &owes(2, "Ledger"));
    let strict = consumer.strict();
    assert_eq!(strict.code, Some(0), "{}{}", strict.out, strict.err);
    for (path, id) in [(HERE, "planner"), (THERE, "billing")] {
        let ran = consumer.run(&["explain", path]);
        for facet in ["service", "unit"] {
            let step = format!("gives `{facet}: {id}`");
            assert!(ran.out.contains(&step), "{step}: {ran:?}");
        }
    }
    // `new` states neither and reads both, and the schema requires neither.
    let ran = consumer.run(&[
        "new",
        "decision",
        "--title",
        "Named",
        "--directory",
        "docs/a/decisions",
    ]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    let text = consumer.read("docs/a/decisions/0003-named.md");
    assert!(text.contains("## Settlement") && !text.contains("## Ledger"));
    let ran = consumer.run(&[
        "new",
        "decision",
        "--title",
        "Other",
        "--directory",
        "svc/b/docs/decisions",
    ]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    let other = consumer.read("svc/b/docs/decisions/0004-other.md");
    assert!(other.contains("## Ledger") && !other.contains("## Settlement"));
    let ran = consumer.run(&["export", "--format", "jsonschema"]);
    let (_, own) = ran.out.split_once("\"decision@decisions\": {").expect("it");
    let (own, _) = own.split_once("headwater:bindings").expect("the bindings");
    for facet in ["service", "unit"] {
        assert!(!text.contains(&format!("{facet}:")), "{text}");
        assert!(!own.contains(&format!("\"{facet}\"\n")), "{own}");
    }
}
