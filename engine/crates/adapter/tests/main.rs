// SPDX-License-Identifier: Apache-2.0
//! The one integration-test executable of this crate.
//!
//! Each file of `tests/` is a module of this root, so cargo links one
//! executable for the crate instead of one for each file. A new test file
//! needs a `mod` line here: without it, cargo never compiles the file, and
//! `tools/engine/build-declaration-fixtures.sh` fails. Run one file with
//! `cargo test -p headwater-adapter --test main <file>::`.

mod checks_and_cache_adapters;
mod fixtures;
mod interface_page;
