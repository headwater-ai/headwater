// SPDX-License-Identifier: Apache-2.0
//! An organization's hub publishes an assembly whose overlay is a hub layer,
//! and each repository pins the flattened package and writes one overlay
//! (HW-DR-0145, #2338).
//!
//! # The defect this file exists for
//!
//! Before HW-DR-0145 an assembly overlay could only add a relation whose `from`
//! and `to` kinds came from two selected bundles. An organization that wanted
//! one more kind, one more lifecycle state and one shelf fewer for every
//! repository it runs had two workarounds: a composer that wrote each
//! repository's overlay, or a hub package with `override` leaves in a bundle,
//! which the spec forbids. Over `headwater/standard`, a hub overlay that adds a
//! kind, overrides a lifecycle and removes a shelf was refused for each of its
//! three operations, and nothing was published.
//!
//! # The root it runs over
//!
//! A copy of this repository's vendored `.headwater/packages/headwater-standard/`,
//! because `taxonomy-source/headwater-standard/` has no `bundles/`. The copy
//! drops the shipped `starter` recipe and adds `assemblies/acme/`. The version
//! the recipe pins is read from the copied manifest at test time, so a republish
//! of `headwater/standard` does not redden this case.

use std::path::{Path, PathBuf};
use std::process::Command;

fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../..")
        .canonicalize()
        .expect("the repository root resolves")
}

/// A scratch tree that removes itself, named for the case that made it.
struct Root(PathBuf);

