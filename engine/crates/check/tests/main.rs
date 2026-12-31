// SPDX-License-Identifier: Apache-2.0
//! The one integration-test executable of this crate that every run links.
//!
//! Each file of `tests/` but one is a module of this root, so cargo links one
//! executable for the crate instead of one for each file. A new test file
//! needs a `mod` line here: without it, cargo never compiles the file, and
//! `tools/engine/build-declaration-fixtures.sh` fails. Run one file with
//! `cargo test -p headwater-check --test main <file>::`.
//!
//! `probe_oracle_future_date.rs` has no `mod` line here, and must never get
//! one. It is the hidden test of a probe oracle, and `tools/probe/seal.sh`
//! removes it from every probe workspace, where a `mod` line for it would not
//! compile. `Cargo.toml` declares it as a second target behind the
//! `probe-oracle` feature, and the same suite fails a `mod` line for it.

mod acceptance_criterion_proven;
mod accepted_at_initial;
mod adjudicated_pair;
mod admitted_state;
mod blank_id;
mod cache;
mod check_layer_scope;
mod citation_undeclared;
mod comment_scan_target;
mod conflicting_pair;
mod document_path_target;
mod editions;
mod evidence_absent;
mod evidence_basis;
mod facet_required_when;
mod facet_values;
mod fixtures;
mod governs_body_changed;
mod governs_suspect;
mod identifiers;
mod initial_dependency;
mod linked_identifier;
mod mentioned_identifier;
mod neighbourhood_dedup;
mod observation_read_set;
mod outside_root;
mod overrides_scope;
mod participation_bound;
mod participation_target;
mod placeholder_unwritten;
mod promotion;
mod reciprocity_deferred;
mod renamed_heading;
mod renamed_target;
mod retention;
mod scope_ratchet;
mod scope_unreached;
mod section_required_when;
mod section_title;
mod self_target;
mod state_not_set_by_edge;
mod state_set_after_initial;
mod state_set_twice;
mod successor_absent;
mod terminal_dependency;
mod transition;
mod verification_suspect;
mod voice_unread;
mod warrant_value;
