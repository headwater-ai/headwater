// SPDX-License-Identifier: Apache-2.0
//! What `control.mechanism.unimplemented` says about a control a vendored
//! package declares, and about one the adopter's overlay declares (#2228).
//!
//! # The defect this file exists for
//!
//! On 2026-12-03, engine v0.8.5 ran `headwater/standard` 5.4.0, 5.5.0 and
//! 5.6.0. Each package added a control whose `check:` rule that engine did not
//! carry, and each run warned "name a rule this engine carries". In 3 of 3
//! runs the warning named no engine version and no package range, and it
//! never said that a later engine carries the rule. The adopter cannot edit a
//! package control, so the only remedy the warning offered was the wrong one.
//!
//! So the finding now separates the two origins. A control that the vendored
//! package declares names the package, this engine's version and the
//! package's `requires_engine`, and its remediation says to take a later
//! engine before it suggests an edit. A control whose mechanism the overlay
//! declares keeps the remediation it had. Each case drives the built binary,
//! because the decisive code is the reading of where a control came from,
//! which `Session::load` takes off the tree, and no unit test reaches it.

use crate::common;

use common::Root;
use headwater_resolve::release::ENGINE;
use std::path::Path;

const RULE: &str = "control.mechanism.unimplemented";
const PACKAGE: &str = ".headwater/packages/headwater-standard/taxonomy.yml";
const MANIFEST: &str = ".headwater/packages/headwater-standard/package.yml";
const OVERLAY: &str = ".headwater/overlay.yml";

/// The remediation an overlay control carried before #2228, and still carries.
const OVERLAY_REMEDIATION: &str = "name a rule this engine carries, or a phase of it, or a \
                                   mechanism outside it under a prefix this engine does not read";

/// One finding of a run, as `--format json` writes it.
#[derive(Debug)]
struct Found {
    rule: String,
    message: String,
    remediation: String,
}

/// The findings of `check --format json`, read by rule. The edited root also
/// diverges from its digest pin, so a case never reads the exit status.
fn findings(root: &Root) -> Vec<Found> {
    let ran = root.run(&["check", "--format", "json"]);
    let parsed = headwater_yaml::load(&ran.out).expect("the report is JSON");
    let map = parsed.value.as_map().expect("the report is an object");
    let list = map
        .get("findings")
        .and_then(|node| node.value.as_seq())
        .expect("the report lists findings");
    let field = |finding: &headwater_yaml::Mapping, key: &str| {
        finding
            .get(key)
            .and_then(|node| node.value.as_scalar())
            .map(|scalar| scalar.text.clone())
            .unwrap_or_default()
    };
    list.iter()
        .filter_map(|node| node.value.as_map())
        .map(|finding| Found {
            rule: field(finding, "rule"),
            message: field(finding, "message"),
            remediation: field(finding, "remediation"),
        })
        .collect()
}

/// The one finding of this rule on `control`.
fn on<'a>(found: &'a [Found], control: &str) -> &'a Found {
    let named: Vec<&Found> = found
        .iter()
        .filter(|f| f.rule == RULE && f.message.contains(&format!("control {control} ")))
        .collect();
    assert_eq!(named.len(), 1, "one finding on {control}: {found:#?}");
    named[0]
}

/// Append `text` to the file at `path` under the root.
fn append(at: &Path, path: &str, text: &str) {
    let path = at.join(path);
    let mut body = std::fs::read_to_string(&path).expect("the file reads");
    assert!(
        body.ends_with('\n'),
        "{} ends with a newline",
        path.display()
    );
    body.push_str(text);
    std::fs::write(&path, body).expect("the file writes");
}

/// Replace `from` with `to` once in the file at `path` under the root.
fn replace(at: &Path, path: &str, from: &str, to: &str) {
    let path = at.join(path);
    let body = std::fs::read_to_string(&path).expect("the file reads");
    assert!(body.contains(from), "{} holds {from:?}", path.display());
    std::fs::write(&path, body.replacen(from, to, 1)).expect("the file writes");
}

/// A package control that names a rule no engine carries yet. The package's
/// `controls:` block is the last block of its taxonomy, so an append lands in
/// it.
const PACKAGE_CONTROL: &str = "\n  CT-UP-1:\n    mechanism: check:no.such.rule.yet\n    \
                               discharges: [OB-REG-3]\n    trigger: pull_request\n    \
                               posture: advisory\n    acts: detective\n";

/// A control the overlay adds at its own address under `add:`, because an
/// `add` of the whole `controls:` map refuses a map the package already
/// declares.
fn add_overlay_control(at: &Path, id: &str, mechanism: &str) {
    replace(
        at,
        OVERLAY,
        "add:\n",
        &format!(
            "add:\n\n  controls.{id}:\n    mechanism: {mechanism}\n    \
             discharges: [OB-REG-3]\n    trigger: pull_request\n    \
             posture: advisory\n    acts: detective\n\n"
        ),
    );
}

fn resolve(root: &Root) {
    let resolved = root.run(&["taxonomy", "resolve"]);
    assert_eq!(resolved.code, Some(0), "the root resolves: {resolved:?}");
}