impl Root {
    fn scratch(label: &str) -> Root {
        let at = std::env::temp_dir().join(format!(
            "headwater-cli-hub-layer-{}-{label}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&at);
        std::fs::create_dir_all(&at).expect("the scratch tree is made");
        Root(at)
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for Root {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn write(path: &Path, text: &str) {
    std::fs::create_dir_all(path.parent().expect("the file has a parent"))
        .expect("the parent is made");
    std::fs::write(path, text).expect("the fixture file is written");
}

fn copy(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).expect("the destination is made");
    for entry in std::fs::read_dir(from).expect("the source reads") {
        let entry = entry.expect("the entry reads").path();
        let name = entry.file_name().expect("it has a name");
        if entry.is_dir() {
            copy(&entry, &to.join(name));
        } else {
            std::fs::copy(&entry, to.join(name)).expect("the file copies");
        }
    }
}

fn run(root: &Path, arguments: &[&str]) -> (Option<i32>, String, String) {
    let output = Command::new(env!("CARGO_BIN_EXE_headwater"))
        .args(arguments)
        .arg("--root")
        .arg(root)
        .output()
        .expect("the binary runs");
    (
        output.status.code(),
        String::from_utf8_lossy(&output.stdout).into_owned(),
        String::from_utf8_lossy(&output.stderr).into_owned(),
    )
}

/// The version the copied manifest declares, read rather than written down.
fn declared_version(manifest: &Path) -> String {
    let text = std::fs::read_to_string(manifest).expect("the manifest reads");
    text.lines()
        .find_map(|line| line.strip_prefix("version:"))
        .unwrap_or_else(|| panic!("the manifest declares no version: {text}"))
        .trim()
        .to_string()
}

/// The digest a `publish` run printed, off its own standard output.
fn printed_digest(stdout: &str) -> String {
    stdout
        .lines()
        .find_map(|line| line.trim().strip_prefix("digest "))
        .unwrap_or_else(|| panic!("the publish printed no digest: {stdout}"))
        .trim()
        .to_string()
}

/// The hub layer of the decisive case. It adds a kind and the shelf that holds
/// it, adds a lifecycle state and overrides the transitions of a base
/// lifecycle so that the state is reachable, declares a facet the consumer
/// extends, and removes a shelf the base declares with the kind only that
/// shelf reaches. Each further line answers a publish rule: the base's one
/// projection names the removed shelf, so the hub overrides the projection
/// list, and the new kind requires the new facet, because a facet nothing reads
/// is refused.
const HUB_OVERLAY: &str = "\
add:
  kinds.proposal:
    is_a: governed_document
    purpose: rationale
    write_when: a change is put forward for a decision, and a reader must know what was asked
    voice: declarative
    lifecycle: standard
    facets: {require: [team]}
    identifier: {scheme: proposal_id}
  identifier_schemes.proposal_id: {pattern: \"{namespace}-PR-{seq:04d}\", allocation: reconcile-first}
  shelves.proposals: {path: docs/proposals/**, homogeneous: true, kind: proposal, title: Proposals}
  facets.status.guidance.proposed: the document is put forward for a decision, and nothing may rely on it yet
  facets.team:
    type: string
    values: [platform]
    required: false
    volatility: stable
    guidance:
      platform: the team that runs the shared build and release services

add_to:
  vocabularies.lifecycle_state:
    - {value: proposed, role: live}

override:
  regimes.lifecycle.standard.transitions:
    draft: [proposed, current, deprecated]
    proposed: [current, deprecated]
    current: [superseded, deprecated]
  projections:
    - {kind: shelf_index, for: [decisions, proposals], output: \"{shelf}/README.md\"}

remove:
  - shelves.specifications
  - kinds.specification
";

/// A hub: a copy of the vendored `headwater/standard` with one recipe,
/// `acme`, whose overlay is `overlay`.
fn hub(root: &Root, overlay: &str) -> PathBuf {
    let hub = root.path().join("hub/headwater-standard");
    copy(
        &repository().join(".headwater/packages/headwater-standard"),
        &hub,
    );
    std::fs::remove_dir_all(hub.join("assemblies/starter")).expect("the starter recipe goes");
    let version = declared_version(&hub.join("package.yml"));
    write(
        &hub.join("assemblies/acme/assembly.yml"),
        &format!(
            "assembly: acme\npackage: acme/taxonomy\nversion: 1.0.0\nfrom:\n  package: headwater/standard@{version}\n  bundles: [design-spec, evidence-and-obligation, decision-record]\noverlay: overlay.yml\n"
        ),
    );
    write(&hub.join("assemblies/acme/overlay.yml"), overlay);
    hub
}

fn publish(root: &Root, hub: &Path, out: &Path) -> (Option<i32>, String, String) {
    run(
        root.path(),
        &[
            "taxonomy",
            "publish",
            "--assembly",
            "acme",
            "--from",
            hub.to_str().expect("the hub path is UTF-8"),
            "--out",
            out.to_str().expect("the output path is UTF-8"),
        ],
    )
}

const DECISION: &str = "\
---
id: ACME-DR-0001
status: proposed
status_since: 2026-12-08
last_verified: 2026-12-08
summary: The shared build runs on one runner per organization.
title: One runner per organization
team: platform
---

# One runner per organization

## Context

Each repository registered its own runner.

## Decision

The organization registers one runner.

## Consequences

A repository that needs the runner moves into the organization.
";

const PROPOSAL: &str = "\
---
id: ACME-PR-0001
status: draft
status_since: 2026-12-08
last_verified: 2026-12-08
summary: The organization moves its release notes into the corpus.
title: Release notes in the corpus
team: docs
---

# Release notes in the corpus

The organization moves its release notes into the corpus.
";

/// **The decisive case of #2338.** A hub assembly over `headwater/standard`
/// whose overlay adds a kind, overrides a lifecycle of a base kind and removes a
/// shelf publishes one flattened package. A consumer that pins that package by
/// digest, with an overlay of only `namespace:` and one facet value, resolves
/// and passes `check --strict`.
///
/// On the tree before HW-DR-0145 the publish exits 1 with one refusal for each
/// operation of the overlay, and nothing is written.
#[test]
fn a_hub_assembly_that_adds_overrides_and_removes_publishes_and_its_consumer_passes_check_strict() {
    let root = Root::scratch("decisive");
    let hub = hub(&root, HUB_OVERLAY);
    let out = root.path().join("hub-out");

    let (code, stdout, stderr) = publish(&root, &hub, &out);
    assert_eq!(code, Some(0), "the hub assembly did not publish:\n{stderr}");
    assert!(stdout.contains("published acme/taxonomy 1.0.0"), "{stdout}");
    let manifest = std::fs::read_to_string(out.join("package.yml")).expect("the manifest reads");
    assert!(manifest.contains("form: flattened"), "{manifest}");

    let flattened = std::fs::read_to_string(out.join("taxonomy.yml")).expect("the taxonomy reads");
    assert!(
        flattened.contains("\n  proposal:\n"),
        "the added kind did not reach the flattened package:\n{flattened}"
    );
    assert!(
        !flattened.contains("docs/specifications/"),
        "the removed shelf reached the flattened package:\n{flattened}"
    );
    assert!(
        flattened.contains("\n        proposed:\n"),
        "the overridden transitions did not reach the flattened package:\n{flattened}"
    );

    let digest = printed_digest(&stdout);
    let consumer = root.path().join("consumer");
    write(
        &consumer.join(".headwater/taxonomy.yml"),
        &format!(
            "taxonomy:\n  package: acme/taxonomy\n  version: 1.0.0\n  digest: {digest}\n  overlay: .headwater/overlay.yml\ncorpus:\n  root: docs\n"
        ),
    );
    write(
        &consumer.join(".headwater/overlay.yml"),
        "namespace: ACME\n\nadd_to:\n  facets.team.values: [docs]\n\nadd:\n  facets.team.guidance.docs: the team that writes the organization's guides and release notes\n",
    );
    write(
        &consumer.join("docs/decisions/0001-one-runner-per-organization.md"),
        DECISION,
    );
    write(
        &consumer.join("docs/proposals/release-notes-in-the-corpus.md"),
        PROPOSAL,
    );
    // The claim store holds each identifier the corpus spends (HW-DR-0054).
    write(
        &consumer.join(".headwater/ids/decision_id/ACME-DR-0001"),
        "docs/decisions/0001-one-runner-per-organization.md\n",
    );
    write(
        &consumer.join(".headwater/ids/proposal_id/ACME-PR-0001"),
        "docs/proposals/release-notes-in-the-corpus.md\n",
    );
    write(
        &consumer.join("docs/specifications/untyped.md"),
        "# Untyped\n\nThe hub removed the shelf that would have typed this file.\n",
    );

    let (code, _stdout, stderr) = run(
        &consumer,
        &[
            "taxonomy",
            "vendor",
            out.to_str().expect("the output path is UTF-8"),
        ],
    );
    assert_eq!(code, Some(0), "vendor: {stderr}");
    let (code, _stdout, stderr) = run(&consumer, &["taxonomy", "resolve"]);
    assert_eq!(code, Some(0), "resolve: {stderr}");
    let (code, stdout, stderr) = run(&consumer, &["check", "--strict"]);
    assert_eq!(
        code,
        Some(0),
        "check --strict:\nstdout:\n{stdout}\nstderr:\n{stderr}"
    );

    // The census of that run is what shows each hub operation at the consumer:
    // the added kind types a document, the added state is admitted on a
    // decision, and the removed shelf types nothing.
    assert!(
        stdout.contains("1 typed proposal"),
        "the hub's kind does not type the consumer's proposal:\n{stdout}"
    );
    assert!(
        stdout.contains("1 typed decision"),
        "the decision at `status: proposed` is not typed:\n{stdout}"
    );
    assert!(
        stdout.contains(
            "docs/specifications/untyped.md\n    untyped: no shelf pattern claims this path"
        ),
        "the removed shelf still types a file under docs/specifications/:\n{stdout}"
    );
}

/// **Every publish rule still runs over the hub layer.** A hub `remove` that
/// takes away a kind a base shelf still names leaves a dangling name, so the
/// assembly does not publish and nothing is written at `--out`.
#[test]
fn a_hub_remove_that_leaves_a_name_dangling_does_not_publish() {
    let root = Root::scratch("dangling");
    let hub = hub(&root, "remove:\n  - kinds.specification\n");
    let out = root.path().join("hub-out");

    let (code, _stdout, stderr) = publish(&root, &hub, &out);
    assert_eq!(code, Some(1), "{stderr}");
    assert!(stderr.contains("nothing was published"), "{stderr}");
    assert!(
        stderr.contains("specification"),
        "the refusal does not name what the removal left dangling:\n{stderr}"
    );
    assert!(!out.exists(), "the refused run left output at {out:?}");
}

/// **A rule over the resolved taxonomy still runs over the hub layer.** A hub
/// that adds a facet no kind, shelf, expectation or projection reads is
/// refused by `facet canons` at publish (#2258), and nothing is written.
#[test]
fn a_hub_that_adds_a_facet_nothing_reads_does_not_publish() {
    let root = Root::scratch("unread-facet");
    let hub = hub(
        &root,
        "add:\n  facets.team:\n    type: string\n    values: [platform]\n    required: false\n    volatility: stable\n    guidance:\n      platform: the team that runs the shared build\n",
    );
    let out = root.path().join("hub-out");

    let (code, _stdout, stderr) = publish(&root, &hub, &out);
    assert_eq!(code, Some(1), "{stderr}");
    assert!(stderr.contains("nothing was published"), "{stderr}");
    assert!(
        stderr.contains("`facets.team`: facet canons: relevance: nothing reads it"),
        "the refusal is not the resolver's own rule:\n{stderr}"
    );
    assert!(!out.exists(), "the refused run left output at {out:?}");
}

/// **A package states British spelling once for its consumers (#2843).** The
/// hub layer holds the tag, and a consumer with no overlay writes each of the
/// 24 British words of the built-in table with no style finding. The control
/// is the same hub with no tag, where the same page has one error for each
/// word.
#[test]
fn a_hub_states_british_spelling_for_its_consumers() {
    let words = crate::british_spelling::WORDS;
    let tag = "override:\n  regimes.language.default.tag: en-GB\n";
    for (label, overlay, expected) in [("tagged", tag, 0), ("control", "", words.len())] {
        let root = Root::scratch(&format!("british-{label}"));
        let more = HUB_OVERLAY.split_once("remove:\n").expect("a removal").0;
        let layer = match overlay.strip_prefix("override:\n") {
            Some(line) => more.replacen("override:\n", &format!("override:\n{line}"), 1),
            None => more.to_string(),
        };
        let hub = hub(&root, &layer);
        let out = root.path().join("hub-out");
        let (code, stdout, stderr) = publish(&root, &hub, &out);
        assert_eq!(code, Some(0), "{label}: {stderr}");

        let consumer = root.path().join("consumer");
        write(
            &consumer.join(".headwater/taxonomy.yml"),
            &format!(
                "taxonomy:\n  package: acme/taxonomy\n  version: 1.0.0\n  digest: {}\ncorpus:\n  root: docs\n  namespace: ACME\n",
                printed_digest(&stdout)
            ),
        );
        write(
            &consumer.join("docs/specifications/the-run.md"),
            &format!(
                "---\nstatus: draft\n---\n\n# The run\n\n## Scope\n\n{}\n",
                crate::british_spelling::sentences(&words).join("\n\n")
            ),
        );
        let vendored = out.to_str().expect("the output path is UTF-8");
        for step in [
            &["taxonomy", "vendor", vendored][..],
            &["taxonomy", "resolve"],
        ] {
            let (code, _stdout, stderr) = run(&consumer, step);
            assert_eq!(code, Some(0), "{label}, {step:?}: {stderr}");
        }
        let (_code, stdout, stderr) = run(&consumer, &["check", "--format", "json"]);
        assert!(
            stdout.contains("docs/specifications/the-run.md"),
            "{stderr}"
        );
        let found = stdout.matches("declares the tag `en-US`").count();
        assert_eq!(found, expected, "{label}:\n{stdout}");
    }
}
