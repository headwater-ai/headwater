// SPDX-License-Identifier: Apache-2.0
//! The four readings this engine holds, each driven against a tree written for
//! it.
//!
//! # Why `pin.current` gets six arms and the others get two
//!
//! `pin.current` is the reading with branches. The pin is **two numbers** — a
//! version and a digest — and a rule that read the version alone would pass a
//! repository whose pinned digest names an artifact nobody publishes any more.
//! Each of the six states of those two numbers is asserted here, because the one
//! this repository happens to be in exercises exactly one of them.
//!
//! The other three are a comparison each, and the arm that matters for each is
//! the failing one. A reading tested only where it says "met" is a reading whose
//! green answer is the only one anybody measured.

use headwater_census::census::{Census, Outcome, Placement, Row, Unreadable, Untyped};
use headwater_conformance::{
    corpus_classified, lock_current, pin_current, projections_current, Verdict,
};
use headwater_resolve::package::Consumer;
use std::path::{Path, PathBuf};

/// A directory under the temporary directory that is removed when this value
/// is dropped, so a case that fails an assertion leaves nothing behind (#1158).
struct Scratch(std::path::PathBuf);

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

impl std::ops::Deref for Scratch {
    type Target = std::path::Path;
    fn deref(&self) -> &std::path::Path {
        &self.0
    }
}

impl AsRef<std::path::Path> for Scratch {
    fn as_ref(&self) -> &std::path::Path {
        &self.0
    }
}

impl AsRef<std::ffi::OsStr> for Scratch {
    fn as_ref(&self) -> &std::ffi::OsStr {
        self.0.as_os_str()
    }
}

fn scratch(name: &str) -> Scratch {
    let dir = Scratch(std::env::temp_dir().join(format!(
        "headwater-conformance-{name}-{}",
        std::process::id()
    )));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("a scratch directory");
    dir
}

fn consumer(version: &str, digest: Option<&str>) -> Consumer {
    Consumer {
        package: "acme/taxonomy".to_string(),
        version: version.to_string(),
        bundles: Vec::new(),
        digest: digest.map(str::to_string),
        location: None,
        overlay: None,
        corpus_roots: vec!["docs".to_string()],
        corpus_root_ids: Vec::new(),
        namespace: None,
        harness: Ok(None),
        exclusions: Vec::new(),
        sites: Vec::new(),
        engine: None,
        engine_label: None,
        descriptor_committed: true,
        delivered: Vec::new(),
    }
}

/// A package directory under `.headwater/packages/`, with a manifest and one content file.
fn package(root: &Path, version: &str) -> PathBuf {
    package_at(root, "acme", version)
}

/// The same package, under a directory the caller names.
///
/// The directory name matters to exactly one caller and to nothing else here.
/// `pin_current` finds a package by reading every manifest under `.headwater/packages/`, so
/// any name serves it. `headwater taxonomy vendor` installs at
/// `.headwater/packages/<package name with the slash replaced>`, so a test about the route
/// has to put the source on that one path or the collision the route turns on
/// never happens.
fn package_at(root: &Path, directory: &str, version: &str) -> PathBuf {
    let dir = root
        .join(headwater_resolve::package::PACKAGES)
        .join(directory);
    std::fs::create_dir_all(&dir).expect("the package directory");
    std::fs::write(
        dir.join("package.yml"),
        format!(
            "package: acme/taxonomy\nversion: {version}\ncontents:\n  taxonomy: taxonomy.yml\n"
        ),
    )
    .expect("the manifest");
    std::fs::write(
        dir.join("taxonomy.yml"),
        format!("taxonomy: acme/taxonomy\nversion: {version}\n"),
    )
    .expect("a source");
    dir
}

/// Write the release record `taxonomy publish` would write, and return its
/// digest. The record is computed rather than typed, so the test cannot pin a
/// number the reader would reject for a reason other than the one under test.
fn publish(dir: &Path) -> String {
    let members = headwater_resolve::release::members(dir).expect("the members");
    let release = headwater_resolve::release::Release {
        package: "acme/taxonomy".to_string(),
        version: "1.0.0".to_string(),
        requires_engine: None,
        digest: headwater_resolve::release::digest_of(&members),
        members,
    };
    std::fs::write(
        dir.join(headwater_resolve::release::RECORD),
        headwater_resolve::release::render(&release),
    )
    .expect("the record");
    release.digest
}

fn gap(verdict: &Verdict) -> String {
    match verdict {
        Verdict::Gap(detail) => detail.clone(),
        other => panic!("expected a gap and got {other:?}"),
    }
}

// ---------------------------------------------------------------------------
// pin.current — the two numbers
// ---------------------------------------------------------------------------

/// **Met needs both numbers.** This is the only arm in which the rule passes,
/// and it needs a published artifact and a pin that names it.
#[test]
fn the_pin_is_current_when_the_version_and_the_digest_both_name_what_is_installed() {
    let root = scratch("pin-met");
    let dir = package(&root, "1.0.0");
    let digest = publish(&dir);
    assert_eq!(
        pin_current(&root, &consumer("1.0.0", Some(&digest))),
        Verdict::Met
    );
    let _ = std::fs::remove_dir_all(&root);
}

