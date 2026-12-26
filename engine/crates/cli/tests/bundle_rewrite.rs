// SPDX-License-Identifier: Apache-2.0
//! A bundle holds no `override` and no `remove` (#2342).
//!
//! # The defect this file exists for
//!
//! [Distribution and federation](../../../../docs/spec/distribution-and-federation.md#publishing)
//! states the rule, and until #2342 no part of the engine read it. A package
//! whose bundle overrode the base published with exit 0, and every consumer
//! that selected the bundle had the override applied. An adopter used exactly
//! that to share one organization's changes across repositories, because the
//! engine had no other place to put them.
//!
//! So `taxonomy publish` now refuses such a package, names each operation and
//! the remedy, and writes nothing. `taxonomy resolve` and `taxonomy validate`
//! refuse a consumer whose selected bundle holds one, name the same things,
//! and leave the lock as it was. From v0.10.0 to v0.14.0 they only warned. The
//! role is the source's `selected_as`, so neither the adopter's overlay nor an
//! assembly overlay is ever read as a bundle.
//!
//! # The root each case runs over
//!
//! [`Root`], which copies this repository's package, bundles, overlay and
//! consumer declaration, for the reason `diff.rs` gives.

use std::path::{Path, PathBuf};

use crate::common;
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

/// The rule each refused operation names, in every verb that refuses one.
const REFUSAL: &str = "a bundle holds no `override` and no `remove`";

fn append(path: &Path, block: &str) {
    let text = std::fs::read_to_string(path).expect("the source reads");
    std::fs::write(path, format!("{text}{block}")).expect("the source writes");
}

/// Write the claim file of the one decision record the copied corpus holds,
/// which the root does not copy, so that `check --strict` measures this change
/// and not the claim store ([HW-DR-0054]).
///
/// [HW-DR-0054]: ../../../../docs/decisions/0054-the-upper-bound-of-a-reconcile-first-allocator-is-the-corpus-and-a-claim-store.md
fn claim_the_one_decision(root: &Root) {
    let claim = root.at.join(".headwater/ids/decision_id/HW-DR-0001");
    std::fs::create_dir_all(claim.parent().expect("it has a parent")).expect("the store is made");
    std::fs::write(claim, "docs/decisions/0001-the-warrant-a-person-set.md\n")
        .expect("the claim writes");
}

/// The recipe this repository's package ships, `assemblies/starter/`. It
/// selects `decision-record`, the bundle every case edits.
const STARTER: &str = ".headwater/packages/headwater-standard/assemblies/starter";

/// Pin the starter recipe to the version the root pins its copy at, 1.0.0. The
/// recipe pins the version this repository ships, so it follows the copy.
fn starter(root: &Root) -> PathBuf {
    let recipe = root.at.join(STARTER).join("assembly.yml");
    let text = std::fs::read_to_string(&recipe).expect("the recipe reads");
    let pinned: String = text
        .lines()
        .map(|line| {
            match line
                .trim_start()
                .strip_prefix("package: headwater/standard@")
            {
                Some(_) => "  package: headwater/standard@1.0.0\n".to_string(),
                None => format!("{line}\n"),
            }
        })
        .collect();
    assert_ne!(pinned, text, "the recipe pins a version of its source");
    std::fs::write(&recipe, pinned).expect("the recipe writes");
    recipe
}

fn publish_assembly(root: &Root, out: &Path) -> Ran {
    root.run(&[
        "taxonomy",
        "publish",
        "--assembly",
        "starter",
        "--out",
        out.to_str().expect("utf-8"),
    ])
}

fn publish(root: &Root, out: &Path) -> Ran {
    root.run(&["taxonomy", "publish", "--out", out.to_str().expect("utf-8")])
}

