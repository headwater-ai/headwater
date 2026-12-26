// SPDX-License-Identifier: Apache-2.0
//! The one integration-test executable of this crate.
//!
//! Each file of `tests/` is a module of this root, so cargo links one
//! executable for the crate instead of one for each file. A new test file
//! needs a `mod` line here: without it, cargo never compiles the file, and
//! `tools/engine/build-declaration-fixtures.sh` fails. Run one file with
//! `cargo test -p headwater-resolve --test main <file>::`.

mod assembly;
mod corpus_namespace;
mod distribution_assembly_recipe;
mod distribution_migration_subjects;
mod engine_ranges;
mod facet_narrowing;
mod fixtures;
mod founded;
mod killed_publish;
mod list_owners;
mod location;
mod one_file;
mod publish;
mod relation_view_chain;
mod remove_blame;
mod require_when;
mod requires;
mod section_require_when;
mod selection;
mod setting_shapes;
mod shelf_overridable;
mod shelf_root;
mod site_nav_sections;
mod templates;
mod tool;
mod write_when;
