// SPDX-License-Identifier: Apache-2.0
//! The one integration-test executable of this crate that every run links.
//!
//! Each file of `tests/` but nine is a module of this root, so cargo links one
//! executable for the crate instead of one for each file. A new test file
//! needs a `mod` line here: without it, cargo never compiles the file, and
//! `tools/engine/build-declaration-fixtures.sh` fails. Run one file with
//! `cargo test -p headwater-cli --test main <file>::`.
//!
//! `common` and `relocations` are declared here once. A test file takes them
//! with `use crate::common;` and `use crate::relocations;`, because a `mod`
//! line in a module of this root would look for the file under
//! `tests/<file>/`. `common` declares `hooked` once, and the four files that
//! run the shipped hooks take it with `use crate::common::hooked;`. Each of
//! them loaded `common/hooked.rs` with `#[path]` when it was a root of its
//! own, and clippy denies one file that is loaded as two modules.
//!
//! Every case of the crate is therefore a thread of one process. A scratch
//! directory that two files could name is a directory one case removes while
//! another reads it, so `common::Root` counts its calls into the name, and
//! `scratch_sweep.rs` holds that.
//!
//! Ten files have no `mod` line here, and must never get one.
//!
//! The eight `probe_oracle_r2_*.rs` and `probe_oracle_r3_*.rs` files are the
//! hidden tests of probe oracles. `tools/probe/seal.sh` removes each of them
//! from every probe workspace, where a `mod` line for it would not compile.
//! `Cargo.toml` declares each as a target of its own behind the
//! `probe-oracle` feature, and the same suite fails a `mod` line for one.
//!
//! `no_fetch.rs` is compiled only without the `fetch` feature, and it is the
//! one file that is. As a module of this root, the command that runs it would
//! compile every test of the crate a second time, for a build that no other
//! case reads. It is a target of its own with no feature, and CI runs it with
//! `--no-default-features --test no_fetch`.
//!
//! `build_label.rs` is a target of its own for the same reason. CI runs it a
//! second time with `HEADWATER_BUILD_LABEL` set, which builds the engine again.

mod common;
mod relocations;

mod accepted_at_initial;
mod adoption;
mod agent_rules;
mod argument_not_shown;
mod backward_freshness;
mod baseline_stamp;
mod blank_facet;
mod blank_target;
mod blocking_posture;
mod bound_facet;
mod british_spelling;
mod bundle_rewrite;
mod cache_key;
mod cache_link_target;
mod carried_facet;
mod citation_fix;
mod classify;
mod comment_header;
mod completions;
mod conformance_lock;
mod consumer_surface;
mod corpora;
mod corpus_roots;
mod declared_namespace;
mod default_agent_rules;
mod default_kind;
mod default_language;
mod delivered_rule;
mod descriptor_committed;
mod diff;
mod discriminator_unresolved;
mod document_path_symlink;
mod document_untyped;
mod engine_architecture_cli_rules;
mod engine_architecture_inbound_links;
mod engine_architecture_overview;
mod engine_requirement;
mod entry_unread;
mod evidence_required;
mod exempt_check;
mod explain_code_path;
mod export;
mod facet_type;
mod first_run;
mod fix_moved;
mod fixed_name_shelf;
mod footnotes;
mod foreign_id;
mod former_identifier;
mod freshness;
mod front_matter_missing;
mod gate_expiries;
mod gate_paths;
mod generate_unreadable;
mod generated_unclaimed;
mod governed_paths;
mod governed_pipe;
mod governs_consumer;
mod governs_leading_wildcard;
mod governs_region;
mod governs_root;
mod hand_written_id;
mod harness_projection;
mod harvest;
mod harvest_live;
mod harvest_schemes;
mod heading_id;
mod help;
mod hook_verb;
mod hostile_names;
mod hub_layer;
mod hub_recipe;
mod ignored_folders;
mod import_pin;
mod infer_proposal;
mod init;
mod init_harness;
mod init_harness_for;
mod init_harness_plugin;
mod init_harness_retired;
mod init_hooks;
mod init_ignore;
mod interface_contract;
mod interface_files;
mod interface_options;
mod json;
mod layout_held;
mod line_endings;
mod linear_scale;
mod link_population;
mod link_sites;
mod lock_stale;
mod mechanism_upgrade;
mod merge_driver;
mod merge_provocation;
mod migration;
mod network_boundary;
mod new_agent_edge;
mod new_conditional_section;
mod new_drafted_by;
mod new_into_a_folder;
mod new_reads_claims_on_refs;
mod new_symmetric_far_half;
mod new_withdraws_its_claim;
mod observe;
mod operations_bundle;
mod overlay_block;
mod overlay_shelf_index;
mod overrides_scope_fix;
mod placeholder_unwritten;
mod platform_spelling;
mod printed;
mod probe_compare;
mod probe_facets;
mod probe_runs_outside_corpus;
mod process_shelves;
mod provenance_shape;
mod publish;
mod publish_order;
mod reciprocity_self_edge;
mod relation_outside_block;
mod relation_view;
mod releases;
mod repository_root;
mod requirement_bundle;
mod root_facet;
mod route;
mod saturation;
mod schemeless_kind;
mod scope;
mod scope_ratchet;
mod scope_unmatched;
mod scope_unreached;
mod scratch_guards;
mod scratch_sweep;
mod second_package;
mod shared_taxonomy;
mod shelf_region;
mod shelf_root;
mod shelf_unread;
mod shipped_terms;
mod show;
mod sibling_backlinks;
mod site;
mod spellings;
mod split;
mod standard_controls;
mod stray_generated;
mod subsystem_map;
mod superseded_at_draft;
mod superseded_left_current;
mod superseded_names_no_successor;
mod survey;
mod sweep;
mod taxonomy_graph;
mod taxonomy_kinds;
mod unnumbered_series;
mod unread_key;
mod unwritable;
mod validate;
mod vendor_fetch;
mod verbs;
mod warnings_ratchet;
mod warrant_value;
mod web_address;
mod white_space_suspect;
mod width;
mod wiring;
mod yaml_depth;
