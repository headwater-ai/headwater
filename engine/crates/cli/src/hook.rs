// SPDX-License-Identifier: Apache-2.0
//! `headwater hook <moment>`: what an agent harness calls before a prompt, a
//! read or an edit, and at the end of a turn (#1648).
//!
//! `docs/interfaces/headwater-hook.md` is the contract.
//!
//! **The verb has no answer of its own.** The text of a moment is `sh`, and
//! it gets each fact from a verb that ships: `route`, `explain`, `derived`,
//! `check` or `json`. Until release 0.16.1, `headwater init --harness` wrote
//! that text into the repository of the adopter as six scripts. Now the binary
//! runs the text itself, so an adopter commits no script.
//!
//! **It exits 0 or 2 and nothing else.** A harness reads 2 as a block, and the
//! Copilot CLI reads each other failure before an edit as a denial. So a
//! failure of this verb, such as a host with no `sh`, is a silent 0.
//!
//! [`HookEntry::command`](crate::harness::HookEntry::command) is the line that
//! calls the verb.

use std::ffi::{OsStr, OsString};
use std::process::{Command, ExitCode, ExitStatus};

/// What the moments share: the functions every moment calls. It reads
/// `lib.local.sh` last, which is how a repository extends a moment.
pub const LIB: &str = include_str!("../harness/hooks/lib.sh");

/// One moment, as the binary carries it.
#[derive(Debug, Clone, Copy)]
pub struct Moment {
    /// The word after `hook`, and the name of the script it was.
    pub name: &'static str,
    /// Its `sh` text, which opens by reading [`LIB`] from beside itself.
    pub script: &'static str,
}

/// The five moments.
pub const MOMENTS: [Moment; 5] = [
    Moment {
        name: "intent",
        script: include_str!("../harness/hooks/intent.sh"),
    },
    Moment {
        name: "read",
        script: include_str!("../harness/hooks/read.sh"),
    },
    Moment {
        name: "write",
        script: include_str!("../harness/hooks/write.sh"),
    },
    Moment {
        name: "touch",
        script: include_str!("../harness/hooks/touch.sh"),
    },
    Moment {
        name: "review",
        script: include_str!("../harness/hooks/review.sh"),
    },
];

/// The line of a moment that reads [`LIB`]. [`text_of`] puts the library in
/// its place.
const SOURCES_LIB: &str = ". \"${0%/*}/lib.sh\"";

/// The variable that carries the text to `sh`, and the one that carries the
/// path of this binary.
///
/// The text is no argument of `sh -c`. The `sh` of Git for Windows is an MSYS2
/// program, and when a program that is not one starts it, it reads its command
/// line again and makes each `\\` inside quotes one `\`. The patterns that
/// read a Windows path hold that pair. A variable crosses unchanged, and
/// [`BOOT`] takes both out of the environment before a moment starts another
/// program.
const TEXT: &str = "HEADWATER_HOOK_TEXT";
const ENGINE: &str = "HEADWATER_HOOK_ENGINE";

/// What `sh -c` runs. `hw_engine_pin` makes each call of a moment use the
/// binary that the entry called.
const BOOT: &str = "hw_text=$HEADWATER_HOOK_TEXT hw_engine_pin=$HEADWATER_HOOK_ENGINE; \
                    unset HEADWATER_HOOK_TEXT HEADWATER_HOOK_ENGINE; eval \"$hw_text\"";

/// The `sh` text of one moment: the library, then the moment, with no line
/// that is a comment alone. Windows holds a variable to 32,767 characters, and
/// the comments are half of the text.
pub fn text_of(moment: &Moment) -> String {
    LIB.lines()
        .chain(moment.script.lines().filter(|line| *line != SOURCES_LIB))
        .filter(|line| !line.trim_start().starts_with('#'))
        .fold(String::new(), |text, line| text + line + "\n")
}

/// Run the moment `name` with the payload on standard input, and `words` after
/// it.
pub fn run(name: &str, words: &[&str]) -> ExitCode {
    let status = MOMENTS
        .iter()
        .find(|moment| moment.name == name)
        .and_then(|moment| start(moment, words));
    ExitCode::from(status_of(status.and_then(|status| status.code())))
}

/// The status of the verb, from the status of the text. Only a deliberate
/// block passes.
fn status_of(code: Option<i32>) -> u8 {
    match code {
        Some(2) => 2,
        _ => 0,
    }
}

