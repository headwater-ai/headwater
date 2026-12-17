// SPDX-License-Identifier: Apache-2.0
//! The parts of `headwater export` that need no stream, so that the shell in
//! `src/main.rs` keeps only what it prints (#1959).

use std::path::Path;

use headwater_api::Session;
use headwater_generate::{Plan, Projections};

/// Where the declared outputs of `headwater export` go, and what goes there.
///
/// With no `--into`, the declared exports go under `root`, as `export_plan`
/// built them. With `--into <dir>` (HW-DR-0154), every projection declared
/// `committed: false` goes under `dir` at its declared path, in full, and the
/// directory is made first.
///
/// A shelf index declared so is two outputs at one path, the pointer page the
/// tree holds and the full list. The full list goes under `dir` and never in
/// the tree, so this run cannot put the list over the tracked pointer page.
/// The plan is the one `generate` builds, so the list is the bytes a stored
/// index would have held. The graph exports are the ones `export_plan` built,
/// so `--profile` and `--at` reach them as they do without `--into`.
pub fn target<'a>(
    root: &'a Path,
    into: Option<&'a Path>,
    loaded: &Session,
    projections: &Projections,
    exports: Plan,
) -> Result<(&'a Path, Plan), String> {
    let Some(into) = into else {
        return Ok((root, exports));
    };
    let full = headwater_generate::plan(
        &loaded.surface(),
        &loaded.census,
        projections,
        &loaded.identity(),
        &loaded.runs(root),
        headwater_verbs::VERBS,
    );
    std::fs::create_dir_all(into)
        .map_err(|error| format!("{} cannot be made: {error}", into.display()))?;
    Ok((into, headwater_generate::published(&full, &exports)))
}

/// The refusal of a `--format` value that names no emitter.
pub fn not_an_emitter(target: &str) -> String {
    format!(
        "`{target}` is not an emitter target. The engine architecture names {}",
        headwater_generate::Emitter::ALL
            .iter()
            .map(|one| format!("`{}`", one.name()))
            .collect::<Vec<_>>()
            .join(", ")
    )
}