/// A control in an overlay that is a block of the declaration is the adopter's
/// as well, so its finding never blames the package (#2731).
#[test]
fn a_control_in_a_block_of_the_declaration_keeps_the_text_of_an_overlay_control() {
    let root = Root::new("mechanism-block");
    add_overlay_control(&root.at, "CT-UP-2", "check:no.such.rule.either");
    crate::overlay_block::into_a_block(&root.at);
    resolve(&root);
    let found = findings(&root);
    let control = on(&found, "CT-UP-2");
    assert_eq!(control.remediation, OVERLAY_REMEDIATION);
    assert!(
        !control.message.contains("headwater/standard"),
        "{control:?}"
    );
}

/// The decisive case. A package control names the package, this engine's
/// version and the package's range, and its remediation puts a later engine
/// before any edit. An overlay control keeps today's remediation exactly.
#[test]
fn a_package_control_names_the_engine_and_the_range_and_an_overlay_control_keeps_its_text() {
    let root = Root::new("mechanism-upgrade");
    append(&root.at, PACKAGE, PACKAGE_CONTROL);
    add_overlay_control(&root.at, "CT-UP-2", "check:no.such.rule.either");
    resolve(&root);
    let found = findings(&root);

    let package = on(&found, "CT-UP-1");
    let engine = ENGINE;
    let text = format!("{} {}", package.message, package.remediation);
    assert!(
        package.message.contains("headwater/standard"),
        "the message names the package: {package:#?}"
    );
    assert!(
        text.contains(engine),
        "the finding names this engine's version {engine}: {package:#?}"
    );
    assert!(
        package.message.contains(">=0.19.0 <2"),
        "the message names the package's requires_engine: {package:#?}"
    );
    let later = package
        .remediation
        .find("a later engine")
        .unwrap_or_else(|| panic!("the remediation names a later engine: {package:#?}"));
    if let Some(edit) = package.remediation.find("name a rule this engine carries") {
        assert!(later < edit, "a later engine comes first: {package:#?}");
    }

    let overlay = on(&found, "CT-UP-2");
    assert_eq!(
        overlay.remediation, OVERLAY_REMEDIATION,
        "an overlay control keeps its remediation byte for byte"
    );
    assert!(
        !overlay.message.contains("headwater/standard"),
        "an overlay control names no package: {overlay:#?}"
    );
}

/// The order mutant. Where the overlay overrides the mechanism of a package
/// control, the overlay's mechanism is the one that fails to run, so the
/// overlay owns the remedy and the finding carries the overlay's text.
#[test]
fn an_overlay_override_of_a_package_control_mechanism_takes_the_overlay_text() {
    let root = Root::new("mechanism-upgrade-override");
    append(&root.at, PACKAGE, PACKAGE_CONTROL);
    append(
        &root.at,
        OVERLAY,
        "  controls.CT-UP-1.mechanism: check:no.such.rule.override\n",
    );
    resolve(&root);
    let found = findings(&root);
    let control = on(&found, "CT-UP-1");
    assert!(
        control.message.contains("check:no.such.rule.override"),
        "the override is what the resolved control names: {control:#?}"
    );
    assert_eq!(control.remediation, OVERLAY_REMEDIATION, "{control:#?}");
}

/// A package that states no `requires_engine` still names the package and
/// this engine, and says it states no range.
#[test]
fn a_package_with_no_requires_engine_says_it_states_none() {
    let root = Root::new("mechanism-upgrade-no-range");
    append(&root.at, PACKAGE, PACKAGE_CONTROL);
    replace(&root.at, MANIFEST, "requires_engine: \">=0.19.0 <2\"\n", "");
    resolve(&root);
    let found = findings(&root);
    let control = on(&found, "CT-UP-1");
    assert!(
        control.message.contains("states no `requires_engine`"),
        "{control:#?}"
    );
    assert!(control.message.contains(ENGINE), "{control:#?}");
    assert!(
        control.remediation.starts_with("a later engine"),
        "{control:#?}"
    );
}

/// The read set names the package manifest the provenance read, so a gate
/// over a later tree sees a `requires_engine` edit. The scratch root declares
/// no digest pin, and that matters: a pin already names every vendored file.
#[test]
fn the_read_set_names_the_package_manifest_where_no_pin_covers_it() {
    let root = Root::new("mechanism-upgrade-read-set");
    let consumer = std::fs::read_to_string(root.at.join(".headwater/taxonomy.yml"))
        .expect("the declaration reads");
    assert!(
        !consumer.contains("digest: sha256:"),
        "the scratch root declares no pin, so only the provenance names the manifest"
    );
    let set = root.at.join("read-set.out");
    let ran = root.run(&["check", "--read-set", set.to_str().expect("a UTF-8 path")]);
    assert!(ran.code.is_some(), "the check ran: {ran:?}");
    let written = std::fs::read_to_string(&set).expect("the read set was written");
    assert!(
        written.contains(MANIFEST),
        "the read set names {MANIFEST}: {}",
        written
            .lines()
            .filter(|line| line.contains(".headwater/"))
            .collect::<Vec<_>>()
            .join("\n")
    );
}
