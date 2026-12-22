// SPDX-License-Identifier: Apache-2.0
//! Whether this repository commits its corpus descriptor, `.headwater/corpus.json`
//! ([HW-DR-0186](../../../../docs/decisions/0186-a-repository-may-state-that-its-corpus-descriptor-is-not-committed.md), #2578).
//!
//! The descriptor holds a hash of the lock and the count of every shelf, so it
//! moves on almost every branch and two branches conflict on it. A repository
//! may state that it does not commit the file:
//!
//! ```yaml
//! descriptor:
//!   committed: false
//! ```
//!
//! HW-DR-0014 fixes the path of the descriptor in the engine, so no
//! `projections` entry of a taxonomy can carry the member. Whether a
//! repository commits a file is also a fact about that repository, which a
//! hub cannot know, so it is read from the consumer declaration and is not a
//! source of the lock, as [`crate::sites`] is not.
//!
//! The block is at the top level and not under `corpus`, because one
//! descriptor names every corpus root of the repository.

use headwater_yaml::{Mapping, Style};

/// The top-level key of the consumer declaration that holds the statement.
pub const DESCRIPTOR: &str = "descriptor";

/// Whether the repository commits its descriptor, or the sentence that refuses
/// the block. No block is the default, which is that it does.
///
/// Every other form is refused and none is read as the default: a statement
/// with a misspelled key would otherwise fail in a clean clone, on a line that
/// says nothing about the key.
pub fn committed(declaration: &Mapping) -> Result<bool, String> {
    const FORM: &str = "write `descriptor:` with `committed: false` under it, or remove the key";
    let Some(node) = declaration.get(DESCRIPTOR) else {
        return Ok(true);
    };
    let Some(block) = node.value.as_map() else {
        return Err(format!(
            "`{DESCRIPTOR}` is a mapping with the one key `committed`, and this value is not a \
             mapping; {FORM}"
        ));
    };
    if let Some(entry) = block.iter().find(|entry| entry.key.value != "committed") {
        return Err(format!(
            "`{DESCRIPTOR}.{}` is not a key this engine reads, because `{DESCRIPTOR}` takes \
             `committed` alone; {FORM}",
            entry.key.value
        ));
    }
    let Some(value) = block.get("committed") else {
        return Err(format!("`{DESCRIPTOR}` is an empty mapping; {FORM}"));
    };
    match value.value.as_scalar() {
        Some(scalar) if scalar.style == Style::Plain && scalar.text == "true" => Ok(true),
        Some(scalar) if scalar.style == Style::Plain && scalar.text == "false" => Ok(false),
        _ => Err(format!(
            "`{DESCRIPTOR}.committed` is not `true` or `false`, written in lower case and with \
             no quotes; {FORM}"
        )),
    }
}
