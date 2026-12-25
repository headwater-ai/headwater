// SPDX-License-Identifier: Apache-2.0
//! The published artifact that `taxonomy diff` and `taxonomy migrate` read,
//! held to its own release record and to `--to`.
//!
//! This module is in the library and not in `main.rs`, so it prints nothing
//! and decides no exit status. It hands back a [`Refused`], and the shell
//! prints it.

use headwater_resolve::release::{self, Release};
use std::path::Path;

/// Why an artifact was not read.
#[derive(Debug)]
pub enum Refused {
    /// The argument is wrong, so the shell also names the grammar.
    Argument(String),
    /// The artifact is wrong: one headline, and the detail under it.
    Artifact(String, String),
}

/// The release record of the artifact at `fetched`.
///
/// An argument that can be a signed address is refused before any path is
/// read, and no part of it is in the refusal (#2719).
pub fn read(fetched: &Path, to: Option<&str>) -> Result<Release, Refused> {
    let takes = "this verb takes a directory that somebody fetched and no location";
    if let Some(refusal) = crate::vendor_argument::not_shown(fetched, takes) {
        return Err(Refused::Argument(refusal));
    }
    let shown = fetched.display();
    let record = release::at(fetched).map_err(|error| {
        let headline = format!("{shown} is not a published artifact this engine can read");
        Refused::Artifact(headline, error.to_string())
    })?;
    // A member that cannot be read is not a divergence from the record, so
    // it is not reported as one (#1567).
    let diverged = release::diverged(fetched, &record)
        .map_err(|error| Refused::Artifact(format!("{shown} cannot be read"), error.to_string()))?;
    if !diverged.is_empty() {
        let entries: Vec<String> = diverged.iter().map(ToString::to_string).collect();
        let headline = "the artifact is not what its own release record says it is";
        return Err(Refused::Artifact(headline.to_string(), entries.join("\n")));
    }
    if let Some(range) = to {
        release::expected(range, &record.version)
            .map_err(|why| Refused::Argument(format!("`--to {range}` {why}")))?;
    }
    Ok(record)
}
