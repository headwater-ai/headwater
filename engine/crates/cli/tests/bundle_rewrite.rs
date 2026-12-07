// SPDX-License-Identifier: Apache-2.0
//! A bundle holds no `override` and no `remove` (#2342).
//!
//! # The defect this target exists for
//!
//! [Distribution and federation](../../../../docs/spec/distribution-and-federation.md#publishing)
//! states the rule, and until #2342 no part of the engine read it. A package
//! whose bundle overrode the base published with exit 0, and every consumer
//! that selected the bundle had the override applied. An adopter used exactly
//! that to share one organization's changes across repositories, because the
//! engine had no other place to put them.
//!
//! So `taxonomy publish` now refuses such a package, names each operation and
//! the remedy, and writes nothing. `taxonomy resolve` warns and still resolves
//! for one engine minor release, so that a consumer of an artifact an older
//! engine published is not stopped by an upgrade. The role is the source's
//! `selected_as`, so the adopter's overlay is never read as a bundle.
//!
//! # The root each case runs over
//!
//! [`Root`], which copies this repository's package, bundles, overlay and
//! consumer declaration, for the reason `diff.rs` gives.

use std::path::{Path, PathBuf};

mod common;
use common::{Ran, Root};

/// The bundle every case edits. The consumer this root copies selects it.
const BUNDLE: &str = "docs/taxonomies/decision-record/bundle.yml";

/// Two leaves of the base package that no bundle and no overlay writes, so an
/// `override` of one and a `remove` of the other resolve on their own terms and
/// the only thing left to refuse is that a bundle holds them.
const OVERRIDE: &str = "override.purposes.rationale.intent";
const REMOVE: &str = "remove.purposes.behavior.answers";

/// The two operations, as a block appended to a bundle or an overlay.
const REWRITES: &str = "\noverride:\n  purposes.rationale.intent: explain why a choice was made\n\
                        \nremove:\n  - purposes.behavior.answers\n";

/// The warning lead `taxonomy resolve` prints once per run.
const WARNING: &str = "warning: a selected bundle holds an `override` or a `remove`";

fn append(path: &Path, block: &str) {
    let text = std::fs::read_to_string(path).expect("the source reads");
    std::fs::write(path, format!("{text}{block}")).expect("the source writes");
}

fn publish(root: &Root, out: &Path) -> Ran {
    root.run(&[
        "taxonomy",
        "publish",
        "--out",
        out.to_str().expect("utf-8"),
    ])
}

#[test]
fn a_bundle_that_overrides_or_removes_does_not_publish_and_names_the_hub_layer() {
    let root = Root::new("bundle-rewrite-publish");

    // The control first: the package as this repository ships it publishes.
    let clean = root.at.join("released").join("clean");
    let ran = publish(&root, &clean);
    assert_eq!(ran.code, Some(0), "the shipped package publishes: {ran:?}");

    append(&root.at.join(BUNDLE), REWRITES);
    let out: PathBuf = root.at.join("released").join("rewritten");
    let ran = publish(&root, &out);

    assert_eq!(ran.code, Some(1), "a bundle that rewrites the base does not publish: {ran:?}");
    for needle in [
        BUNDLE,
        OVERRIDE,
        REMOVE,
        "a bundle holds no `override` and no `remove`",
        "hub layer",
        "assembly overlay",
        "HW-DR-0145",
    ] {
        assert!(ran.err.contains(needle), "the refusal names `{needle}`: {ran:?}");
    }
    assert!(!out.exists(), "a refused publish writes nothing at --out");
}

#[test]
fn a_consumer_of_a_bundle_that_overrides_resolves_with_one_warning_and_passes_check_strict() {
    let root = Root::new("bundle-rewrite-resolve");

    // The control: the eight shipped bundles hold no rewrite, so the root as
    // copied resolves with no warning.
    let ran = root.run(&["taxonomy", "resolve"]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    assert!(!ran.err.contains(WARNING), "the shipped bundles warn about nothing: {ran:?}");

    append(&root.at.join(BUNDLE), REWRITES);
    let ran = root.run(&["taxonomy", "resolve"]);
    assert_eq!(ran.code, Some(0), "the consumer still resolves: {ran:?}");
    assert_eq!(ran.err.matches(WARNING).count(), 1, "exactly one warning: {ran:?}");
    for needle in [
        format!("  {BUNDLE}  {OVERRIDE}\n"),
        format!("  {BUNDLE}  {REMOVE}\n"),
        "hub layer".to_string(),
        "refuses it from the next".to_string(),
    ] {
        assert!(ran.err.contains(&needle), "the warning names `{needle}`: {ran:?}");
    }
    // In application order, which is the order the bundle writes them.
    let first = ran.err.find(OVERRIDE).expect("the override is named");
    let second = ran.err.find(REMOVE).expect("the remove is named");
    assert!(first < second, "the operations are named in application order: {ran:?}");

    let lock = std::fs::read_to_string(root.at.join(".headwater/taxonomy.lock"))
        .expect("the lock is written");
    assert!(
        lock.contains("explain why a choice was made\n"),
        "the override is still applied in the window"
    );

    let validated = root.run(&["taxonomy", "validate"]);
    assert_eq!(validated.code, Some(0), "{validated:?}");
    assert_eq!(validated.out.matches(WARNING).count(), 1, "{validated:?}");

    let checked = root.run(&["check", "--strict"]);
    assert_eq!(checked.code, Some(0), "check --strict passes: {checked:?}");
}

#[test]
fn the_same_operations_in_the_adopters_overlay_are_not_read_as_a_bundle() {
    let root = Root::new("bundle-rewrite-overlay");
    // The overlay this root copies already holds an `override:` block, so the
    // override joins it rather than writing the key a second time.
    let overlay = root.at.join(".headwater/overlay.yml");
    let text = std::fs::read_to_string(&overlay).expect("the overlay reads");
    let from = "\noverride:\n";
    assert_eq!(text.matches(from).count(), 1, "the overlay holds one `override:` block");
    std::fs::write(
        &overlay,
        text.replacen(
            from,
            "\noverride:\n  purposes.rationale.intent: explain why a choice was made\n",
            1,
        ) + "\nremove:\n  - purposes.behavior.answers\n",
    )
    .expect("the overlay writes");

    let ran = root.run(&["taxonomy", "resolve"]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    assert!(!ran.err.contains(WARNING), "the adopter's overlay is not a bundle: {ran:?}");

    let validated = root.run(&["taxonomy", "validate"]);
    assert_eq!(validated.code, Some(0), "{validated:?}");
    assert!(!validated.out.contains(WARNING), "{validated:?}");

    // `publish` reads the package and its bundles, never the consumer overlay.
    let out = root.at.join("released").join("overlay");
    let ran = publish(&root, &out);
    assert_eq!(ran.code, Some(0), "{ran:?}");
}
