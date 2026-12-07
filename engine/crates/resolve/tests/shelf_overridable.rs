// SPDX-License-Identifier: Apache-2.0
//! A shelf's `overridable` list names facets, so each name is a reference the
//! resolve reads against the declared facets (HW-DR-0139). A misspelled name
//! is refused at the list that holds it, and not left for the census to read
//! as a facet the path does not bind.

use headwater_resolve::rules::dangling;

fn taxonomy(source: &str) -> headwater_yaml::Mapping {
    headwater_yaml::load(source)
        .expect("it loads")
        .value
        .as_map()
        .expect("a mapping")
        .clone()
}

const FACETS: &str = "facets:\n  context: {type: string, volatility: stable}\n";

#[test]
fn an_overridable_facet_is_read_against_the_declared_facets() {
    let clean = taxonomy(&format!(
        "{FACETS}shelves:\n  open:\n    path: \"docs/open/{{context}}/**\"\n    overridable: [context]\n"
    ));
    assert!(dangling(&clean).is_empty(), "{:?}", dangling(&clean));

    let wrong = taxonomy(&format!(
        "{FACETS}shelves:\n  open:\n    path: docs/open/**\n    overridable: [contxt]\n"
    ));
    let found: Vec<(String, String, String)> = dangling(&wrong)
        .into_iter()
        .map(|d| (d.at, d.what, d.name))
        .collect();
    assert_eq!(
        found,
        vec![(
            "shelves.open.overridable".to_string(),
            "facet".to_string(),
            "contxt".to_string()
        )]
    );
}
