// SPDX-License-Identifier: Apache-2.0
//! A shelf path that opens with `{root}`, read by the two readings of the
//! resolver (#2340, HW-DR-0146): a consumer's, which fills the corpus root,
//! and a publisher's, which keeps `{root}` and validates under the deferred
//! root `ROOT`. The CLI target `shelf_root` drives the same form through the
//! binary. This one holds what only a library caller can reach: a `{root}`
//! that reaches the rules unfilled.

use headwater_resolve::{resolve, resolve_corpus, rules, ResolveError, Role, Source};

const BASE: &str = include_str!("../fixtures/validate/a-scheme-that-names-nobody/base.yml");

fn base() -> Source {
    Source::from_text("base.yml", Role::Taxonomy, BASE).expect("the base loads")
}

/// The adopter's overlay: a namespace for every scheme, and `shelves`.
fn adopter(shelves: &str) -> Source {
    let add = match shelves.is_empty() {
        true => String::new(),
        false => format!("add:\n{shelves}"),
    };
    let text = format!(
        "namespace: ACME\noverride:\n  identifier_schemes.answered_with_nothing_id.namespace: OWN\n{add}"
    );
    Source::from_text("overlay.yml", Role::Overlay, &text)
        .expect("the overlay loads")
        .adopter()
}

fn shelf(name: &str, path: &str) -> String {
    format!("  shelves.{name}:\n    path: \"{path}\"\n    homogeneous: true\n    kind: decision\n")
}

fn path_of(taxonomy: &headwater_yaml::Mapping, name: &str) -> String {
    taxonomy
        .get("shelves")
        .and_then(|shelves| shelves.value.as_map())
        .and_then(|shelves| shelves.get(name))
        .and_then(|body| body.value.as_map())
        .and_then(|body| body.get("path"))
        .and_then(|node| node.value.as_scalar())
        .map(|scalar| scalar.text.clone())
        .expect("the shelf has a path")
}

fn texts(errors: &[ResolveError]) -> Vec<String> {
    errors.iter().map(ToString::to_string).collect()
}

/// A declaration of these corpus roots and nothing else.
fn under(list: &[&str]) -> headwater_resolve::Consumer {
    headwater_resolve::Consumer {
        corpus_roots: roots(list),
        ..crate::selection::consumer(&[], None)
    }
}

fn roots(list: &[&str]) -> Vec<String> {
    list.iter().map(|root| (*root).to_string()).collect()
}

/// A consumer's resolve fills `{root}` and records the roots it filled, and
/// the result validates.
#[test]
fn a_consumer_resolve_fills_the_root_and_records_it() {
    let sources = [base(), adopter(&shelf("shared", "{root}/proposals/**"))];
    let resolution = resolve_corpus(&sources, &under(&["./docs/planner/"]))
        .unwrap_or_else(|errors| panic!("it resolves: {:?}", texts(&errors)));
    assert_eq!(
        path_of(&resolution.taxonomy, "shared"),
        "docs/planner/proposals/**"
    );
    assert_eq!(resolution.filled_roots, roots(&["./docs/planner/"]));
    assert_eq!(texts(&resolution.validate()), Vec::<String>::new());

    // A resolution that fills nothing records no roots.
    let plain = resolve_corpus(&[base(), adopter("")], &under(&["docs"]))
        .unwrap_or_else(|errors| panic!("it resolves: {:?}", texts(&errors)));
    assert!(plain.filled_roots.is_empty(), "{:?}", plain.filled_roots);
}

/// Under several roots the resolved path is one path for each root, the
/// result validates, and the namespace fill and the layout are untouched by it.
/// A defect of the declared path is one refusal and not one for each root.
#[test]
fn several_roots_resolve_to_a_list_and_a_defect_is_reported_once() {
    let two = under(&["./docs/a/", "svc/b/docs"]);
    let resolved = |path: &str| {
        resolve_corpus(&[base(), adopter(&shelf("shared", path))], &two)
            .unwrap_or_else(|errors| panic!("it resolves: {:?}", texts(&errors)))
    };
    let good = resolved("{root}/proposals/{namespace_lower}-*.md");
    let shelves = good
        .taxonomy
        .get("shelves")
        .expect("shelves")
        .value
        .as_map();
    let body = shelves
        .and_then(|shelves| shelves.get("shared"))
        .and_then(|body| body.value.as_map())
        .expect("the shelf");
    assert_eq!(
        headwater_resolve::shelf_path::paths(body),
        [
            "docs/a/proposals/acme-*.md",
            "svc/b/docs/proposals/acme-*.md"
        ]
    );
    assert_eq!(good.filled_roots, roots(&["./docs/a/", "svc/b/docs"]));
    assert_eq!(texts(&good.validate()), Vec::<String>::new());

    for (path, why, times) in [
        ("{root}/x/{status}/**", "`mutable`", 1),
        ("{root}/x/{nobody}/**", "`nobody`", 1),
        ("{root}/x/{slug}-*.md", "slug", 1),
        // Three folders up leaves the repository from the first root, and four
        // from both, so this one names a path for each.
        ("{root}/../../../x/**", "`docs/a/../../../x/**`", 1),
        ("{root}/../../../x/**", "`svc/b/docs/../../../x/**`", 0),
        ("{root}/../../../../x/**", "/../../../../x/**`", 2),
    ] {
        let errors = resolved(path).validate();
        let naming = errors
            .iter()
            .filter(|error| error.at == "shelves.shared.path" && error.to_string().contains(why))
            .count();
        let refused = texts(&errors);
        assert_eq!(naming, times, "`{path}`: {refused:?}");
    }
}