/// The text runs with the three streams of this process. `$0` is the path the
/// script of the moment had, because the library finds `lib.local.sh` beside
/// `$0`. For the plugin that path is in the folder of the plugin, and with no
/// such folder nothing runs: a plugin loads in every repository of a person,
/// so it never runs a file of the project.
///
/// For a repository the folder is the one that the entry read, which the
/// entry of a hook file of the Copilot CLI names on its call (#2692). The
/// plugin ignores that name.
fn start(moment: &Moment, words: &[&str]) -> Option<ExitStatus> {
    let engine = std::env::current_exe().ok()?;
    let set = |name: &str| std::env::var_os(name).filter(|value| !value.is_empty());
    let (mut script, hooks) = match set(crate::harness_plugin::VARIABLE) {
        Some(_) => (set("CLAUDE_PLUGIN_ROOT")?, "hooks"),
        None => (
            set("CLAUDE_PROJECT_DIR").unwrap_or_else(|| OsString::from(".")),
            crate::harness::local_folder(
                set(crate::harness::FOR).as_deref().and_then(OsStr::to_str),
            ),
        ),
    };
    script.push(format!("/{hooks}/{}.sh", moment.name));
    Command::new("sh")
        .args(["-c", BOOT])
        .arg(script)
        .args(words)
        .env(TEXT, text_of(moment))
        .env(ENGINE, engine)
        .status()
        .ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The numbers of the lines that open with `#` inside a quoted string,
    /// which [`text_of`] would cut out of the string.
    fn comments_inside_a_string(script: &str) -> Vec<usize> {
        let mut quote = None;
        let mut found = Vec::new();
        for (at, line) in script.lines().enumerate() {
            if quote.is_some() && line.trim_start().starts_with('#') {
                found.push(at + 1);
            }
            let mut before = ' ';
            let mut chars = line.chars();
            while let Some(c) = chars.next() {
                match (quote, c) {
                    (None, '#') if before.is_whitespace() => break,
                    (None | Some('"'), '\\') => {
                        chars.next();
                    }
                    (None, '"' | '\'') => quote = Some(c),
                    (Some(open), _) if open == c => quote = None,
                    _ => {}
                }
                before = c;
            }
        }
        found
    }

    #[test]
    fn no_comment_line_of_a_moment_is_part_of_a_string() {
        assert_eq!(
            comments_inside_a_string("a='x\n# in\n'\n# out\nb=\"\\\"\n  # in\n\""),
            vec![2, 6]
        );
        for (name, script) in MOMENTS
            .iter()
            .map(|moment| (moment.name, moment.script))
            .chain([("lib", LIB)])
        {
            assert_eq!(
                comments_inside_a_string(script),
                Vec::<usize>::new(),
                "{name}"
            );
        }
    }

    #[test]
    fn the_text_of_a_moment_holds_the_library_once_and_fits_a_windows_variable() {
        for moment in &MOMENTS {
            assert_eq!(
                moment
                    .script
                    .lines()
                    .filter(|line| *line == SOURCES_LIB)
                    .count(),
                1,
                "{} reads the library once",
                moment.name
            );
            let text = text_of(moment);
            assert!(!text.contains(SOURCES_LIB), "{}", moment.name);
            assert!(text.contains("hw_field() {"), "{}", moment.name);
            assert!(
                text.len() < 24_000,
                "{} is {} bytes",
                moment.name,
                text.len()
            );
        }
    }

    #[test]
    fn only_a_block_passes_and_every_other_end_of_a_moment_is_zero() {
        assert_eq!(status_of(Some(2)), 2);
        for code in [Some(0), Some(1), Some(126), Some(127), None] {
            assert_eq!(status_of(code), 0, "{code:?}");
        }
    }

    #[test]
    fn no_moment_holds_a_name_of_the_corpus_that_maintains_this_engine() {
        for (name, script) in MOMENTS
            .iter()
            .map(|moment| (moment.name, moment.script))
            .chain([("lib", LIB)])
        {
            assert_eq!(crate::harness::foreign(script), vec![], "{name}");
            assert!(script.starts_with("#!/bin/sh\n"), "{name}");
            assert!(script.ends_with('\n'), "{name}");
        }
    }
}