/// **#366's follow-up: a member with no digest re-hashed after the pin
/// matches is a member nothing is holding.** `conformance.yml` is the real
/// example in this repository's own package: it is a member of the release
/// (every file under the package directory is), and it carries no taxonomy
/// source, so it names no path in the lock's `sources:` list and
/// `taxonomy resolve --check` never reads it either. Before `pin_current`
/// called [`headwater_resolve::release::diverged`], a hand edit to such a file
/// — made after a real vendor, never through `vendor` itself — passed every
/// gate this engine runs, because `release::at` only reads the record's own
/// declared digest and never re-hashes a member to check it.
#[test]
fn a_member_that_carries_no_taxonomy_source_reopens_the_pin_when_hand_edited() {
    let root = scratch("pin-non-source-member");
    let dir = package(&root, "1.0.0");
    // A member of the release that is not a taxonomy source, matching
    // `conformance.yml` beside this repository's own `taxonomy.yml`.
    std::fs::write(dir.join("conformance.yml"), "conformance:\n  format: 1\n")
        .expect("the extra member writes");
    let digest = publish(&dir);
    assert_eq!(
        pin_current(&root, &consumer("1.0.0", Some(&digest))),
        Verdict::Met,
        "the freshly published artifact does not read as met"
    );

    // Nothing here goes through `vendor`. This is a hand edit to a file the
    // record already covers, after the record was written over it.
    std::fs::write(
        dir.join("conformance.yml"),
        "conformance:\n  format: 1\n  # hand-edited after publish, never through `vendor`\n",
    )
    .expect("the hand edit writes");

    let message = gap(&pin_current(&root, &consumer("1.0.0", Some(&digest))));
    assert!(
        message.contains("conformance.yml"),
        "the hand edit to a non-taxonomy-source member did not reopen the pin: {message}"
    );
    let _ = std::fs::remove_dir_all(&root);
}

/// **The pairing: one tree where `pin.current` reports a gap and the resolver
/// reports nothing.** The case above proves the recheck happens. This one
/// proves what it costs an adopter to run the wrong verb, which is
/// [#517](https://github.com/headwater-ai/headwater/issues/517)'s only surviving
/// complaint once the recheck itself is measured rather than recalled.
///
/// `headwater taxonomy resolve` reaches the installed package through
/// [`headwater_resolve::package::sources`], and that function compares the
/// version the manifest declares against the version the consumer pinned and
/// reads no digest at all. So a hand edit to a member that carries no taxonomy
/// source moves the bytes under the pin and leaves the resolution byte for byte
/// where it was. An adopter whose build runs `resolve` and not
/// `conformance --level L0` learns nothing.
///
/// **The order is the assertion.** The publish that computes the digest runs
/// before the pin, and the hand edit runs after both. Resolving first would move
/// the sources with the record, both sides of the comparison would agree, and
/// the gap this case is named for would never open.
///
/// The resolver's answer is compared as text rather than as an exit status,
/// because "it also exited 0" and "it read the same bytes" are two different
/// claims and the second is the one that says the digest was never opened.
#[test]
fn a_hand_edit_that_reopens_the_pin_leaves_the_resolver_reading_the_same_bytes() {
    let root = scratch("pin-resolver-blind");
    let dir = package(&root, "1.0.0");
    std::fs::write(dir.join("conformance.yml"), "conformance:\n  format: 1\n")
        .expect("the extra member writes");
    // publish, then pin. The digest below names the bytes as they stand now.
    let digest = publish(&dir);
    let pinned = consumer("1.0.0", Some(&digest));

    assert_eq!(
        pin_current(&root, &pinned),
        Verdict::Met,
        "the freshly published artifact does not read as met"
    );
    let before = headwater_resolve::package::sources(&root, &pinned)
        .map(read_sources)
        .expect("the resolver reads the freshly vendored package");
    // Two guards against a comparison that holds because there is nothing to
    // compare. The resolution loaded the taxonomy source, and it never opened
    // the member the hand edit below moves.
    assert!(
        before
            .iter()
            .any(|(_, text)| text.contains("acme/taxonomy")),
        "the resolution loaded no taxonomy source: {before:?}"
    );
    assert!(
        !before.iter().any(|(name, _)| name.contains("conformance")),
        "the resolver already reads the member this case hand-edits: {before:?}"
    );

    // The hand edit, after the publish that produced the pinned digest.
    std::fs::write(
        dir.join("conformance.yml"),
        "conformance:\n  format: 1\n  # hand-edited after publish, never through `vendor`\n",
    )
    .expect("the hand edit writes");

    let message = gap(&pin_current(&root, &pinned));
    assert!(
        message.contains("conformance.yml"),
        "the hand edit did not reopen the pin: {message}"
    );

    let after = headwater_resolve::package::sources(&root, &pinned)
        .map(read_sources)
        .expect("the resolver refused a tree whose taxonomy sources did not move");
    assert_eq!(
        before, after,
        "the resolver saw the hand edit, so this pairing no longer holds"
    );
    let _ = std::fs::remove_dir_all(&root);
}

/// Every source a resolution loaded, as the name it is called by and the bytes
/// it carries.
fn read_sources(sources: Vec<headwater_resolve::source::Source>) -> Vec<(String, String)> {
    sources
        .into_iter()
        .map(|source| (source.name, source.text))
        .collect()
}