#[test]
fn a_bundle_that_overrides_or_removes_does_not_publish_and_names_the_hub_layer() {
    let root = Root::new("bundle-rewrite-publish");
    let recipe = starter(&root);
    let bundle = std::fs::read_to_string(root.at.join(BUNDLE)).expect("the bundle reads");

    // The control first: the package as this repository ships it publishes.
    let clean = root.at.join("released").join("clean");
    let ran = publish(&root, &clean);
    assert_eq!(ran.code, Some(0), "the shipped package publishes: {ran:?}");

    append(&root.at.join(BUNDLE), REWRITES);
    let out: PathBuf = root.at.join("released").join("rewritten");
    let ran = publish(&root, &out);

    assert_eq!(
        ran.code,
        Some(1),
        "a bundle that rewrites the base does not publish: {ran:?}"
    );
    for needle in [
        BUNDLE,
        OVERRIDE,
        REMOVE,
        "a bundle holds no `override` and no `remove`",
        "hub layer",
        "assembly overlay",
        "HW-DR-0145",
    ] {
        assert!(
            ran.err.contains(needle),
            "the refusal names `{needle}`: {ran:?}"
        );
    }
    assert!(!out.exists(), "a refused publish writes nothing at --out");

    // The remedy the refusal names: the same two operations in the hub layer
    // of an assembly that selects the bundle (HW-DR-0145). The hub layer is
    // not a bundle, so the recipe flattens and publishes, and the flattened
    // taxonomy carries the override.
    std::fs::write(root.at.join(BUNDLE), &bundle).expect("the bundle is restored");
    std::fs::write(root.at.join(STARTER).join("overlay.yml"), REWRITES)
        .expect("the hub layer writes");
    append(&recipe, "overlay: overlay.yml\n");
    let flattened = root.at.join("released").join("hub");
    let ran = publish_assembly(&root, &flattened);
    assert_eq!(
        ran.code,
        Some(0),
        "the same operations publish from the hub layer: {ran:?}"
    );
    assert!(
        !ran.err.contains(REFUSAL),
        "the hub layer is not a bundle: {ran:?}"
    );
    let taxonomy = std::fs::read_to_string(flattened.join("taxonomy.yml"))
        .expect("the flattened taxonomy reads");
    assert!(
        taxonomy.contains("explain why a choice was made\n")
            || taxonomy.contains("explain why a choice was made\"\n"),
        "the flattened taxonomy carries the hub override"
    );
}

