// SPDX-License-Identifier: Apache-2.0
//! The lock's own fixtures.
//!
//! [The check layer](../../../../docs/spec/check-layer.md#the-correctness-roots)
//! names "the overlay resolver and the lock" one correctness-root entry, and it
//! says of the lock that "a committed and diffable lock decreases the risk but
//! does not test the resolver". The converse is what this file is for: the
//! resolver's fixtures do not test the lock either. So the lock carries its own,
//! and they answer the two questions that are the lock's alone.
//!
//! - **`identity.record`** — does the identity that the lock uses agree with the
//!   identity that [the taxonomy model](../../../../docs/spec/taxonomy-model.md) requires? [The taxonomy model](../../../../docs/spec/taxonomy-model.md) says any legal order of an overlay
//!   set gives "the same resolved taxonomy", and the lock hashes text. So every
//!   permutation of every case is resolved and hashed, and one digest per case is
//!   the claim. This is `confluence.record` restated in the coordinate that
//!   `check` actually reads.
//! - **`corpus.lock`** — this repository's own lock, at the grain the other
//!   corpus records use: the digest, the sources with theirs, and nothing that
//!   moves when somebody writes a sentence.
//!
//!     HEADWATER_BLESS=1 cargo test -p headwater-lock --test fixtures
//!
//! Read the diff before committing it. A blessed fixture is the change.

use headwater_resolve::{resolve, Role, Source};
use std::path::{Path, PathBuf};

fn repository_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../..")
        .canonicalize()
        .expect("the repository root")
}

fn fixtures_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures")
}

fn compare(path: &Path, actual: &str) {
    if std::env::var_os("HEADWATER_BLESS").is_some() {
        std::fs::create_dir_all(path.parent().expect("a directory")).expect("cannot create it");
        std::fs::write(path, actual).expect("cannot write the expectation");
        return;
    }
    let expected = std::fs::read_to_string(path).unwrap_or_else(|e| {
        panic!(
            "{}: {e}. Run with HEADWATER_BLESS=1 to record it.",
            path.display()
        )
    });
    assert_eq!(expected, actual, "\n{} is out of date", path.display());
}

/// The resolver's own cases, which are the overlay sets that exist.
fn cases() -> Vec<PathBuf> {
    let mut found: Vec<PathBuf> =
        std::fs::read_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("../resolve/fixtures/cases"))
            .expect("the resolver's case directory")
            .map(|entry| entry.expect("a directory entry").path())
            .filter(|path| path.is_dir())
            .collect();
    found.sort();
    found
}

fn sources(case: &Path) -> Vec<Source> {
    let base = case.join("base.yml");
    let mut out =
        vec![Source::read(&base, "base.yml", Role::Taxonomy).expect("the base package loads")];
    let mut overlays: Vec<PathBuf> = std::fs::read_dir(case)
        .expect("a case directory")
        .map(|entry| entry.expect("a directory entry").path())
        .filter(|path| {
            path.file_name()
                .is_some_and(|found| found.to_string_lossy().starts_with("overlay-"))
        })
        .collect();
    overlays.sort();
    for overlay in overlays {
        let shown = overlay.file_name().unwrap().to_string_lossy().to_string();
        let source = Source::read(&overlay, &shown, Role::Overlay).expect("an overlay loads");
        out.push(match selected_as(&shown) {
            Some(bundle) => source.selected_as(&bundle),
            None if shown == "overlay-adopter.yml" => source.adopter(),
            None if shown == "overlay-hub.yml" => source.hub(),
            None => source,
        });
    }
    out
}

/// `overlay-<n>-<name>.yml` is the bundle `<name>`, as the resolver's own
/// harness reads it, so a case whose bundles name each other in `requires`
/// resolves here as it does there. An unnumbered `overlay-adopter.yml` is the
/// adopter's overlay, which applies after every bundle (#2022), for the same
/// reason, and an unnumbered `overlay-hub.yml` is an assembly's hub layer,
/// which takes the same order (HW-DR-0145).
fn selected_as(file: &str) -> Option<String> {
    let rest = file.strip_prefix("overlay-")?.strip_suffix(".yml")?;
    let (number, name) = rest.split_once('-')?;
    (!number.is_empty() && number.bytes().all(|byte| byte.is_ascii_digit()))
        .then(|| name.to_string())
}