/// **The arm a version-only rule would get wrong.** The version agrees and the
/// digest does not, so a reading of the version alone would call this met. That
/// repository takes an artifact that nobody publishes any more.
#[test]
fn a_matching_version_with_a_stale_digest_is_a_gap() {
    let root = scratch("pin-stale-digest");
    let dir = package(&root, "1.0.0");
    let published = publish(&dir);
    let stale = "sha256:0000000000000000000000000000000000000000000000000000000000000000";
    assert_ne!(published, stale);
    let detail = gap(&pin_current(&root, &consumer("1.0.0", Some(stale))));
    assert!(detail.contains(stale), "the message names the pin");
    assert!(detail.contains(&published), "and the artifact on disk");
    let _ = std::fs::remove_dir_all(&root);
}

/// A published artifact with nothing pinning it. `vendor` refuses to run with no
/// pin rather than recording what it found, and this is the same fact reported
/// as a gap.
#[test]
fn a_published_artifact_that_nothing_pins_is_a_gap() {
    let root = scratch("pin-unpinned");
    let dir = package(&root, "1.0.0");
    let digest = publish(&dir);
    let detail = gap(&pin_current(&root, &consumer("1.0.0", None)));
    assert!(detail.contains("nothing pins a digest"));
    assert!(detail.contains(&digest));
    let _ = std::fs::remove_dir_all(&root);
}

/// No release record and no pin. **This is the arm this repository is in**: it
/// consumes the package it publishes, from source, so no published artifact
/// stands behind the directory.
#[test]
fn a_package_with_no_release_record_and_no_pin_is_a_gap() {
    let root = scratch("pin-unpublished");
    package(&root, "1.0.0");
    let detail = gap(&pin_current(&root, &consumer("1.0.0", None)));
    assert!(detail.contains("carries no release record"));
    let _ = std::fs::remove_dir_all(&root);
}

/// A pin with nothing to check it against. A consumer who copied a digest out of
/// a directory that carries no record has pinned nothing.
#[test]
fn a_pin_with_no_release_record_to_check_it_against_is_a_gap() {
    let root = scratch("pin-no-record");
    package(&root, "1.0.0");
    let detail = gap(&pin_current(
        &root,
        &consumer("1.0.0", Some("sha256:whatever")),
    ));
    assert!(detail.contains("no release record to check it against"));
    let _ = std::fs::remove_dir_all(&root);
}

/// The version half on its own. A pin that names a version the installed package
/// does not declare is refused before any digest is read, because the message
/// about a version is the one an author acts on.
#[test]
fn a_version_the_installed_package_does_not_declare_is_a_gap() {
    let root = scratch("pin-version");
    let dir = package(&root, "2.0.0");
    let digest = publish(&dir);
    let detail = gap(&pin_current(&root, &consumer("1.0.0", Some(&digest))));
    assert!(detail.contains("1.0.0"));
    assert!(detail.contains("2.0.0"));
    let _ = std::fs::remove_dir_all(&root);
}

/// No package at all. A repository that pins a package nothing installed is not
/// pin-current, and the message says which name it looked for.
#[test]
fn a_package_that_is_not_installed_at_all_is_a_gap() {
    let root = scratch("pin-absent");
    std::fs::create_dir_all(root.join(headwater_resolve::package::PACKAGES))
        .expect("an empty packages directory");
    let detail = gap(&pin_current(&root, &consumer("1.0.0", None)));
    assert!(detail.contains("acme/taxonomy"));
    let _ = std::fs::remove_dir_all(&root);
}

// ---------------------------------------------------------------------------
// pin.current — the route its remediation names
// ---------------------------------------------------------------------------
//
// The block above holds the six states of the two numbers. These two hold
// something else: the sequence of actions that carries a repository from the
// gap to the met arm, and whether the string the package ships names it. A
// remediation naming two of five steps sends a reader to a dead end, and a
// green reading of the arm says nothing about that.

/// Each row is one step of the route, and the token is what the remediation must
/// carry for that step to be named at all.
///
/// The destination of step 4 is its own row. A string that names the verb but
/// not the path the verb writes to is the exact defect
/// [#276](https://github.com/headwater-ai/headwater/issues/276) was filed on, so
/// a failure has to be able to say which of the two is absent.
const ROUTE: [(&str, &str); 7] = [
    (
        "step 1 — publish the artifact",
        "headwater taxonomy publish",
    ),
    ("step 1 — no verb of this engine fetches one", "HW-OBL-0085"),
    ("step 2 — write the digest into the pin", "taxonomy.digest"),
    (
        "step 3 — move the existing package directory aside",
        "directory aside",
    ),
    ("step 4 — vendor the artifact", "headwater taxonomy vendor"),
    (
        "step 4 — it installs under `.headwater/packages/`",
        "under `.headwater/packages/`",
    ),
    (
        "step 5 — a vendored source moves the lock, so resolve follows",
        "headwater taxonomy resolve",
    ),
];

