// SPDX-License-Identifier: Apache-2.0
//! An incomplete bundle selection is told which bundle would complete it.
//!
//! The library here is synthetic on purpose. Nothing in these cases comes from
//! `headwater/standard`, from `docs/taxonomies/` or from any name this
//! repository ships, so what they measure is the derivation and not the
//! library. The one case that does read this repository's own package is named
//! for it and asserts over bundle names rather than over a version.
//!
//! Every case names its own scratch directory. `Scratch` keys the temporary
//! tree on the process id, `cargo` runs a target's cases as threads of one
//! process, and two cases sharing a name meet each other's `remove_dir_all` as
//! a `NotFound` out of `fs::copy` that reads like a missing fixture.

use headwater_resolve::selection;
use headwater_resolve::Consumer;
use std::path::PathBuf;

struct Scratch(PathBuf);

impl Scratch {
    fn new(case: &str) -> Self {
        let at =
            std::env::temp_dir().join(format!("headwater-selection-{}-{case}", std::process::id()));
        let _ = std::fs::remove_dir_all(&at);
        std::fs::create_dir_all(&at).expect("the scratch tree is made");
        Self(at)
    }

    fn write(&self, relative: &str, text: &str) {
        let at = self.0.join(relative);
        std::fs::create_dir_all(at.parent().expect("the file has a parent"))
            .expect("the parent is made");
        std::fs::write(at, text).expect("the file is written");
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

const PACKAGE: &str = "\
package: acme/fixture
version: 1.0.0
contents:
  taxonomy: taxonomy.yml
  bundles: bundles
  assemblies: assemblies
";

const TAXONOMY: &str = "\
taxonomy: acme/fixture
version: 1.0.0
purposes:
  behavior: {intent: state what the system does}
  record: {intent: state what happened}
kinds:
  governed_document: {abstract: true}
  specification: {is_a: governed_document, purpose: behavior}
  note: {is_a: governed_document, purpose: record}
core:
  requires:
    - purpose: behavior
";

/// Reads `stewardship`, which nothing in the base declares.
const ALPHA: &str = "\
bundle: alpha
extends: acme/fixture@1.0.0
requires: []
add:
  kinds.alpha: {is_a: governed_document, purpose: stewardship}
";

/// Declares `stewardship`. This is the answer every positive case is about.
const BETA: &str = "\
bundle: beta
extends: acme/fixture@1.0.0
requires: []
add:
  purposes.stewardship: {intent: state who tends the corpus}
";

/// Declares nothing `alpha` reads. `gamma` is the discriminator: a message that
/// names it is a message that names any bundle at all rather than the one that
/// helps.
const GAMMA: &str = "\
bundle: gamma
extends: acme/fixture@1.0.0
requires: []
add:
  purposes.custody: {intent: state who holds the record}
  kinds.gamma: {is_a: governed_document, purpose: custody}
";

/// Reads `provenance`, which no bundle in this library declares.
const DELTA: &str = "\
bundle: delta
extends: acme/fixture@1.0.0
requires: []
add:
  kinds.delta: {is_a: governed_document, purpose: provenance}
";

/// Collides with the base, so a resolution that includes it fails for its own
/// reason. A candidate that cannot resolve is not advice.
const EPSILON: &str = "\
bundle: epsilon
extends: acme/fixture@1.0.0
requires: []
add:
  purposes.behavior: {intent: a second declaration of a name the base holds}
";

/// Reads one name `beta` declares and one name `gamma` declares, so no single
/// bundle completes a selection that holds it.
const ETA: &str = "\
bundle: eta
extends: acme/fixture@1.0.0
requires: []
add:
  kinds.eta_one: {is_a: governed_document, purpose: stewardship}
  kinds.eta_two: {is_a: governed_document, purpose: custody}
";

/// Removes a purpose the base declares, which `kinds.note` reads as a bare
/// string and no bundle in the library re-declares. Nothing can be added to
/// complete this.
///
/// The purpose removed is not one `core.requires` names, deliberately: removing
/// that one fails the core requirement inside `resolve` itself, so the refusal
/// under test would never be a dangling name.
const REMOVES: &str = "\
taxonomy: acme/adopter
extends: acme/fixture@1.0.0

remove:
  - purposes.record
";

/// Reads `stewardship` from the adopter's own overlay rather than from a
/// bundle. `beta` still supplies it, and only if the candidate is resolved
/// *before* the overlay rather than after it.
const READS: &str = "\
taxonomy: acme/adopter
extends: acme/fixture@1.0.0

add:
  kinds.house: {is_a: governed_document, purpose: stewardship}
";

fn library(scratch: &Scratch) {
    scratch.write(".headwater/packages/acme-fixture/package.yml", PACKAGE);
    scratch.write(".headwater/packages/acme-fixture/taxonomy.yml", TAXONOMY);
    scratch.write(
        ".headwater/packages/acme-fixture/bundles/alpha/bundle.yml",
        ALPHA,
    );
    scratch.write(
        ".headwater/packages/acme-fixture/bundles/beta/bundle.yml",
        BETA,
    );
    scratch.write(
        ".headwater/packages/acme-fixture/bundles/gamma/bundle.yml",
        GAMMA,
    );
    scratch.write(
        ".headwater/packages/acme-fixture/bundles/delta/bundle.yml",
        DELTA,
    );
    scratch.write(
        ".headwater/packages/acme-fixture/bundles/epsilon/bundle.yml",
        EPSILON,
    );
    scratch.write(
        ".headwater/packages/acme-fixture/bundles/eta/bundle.yml",
        ETA,
    );
}

/// One recipe over the same library, selecting what the caller names.
///
/// The selection is the only thing that varies, so a case that changes it
/// changes nothing else about the fixture.
fn recipe(scratch: &Scratch, bundles: &[&str]) -> PathBuf {
    scratch.write(
        ".headwater/packages/acme-fixture/assemblies/starter/assembly.yml",
        &format!(
            "assembly: starter\npackage: acme/starter\nversion: 2.0.0\nfrom:\n  package: \
             acme/fixture@1.0.0\n  bundles: [{}]\n",
            bundles.join(", ")
        ),
    );
    scratch.0.join(".headwater/packages/acme-fixture")
}

pub(crate) fn consumer(bundles: &[&str], overlay: Option<&str>) -> Consumer {
    Consumer {
        package: "acme/fixture".to_string(),
        version: "1.0.0".to_string(),
        bundles: bundles.iter().map(|name| name.to_string()).collect(),
        digest: None,
        location: None,
        overlay: overlay
            .map(|path| headwater_resolve::declared_overlay::Overlay::File(path.to_string())),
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

/// The refusal a selection takes, as a reader meets it.
fn refusal(scratch: &Scratch, consumer: &Consumer) -> String {
    headwater_resolve::render_errors(&resolved(scratch, consumer).validate())
}

fn resolved(scratch: &Scratch, consumer: &Consumer) -> headwater_resolve::Resolution {
    let sources = headwater_resolve::package::sources(&scratch.0, consumer)
        .expect("the declared selection resolves its sources");
    headwater_resolve::resolve(&sources).expect("the declared selection resolves")
}

#[test]
fn a_selection_that_omits_a_bundle_another_bundle_needs_is_told_which_bundle_to_add() {
    let scratch = Scratch::new("omits");
    library(&scratch);
    let consumer = consumer(&["alpha"], None);

    let refused = refusal(&scratch, &consumer);
    assert!(
        refused.contains("reads `stewardship`, and no purpose of that name is declared"),
        "the case reproduces the refusal it is about: {refused}"
    );

    let advice = selection::advice(&scratch.0, &consumer).expect("a bundle in the library helps");
    assert_eq!(advice.dangling, 1);
    assert_eq!(advice.bundles.len(), 1, "one bundle helps, not two");
    assert_eq!(advice.bundles[0].bundle, "beta");
    assert_eq!(advice.bundles[0].names, vec!["stewardship".to_string()]);

    let text = advice.render();
    assert!(
        text.contains("beta"),
        "the message names the bundle: {text}"
    );
    assert!(
        !text.contains("gamma"),
        "the message names no bundle that does not help: {text}"
    );
    assert!(
        !text.contains("epsilon"),
        "the message names no bundle that does not resolve: {text}"
    );
    assert!(
        text.contains("stewardship"),
        "the message is about the dangling name: {text}"
    );
    assert!(
        text.contains("1 of the 1"),
        "the message counts what the bundle supplies: {text}"
    );
    assert!(
        text.contains("acme/fixture"),
        "the message names the package: {text}"
    );
    assert!(
        text.contains(".headwater/taxonomy.yml"),
        "the message names the file to edit: {text}"
    );
}

#[test]
fn a_candidate_that_does_not_resolve_is_skipped_and_the_refusal_is_unchanged() {
    let scratch = Scratch::new("skipped");
    library(&scratch);
    let consumer = consumer(&["alpha"], None);

    // `epsilon` collides with the base. The advice path resolves it as a
    // candidate and must drop what that resolution returns rather than let it
    // reach the reader in place of the refusal the reader asked about.
    let before = refusal(&scratch, &consumer);
    let advice = selection::advice(&scratch.0, &consumer).expect("a bundle in the library helps");
    let after = refusal(&scratch, &consumer);

    assert_eq!(before, after, "the advice path leaves the refusal alone");
    assert!(
        !before.contains("epsilon"),
        "the refusal is the one under test"
    );
    assert!(!advice.render().contains("collides"));
    assert_eq!(advice.bundles.len(), 1);
    assert_eq!(advice.bundles[0].bundle, "beta");
}

#[test]
fn a_selection_no_bundle_in_the_library_can_complete_names_no_bundle() {
    let scratch = Scratch::new("nobundle");
    library(&scratch);
    let consumer = consumer(&["delta"], None);

    let before = refusal(&scratch, &consumer);
    assert!(
        before.contains("reads `provenance`, and no purpose of that name is declared"),
        "the case reproduces a dangling-name refusal: {before}"
    );

    assert_eq!(
        selection::advice(&scratch.0, &consumer),
        None,
        "no bundle declares `provenance`, so the message names none"
    );

    let after = refusal(&scratch, &consumer);
    assert_eq!(before, after, "the refusal is unchanged");
}

#[test]
fn a_purpose_the_consumers_own_overlay_removed_names_no_bundle() {
    let scratch = Scratch::new("removes");
    library(&scratch);
    scratch.write("adopter.yml", REMOVES);
    let consumer = consumer(&[], Some("adopter.yml"));

    // The refusal stands at the `remove` that orphaned the name (HW-OBL-0032).
    let before = refusal(&scratch, &consumer);
    assert!(
        before.contains(
            "adopter.yml `remove.purposes.record` (5:5): referential integrity: removing \
             `purposes.record` leaves `kinds.note.purpose` reading `record`, and no purpose of \
             that name is declared"
        ),
        "the case reproduces the refusal it is about: {before}"
    );

    assert_eq!(
        selection::advice(&scratch.0, &consumer),
        None,
        "no bundle re-declares what the overlay removed, so the message names none"
    );

    let after = refusal(&scratch, &consumer);
    assert_eq!(before, after, "the refusal is unchanged");
}

#[test]
fn a_name_the_consumers_own_overlay_reads_is_told_which_bundle_declares_it() {
    let scratch = Scratch::new("reads");
    library(&scratch);
    scratch.write("adopter.yml", READS);
    let consumer = consumer(&[], Some("adopter.yml"));

    // The candidate is resolved between the selected bundles and the overlay,
    // which is the order `package::selected` fixes for a real selection. A
    // candidate resolved after the overlay would answer a question no consumer
    // can ask.
    let advice = selection::advice(&scratch.0, &consumer).expect("a bundle in the library helps");
    assert_eq!(advice.bundles.len(), 1);
    assert_eq!(advice.bundles[0].bundle, "beta");
    assert_eq!(advice.bundles[0].names, vec!["stewardship".to_string()]);
}

#[test]
fn no_bundle_that_supplies_part_of_what_is_missing_is_presented_as_sufficient() {
    let scratch = Scratch::new("part");
    library(&scratch);
    let consumer = consumer(&["eta"], None);

    let advice = selection::advice(&scratch.0, &consumer).expect("two bundles in the library help");
    assert_eq!(advice.dangling, 2);
    assert_eq!(advice.supplied, 2);
    assert_eq!(advice.bundles.len(), 2, "no one bundle completes this");
    assert_eq!(advice.bundles[0].bundle, "beta");
    assert_eq!(advice.bundles[0].names, vec!["stewardship".to_string()]);
    assert_eq!(advice.bundles[1].bundle, "gamma");
    assert_eq!(advice.bundles[1].names, vec!["custody".to_string()]);

    let text = advice.render();
    assert!(
        text.contains("Bundles `acme/fixture` ships that this repository did not select declare 2"),
        "the message is plural and counts the union: {text}"
    );
    assert!(
        text.contains("`beta` declares 1 of the 2: `stewardship`"),
        "each bundle is named with what it alone supplies: {text}"
    );
    assert!(
        text.contains("`gamma` declares 1 of the 2: `custody`"),
        "each bundle is named with what it alone supplies: {text}"
    );
}

#[test]
fn a_selection_that_resolves_is_told_nothing() {
    let scratch = Scratch::new("complete");
    library(&scratch);
    let consumer = consumer(&["alpha", "beta"], None);

    let taxonomy = resolved(&scratch, &consumer).taxonomy;
    assert!(
        headwater_resolve::rules::dangling(&taxonomy).is_empty(),
        "the selection leaves no name dangling"
    );
    assert_eq!(selection::advice(&scratch.0, &consumer), None);
}

/// The corroboration, over this repository's own package.
///
/// It pins bundle names and the dangling names they supply, never a version:
/// the version moves and the closure does not. `find_version` is what keeps the
/// consumer's pin honest without this file carrying a copy of it.
#[test]
fn the_shipped_triple_is_told_to_add_evidence_and_obligation() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..");
    let Some(version) = headwater_resolve::package::find_version(&root, "headwater/standard")
    else {
        return;
    };

    let mut consumer = consumer(&["design-spec", "decision-record", "standards-spec"], None);
    consumer.package = "headwater/standard".to_string();
    consumer.version = version;

    let advice = selection::advice(&root, &consumer)
        .expect("the shipped triple is an incomplete selection, and a shipped bundle completes it");
    let text = advice.render();
    assert!(
        text.contains("evidence-and-obligation"),
        "the message names the bundle that declares the dangling names: {text}"
    );
    assert!(
        !text.contains("brd-prd"),
        "the message names no bundle that does not help: {text}"
    );
    assert!(
        !text.contains("diataxis"),
        "the message names no bundle that does not help: {text}"
    );
}

/// A recipe whose selection is incomplete is told the same thing a consumer is,
/// and sent to its own file.
///
/// The publisher's half of the same derivation. Until
/// [#582](https://github.com/headwater-ai/headwater/issues/582) a publisher
/// never reached a refusal at all — the publish exited 0 and the adopter met it
/// — so nothing under a refusal was the right amount of advice. Now the publish
/// refuses, and this is what the publisher reads.
///
/// **The last line is the assertion.** The names, the counts and the bundle are
/// the consumer's own and are already pinned above. What is new is that the
/// remedy names the file and the key the publisher edits. A message that told a
/// publisher to add a bundle to `.headwater/taxonomy.yml` would be advice
/// nobody can take: a publisher has no such declaration, and the selection they
/// wrote is in the recipe.
#[test]
fn a_recipe_that_omits_a_bundle_another_bundle_needs_names_the_key_a_publisher_edits() {
    let scratch = Scratch::new("recipe-omits");
    library(&scratch);
    let directory = recipe(&scratch, &["alpha"]);

    let advice = selection::for_recipe(&scratch.0, &directory, "starter")
        .expect("a bundle in the library helps");
    assert_eq!(advice.dangling, 1);
    assert_eq!(advice.bundles.len(), 1, "one bundle helps, not two");
    assert_eq!(advice.bundles[0].bundle, "beta");

    let text = advice.render();
    assert!(
        text.contains(
            "`from.bundles:` in .headwater/packages/acme-fixture/assemblies/starter/assembly.yml"
        ),
        "the remedy names the recipe file and its key: {text}"
    );
    assert!(
        !text.contains(".headwater/taxonomy.yml"),
        "a publisher is sent to a consumer declaration they do not have: {text}"
    );
    assert!(
        text.contains("ships that this recipe did not select"),
        "the subject is the recipe rather than a repository: {text}"
    );
    // `epsilon` collides with the base, so a trial that adds it does not
    // resolve. A publisher's library meets this more often than a consumer's,
    // because a publisher ships every bundle it has rather than the ones that
    // work together.
    assert!(
        !text.contains("epsilon"),
        "the message names a bundle that does not resolve: {text}"
    );
    assert!(
        !text.contains("gamma"),
        "the message names a bundle that does not help: {text}"
    );
}

/// A recipe whose selection is complete is told nothing.
///
/// The negative. `for_recipe` returning `Some` over a sound recipe would put a
/// paragraph of guidance under every publish that refused for any other reason.
#[test]
fn a_recipe_whose_selection_resolves_is_told_nothing() {
    let scratch = Scratch::new("recipe-complete");
    library(&scratch);
    let directory = recipe(&scratch, &["alpha", "beta"]);

    assert_eq!(
        selection::for_recipe(&scratch.0, &directory, "starter"),
        None
    );
}

/// A recipe name that is not a directory under `contents.assemblies` prints
/// nothing rather than a second refusal.
///
/// Every caller of this reaches it already holding the refusal it is guidance
/// under. A `None` here is the contract: the reader has been told what went
/// wrong, and being told a second time that the same file could not be read is
/// noise rather than help.
#[test]
fn a_recipe_that_does_not_read_is_told_nothing() {
    let scratch = Scratch::new("recipe-absent");
    library(&scratch);
    let directory = recipe(&scratch, &["alpha"]);

    assert_eq!(
        selection::for_recipe(&scratch.0, &directory, "absent"),
        None
    );
}

/// Overrides a value `alpha` adds and removes the purpose `beta` adds. The
/// override is what leaves `stewardship` unread, so the remove leaves no name
/// dangling.
const CHANGES_BUNDLES: &str = "\
taxonomy: acme/adopter
extends: acme/fixture@1.0.0

override:
  kinds.alpha.purpose: record
remove:
  - purposes.stewardship
";

/// The owner ruled on 2026-11-22 (#2022) that an adopter's overlay is ordered
/// after every bundle it selects, so it may `override` and `remove` what those
/// bundles add. `package::sources` is where a consumer's overlay is marked as
/// the adopter's, so this case reads the selection the way `headwater` does
/// and not through a fixture that marks the source itself.
#[test]
fn a_consumers_overlay_overrides_and_removes_what_its_selected_bundles_add() {
    let scratch = Scratch::new("adopter-changes-bundles");
    library(&scratch);
    scratch.write("adopter.yml", CHANGES_BUNDLES);
    let consumer = consumer(&["alpha", "beta"], Some("adopter.yml"));

    let taxonomy = resolved(&scratch, &consumer).taxonomy;
    let section = |name: &str| {
        taxonomy
            .get(name)
            .and_then(|node| node.value.as_map())
            .unwrap_or_else(|| panic!("the taxonomy declares {name}"))
            .clone()
    };
    let purpose = section("kinds")
        .get("alpha")
        .and_then(|node| node.value.as_map())
        .and_then(|kind| kind.get("purpose"))
        .and_then(|node| node.value.as_scalar())
        .map(|scalar| scalar.text.clone());
    assert_eq!(purpose.as_deref(), Some("record"));
    assert!(section("purposes").get("stewardship").is_none());
}

/// Declares a purpose that no bundle in the library serves, from the adopter's
/// own overlay. No bundle can be added to serve it.
const DECLARES: &str = "\
taxonomy: acme/adopter
extends: acme/fixture@1.0.0

add:
  purposes.oversight: {intent: state who reviews the corpus}
";

/// A selection that leaves no name dangling and leaves a purpose unserved is
/// told which bundle serves it (#2381).
///
/// `[beta]` declares `purposes.stewardship`, and only `alpha` and `eta` have a
/// kind that serves it. Nothing dangles, so the referential-integrity advice
/// has nothing to say, and before #2381 the reader got the refusal alone.
///
/// `eta` is named on purpose: it serves the purpose and its second kind reads
/// `custody`, which the selection does not declare. That is the limit
/// [`selection::advice`] documents, and it applies here as it does to names.
#[test]
fn a_purpose_no_selected_kind_serves_is_told_which_bundle_serves_it() {
    let scratch = Scratch::new("unserved");
    library(&scratch);
    let consumer = consumer(&["beta"], None);

    let before = refusal(&scratch, &consumer);
    assert!(
        before.contains(
            "`purposes.stewardship`: purpose completeness: is declared and no concrete kind \
             serves it, so no document can answer it"
        ),
        "the case reproduces the refusal it is about: {before}"
    );

    let advice =
        selection::advice(&scratch.0, &consumer).expect("a bundle in the library serves it");
    assert_eq!(advice.dangling, 1);
    assert_eq!(advice.supplied, 1);
    let named: Vec<&str> = advice
        .bundles
        .iter()
        .map(|one| one.bundle.as_str())
        .collect();
    assert_eq!(
        named,
        vec!["alpha", "eta"],
        "in the order the package ships them"
    );
    for one in &advice.bundles {
        assert_eq!(one.names, vec!["stewardship".to_string()]);
    }

    let text = advice.render();
    assert_eq!(
        text,
        "this bundle selection is incomplete. No kind serves one purpose that the findings \
         above name. Bundles `acme/fixture` ships that this repository did not select serve 1 \
         of them:\n  `alpha` serves 1 of the 1: `stewardship`\n  `eta` serves 1 of the 1: \
         `stewardship`\nOne of these is enough. Add it to `bundles:` in \
         .headwater/taxonomy.yml, for example:\n  bundles: [beta, alpha]\n",
        "the whole message, byte for byte"
    );
    for absent in ["gamma", "delta", "epsilon"] {
        assert!(
            !text.contains(absent),
            "the message names no bundle that does not serve it (`{absent}`): {text}"
        );
    }

    let after = refusal(&scratch, &consumer);
    assert_eq!(before, after, "the refusal is unchanged");
}

/// A purpose only the consumer's own overlay declares names no bundle, because
/// no bundle can serve it.
#[test]
fn a_purpose_only_the_overlay_declares_names_no_bundle() {
    let scratch = Scratch::new("overlay-purpose");
    library(&scratch);
    scratch.write("adopter.yml", DECLARES);
    let consumer = consumer(&["alpha", "beta"], Some("adopter.yml"));

    let before = refusal(&scratch, &consumer);
    assert!(
        before.contains("`purposes.oversight`: purpose completeness"),
        "the case reproduces the refusal it is about: {before}"
    );
    assert_eq!(selection::advice(&scratch.0, &consumer), None);
}

/// A selection that leaves a name dangling and a purpose unserved is told about
/// the dangling name alone.
///
/// The bundle that supplies a missing name can change which purposes are
/// served, so advice about purposes is true only once nothing dangles.
#[test]
fn a_dangling_name_is_answered_before_an_unserved_purpose() {
    let scratch = Scratch::new("dangling-first");
    library(&scratch);
    scratch.write("adopter.yml", DECLARES);
    // `alpha` reads `stewardship`, which nothing selected declares, and the
    // overlay declares `oversight`, which nothing serves.
    let consumer = consumer(&["alpha"], Some("adopter.yml"));

    let before = refusal(&scratch, &consumer);
    assert!(before.contains("reads `stewardship`"), "{before}");
    assert!(
        before.contains("`purposes.oversight`: purpose completeness"),
        "{before}"
    );

    let advice = selection::advice(&scratch.0, &consumer).expect("a bundle supplies the name");
    let named: Vec<&str> = advice
        .bundles
        .iter()
        .map(|one| one.bundle.as_str())
        .collect();
    assert_eq!(named, vec!["beta"]);
    let text = advice.render();
    assert!(
        text.contains("The findings above read one name that nothing declares"),
        "the dangling message, in its own words: {text}"
    );
    assert!(!text.contains("No kind serves"), "{text}");
    assert!(!text.contains("oversight"), "{text}");
}

/// A recipe whose selection leaves a purpose unserved is sent to its own file,
/// with the line to write.
#[test]
fn a_recipe_that_leaves_a_purpose_unserved_names_the_key_a_publisher_edits() {
    let scratch = Scratch::new("recipe-unserved");
    library(&scratch);
    let directory = recipe(&scratch, &["beta"]);

    let advice = selection::for_recipe(&scratch.0, &directory, "starter")
        .expect("a bundle in the library serves it");
    let text = advice.render();
    assert!(
        text.contains(
            "One of these is enough. Add it to `from.bundles:` in \
             .headwater/packages/acme-fixture/assemblies/starter/assembly.yml, for example:\n  \
             bundles: [beta, alpha]\n"
        ),
        "the remedy names the recipe file, its key and the line: {text}"
    );
    assert!(
        text.contains("ships that this recipe did not select"),
        "{text}"
    );
}

/// The decisive case, over this repository's own package (#2381).
///
/// `[evidence-and-obligation, requirement-verification]` declares
/// `purposes.obligation` and selects no kind that serves it. `decision-record`
/// serves it with `obligation_record` and `design-spec` with `review_prompt`.
/// The second half is what makes the advice true and not only present: each
/// bundle named is added, and the selection then resolves with no refusal.
#[test]
fn the_shipped_pair_is_told_which_bundles_serve_obligation() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..");
    let Some(version) = headwater_resolve::package::find_version(&root, "headwater/standard")
    else {
        return;
    };
    let selected = ["evidence-and-obligation", "requirement-verification"];
    let mut consumer = consumer(&selected, None);
    consumer.package = "headwater/standard".to_string();
    consumer.version = version;

    let advice = selection::advice(&root, &consumer)
        .expect("the shipped pair leaves `obligation` unserved, and a shipped bundle serves it");
    let named: Vec<String> = advice
        .bundles
        .iter()
        .map(|one| one.bundle.clone())
        .collect();
    assert_eq!(
        named,
        vec!["decision-record".to_string(), "design-spec".to_string()],
        "the two bundles that serve `obligation`, and no other"
    );
    for one in &advice.bundles {
        assert_eq!(one.names, vec!["obligation".to_string()]);
    }

    for bundle in &named {
        let mut completed = consumer.clone();
        completed.bundles.push(bundle.clone());
        let sources = headwater_resolve::package::sources(&root, &completed)
            .expect("the completed selection resolves its sources");
        let errors = headwater_resolve::resolve(&sources)
            .expect("the completed selection resolves")
            .validate();
        // The one refusal left is identifier integrity, which every selection
        // of this package meets with no overlay: a package leaves the namespace
        // to the adopting corpus. It is filtered by its rule, so a refusal of
        // any other rule still fails here.
        let left = headwater_resolve::render_errors(&errors);
        let other: Vec<&str> = left
            .lines()
            .filter(|line| !line.contains("identifier integrity: carries no namespace"))
            .collect();
        assert!(
            other.is_empty(),
            "adding `{bundle}` completes the selection: {}",
            other.join("\n")
        );
    }
}

/// Declares `custody`, as `gamma` does, so the two collide and a trial that
/// adds `gamma` beside it does not resolve. Written only by the cases that
/// use it, so the shared library's other cases do not see it.
const THETA: &str = "\
bundle: theta
extends: acme/fixture@1.0.0
requires: []
add:
  purposes.custody: {intent: state who holds the record}
";

/// Removes the base purpose `archive`, so a trial that adds it leaves no
/// unserved `archive` behind, and serves nothing. A bundle may not remove what
/// another bundle adds, because the two do not commute, so the purpose it
/// removes is one the base declares.
const ZETA: &str = "\
bundle: zeta
extends: acme/fixture@1.0.0
requires: []
remove:
  - purposes.archive
";

/// The base with one more purpose, `archive`, that no kind serves.
const ARCHIVE_BASE: &str = "\
taxonomy: acme/fixture
version: 1.0.0
purposes:
  behavior: {intent: state what the system does}
  record: {intent: state what happened}
  archive: {intent: keep what is retired}
kinds:
  governed_document: {abstract: true}
  specification: {is_a: governed_document, purpose: behavior}
  note: {is_a: governed_document, purpose: record}
core:
  requires:
    - purpose: behavior
";

/// An abstract kind that declares `stewardship`. No document is of an abstract
/// kind, so it serves nothing.
const IOTA: &str = "\
bundle: iota
extends: acme/fixture@1.0.0
requires: []
add:
  kinds.iota: {is_a: governed_document, abstract: true, purpose: stewardship}
";

/// One bundle serves every unserved purpose and another serves part of them,
/// so only the first is offered as enough.
#[test]
fn only_a_bundle_that_serves_every_unserved_purpose_is_offered_as_enough() {
    let scratch = Scratch::new("enough");
    library(&scratch);
    scratch.write(
        ".headwater/packages/acme-fixture/bundles/theta/bundle.yml",
        THETA,
    );
    let consumer = consumer(&["beta", "theta"], None);

    let advice =
        selection::advice(&scratch.0, &consumer).expect("bundles in the library serve them");
    assert_eq!(advice.dangling, 2);
    let named: Vec<(&str, Vec<String>)> = advice
        .bundles
        .iter()
        .map(|one| (one.bundle.as_str(), one.names.clone()))
        .collect();
    assert_eq!(
        named,
        vec![
            ("alpha", vec!["stewardship".to_string()]),
            (
                "eta",
                vec!["custody".to_string(), "stewardship".to_string()]
            ),
        ],
        "`gamma` collides with `theta`. The purposes are in the order the refusal reports \
         them"
    );
    let text = advice.render();
    assert!(
        text.ends_with(
            "`eta` alone is enough. Add it to `bundles:` in .headwater/taxonomy.yml, for \
             example:\n  bundles: [beta, theta, eta]\n"
        ),
        "the bundle that serves all of them is the one offered: {text}"
    );
    assert!(
        text.contains("`alpha` serves 1 of the 2: `stewardship`"),
        "{text}"
    );
}

/// The last line in the two shapes no library case reaches: one candidate that
/// serves every purpose, and no candidate that serves every purpose.
#[test]
fn the_purpose_message_offers_a_line_only_where_one_bundle_is_enough() {
    let one = |bundle: &str, names: &[&str]| selection::Supplies {
        bundle: bundle.to_string(),
        names: names.iter().map(|name| name.to_string()).collect(),
    };
    let mut advice = selection::Advice {
        package: "acme/fixture".to_string(),
        missing: selection::Missing::Purposes,
        dangling: 2,
        supplied: 2,
        bundles: vec![one("alpha", &["stewardship", "custody"])],
        selection: selection::Selection::Corpus,
        selected: vec!["beta".to_string()],
    };
    let text = advice.render();
    assert!(
        text.contains(
            "A bundle `acme/fixture` ships that this repository did not select serves 2 of them:"
        ),
        "{text}"
    );
    assert!(
        text.ends_with(
            "\nAdd it to `bundles:` in .headwater/taxonomy.yml, for example:\n  bundles: [beta, \
             alpha]\n"
        ),
        "one candidate is not told it is one of several: {text}"
    );

    advice.bundles = vec![one("alpha", &["stewardship"]), one("gamma", &["custody"])];
    let text = advice.render();
    assert!(
        text.ends_with("Add what you need to `bundles:` in .headwater/taxonomy.yml\n"),
        "no bundle is offered as enough when none is: {text}"
    );
    assert!(!text.contains("for example"), "{text}");
}

/// A bundle that removes an unserved purpose does not serve it, so it is never
/// named.
///
/// The trial that adds `zeta` leaves no unserved `archive`, because it leaves
/// no `archive` at all. A purpose counts as served only where the trial still
/// declares it.
#[test]
fn a_bundle_that_removes_an_unserved_purpose_is_not_offered_as_serving_it() {
    let scratch = Scratch::new("removes-purpose");
    library(&scratch);
    scratch.write(
        ".headwater/packages/acme-fixture/taxonomy.yml",
        ARCHIVE_BASE,
    );
    scratch.write(
        ".headwater/packages/acme-fixture/bundles/zeta/bundle.yml",
        ZETA,
    );
    let consumer = consumer(&["alpha", "beta"], None);

    let before = refusal(&scratch, &consumer);
    assert!(
        before.contains("`purposes.archive`: purpose completeness"),
        "the case reproduces the refusal it is about: {before}"
    );
    assert_eq!(selection::advice(&scratch.0, &consumer), None);
}

/// An abstract kind that declares the purpose does not serve it, so the bundle
/// that adds one is not named. This is the reading purpose completeness makes,
/// and the advice reads the same traversal.
#[test]
fn a_bundle_whose_kind_is_abstract_is_not_offered_as_serving_a_purpose() {
    let scratch = Scratch::new("abstract-serves");
    library(&scratch);
    scratch.write(
        ".headwater/packages/acme-fixture/bundles/iota/bundle.yml",
        IOTA,
    );
    let consumer = consumer(&["beta"], None);

    let advice = selection::advice(&scratch.0, &consumer).expect("a bundle serves it");
    let named: Vec<&str> = advice
        .bundles
        .iter()
        .map(|one| one.bundle.as_str())
        .collect();
    assert_eq!(named, vec!["alpha", "eta"], "`iota` is not named");
}