/// This repository's own selection: `design-spec`, `decision-record` and
/// `requirement-verification` each require `evidence-and-obligation`. Every
/// one of the 24 orders of the four is written out (#2017 wrote four of them).
/// The order of `bundles:` is not part of a lock's identity (owner ruling of
/// 2026-09-30 on #1432): a bundle applies after every bundle its `requires`
/// names, and bundles that are ready together apply in name order. So all 24
/// orders write one lock, byte for byte, and that lock is the committed
/// `.headwater/taxonomy.lock`, which `resolve --check` compares.
#[test]
fn every_order_of_a_selection_writes_one_lock_with_dependencies_first_and_the_rest_in_name_order() {
    let root = repository_root();
    let consumer = headwater_resolve::package::consumer(&root).expect("this repository's consumer");
    let adoption = headwater_lock::authored_at(&root);
    let mut locks: Vec<String> = Vec::new();
    for order in permutations(consumer.bundles.len()) {
        let mut trial = consumer.clone();
        trial.bundles = order
            .iter()
            .map(|index| consumer.bundles[*index].clone())
            .collect();
        let sources = headwater_resolve::package::sources(&root, &trial).expect("its sources");
        // As the CLI resolves: the package has a projection for each agent tool,
        // and the consumer's selection is what leaves the others out.
        let resolution =
            headwater_resolve::resolve_corpus(&sources, &trial).expect("every order resolves");
        locks.push(
            headwater_lock::write(
                &trial.package,
                &trial.version,
                &sources,
                &resolution,
                adoption.payload(),
            )
            .expect("it validates"),
        );
    }
    assert_eq!(locks.len(), 24, "every order of four bundles");
    let distinct: std::collections::BTreeSet<&String> = locks.iter().collect();
    assert_eq!(distinct.len(), 1, "two orders wrote two locks");
    let committed = std::fs::read_to_string(root.join(".headwater/taxonomy.lock"))
        .expect("this repository commits its lock");
    for lock in &locks {
        assert!(
            matches!(
                headwater_lock::diverged(&committed, lock),
                headwater_lock::Divergence::Same
            ),
            "a reordered selection reads as a stale lock"
        );
    }
    let at = |bundle: &str| {
        locks[0]
            .find(&format!("bundles/{bundle}/bundle.yml"))
            .unwrap_or_else(|| panic!("{bundle} is listed"))
    };
    assert!(at("evidence-and-obligation") < at("design-spec"));
    assert!(at("evidence-and-obligation") < at("decision-record"));
    assert!(at("evidence-and-obligation") < at("requirement-verification"));
    assert!(at("decision-record") < at("design-spec"));
    assert!(at("design-spec") < at("requirement-verification"));
}

/// One digest per case, over every legal order of its overlays.
///
/// This is the decision of [#51](https://github.com/headwater-ai/headwater/issues/51)
/// under test rather than in a comment. If the canonical writer stopped
/// normalizing key order or scalar style, two orders would produce two digests
/// and this record would move, which is what a reviewer needs to see.
#[test]
fn every_order_of_an_overlay_set_produces_one_digest() {
    let mut out = String::new();
    for case in cases() {
        let name = case
            .file_name()
            .expect("a name")
            .to_string_lossy()
            .to_string();
        let sources = sources(&case);
        let (base, overlays) = sources.split_first().expect("a base");

        let mut digests: Vec<String> = Vec::new();
        let orders = permutations(overlays.len());
        for order in &orders {
            let mut set = vec![base.clone()];
            set.extend(order.iter().map(|index| overlays[*index].clone()));
            match resolve(&set) {
                Ok(resolution) => digests.push(headwater_lock::digest(&resolution.render())),
                Err(_) => digests.push(String::from("refused")),
            }
        }
        digests.dedup();
        assert_eq!(
            digests.len(),
            1,
            "{name} hashes to {} different locks under {} orders",
            digests.len(),
            orders.len()
        );
        out.push_str(&format!(
            "{name}: {} order{}, {}\n",
            orders.len(),
            if orders.len() == 1 { "" } else { "s" },
            digests[0]
        ));
    }
    compare(&fixtures_dir().join("identity.record"), &out);
}