/// What a remediation string fails to say about [`ROUTE`]: a step it does not
/// name at all, and a step it names out of turn.
///
/// **Order is part of what the string asserts, so a reading of the tokens alone
/// is not enough.** The string numbers its own steps, and the numbers are not
/// decoration: `vendor` refuses over a directory that carries no release record,
/// so a reader who takes step 4 before step 3 meets the very refusal the string
/// exists to route them around. A `contains` over the whole string cannot see
/// that, and swapping two sentences would leave it green. So the position of each
/// token's first occurrence is read, and each named step is held to the step
/// named before it.
fn unsaid(fix: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut previous: Option<(usize, &str)> = None;
    for (label, token) in ROUTE {
        let Some(at) = fix.find(token) else {
            out.push(format!(
                "the remediation of pin.current does not name {label}"
            ));
            continue;
        };
        if let Some((was, earlier)) = previous {
            if at < was {
                out.push(format!(
                    "the remediation of pin.current puts {label} before {earlier}, and the route \
                     runs the other way"
                ));
            }
        }
        previous = Some((at, label));
    }
    out
}

/// **The route, executed, with every step bracketed by the reading that proves
/// it necessary.**
///
/// This is what stops the test below being a snapshot of a string somebody
/// typed. The route is run in process — `headwater-resolve` is already a
/// dependency of this crate — so if the engine starts requiring a step the
/// string does not name, or stops requiring one it does, an assertion here moves.
///
/// Every assertion before the last one is deliberately loose (`assert_ne!`
/// against `Met` rather than a match on the gap text), because the ambient state
/// is a gap and a tight assertion before the change would take the attribution
/// away from the `Met` at the end.
#[test]
fn the_route_the_remediation_names_is_the_route_that_reaches_the_met_arm() {
    let root = scratch("pin-route");

    // The source sits on the path `vendor` installs to. That is the state of a
    // publisher who consumes the package it maintains, and it is the state the
    // whole route turns on: without the collision, step 3 has no reason.
    let installed = package_at(&root, "acme-taxonomy", "1.0.0");
    assert_eq!(
        installed,
        root.join(headwater_resolve::package::PACKAGES)
            .join("acme-taxonomy"),
        "the source and the destination of a vendor are one path"
    );
    assert_ne!(pin_current(&root, &consumer("1.0.0", None)), Verdict::Met);

    // Step 1 — publish. The digest is what the verb wrote, never a number typed
    // into the test.
    let artifact = root.join("artifact");
    let digest = headwater_resolve::package::publish(&root, "acme/taxonomy", &artifact)
        .expect("step 1 publishes")
        .digest;

    // Step 2 — the pin, and steps 1 and 2 together do not reach the rule. This
    // is the dead end the issue was filed from: a digest written beside a
    // maintained source is a number nothing accepts.
    assert_ne!(
        pin_current(&root, &consumer("1.0.0", Some(&digest))),
        Verdict::Met,
        "step 4 is necessary, so the two steps the old string named do not reach the rule"
    );

    // Step 3, omitted. The refusal is why the move is a step of the route and
    // not an afterthought, and it is the step the string never named.
    let refused = headwater_resolve::package::vendor(&root, &artifact, &digest)
        .expect_err("a vendor over a maintained source is refused");
    let message = headwater_resolve::render_errors(&refused);
    assert!(message.contains("somebody maintains"), "{message}");
    assert!(
        message.contains("Move the directory out of `.headwater/packages/`"),
        "{message}"
    );
    assert!(
        message.contains(".headwater/packages/acme-taxonomy"),
        "{message}"
    );

    // Step 3 — the move.
    std::fs::rename(&installed, root.join("aside")).expect("the source moves aside");
    assert_ne!(
        pin_current(&root, &consumer("1.0.0", Some(&digest))),
        Verdict::Met
    );

    // Step 4 — vendor, and the artifact lands under `.headwater/packages/` at the package's
    // own directory, carrying the release record the source never had.
    headwater_resolve::package::vendor(&root, &artifact, &digest).expect("step 4 installs it");
    assert!(
        installed.join(headwater_resolve::release::RECORD).is_file(),
        "the installed directory carries the release record that the source did not"
    );

    // Step 5 is `taxonomy resolve`, and `lock.current` owns it. `pin_current`
    // reads the release record and the pin, and never the lock, so the rule is
    // reached here and the lock is the next rule's business.
    assert_eq!(
        pin_current(&root, &consumer("1.0.0", Some(&digest))),
        Verdict::Met
    );
    let _ = std::fs::remove_dir_all(&root);
}

