// SPDX-License-Identifier: Apache-2.0
//! The one line that says a corpus asks for another engine than this one: a
//! version outside its range (#1600), another build label (#2734), or both.
//!
//! **Both facts go into one line.** Each hook, the commit gate and the editor
//! client look for the words `this corpus asks for engine` and forward the
//! first line that holds them. A second line would reach no reader there.

use headwater_resolve::package::CONSUMER;
use headwater_resolve::release::{BUILD_LABEL, ENGINE};

/// The line to write on standard error, the first time that this process meets
/// a corpus that asks for another engine, and `None` each time after.
///
/// Every verb that reads the corpus passes through here, and `mcp` and `lsp`
/// load more than once in one process, so the line prints once per process:
/// standard error is the operator's log there. The exit status is not this
/// function's to decide. `check --strict` fails on it, and every other verb
/// exits as it did.
///
/// The once-per-process guard is here and not in `headwater-api`, because the
/// library hands both values back on every session it opens (#1959). An
/// in-process caller decides for itself how often to say so. The write is in
/// `main.rs`, whose macros turn a stream that cannot be written into status 1.
pub fn once(range: Option<&str>, label: Option<&str>) -> Option<String> {
    static REPORTED: std::sync::Once = std::sync::Once::new();
    let line = line(range, label, BUILD_LABEL)?;
    let mut first = false;
    REPORTED.call_once(|| first = true);
    first.then_some(line)
}

/// The line, or `None` where the corpus asks for nothing this engine is not.
///
/// `range` and `label` are what the corpus asks for and this engine does not
/// meet, and `carried` is the label of this engine. The build of this engine
/// is named only where the corpus asks for a label, so the line of a range
/// alone is the one that an engine before the key writes.
///
/// Each value is written escaped, so the report stays on one line even when a
/// YAML escape put a newline inside a range that still reads.
fn line(range: Option<&str>, label: Option<&str>, carried: Option<&str>) -> Option<String> {
    let asked = match (range, label) {
        (None, None) => return None,
        (Some(range), None) => format!("{range:?}"),
        (None, Some(label)) => format!("build {label:?}"),
        (Some(range), Some(label)) => format!("{range:?} and engine build {label:?}"),
    };
    let build = match (label, carried) {
        (None, _) => String::new(),
        (Some(_), None) => " with no build label".to_string(),
        (Some(_), Some(carried)) => format!(" with the build label {carried:?}"),
    };
    Some(format!(
        "this corpus asks for engine {asked} in {CONSUMER}, and this is engine {ENGINE}{build}"
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The four shapes of the line, on an engine with a label and with none.
    #[test]
    fn the_line_names_each_unmet_fact_and_the_build_only_beside_a_label() {
        let at = |asked: &str, build: &str| {
            Some(format!(
                "this corpus asks for engine {asked} in .headwater/taxonomy.yml, and this is \
                 engine {ENGINE}{build}"
            ))
        };
        for (carried, build) in [
            (None, " with no build label"),
            (Some("acme-r4"), " with the build label \"acme-r4\""),
        ] {
            assert_eq!(line(None, None, carried), None);
            assert_eq!(line(Some(">=99"), None, carried), at("\">=99\"", ""));
            assert_eq!(
                line(None, Some("acme-r3"), carried),
                at("build \"acme-r3\"", build)
            );
            assert_eq!(
                line(Some(">=99\n"), Some("acme-r3"), carried),
                at("\">=99\\n\" and engine build \"acme-r3\"", build)
            );
        }
    }
}