/// A digest is over the canonical text and over nothing else.
///
/// The failure this guards is a lock whose number depends on how the file laid
/// the taxonomy out. Then a change to the header would read as a schema change,
/// and `resolve --check` would be red for a reason no reviewer could find.
#[test]
fn the_digest_is_over_the_canonical_text_and_not_the_file() {
    let root = repository_root();
    let repository = headwater_resolve::repository(&root).expect("this repository resolves");
    let sources =
        headwater_resolve::package::sources(&root, &repository.consumer).expect("its sources");
    let text = headwater_lock::write(
        &repository.consumer.package,
        &repository.consumer.version,
        &sources,
        &repository.resolution,
        headwater_lock::authored_at(&root).payload(),
    )
    .expect("it validates");

    let lock = headwater_lock::read(&text).expect("the lock reads");
    assert_eq!(
        lock.digest,
        headwater_lock::digest(&repository.resolution.render())
    );
    assert_eq!(lock.canonical(), repository.resolution.render());
}

/// This repository's own lock, and the one the working tree holds.
///
/// The committed lock is compared against what the sources resolve to, which is
/// `taxonomy resolve --check` as a test. CI runs the verb as well, because the
/// verb is what an author runs and a test is not.
#[test]
fn the_committed_lock_is_what_the_sources_resolve_to() {
    let root = repository_root();
    let repository = headwater_resolve::repository(&root).expect("this repository resolves");
    let sources =
        headwater_resolve::package::sources(&root, &repository.consumer).expect("its sources");
    let text = headwater_lock::write(
        &repository.consumer.package,
        &repository.consumer.version,
        &sources,
        // `taxonomy resolve` carries the adoption payload through, so a test
        // of what the sources resolve to has to carry it through as well.
        // Without this the assertion below would read as "the sources moved"
        // every time an adopter edited a task.
        &repository.resolution,
        headwater_lock::authored_at(&root).payload(),
    )
    .expect("it validates");

    let committed = std::fs::read_to_string(root.join(headwater_lock::LOCK))
        .expect("the lock is committed. Run `headwater taxonomy resolve`");
    assert_eq!(
        committed, text,
        "the committed lock is not what the sources resolve to. \
         Run `headwater taxonomy resolve`"
    );

    let lock = headwater_lock::read(&committed).expect("the committed lock reads");
    assert!(
        lock.moved(&root).is_empty(),
        "a source moved under the lock"
    );

    let mut out = String::new();
    out.push_str(&format!("{} {}\n", lock.package, lock.version));
    out.push_str(&format!("{}\n\nsources\n", lock.digest));
    for source in &lock.sources {
        out.push_str(&format!("  {} {}\n", source.digest, source.path));
    }
    out.push_str(&format!(
        "\n{} lines of canonical taxonomy\n",
        lock.canonical().lines().count()
    ));
    compare(&fixtures_dir().join("corpus.lock"), &out);
}

/// A freshly written lock always carries the rule set this engine runs, and
/// reads back clean under it.
#[test]
fn a_freshly_written_lock_always_carries_the_current_rule_set_and_reads_back_clean() {
    let root = repository_root();
    let repository = headwater_resolve::repository(&root).expect("this repository resolves");
    let sources =
        headwater_resolve::package::sources(&root, &repository.consumer).expect("its sources");
    let text = headwater_lock::write(
        &repository.consumer.package,
        &repository.consumer.version,
        &sources,
        &repository.resolution,
        headwater_lock::authored_at(&root).payload(),
    )
    .expect("it validates");
    assert!(
        text.contains(&format!(
            "  rules: {}\n",
            headwater_resolve::rules::RULE_SET
        )),
        "{text}"
    );

    let lock = headwater_lock::read(&text).expect("the lock reads");
    assert_eq!(lock.rules, headwater_resolve::rules::RULE_SET);
}