/// **The string this package ships names every step of that route, in the order
/// the route runs.**
///
/// The remediation is the only copy of those instructions, and nothing but this
/// reads it. A reading that compared the string to itself would pass on any
/// string, so the table is the reading and the string is only the subject.
///
/// **The last two thirds calibrate the instrument rather than the subject**, and
/// each arm of [`unsaid`] gets its own calibration, because an arm asserted only
/// where it passes is an arm whose green answer is the only one anybody measured.
/// `PRIOR` is the remediation this one replaced: it names steps 1 and 2 and the
/// verb of step 4, so a table that reports it as complete is a table that reports
/// anything as complete. `OUT_OF_TURN` names every step and puts two of them the
/// wrong way round, which no reading of the tokens alone can see. Both belong here
/// rather than in a pull request body, because a demonstration that lives in prose
/// is a demonstration nobody runs again.
#[test]
fn the_remediation_of_pin_current_names_every_step_of_the_route_in_order() {
    let text = std::fs::read_to_string(
        repository_root().join(".headwater/packages/headwater-standard/conformance.yml"),
    )
    .expect("this repository's conformance rule set");
    let set = headwater_conformance::read(&text, "headwater/standard").expect("the rule set reads");
    // The parsed value, never the file bytes. A token that straddles a YAML fold
    // is one space in the parsed string and a newline in the file, so a read of
    // the bytes would fail for a reason that is not this rule.
    let fix = &set
        .rule("pin.current")
        .expect("the package declares pin.current")
        .remediation;

    let faults = unsaid(fix);
    assert!(
        faults.is_empty(),
        "{}\n\nthe whole string:\n{fix}",
        faults.join("\n")
    );

    // The remediation before #276, which named step 1, step 2, and the verb of
    // step 4 with neither its destination nor the move it needs.
    const PRIOR: &str = "Publish the package with `headwater taxonomy publish --out <dir>`, and \
                         write the digest it prints into `taxonomy.digest`. Where the package \
                         arrived from elsewhere, run `headwater taxonomy vendor <dir>`, which \
                         refuses an artifact that is not the pinned one.";
    assert_eq!(
        unsaid(PRIOR),
        [
            "the remediation of pin.current does not name step 1 — no verb of this engine fetches \
             one",
            "the remediation of pin.current does not name step 3 — move the existing package \
             directory aside",
            "the remediation of pin.current does not name step 4 — it installs under `.headwater/packages/`",
            "the remediation of pin.current does not name step 5 — a vendored source moves the \
             lock, so resolve follows",
        ],
        "the table has to report the string it replaced as incomplete, and to report \
         steps 1, 2 and the vendor verb as named, or it discriminates nothing. It also \
         reports no step out of turn, because the three that string does name are in \
         order, so this holds the order arm against a false positive as well"
    );

    // Every step named and two of them the wrong way round. `vendor` refuses over
    // a directory that carries no release record, so a reader who took step 4
    // before step 3 would meet that refusal — the string is wrong in practice
    // rather than merely untidy, and a reading of the tokens alone calls it
    // complete.
    const OUT_OF_TURN: &str = "headwater taxonomy publish writes one, HW-OBL-0085 records the \
                               fetch, taxonomy.digest takes the number, then run `headwater \
                               taxonomy vendor` and it installs under `.headwater/packages/`, then move \
                               the existing directory aside, then headwater taxonomy resolve.";
    assert_eq!(
        unsaid(OUT_OF_TURN),
        ["the remediation of pin.current puts step 4 — vendor the artifact before step 3 — move \
          the existing package directory aside, and the route runs the other way"],
        "a string that names every step in the wrong order has to be reported, or the \
         word `order` in this test's name is held by nothing"
    );
}

// ---------------------------------------------------------------------------
// lock.current
// ---------------------------------------------------------------------------

/// The failing arm, and it is the one that matters. A root that does not
/// resolve cannot say what its sources resolve to, so the rule says that rather
/// than reporting a met.
///
/// **This case moved with the fix for
/// [#648](https://github.com/headwater-ai/headwater/issues/648), and the
/// sentence it used to assert is the whole reason.** The scratch root holds
/// none of the sources the lock names, and the reading that hashed source files
/// alone called every one of them moved. The reading now runs the comparison
/// `taxonomy resolve --check` decides with, and that one fails on a root with no
/// consumer declaration before a source is hashed — which is what the verb does
/// over this same root. The moved-source sentence is reached from a root that
/// resolves, and `engine/crates/cli/tests/conformance_lock.rs` is where a root
/// that resolves is built and perturbed.
#[test]
fn a_root_that_does_not_resolve_is_a_gap_and_not_a_met() {
    let root = scratch("lock-unresolvable");
    let lock = headwater_lock::at(&repository_root()).expect("this repository's lock reads");
    let detail = gap(&lock_current(&root, &lock));
    assert!(
        detail.contains("the sources do not resolve"),
        "a root with no declaration says so rather than naming a moved source: {detail}"
    );
    let _ = std::fs::remove_dir_all(&root);

    // The met arm, over the tree the lock was actually written from.
    assert_eq!(
        lock_current(&repository_root(), &lock),
        Verdict::Met,
        "this repository's committed lock is current, and `taxonomy resolve --check` agrees"
    );
}

/// Copy the tree at `from` to `to`, files and directories alone.
fn copy_tree(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).expect("the directory is made");
    for entry in std::fs::read_dir(from).expect("the directory reads") {
        let entry = entry.expect("the entry reads");
        let target = to.join(entry.file_name());
        match entry.file_type().expect("the file type reads").is_dir() {
            true => copy_tree(&entry.path(), &target),
            false => {
                std::fs::copy(entry.path(), &target).expect("the file copies");
            }
        }
    }
}

