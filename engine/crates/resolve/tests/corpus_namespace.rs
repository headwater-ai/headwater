// SPDX-License-Identifier: Apache-2.0
//! The corpus namespace (#2029): one `namespace:` at the top of the adopter's
//! overlay, copied into every identifier scheme that states none of its own.
//!
//! HW-DR-0025 is the contract: "A published source declares no namespace. The
//! corpus that adopts it declares one in its overlay." The adopter's overlay is
//! the one source that may carry the key, and a scheme's own namespace always
//! wins over it.
//!
//! The base is the validate fixture `a-scheme-that-names-nobody`: `open_id`
//! omits its namespace, as a package does, and `answered_with_nothing_id`
//! writes the empty string, as a consumer answering with nobody does.

use headwater_resolve::render::render;
use headwater_resolve::{resolve, Resolution, ResolveError, Role, Source};

const BASE: &str = include_str!("../fixtures/validate/a-scheme-that-names-nobody/base.yml");

fn base() -> Source {
    Source::from_text("base.yml", Role::Taxonomy, BASE).expect("the base loads")
}

fn overlay(name: &str, text: &str) -> Source {
    Source::from_text(name, Role::Overlay, text).expect("the overlay loads")
}

/// The namespace `identifier_schemes.<scheme>` carries in the resolved
/// taxonomy, if any.
fn namespace_of(resolution: &Resolution, scheme: &str) -> Option<String> {
    resolution
        .taxonomy
        .get("identifier_schemes")
        .and_then(|schemes| schemes.value.as_map())
        .and_then(|schemes| schemes.get(scheme))
        .and_then(|body| body.value.as_map())
        .and_then(|body| body.get("namespace"))
        .and_then(|node| node.value.as_scalar())
        .map(|scalar| scalar.text.clone())
}

fn texts(errors: &[ResolveError]) -> Vec<String> {
    errors.iter().map(ToString::to_string).collect()
}

/// The overlay that answers `answered_with_nothing_id` on its own and leaves
/// `open_id` to the corpus key.
const OWN_AND_CORPUS: &str =
    "namespace: ACME\noverride:\n  identifier_schemes.answered_with_nothing_id.namespace: OWN\n";

/// (a) A scheme's own namespace wins over the corpus key, and a scheme that
/// states none takes the corpus key.
#[test]
fn a_schemes_own_namespace_wins_over_the_corpus_one() {
    let resolution = resolve(&[base(), overlay("overlay.yml", OWN_AND_CORPUS).adopter()])
        .unwrap_or_else(|errors| panic!("it resolves: {:?}", texts(&errors)));
    assert_eq!(
        namespace_of(&resolution, "open_id").as_deref(),
        Some("ACME")
    );
    assert_eq!(
        namespace_of(&resolution, "answered_with_nothing_id").as_deref(),
        Some("OWN")
    );
    assert_eq!(texts(&resolution.validate()), Vec::<String>::new());
    // One `namespace` line per scheme in what the lock renders: a fill that
    // appended a second key beside a scheme's own would read as `OWN` through
    // a lookup and still write two lines.
    let rendered = render(&resolution.taxonomy);
    assert_eq!(rendered.matches("namespace: ").count(), 2, "{rendered}");
}

/// The order mutant of (a): the key written after the operation rather than
/// before it, and the adopter given before a bundle rather than after it,
/// resolve to the same taxonomy.
#[test]
fn the_corpus_namespace_does_not_depend_on_where_it_is_written() {
    let bundle = || {
        overlay(
            "bundle.yml",
            "add:\n  purposes.extra: {intent: say something else}\n",
        )
        .selected_as("extra")
    };
    let after_operation =
        "override:\n  identifier_schemes.answered_with_nothing_id.namespace: OWN\nnamespace: ACME\n";
    let first = resolve(&[
        base(),
        bundle(),
        overlay("overlay.yml", OWN_AND_CORPUS).adopter(),
    ])
    .unwrap_or_else(|errors| panic!("it resolves: {:?}", texts(&errors)));
    let second = resolve(&[
        base(),
        overlay("overlay.yml", after_operation).adopter(),
        bundle(),
    ])
    .unwrap_or_else(|errors| panic!("it resolves: {:?}", texts(&errors)));
    assert_eq!(render(&first.taxonomy), render(&second.taxonomy));
    assert_eq!(namespace_of(&second, "open_id").as_deref(), Some("ACME"));
}

