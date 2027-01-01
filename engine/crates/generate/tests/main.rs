// SPDX-License-Identifier: Apache-2.0
//! The one integration-test executable of this crate.
//!
//! Each file of `tests/` is a module of this root, so cargo links one
//! executable for the crate instead of one for each file. A new test file
//! needs a `mod` line here: without it, cargo never compiles the file, and
//! `tools/engine/build-declaration-fixtures.sh` fails. Run one file with
//! `cargo test -p headwater-generate --test main <file>::`.

mod agent_rules_budget;
mod agent_rules_filter;
mod containment;
mod descriptor_root;
mod differential;
mod distribution_export;
mod engine_architecture_projections;
mod fixtures;
mod identity_required_facets;
mod lifecycle_state_admission;
mod probe_result;
mod pruned;
mod relation_view;
mod role_reading;
mod settled;
mod shelf_index_filter;
mod stored_count;
mod taxonomy_model_emitters;
mod unfilled_root;
mod verb_index;