/// `lock_current` takes a lock its caller already read, and then reads the
/// committed lock file again to compare it with what the sources resolve to.
/// A library caller can hand it a root whose lock is a named pipe or a socket
/// by then, so that second read refuses a file that is not regular before it
/// opens it, and the verdict is a gap that names the lock (#1366, clause 12).
/// A pipe would block the read, and a socket fails it, so a guard narrowed to
/// `is_fifo` reads the socket as an empty lock and says nothing about it.
#[cfg(unix)]
#[test]
fn a_lock_that_is_not_a_regular_file_is_a_gap_and_the_reading_ends() {
    for kind in ["pipe", "socket"] {
        lock_that_is_not_a_regular_file(kind);
    }
}

/// The base of a scratch tree that binds a socket. A socket path holds at
/// most 103 bytes on macOS and 107 on Linux, and a runner's `TMPDIR` can be
/// longer than that by itself. So the base is `TMPDIR` when `room` more
/// bytes still fit under it, and `/tmp` only when they do not (#2164).
#[cfg(unix)]
fn socket_base(room: usize) -> std::path::PathBuf {
    let tmp = std::env::temp_dir();
    if tmp.as_os_str().len() + room <= 103 {
        tmp
    } else {
        std::path::PathBuf::from("/tmp")
    }
}

/// `socket_base` takes `TMPDIR` where the socket still fits under it, and
/// `/tmp` where it does not (#2164).
#[cfg(unix)]
#[test]
fn socket_base_takes_tmpdir_where_the_socket_fits_and_tmp_where_it_does_not() {
    // `TMPDIR` as `std::env::temp_dir` reads it on Unix. Unset, both answers
    // are `/tmp`, so run this with `TMPDIR` set to tell them apart.
    let set = std::env::var_os("TMPDIR").filter(|tmp| !tmp.is_empty() && tmp.len() <= 103);
    if let Some(tmp) = set {
        assert_eq!(socket_base(0), std::path::Path::new(&tmp));
    }
    assert_eq!(socket_base(104), std::path::Path::new("/tmp"));
}

#[cfg(unix)]
fn lock_that_is_not_a_regular_file(kind: &str) {
    // A socket path must be shorter than 108 bytes, and a runner's temporary
    // directory can be longer than that by itself.
    let name = format!("hw-lock-{}-{kind}", std::process::id());
    let root = Scratch(socket_base(1 + name.len() + "/.headwater/taxonomy.lock".len()).join(name));
    let _ = std::fs::remove_dir_all(&root);
    let repository = repository_root();
    std::fs::create_dir_all(root.join(".headwater")).expect("the directory is made");
    for name in ["taxonomy.yml", "taxonomy.lock", "overlay.yml"] {
        std::fs::copy(
            repository.join(".headwater").join(name),
            root.join(".headwater").join(name),
        )
        .expect("the declaration copies");
    }
    for tree in [".headwater/packages", "docs/taxonomies"] {
        copy_tree(&repository.join(tree), &root.join(tree));
    }
    let lock = headwater_lock::at(&root).expect("the copied lock reads");
    assert_eq!(
        lock_current(&root, &lock),
        Verdict::Met,
        "the copied root resolves to its own lock before the lock is replaced"
    );

    let at = root.join(".headwater/taxonomy.lock");
    std::fs::remove_file(&at).expect("the lock is there to replace");
    match kind {
        "pipe" => {
            let made = std::process::Command::new("mkfifo")
                .arg(&at)
                .status()
                .expect("mkfifo runs");
            assert!(made.success(), "the named pipe is made");
        }
        _ => drop(std::os::unix::net::UnixListener::bind(&at).expect("the socket is bound")),
    }

    let (sent, received) = std::sync::mpsc::channel();
    let reading = root.to_path_buf();
    std::thread::spawn(move || {
        let _ = sent.send(lock_current(&reading, &lock));
    });
    let verdict = received
        .recv_timeout(std::time::Duration::from_secs(60))
        .unwrap_or_else(|_| panic!("lock_current opened the {kind} at the lock, and waited on it"));
    let detail = gap(&verdict);
    assert!(
        detail.contains("taxonomy.lock is not a regular file"),
        "the gap names the {kind} at the lock: {detail}"
    );
}

fn repository_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../..")
        .canonicalize()
        .expect("the repository root")
}

// ---------------------------------------------------------------------------
// corpus.classified
// ---------------------------------------------------------------------------

fn row(path: &str, outcome: Outcome) -> Row {
    Row {
        path: path.to_string(),
        outcome,
        document: None,
        digest: None,
        resolved: None,
    }
}

