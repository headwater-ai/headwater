// SPDX-License-Identifier: Apache-2.0
//! `taxonomy diff`, over two published versions of one package.
//!
//! # The defect this file exists for
//!
//! A diff between two releases of one taxonomy has one failure mode that a
//! green run hides completely: **it fires on every version bump**. Two publishes
//! of an unchanged package differ in a version string, a digest and a file
//! timestamp, and a comparison that reached any of those reports every release
//! as a breaking change. Such a verb passes every test that only ever hands it
//! a real break. So the silent direction is the case this file was written for,
//! and it is the first one below.
//!
//! It found the defect it was written for. The corpus descriptor states the
//! package, the version and the taxonomy digest of the run that wrote it, so
//! the first run of the cosmetic case reported `projection BROKEN` against a
//! change of one comment and one sentence of guidance. The fix is in the caller
//! rather than in a dimension: both plans are built under one identity, because
//! the identity of a run is an injected value and never a consequence of a
//! taxonomy. `a_version_bump_alone_moves_no_dimension` is what holds it.
//!
//! # Why this drives the binary
//!
//! Every dimension is a comparison of two values that four phases produce, and
//! `headwater-compat` takes both already built. A test at that grain proves the
//! comparison and says nothing about whether the caller ran the second phase
//! against the second taxonomy. That is the whole of what can go wrong here, so
//! each case runs the built binary: `taxonomy resolve`, then `taxonomy publish`
//! twice, then `taxonomy diff` over what came out.
//!
//! # The root each case runs over
//!
//! This repository's own package, overlay and consumer declaration, over a
//! corpus of one document. Copied rather than committed a second time, for the
//! reason `wiring.rs` gives: a taxonomy under `fixtures/` is a schema that no
//! gate holds current, and it would go stale in silence. A base package that
//! stops classifying this document fails these cases loudly instead.

use std::path::PathBuf;

use crate::common;
use common::{Ran, Root};

/// The two edits only this file makes to a root.
///
/// [`Root`] itself is in `common`, because `conformance_lock.rs` runs over the
/// same one. These two are about publishing a second version of the package,
/// which is a question this file asks and that one does not.
impl Root {
    /// Publish the package as it stands, into a directory named for the release.
    fn publish(&self, name: &str) -> PathBuf {
        let out = self.at.join("released").join(name);
        let ran = self.run(&["taxonomy", "publish", "--out", out.to_str().expect("utf-8")]);
        assert_eq!(ran.code, Some(0), "the artifact publishes: {ran:?}");
        out
    }

    /// Rewrite the package source, so that the next publish is a second version.
    ///
    /// The lock is not re-resolved afterwards, and that is the state a real
    /// consumer is in: the lock names the version this repository took, and the
    /// artifact names the version somebody is proposing.
    ///
    /// **Both declarations of the version move.** A package states its version
    /// in the manifest and again at the root of its taxonomy source, and this
    /// moved only the manifest until
    /// [#212](https://github.com/headwater-ai/headwater/issues/212) gave the two
    /// a reader. Every case in this file therefore published a package that
    /// stated two versions of itself, which is the defect the issue is about,
    /// standing inside the harness written to test the verb that ships it. The
    /// sibling helper in `migration.rs` moved both from the day it was written.
    fn edit(&self, version: &str, edits: &[(&str, &str)]) {
        let taxonomy = self
            .at
            .join(".headwater/packages/headwater-standard/taxonomy.yml");
        let mut text = std::fs::read_to_string(&taxonomy).expect("the taxonomy reads");
        for (from, to) in edits {
            assert!(text.contains(from), "the fixture still carries `{from}`");
            text = text.replacen(from, to, 1);
        }
        assert!(text.contains("version: 1.0.0"), "the source is at 1.0.0");
        std::fs::write(&taxonomy, text.replacen("version: 1.0.0", version, 1))
            .expect("the taxonomy writes");

        let manifest = self
            .at
            .join(".headwater/packages/headwater-standard/package.yml");
        let text = std::fs::read_to_string(&manifest).expect("the manifest reads");
        assert!(text.contains("version: 1.0.0"), "the fixture is at 1.0.0");
        std::fs::write(&manifest, text.replacen("version: 1.0.0", version, 1))
            .expect("the manifest writes");
    }

    /// Rewrite one file under the root that [`Root::edit`] does not reach,
    /// such as a bundle of the package or the adopter's overlay. Each edit
    /// replaces its first occurrence, and a fixture that no longer carries the
    /// text fails here rather than publishing an unchanged package.
    fn edit_file(&self, path: &str, edits: &[(&str, &str)]) {
        let file = self.at.join(path);
        let mut text = std::fs::read_to_string(&file).expect("the file reads");
        for (from, to) in edits {
            assert!(text.contains(from), "`{path}` still carries `{from}`");
            text = text.replacen(from, to, 1);
        }
        std::fs::write(&file, text).expect("the file writes");
    }
}

impl Ran {
    /// The word one dimension reported, out of the summary block.
    fn dimension(&self, name: &str) -> String {
        self.out
            .lines()
            .find_map(|line| line.trim_start().strip_prefix(name))
            .map(|rest| rest.trim().to_string())
            .unwrap_or_else(|| panic!("the report names `{name}`: {self:?}"))
    }

    /// Every report this file produces from an honest lock states this caveat
    /// nowhere.
    ///
    /// `headwater_compat::Caveat::FoundingOutsideTheDigest` fires on a base
    /// that resolved to the same text beside a broken `addressability`, which
    /// says the founding record of the previous side and the taxonomy beside it
    /// came from two resolutions. A guard that nothing ever provokes reports
    /// nothing forever and reads exactly like a working one, so every case here
    /// that receives a report asserts the quiet direction and
    /// `a_lock_whose_founding_record_was_stripped_says_it_cannot_settle_the_answer`
    /// asserts the loud one.
    fn states_no_contradiction(&self) -> &Ran {
        assert!(
            !self.out.contains("this run cannot settle it"),
            "the lock of this case is honest, so nothing here contradicts itself: {self:?}"
        );
        self
    }
}

