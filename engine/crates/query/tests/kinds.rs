// SPDX-License-Identifier: Apache-2.0
//! The draft line of a kind, over the shelves that carry it.

use headwater_query::kinds::{Carrier, Entry};

/// The draft line of the kind `note` on `carriers`, each a shelf and one of
/// its paths.
fn draft(carriers: &[(&str, &str)]) -> Option<String> {
    let carriers = carriers
        .iter()
        .map(|(shelf, path)| Carrier {
            shelf: (*shelf).to_string(),
            path: (*path).to_string(),
            discriminator: None,
        })
        .collect();
    Entry {
        name: "note".to_string(),
        is_a: None,
        purpose: None,
        intent: None,
        answers: Vec::new(),
        carriers,
        facets: Vec::new(),
        sections: Vec::new(),
        write_when: None,
    }
    .draft()
}

/// The line holds `--directory` where one shelf has two paths, and not where
/// two shelves have one path each (#2850).
#[test]
fn the_draft_line_asks_for_a_folder_only_where_one_shelf_has_several_paths() {
    let plain = Some("headwater new note --title \"<title>\"".to_string());
    let asks = Some("headwater new note --title \"<title>\" --directory \"<path>\"".to_string());
    assert_eq!(draft(&[]), None);
    assert_eq!(draft(&[("notes", "a/notes/**")]), plain);
    assert_eq!(
        draft(&[("notes", "a/notes/**"), ("memos", "a/memos/**")]),
        plain
    );
    assert_eq!(
        draft(&[("notes", "a/notes/**"), ("notes", "b/notes/**")]),
        asks
    );
    assert_eq!(
        draft(&[
            ("memos", "a/memos/**"),
            ("notes", "a/notes/**"),
            ("notes", "b/notes/**"),
        ]),
        asks
    );
}