/// **The population is the two outcomes that leave a file with no kind and no
/// stated reason.** The four that state one are asserted in the same test,
/// because a reading that counted an excluded file would report a gap on every
/// repository that declares an exclusion.
#[test]
fn the_reading_counts_a_file_with_no_kind_and_no_stated_reason_and_no_other() {
    let accounted = Census {
        outside: Default::default(),
        marked_outside: Vec::new(),
        rows: vec![
            row(
                "docs/a.md",
                Outcome::Typed {
                    kind: "decision".to_string(),
                    derivation: Box::new(headwater_census::Resolution {
                        outcome: headwater_census::resolve::Outcome::Typed("decision".to_string()),
                        steps: Vec::new(),
                        span: None,
                    }),
                },
            ),
            row(
                "docs/b.md",
                Outcome::Generated {
                    projection: Some("shelf_index".to_string()),
                    kind: None,
                    derivation: None,
                },
            ),
            row(
                "docs/c.md",
                Outcome::Excluded {
                    pattern: "docs/c.md".to_string(),
                    reason: "it states one".to_string(),
                },
            ),
            row("docs/LICENSE", Outcome::NotADocument),
        ],
    };
    assert_eq!(corpus_classified(&accounted), Verdict::Met);

    let untyped = Census {
        outside: Default::default(),
        marked_outside: Vec::new(),
        rows: vec![row(
            "docs/loose.md",
            Outcome::Untyped(Untyped::NoFrontMatter {
                comment: None,
                shelf: "decisions".to_string(),
                placement: Placement::Kind {
                    kind: "decision".to_string(),
                    owed: vec!["id".to_string()],
                },
            }),
        )],
    };
    let detail = gap(&corpus_classified(&untyped));
    assert!(detail.contains("docs/loose.md"));
    assert!(detail.contains("1 file under the corpus root carries"));

    let unreadable = Census {
        outside: Default::default(),
        marked_outside: Vec::new(),
        rows: vec![row(
            "docs/bytes.md",
            Outcome::Unreadable(Unreadable::NotText),
        )],
    };
    assert!(gap(&corpus_classified(&unreadable)).contains("docs/bytes.md"));
}

/// A shelf-claimed file with no front matter names its shelf and the front
/// matter that types it in place: the facets its kind owes on a homogeneous
/// shelf, and the discriminator and the kinds on a heterogeneous one (#1984).
/// It never sends the reader to run `headwater new` instead, which writes a
/// new file and leaves this one untyped. The no-shelf-claims-this-path case
/// names neither, because nothing decided a placement for it: that is a
/// legitimate declared-exclusion candidate, not an unfinished pointer.
#[test]
fn a_shelf_claimed_gap_names_the_shelf_and_the_front_matter_that_types_it_in_place() {
    let homogeneous = Census {
        outside: Default::default(),
        marked_outside: Vec::new(),
        rows: vec![row(
            "docs/decisions/loose.md",
            Outcome::Untyped(Untyped::NoFrontMatter {
                comment: None,
                shelf: "decisions".to_string(),
                placement: Placement::Kind {
                    kind: "decision".to_string(),
                    owed: vec!["id".to_string(), "status".to_string()],
                },
            }),
        )],
    };
    let detail = gap(&corpus_classified(&homogeneous));
    assert!(detail.contains("decisions"), "{detail}");
    assert!(
        detail.contains("which types every file `decision`"),
        "{detail}"
    );
    assert!(detail.contains("gives `id` and `status`"), "{detail}");
    assert!(!detail.contains("instead"), "{detail}");

    let heterogeneous = Census {
        outside: Default::default(),
        marked_outside: Vec::new(),
        rows: vec![row(
            "walk/spec/loose.md",
            Outcome::Untyped(Untyped::NoFrontMatter {
                comment: None,
                shelf: "spec_series".to_string(),
                placement: Placement::Admits {
                    discriminator: "type".to_string(),
                    kinds: vec!["spec".to_string(), "rationale".to_string()],
                },
            }),
        )],
    };
    let detail = gap(&corpus_classified(&heterogeneous));
    assert!(detail.contains("spec_series"), "{detail}");
    assert!(
        detail.contains("admits `spec` and `rationale`")
            && detail.contains("`type` facet names one of those kinds"),
        "{detail}"
    );
    assert!(!detail.contains("instead"), "{detail}");

    let no_shelf_claim = Census {
        outside: Default::default(),
        marked_outside: Vec::new(),
        rows: vec![row(
            "docs/unshelved.md",
            Outcome::Untyped(Untyped::Unresolved {
                reason: headwater_census::resolve::Untyped::NoShelf,
                derivation: Box::new(headwater_census::Resolution {
                    outcome: headwater_census::resolve::Outcome::Untyped(
                        headwater_census::resolve::Untyped::NoShelf,
                    ),
                    steps: Vec::new(),
                    span: None,
                }),
            }),
        )],
    };
    let detail = gap(&corpus_classified(&no_shelf_claim));
    assert!(detail.contains("docs/unshelved.md"), "{detail}");
    assert!(!detail.contains("headwater new"), "{detail}");
}

// ---------------------------------------------------------------------------
// projections.current
// ---------------------------------------------------------------------------

/// The failing arm. A declared projection whose committed file is not what the
/// plan produces is a derived file that somebody edited unseen, and a reader
/// then trusts a file that is wrong.
#[test]
fn a_projection_that_is_not_what_the_plan_produces_is_a_gap() {
    let root = scratch("projection-drift");
    std::fs::write(root.join("index.md"), "what somebody typed\n").expect("the committed file");
    // The plan's bytes carry the marker, as every emitter's do: `generate`
    // neither writes nor compares an output the census would not read back as
    // generated (#1344).
    let plan = headwater_generate::Plan {
        outputs: vec![headwater_generate::Output {
            path: "index.md".to_string(),
            kind: headwater_generate::Kind::ShelfIndex,
            committed: true,
            declared: None,
            bytes: "<!-- headwater:generated shelf_index -->\nwhat the plan produces\n".to_string(),
        }],
        ..Default::default()
    };
    let detail = gap(&projections_current(&root, &plan));
    assert!(detail.contains("index.md"));

    // The met arm, over the same plan and the bytes it produces.
    std::fs::write(
        root.join("index.md"),
        "<!-- headwater:generated shelf_index -->\nwhat the plan produces\n",
    )
    .expect("the regenerated file");
    assert_eq!(projections_current(&root, &plan), Verdict::Met);
    let _ = std::fs::remove_dir_all(&root);
}

