// SPDX-License-Identifier: Apache-2.0

//! What a platform's spelling of a file or a path must not change in a check
//! (#1601, slice 2a).
//!
//! Two spellings differ between Windows and the platforms the engine was first
//! built on, and no document of this repository states what the engine does
//! with either. A checkout on Windows can write a file with CRLF line ends, and
//! a Windows path separates its components with `\` and can carry a `\\?\`
//! prefix after `canonicalize`. So these cases hold today's behavior with LF
//! and `/` as the reference, on every platform. On Linux the separator case
//! goes red when a join that names a document or an entry of the read set
//! writes `\`: the document walk in `census/src/walk.rs` and the read set in
//! `adapter/src/json.rs`. A path that `Path::display()` spells the platform's
//! way is the same text as `/` on Linux, so only the Windows job of
//! `.github/workflows/engine-windows.yml` can show that defect.
//!
//! - A CRLF copy of a governed document gets the findings of its LF copy: the
//!   same rules, at the same document, line and column.
//! - Every `path` in the JSON report of `check` is relative to the root,
//!   separated by `/`, and carries no `\` and no `\\?\` prefix.

mod common;

use common::Root;

/// The document both cases check. Each finding it draws is on a line of its
/// own, so a line count that a CR moves shows as a moved finding: a
/// contraction, a sentence past 25 words, a semicolon, and a paragraph broken
/// across two lines.
const DOCUMENT: &str = "---
id: HW-DR-0002
title: The spelling of a line end
status: current
status_since: 2026-08-01
last_verified: 2026-08-01
summary: A document whose findings are the same whatever ends its lines.
provenance:
  warrant: accepted
  agency: human
  accepted_by: a.person
  evidence_basis: unevidenced
---

# The spelling of a line end

## Context

This sentence isn't written in the house style.

## Decision

This sentence has many more words than the house style permits, because it goes on and on past the limit that the regime sets for one sentence of prose.

The engine reads the line; the line end is not part of it.

## Consequences

This paragraph is broken
across two lines of the source.
";

const PATH: &str = "docs/decisions/0002-the-spelling-of-a-line-end.md";

/// The report of `check --format json`, parsed.
fn report(root: &Root) -> headwater_yaml::Value {
    let ran = root.run(&["check", "--format", "json"]);
    assert!(
        matches!(ran.code, Some(0 | 1)),
        "check reports rather than refuses: {ran:?}"
    );
    headwater_yaml::load(&ran.out)
        .unwrap_or_else(|errors| panic!("stdout is one JSON document: {errors:?}\n{ran:?}"))
        .value
}

/// A scalar of a JSON mapping, as text.
fn text(map: &headwater_yaml::Mapping, key: &str) -> String {
    let value = &map
        .get(key)
        .unwrap_or_else(|| panic!("the finding has `{key}`: {map:?}"))
        .value;
    let scalar = value
        .as_scalar()
        .unwrap_or_else(|| panic!("`{key}` is a scalar: {value:?}"));
    headwater_yaml::core_schema::as_str(scalar).to_string()
}

/// The findings at [`PATH`], as `rule path:line:column` in report order.
fn findings_at_the_document(report: &headwater_yaml::Value) -> Vec<String> {
    report
        .as_map()
        .and_then(|map| map.get("findings"))
        .and_then(|findings| findings.value.as_seq())
        .expect("the report has a list of findings")
        .iter()
        .filter_map(|finding| finding.value.as_map())
        .filter(|finding| text(finding, "path") == PATH)
        .map(|finding| {
            let place = |key: &str| match finding.get(key) {
                Some(_) => text(finding, key),
                None => "-".to_string(),
            };
            format!(
                "{} {}:{}:{}",
                text(finding, "rule"),
                text(finding, "path"),
                place("line"),
                place("column")
            )
        })
        .collect()
}

/// Every scalar under a key named `path`, at any depth of the report.
fn every_path(value: &headwater_yaml::Value, into: &mut Vec<String>) {
    match value {
        headwater_yaml::Value::Map(map) => {
            for entry in map {
                match (&*entry.key.value, entry.value.value.as_scalar()) {
                    ("path", Some(scalar)) => {
                        into.push(headwater_yaml::core_schema::as_str(scalar).to_string());
                    }
                    _ => every_path(&entry.value.value, into),
                }
            }
        }
        headwater_yaml::Value::Seq(items) => {
            for item in items {
                every_path(&item.value, into);
            }
        }
        headwater_yaml::Value::Scalar(_) => {}
    }
}

/// A CRLF copy of a governed document draws the findings of its LF copy, at
/// the same lines and columns. The LF run is the reference, and it must draw
/// at least the four findings the document was written to draw, so that an
/// empty list on both sides cannot pass.
#[test]
fn a_crlf_copy_of_a_document_gets_the_findings_of_its_lf_copy() {
    let root = Root::new("platform-spelling-crlf");
    let at = root.at.join(PATH);
    std::fs::write(&at, DOCUMENT).expect("the LF copy writes");
    let lf = findings_at_the_document(&report(&root));
    assert!(
        lf.len() >= 4,
        "the LF copy draws the findings it was written to draw: {lf:#?}"
    );

    let crlf = DOCUMENT.replace('\n', "\r\n");
    assert!(crlf.contains("\r\n") && !crlf.contains("\r\r"));
    std::fs::write(&at, crlf).expect("the CRLF copy writes");
    let read = findings_at_the_document(&report(&root));
    assert_eq!(read, lf, "a CRLF copy draws the findings of its LF copy");
}

/// Every path the JSON report names is relative to the root and spelled with
/// `/`: no `\`, no `\\?\` prefix, no drive, no leading `/`, and no `.` or `..`
/// component. On Linux this holds the joins that write `/` themselves; on
/// Windows it also names a path the engine spelled with `Path::display()`.
#[cfg_attr(
    windows,
    ignore = "windows separator: the read set names the 5 taxonomy sources with `\\`"
)]
#[test]
fn every_path_in_the_json_report_is_root_relative_and_slash_separated() {
    let root = Root::new("platform-spelling-separator");
    std::fs::write(root.at.join(PATH), DOCUMENT).expect("the document writes");
    let mut paths = Vec::new();
    every_path(&report(&root), &mut paths);
    assert!(
        paths.iter().any(|path| path == PATH),
        "the report names the document by its root-relative path: {paths:#?}"
    );
    let root_text = root.at.display().to_string();
    let wrong: Vec<&String> = paths
        .iter()
        .filter(|path| {
            path.contains('\\')
                || path.starts_with('/')
                || path.as_bytes().get(1) == Some(&b':')
                || path.contains(&root_text)
                || path.split('/').any(|part| part == "." || part == "..")
        })
        .collect();
    assert!(
        wrong.is_empty(),
        "{} of {} paths in the report are not root-relative and `/`-separated: {wrong:#?}",
        wrong.len(),
        paths.len()
    );
}