#[test]
fn a_consumer_of_a_bundle_that_overrides_or_removes_does_not_resolve_and_the_lock_is_unchanged() {
    let root = Root::new("bundle-rewrite-resolve");
    claim_the_one_decision(&root);

    // The control: the eight shipped bundles hold no rewrite, so the root as
    // copied resolves with no refusal.
    let ran = root.run(&["taxonomy", "resolve"]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    assert!(
        !ran.err.contains(REFUSAL),
        "the shipped bundles hold no rewrite: {ran:?}"
    );

    let checked = root.run(&["check", "--strict"]);
    assert_eq!(
        checked.code,
        Some(0),
        "the control passes check --strict: {checked:?}"
    );

    let lock_path = root.at.join(".headwater/taxonomy.lock");
    let lock = std::fs::read(&lock_path).expect("the lock is written");
    append(&root.at.join(BUNDLE), REWRITES);
    let ran = root.run(&["taxonomy", "resolve"]);
    assert_eq!(ran.code, Some(1), "the consumer does not resolve: {ran:?}");
    for needle in [
        BUNDLE,
        OVERRIDE,
        REMOVE,
        REFUSAL,
        "hub layer",
        "assembly overlay",
        "HW-DR-0145",
    ] {
        assert!(
            ran.err.contains(needle),
            "the refusal names `{needle}`: {ran:?}"
        );
    }
    assert!(
        !ran.err.contains("warning:"),
        "a refusal, not a warning: {ran:?}"
    );
    // In application order, which is the order the bundle writes them.
    let first = ran.err.find(OVERRIDE).expect("the override is named");
    let second = ran.err.find(REMOVE).expect("the remove is named");
    assert!(
        first < second,
        "the operations are named in application order: {ran:?}"
    );
    assert_eq!(
        std::fs::read(&lock_path).expect("the lock reads"),
        lock,
        "a refused resolve leaves the lock byte for byte as it was"
    );

    let ran = root.run(&["taxonomy", "resolve", "--check"]);
    assert_eq!(ran.code, Some(1), "--check refuses it too: {ran:?}");
    assert!(ran.err.contains(OVERRIDE), "{ran:?}");

    let validated = root.run(&["taxonomy", "validate"]);
    assert_eq!(
        validated.code,
        Some(1),
        "validate refuses it: {validated:?}"
    );
    for needle in [BUNDLE, OVERRIDE, REMOVE, REFUSAL, "hub layer"] {
        assert!(
            validated.err.contains(needle),
            "validate names `{needle}`: {validated:?}"
        );
    }
}

/// The common case: a bundle that holds one operation, not two. Each kind of
/// operation on its own refuses, so a refusal that counted past one would fail
/// here and not in the case above.
#[test]
fn a_bundle_that_holds_one_override_or_one_remove_alone_does_not_resolve() {
    let root = Root::new("bundle-rewrite-one");
    let bundle_path = root.at.join(BUNDLE);
    let bundle = std::fs::read_to_string(&bundle_path).expect("the bundle reads");
    let ran = root.run(&["taxonomy", "resolve"]);
    assert_eq!(ran.code, Some(0), "the control resolves: {ran:?}");
    let lock_path = root.at.join(".headwater/taxonomy.lock");
    let lock = std::fs::read(&lock_path).expect("the lock is written");

    for (block, named, absent) in [
        (
            "\nremove:\n  - purposes.behavior.answers\n",
            REMOVE,
            OVERRIDE,
        ),
        (
            "\noverride:\n  purposes.rationale.intent: explain why a choice was made\n",
            OVERRIDE,
            REMOVE,
        ),
    ] {
        std::fs::write(&bundle_path, format!("{bundle}{block}")).expect("the bundle writes");
        for verb in [&["taxonomy", "resolve"][..], &["taxonomy", "validate"][..]] {
            let ran = root.run(verb);
            assert_eq!(ran.code, Some(1), "one `{named}` alone refuses: {ran:?}");
            for needle in [BUNDLE, named, REFUSAL, "hub layer", "holds 1 "] {
                assert!(
                    ran.err.contains(needle),
                    "the refusal names `{needle}`: {ran:?}"
                );
            }
            assert!(!ran.err.contains(absent), "{ran:?}");
        }
        assert_eq!(
            std::fs::read(&lock_path).expect("the lock reads"),
            lock,
            "a refused resolve leaves the lock as it was"
        );
    }
}

#[test]
fn the_same_operations_in_the_adopters_overlay_are_not_read_as_a_bundle() {
    let root = Root::new("bundle-rewrite-overlay");
    // The overlay this root copies already holds an `override:` block and a
    // `remove:` list, so each operation joins its own.
    let overlay = root.at.join(".headwater/overlay.yml");
    let text = std::fs::read_to_string(&overlay).expect("the overlay reads");
    let from = "\noverride:\n";
    assert_eq!(
        text.matches(from).count(),
        1,
        "the overlay holds one `override:` block"
    );
    let removal = "\nremove: [kinds.governed_document.language]\n";
    assert_eq!(
        text.matches(removal).count(),
        1,
        "the overlay holds one `remove:` list"
    );
    std::fs::write(
        &overlay,
        text.replacen(
            from,
            "\noverride:\n  purposes.rationale.intent: explain why a choice was made\n",
            1,
        )
        .replacen(
            removal,
            "\nremove: [kinds.governed_document.language, purposes.behavior.answers]\n",
            1,
        ),
    )
    .expect("the overlay writes");

    let ran = root.run(&["taxonomy", "resolve"]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    assert!(
        !ran.err.contains(REFUSAL),
        "the adopter's overlay is not a bundle: {ran:?}"
    );

    let validated = root.run(&["taxonomy", "validate"]);
    assert_eq!(validated.code, Some(0), "{validated:?}");
    assert!(!validated.err.contains(REFUSAL), "{validated:?}");

    // `publish` reads the package and its bundles, never the consumer overlay.
    let out = root.at.join("released").join("overlay");
    let ran = publish(&root, &out);
    assert_eq!(ran.code, Some(0), "{ran:?}");
}

#[test]
fn an_assembly_that_selects_a_bundle_that_overrides_does_not_publish() {
    let root = Root::new("bundle-rewrite-assembly");
    starter(&root);
    let assembly = |out: &Path| publish_assembly(&root, out);

    // The control: the recipe as this repository ships it publishes.
    let ran = assembly(&root.at.join("released").join("starter-clean"));
    assert_eq!(ran.code, Some(0), "the shipped recipe publishes: {ran:?}");

    append(&root.at.join(BUNDLE), REWRITES);
    let out = root.at.join("released").join("starter-rewritten");
    let ran = assembly(&out);
    assert_eq!(
        ran.code,
        Some(1),
        "a selected bundle that rewrites does not flatten: {ran:?}"
    );
    for needle in [BUNDLE, OVERRIDE, REMOVE, "hub layer"] {
        assert!(
            ran.err.contains(needle),
            "the refusal names `{needle}`: {ran:?}"
        );
    }
    assert!(!out.exists(), "a refused publish writes nothing at --out");
}