/// A stated entry that `generate --check` refuses is a gap here too, and the
/// gap names its path. A stated file that the plan accepts is not one (#2557).
#[test]
fn a_delivered_entry_that_the_plan_refuses_is_a_gap_and_an_accepted_one_is_not() {
    let root = scratch("projection-delivered");
    let refused = headwater_generate::Plan {
        misdelivered: vec![headwater_generate::delivered::Refused {
            path: ".github/instructions/python.instructions.md".to_string(),
            by: "acme/hub".to_string(),
            why: headwater_generate::delivered::Why::NoPackage,
        }],
        ..Default::default()
    };
    let detail = gap(&projections_current(&root, &refused));
    assert!(
        detail.contains(".github/instructions/python.instructions.md"),
        "{detail}"
    );
    assert!(detail.starts_with("1 projection is"), "{detail}");

    // Where the package is not installed, the file is an orphan too, and the
    // gap counts the one file once.
    let both = headwater_generate::Plan {
        orphaned: vec![headwater_generate::Orphaned {
            path: ".github/instructions/python.instructions.md".to_string(),
            kind: Some("agent_rules".to_string()),
            declined: None,
        }],
        ..refused.clone()
    };
    let detail = gap(&projections_current(&root, &both));
    assert!(detail.starts_with("1 projection is"), "{detail}");
    assert_eq!(
        detail.matches("python.instructions.md").count(),
        1,
        "{detail}"
    );

    let accepted = headwater_generate::Plan {
        delivered: vec![headwater_generate::delivered::Accepted {
            path: ".github/instructions/python.instructions.md".to_string(),
            by: "acme/hub".to_string(),
            kind: Some("agent_rules".to_string()),
        }],
        ..Default::default()
    };
    assert_eq!(projections_current(&root, &accepted), Verdict::Met);
    let _ = std::fs::remove_dir_all(&root);
}

/// An `agent_rules` declaration that gives no source a path, and a source with
/// no path of its own, are gaps with no drifted path. The gap names each one,
/// and it does not count zero projections (#2500).
#[test]
fn a_declaration_or_a_source_that_gets_no_rule_file_is_a_gap_that_names_it() {
    let root = scratch("projection-pathless");
    let pathless = headwater_generate::Plan {
        pathless: vec![headwater_generate::Pathless {
            index: 3,
            output: ".claude/rules/all.md".to_string(),
        }],
        ..Default::default()
    };
    let unserved = headwater_generate::Plan {
        unserved: vec!["docs/specs/a/technical.md".to_string()],
        ..Default::default()
    };
    let declaration = "`projections.3` (.claude/rules/all.md)";
    let source = "docs/specs/a/technical.md";

    let detail = gap(&projections_current(&root, &pathless));
    assert!(detail.contains(declaration), "{detail}");
    assert!(
        detail.contains("`headwater generate` fails until"),
        "the fix line of the rule says to run it\n{detail}"
    );
    assert!(!detail.contains("not what this corpus"), "{detail}");
    let detail = gap(&projections_current(&root, &unserved));
    assert!(detail.contains(source), "{detail}");
    assert!(
        detail.contains("`headwater generate` fails until"),
        "the fix line of the rule says to run it\n{detail}"
    );
    assert!(!detail.contains("not what this corpus"), "{detail}");

    // Beside a drifted path, the count is of the drifted paths alone.
    let all = headwater_generate::Plan {
        orphaned: vec![headwater_generate::Orphaned {
            path: "docs/stale-index.md".to_string(),
            kind: Some("shelf_index".to_string()),
            declined: None,
        }],
        unserved: unserved.unserved.clone(),
        ..pathless.clone()
    };
    let detail = gap(&projections_current(&root, &all));
    assert!(detail.starts_with("1 projection is"), "{detail}");
    for named in ["docs/stale-index.md", declaration, source] {
        assert!(detail.contains(named), "{named}\n{detail}");
    }
    let _ = std::fs::remove_dir_all(&root);
}

/// A failure that names no path is a gap that says what failed, and not a
/// count of zero projections.
#[test]
fn a_failure_with_no_path_is_a_gap_that_carries_the_closing_sentence() {
    let root = scratch("projection-no-path");
    let ambiguous = headwater_generate::Plan {
        ambiguous_arms: vec![headwater_generate::AmbiguousArms {
            selection: "sha256:0".to_string(),
            model: "model-a".to_string(),
            served_version: "1".to_string(),
            present: vec!["docs/probe-runs/present.md".to_string()],
            absent: vec!["docs/probe-runs/absent.md".to_string()],
            components: Vec::new(),
        }],
        ..Default::default()
    };
    let detail = gap(&projections_current(&root, &ambiguous));
    assert!(detail.contains("Retire the stale"), "{detail}");
    assert!(!detail.contains("0 projections"), "{detail}");
    let _ = std::fs::remove_dir_all(&root);
}