/// The silent direction, and the case this file exists for.
///
/// A comment, a sentence of guidance and a version number all move, so the base
/// resolves to different text and every published byte differs. Not one of the
/// six dimensions is a question about any of that, and the assertion is that all
/// six say so.
///
/// The `base resolved to different text` assertion is not decoration. Without
/// it this case would pass against a diff of a package that did not change,
/// which is the one comparison that proves nothing.
#[test]
fn a_version_bump_alone_moves_no_dimension() {
    let root = Root::new("version-bump-alone");
    let first = root.publish("1.0.0");
    root.edit(
        "version: 1.1.0",
        &[
            (
                "# The base package of headwater/standard, as a file.",
                "# The base package of headwater/standard, as a file. Reworded.",
            ),
            (
                "intent: explain why a choice was made and what it forecloses",
                "intent: explain the choice that was made and what it rules out",
            ),
        ],
    );
    let second = root.publish("1.1.0");
    assert_ne!(
        std::fs::read_to_string(first.join("taxonomy.yml")).expect("the first reads"),
        std::fs::read_to_string(second.join("taxonomy.yml")).expect("the second reads"),
        "the two artifacts differ, or this case compares one package with itself"
    );

    let ran = root.run(&[
        "taxonomy",
        "diff",
        second.to_str().expect("utf-8"),
        "--to",
        "1.1.0",
        "--now",
        "2026-08-01",
    ]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    ran.states_no_contradiction();
    assert!(
        ran.out.contains("the base resolved to different text"),
        "the taxonomy did move, and this case is about a diff that stays silent \
         anyway: {ran:?}"
    );
    // The provenance of the previous side, on the face of the report. This is
    // the publisher-in-one-tree shape: `Root::edit` rewrote the package source
    // the lock records, so the previous side is the taxonomy the lock carries
    // and not what that file resolves to now. It is stated and never gated on,
    // because gating here would refuse this run, which is a correct one.
    assert!(
        ran.out
            .contains("the previous side was read from a lock whose sources have moved"),
        "{ran:?}"
    );
    assert!(
        ran.out
            .contains("moved  .headwater/packages/headwater-standard/taxonomy.yml"),
        "the caveat names the file: {ran:?}"
    );
    for dimension in [
        "classification",
        "instance_validity",
        "consequence",
        "projection",
        "identifier",
        "addressability",
    ] {
        assert_eq!(
            ran.dimension(dimension),
            "preserved",
            "`{dimension}` moved on a change no document can see: {ran:?}"
        );
    }
    assert!(
        ran.out.contains("nothing here requires a major version"),
        "{ran:?}"
    );
    // A clean verdict says what the six do not ask, and the path an adopter's
    // tree carries is one of those questions (#821). The engine owns that path,
    // and a package artifact carries none, so the silence is stated rather than
    // read as an answer.
    assert!(
        ran.out.contains(
            "neither is whether a path an adopter's tree carries moved, because the engine \
             owns that path and the package does not"
        ),
        "the compatible verdict names the path question it does not ask: {ran:?}"
    );
}

/// The same silent direction, on a root whose bundle order founds a key.
///
/// `addressability` was the one dimension of six that read a single side, so it
/// reported the candidate's whole founding record as a break whether or not the
/// release under test introduced any of it. A consumer whose bundle order
/// happens to found a key was then told that every release of the package
/// requires a major version, on every diff, until they reordered a list they
/// were free to write either way. Only the version string moves here, so the
/// answer is the same one the other five give: preserved.
///
/// The `operations that make what they address: 1` assertion is what keeps this
/// case about something. A root that stopped founding anything would pass this
/// on a dimension that never had an entry to carry.
#[test]
fn a_founding_the_previous_release_already_carried_is_not_a_break() {
    let root = Root::founding("founding-carried");
    let validated = root.run(&["taxonomy", "validate"]);
    assert_eq!(validated.code, Some(0), "{validated:?}");
    assert!(
        validated
            .out
            .contains("operations that make what they address: 1"),
        "the bundle order founds a key, or this case is about nothing: {validated:?}"
    );

    let first = root.publish("1.0.0");
    root.edit("version: 1.1.0", &[]);
    let second = root.publish("1.1.0");
    assert_eq!(
        std::fs::read_to_string(first.join("taxonomy.yml"))
            .expect("the first reads")
            .replacen("version: 1.0.0", "version: 1.1.0", 1),
        std::fs::read_to_string(second.join("taxonomy.yml")).expect("the second reads"),
        "nothing but the version moved between the two artifacts"
    );

    let ran = root.run(&[
        "taxonomy",
        "diff",
        second.to_str().expect("utf-8"),
        "--to",
        "1.1.0",
        "--now",
        "2026-08-01",
    ]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    ran.states_no_contradiction();
    assert_eq!(
        ran.dimension("addressability"),
        "preserved",
        "a founding the release the lock names already carried is not a break this \
         release introduced: {ran:?}"
    );
    assert!(
        ran.out.contains("nothing here requires a major version"),
        "{ran:?}"
    );
}

/// A lock whose founding record no longer describes the taxonomy beside it.
///
/// # The report contradicted itself and nothing noticed
///
/// [#628](https://github.com/headwater-ai/headwater/issues/628). The `founded:`
/// block of a lock sits outside the digest the lock declares, so a lock that
/// lost it still reads, `conformance`'s `lock.current` rule still reports `met`
/// over it, and `taxonomy diff` still runs. What came out said three things at
/// once: the base resolved to the same text byte for byte, `addressability`
/// BROKEN, and this change requires a major version. A publisher who changed
/// nothing was told to bump the major.
///
/// # Why the caveat and not a refusal
///
/// The five other dimensions read the taxonomy body, which the digest covers,
/// so an identical base makes them agree by construction. The founding record
/// is the one reading of the previous side outside that digest, and it is a
/// property of which operation created a key during the merge rather than of
/// the text the merge produced. Two merges can reach identical text by
/// different routes, so a release that moved a founding without moving a
/// declaration reaches this state honestly. Nothing this run holds separates
/// the two, and the report says so rather than picking one.
///
/// The second half of this case is the remedy the report names, run: a
/// `taxonomy resolve` rewrites the block, and the same comparison then reports
/// the release that changed nothing as changing nothing.
#[test]
fn a_lock_whose_founding_record_was_stripped_says_it_cannot_settle_the_answer() {
    let root = Root::founding("founding-stripped");
    let artifact = root.publish("1.0.0");

    let lock = root.at.join(".headwater/taxonomy.lock");
    let text = std::fs::read_to_string(&lock).expect("the lock reads");
    let start = text
        .find("\nfounded:")
        .expect("this root resolves with a founding, so its lock records one")
        + 1;
    // The block runs to the next key at column zero.
    let end = text[start..]
        .match_indices('\n')
        .find(|(offset, _)| {
            text[start + offset + 1..]
                .chars()
                .next()
                .is_some_and(|first| !first.is_whitespace())
        })
        .map(|(offset, _)| start + offset + 1)
        .unwrap_or(text.len());
    let stripped = format!("{}{}", &text[..start], &text[end..]);
    assert!(
        !stripped.contains("\nfounded:"),
        "the whole block goes, and not its first line"
    );
    assert!(
        stripped.len() < text.len(),
        "the strip removed something: {}",
        text.len()
    );
    std::fs::write(&lock, stripped).expect("the lock writes");

    // Nothing between the edit and the report refuses it. The digest the lock
    // declares still matches the taxonomy it carries, which is the one currency
    // question `headwater_lock::read` asks of every reader.
    let ran = root.run(&[
        "taxonomy",
        "diff",
        artifact.to_str().expect("utf-8"),
        "--now",
        "2026-08-01",
    ]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    assert!(
        ran.out.contains("the base resolved to the same text"),
        "the artifact is the one this lock was written from: {ran:?}"
    );
    assert!(
        ran.dimension("addressability").starts_with("BROKEN"),
        "the stripped block reads back as a founding this release introduced: {ran:?}"
    );
    assert!(
        ran.out.contains("this run cannot settle it"),
        "the report names its own contradiction: {ran:?}"
    );
    assert!(
        ran.out.contains("`headwater taxonomy resolve` rewrites"),
        "and names the one remedy it can name: {ran:?}"
    );
    // Not one source file moved: what moved is the lock itself. So the other
    // caveat is silent here, and the two are independent readings rather than
    // one staleness reading printed twice.
    assert!(
        !ran.out.contains("whose sources have moved"),
        "the sources are untouched: {ran:?}"
    );

    let resolved = root.run(&["taxonomy", "resolve"]);
    assert_eq!(resolved.code, Some(0), "{resolved:?}");
    let ran = root.run(&[
        "taxonomy",
        "diff",
        artifact.to_str().expect("utf-8"),
        "--now",
        "2026-08-01",
    ]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    ran.states_no_contradiction();
    assert_eq!(ran.dimension("addressability"), "preserved", "{ran:?}");
    assert!(
        ran.out.contains("nothing here requires a major version"),
        "the release that changed nothing changed nothing: {ran:?}"
    );
}

/// The loud direction, at the grain a reader acts on.
///
/// A required facet added to the abstract kind that every governed document is
/// a. Every document of the corpus stops validating, and the report names the
/// document rather than the declaration: [distribution and federation](../../../../docs/spec/distribution-and-federation.md) asks the consumer's run to
/// report "which local documents violate the new schema".
#[test]
fn a_declaration_that_breaks_a_document_names_that_document() {
    let root = Root::new("breaks-a-document");
    root.publish("1.0.0");
    root.edit(
        "version: 2.0.0",
        &[
            (
                "facets: {require: [status, status_since, last_verified, summary]}",
                "facets: {require: [status, status_since, last_verified, summary, reviewer]}",
            ),
            (
                "  summary:\n    role: scent",
                "  reviewer:\n    type: string\n    required: true\n    volatility: mutable\n  \
                 summary:\n    role: scent",
            ),
        ],
    );
    let candidate = root.publish("2.0.0");

    let ran = root.run(&[
        "taxonomy",
        "diff",
        candidate.to_str().expect("utf-8"),
        "--now",
        "2026-08-01",
    ]);
    assert_eq!(ran.code, Some(0), "a measured break is a report: {ran:?}");
    ran.states_no_contradiction();
    assert!(
        ran.dimension("instance_validity").starts_with("BROKEN"),
        "{ran:?}"
    );
    assert!(
        ran.dimension("consequence").starts_with("BROKEN"),
        "{ran:?}"
    );
    assert!(
        ran.out
            .contains("facet.required.missing at docs/decisions/0001-the-warrant-a-person-set.md"),
        "the report names the document that stopped validating: {ran:?}"
    );
    assert!(
        ran.out.contains("requires the facet `reviewer`"),
        "and what it now fails: {ran:?}"
    );
    assert!(
        ran.out.contains("this change requires a major version"),
        "the taxonomy model: any dimension broken forces a major: {ran:?}"
    );
    // The path clause belongs to the compatible verdict alone. A broken
    // dimension already answers the question a reader acts on.
    assert!(
        !ran.out.contains("a path an adopter's tree carries"),
        "the path clause stays off a verdict that requires a major: {ran:?}"
    );
    // The dimensions this change is not about stay quiet, which is what makes
    // the two above a measurement rather than an alarm.
    assert_eq!(ran.dimension("classification"), "preserved", "{ran:?}");
    assert_eq!(ran.dimension("identifier"), "preserved", "{ran:?}");
}

/// A member of a parsed JSON document, by a path of keys.
fn at<'a>(value: &'a headwater_yaml::Value, path: &[&str]) -> &'a headwater_yaml::Value {
    path.iter().fold(value, |value, key| {
        &value
            .as_map()
            .and_then(|map| map.get(key))
            .unwrap_or_else(|| panic!("the document has `{}`: {value:?}", path.join(".")))
            .value
    })
}

/// A scalar member of a parsed JSON document, as text.
fn word(value: &headwater_yaml::Value, path: &[&str]) -> String {
    let scalar = at(value, path)
        .as_scalar()
        .unwrap_or_else(|| panic!("`{}` is a scalar", path.join(".")));
    headwater_yaml::core_schema::as_str(scalar).to_string()
}

/// The text report and the JSON form of one run, over one candidate.
///
/// Both runs are asserted to exit 0, and the JSON form to parse as one
/// document. The pair is returned so that a case compares the two readings.
fn both_forms(root: &Root, candidate: &std::path::Path) -> (Ran, headwater_yaml::Value) {
    let base = [
        "taxonomy",
        "diff",
        candidate.to_str().expect("utf-8"),
        "--now",
        "2026-08-01",
    ];
    let text = root.run(&base);
    assert_eq!(text.code, Some(0), "the text form measures: {text:?}");
    let mut flagged = base.to_vec();
    flagged.push("--json");
    let json = root.run(&flagged);
    assert_eq!(json.code, Some(0), "the JSON form measures: {json:?}");
    let document = headwater_yaml::load(&json.out)
        .unwrap_or_else(|errors| panic!("stdout is one JSON document: {errors:?}\n{json:?}"))
        .value;
    // Every one of the six agrees with the word the person reading the report
    // reads, so a program and a person cannot decide two upgrades.
    for name in [
        "classification",
        "instance_validity",
        "consequence",
        "projection",
        "identifier",
        "addressability",
    ] {
        let said = text.dimension(name);
        let expected = match () {
            _ if said.starts_with("BROKEN") => "broken",
            _ if said == "preserved" => "preserved",
            _ if said.starts_with("not measured") => "not_measured",
            _ => panic!("`{name}` reports a word this case does not know: {said}"),
        };
        assert_eq!(
            word(&document, &["dimensions", name, "outcome"]),
            expected,
            "`{name}`: the report says `{said}`: {json:?}"
        );
    }
    // The caveats too. Every case here edits the package source in place, so
    // the sources the lock records move, and both forms say so or neither does.
    let caveats: Vec<String> = at(&document, &["caveats"])
        .as_seq()
        .expect("`caveats` is a list")
        .iter()
        .map(|caveat| word(&caveat.value, &["kind"]))
        .collect();
    assert_eq!(
        caveats.contains(&"sources_moved".to_string()),
        text.out
            .contains("the previous side was read from a lock whose sources have moved"),
        "the two forms state the same caveats: {caveats:?} {text:?}"
    );
    (text, document)
}

/// The JSON form states the verdict the text report states (#2030).
///
/// The case the `--json` form exists to keep honest: a program that reads the
/// document and a person who reads the report must decide the same upgrade. So
/// the one break the template case above measures is measured here twice, and
/// every dimension of the document is held to the word of the report.
#[test]
fn the_json_form_states_the_verdict_the_report_states() {
    let root = Root::new("json-breaks-a-document");
    root.publish("1.0.0");
    root.edit(
        "version: 2.0.0",
        &[
            (
                "facets: {require: [status, status_since, last_verified, summary]}",
                "facets: {require: [status, status_since, last_verified, summary, reviewer]}",
            ),
            (
                "  summary:\n    role: scent",
                "  reviewer:\n    type: string\n    required: true\n    volatility: mutable\n  \
                 summary:\n    role: scent",
            ),
        ],
    );
    let candidate = root.publish("2.0.0");
    let (text, document) = both_forms(&root, &candidate);

    let breaks: Vec<String> = at(&document, &["dimensions", "instance_validity", "breaks"])
        .as_seq()
        .expect("`breaks` is a list")
        .iter()
        .map(|entry| word(&entry.value, &["at"]))
        .collect();
    assert!(
        breaks
            .iter()
            .any(|at| at
                == "facet.required.missing at docs/decisions/0001-the-warrant-a-person-set.md"),
        "the document names the document that stopped validating: {breaks:?}"
    );
    assert_eq!(word(&document, &["bump"]), "major");
    assert_eq!(word(&document, &["base"]), "moved");
    assert_eq!(
        word(&document, &["dimensions", "classification", "outcome"]),
        "preserved"
    );
    assert_eq!(
        word(&document, &["dimensions", "identifier", "outcome"]),
        "preserved"
    );
    assert_eq!(word(&document, &["version"]), headwater_compat::DOCUMENT);
    // The artifact ships no payload, and the facet that became required is a
    // break no step can express, which is the sentence the report closes on.
    // The count is the one that sentence states, read off the text form.
    let documents = word(&document, &["missing_payload", "documents"]);
    assert!(
        text.out.contains(&format!(
            "ships no migration payload for 1.0.0 to 2.0.0, and {documents} documents stopped \
             validating. No step can express this break"
        )),
        "the document counts the documents the report counts, {documents}: {text:?}"
    );
    assert_eq!(
        word(&document, &["missing_payload", "reachable_by_a_step"]),
        "false"
    );
}

/// A candidate that did not resolve still writes its document under `--json`,
/// and exits 1.
///
/// This is a run that measured one dimension and then failed, and not a
/// refusal, so HW-DR-0043 leaves the document on standard output: the base is
/// `unresolved`, five dimensions are `not_measured` with their reason, the
/// `addressability` break is named, and the collision task text is in `tasks`.
#[test]
fn the_json_form_of_a_candidate_that_did_not_resolve_is_written_and_exits_1() {
    let root = Root::new("json-addressability");
    root.publish("1.0.0");
    root.edit(
        "version: 2.0.0",
        &[(
            "identifier_schemes:\n  decision_id:",
            "identifier_schemes:\n  spec_id: {pattern: \"SPEC-{namespace}-{slug}\", \
             namespace: HW, allocation: reconcile-first}\n  decision_id:",
        )],
    );
    let candidate = root.publish("2.0.0");
    let ran = root.run(&[
        "taxonomy",
        "diff",
        candidate.to_str().expect("utf-8"),
        "--now",
        "2026-08-01",
        "--json",
    ]);
    assert_eq!(
        ran.code,
        Some(1),
        "a run that could not measure fails: {ran:?}"
    );
    assert!(
        ran.err
            .contains("five of the six dimensions were not measured"),
        "{ran:?}"
    );
    let document = headwater_yaml::load(&ran.out)
        .unwrap_or_else(|errors| panic!("stdout is one JSON document: {errors:?}\n{ran:?}"))
        .value;
    assert_eq!(word(&document, &["base"]), "unresolved");
    assert_eq!(
        word(&document, &["dimensions", "addressability", "outcome"]),
        "broken"
    );
    for name in [
        "classification",
        "instance_validity",
        "consequence",
        "projection",
        "identifier",
    ] {
        assert_eq!(
            word(&document, &["dimensions", name, "outcome"]),
            "not_measured",
            "{name}"
        );
        assert_ne!(
            word(&document, &["dimensions", name, "reason"]),
            "null",
            "{name}"
        );
    }
    assert_eq!(word(&document, &["bump"]), "major");
    assert!(
        word(&document, &["tasks"]).contains(".headwater/overlay.yml adds it"),
        "{ran:?}"
    );
    assert!(
        !ran.out.contains('\u{1b}'),
        "no escape byte reaches the document"
    );
}

/// A `taxonomy validate` refusal over a resolved candidate is in `refusals`.
///
/// After both publishes, the overlay adds a shelf whose path leaves the root.
/// The candidate still resolves under the overlay, and `taxonomy validate`
/// refuses the result, so the text report prints one refusal and the JSON
/// form carries the same sentence. Both exit 0, because a refusal of the
/// candidate is a measurement and not a failure of this run.
#[test]
fn the_json_form_carries_the_validate_refusals_the_report_prints() {
    let root = Root::new("json-validate-refusal");
    root.publish("1.0.0");
    root.edit("version: 1.0.1", &[]);
    let candidate = root.publish("1.0.1");
    let overlay = root.at.join(".headwater/overlay.yml");
    let text = std::fs::read_to_string(&overlay).expect("the overlay reads");
    assert!(text.contains("\nadd:\n"), "the overlay has an `add` block");
    std::fs::write(
        &overlay,
        text.replacen(
            "\nadd:\n",
            "\nadd:\n  shelves.zz_escape:\n    title: Escape\n    path: ../escape/**\n    \
             homogeneous: true\n    kind: process_spec\n\n",
            1,
        ),
    )
    .expect("the overlay writes");

    let (report, document) = both_forms(&root, &candidate);
    assert!(
        report
            .out
            .contains("1 rule of `taxonomy validate` refuses the result"),
        "the text report prints one refusal: {report:?}"
    );
    let refusals: Vec<String> = at(&document, &["refusals"])
        .as_seq()
        .expect("`refusals` is a list")
        .iter()
        .map(|entry| {
            headwater_yaml::core_schema::as_str(entry.value.as_scalar().expect("a string"))
                .to_string()
        })
        .collect();
    assert_eq!(refusals.len(), 1, "one refusal: {refusals:?}");
    assert!(
        refusals[0].contains("shelves.zz_escape.path"),
        "the refusal names the shelf path: {refusals:?}"
    );
    assert!(
        report.out.contains(refusals[0].as_str()),
        "the text report prints the same sentence: {refusals:?} {report:?}"
    );
}

/// The silent direction under `--json`: a version bump alone moves nothing.
///
/// The failure this file was written for, held in the second form. All six
/// are `preserved`, the bump is `no_major`, and no payload is owed.
#[test]
fn the_json_form_of_a_version_bump_alone_moves_no_dimension() {
    let root = Root::new("json-version-only");
    root.publish("1.0.0");
    root.edit("version: 1.0.1", &[]);
    let candidate = root.publish("1.0.1");
    let (_, document) = both_forms(&root, &candidate);
    assert_eq!(word(&document, &["bump"]), "no_major");
    // The document carries the verdict as a wire word and no sentence. The
    // limit the text verdict states for `no_major` (HW-DR-0121, #821) is the
    // contract's to state, so the members are exactly these thirteen and no
    // member carries the path clause.
    let members: Vec<&str> = document
        .as_map()
        .expect("the document is a mapping")
        .iter()
        .map(|entry| entry.key.value.as_str())
        .collect();
    assert_eq!(
        members,
        [
            "version",
            "package",
            "from",
            "to",
            "base",
            "dimensions",
            "bump",
            "caveats",
            "payloads",
            "unread_ranges",
            "passed_over_ranges",
            "missing_payload",
            "refusals",
            "tasks",
        ],
        "the diff --json document gained or lost a top-level member"
    );
    assert!(
        !format!("{document:?}").contains("adopter"),
        "no member of the document carries the path clause: {document:?}"
    );
    assert_eq!(word(&document, &["missing_payload"]), "null");
    assert!(at(&document, &["payloads"])
        .as_seq()
        .expect("a list")
        .is_empty());
    assert!(at(&document, &["refusals"])
        .as_seq()
        .expect("a list")
        .is_empty());
}

/// The one dimension whose subject is the schema, and the five that cannot be
/// measured when it breaks.
///
/// The new base declares an identifier scheme that this repository's overlay
/// adds, so the `add` collides and the candidate does not resolve. No census,
/// no run, no plan and no graph exist under it. Reporting the other five as
/// preserved would be the strongest possible claim made out of a failure, so
/// each one says it did not run, and the verb exits non-zero because it could
/// not measure rather than because it measured something bad.
///
/// Below the table the run prints the collision as a judgment task: both
/// declarations, the file that carries each, and the two operations that
/// settle it. The exit code and the five unmeasured dimensions are asserted in
/// this same test on purpose, so that neither can drift away from it.
#[test]
fn an_overlay_address_the_new_base_takes_is_the_addressability_dimension() {
    let root = Root::new("addressability");
    root.publish("1.0.0");
    root.edit(
        "version: 2.0.0",
        &[(
            "identifier_schemes:\n  decision_id:",
            "identifier_schemes:\n  spec_id: {pattern: \"SPEC-{namespace}-{slug}\", \
             namespace: HW, allocation: reconcile-first}\n  decision_id:",
        )],
    );
    let candidate = root.publish("2.0.0");

    let ran = root.run(&[
        "taxonomy",
        "diff",
        candidate.to_str().expect("utf-8"),
        "--now",
        "2026-08-01",
    ]);
    assert_eq!(
        ran.code,
        Some(1),
        "a run that could not measure fails: {ran:?}"
    );
    ran.states_no_contradiction();
    assert!(
        ran.dimension("addressability").starts_with("BROKEN"),
        "{ran:?}"
    );
    assert!(
        ran.out
            .contains("add.identifier_schemes.spec_id in .headwater/overlay.yml"),
        "the report names the overlay operation and the file that carries it: {ran:?}"
    );
    for dimension in [
        "classification",
        "instance_validity",
        "consequence",
        "projection",
        "identifier",
    ] {
        assert!(
            ran.dimension(dimension).starts_with("not measured"),
            "`{dimension}` claims a reading out of a candidate that did not resolve: {ran:?}"
        );
    }
    assert!(
        ran.err
            .contains("five of the six dimensions were not measured"),
        "{ran:?}"
    );
    // A base that nobody could read is neither the same text nor different
    // text, and the report says the third thing rather than pick one.
    assert!(
        ran.out
            .contains("the base did not resolve, so there is no second text to compare"),
        "{ran:?}"
    );

    // Both declarations, and each one on its own side. Two fields of the
    // scheme differ and the two patterns are the same tokens in two orders, so
    // a report that swapped the sides would still contain every value it
    // should. The split is what makes this a test of which source said what.
    let (base_half, overlay_half) = ran
        .out
        .split_once(".headwater/overlay.yml adds it")
        .unwrap_or_else(|| panic!("the report names the overlay side: {ran:?}"));
    assert!(
        base_half.contains("released/2.0.0"),
        "the report names the base file: {ran:?}"
    );
    assert!(
        base_half.contains(r#"pattern: "SPEC-{namespace}-{slug}""#),
        "the base's pattern is not on the base's side: {ran:?}"
    );
    assert!(base_half.contains("allocation: reconcile-first"), "{ran:?}");
    assert!(
        overlay_half.contains(r#"pattern: "{namespace}-SPEC-{slug}""#),
        "the overlay's pattern is not on the overlay's side: {ran:?}"
    );
    assert!(overlay_half.contains("allocation: minted-once"), "{ran:?}");
    assert!(
        overlay_half.contains("at add.identifier_schemes.spec_id"),
        "{ran:?}"
    );
    // The remedy, and the fact that it is a choice.
    assert!(
        ran.out
            .contains("the two declarations differ, so what this repository inherits is a choice"),
        "{ran:?}"
    );
    assert!(
        ran.out.contains("inherit the base declaration whole"),
        "{ran:?}"
    );
    assert!(ran.out.contains("restate it as an `override`"), "{ran:?}");
    // The section sits below the table rather than inside it. A multi-line
    // value that leaked into a `was`/`now` slot would still satisfy every
    // assertion above.
    assert!(
        ran.out
            .find("1 `add` collision")
            .zip(ran.out.find("addressability     BROKEN"))
            .is_some_and(|(task, table)| task > table),
        "the judgment task is inside the dimension table: {ran:?}"
    );
}

/// A minor release whose bundle adds a list leaf that the adopter's overlay
/// `add`s is a break of `addressability`, and the run says so (#2345).
///
/// This is `headwater/standard` 5.8.1 to 5.9.0. The `decision-record` bundle
/// of 5.8.1 declared neither `facets.owner` nor
/// `kinds.obligation_record.facets.optional`. An adopter declared a facet of
/// their own and added the list in their overlay, and 5.9.0 added the list in
/// the bundle. The taxonomy model names that pair a collision whichever layer
/// of the package carries the new key: a collision with the base is the case
/// above, and this is the same collision with a bundle (HW-DR-0147). Before
/// #2345 the resolver refused the pair as two operations that do not commute,
/// which no dimension reads, so all six read `not measured` and the run
/// decided nothing about a release that broke every overlay of this shape.
///
/// Both values are lists, so the task names the third repair, `add_to`, which
/// a collision of two scalars does not have.
#[test]
fn a_bundle_release_that_adds_a_leaf_the_overlay_adds_breaks_addressability_and_prints_the_collision(
) {
    const BUNDLE: &str = "docs/taxonomies/decision-record/bundle.yml";
    const FACET: &str =
        "  facets.owner:\n    type: string\n    required: false\n    volatility: mutable\n";
    const LIST: &str =
        "      # A record may name who answers for it. Nothing requires one.\n      optional: [owner]\n";
    let root = Root::new("bundle-collision");

    // The 5.8.1 shape: the bundle declares neither the facet nor the list,
    // and the adopter's overlay declares a facet of its own and adds the list.
    root.edit_file(BUNDLE, &[(FACET, ""), (LIST, "")]);
    root.edit_file(
        ".headwater/overlay.yml",
        &[(
            "\nadd:\n",
            "\nadd:\n  facets.team: {type: string, required: false, volatility: mutable}\n  \
             kinds.obligation_record.facets.optional: [team]\n",
        )],
    );
    let resolved = root.run(&["taxonomy", "resolve"]);
    assert_eq!(
        resolved.code,
        Some(0),
        "the 5.8.1 shape resolves: {resolved:?}"
    );
    root.publish("1.0.0");

    // The 5.9.0 shape: the bundle declares both again, in a minor release.
    let restored = format!("      require: [title]\n{LIST}");
    root.edit_file(
        BUNDLE,
        &[
            ("  # --- kinds ---", &format!("{FACET}\n  # --- kinds ---")),
            ("      require: [title]\n", &restored),
        ],
    );
    root.edit("version: 1.1.0", &[]);
    let candidate = root.publish("1.1.0");

    let ran = root.run(&[
        "taxonomy",
        "diff",
        candidate.to_str().expect("utf-8"),
        "--now",
        "2026-08-01",
    ]);
    assert_eq!(
        ran.code,
        Some(1),
        "a run that could not measure fails: {ran:?}"
    );
    ran.states_no_contradiction();
    assert!(
        ran.dimension("addressability").starts_with("BROKEN"),
        "the bundle's new leaf breaks the overlay address that adds it: {ran:?}"
    );
    assert!(
        ran.out.contains("1 `add` collision"),
        "the run prints the collision as a judgment task: {ran:?}"
    );
    assert!(
        !ran.out.contains("does not commute"),
        "the pair is the collision and not a confluence refusal: {ran:?}"
    );
    assert!(
        ran.out
            .contains("a dimension is broken, so this change requires a major version"),
        "a release that breaks the overlay is not a minor: {ran:?}"
    );

    // Both declarations, each on its own side.
    let (bundle_half, overlay_half) = ran
        .out
        .split_once(".headwater/overlay.yml adds it")
        .unwrap_or_else(|| panic!("the report names the overlay side: {ran:?}"));
    let task = bundle_half
        .split_once("`add` collision")
        .map(|(_, task)| task)
        .unwrap_or_else(|| panic!("the task follows the table: {ran:?}"));
    assert!(
        task.contains("kinds.obligation_record.facets.optional"),
        "{ran:?}"
    );
    assert!(
        task.contains("decision-record/bundle.yml declares it"),
        "the declaring side is the bundle that added the leaf: {ran:?}"
    );
    assert!(
        task.contains("owner"),
        "the bundle's list is on its side: {ran:?}"
    );
    assert!(
        !task.contains("team"),
        "the overlay's list leaked to the bundle's side: {ran:?}"
    );
    assert!(
        overlay_half.contains("at add.kinds.obligation_record.facets.optional"),
        "{ran:?}"
    );
    assert!(
        overlay_half.contains("team"),
        "the overlay's list is on its side: {ran:?}"
    );
    assert!(
        overlay_half.contains("the two declarations differ"),
        "{ran:?}"
    );
    assert!(
        overlay_half.contains("under `add_to`"),
        "two lists have a third repair, and the task names it: {ran:?}"
    );
}

/// A candidate that fails to resolve for a reason no overlay address names
/// leaves `addressability` unmeasured too (#1561).
///
/// The consumer selects a bundle that the candidate does not ship, as it would
/// after a release that retired one. The refusal is `SourceRefused`, which
/// names no overlay address, so the addressability arm has no break to report
/// and nothing it measured. The case above holds the five dimensions below a
/// refusal that does name an address, and there `addressability` is `BROKEN`.
/// This one holds the sixth. Reporting it as preserved here would claim that
/// every address still resolves, out of a run that resolved nothing.
///
/// A package edit cannot provoke this: `taxonomy publish` resolves the
/// package with every bundle it ships, so a base that drops a declaration a
/// bundle reads, or a bundle another document links to, is refused before an
/// artifact exists. The selection is the consumer's own, so the test edits it.
#[test]
fn a_candidate_refused_for_no_overlay_address_does_not_measure_addressability() {
    let root = Root::new("addressability-unmeasured");
    root.publish("1.0.0");
    root.edit("version: 2.0.0", &[]);
    let candidate = root.publish("2.0.0");
    // The consumer now selects a bundle that the candidate does not ship. The
    // lock is not re-resolved, so the previous side still reads.
    let declaration = root.at.join(".headwater/taxonomy.yml");
    let text = std::fs::read_to_string(&declaration).expect("the declaration reads");
    let from = "  bundles: [design-spec,";
    assert!(text.contains(from), "the declaration lists its bundles");
    std::fs::write(
        &declaration,
        text.replacen(from, "  bundles: [retired-bundle, design-spec,", 1),
    )
    .expect("the declaration writes");

    let ran = root.run(&[
        "taxonomy",
        "diff",
        candidate.to_str().expect("utf-8"),
        "--now",
        "2026-08-01",
    ]);
    assert_eq!(
        ran.code,
        Some(1),
        "a run that could not measure fails: {ran:?}"
    );
    ran.states_no_contradiction();
    for dimension in [
        "classification",
        "instance_validity",
        "consequence",
        "projection",
        "identifier",
        "addressability",
    ] {
        assert!(
            ran.dimension(dimension).starts_with("not measured"),
            "`{dimension}` claims a reading out of a candidate that did not resolve: {ran:?}"
        );
    }
    assert!(
        ran.out.contains("no refusal named an overlay address"),
        "the addressability line says why it was not measured: {ran:?}"
    );
    assert!(
        ran.out.contains("retired-bundle"),
        "the addressability line names the refusal: {ran:?}"
    );
}

/// A candidate that resolves and loads, but whose `projections` declaration
/// the generator refuses, leaves `projection` unmeasured (#1561).
///
/// The new base adds a second projection, which writes to `{shelf}/README.txt`.
/// It adds one and keeps the first, because this repository's overlay takes the
/// first out by its exact form (HW-DR-0154), and a base that moved it would not
/// resolve under the overlay at all. Publish and resolve accept the value, and
/// `Projections::read` refuses it, because the census reads the generated-file
/// marker in no `.txt` file (#1344). The other five dimensions are measured, so
/// this is the one case where `projection` alone says it did not run. A report
/// that called it preserved would say the new release generates what the old
/// one did, out of a plan that was never built.
///
/// **`taxonomy publish` refuses this candidate since #1743**, and
/// `a_package_whose_projection_the_generator_refuses_does_not_publish` holds
/// that. The case stays because the path it guards stays: an artifact that an
/// engine before #1743 published carries a release record that agrees with its
/// bytes, and `diff` still reads it. So the candidate is published here through
/// the library's `package::publish`, which runs no generator, and that stands
/// for the older engine. Editing the CLI's artifact after the fact does not:
/// `diff` refuses an artifact whose bytes left its own release record
/// (`an_artifact_that_left_its_own_release_record_is_refused`).
#[test]
fn a_projection_declaration_the_generator_refuses_does_not_measure_projection() {
    let root = Root::new("projection-unmeasured");
    root.publish("1.0.0");
    root.edit(
        "version: 2.0.0",
        &[(
            "  - {kind: shelf_index, for: [decisions, specifications], output: \
             \"{shelf}/README.md\"}",
            "  - {kind: shelf_index, for: [decisions, specifications], output: \
             \"{shelf}/README.md\"}\n  - {kind: shelf_index, for: [specifications], \
             output: \"{shelf}/README.txt\"}",
        )],
    );
    let candidate = root.at.join("released").join("2.0.0");
    headwater_resolve::package::publish(&root.at, "headwater/standard", &candidate)
        .expect("the library path runs no generator, so the candidate publishes");

    let ran = root.run(&[
        "taxonomy",
        "diff",
        candidate.to_str().expect("utf-8"),
        "--now",
        "2026-08-01",
    ]);
    ran.states_no_contradiction();
    assert!(
        ran.dimension("projection").starts_with("not measured"),
        "`projection` claims a reading out of a plan that was never built: {ran:?}"
    );
    assert!(
        ran.out.contains("a projection declaration did not read"),
        "the projection line says why it was not measured: {ran:?}"
    );
    // The five that ran are measured, so the verdict is `Undecided` and the
    // run exits 0: nothing that ran is broken. A projection called preserved
    // would turn this into "no major required", which nothing measured.
    assert!(
        ran.out.contains("not every dimension ran"),
        "the verdict says a dimension did not run: {ran:?}"
    );
    // The path clause (#821) belongs to the compatible verdict, and an
    // undecided run decides nothing it could qualify.
    assert!(
        !ran.out.contains("a path an adopter's tree carries"),
        "the path clause stays off an undecided verdict: {ran:?}"
    );
    assert_eq!(ran.code, Some(0), "{ran:?}");
}

/// A package whose `projections` declaration the generator refuses does not
/// publish (#1743).
///
/// The meta-schema reads `output` as a string and nothing more, so before
/// #1743 a release could ship `{shelf}/README.txt` and every consumer met the
/// refusal at `headwater generate`, after it had already taken the version.
/// Publish now runs `Projections::read` over the taxonomy it would ship, and
/// refuses before it writes a byte, as every other refusal of publish does.
#[test]
fn a_package_whose_projection_the_generator_refuses_does_not_publish() {
    let root = Root::new("projection-refused");
    root.edit(
        "version: 2.0.0",
        &[(
            "  - {kind: shelf_index, for: [decisions, specifications], output: \
             \"{shelf}/README.md\"}",
            "  - {kind: shelf_index, for: [decisions, specifications], output: \
             \"{shelf}/README.txt\"}",
        )],
    );
    let out = root.at.join("released").join("2.0.0");
    let ran = root.run(&["taxonomy", "publish", "--out", out.to_str().expect("utf-8")]);
    assert_eq!(ran.code, Some(1), "publish refuses the projection: {ran:?}");
    assert!(ran.err.contains("nothing was published"), "{ran:?}");
    // The reader's message and not its `Display`, which puts a byte offset
    // in front that can point into a bundle file the publisher cannot find.
    assert!(
        ran.err.contains("this taxonomy: `projections.0.output`"),
        "the refusal names the declaration: {ran:?}"
    );
    assert!(
        ran.err.contains("README.txt"),
        "the refusal names the value: {ran:?}"
    );
    assert!(!out.exists(), "nothing is written: {ran:?}");
}

/// `--to` is the assertion and never the address.
///
/// This verb fetches nothing, so the directory decides which artifact is
/// compared. A flag that named a version the directory is not is a wrong
/// directory, and a run that measured it anyway would report a comparison the
/// caller did not ask for.
#[test]
fn the_version_flag_refuses_an_artifact_that_is_not_that_version() {
    let root = Root::new("version-flag");
    let first = root.publish("1.0.0");

    let ran = root.run(&[
        "taxonomy",
        "diff",
        first.to_str().expect("utf-8"),
        "--to",
        "2.0.0",
        "--now",
        "2026-08-01",
    ]);
    assert_eq!(ran.code, Some(1), "{ran:?}");
    assert!(ran.err.contains("the artifact declares 1.0.0"), "{ran:?}");
    assert!(
        !ran.out.contains("classification"),
        "nothing is measured after the refusal: {ran:?}"
    );

    // The same artifact, under a range that admits it. `>=1 <2` is read by the
    // one range reader this engine has, which is what reads `requires_engine`.
    let ran = root.run(&[
        "taxonomy",
        "diff",
        first.to_str().expect("utf-8"),
        "--to",
        ">=1 <2",
        "--now",
        "2026-08-01",
    ]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    ran.states_no_contradiction();
    assert_eq!(ran.dimension("classification"), "preserved", "{ran:?}");
}

/// An artifact somebody edited after it was published is not a version.
///
/// Every dimension below would otherwise measure against a taxonomy that no
/// publisher shipped, and the report would name a version number for it.
#[test]
fn an_artifact_that_left_its_own_release_record_is_refused() {
    let root = Root::new("edited-artifact");
    let first = root.publish("1.0.0");
    let taxonomy = first.join("taxonomy.yml");
    let text = std::fs::read_to_string(&taxonomy).expect("the artifact reads");
    std::fs::write(&taxonomy, format!("{text}\n# edited after publication\n"))
        .expect("the artifact writes");

    let ran = root.run(&[
        "taxonomy",
        "diff",
        first.to_str().expect("utf-8"),
        "--now",
        "2026-08-01",
    ]);
    assert_eq!(ran.code, Some(1), "{ran:?}");
    assert!(
        ran.err
            .contains("not what its own release record says it is"),
        "{ran:?}"
    );
}

/// `instance_validity` is a partition of `consequence` and not a copy of it.
///
/// The two dimensions are one comparison over two populations, and the
/// partition is [`Grain`], read off the trait a check implements. A wiring that
/// handed both the same population would report the two identically forever,
/// and every case above would still pass: each of them moves a document-grained
/// rule, which is in both populations by construction.
///
/// So this case moves a rule that reads no document at all: a control whose
/// mechanism this engine does not implement is a taxonomy-grained finding.
/// `consequence` reports it and `instance_validity` must not, because no
/// document of this corpus stopped validating.
#[test]
fn a_finding_about_the_taxonomy_alone_is_consequence_and_not_instance_validity() {
    let root = Root::new("taxonomy-grained");
    root.publish("1.0.0");
    root.edit(
        "version: 2.0.0",
        &[(
            "controls:\n\n  CT-COV-1:",
            "controls:\n\n  CT-NEW-1:\n    mechanism: phase:runner.telepathy\n    \
             discharges: [OB-COV-1]\n    trigger: pull_request\n    posture: advisory\n    \
             acts: detective\n\n  CT-COV-1:",
        )],
    );
    let candidate = root.publish("2.0.0");

    let ran = root.run(&[
        "taxonomy",
        "diff",
        candidate.to_str().expect("utf-8"),
        "--now",
        "2026-08-01",
    ]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    ran.states_no_contradiction();
    assert!(
        ran.dimension("consequence").starts_with("BROKEN"),
        "a rule the new base breaks is a consequence: {ran:?}"
    );
    assert_eq!(
        ran.dimension("instance_validity"),
        "preserved",
        "no document stopped validating, so the two populations are not one: {ran:?}"
    );
    assert!(
        ran.out.contains("control.mechanism.unimplemented"),
        "and the report names the rule: {ran:?}"
    );
}

/// A scope pattern that matches nothing on both sides is not a movement
/// (#2118).
///
/// The governed scope is read against the tree beside the taxonomy, and
/// `relation.scope.unmatched` reports each pattern that matches no entry of
/// it. Until #2118 the baseline took that reading from its lock and the
/// candidate, which carries no lock, took none. So a pattern that matched
/// nothing on both sides was reported by the baseline alone, and
/// `consequence` read it as a finding the candidate no longer reports. The
/// candidate now takes the same reading from the sources its own resolution
/// read.
///
/// `site/**` gets no stub here, and the control asserts that `check` reports
/// it. Without the control, this case would pass on a reading that never
/// fired.
#[test]
fn a_scope_pattern_both_sides_leave_unmatched_is_not_a_movement() {
    let root = Root::shaped("scope-unmatched-both", |at| {
        std::fs::remove_dir_all(at.join("site")).expect("the site stub goes");
    });
    let control = root.run(&["check"]);
    let report = control.out.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(
        report.contains("governed scope pattern `site/**` matches no entry"),
        "the baseline reports the pattern, or this case proves nothing: {control:?}"
    );

    root.publish("1.0.0");
    root.edit(
        "version: 1.1.0",
        &[(
            "# The base package of headwater/standard, as a file.",
            "# The base package of headwater/standard, as a file. Reworded.",
        )],
    );
    let second = root.publish("1.1.0");

    let ran = root.run(&[
        "taxonomy",
        "diff",
        second.to_str().expect("utf-8"),
        "--to",
        "1.1.0",
        "--now",
        "2026-08-01",
    ]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    ran.states_no_contradiction();
    assert_eq!(
        ran.dimension("consequence"),
        "preserved",
        "both sides leave `site/**` unmatched, so nothing moved: {ran:?}"
    );
    assert!(
        !ran.out.contains("no longer reported"),
        "the baseline's finding is the candidate's too: {ran:?}"
    );
}

/// The case that tells the chosen outcome apart from leaving the rule out of
/// both sides (#2118).
///
/// The candidate taxonomy adds a governed scope pattern that matches no entry
/// of this tree. That is a real consequence of the candidate, so `consequence`
/// names `relation.scope.unmatched`. A comparison that left the rule out of
/// both sides would report `preserved` here.
///
/// The overlay states the scope and replaces what the package says about it,
/// so the edit is to the overlay. The lock is not re-resolved after it, so the
/// baseline is the taxonomy the lock carries, and the candidate is the
/// artifact resolved under the overlay as it now stands.
#[test]
fn a_scope_pattern_the_candidate_adds_and_nothing_matches_is_a_consequence() {
    let root = Root::new("scope-unmatched-added");
    let candidate = root.publish("1.0.0");
    let overlay = root.at.join(".headwater/overlay.yml");
    let text = std::fs::read_to_string(&overlay).expect("the overlay reads");
    let from = "    - site/**\n";
    assert!(text.contains(from), "the overlay scopes `site/**`");
    std::fs::write(
        &overlay,
        text.replacen(from, "    - site/**\n    - vendor/**\n", 1),
    )
    .expect("the overlay writes");

    let ran = root.run(&[
        "taxonomy",
        "diff",
        candidate.to_str().expect("utf-8"),
        "--now",
        "2026-08-01",
    ]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    ran.states_no_contradiction();
    assert!(
        ran.dimension("consequence").starts_with("BROKEN"),
        "the candidate's own pattern matches nothing: {ran:?}"
    );
    assert!(
        ran.out.contains("relation.scope.unmatched"),
        "and the report names the rule: {ran:?}"
    );
    assert!(ran.out.contains("`vendor/**`"), "and the pattern: {ran:?}");
}

/// The same reading reaches `language.outside_root.refused` (#2117, #2118).
///
/// Where no tree stands beside the taxonomy, that rule does not report a
/// listed path outside the corpus root that matches no file. The baseline
/// took the skip and the candidate, which took no reading, reported every
/// such path, so the candidate had four findings the baseline did not. Here
/// no tree stands and no listed outside path exists, and nothing moves.
#[test]
fn an_outside_root_path_where_no_tree_stands_is_not_a_movement() {
    let root = Root::shaped("outside-root-no-tree", |at| {
        for directory in ["engine", ".githooks", ".claude", "tools", "site", ".github"] {
            std::fs::remove_dir_all(at.join(directory)).expect("the stub directory goes");
        }
        std::fs::remove_file(at.join("README.md")).expect("the readme stub goes");
    });
    let control = root.run(&["check"]);
    assert!(
        !control.out.contains(", and it matches no file"),
        "no tree stands, so the baseline takes the skip: {control:?}"
    );

    // Into a directory whose name opens on a dot, because `released/` would be
    // a top directory beside the taxonomy, and so a tree.
    let candidate = root.at.join(".released").join("1.0.0");
    let published = root.run(&[
        "taxonomy",
        "publish",
        "--out",
        candidate.to_str().expect("utf-8"),
    ]);
    assert_eq!(
        published.code,
        Some(0),
        "the artifact publishes: {published:?}"
    );

    let ran = root.run(&[
        "taxonomy",
        "diff",
        candidate.to_str().expect("utf-8"),
        "--now",
        "2026-08-01",
    ]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    ran.states_no_contradiction();
    assert_eq!(
        ran.dimension("consequence"),
        "preserved",
        "both sides take the skip: {ran:?}"
    );
    assert!(
        !ran.out.contains("language.outside_root.refused"),
        "{ran:?}"
    );
}

/// `classification`, `identifier` and `projection` go red, and nothing else
/// proves that they can.
///
/// Every case above asserts these three `preserved`, which is a treatment arm
/// that proves the subject and not the instrument: a dimension wired to a
/// comparison that can never differ passes all three of them. So this case
/// moves the shelf that types the one document of the fixture corpus, and each
/// of the three has to say so.
///
/// One edit reaches all three because they are three readings of one event. A
/// document that matches no shelf resolves to no kind, so it leaves the census
/// as untyped, it leaves the identifier index, and it leaves every projection
/// that lists the shelf it was on.
#[test]
fn a_shelf_that_moves_reaches_classification_identifier_and_projection() {
    let root = Root::new("shelf-moves");
    root.publish("1.0.0");
    root.edit(
        "version: 2.0.0",
        &[("path: docs/decisions/**", "path: docs/rulings/**")],
    );
    let candidate = root.publish("2.0.0");

    let ran = root.run(&[
        "taxonomy",
        "diff",
        candidate.to_str().expect("utf-8"),
        "--now",
        "2026-08-01",
    ]);
    assert_eq!(ran.code, Some(0), "{ran:?}");
    ran.states_no_contradiction();
    for dimension in ["classification", "identifier", "projection"] {
        assert!(
            ran.dimension(dimension).starts_with("BROKEN"),
            "`{dimension}` cannot go red, so no case above measures it: {ran:?}"
        );
    }
    assert!(
        ran.out
            .contains("docs/decisions/0001-the-warrant-a-person-set.md"),
        "the report names the document that changed kind: {ran:?}"
    );
    assert!(
        ran.out.contains("HW-DR-0001"),
        "and the identifier that stopped resolving: {ran:?}"
    );
    // Every one of the twenty-three breaks reads `now  no instance`: the
    // document resolved to no kind, so every document-grained rule stopped
    // instantiating over it and not one of them failed. Against the tree
    // before this assertion, the word was `BROKEN, N failed / 0 skipped`,
    // which is not an ambiguity about twenty-two documents but a false
    // statement about them. `scaffold.placeholder.unwritten` is the twentieth
    // (HW-OBL-0113), `facet.value.not_of_type` the twenty-first
    // (HW-OBL-0171), `provenance.shape.invalid` the twenty-second
    // (HW-OBL-0030), and `provenance.member.missing` the twenty-third
    // (#2376). `warrant.evidence.absent`, which is neighbourhood-grained, is
    // not among them: this dimension does not list it, and `consequence`
    // below does. Twenty-three rather than the whole list because the two
    // corpus-grained ones, `identifier.claim.missing` and
    // `link.fragment.unresolved`, instantiate over the corpus and not over a
    // document, so neither leaves this dimension when a document leaves. And
    // `surface.local_path.instructed` has no instance over a decision record
    // on either side, because it selects the adopter pages alone (#1051).
    assert_eq!(
        ran.dimension("instance_validity"),
        "BROKEN, 23 no longer measured",
        "no document failed here, so no count of failures may be printed: {ran:?}"
    );
    // The same twenty-three, plus `warrant.evidence.absent` (#2376) and
    // `lifecycle.successor.absent` (#2404), plus the
    // corpus-grained claim rule, which went from
    // `failed: …` to `passed` because the identifier it reported as unclaimed
    // left the index with the document. An improvement, inside a total the
    // line above still calls BROKEN, and it is named rather than counted as a
    // failure.
    assert_eq!(
        ran.dimension("consequence"),
        "BROKEN, 25 no longer measured / 1 now passing",
        "a check that started passing is not a failure: {ran:?}"
    );
    assert!(
        ran.out.contains("this change requires a major version"),
        "{ran:?}"
    );
}
