// SPDX-License-Identifier: Apache-2.0
//! The names a heading answers to, held from outside the crate: the cases a
//! verifier found that the unit table of `sections.rs` left open (#2535).
//!
//! Each case is a heading, the section a contract requires, and whether the
//! heading satisfies it.

use headwater_check::sections::absent_from_source;

fn satisfies(heading: &str, required: &str) -> bool {
    absent_from_source(&format!("{heading}\n"), &[required.to_string()]).is_empty()
}

/// A heading with a comment in front of its explicit id still answers to its
/// text without the marker, which keeps the comment. Neither the whole text
/// nor the title is that name, so only the explicit id's own text holds it,
/// for a contract that `headwater infer` wrote before the title was read.
#[test]
fn a_heading_answers_to_its_text_without_the_marker_with_the_comment_kept() {
    assert!(satisfies(
        "## Setup <!-- note --> {#x}",
        "Setup <!-- note -->"
    ));
}

/// A run of white space is one space, whatever the white space is: a tab in
/// a heading compares as the space a contract writes.
#[test]
fn a_tab_in_a_heading_compares_as_one_space() {
    assert!(satisfies("## Release\tnotes", "Release notes"));
    assert!(!satisfies("## Release\tnotes", "Releasenotes"));
}