/// A lock at the current `FORMAT` whose `rules` no longer names this engine's
/// rule set is refused, and the refusal names the remedy.
///
/// A missing `rules` field is a different case, already covered by `FORMAT`:
/// a lock old enough to lack the field is at an earlier format and is refused
/// there, before this one's code path is reached. This is the case only the
/// new field itself distinguishes: the field is present, and it is stale.
#[test]
fn a_lock_whose_rules_field_is_stale_is_refused_and_names_the_remedy() {
    let root = repository_root();
    let repository = headwater_resolve::repository(&root).expect("this repository resolves");
    let sources =
        headwater_resolve::package::sources(&root, &repository.consumer).expect("its sources");
    let text = headwater_lock::write(
        &repository.consumer.package,
        &repository.consumer.version,
        &sources,
        &repository.resolution,
        headwater_lock::authored_at(&root).payload(),
    )
    .expect("it validates");

    let current = headwater_resolve::rules::RULE_SET;
    let stale = text.replacen(
        &format!("  rules: {current}\n"),
        &format!("  rules: {}\n", current + 1),
        1,
    );
    assert_ne!(stale, text, "the fixture did not move the `rules` field");

    let error = headwater_lock::read(&stale).expect_err("a stale rule set is refused");
    assert!(
        matches!(
            &error,
            headwater_lock::LockError::RuleSet { found, current: seen }
                if found.as_deref() == Some(&(current + 1).to_string()) && *seen == current
        ),
        "{error:?}"
    );
    let message = error.to_string();
    assert!(message.contains("headwater taxonomy resolve"), "{message}");
}

/// This repository's own lock, at the current `FORMAT`, as a text to mutate.
fn corpus_lock_text() -> String {
    let root = repository_root();
    let repository = headwater_resolve::repository(&root).expect("this repository resolves");
    let sources =
        headwater_resolve::package::sources(&root, &repository.consumer).expect("its sources");
    headwater_lock::write(
        &repository.consumer.package,
        &repository.consumer.version,
        &sources,
        &repository.resolution,
        headwater_lock::authored_at(&root).payload(),
    )
    .expect("it validates")
}

/// A lock whose `format` token is not the one this engine writes is refused
/// with a message that names neither party as newer, and that names the remedy.
///
/// The guard is a string inequality on the declared token, so it establishes a
/// mismatch and nothing else. `2` is the population an adopter meets: `FORMAT`
/// moved 2 to 3, so a lock written before that upgrade lands here, and a message
/// claiming a newer engine wrote it states the reverse of what happened.
#[test]
fn an_old_format_lock_is_refused_without_saying_which_engine_is_newer() {
    let text = corpus_lock_text();
    let old = text.replacen(
        &format!("  format: {}\n", headwater_lock::FORMAT),
        "  format: 2\n",
        1,
    );
    assert_ne!(old, text, "the fixture did not move the `format` field");

    let error = headwater_lock::read(&old).expect_err("an old format is refused");
    assert!(
        matches!(
            &error,
            headwater_lock::LockError::Format { found } if found == "2"
        ),
        "{error:?}"
    );
    let message = error.to_string();
    assert!(
        !message.to_lowercase().contains("newer"),
        "the message names a direction the guard never compared: {message}"
    );
    assert!(!message.to_lowercase().contains("older"), "{message}");
    assert!(message.contains("headwater taxonomy resolve"), "{message}");
    assert!(message.contains('2'), "{message}");
}

/// A `format` token that is not a number at all refuses the same way.
///
/// This is the population the guard cannot order in either direction, so it is
/// the case that stops a later author from "fixing" the message by comparing
/// integers: there is no integer here to compare.
#[test]
fn a_format_that_is_not_a_number_is_refused_with_the_same_wording() {
    let text = corpus_lock_text();
    let odd = text.replacen(
        &format!("  format: {}\n", headwater_lock::FORMAT),
        "  format: draft\n",
        1,
    );
    assert_ne!(odd, text, "the fixture did not move the `format` field");

    let error = headwater_lock::read(&odd).expect_err("an unreadable format is refused");
    assert!(
        matches!(
            &error,
            headwater_lock::LockError::Format { found } if found == "draft"
        ),
        "{error:?}"
    );
    let message = error.to_string();
    assert!(!message.to_lowercase().contains("newer"), "{message}");
    assert!(!message.to_lowercase().contains("older"), "{message}");
    assert!(message.contains("headwater taxonomy resolve"), "{message}");
    assert!(message.contains("draft"), "{message}");
}

/// Every permutation of `count` items, as index lists. Heap's algorithm.
fn permutations(count: usize) -> Vec<Vec<usize>> {
    let mut current: Vec<usize> = (0..count).collect();
    let mut out = vec![current.clone()];
    let mut counters = vec![0; count];
    let mut index = 0;
    while index < count {
        if counters[index] < index {
            let swap = if index % 2 == 0 { 0 } else { counters[index] };
            current.swap(swap, index);
            out.push(current.clone());
            counters[index] += 1;
            index = 0;
        } else {
            counters[index] = 0;
            index += 1;
        }
    }
    out
}