/// A scheme an overlay adds with no namespace is covered too, because the fill
/// runs after the merge.
#[test]
fn a_scheme_an_overlay_adds_takes_the_corpus_namespace() {
    let text = "namespace: ACME\nadd:\n  identifier_schemes.added_id: {pattern: \"{namespace}-ADD-{seq:04d}\", allocation: reconcile-first}\noverride:\n  identifier_schemes.answered_with_nothing_id.namespace: OWN\n";
    let resolution = resolve(&[base(), overlay("overlay.yml", text).adopter()])
        .unwrap_or_else(|errors| panic!("it resolves: {:?}", texts(&errors)));
    assert_eq!(
        namespace_of(&resolution, "added_id").as_deref(),
        Some("ACME")
    );
}

/// (b) An explicit `namespace: ""` on a scheme is the scheme's own value, so
/// the corpus key does not replace it, and it is still refused as naming
/// nobody. The scheme that states none takes the corpus key and is not refused.
#[test]
fn an_explicit_empty_namespace_on_a_scheme_is_still_refused() {
    let resolution = resolve(&[
        base(),
        overlay("overlay.yml", "namespace: ACME\n").adopter(),
    ])
    .unwrap_or_else(|errors| panic!("it resolves: {:?}", texts(&errors)));
    assert_eq!(
        namespace_of(&resolution, "answered_with_nothing_id").as_deref(),
        Some("")
    );
    let refused = texts(&resolution.validate());
    assert_eq!(refused.len(), 1, "{refused:?}");
    assert!(refused[0].contains("which names nobody"), "{refused:?}");
    assert!(!refused[0].contains("carries no namespace"), "{refused:?}");
}

/// (c) HW-DR-0025 as a test against the new key: a bundle that carries the key
/// is refused, and the refusal names the ruling. So is an overlay that is
/// neither a bundle nor the adopter's, and so is an assembly's hub layer,
/// which takes the adopter's order and not its permission (HW-DR-0145).
#[test]
fn a_published_source_that_carries_the_corpus_namespace_is_refused() {
    for source in [
        overlay("bundle.yml", "namespace: ACME\nadd: {}\n").selected_as("named"),
        overlay("glue.yml", "namespace: ACME\nadd: {}\n"),
        overlay("hub.yml", "namespace: ACME\nadd: {}\n").hub(),
    ] {
        let name = source.name.clone();
        let refused = resolve(&[base(), source]).expect_err("a published source is refused");
        let refused = texts(&refused);
        assert_eq!(refused.len(), 1, "{refused:?}");
        assert!(refused[0].contains("HW-DR-0025"), "{name}: {refused:?}");
        assert!(
            refused[0].contains("a published source declares no namespace"),
            "{name}: {refused:?}"
        );
    }
}

/// (d) A corpus key of the empty string is refused at the key, and no scheme
/// inherits it.
#[test]
fn an_empty_corpus_namespace_is_refused() {
    let refused = resolve(&[
        base(),
        overlay("overlay.yml", "namespace: \"\"\n").adopter(),
    ])
    .expect_err("an empty corpus namespace is refused");
    let refused = texts(&refused);
    assert_eq!(refused.len(), 1, "{refused:?}");
    assert!(refused[0].contains("names nobody"), "{refused:?}");
}

/// With no corpus key, nothing changes: the scheme that states none is still
/// refused, and the refusal names the one line that covers every scheme.
#[test]
fn with_no_corpus_namespace_the_refusal_names_the_one_line_remedy() {
    let resolution =
        resolve(&[base()]).unwrap_or_else(|errors| panic!("it resolves: {:?}", texts(&errors)));
    assert_eq!(namespace_of(&resolution, "open_id"), None);
    let refused = texts(&resolution.validate());
    let absent: Vec<&String> = refused
        .iter()
        .filter(|text| text.contains("carries no namespace after resolution"))
        .collect();
    assert_eq!(absent.len(), 1, "{refused:?}");
    assert!(
        absent[0].contains("`namespace: <PREFIX>` once at the top of the overlay"),
        "{refused:?}"
    );
    assert!(
        absent[0].contains("`identifier_schemes.open_id.namespace: <PREFIX>`"),
        "{refused:?}"
    );
}