/// A `{root}` shelf that also writes the corpus namespace waits for one under
/// several roots as it does under one: the list is read member by member.
#[test]
fn a_listed_path_still_waits_for_a_corpus_namespace() {
    let waits = |path: &str| {
        let text = format!("shelves:\n  shared:\n    path: {path}\n");
        let loaded = headwater_yaml::load(&text).expect("it loads");
        let map = loaded.value.as_map().expect("a mapping");
        headwater_resolve::namespace::awaited(map)
    };
    assert!(waits("[\"a/{namespace}/**\", \"b/{namespace}/**\"]"));
    assert!(!waits("[a/x/**, b/x/**]"));
}

/// The publisher's resolve keeps `{root}`. The consumer's rules refuse it
/// there, because no consumer declaration was read to fill it, and the
/// publisher's rules read it under the deferred root and pass it.
#[test]
fn a_publisher_keeps_the_root_and_validates_it_deferred() {
    let sources = [base(), adopter(&shelf("shared", "{root}/proposals/**"))];
    let resolution =
        resolve(&sources).unwrap_or_else(|errors| panic!("it resolves: {:?}", texts(&errors)));
    assert_eq!(
        path_of(&resolution.taxonomy, "shared"),
        "{root}/proposals/**"
    );
    assert!(resolution.filled_roots.is_empty());
    let refused = resolution.validate();
    assert!(
        refused.len() == 1
            && refused[0].at == "shelves.shared.path"
            && refused[0]
                .to_string()
                .contains("read no corpus declaration"),
        "{:?}",
        texts(&refused)
    );
    let published = texts(&rules::publishable(&resolution.taxonomy));
    assert!(
        published.iter().all(|text| !text.contains("shelves.")),
        "{published:?}"
    );
    // Referential integrity alone, which a publish reads first, does not read
    // `{root}` as a facet named `root`.
    assert_eq!(
        texts(&rules::referential(&resolution.taxonomy)),
        Vec::<String>::new()
    );
}

/// Two `{root}` shelves that tie are refused at publish, under the deferred
/// root. A `{root}` shelf beside a repository-relative one is not, because
/// whether they tie depends on the consumer's root.
#[test]
fn a_tie_between_two_root_shelves_is_found_at_publish() {
    let tied = format!(
        "{}{}",
        shelf("one", "{root}/specs/**"),
        shelf("two", "{root}/specs/**")
    );
    let resolution = resolve(&[base(), adopter(&tied)])
        .unwrap_or_else(|errors| panic!("it resolves: {:?}", texts(&errors)));
    let published = texts(&rules::publishable(&resolution.taxonomy));
    assert!(
        published
            .iter()
            .any(|text| text.contains("determinism") && text.contains("ROOT/specs/**")),
        "{published:?}"
    );

    let apart = format!(
        "{}{}",
        shelf("one", "{root}/specs/**"),
        shelf("two", "docs/specs/**")
    );
    let resolution = resolve(&[base(), adopter(&apart)])
        .unwrap_or_else(|errors| panic!("it resolves: {:?}", texts(&errors)));
    let published = texts(&rules::publishable(&resolution.taxonomy));
    assert!(
        published.iter().all(|text| !text.contains("shelves.")),
        "{published:?}"
    );
}

/// A facet named `root` is refused wherever it is declared, because a shelf
/// path's `{root}` would then read as the corpus root and never as the facet.
/// The publisher's reading refuses it as the consumer's does.
#[test]
fn a_facet_named_root_is_refused_as_the_reserved_placeholder() {
    let facet = "  facets.root:\n    type: string\n    values: [shared]\n    required: false\n    volatility: stable\n    guidance:\n      shared: every team reads it\n";
    let resolution = resolve_corpus(&[base(), adopter(facet)], &under(&["docs"]))
        .unwrap_or_else(|errors| panic!("it resolves: {:?}", texts(&errors)));
    for refused in [
        resolution.validate(),
        rules::publishable(&resolution.taxonomy),
    ] {
        assert!(
            refused.iter().any(|error| error.at == "facets.root"
                && error.to_string().contains("reserved placeholder `{root}`")),
            "{:?}",
            texts(&refused)
        );
    }
}
